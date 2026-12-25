//! The one thread that holds the gateway. Every request of both interfaces goes through it, so each
//! is judged in the same way and in turn.

use std::collections::HashMap;
use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, sync_channel};
use std::thread;
use std::time::{Duration, Instant};

use code_gateway_authority_handfest::HandfestAuthority;
use code_gateway_core::{
    Answer, Authority, Connection, Gateway, Mailbox, Outlet, ReadRequest, WaitId, WaitRequest,
    WaitStart,
};
use code_gateway_mailbox_swarmail::SwarmailMailbox;
use handfest_pep::{SystemClock, SystemMonotonicClock};
use tokio::sync::oneshot;

use crate::config::Config;

/// How often the waits are looked after.
const PACE: Duration = Duration::from_millis(20);
/// How many requests may stand in line. One more is told that the gateway is unavailable.
const LINE: usize = 64;

pub enum Asked {
    Read { mailbox: String, message: String },
    Wait { mailbox: String, timeout: Duration },
}

struct Request {
    connection: Connection,
    asked: Asked,
    answer: oneshot::Sender<Answer>,
}

/// The way to the gateway from the interfaces.
#[derive(Clone)]
pub struct Line(SyncSender<Request>);

impl Line {
    pub async fn ask(&self, connection: Connection, asked: Asked) -> Answer {
        let (answer, answered) = oneshot::channel();
        let request = Request {
            connection,
            asked,
            answer,
        };
        if self.0.try_send(request).is_err() {
            return Answer::Unavailable;
        }
        answered.await.unwrap_or(Answer::Unavailable)
    }
}

/// Starts the thread, and returns once it can serve.
pub fn start(config: &Config) -> Result<Line, String> {
    let (line, requests) = sync_channel(LINE);
    let (settings, limits, swarmail) = (config.authority.clone(), config.limits, config.swarmail);
    let (started, start) = sync_channel(1);
    let serve = move || {
        let make = || {
            let mailbox = SwarmailMailbox::connect(swarmail).map_err(|error| error.to_string())?;
            let log = Box::new(|error: &_| eprintln!("code-gateway: ledger: {error}"));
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
    served.map(|()| Line(line))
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
    let mut next = Duration::ZERO;
    loop {
        let request = match requests.recv_timeout(next.saturating_sub(start.elapsed())) {
            Ok(request) => Some(request),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => return,
        };
        // A caller who has gone gets nothing, so nothing is judged or charged for it.
        if let Some(request) = request.filter(|request| !request.answer.is_closed()) {
            serve(&mut gateway, &mut callers, request, start.elapsed());
        }
        if start.elapsed() >= next {
            let gone = callers.0.extract_if(|_, caller| caller.is_closed());
            for (wait, _) in gone {
                gateway.close(wait);
            }
            gateway.tick(start.elapsed(), &mut callers);
            next = start.elapsed() + PACE;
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
            match gateway.wait(by, WaitRequest { mailbox, timeout }, now, callers) {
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
