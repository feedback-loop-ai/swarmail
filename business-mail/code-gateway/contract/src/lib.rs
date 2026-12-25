//! What every [`Authority`] and every [`Mailbox`] owes the core, as tests that an adapter runs
//! against itself, and the doubles that the core's tests use. The doubles pass the same tests.
//!
//! Only development dependencies may name this crate: [`TestAuthority`] checks no signature (G-14).

mod authority;
mod doubles;
mod mailbox;

pub use authority::{AuthorityWorld, authority_contract};
pub use doubles::{TestAuthority, TestAuthorityWorld, TestMailbox, TestMailboxWorld};
pub use mailbox::{MailboxWorld, mailbox_contract};
