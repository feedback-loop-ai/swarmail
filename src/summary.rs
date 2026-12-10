//! The receipt summary of decision 0148 §3: the small, fixed set of stored
//! fields the live stream paints per row and the inbox wall paints per tile.
//!
//! Every field is read from what ingest already stored (decision 0005):
//! nothing here parses, extracts or analyses. Display strings are cut to a
//! fixed byte budget at a character boundary and say so, so a browser can
//! mark a shortened value and copy complete values only from the selected
//! message's own read. No body, raw bytes, hash, calendar detail or
//! analysis enters a summary.

use crate::model::Email;
use serde::Serialize;

/// The byte budget of one display string (decision 0148 §3).
pub const DISPLAY_BYTES: usize = 256;

/// How many codes and how many links a summary previews; the totals are
/// counted before this cut.
pub const PREVIEW_ITEMS: usize = 3;

/// A display string: at most [`DISPLAY_BYTES`] UTF-8 bytes of the stored
/// value, cut at a character boundary, with `truncated` saying whether the
/// stored value was longer.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Display {
    pub text: String,
    pub truncated: bool,
}

impl Display {
    /// The longest prefix of `value` within the budget that ends on a
    /// character boundary.
    pub fn of(value: &str) -> Display {
        let mut end = value.len().min(DISPLAY_BYTES);
        while !value.is_char_boundary(end) {
            end -= 1;
        }
        Display {
            text: value[..end].to_string(),
            truncated: end < value.len(),
        }
    }
}

/// The first [`PREVIEW_ITEMS`] stored entries of a list, in stored order,
/// and how many entries the list held.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Preview {
    pub total: usize,
    pub items: Vec<Display>,
}

impl Preview {
    fn of(values: &[String]) -> Preview {
        Preview {
            total: values.len(),
            items: values
                .iter()
                .take(PREVIEW_ITEMS)
                .map(|value| Display::of(value))
                .collect(),
        }
    }
}

/// One retained receipt, as the stream and the wall see it (decision 0148
/// §3). The member set is closed: exactly these ten.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MailSummary {
    pub id: String,
    pub inbox: String,
    pub received_ms: i64,
    pub size: u64,
    pub sender: Option<Display>,
    pub subject: Option<Display>,
    pub codes: Preview,
    pub links: Preview,
    /// `null` when the attachment list is unknown (a row stored before the
    /// list existed), `0` when it is known empty.
    pub attachment_count: Option<u64>,
    /// The first listed part's filename, its content type when it has no
    /// filename, `null` when there is no known part or neither label.
    pub first_attachment: Option<Display>,
}

impl From<&Email> for MailSummary {
    fn from(email: &Email) -> MailSummary {
        let first = email
            .attachments
            .as_ref()
            .and_then(|list| list.parts.first());
        MailSummary {
            id: email.id.clone(),
            inbox: email.inbox.clone(),
            received_ms: email.received_ms,
            size: email.size,
            sender: email.from.as_ref().map(|from| Display::of(&from.address)),
            subject: email.subject.as_deref().map(Display::of),
            codes: Preview::of(&email.codes),
            links: Preview::of(&email.links),
            attachment_count: email.attachments.as_ref().map(|list| list.total),
            first_attachment: first
                .and_then(|part| part.filename.as_deref().or(part.content_type.as_deref()))
                .map(Display::of),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Attachment, AttachmentList, EmailAddress};
    use crate::store::email;

    fn part(filename: Option<&str>, content_type: Option<&str>) -> Attachment {
        Attachment {
            filename: filename.map(String::from),
            content_type: content_type.map(String::from),
            size: 3,
            sha256: String::new(),
            stored: false,
            ics: None,
            content: None,
        }
    }

    fn with_parts(parts: Vec<Attachment>, total: u64) -> Email {
        let mut mail = email("m", "box", "to@x.io");
        mail.attachments = Some(AttachmentList {
            total,
            parts,
            labels_only: false,
        });
        mail
    }

    /// A value within the budget is whole; one over it is cut back to the
    /// last character boundary, never into a multi-byte character.
    #[test]
    fn a_display_string_is_cut_at_a_character_boundary() {
        assert_eq!(
            Display::of("short"),
            Display {
                text: "short".into(),
                truncated: false
            }
        );
        let exact = "a".repeat(DISPLAY_BYTES);
        assert!(!Display::of(&exact).truncated);
        // 255 ASCII bytes then a 3-byte character: byte 256 falls inside it.
        let straddle = format!("{}€tail", "a".repeat(DISPLAY_BYTES - 1));
        let cut = Display::of(&straddle);
        assert!(cut.truncated);
        assert_eq!(cut.text, "a".repeat(DISPLAY_BYTES - 1));
        let wide = "€".repeat(200);
        let cut = Display::of(&wide);
        assert!(cut.truncated);
        assert!(cut.text.len() <= DISPLAY_BYTES);
        assert_eq!(cut.text.chars().count(), DISPLAY_BYTES / 3);
    }

    /// The member set is exactly the ten of decision 0148 §3, and a bare
    /// fixture — no sender, no codes, unknown attachments — reads as nulls
    /// and empty previews.
    #[test]
    fn the_summary_has_exactly_its_ten_members() {
        let mut mail = email("id-1", "box", "to@x.io");
        mail.subject = None;
        mail.received_ms = 42;
        mail.size = 7;
        mail.text = Some("body never enters".into());
        mail.raw = b"raw never enters".to_vec();
        let value = serde_json::to_value(MailSummary::from(&mail)).unwrap();
        assert_eq!(
            value,
            serde_json::json!({
                "id": "id-1",
                "inbox": "box",
                "received_ms": 42,
                "size": 7,
                "sender": null,
                "subject": null,
                "codes": {"total": 0, "items": []},
                "links": {"total": 0, "items": []},
                "attachment_count": null,
                "first_attachment": null,
            })
        );
    }

    /// Totals count every stored entry; the previews keep the first three
    /// in stored order, each cut to the budget.
    #[test]
    fn totals_precede_the_preview_cut() {
        let mut mail = email("id-2", "box", "to@x.io");
        mail.from = Some(EmailAddress {
            name: Some("Display Name".into()),
            address: "sender@x.io".into(),
        });
        mail.codes = vec![
            "111111".into(),
            "222222".into(),
            "333333".into(),
            "444444".into(),
        ];
        mail.links = vec!["https://a.example/1".into(), "x".repeat(300)];
        let summary = MailSummary::from(&mail);
        assert_eq!(summary.sender.unwrap().text, "sender@x.io");
        assert_eq!(summary.subject.unwrap().text, "hi");
        assert_eq!(summary.codes.total, 4);
        let codes: Vec<&str> = summary
            .codes
            .items
            .iter()
            .map(|c| c.text.as_str())
            .collect();
        assert_eq!(codes, ["111111", "222222", "333333"]);
        assert_eq!(summary.links.total, 2);
        assert!(!summary.links.items[0].truncated);
        assert!(summary.links.items[1].truncated);
        assert_eq!(summary.links.items[1].text.len(), DISPLAY_BYTES);
    }

    /// The attachment fields: a known empty list is zero with no label, the
    /// first part's filename wins, an unnamed part falls back to its type,
    /// a part with neither label is null, and a labels-only restore still
    /// counts.
    #[test]
    fn the_attachment_fields_follow_the_stored_list() {
        let empty = MailSummary::from(&with_parts(vec![], 0));
        assert_eq!(empty.attachment_count, Some(0));
        assert_eq!(empty.first_attachment, None);

        let named = MailSummary::from(&with_parts(
            vec![
                part(Some("report.pdf"), Some("application/pdf")),
                part(None, None),
            ],
            2,
        ));
        assert_eq!(named.attachment_count, Some(2));
        assert_eq!(named.first_attachment.unwrap().text, "report.pdf");

        let unnamed = MailSummary::from(&with_parts(vec![part(None, Some("text/calendar"))], 1));
        assert_eq!(unnamed.first_attachment.unwrap().text, "text/calendar");

        let bare = MailSummary::from(&with_parts(vec![part(None, None)], 1));
        assert_eq!(bare.attachment_count, Some(1));
        assert_eq!(bare.first_attachment, None);

        // The stored total stands even when fewer parts were listed.
        let mut restored = with_parts(vec![part(Some("old.txt"), None)], 9);
        restored.attachments.as_mut().unwrap().labels_only = true;
        let restored = MailSummary::from(&restored);
        assert_eq!(restored.attachment_count, Some(9));
        assert_eq!(restored.first_attachment.unwrap().text, "old.txt");
    }

    /// Hostile text is carried as data: the JSON string equals the stored
    /// value, escaped by the serializer, never interpreted.
    #[test]
    fn hostile_text_is_carried_as_data() {
        const IMG: &str = "<img src=x onerror=alert(1)>\"'&";
        let mut mail = email("id-3", "<b>box</b>", "to@x.io");
        mail.subject = Some(IMG.into());
        mail.codes = vec![IMG.into()];
        let json = serde_json::to_string(&MailSummary::from(&mail)).unwrap();
        let back: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(back["subject"]["text"], IMG);
        assert_eq!(back["codes"]["items"][0]["text"], IMG);
        assert_eq!(back["inbox"], "<b>box</b>");
        assert!(json.contains(r#"\"'&"#), "{json}");
    }
}
