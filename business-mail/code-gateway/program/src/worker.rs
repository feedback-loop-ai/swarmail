//! The one thread that holds the gateway. Every request of both interfaces goes through it, so each
//! is judged in the same way. The callers have their turns, however many requests one of them makes.

use std::collections::HashMap;
use std::fmt::Display;
use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, sync_channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use code_gateway_authority_handfest::HandfestAuthority;
use code_gateway_core::{
    Answer, Authority, Connection, Gateway, Mailbox, Outlet, ReadRequest, Turns, WaitId,
    WaitRequest, WaitStart,
};
use code_gateway_mailbox_swarmail::SwarmailMailbox;
use handfest_pep::{SystemClock, SystemMonotonicClock};
use tokio::sync::oneshot;
use tokio::time::timeout;

use crate::GRACE;
use crate::config::Config;

/// How often the waits are looked after.
const PACE: Duration = Duration::from_millis(20);
/// How long messages are offered between two requests, if there are many.
const ROUND: Duration = Duration::from_millis(50);
/// How many requests of one caller may stand in line. One more is told that the gateway is
/// unavailable. The line has room for that many of each caller, so none can fill it for the others.
const PLACES: usize = 8;

pub enum Asked {
    Read { mailbox: String, message: String },
    Wait { mailbox: String, timeout: Duration },
}

struct Request {
    connection: Connection,
    asked: Asked,
    answer: oneshot::Sender<Answer>,
    place: Place,
}

type Standing = Arc<Mutex<HashMap<String, usize>>>;

/// The place of one request in the line, until the thread has served it.
struct Place {
    caller: String,
    standing: Standing,
}

impl Place {
    fn take(caller: &str, standing: &Standing) -> Option<Self> {
        let mut places = lock(standing);
        let taken = places.entry(caller.into()).or_default();
        if *taken >= PLACES {
            return None;
        }
        *taken += 1;
        Some(Self {
            caller: caller.into(),
            standing: standing.clone(),
        })
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        if let Some(taken) = lock(&self.standing).get_mut(&self.caller) {
            *taken -= 1;
        }
    }
}

fn lock(standing: &Standing) -> MutexGuard<'_, HashMap<String, usize>> {
    standing.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The way to the gateway from the interfaces.
#[derive(Clone)]
pub struct Line {
    requests: SyncSender<Request>,
    standing: Standing,
    /// How long a request may take.
    patience: Duration,
}

impl Line {
    pub async fn ask(&self, connection: Connection, asked: Asked) -> Answer {
        let Some(place) = Place::take(&connection.caller, &self.standing) else {
            return Answer::Unavailable;
        };
        let (answer, answered) = oneshot::channel();
        let request = Request {
            connection,
            asked,
            answer,
            place,
        };
        if self.requests.try_send(request).is_err() {
            return Answer::Unavailable;
        }
        let answer = timeout(self.patience, answered).await;
        answer.map_or(Answer::Unavailable, |answer| {
            answer.unwrap_or(Answer::Unavailable)
        })
    }
}

/// Starts the thread, and returns once it can serve.
pub fn start(config: &Config) -> Result<Line, String> {
    let (line, requests) = sync_channel(PLACES * config.authority.callers.len());
    let (settings, limits) = (config.authority.clone(), config.limits);
    let (swarmail, read_time) = (config.swarmail, config.read_time);
    let (started, start) = sync_channel(1);
    let serve = move || {
        let make = || {
            let mailbox = SwarmailMailbox::connect(swarmail, read_time);
            let mailbox = mailbox.map_err(|error| error.to_string())?;
            let log = Box::new(|error: &dyn Display| eprintln!("code-gateway: ledger: {error}"));
            let clocks = (SystemClock, SystemMonotonicClock::new());
            let authority = HandfestAuthority::open(settings, clocks, log);
            let authority = authority.map_err(|error| format!("ledger: {error}"))?;
            let gateway = Gateway::new(authority, mailbox, limits);
            gateway.map_err(|_| "the mail server did not answer".to_string())
        };
        match make() {
            Ok(gateway) => {
                let _ = started.send(Ok(()));
                run(gateway, &requests);
            }
            Err(error) => {
                let _ = started.send(Err(error));
            }
        }
    };
    let thread = thread::Builder::new().name("gateway".into());
    thread.spawn(serve).map_err(|error| error.to_string())?;
    let served = start
        .recv()
        .map_err(|_| "the gateway ended at once".to_string())?;
    served.map(|()| Line {
        requests: line,
        standing: Standing::default(),
        patience: limits.longest_wait + GRACE,
    })
}

/// The callers who wait.
#[derive(Default)]
struct Callers(HashMap<WaitId, oneshot::Sender<Answer>>);

impl Outlet for Callers {
    fn send(&mut self, wait: WaitId, answer: Answer) {
        if let Some(caller) = self.0.remove(&wait) {
            let _ = caller.send(answer);
        }
    }
}

fn run<A: Authority, M: Mailbox>(mut gateway: Gateway<A, M>, requests: &Receiver<Request>) {
    let (start, mut callers) = (Instant::now(), Callers::default());
    let (mut next, mut line) = (Duration::ZERO, Turns::default());
    let stand = |line: &mut Turns<Request>, request: Request| {
        line.push(&request.place.caller.clone(), request)
    };
    loop {
        if line.is_empty() {
            match requests.recv_timeout(next.saturating_sub(start.elapsed())) {
                Ok(request) => stand(&mut line, request),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
        while let Ok(request) = requests.try_recv() {
            stand(&mut line, request);
        }
        let request = line.take().map(|(_, request)| request);
        // A caller who has gone gets nothing, so nothing is judged or charged for it.
        if let Some(request) = request.filter(|request| !request.answer.is_closed()) {
            serve(&mut gateway, &mut callers, request, start.elapsed());
        }
        if start.elapsed() >= next {
            let gone = callers.0.extract_if(|_, caller| caller.is_closed());
            for (wait, _) in gone {
                gateway.close(wait);
            }
            let round = start.elapsed() + ROUND;
            let mut more = true;
            while more && start.elapsed() < round {
                more = gateway.tick(start.elapsed(), &mut callers);
            }
            next = start.elapsed() + if more { Duration::ZERO } else { PACE };
        }
    }
}

fn serve<A: Authority, M: Mailbox>(
    gateway: &mut Gateway<A, M>,
    callers: &mut Callers,
    request: Request,
    now: Duration,
) {
    let (by, answer) = (&request.connection, request.answer);
    let answered = match &request.asked {
        Asked::Read { mailbox, message } => gateway.read(by, ReadRequest { mailbox, message }),
        Asked::Wait { mailbox, timeout } => {
            let timeout = *timeout;
            match gateway.wait(by, WaitRequest { mailbox, timeout }, now) {
                WaitStart::Waiting(id) => {
                    callers.0.insert(id, answer);
                    return;
                }
                WaitStart::Answered(answered) => answered,
            }
        }
    };
    let _ = answer.send(answered);
}
