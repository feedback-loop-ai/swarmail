//! Reads the frames of an event stream, and of each frame only what an arrival needs.

use code_gateway_core::{Arrival, MessageId};
use serde::Deserialize;

/// The longest accepted line. A scan sends its rows in chunks far below it.
const MAX_LINE: usize = 16 << 20;

/// The stream does not have the form that Swarmail publishes.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Malformed;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Frame {
    /// A scan of everything that is stored begins.
    Begin,
    Rows(Vec<Row>),
    /// The scan is complete.
    End,
    Arrival(Row),
}

/// What is kept of a message's summary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Row {
    pub(crate) received_ms: i64,
    pub(crate) arrival: Arrival,
}

#[derive(Deserialize)]
struct Summary {
    id: String,
    inbox: String,
    received_ms: i64,
}

impl TryFrom<Summary> for Row {
    type Error = Malformed;

    fn try_from(summary: Summary) -> Result<Self, Malformed> {
        Ok(Self {
            received_ms: summary.received_ms,
            arrival: Arrival {
                mailbox: summary.inbox,
                message: MessageId::parse(&summary.id).ok_or(Malformed)?,
            },
        })
    }
}

/// Collects bytes into frames.
#[derive(Default)]
pub(crate) struct Frames {
    line: Vec<u8>,
    event: String,
    data: String,
}

impl Frames {
    /// Takes the next bytes of the stream and gives the frames that they complete.
    pub(crate) fn push(&mut self, bytes: &[u8]) -> Result<Vec<Frame>, Malformed> {
        let mut frames = Vec::new();
        for part in bytes.split_inclusive(|byte| *byte == b'\n') {
            if self.line.len() + part.len() > MAX_LINE {
                return Err(Malformed);
            }
            self.line.extend_from_slice(part);
            if self.line.last() == Some(&b'\n') {
                let line = std::mem::take(&mut self.line);
                let line = std::str::from_utf8(&line).map_err(|_| Malformed)?;
                frames.extend(self.line(line.trim_end_matches(['\r', '\n']))?);
            }
        }
        Ok(frames)
    }

    fn line(&mut self, line: &str) -> Result<Option<Frame>, Malformed> {
        if line.is_empty() {
            let (event, data) = (
                std::mem::take(&mut self.event),
                std::mem::take(&mut self.data),
            );
            return frame(&event, &data);
        }
        let (field, value) = line.split_once(':').unwrap_or((line, ""));
        let value = value.strip_prefix(' ').unwrap_or(value);
        match field {
            "event" => self.event = value.into(),
            "data" => self.data.push_str(value),
            // Comments keep the connection alive, and other fields say nothing about mail.
            _ => {}
        }
        Ok(None)
    }
}

fn frame(event: &str, data: &str) -> Result<Option<Frame>, Malformed> {
    Ok(Some(match event {
        "begin" => Frame::Begin,
        "rows" => {
            let rows: Vec<Summary> = serde_json::from_str(data).map_err(|_| Malformed)?;
            let rows = rows.into_iter().map(Row::try_from);
            Frame::Rows(rows.collect::<Result<_, _>>()?)
        }
        "end" => Frame::End,
        "arrival" => {
            let row: Summary = serde_json::from_str(data).map_err(|_| Malformed)?;
            Frame::Arrival(row.try_into()?)
        }
        _ => return Ok(None),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "00000000-0000-7000-8000-000000000001";

    fn summary() -> String {
        format!(r#"{{"id":"{ID}","inbox":"alpha","received_ms":7,"subject":"witness"}}"#)
    }

    fn row() -> Row {
        let message = MessageId::parse(ID).expect("an ID");
        Row {
            received_ms: 7,
            arrival: Arrival {
                mailbox: "alpha".into(),
                message,
            },
        }
    }

    #[test]
    fn frames_are_read_whatever_the_cuts() {
        let one = summary();
        let text = format!(
            "event: begin\ndata: {{}}\n\n:\n\nevent: rows\r\ndata: [{one}]\r\n\r\n\
             event: end\ndata: {{}}\n\nevent: other\ndata: x\n\nevent: arrival\ndata: {one}\n\n"
        );
        let expected = [
            Frame::Begin,
            Frame::Rows(vec![row()]),
            Frame::End,
            Frame::Arrival(row()),
        ];
        for size in [1, 7, text.len()] {
            let mut frames = Frames::default();
            let read = text.as_bytes().chunks(size).map(|part| frames.push(part));
            let read: Result<Vec<_>, _> = read.collect();
            assert_eq!(read.expect("well formed").concat_all(), expected, "{size}");
        }
    }

    trait Concat {
        fn concat_all(self) -> Vec<Frame>;
    }

    impl Concat for Vec<Vec<Frame>> {
        fn concat_all(self) -> Vec<Frame> {
            self.into_iter().flatten().collect()
        }
    }

    #[test]
    fn a_stream_of_another_form_is_refused() {
        for text in [
            "event: arrival\ndata: {}\n\n",
            "event: rows\ndata: {}\n\n",
            "event: arrival\ndata: {\"id\":\"1\",\"inbox\":\"a\",\"received_ms\":1}\n\n",
        ] {
            assert_eq!(
                Frames::default().push(text.as_bytes()),
                Err(Malformed),
                "{text}"
            );
        }
        assert_eq!(Frames::default().push(b"data: \xff\n"), Err(Malformed));
        let long = vec![b'a'; MAX_LINE + 1];
        assert_eq!(Frames::default().push(&long), Err(Malformed));
    }
}
