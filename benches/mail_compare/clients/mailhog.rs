//! MailHog's API v2, cited from the captured Swagger document
//! (`sources/mailhog/mailhog-swagger.json`): `GET /api/v2/messages` and
//! `GET /api/v2/search?kind=to|from|containing`. The pinned executable
//! answers with `items` where the document says `messages`; the client reads
//! what the executable sends, as the wire driver and the 0129 adapter do.
//! Listing and search stay on API v2.
//!
//! The read and the mutations are API v1's, cited from the tagged
//! `docs/APIv1.md` (`sources/mailhog/mailhog-apiv1.md`, captured for #431)
//! and the routes the vendored server registers (`mailhog-server-api-v1.go`).
//! `GET /api/v1/messages/{id}` returns one message including its content:
//! the handler loads the requested id and marshals what it loaded, so `get`
//! is one bounded, bodyless request (`by_id`), and the extractions time that
//! same read plus the frozen extractor. The decoded `ID` must be the id
//! asked for, checked here before the shared dispatch names the result by
//! the requested id: a reply naming another message, even one carrying
//! identical content, is [`OpError::WrongId`], a `wrong_result` row. The
//! memory store's `Load` answers an id it does not hold with no message
//! (`null`, status 200), which is no message and so `malformed`.
//!
//! A bodyless `DELETE /api/v1/messages/{id}` deletes one message and a
//! bodyless `DELETE /api/v1/messages` deletes all of them, each documented to
//! return 200. MailHog documents no per-recipient clear, so its clear's scope
//! is the whole store.

use super::{
    Capability, Cite, ClearScope, Conn, Fetched, Method, OpError, Operation, Page, Paging, Spend,
    Summary, escape, id_text, mime, scan, segment, supported,
};
use serde_json::Value;
use tokio::time::Instant;

pub const PAGE: u32 = 250;
const DOC: &str = "mailhog-swagger.json";
const SEARCH: Cite = Cite {
    doc: DOC,
    needle: "\"/api/v2/search\"",
};
const KINDS: Cite = Cite {
    doc: DOC,
    needle: "\"containing\"",
};
const V1: &str = "mailhog-apiv1.md";
const SERVER: &str = "mailhog-server-api-v1.go";
const READ: [Cite; 3] = [
    Cite {
        doc: V1,
        needle: "### GET /api/v1/messages/{ message_id }\n\nReturns an individual message including message content",
    },
    Cite {
        doc: SERVER,
        needle: "r.Path(conf.WebPath + \"/api/v1/messages/{id}\").Methods(\"GET\").HandlerFunc(apiv1.message)",
    },
    Cite {
        doc: SERVER,
        needle: "message, err := apiv1.config.Storage.Load(id)",
    },
];
const DELETED_200: Cite = Cite {
    doc: V1,
    needle: "Returns a ```200``` response code if message deletion was successful.",
};
const DELETE_ONE: [Cite; 3] = [
    Cite {
        doc: V1,
        needle: "### DELETE /api/v1/messages/{ message_id }\n\nDelete an individual message",
    },
    DELETED_200,
    Cite {
        doc: SERVER,
        needle: "r.Path(conf.WebPath + \"/api/v1/messages/{id}\").Methods(\"DELETE\").HandlerFunc(apiv1.delete_one)",
    },
];
const DELETE_ALL: [Cite; 3] = [
    Cite {
        doc: V1,
        needle: "### DELETE /api/v1/messages\n\nDeletes all messages",
    },
    DELETED_200,
    Cite {
        doc: SERVER,
        needle: "r.Path(conf.WebPath + \"/api/v1/messages\").Methods(\"DELETE\").HandlerFunc(apiv1.delete_all)",
    },
];

pub fn capability(op: Operation) -> Capability {
    match op {
        Operation::List | Operation::Search => supported(
            Method::ServerFilter,
            &["GET /api/v2/search?kind=to&query&start&limit"],
            &[SEARCH, KINDS],
        ),
        Operation::Get => supported(Method::ById, &["GET /api/v1/messages/{id}"], &READ),
        Operation::Delete => {
            supported(Method::ById, &["DELETE /api/v1/messages/{id}"], &DELETE_ONE)
        }
        Operation::Clear => Capability::Supported {
            method: Method::ById,
            routes: vec!["DELETE /api/v1/messages"],
            cites: DELETE_ALL.to_vec(),
            scope: Some(ClearScope::All),
        },
        _ => Capability::NotInspected {
            why: "derived elsewhere",
        },
    }
}

/// The first header value as MailHog's `Content.Headers` keeps it.
fn header<'a>(m: &'a Value, name: &str) -> Option<&'a str> {
    m.get("Content")?
        .get("Headers")?
        .get(name)?
        .get(0)?
        .as_str()
}

pub fn decode_page(v: &Value, start: u64) -> Option<Page> {
    if v.get("start")?.as_u64()? != start {
        return None;
    }
    let total = v.get("total")?.as_u64()?;
    let items = v
        .get("items")?
        .as_array()?
        .iter()
        .map(|m| {
            Some(Summary {
                id: id_text(m.get("ID")?)?,
                to: header(m, "To")?
                    .split(',')
                    .map(super::bare)
                    .filter(|a| !a.is_empty())
                    .collect(),
                subject: header(m, "Subject").unwrap_or_default().to_owned(),
            })
        })
        .collect::<Option<Vec<_>>>()?;
    Some((total, items))
}

pub async fn to(
    c: &Conn,
    scope: &super::Scope,
    deadline: Instant,
    spend: &mut Spend,
) -> Result<Vec<Summary>, OpError> {
    let q = escape(&scope.address);
    scan(
        c,
        Paging::Offset { size: PAGE },
        |start, _, size| format!("/api/v2/search?kind=to&query={q}&start={start}&limit={size}"),
        decode_page,
        deadline,
        spend,
    )
    .await
}

pub async fn all(c: &Conn, deadline: Instant, spend: &mut Spend) -> Result<Vec<Summary>, OpError> {
    scan(
        c,
        Paging::Offset { size: PAGE },
        |start, _, size| format!("/api/v2/messages?start={start}&limit={size}"),
        decode_page,
        deadline,
        spend,
    )
    .await
}

/// The item's raw message, read by the shared MIME reader.
pub fn decode_item(m: &Value) -> Option<Fetched> {
    let raw = m.get("Raw")?.get("Data")?.as_str()?;
    let p = mime::parse(raw.as_bytes())?;
    Some(Fetched {
        id: id_text(m.get("ID")?)?,
        subject: p.subject,
        from: p.from,
        to: p.to,
        text: p.text,
        html: p.html,
        codes: None,
        links: None,
    })
}

/// One message by id (`GET /api/v1/messages/{id}`, no body): the id is one
/// encoded path segment, and only a 200 whose decoded `ID` is that id
/// succeeds. One request, whatever the reply: a failure is never retried
/// through a listing.
pub async fn get(
    c: &Conn,
    id: &str,
    deadline: Instant,
    spend: &mut Spend,
) -> Result<Fetched, OpError> {
    let v = c
        .get_json(
            &format!("/api/v1/messages/{}", segment(id)?),
            deadline,
            spend,
        )
        .await?;
    let f = decode_item(&v).ok_or(OpError::Malformed)?;
    if f.id != id {
        return Err(OpError::WrongId);
    }
    Ok(f)
}

/// Delete one message by id (`DELETE /api/v1/messages/{id}`, no body): the
/// id is one encoded path segment, and only the documented 200 succeeds.
pub async fn delete(
    c: &Conn,
    id: &str,
    deadline: Instant,
    spend: &mut Spend,
) -> Result<(), OpError> {
    c.mutate(
        reqwest::Method::DELETE,
        &format!("/api/v1/messages/{}", segment(id)?),
        None,
        &[200],
        deadline,
        spend,
    )
    .await
}

/// Delete every message (`DELETE /api/v1/messages`, no body): the whole
/// store, the only clear MailHog documents. Only the documented 200
/// succeeds.
pub async fn clear(c: &Conn, deadline: Instant, spend: &mut Spend) -> Result<(), OpError> {
    c.mutate(
        reqwest::Method::DELETE,
        "/api/v1/messages",
        None,
        &[200],
        deadline,
        spend,
    )
    .await
}
