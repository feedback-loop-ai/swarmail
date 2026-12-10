//! The live inbox feed: server-sent events over the store's own watcher.
//!
//! Why SSE rather than short polling: the per-inbox broadcast watcher this
//! builds on is the very channel `await` long-polls with, so a push costs
//! nothing new, has no interval to tune and cannot miss a mail — a poller
//! would add an empty round trip per client per tick and a window between
//! "the poll read" and "the insert landed". The payload is the full thread
//! view (the `GET /threads` shape), so the browser renders it and nothing
//! else; the view is capped at `VIEW_CAP` mails, like the HTML views.
//!
//! Ordering is the load-bearing part: `feed_stream` **subscribes before the
//! first view scan** (decision 0002). Mail that lands between the scan and
//! the client's arrival is already buffered in the watcher and pushed on the
//! next frame, so the snapshot can never be stale in a way the push does not
//! repair. A watcher that falls behind (`Lagged`) is repaired the same way —
//! the frame is the recomputed view, not the missed inserts.

use crate::store::Store;
use crate::threads;
use axum::response::sse::Event;
use futures_util::StreamExt;
use futures_util::stream::{Stream, unfold};
use std::convert::Infallible;
use std::sync::Arc;
use tokio::sync::broadcast;
use tokio::sync::broadcast::error::RecvError;
use tokio::sync::watch;

/// One wire frame of the feed: the event name and its JSON payload. Kept
/// plain (rather than an axum `Event`) so unit tests can assert on it
/// without an HTTP layer.
pub type Frame = (String, String);

/// The event name every payload is sent under; the browser listens for it.
pub const EVENT: &str = "threads";

/// The feed's state: the store, the inbox, the watcher taken *before* the
/// first scan, whether the snapshot has gone out yet, and the shutdown
/// watch that ends the stream.
struct Feed {
    store: Arc<Store>,
    inbox: String,
    rx: broadcast::Receiver<Arc<crate::model::Email>>,
    shutdown: watch::Receiver<bool>,
    warm: bool,
}

/// A frame carrying the current thread view. `serde_json` cannot fail on a
/// vec of serializable emails, so the failure mode is a panic, not an error
/// the router would have to name.
pub fn view_frame(store: &Store, inbox: &str) -> Frame {
    (
        EVENT.to_string(),
        serde_json::to_string(&threads::view(store, inbox)).expect("thread view serializes"),
    )
}

/// The feed's frames: one snapshot, then one full view per accepted email
/// (and per watcher lag). `rx` is the watcher the caller subscribed with
/// before scanning — passing it in is what makes that ordering visible.
/// `shutdown` is the server's stop watch: once signaled (or once its sender
/// is dropped), the stream ends — one frame may still race out, then the
/// response completes and axum's graceful shutdown finishes. Without it an
/// open feed would hold `stop()` forever.
pub fn feed_events(
    store: Arc<Store>,
    inbox: String,
    rx: broadcast::Receiver<Arc<crate::model::Email>>,
    shutdown: watch::Receiver<bool>,
) -> impl Stream<Item = Frame> {
    unfold(
        Feed {
            store,
            inbox,
            rx,
            shutdown,
            warm: false,
        },
        |mut feed| async move {
            if !feed.warm {
                feed.warm = true;
                return Some((view_frame(&feed.store, &feed.inbox), feed));
            }
            // Post-snapshot: the watcher and the stop watch race in one
            // select. A closed sender rides the same arm as a signal — the
            // error path's drop-cascade is an end-of-stream, not a hang.
            let wake = tokio::select! {
                res = feed.rx.recv() => res,
                _ = feed.shutdown.changed() => return None,
            };
            match wake {
                Ok(_) | Err(RecvError::Lagged(_)) => {
                    Some((view_frame(&feed.store, &feed.inbox), feed))
                }
                // The sender is released when the inbox's mail is removed
                // (decision 0021): a drain is a destructive teardown, the
                // end-of-stream is its honest signal, and the browser's
                // `EventSource` reconnect re-establishes decision 0002 at
                // the wire boundary (`feed_stream` subscribes before the
                // first view scan) with the post-drain snapshot.
                Err(RecvError::Closed) => None,
            }
        },
    )
}

/// The wire stream the router serves: the frames above, framed as
/// server-sent events. The subscribe-before-scan ordering lives here
/// (decision 0002) — the watcher is taken before `feed_events` can scan.
pub fn feed_stream(
    store: Arc<Store>,
    inbox: String,
    shutdown: watch::Receiver<bool>,
) -> impl Stream<Item = Result<Event, Infallible>> {
    let rx = store.subscribe(&inbox);
    feed_events(store, inbox, rx, shutdown)
        .map(|(event, data)| Ok(Event::default().event(event).data(data)))
}

// ---------- the store-wide receipt feed (decision 0148) ----------
//
// One server-sent feed across every inbox, for the live stream. A frame is
// never a whole view: the store may hold far more mail than one frame
// should carry. Instead a connection announces a scan (`begin`), sends the
// retained mail as summaries in chunks of at most `VIEW_CAP` (`rows`),
// closes the scan (`end`), and then sends one `arrival` per accepted mail.
// The receiver is taken before the scan enumerates anything (decision
// 0002), so a mail accepted while the browser connects is either in the
// scan, or buffered and sent as an arrival — usually both; the browser
// keeps one row per id. A receiver that falls behind (`Lagged`) starts a
// fresh scan with the same receiver: the repair is recomputed from the
// store, never a replay.

/// The event that opens a scan: `{"reason":"initial"}` or `{"reason":"lag"}`.
pub const BEGIN: &str = "begin";
/// The event that carries one chunk of a scan's summaries.
pub const ROWS: &str = "rows";
/// The event that closes a scan: `{}`.
pub const END: &str = "end";
/// The event that carries one accepted mail's summary between scans.
pub const ARRIVAL: &str = "arrival";

/// Where a store-wide feed is: about to announce a scan, about to list the
/// ids, part way through them, or waiting for the next accepted mail.
enum Step {
    Begin(&'static str),
    Enumerate,
    Scan(std::vec::IntoIter<String>),
    Drain,
}

struct StoreFeed {
    store: Arc<Store>,
    rx: broadcast::Receiver<Arc<crate::model::Email>>,
    shutdown: watch::Receiver<bool>,
    step: Step,
}

fn summary_json<T: serde::Serialize>(value: &T) -> String {
    serde_json::to_string(value).expect("a summary serializes")
}

/// The store-wide feed's frames (decision 0148 §1–§2). `rx` is the
/// store-wide receiver the caller subscribed with before calling this —
/// passing it in keeps the subscribe-before-scan order visible, as
/// [`feed_events`] does. The ids are enumerated once per scan and resolved
/// a chunk at a time, so no mail is pinned between frames and a mail
/// removed before its lookup is left out. `shutdown` ends the stream
/// between any two frames.
pub fn store_feed_events(
    store: Arc<Store>,
    rx: broadcast::Receiver<Arc<crate::model::Email>>,
    shutdown: watch::Receiver<bool>,
) -> impl Stream<Item = Frame> {
    unfold(
        StoreFeed {
            store,
            rx,
            shutdown,
            step: Step::Begin("initial"),
        },
        |mut feed| async move {
            loop {
                match std::mem::replace(&mut feed.step, Step::Drain) {
                    Step::Begin(reason) => {
                        feed.step = Step::Enumerate;
                        let data = serde_json::json!({ "reason": reason }).to_string();
                        return Some(emit(BEGIN, data, feed));
                    }
                    Step::Enumerate => {
                        let ids = feed.store.clone().retained_ids_offloaded().await;
                        feed.step = Step::Scan(ids.into_iter());
                    }
                    Step::Scan(mut ids) => {
                        // A long scan still stops promptly at shutdown; a
                        // dropped stop sender counts as a stop.
                        if !matches!(feed.shutdown.has_changed(), Ok(false)) {
                            return None;
                        }
                        // A removed id is skipped and the chunk goes on
                        // resolving, so `rows` is empty only once `ids` is
                        // exhausted: a removed run of any length never ends
                        // the scan early.
                        let mut rows = Vec::new();
                        while rows.len() < crate::threads::VIEW_CAP {
                            let Some(id) = ids.next() else { break };
                            if let Some(mail) = feed.store.get(&id) {
                                rows.push(crate::summary::MailSummary::from(&*mail));
                            }
                        }
                        if rows.is_empty() {
                            return Some(emit(END, "{}".to_string(), feed));
                        }
                        feed.step = Step::Scan(ids);
                        return Some(emit(ROWS, summary_json(&rows), feed));
                    }
                    Step::Drain => {
                        let wake = tokio::select! {
                            res = feed.rx.recv() => res,
                            _ = feed.shutdown.changed() => return None,
                        };
                        match wake {
                            Ok(mail) => {
                                let data = summary_json(&crate::summary::MailSummary::from(&*mail));
                                return Some(emit(ARRIVAL, data, feed));
                            }
                            // Missed receipts are repaired by a fresh scan of
                            // what the store still holds.
                            Err(RecvError::Lagged(_)) => feed.step = Step::Begin("lag"),
                            // Unreachable while the store lives (it owns the
                            // sender); an injected receiver proves the arm.
                            Err(RecvError::Closed) => return None,
                        }
                    }
                }
            }
        },
    )
}

/// One frame and the state that follows it, as `unfold` takes them.
fn emit(event: &str, data: String, feed: StoreFeed) -> (Frame, StoreFeed) {
    ((event.to_string(), data), feed)
}

/// The store-wide wire stream the router serves at `GET /api/v1/feed`.
/// The receiver is taken here, before [`store_feed_events`] can scan
/// (decision 0002).
pub fn store_feed_stream(
    store: Arc<Store>,
    shutdown: watch::Receiver<bool>,
) -> impl Stream<Item = Result<Event, Infallible>> {
    let rx = store.subscribe_all();
    store_feed_events(store, rx, shutdown)
        .map(|(event, data)| Ok(Event::default().event(event).data(data)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::email;

    fn json_of(frame: &Frame) -> serde_json::Value {
        serde_json::from_str(&frame.1).unwrap()
    }

    /// A stop watch that never fires, for the tests that drive the
    /// watcher's arms; the shutdown tests inject their own. The sender
    /// travels with the receiver — a dropped sender is an end-of-stream,
    /// and the tests that want one drop it explicitly.
    fn quiet_shutdown() -> (watch::Sender<bool>, watch::Receiver<bool>) {
        watch::channel(false)
    }

    #[tokio::test]
    async fn the_first_frame_is_the_snapshot_and_pushes_follow_inserts() {
        let store = Arc::new(Store::new(0));
        let (_shutdown_tx, shutdown_rx) = quiet_shutdown();
        let stream = feed_events(
            store.clone(),
            "box".into(),
            store.subscribe("box"),
            shutdown_rx,
        );
        tokio::pin!(stream);
        // Snapshot first: the inbox is empty, the frame is an empty array.
        let snapshot = stream.as_mut().next().await.unwrap();
        assert_eq!(snapshot.0, EVENT);
        assert_eq!(json_of(&snapshot), serde_json::json!([]));
        // An accepted email wakes the watcher; the frame is the whole view.
        let mut mail = email("m1", "box", "to@x.io");
        mail.subject = Some("Hello".into());
        let _ = store.insert(mail);
        let push = stream.as_mut().next().await.unwrap();
        let view = json_of(&push);
        assert_eq!(view[0]["subject"], "Hello");
        assert_eq!(view[0]["count"], 1);
    }

    #[tokio::test]
    async fn a_lagged_watcher_gets_a_recomputed_view() {
        let store = Arc::new(Store::new(0));
        let (tx, rx) = broadcast::channel(1);
        let (_shutdown_tx, shutdown_rx) = quiet_shutdown();
        let stream = feed_events(store.clone(), "box".into(), rx, shutdown_rx);
        tokio::pin!(stream);
        assert_eq!(
            json_of(&stream.as_mut().next().await.unwrap()),
            serde_json::json!([])
        );
        // Two mails land while the watcher can only hold one frame: the
        // second send lags it, and the lag frame must carry both.
        let mut first = email("lag-1", "box", "to@x.io");
        first.subject = Some("First".into());
        let mut second = email("lag-2", "box", "to@x.io");
        second.subject = Some("Second".into());
        let _ = store.insert(first);
        let _ = store.insert(second);
        tx.send(Arc::new(email("wake-1", "box", "to@x.io")))
            .unwrap();
        tx.send(Arc::new(email("wake-2", "box", "to@x.io")))
            .unwrap();
        let frame = stream.as_mut().next().await.unwrap();
        assert_eq!(frame.0, EVENT);
        let view = json_of(&frame);
        assert_eq!(
            view.as_array().unwrap().len(),
            2,
            "the lagged view is repaired"
        );
    }

    #[tokio::test]
    async fn a_closed_watcher_ends_the_stream_after_the_snapshot() {
        let (tx, rx) = broadcast::channel(4);
        drop(tx);
        let (_shutdown_tx, shutdown_rx) = quiet_shutdown();
        let stream = feed_events(Arc::new(Store::new(0)), "box".into(), rx, shutdown_rx);
        tokio::pin!(stream);
        // The snapshot goes out regardless; the next poll ends the stream.
        assert_eq!(stream.as_mut().next().await.unwrap().0, EVENT);
        assert!(stream.as_mut().next().await.is_none());
    }

    /// The feed ends when its inbox's mail is removed (decision 0021, AC4
    /// feed half): the clear releases the channel the feed holds, and the
    /// `Closed` arm — the honest end-of-stream signal — becomes reachable.
    /// Deterministic by injection: `feed_events` takes the receiver the
    /// caller subscribed with, so no scheduler trick is needed to place the
    /// release after the snapshot.
    #[tokio::test]
    async fn a_cleared_inbox_ends_the_feed_after_the_snapshot() {
        let store = Arc::new(Store::new(0));
        // The stop sender is bound for the whole test. A temporary here
        // (`quiet_shutdown().1`) would drop the sender at the end of the
        // statement, so after the clear *both* select arms — the closed
        // watcher and the resolved dropped-sender watch — would be ready,
        // and `tokio::select!` picks a ready branch at random: the
        // `Err(RecvError::Closed) => None` arm's hit count would be a coin
        // flip under the exact coverage gate (issue #50). With the sender
        // alive, `changed()` provably pends and `Closed` is the only ready
        // branch — branch-stable, inline (decision 0020 rule 1).
        let (_shutdown_tx, shutdown_rx) = quiet_shutdown();
        let stream = feed_events(
            store.clone(),
            "box".into(),
            store.subscribe("box"),
            shutdown_rx,
        );
        tokio::pin!(stream);
        // The snapshot goes out first: the post-subscribe view of the box.
        assert_eq!(
            json_of(&stream.as_mut().next().await.unwrap()),
            serde_json::json!([])
        );
        let _ = store.clear("box"); // the drain releases the feed's channel
        assert!(
            stream.as_mut().next().await.is_none(),
            "the released channel must end the stream"
        );
    }

    /// The stop watch ends the feed: the frame the mail raced out goes
    /// first, then the stream ends — one trailing frame, then the response
    /// completes and axum's graceful shutdown finishes (AC1). Deterministic
    /// by injection: the signal fires only after the push frame is
    /// consumed, so the select's shutdown arm is the only ready one.
    #[tokio::test]
    async fn a_stop_signal_ends_the_stream_after_one_trailing_frame() {
        let store = Arc::new(Store::new(0));
        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let stream = feed_events(
            store.clone(),
            "box".into(),
            store.subscribe("box"),
            shutdown_rx,
        );
        tokio::pin!(stream);
        assert_eq!(stream.as_mut().next().await.unwrap().0, EVENT);
        store.insert(email("m1", "box", "to@x.io")).unwrap();
        let push = stream.as_mut().next().await.unwrap();
        assert_eq!(json_of(&push)[0]["count"], 1);
        let _ = shutdown_tx.send(true);
        assert!(
            stream.as_mut().next().await.is_none(),
            "the signaled watch must end the stream"
        );
    }

    /// A dropped stop sender rides the same arm as a signal: the error
    /// path's drop-cascade is an end-of-stream, not a hang.
    #[tokio::test]
    async fn a_dropped_stop_sender_ends_the_stream() {
        let store = Arc::new(Store::new(0));
        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let stream = feed_events(
            store.clone(),
            "box".into(),
            store.subscribe("box"),
            shutdown_rx,
        );
        tokio::pin!(stream);
        assert_eq!(stream.as_mut().next().await.unwrap().0, EVENT);
        drop(shutdown_tx);
        assert!(
            stream.as_mut().next().await.is_none(),
            "the released sender must end the stream"
        );
    }

    // ---------- the store-wide feed (decision 0148) ----------

    fn stamped(id: &str, inbox: &str, ms: i64) -> crate::model::Email {
        let mut mail = email(id, inbox, "to@x.io");
        mail.received_ms = ms;
        mail
    }

    /// Reads frames up to and including the scan's `end`, checking the
    /// shape on the way: `rows` chunks of at most `VIEW_CAP`, then `end`
    /// with `{}`. Returns the ids the scan carried and the chunk sizes.
    async fn read_scan<S: Stream<Item = Frame> + Unpin>(
        stream: &mut S,
    ) -> (Vec<String>, Vec<usize>) {
        let mut ids = Vec::new();
        let mut sizes = Vec::new();
        loop {
            let (event, data) = stream.next().await.expect("the scan finishes");
            if event == END {
                assert_eq!(data, "{}");
                return (ids, sizes);
            }
            assert_eq!(event, ROWS, "{data}");
            let rows: Vec<serde_json::Value> = serde_json::from_str(&data).unwrap();
            assert!(!rows.is_empty(), "a rows event is never empty");
            assert!(rows.len() <= crate::threads::VIEW_CAP, "{}", rows.len());
            sizes.push(rows.len());
            ids.extend(
                rows.iter()
                    .map(|row| row["id"].as_str().unwrap().to_string()),
            );
        }
    }

    /// An empty store still opens and closes its scan; the next accepted
    /// mail, in an inbox nobody named before, is one `arrival`.
    #[tokio::test]
    async fn an_empty_store_scans_nothing_then_sends_arrivals() {
        let store = Arc::new(Store::new(0));
        let (_stop, shutdown) = quiet_shutdown();
        let stream = store_feed_events(store.clone(), store.subscribe_all(), shutdown);
        tokio::pin!(stream);
        let begin = stream.next().await.unwrap();
        assert_eq!(
            begin,
            (BEGIN.to_string(), r#"{"reason":"initial"}"#.to_string())
        );
        assert_eq!(read_scan(&mut stream).await, (vec![], vec![]));
        store.insert(stamped("new-1", "never-seen", 5)).unwrap();
        let (event, data) = stream.next().await.unwrap();
        assert_eq!(event, ARRIVAL);
        let row: serde_json::Value = serde_json::from_str(&data).unwrap();
        assert_eq!(row["id"], "new-1");
        assert_eq!(row["inbox"], "never-seen");
        assert_eq!(row["received_ms"], 5);
    }

    /// Every retained mail crosses the scan exactly once, in chunks of at
    /// most `VIEW_CAP`, across inboxes — including mail older than the
    /// newest 200 of any view.
    #[tokio::test]
    async fn the_scan_carries_every_retained_mail_in_bounded_chunks() {
        let store = Arc::new(Store::new(0));
        let total = 2 * crate::threads::VIEW_CAP + 50;
        for i in 0..total {
            let inbox = if i % 2 == 0 { "even" } else { "odd" };
            store
                .insert(stamped(&format!("m-{i:04}"), inbox, i as i64))
                .unwrap();
        }
        let (_stop, shutdown) = quiet_shutdown();
        let stream = store_feed_events(store.clone(), store.subscribe_all(), shutdown);
        tokio::pin!(stream);
        assert_eq!(stream.next().await.unwrap().0, BEGIN);
        let (mut ids, sizes) = read_scan(&mut stream).await;
        assert_eq!(sizes, [200, 200, 50]);
        ids.sort();
        let want: Vec<String> = (0..total).map(|i| format!("m-{i:04}")).collect();
        assert_eq!(ids, want);
    }

    /// A mail accepted after the receiver was taken but before the scan
    /// listed anything reaches the client twice — in the scan and as an
    /// arrival — never zero times (decision 0002); one removed after the
    /// ids were listed is left out of the chunk that would have carried it.
    #[tokio::test]
    async fn subscribe_precedes_the_scan_and_removed_ids_are_skipped() {
        let store = Arc::new(Store::new(0));
        for i in 0..=crate::threads::VIEW_CAP {
            store
                .insert(stamped(&format!("old-{i:04}"), "box", i as i64))
                .unwrap();
        }
        let rx = store.subscribe_all();
        store.insert(stamped("racer", "other", 9_999)).unwrap();
        let (_stop, shutdown) = quiet_shutdown();
        let stream = store_feed_events(store.clone(), rx, shutdown);
        tokio::pin!(stream);
        assert_eq!(stream.next().await.unwrap().0, BEGIN);
        let (event, data) = stream.next().await.unwrap();
        assert_eq!(event, ROWS);
        let first: Vec<serde_json::Value> = serde_json::from_str(&data).unwrap();
        assert_eq!(first.len(), crate::threads::VIEW_CAP);
        // Two ids remain listed; clear everything before they are looked up.
        store.clear("box").unwrap();
        store.clear("other").unwrap();
        let (rest, _) = read_scan(&mut stream).await;
        assert!(rest.is_empty(), "removed before lookup: {rest:?}");
        // The receipt buffered while connecting still arrives after the scan.
        let (event, data) = stream.next().await.unwrap();
        assert_eq!(event, ARRIVAL);
        assert!(data.contains(r#""id":"racer""#), "{data}");
    }

    /// A scan ends only when its id list is exhausted, never at a chunk
    /// whose ids were all removed before lookup: a chunk keeps resolving
    /// ids until it holds `VIEW_CAP` rows or none are left. Here a full
    /// chunk's worth of listed mail is removed between two frames, and the
    /// mail listed after it still arrives. The test reads the order the
    /// scan will use from the same walk of the unchanged index, and checks
    /// that reading against the first chunk before it relies on it.
    #[tokio::test]
    async fn a_scan_skips_a_removed_chunk_and_goes_on() {
        let store = Arc::new(Store::new(0));
        let cap = crate::threads::VIEW_CAP;
        for i in 0..2 * cap + 50 {
            store
                .insert(stamped(&format!("m-{i:04}"), "box", i as i64))
                .unwrap();
        }
        let order = store.retained_ids();
        let (_stop, shutdown) = quiet_shutdown();
        let stream = store_feed_events(store.clone(), store.subscribe_all(), shutdown);
        tokio::pin!(stream);
        assert_eq!(stream.next().await.unwrap().0, BEGIN);
        let (event, data) = stream.next().await.unwrap();
        assert_eq!(event, ROWS);
        let rows: Vec<serde_json::Value> = serde_json::from_str(&data).unwrap();
        let first: Vec<String> = rows
            .iter()
            .map(|row| row["id"].as_str().unwrap().to_string())
            .collect();
        assert_eq!(first.as_slice(), &order[..cap], "the scan's own order");
        for id in &order[cap..2 * cap] {
            assert!(store.delete(id).unwrap(), "{id} was stored");
        }
        let (rest, sizes) = read_scan(&mut stream).await;
        assert_eq!(rest.as_slice(), &order[2 * cap..]);
        assert_eq!(sizes, [50]);
    }

    /// A receiver that falls behind starts a fresh scan with the same
    /// receiver: `begin` says `lag` and the scan carries the mail the
    /// missed notifications were about, recomputed from the store.
    #[tokio::test]
    async fn a_lagged_receiver_gets_a_fresh_scan() {
        let store = Arc::new(Store::new(0));
        let (tx, rx) = broadcast::channel(1);
        let (_stop, shutdown) = quiet_shutdown();
        let stream = store_feed_events(store.clone(), rx, shutdown);
        tokio::pin!(stream);
        assert_eq!(stream.next().await.unwrap().0, BEGIN);
        assert_eq!(read_scan(&mut stream).await.0, Vec::<String>::new());
        store.insert(stamped("lag-1", "a", 1)).unwrap();
        store.insert(stamped("lag-2", "b", 2)).unwrap();
        for id in ["wake-1", "wake-2"] {
            tx.send(Arc::new(email(id, "a", "to@x.io"))).unwrap();
        }
        let begin = stream.next().await.unwrap();
        assert_eq!(
            begin,
            (BEGIN.to_string(), r#"{"reason":"lag"}"#.to_string())
        );
        let (mut ids, _) = read_scan(&mut stream).await;
        ids.sort();
        assert_eq!(ids, ["lag-1", "lag-2"]);
        // The receiver kept going: the newest notification is still queued.
        let (event, data) = stream.next().await.unwrap();
        assert_eq!(event, ARRIVAL);
        assert!(data.contains("wake-2"), "{data}");
    }

    /// A closed receiver ends the stream after the scan (an injected
    /// channel: the store's own sender lives as long as the store).
    #[tokio::test]
    async fn a_closed_store_receiver_ends_the_stream() {
        let (tx, rx) = broadcast::channel(4);
        drop(tx);
        let (_stop, shutdown) = quiet_shutdown();
        let stream = store_feed_events(Arc::new(Store::new(0)), rx, shutdown);
        tokio::pin!(stream);
        assert_eq!(stream.next().await.unwrap().0, BEGIN);
        read_scan(&mut stream).await;
        assert!(stream.next().await.is_none());
    }

    /// A stop signal ends a waiting feed, and ends a scan between chunks
    /// without sending the rest of it.
    #[tokio::test]
    async fn a_stop_ends_the_store_feed_waiting_or_scanning() {
        let store = Arc::new(Store::new(0));
        let (stop, shutdown) = watch::channel(false);
        let waiting = store_feed_events(store.clone(), store.subscribe_all(), shutdown);
        tokio::pin!(waiting);
        assert_eq!(waiting.next().await.unwrap().0, BEGIN);
        read_scan(&mut waiting).await;
        stop.send(true).unwrap();
        assert!(waiting.next().await.is_none());

        store.insert(stamped("held", "box", 1)).unwrap();
        let (stop, shutdown) = watch::channel(false);
        let scanning = store_feed_events(store.clone(), store.subscribe_all(), shutdown);
        tokio::pin!(scanning);
        assert_eq!(scanning.next().await.unwrap().0, BEGIN);
        drop(stop);
        assert!(scanning.next().await.is_none(), "no row after the stop");
    }

    /// One accepted mail over real SMTP; the stored id the `250` names.
    async fn smtp_mail(addr: std::net::SocketAddr, subject: &str) -> String {
        use tokio::io::{AsyncBufReadExt, AsyncWriteExt};
        let (read, mut write) = tokio::net::TcpStream::connect(addr)
            .await
            .unwrap()
            .into_split();
        let mut read = tokio::io::BufReader::new(read);
        let mut line = String::new();
        let mut steps = vec![
            String::new(),
            "HELO feed\r\n".into(),
            "MAIL FROM:<s@x.io>\r\n".into(),
            "RCPT TO:<r@x.io>\r\n".into(),
            "DATA\r\n".into(),
            format!("Subject: {subject}\r\n\r\nbody\r\n.\r\n"),
        ];
        for step in steps.drain(..) {
            write.write_all(step.as_bytes()).await.unwrap();
            line.clear();
            read.read_line(&mut line).await.unwrap();
            assert!(line.as_bytes()[0] < b'4', "{line}");
        }
        line.split_whitespace().last().unwrap().to_string()
    }

    /// The next server-sent frame from a raw HTTP/1.1 stream: chunk sizes
    /// and blank lines are skipped, `event:` names the frame and `data:`
    /// completes it (this route always sends single-line data). A frame
    /// that never comes fails the test instead of hanging it.
    async fn wire_frame<R: tokio::io::AsyncBufRead + Unpin>(read: &mut R) -> Frame {
        use tokio::io::AsyncBufReadExt;
        let mut event = String::new();
        loop {
            let mut line = String::new();
            tokio::time::timeout(
                std::time::Duration::from_secs(10),
                read.read_line(&mut line),
            )
            .await
            .expect("a feed frame within ten seconds")
            .unwrap();
            let line = line.trim_end();
            if let Some(name) = line.strip_prefix("event:") {
                event = name.trim().to_string();
            } else if let Some(data) = line.strip_prefix("data:") {
                return (event, data.trim().to_string());
            }
        }
    }

    /// Decision 0148 §2 over real SMTP and HTTP, deterministically: the
    /// feed subscribes when the request is answered, before its scan; the
    /// scan is then held at its gate while four mails are accepted over
    /// SMTP into a firehose that holds two. Released, the scan carries all
    /// four (mail sent while the client was connecting is delivered), the
    /// receiver reports the lag, and the repair is a fresh scan of the
    /// store — again all four — before the two notifications still queued
    /// arrive.
    #[tokio::test]
    async fn a_lagged_wire_feed_is_repaired_by_a_fresh_scan() {
        use tokio::io::AsyncWriteExt;
        crate::store::FIREHOSE_CAP_SEAM.with(|cap| cap.set(Some(2)));
        let cfg = crate::config::Config {
            smtp_listen: "127.0.0.1:0".into(),
            http_listen: "127.0.0.1:0".into(),
            pop3_listen: "127.0.0.1:0".into(),
            mailslurper_listen: None,
            max_per_inbox: 0,
            data_file: None,
            tls_cert: None,
            tls_key: None,
            smtp: Default::default(),
            pop3_idle_timeout: crate::pop3::DEFAULT_IDLE_TIMEOUT,
            dns_policy: None,
            link_reachability: crate::deliverability::LinkReachability::Off,
        };
        let srv = crate::run_on(&cfg).await.unwrap();
        crate::store::FIREHOSE_CAP_SEAM.with(|cap| cap.set(None));
        let held = srv
            .store
            .scan_gate()
            .acquire_many_owned(crate::store::SCAN_JOBS as u32)
            .await
            .unwrap();
        let (read, mut write) = tokio::net::TcpStream::connect(srv.http_addr)
            .await
            .unwrap()
            .into_split();
        let request = format!(
            "GET /api/v1/feed HTTP/1.1\r\nHost: {}\r\n\r\n",
            srv.http_addr
        );
        write.write_all(request.as_bytes()).await.unwrap();
        let mut read = tokio::io::BufReader::new(read);
        let begin = (BEGIN.to_string(), r#"{"reason":"initial"}"#.to_string());
        assert_eq!(wire_frame(&mut read).await, begin);
        let mut sent = Vec::new();
        for n in 0..4 {
            sent.push(smtp_mail(srv.smtp_addr, &format!("held {n}")).await);
        }
        drop(held);
        let mut want = sent.clone();
        want.sort();
        let mut scans = Vec::new();
        for reason in ["initial", "lag"] {
            if reason == "lag" {
                let lag = (BEGIN.to_string(), r#"{"reason":"lag"}"#.to_string());
                assert_eq!(wire_frame(&mut read).await, lag);
            }
            let (event, data) = wire_frame(&mut read).await;
            assert_eq!(event, ROWS, "{data}");
            let rows: Vec<serde_json::Value> = serde_json::from_str(&data).unwrap();
            let mut ids: Vec<String> = rows
                .iter()
                .map(|row| row["id"].as_str().unwrap().to_string())
                .collect();
            ids.sort();
            scans.push(ids);
            assert_eq!(
                wire_frame(&mut read).await,
                (END.to_string(), "{}".to_string())
            );
        }
        assert_eq!(scans, [want.clone(), want]);
        for id in &sent[2..] {
            let (event, data) = wire_frame(&mut read).await;
            assert_eq!(event, ARRIVAL, "{data}");
            assert!(data.contains(&format!(r#""id":"{id}""#)), "{data}");
        }
        drop((read, write));
        srv.stop().await;
    }

    #[tokio::test]
    async fn the_store_wire_stream_yields_events() {
        let store = Arc::new(Store::new(0));
        let (_stop, shutdown) = quiet_shutdown();
        let stream = store_feed_stream(store, shutdown);
        tokio::pin!(stream);
        assert!(stream.as_mut().next().await.unwrap().is_ok());
    }

    #[tokio::test]
    async fn the_wire_stream_yields_a_frame_per_feed_frame() {
        let store = Arc::new(Store::new(0));
        let (_shutdown_tx, shutdown_rx) = quiet_shutdown();
        let stream = feed_stream(store, "box".into(), shutdown_rx);
        tokio::pin!(stream);
        // Infallible by construction; the exact wire bytes are an e2e
        // concern (asserted over real HTTP in tests/ui.rs).
        assert!(stream.as_mut().next().await.unwrap().is_ok());
    }
}
