//! Keeps one stream of arrivals open, on a thread of its own.

use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use code_gateway_core::{Arrival, Down, MessageId};
use tokio::runtime::Builder;
use tokio::sync::oneshot;
use tokio::time::{sleep, timeout};

use crate::client;
use crate::frames::{Frame, Frames, Malformed, Row};

/// How long the stream may be silent. Swarmail sends a comment every 15 seconds.
const SILENCE: Duration = Duration::from_secs(40);
/// The pause before the next attempt.
const PAUSE: Duration = Duration::from_millis(200);

/// What the stream has shown.
#[derive(Default)]
struct Shown {
    /// The rows of a scan that is not complete.
    scan: Option<Vec<Row>>,
    /// Whether a scan was completed on the open stream.
    connected: bool,
    /// Whether any scan was completed.
    observed: bool,
    seen: HashSet<MessageId>,
    new: Vec<Arrival>,
}

impl Shown {
    fn take(&mut self, frame: Frame) -> Result<(), Malformed> {
        match frame {
            Frame::Begin => {
                self.connected = false;
                self.scan = Some(Vec::new());
            }
            Frame::Rows(rows) => self.scan.as_mut().ok_or(Malformed)?.extend(rows),
            Frame::End => {
                let mut rows = self.scan.take().ok_or(Malformed)?;
                // A scan has no order of its own.
                rows.sort_by(|one, other| {
                    let key =
                        |row: &Row| (row.received_ms, row.arrival.message.as_str().to_string());
                    key(one).cmp(&key(other))
                });
                let ids = rows.iter().map(|row| row.arrival.message.clone()).collect();
                let seen = std::mem::replace(&mut self.seen, ids);
                if self.observed {
                    let new = rows.into_iter().map(|row| row.arrival);
                    self.new
                        .extend(new.filter(|arrival| !seen.contains(&arrival.message)));
                }
                (self.observed, self.connected) = (true, true);
            }
            Frame::Arrival(row) => {
                if !self.connected {
                    return Err(Malformed);
                }
                // One accepted while the stream opened is in the scan and follows as an arrival too.
                if self.seen.insert(row.arrival.message.clone()) {
                    self.new.push(row.arrival);
                }
            }
        }
        Ok(())
    }

    fn disconnect(&mut self) {
        (self.connected, self.scan) = (false, None);
    }
}

pub(crate) struct Feed {
    shown: Arc<Mutex<Shown>>,
    /// Stops the thread when it is dropped.
    _stop: oneshot::Sender<()>,
}

impl Feed {
    pub(crate) fn start(url: String) -> Option<Self> {
        let shown = Arc::new(Mutex::new(Shown::default()));
        let (stop, stopped) = oneshot::channel();
        let runtime = Builder::new_current_thread().enable_all().build().ok()?;
        let client = client()?;
        let shared = shown.clone();
        let follow = async move {
            loop {
                let _ = follow(&client, &url, &shared).await;
                lock(&shared).disconnect();
                sleep(PAUSE).await;
            }
        };
        let work = async move {
            tokio::select! {
                () = follow => {}
                _ = stopped => {}
            }
        };
        let thread = thread::Builder::new().name("mail arrivals".into());
        thread.spawn(move || runtime.block_on(work)).ok()?;
        Some(Self { shown, _stop: stop })
    }

    pub(crate) fn is_connected(&self) -> bool {
        lock(&self.shown).connected
    }

    pub(crate) fn has_seen(&self, message: &MessageId) -> bool {
        lock(&self.shown).seen.contains(message)
    }

    pub(crate) fn take(&self) -> Result<Vec<Arrival>, Down> {
        let mut shown = lock(&self.shown);
        if !shown.connected {
            return Err(Down);
        }
        Ok(std::mem::take(&mut shown.new))
    }
}

/// Follows one stream until it ends, falls silent or is malformed.
async fn follow(client: &reqwest::Client, url: &str, shown: &Mutex<Shown>) -> Option<()> {
    let mut stream = timeout(SILENCE, client.get(url).send()).await.ok()?.ok()?;
    if stream.status() != reqwest::StatusCode::OK {
        return None;
    }
    let mut frames = Frames::default();
    loop {
        let bytes = timeout(SILENCE, stream.chunk()).await.ok()?.ok()??;
        for frame in frames.push(&bytes).ok()? {
            lock(shown).take(frame).ok()?;
        }
    }
}

fn lock(shown: &Mutex<Shown>) -> MutexGuard<'_, Shown> {
    shown.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(received_ms: i64, last: u8) -> Row {
        let id = format!("00000000-0000-7000-8000-0000000000{last:02x}");
        Row {
            received_ms,
            arrival: Arrival {
                mailbox: "alpha".into(),
                message: MessageId::parse(&id).expect("an ID"),
            },
        }
    }

    fn scan(shown: &mut Shown, rows: Vec<Row>) {
        for frame in [Frame::Begin, Frame::Rows(rows), Frame::End] {
            assert_eq!(shown.take(frame), Ok(()));
        }
    }

    #[test]
    fn a_message_in_the_scan_and_in_the_stream_is_one_arrival() {
        let mut shown = Shown::default();
        scan(&mut shown, vec![row(1, 1)]);
        assert_eq!(shown.take(Frame::Arrival(row(1, 1))), Ok(()));
        assert!(shown.new.is_empty(), "the first scan shows nothing new");
        assert_eq!(shown.take(Frame::Arrival(row(2, 2))), Ok(()));
        // The stream fell behind: the next scan has what it lost, in no order.
        scan(&mut shown, vec![row(4, 3), row(1, 1), row(3, 4), row(2, 2)]);
        assert_eq!(shown.take(Frame::Arrival(row(4, 3))), Ok(()));
        let given = [row(2, 2), row(3, 4), row(4, 3)].map(|row| row.arrival);
        assert_eq!(shown.new, given);
    }

    #[test]
    fn frames_out_of_place_are_malformed() {
        assert_eq!(Shown::default().take(Frame::Rows(vec![])), Err(Malformed));
        assert_eq!(Shown::default().take(Frame::End), Err(Malformed));
        let arrival = Frame::Arrival(row(1, 1));
        assert_eq!(Shown::default().take(arrival), Err(Malformed));
    }
}
