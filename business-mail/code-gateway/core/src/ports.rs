//! The two interfaces that the core needs, in the core's own words.

use std::fmt;

use crate::names::{MailboxName, MessageId};

/// What the program established about a connection before it read the request (G-05).
#[derive(Clone)]
pub struct Connection {
    /// The caller's name in the configuration of the gateway. Never fill it from a request.
    pub caller: String,
    /// The permission that the caller presented, unverified. Only an authority reads it.
    pub permission: String,
}

impl fmt::Debug for Connection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Connection")
            .field("caller", &self.caller)
            .finish_non_exhaustive()
    }
}

/// The product behind an interface could not answer, or gave no usable answer in time. The cause
/// belongs in the adapter's own log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Down;

/// The outcome of one judgment. Why something was refused is in the authority's record alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Judged<T> {
    /// The hand-over ran, and this is what it returned.
    HandedOver(T),
    Refused,
}

/// Judges who may read the code of a message.
///
/// The core never gets a yes that it could use later. It passes the hand-over as a call, and an
/// authority owes these rules, which the contract tests check:
///
/// - The hand-over runs at most once, only on a permit, and only after the decision is recorded.
/// - `open` runs at most once. If it gives nothing, the call is refused.
/// - Every refusal is recorded too.
/// - [`Down`] means that the hand-over has not run. Whether a decision is recorded, and a use
///   charged, is then unknown.
pub trait Authority {
    /// Names one registered wait.
    type Wait: Copy + Eq;

    /// Judges the read of one message.
    fn read<V, T>(
        &mut self,
        connection: &Connection,
        mailbox: &MailboxName,
        message: &MessageId,
        open: impl FnOnce() -> Option<V>,
        hand_over: impl FnOnce(V) -> T,
    ) -> Result<Judged<T>, Down>;

    /// Registers a wait for the messages of one mailbox, or refuses it. It hands nothing over.
    fn register(
        &mut self,
        connection: &Connection,
        mailbox: &MailboxName,
    ) -> Result<Judged<Self::Wait>, Down>;

    /// Judges one message for a registered wait, anew. A wait that has ended is refused, and that
    /// refusal alone needs no record.
    fn deliver<V, T>(
        &mut self,
        wait: Self::Wait,
        message: &MessageId,
        open: impl FnOnce() -> Option<V>,
        hand_over: impl FnOnce(V) -> T,
    ) -> Result<Judged<T>, Down>;

    /// Looks for revocations and expiries, and ends the waits that they concern. The program calls
    /// it at least once in each maximum revocation age.
    fn check(&mut self) -> Result<(), Down>;

    /// Ends a wait that is no longer needed. The core calls it for every wait that it registered. It
    /// is not an error if the wait has ended before, unless a fault of the authority ended it: then
    /// the wait may have missed a message, and this says so.
    fn end(&mut self, wait: Self::Wait) -> Result<(), Down>;
}

/// What a mailbox has stored for one message, as far as the core needs it.
#[derive(Clone, PartialEq, Eq)]
pub struct StoredMessage {
    /// The mailbox that holds it, as the store names it.
    pub mailbox: String,
    /// The codes stored when the message arrived.
    pub codes: Vec<String>,
}

impl fmt::Debug for StoredMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StoredMessage")
            .field("mailbox", &self.mailbox)
            .field("codes", &self.codes.len())
            .finish()
    }
}

/// A message that a mailbox has accepted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arrival {
    pub mailbox: String,
    pub message: MessageId,
}

/// Gives what a mail server has stored.
pub trait Mailbox {
    /// The stored message, or none if there is none with this ID.
    fn message(&self, id: &MessageId) -> Result<Option<StoredMessage>, Down>;

    /// The messages accepted since the last call, oldest first, without waiting. Each is given once.
    ///
    /// The first successful call starts the observation and gives nothing older. After an outage the
    /// next successful call also gives what arrived meanwhile.
    fn arrivals(&mut self) -> Result<Vec<Arrival>, Down>;
}
