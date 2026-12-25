//! The core of the code-only mail gateway.
//!
//! It turns a request into one code or one fixed refusal. Who may read is judged by an
//! [`Authority`], and what is stored comes from a [`Mailbox`]. Both are interfaces of this crate, and
//! no type of a product behind them appears here.

mod gateway;
mod names;
mod ports;
mod turns;

pub use gateway::{Answer, Gateway, Limits, Outlet, ReadRequest, WaitId, WaitRequest, WaitStart};
pub use names::{Code, MailboxName, MessageId};
pub use ports::{Arrival, Authority, Connection, Down, Judged, Mailbox, StoredMessage};
pub use turns::Turns;
