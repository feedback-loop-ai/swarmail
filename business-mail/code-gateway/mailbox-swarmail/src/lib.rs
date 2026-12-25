//! The gateway's [`Mailbox`] over the published HTTP interface of an unmodified Swarmail.
//!
//! One message is read with `GET /api/v1/messages/{id}`. The arrivals come from the store-wide stream
//! `GET /api/v1/feed`, which starts with a scan of everything that is stored. After an outage the
//! next scan shows what was missed.
//!
//! Swarmail's replies hold whole messages. This crate keeps the ID, the mailbox and the codes of one,
//! and puts nothing of a reply into an error or a log.

mod feed;
mod frames;

use std::fmt;
use std::net::SocketAddr;
use std::time::{Duration, Instant};

use code_gateway_core::{Arrival, Down, Mailbox, MessageId, StoredMessage};
use reqwest::{Client, StatusCode, redirect};
use serde::Deserialize;
use tokio::runtime::{Builder, Runtime};

use feed::Feed;

/// How long one read of a message may take.
const READ_TIME: Duration = Duration::from_secs(10);
/// How long the start may take, until the first scan is complete.
const START_TIME: Duration = Duration::from_secs(10);
/// The longest accepted reply for one message. A longer one counts as an outage.
const MAX_REPLY: usize = 64 << 20;

/// Why there is no adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartError {
    /// The address is not on loopback. This version speaks plain HTTP and goes no further.
    NotLoopback,
    /// The client or its thread could not be made.
    Client,
    /// Swarmail did not give a complete first scan in time.
    NoAnswer,
}

impl fmt::Display for StartError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NotLoopback => "the address of the mail server is not on loopback",
            Self::Client => "the client of the mail server could not be made",
            Self::NoAnswer => "the mail server did not answer in time",
        })
    }
}

impl std::error::Error for StartError {}

/// The mailboxes of one Swarmail. Use it outside of an async runtime, since its calls block.
pub struct SwarmailMailbox {
    base: String,
    client: Client,
    runtime: Runtime,
    feed: Feed,
    started: bool,
}

/// What is kept of one message.
#[derive(Deserialize)]
struct Message {
    id: String,
    inbox: String,
    #[serde(default)]
    codes: Vec<String>,
}

impl SwarmailMailbox {
    /// Connects to the HTTP address of a Swarmail and waits for its first scan.
    ///
    /// # Errors
    ///
    /// See [`StartError`].
    pub fn connect(address: SocketAddr) -> Result<Self, StartError> {
        if !address.ip().is_loopback() {
            return Err(StartError::NotLoopback);
        }
        let base = format!("http://{address}/api/v1");
        let runtime = Builder::new_current_thread().enable_all().build();
        let runtime = runtime.map_err(|_| StartError::Client)?;
        let feed = Feed::start(format!("{base}/feed")).ok_or(StartError::Client)?;
        let mailbox = Self {
            base,
            client: client().ok_or(StartError::Client)?,
            runtime,
            feed,
            started: false,
        };
        let deadline = Instant::now() + START_TIME;
        while !mailbox.is_connected() {
            if Instant::now() >= deadline {
                return Err(StartError::NoAnswer);
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        Ok(mailbox)
    }

    /// Whether the stream of arrivals is open and its scan complete.
    #[must_use]
    pub fn is_connected(&self) -> bool {
        self.feed.is_connected()
    }

    /// Whether the stream has shown this message.
    #[must_use]
    pub fn has_seen(&self, message: &MessageId) -> bool {
        self.feed.has_seen(message)
    }

    async fn fetch(&self, id: &MessageId) -> Result<Option<StoredMessage>, Down> {
        let url = format!("{}/messages/{}", self.base, id.as_str());
        let mut reply = self.client.get(url).send().await.map_err(|_| Down)?;
        match reply.status() {
            StatusCode::OK => {}
            StatusCode::NOT_FOUND => return Ok(None),
            _ => return Err(Down),
        }
        let mut body = Vec::new();
        while let Some(chunk) = reply.chunk().await.map_err(|_| Down)? {
            if body.len() + chunk.len() > MAX_REPLY {
                return Err(Down);
            }
            body.extend_from_slice(&chunk);
        }
        let message: Message = serde_json::from_slice(&body).map_err(|_| Down)?;
        if message.id != id.as_str() {
            return Err(Down);
        }
        Ok(Some(StoredMessage {
            mailbox: message.inbox,
            codes: message.codes,
        }))
    }
}

/// A client that follows no redirect and uses no proxy from the environment.
fn client() -> Option<Client> {
    let client = Client::builder()
        .no_proxy()
        .redirect(redirect::Policy::none());
    client.build().ok()
}

impl Mailbox for SwarmailMailbox {
    fn message(&self, id: &MessageId) -> Result<Option<StoredMessage>, Down> {
        self.runtime
            .block_on(async { tokio::time::timeout(READ_TIME, self.fetch(id)).await })
            .unwrap_or(Err(Down))
    }

    fn arrivals(&mut self) -> Result<Vec<Arrival>, Down> {
        let arrivals = self.feed.take()?;
        // What came between the first scan and this call is older than the observation.
        let started = std::mem::replace(&mut self.started, true);
        Ok(if started { arrivals } else { Vec::new() })
    }
}
