//! MailSlurper's service API, for the official release, the source build and
//! Alkemio's image, each cited from its own captured documents: the route
//! registrations (`mailslurper-setup-services-listener.go`, where captured)
//! and the service controller, whose `GetMailCollection` reads the
//! `pageNumber` and `to` query parameters. Pages hold a fixed 50 items.
//!
//! Reads are judged per family (`api::documented_discrepancy`): MailSlurper
//! keeps one decoded body per message, v3's fidelity record documents that,
//! so one absent body part with everything else exact is `inexact_fidelity`,
//! and under the operator's 2026-11-18 ruling so is the one kept HTML body
//! with `rel="nofollow"` added to its anchors and the text part absent.
//! Anything else wrong is `wrong_result`. Whether the release listener's
//! `GET /mail/:id/messageraw` is a raw source is open for the operator
//! (#431); no measured operation reads it.
//!
//! Its only delete route prunes (`DeleteMailsAfterDate`): there is no delete
//! by id. The clear differs by product. For the official release and the
//! source build, release-1.15.0's archive members state the route whole
//! (#431): `DELETE /mail` binds `{"pruneCode": "all"}`, `all` is "All
//! emails", its cutoff is empty and the SQLite storage binds no date for an
//! empty cutoff; the reply is 200 with the decimal count deleted. The SQL
//! predicate itself is not captured, so every clear is judged by its
//! whole-store postcheck, never by the reply. Only the source build is
//! scheduled (the release does not start). Alkemio's image registers the
//! same route, but its prune codes, request and storage semantics live in
//! a `pkg/mailslurper` the image carries no source of, so its clear is
//! `not_inspected` and never sent.

use super::{
    Capability, Cite, ClearScope, Conn, Fetched, Method, OpError, Operation, Page, Paging, Scope,
    Spend, Summary, addresses, escape, id_text, mime, scan, segment, supported,
};
use serde_json::Value;
use tokio::time::Instant;

/// The server's fixed page size.
pub const PAGE: u32 = 50;

/// The citations of one MailSlurper product: its own document names.
fn docs(target: &str) -> (&'static str, Option<&'static str>) {
    match target {
        "alkemio-mailslurper" => ("alkemio-service-controller.go", None),
        _ => (
            "mailslurper-service-controller.go",
            Some("mailslurper-setup-services-listener.go"),
        ),
    }
}

pub fn capability(target: &str, op: Operation) -> Capability {
    let (controller, listener) = docs(target);
    let to = Cite {
        doc: controller,
        needle: "To:      context.QueryParam(\"to\"),",
    };
    let page = Cite {
        doc: controller,
        needle: "context.QueryParam(\"pageNumber\")",
    };
    let read = Cite {
        doc: controller,
        needle: "GET: /mail/{id}",
    };
    let prune = Cite {
        doc: controller,
        needle: "DeleteMailsAfterDate(startDate)",
    };
    let registered = |needle: &'static str| listener.map(|doc| Cite { doc, needle });
    match op {
        Operation::List | Operation::Search => supported(
            Method::ServerFilter,
            &["GET /mail?pageNumber&to"],
            &[to, page],
        ),
        Operation::Get => {
            let mut cites = vec![read];
            cites.extend(registered("service.GET(\"/mail/:id\""));
            Capability::Supported {
                method: Method::ById,
                routes: vec!["GET /mail/{id}"],
                cites,
                scope: None,
            }
        }
        Operation::Delete => {
            let mut cites = vec![prune];
            cites.extend(registered("service.DELETE(\"/mail\""));
            Capability::NotSupported {
                reason: "the only delete route prunes by date; no delete by id is registered",
                cites,
            }
        }
        Operation::Clear => match listener {
            Some(listener) => Capability::Supported {
                method: Method::ById,
                routes: vec!["DELETE /mail {\"pruneCode\":\"all\"}"],
                cites: vec![
                    Cite {
                        doc: listener,
                        needle: "service.DELETE(\"/mail\", serviceController.DeleteMail",
                    },
                    Cite {
                        doc: controller,
                        needle: "if err = ctx.Bind(&deleteMailRequest); err != nil {",
                    },
                    Cite {
                        doc: controller,
                        needle: "return context.String(http.StatusOK, strconv.Itoa(int(rowsDeleted)))",
                    },
                    Cite {
                        doc: "mailslurper-pkg-delete-mail-request.go",
                        needle: "PruneCode PruneCode `json:\"pruneCode\"",
                    },
                    Cite {
                        doc: "mailslurper-pkg-prune-options.go",
                        needle: "{PruneCode(\"all\"), \"All emails\"},",
                    },
                    Cite {
                        doc: "mailslurper-pkg-prune-code.go",
                        needle: "startDate := \"\"",
                    },
                    Cite {
                        doc: "mailslurper-pkg-s-q-lite-storage.go",
                        needle: "if len(startDate) > 0 {\n\t\tparameters = append(parameters, startDate)",
                    },
                ],
                scope: Some(ClearScope::All),
            },
            None => Capability::NotInspected {
                why: "the image registers DELETE /mail, but its prune codes, request and all-mail semantics live in a pkg/mailslurper the image carries no source of",
            },
        },
        _ => Capability::NotInspected {
            why: "derived elsewhere",
        },
    }
}

pub fn decode_page(v: &Value, start: u64) -> Option<Page> {
    if !start.is_multiple_of(u64::from(PAGE)) {
        return None;
    }
    let total = v.get("totalRecords")?.as_u64()?;
    // MailSlurper leaves `mailItems` out (or null) on an empty page.
    let items = match v.get("mailItems") {
        None | Some(Value::Null) => Vec::new(),
        Some(list) => list
            .as_array()?
            .iter()
            .map(|m| {
                Some(Summary {
                    id: id_text(m.get("id")?)?,
                    to: addresses(m.get("toAddresses")?, None)?,
                    subject: m.get("subject")?.as_str()?.to_owned(),
                })
            })
            .collect::<Option<Vec<_>>>()?,
    };
    Some((total, items))
}

pub async fn to(
    c: &Conn,
    scope: &Scope,
    deadline: Instant,
    spend: &mut Spend,
) -> Result<Vec<Summary>, OpError> {
    let q = escape(&scope.address);
    scan(
        c,
        Paging::Number { size: PAGE },
        |_, page, _| format!("/mail?pageNumber={page}&to={q}"),
        decode_page,
        deadline,
        spend,
    )
    .await
}

pub async fn all(c: &Conn, deadline: Instant, spend: &mut Spend) -> Result<Vec<Summary>, OpError> {
    scan(
        c,
        Paging::Number { size: PAGE },
        |_, page, _| format!("/mail?pageNumber={page}"),
        decode_page,
        deadline,
        spend,
    )
    .await
}

/// One stored item: its decoded fields. `TextBody` and `HTMLBody` where the
/// server filled them, else the one `body`, filed by what it is: a
/// `text/html` message's body is HTML, and so is a multipart's kept body
/// when it is markup — the pinned builds answer a `multipart/alternative`
/// with its HTML part alone in `body` and both named fields empty (host
/// probe, 2026-11-18). Any other body is text.
pub fn decode_message(v: &Value) -> Option<Fetched> {
    let s = |k: &str| v.get(k).and_then(Value::as_str).filter(|x| !x.is_empty());
    let (ctype, _) = mime::content_type(s("contentType").unwrap_or("text/plain"));
    let body = v.get("body")?.as_str()?.to_owned();
    let (mut text, mut html) = (
        s("TextBody").map(str::to_owned),
        s("HTMLBody").map(str::to_owned),
    );
    if text.is_none() && html.is_none() {
        let markup = body.trim_start().starts_with('<');
        match ctype.as_str() {
            "text/html" => html = Some(body),
            c if c.starts_with("multipart/") && markup => html = Some(body),
            _ => text = Some(body),
        }
    }
    Some(Fetched {
        id: id_text(v.get("id")?)?,
        subject: Some(v.get("subject")?.as_str()?.to_owned()),
        from: s("fromAddress").map(super::bare),
        to: addresses(v.get("toAddresses")?, None)?,
        text,
        html,
        codes: None,
        links: None,
    })
}

pub async fn get(
    c: &Conn,
    id: &str,
    deadline: Instant,
    spend: &mut Spend,
) -> Result<Fetched, OpError> {
    let v = c
        .get_json(&format!("/mail/{}", segment(id)?), deadline, spend)
        .await?;
    decode_message(&v).ok_or(OpError::Malformed)
}

/// The clear: `DELETE /mail` with `{"pruneCode":"all"}`, the option the
/// release lists as "All emails". Only the documented 200 succeeds, and its
/// body must be the decimal count of deleted rows the controller writes;
/// anything else is malformed, never a success.
pub async fn clear(c: &Conn, deadline: Instant, spend: &mut Spend) -> Result<(), OpError> {
    let (status, body) = c
        .call(
            reqwest::Method::DELETE,
            "/mail",
            Some(("application/json", br#"{"pruneCode":"all"}"#.to_vec())),
            deadline,
            spend,
        )
        .await?;
    if status != 200 {
        return Err(OpError::Status(status));
    }
    deleted_count(&body).map(|_| ()).ok_or(OpError::Malformed)
}

/// The controller's answer: `strconv.Itoa` of the deleted row count, ASCII
/// digits and nothing else.
pub fn deleted_count(body: &[u8]) -> Option<u64> {
    if body.is_empty() || !body.iter().all(u8::is_ascii_digit) {
        return None;
    }
    std::str::from_utf8(body).ok()?.parse().ok()
}
