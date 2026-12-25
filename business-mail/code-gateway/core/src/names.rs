//! Names that a request may use, and the code. Each has one accepted form, and none is repaired.

use std::fmt;

/// The longest accepted mailbox name.
const MAX_MAILBOX: usize = 128;

/// The name of one mailbox. Lowercase letters, digits and `.`, `_`, `-`, `+`, `@`.
///
/// A name is not folded or trimmed: another spelling is refused, so one mailbox has one name.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MailboxName(String);

impl MailboxName {
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let accepted = |byte: u8| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || b"._-+@".contains(&byte)
        };
        let fits = (1..=MAX_MAILBOX).contains(&text.len());
        // A name of dots alone could be read as a step in a path.
        let named = text.bytes().any(|byte| byte != b'.');
        (fits && named && text.bytes().all(accepted)).then(|| Self(text.into()))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The ID of one message: a UUID in lowercase with hyphens.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MessageId(String);

impl MessageId {
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let accepted = |(at, byte): (usize, u8)| match at {
            8 | 13 | 18 | 23 => byte == b'-',
            _ => byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte),
        };
        (text.len() == 36 && text.bytes().enumerate().all(accepted)).then(|| Self(text.into()))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// One code: 4 to 10 ASCII digits. Its debug form does not show it.
#[derive(Clone, PartialEq, Eq)]
pub struct Code(String);

impl Code {
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let digits = text.bytes().all(|byte| byte.is_ascii_digit());
        ((4..=10).contains(&text.len()) && digits).then(|| Self(text.into()))
    }

    /// The code of a message that has exactly one distinct code. A list with an entry that is no
    /// code gives none, since what it holds is then not what this gateway expects.
    #[must_use]
    pub fn only(codes: &[String]) -> Option<Self> {
        let (first, others) = codes.split_first()?;
        others
            .iter()
            .all(|other| other == first)
            .then(|| Self::parse(first))?
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Code(..)")
    }
}
