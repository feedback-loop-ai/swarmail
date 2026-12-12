//! The UI: live inbox/thread views and every server-rendered page, plus the
//! JSON endpoints and SSE frames they are wired to. Everything below speaks
//! real protocol — raw SMTP for the mail, raw HTTP for the pages and feeds.

mod common;

use common::{SmtpConn, SseReader, http_get_text, http_head_text, http_json, smtp_send, start};
use std::collections::HashMap;

/// Seed one fixture mail into `inbox` (the default extractor path).
async fn seed(addr: std::net::SocketAddr, inbox: &str, body: &str) {
    let (st, _) = common::http_json(
        addr,
        "POST",
        &format!("/api/v1/inboxes/{inbox}/seed"),
        Some(body),
    )
    .await;
    assert_eq!(st, 200);
}

/// Send a mail over real SMTP with full control over its headers — the seed
/// endpoint cannot set Message-ID/References — AUTH PLAIN naming the inbox.
async fn send_headers(
    addr: std::net::SocketAddr,
    inbox: &str,
    headers: &[(&str, &str)],
    subject: &str,
) {
    let mut conn = SmtpConn::connect(addr).await;
    conn.send("EHLO swarmail-thread-test").await;
    conn.reply_multi().await;
    let plain = format!("\u{0}{inbox}\u{0}whatever");
    let b64 = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, plain);
    conn.send(&format!("AUTH PLAIN {b64}")).await;
    let reply = conn.reply().await;
    assert!(reply.starts_with("235"), "AUTH refused: {reply}");
    conn.send("MAIL FROM:<sender@x.io>").await;
    assert!(conn.reply().await.starts_with("250"));
    conn.send("RCPT TO:<rcpt@x.io>").await;
    assert!(conn.reply().await.starts_with("250"));
    let mut data = format!("From: sender@x.io\r\nTo: rcpt@x.io\r\nSubject: {subject}\r\n");
    for (name, value) in headers {
        data.push_str(&format!("{name}: {value}\r\n"));
    }
    data.push_str("\r\nbody\r\n");
    let reply = conn.data(&data).await;
    assert!(reply.starts_with("250"), "DATA refused: {reply}");
}

/// The inner source of every `<script>…</script>` element in a served page,
/// in document order. The markup is machine-generated and every piece of
/// mail-controlled text is escaped before it is interpolated, so the scan can
/// be strict: an open tag ends at its `>`, the element at the first
/// `</script>` — a sequence the shipped script cannot contain, which is what
/// makes inlining it safe at all.
fn script_elements(page: &str) -> Vec<&str> {
    let mut scripts = Vec::new();
    let mut rest = page;
    while let Some(open) = rest.find("<script") {
        let tail = &rest[open..];
        let Some(gt) = tail.find('>') else { break };
        let body = &tail[gt + 1..];
        let Some(end) = body.find("</script>") else {
            break;
        };
        scripts.push(&body[..end]);
        rest = &body[end + "</script>".len()..];
    }
    scripts
}

/// The one `<script>` element of a live view, asserted to be executable
/// wiring and not inert text: it binds the view element, reads the
/// server-rendered state out of it, builds real API paths, goes live through
/// an `EventSource`, and paints mail through `textContent` only. This is the
/// assertion the reviewed defect defeats: JS that is merely *contained* in
/// the page never executes, so the script must be a parsed element.
fn the_executable_script(page: &str) -> &str {
    let scripts = script_elements(page);
    assert_eq!(scripts.len(), 1, "exactly one script element: {page}");
    let script = scripts[0];
    assert!(
        script.contains("document.getElementById('view')"),
        "the script binds the view element: {script}"
    );
    assert!(
        script.contains("dataset.inbox"),
        "the script reads the server-rendered state: {script}"
    );
    assert!(
        script.contains("'/api/v1/inboxes/'"),
        "the script builds API paths: {script}"
    );
    assert!(
        script.contains("new EventSource("),
        "the page goes live through an EventSource: {script}"
    );
    assert!(
        script.contains("textContent"),
        "mail text is painted textContent-only: {script}"
    );
    assert!(
        !script.contains(".innerHTML"),
        "no markup from mail: {script}"
    );
    script
}

/// The value of `name="…"` in the served markup — the state the script
/// receives besides the API paths it builds. Attribute values are escaped,
/// so the first `"` after the needle always closes it.
fn attr(page: &str, name: &str) -> String {
    let needle = format!(r#"{name}=""#);
    let at = page
        .find(&needle)
        .unwrap_or_else(|| panic!("{name} missing from: {page}"));
    let rest = &page[at + needle.len()..];
    let end = rest
        .find('"')
        .unwrap_or_else(|| panic!("{name} unterminated in: {page}"));
    rest[..end].to_string()
}

#[tokio::test]
async fn index_lists_inboxes() {
    let srv = start().await;
    seed(
        srv.http_addr,
        "ui-inbox",
        r#"{"to": "u@x.io", "subject": "ui test"}"#,
    )
    .await;

    let (st, page) = http_get_text(srv.http_addr, "/").await;
    assert_eq!(st, 200);
    assert!(page.contains("Swarmail"));
    assert!(page.contains("<div class=\"muted\">Built for a program waiting on mail. ·"));
    assert!(!page.to_ascii_lowercase().contains("fastest"));
    assert!(page.contains("ui-inbox"), "{page}");
}

#[tokio::test]
async fn index_shows_the_empty_state_before_any_mail() {
    let srv = start().await;
    let (st, page) = http_get_text(srv.http_addr, "/").await;
    assert_eq!(st, 200);
    assert!(page.contains("No inboxes yet"), "{page}");
}

/// The index is paged like `/api/v1/inboxes` (decision 0044 §3, issue
/// #91): `limit`/`offset` pick the window and the links keep the limit; a
/// page past the end says so without claiming the store is empty;
/// `limit=0` offers the default page; an over-cap or unknown key refuses.
/// Red before: every inbox on one page, and the query ignored.
#[tokio::test]
async fn the_index_pages_and_links_its_pages() {
    let srv = start().await;
    for inbox in ["pg-a", "pg-b", "pg-c"] {
        seed(srv.http_addr, inbox, r#"{"to": "u@x.io"}"#).await;
    }
    let (st, page) = http_get_text(srv.http_addr, "/?limit=1&offset=1").await;
    assert_eq!(st, 200);
    assert!(
        page.contains("pg-b") && !page.contains("pg-a") && !page.contains("pg-c"),
        "{page}"
    );
    assert!(
        page.contains(r#"href="/?limit=1&amp;offset=0">previous"#),
        "{page}"
    );
    assert!(
        page.contains(r#"href="/?limit=1&amp;offset=2">next"#),
        "{page}"
    );

    let (_, page) = http_get_text(srv.http_addr, "/?offset=9").await;
    assert!(page.contains("No inboxes on this page."), "{page}");
    assert!(!page.contains("No inboxes yet"), "{page}");
    let (_, page) = http_get_text(srv.http_addr, "/?limit=0").await;
    assert!(page.contains(r#"href="/?offset=0">default page"#), "{page}");
    assert!(!page.contains(">next<"), "{page}");

    for query in ["limit=251", "lmit=1"] {
        let (st, body) = http_json(srv.http_addr, "GET", &format!("/?{query}"), None).await;
        assert_eq!(st, 400, "{query}: {body}");
    }
}

/// A decoded blank inbox segment refuses on both live views (decision 0044
/// §3) instead of painting a shell for an inbox that cannot exist.
#[tokio::test]
async fn the_live_views_refuse_a_blank_inbox() {
    let srv = start().await;
    for path in ["/ui/inbox/%20", "/ui/inbox/%09/thread/abc"] {
        let (st, body) = http_json(srv.http_addr, "GET", path, None).await;
        assert_eq!(st, 400, "{path}: {body}");
        assert_eq!(body["error"], "inbox must not be blank", "{path}");
    }
    // A control-bearing name refuses on both views with the shared
    // sentence (issue #128, decision 0046 §4).
    for path in ["/ui/inbox/a%00b", "/ui/inbox/a%7Fb/thread/abc"] {
        let (st, body) = http_json(srv.http_addr, "GET", path, None).await;
        assert_eq!(st, 400, "{path}: {body}");
        assert_eq!(
            body["error"], "inbox must not contain control characters",
            "{path}"
        );
    }
}

/// Issue #100 on the wire: orphan subjects carrying the localized markers
/// and whitespace variants coalesce into one subject thread each (decision
/// 0044 §9). Red before: every variant was its own thread.
#[tokio::test]
async fn localized_reply_markers_coalesce_orphan_threads() {
    let srv = start().await;
    for subject in [
        "Plan",
        "SV: Plan",
        "Antw: Plan",
        "WG: Plan",
        "Odp: Plan",
        "\u{41e}\u{442}\u{432}\u{435}\u{442}: Plan",
        "\u{56de}\u{590d}\u{ff1a}Plan",
        "Two  spaces",
        "Two\\tspaces",
    ] {
        let body = format!(r#"{{"to": "u@x.io", "subject": "{subject}"}}"#);
        seed(srv.http_addr, "thr-l10n", &body).await;
    }
    let (st, threads) = http_json(
        srv.http_addr,
        "GET",
        "/api/v1/inboxes/thr-l10n/threads",
        None,
    )
    .await;
    assert_eq!(st, 200);
    let mut counts: Vec<u64> = threads
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["count"].as_u64().unwrap())
        .collect();
    counts.sort_unstable();
    assert_eq!(counts, [2, 7], "{threads}");
}

#[tokio::test]
async fn inbox_view_is_a_live_shell_wired_to_the_api_and_feed() {
    let srv = start().await;
    // The first mail lands over real SMTP before the page is even fetched:
    // both the script's initial fetch and the feed snapshot must carry it.
    smtp_send(
        srv.smtp_addr,
        Some("iv"),
        "s@x.io",
        "r@x.io",
        "inbox view",
        "body",
    )
    .await
    .unwrap();

    let (st, page) = http_get_text(srv.http_addr, "/ui/inbox/iv").await;
    assert_eq!(st, 200);
    // The shell ships wiring, not mail: the subject is the API's job now.
    assert!(page.contains(r#"data-inbox="iv""#), "{page}");
    assert!(
        !page.contains("inbox view"),
        "no server-rendered mail: {page}"
    );
    let script = the_executable_script(&page);

    // The feed the script opens — `api('feed')` resolved against the view's
    // data-inbox — exists and streams: the snapshot carries the mail
    // accepted above, and a further insert is pushed without any poll.
    assert!(
        script.contains("api('feed')"),
        "the script opens the feed: {script}"
    );
    let feed_path = format!("/api/v1/inboxes/{}/feed", attr(&page, "data-inbox"));
    let mut feed = SseReader::open(srv.http_addr, &feed_path).await;
    let (event, data) = feed.next_frame().await;
    assert_eq!(
        event, "threads",
        "the wire event the script listens for: {data}"
    );
    let snapshot: serde_json::Value = serde_json::from_str(&data).unwrap();
    assert_eq!(
        snapshot[0]["subject"], "inbox view",
        "the snapshot is the thread view the page paints: {data}"
    );

    smtp_send(
        srv.smtp_addr,
        Some("iv"),
        "s@x.io",
        "r@x.io",
        "pushed live",
        "body",
    )
    .await
    .unwrap();
    let (event, data) = feed.next_frame().await;
    assert_eq!(event, "threads");
    let pushed: serde_json::Value = serde_json::from_str(&data).unwrap();
    assert_eq!(
        pushed[0]["subject"], "pushed live",
        "the push carries the mail accepted over SMTP: {data}"
    );

    // The grouping the page renders is exactly the threads API's answer:
    // one conversation per subject, newest thread first.
    let (st, threads) = http_json(srv.http_addr, "GET", "/api/v1/inboxes/iv/threads", None).await;
    assert_eq!(st, 200);
    let threads = threads.as_array().unwrap();
    assert_eq!(
        threads.len(),
        2,
        "two mails, two conversations: {threads:?}"
    );
    assert_eq!(threads[0]["subject"], "pushed live");
    assert_eq!(threads[0]["count"], 1);
    assert_eq!(threads[1]["subject"], "inbox view");

    // The empty inbox ships the same wiring; its empty state is painted live.
    let (st, page) = http_get_text(srv.http_addr, "/ui/inbox/empty-inbox").await;
    assert_eq!(st, 200);
    assert!(page.contains(r#"data-inbox="empty-inbox""#), "{page}");
    the_executable_script(&page);
    assert!(
        !page.contains("is empty"),
        "the empty state is a live paint: {page}"
    );
}

#[tokio::test]
async fn thread_view_is_a_live_shell_for_one_conversation() {
    let srv = start().await;
    // A real conversation over SMTP, so the page has a thread to render.
    send_headers(
        srv.smtp_addr,
        "tv",
        &[("Message-ID", "<root@x.io>")],
        "Kickoff",
    )
    .await;
    send_headers(
        srv.smtp_addr,
        "tv",
        &[("Message-ID", "<re@x.io>"), ("In-Reply-To", "<root@x.io>")],
        "Re: Kickoff",
    )
    .await;
    let (_, threads) = http_json(srv.http_addr, "GET", "/api/v1/inboxes/tv/threads", None).await;
    let key = threads[0]["key"].as_str().unwrap().to_string();

    let (st, page) = http_get_text(srv.http_addr, &format!("/ui/inbox/tv/thread/{key}")).await;
    assert_eq!(st, 200);
    assert!(page.contains(r#"data-inbox="tv""#), "{page}");
    assert!(page.contains(&format!(r#"data-thread="{key}""#)), "{page}");
    // The same executable-wiring contract as the inbox view — and the fetch
    // it issues resolves from the data-thread attribute above.
    let script = the_executable_script(&page);
    assert!(
        script.contains("'threads/' + encodeURIComponent(threadKey)"),
        "the script fetches the conversation endpoint: {script}"
    );

    // The conversation the page paints is exactly what that endpoint
    // returns: one thread, oldest first.
    let thread_path = format!(
        "/api/v1/inboxes/{}/threads/{}",
        attr(&page, "data-inbox"),
        attr(&page, "data-thread")
    );
    let (st, thread) = http_json(srv.http_addr, "GET", &thread_path, None).await;
    assert_eq!(st, 200);
    let emails = thread["emails"].as_array().unwrap();
    assert_eq!(emails.len(), 2, "the page renders the API's grouping");
    assert_eq!(emails[0]["subject"], "Kickoff");
    assert_eq!(emails[1]["subject"], "Re: Kickoff");

    // And the conversation stays live: the feed pushes the wire event the
    // script listens for, carrying the thread the page filters for — its own
    // data-thread key.
    let feed_path = format!("/api/v1/inboxes/{}/feed", attr(&page, "data-inbox"));
    let mut feed = SseReader::open(srv.http_addr, &feed_path).await;
    assert_eq!(feed.next_frame().await.0, "threads", "snapshot first");
    send_headers(
        srv.smtp_addr,
        "tv",
        &[
            ("Message-ID", "<third@x.io>"),
            ("In-Reply-To", "<root@x.io>"),
        ],
        "Re: Kickoff again",
    )
    .await;
    let (event, data) = feed.next_frame().await;
    assert_eq!(event, "threads");
    let pushed: serde_json::Value = serde_json::from_str(&data).unwrap();
    let live = pushed
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["key"] == key.as_str())
        .unwrap_or_else(|| panic!("the pushed view lost the page's thread: {data}"));
    assert_eq!(live["count"], 3, "the page's thread grew: {data}");
}

#[tokio::test]
async fn thread_endpoints_group_a_references_chain_over_real_smtp() {
    let srv = start().await;
    send_headers(
        srv.smtp_addr,
        "chain",
        &[("Message-ID", "<root@x.io>")],
        "Kickoff",
    )
    .await;
    send_headers(
        srv.smtp_addr,
        "chain",
        &[
            ("Message-ID", "<re@x.io>"),
            ("In-Reply-To", "<root@x.io>"),
            ("References", "<root@x.io> <missing@x.io>"),
        ],
        "Re: Kickoff",
    )
    .await;

    let (st, threads) =
        http_json(srv.http_addr, "GET", "/api/v1/inboxes/chain/threads", None).await;
    assert_eq!(st, 200);
    assert_eq!(threads.as_array().unwrap().len(), 1, "one chain: {threads}");
    assert_eq!(threads[0]["count"], 2);
    let key = threads[0]["key"].as_str().unwrap();
    assert_eq!(key.len(), 16, "the key is a short URL-safe token");

    let (st, thread) = http_json(
        srv.http_addr,
        "GET",
        &format!("/api/v1/inboxes/chain/threads/{key}"),
        None,
    )
    .await;
    assert_eq!(st, 200);
    let emails = thread["emails"].as_array().unwrap();
    assert_eq!(emails.len(), 2);
    assert_eq!(
        emails[0]["message_id"], "root@x.io",
        "conversation is oldest first"
    );
    assert_eq!(emails[1]["message_id"], "re@x.io");
    assert_eq!(
        emails[1]["references"][1], "missing@x.io",
        "ids keep header order"
    );
    assert_eq!(emails[1]["in_reply_to"], "root@x.io");

    // The UI link target of a thread card is exactly this route.
    let (st, body) = http_json(
        srv.http_addr,
        "GET",
        "/api/v1/inboxes/chain/threads/none",
        None,
    )
    .await;
    assert_eq!(st, 404);
    assert_eq!(body["error"], "thread not found");
}

/// The issue's exact scenario (#9): a reply whose message-id sorts before
/// the root's used to flip the lexicographic representative and re-key the
/// conversation. The advertised URL must survive ordinary growth.
#[tokio::test]
async fn the_thread_url_survives_a_reply_with_a_smaller_message_id() {
    let srv = start().await;
    send_headers(
        srv.smtp_addr,
        "keys",
        &[("Message-ID", "<z@x.io>")],
        "Stable",
    )
    .await;
    let (_, threads) = http_json(srv.http_addr, "GET", "/api/v1/inboxes/keys/threads", None).await;
    let advertised = threads[0]["key"].as_str().unwrap().to_string();

    send_headers(
        srv.smtp_addr,
        "keys",
        &[("Message-ID", "<a@x.io>"), ("In-Reply-To", "<z@x.io>")],
        "Re: Stable",
    )
    .await;

    let (st, threads) = http_json(srv.http_addr, "GET", "/api/v1/inboxes/keys/threads", None).await;
    assert_eq!(st, 200);
    assert_eq!(threads.as_array().unwrap().len(), 1, "{threads}");
    assert_eq!(
        threads[0]["key"].as_str().unwrap(),
        advertised,
        "the thread URL the first request handed out must not move"
    );
    assert_eq!(threads[0]["count"], 2);

    // The view the UI addresses by that key still resolves to the grown
    // conversation.
    let (st, thread) = http_json(
        srv.http_addr,
        "GET",
        &format!("/api/v1/inboxes/keys/threads/{advertised}"),
        None,
    )
    .await;
    assert_eq!(st, 200);
    let emails = thread["emails"].as_array().unwrap();
    assert_eq!(emails[0]["message_id"], "z@x.io", "oldest first");
    assert_eq!(emails[1]["message_id"], "a@x.io");
}

#[tokio::test]
async fn thread_endpoints_fall_back_to_the_normalized_subject() {
    let srv = start().await;
    // No ids at all on either mail — the subject is the only thread hook.
    send_headers(srv.smtp_addr, "fallback", &[], "Re: Fwd: STATUS").await;
    send_headers(srv.smtp_addr, "fallback", &[], "status").await;
    send_headers(srv.smtp_addr, "fallback", &[], "unrelated").await;

    let (st, threads) = http_json(
        srv.http_addr,
        "GET",
        "/api/v1/inboxes/fallback/threads",
        None,
    )
    .await;
    assert_eq!(st, 200);
    let status = threads
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["count"] == 2)
        .unwrap_or_else(|| panic!("subject fallback failed: {threads}"));
    assert_eq!(
        status["subject"], "Re: Fwd: STATUS",
        "the display subject keeps its case"
    );
    assert_eq!(threads.as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn malformed_thread_headers_degrade_without_losing_mail() {
    let srv = start().await;
    // An empty Message-ID and a reference with a stray space inside: mail-parser
    // salvages what it can ("<bogus junk>" is one id, "bogus junk") and drops
    // the rest — none of it may fail the ingest or the view.
    send_headers(
        srv.smtp_addr,
        "bent",
        &[
            ("Message-ID", "<root@x.io>"),
            ("References", "<bogus junk>"),
        ],
        "Bent",
    )
    .await;
    // The reply cites the published parent: the chain links them. The
    // malformed References stay on the parent alone — subject affinity is
    // orphan-only, so the salvaged junk ids never authorize a subject merge
    // (spec R6, decision 0018).
    send_headers(
        srv.smtp_addr,
        "bent",
        &[("In-Reply-To", "<root@x.io>")],
        "Bent",
    )
    .await;

    let (st, threads) = http_json(srv.http_addr, "GET", "/api/v1/inboxes/bent/threads", None).await;
    assert_eq!(st, 200, "a malformed header must not 500: {threads}");
    assert_eq!(
        threads[0]["count"], 2,
        "the chain still hooks them together"
    );
    let email = &threads[0]["emails"][0];
    assert_eq!(
        email["references"],
        serde_json::json!(["bogus", "junk"]),
        "{email}"
    );
    assert_eq!(email["message_id"], "root@x.io");

    // The reply's empty Message-ID stays absent rather than becoming a
    // bogus key — In-Reply-To alone never invents one.
    let (_, list) = http_json(srv.http_addr, "GET", "/api/v1/inboxes/bent/messages", None).await;
    let bent = list["emails"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["in_reply_to"] == "root@x.io")
        .unwrap();
    assert_eq!(bent["message_id"], serde_json::Value::Null);
}

#[tokio::test]
async fn the_feed_pushes_the_new_thread_without_a_manual_refresh() {
    let srv = start().await;
    let mut feed = SseReader::open(srv.http_addr, "/api/v1/inboxes/live/feed").await;
    // First frame: the snapshot of the (empty) view.
    let (event, data) = feed.next_frame().await;
    assert_eq!(
        event, "threads",
        "the wire event name the browser listens for: {data}"
    );
    assert_eq!(data, "[]");

    // Mail accepted over real SMTP must be pushed, not polled for.
    smtp_send(
        srv.smtp_addr,
        Some("live"),
        "s@x.io",
        "r@x.io",
        "Hello live",
        "body",
    )
    .await
    .unwrap();
    let (event, data) = feed.next_frame().await;
    assert_eq!(event, "threads");
    let view: serde_json::Value = serde_json::from_str(&data).unwrap();
    assert_eq!(
        view[0]["subject"], "Hello live",
        "the push carries the thread view: {data}"
    );
    assert_eq!(view[0]["count"], 1);
}

#[tokio::test]
async fn message_view_renders_text_html_and_missing() {
    let srv = start().await;
    // Text-only mail.
    seed(
        srv.http_addr,
        "mv",
        r#"{"to": "u@x.io", "subject": "text mail", "text": "see https://x.io/a"}"#,
    )
    .await;
    // HTML-only mail (no text).
    seed(
        srv.http_addr,
        "mv",
        r#"{"to": "u@x.io", "subject": "html mail", "html": "<b>rich</b>"}"#,
    )
    .await;

    let (_, list) =
        common::http_json(srv.http_addr, "GET", "/api/v1/inboxes/mv/messages", None).await;
    let id_of = |subject: &str| {
        list["emails"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["subject"] == subject)
            .unwrap()["id"]
            .as_str()
            .unwrap()
            .to_string()
    };

    let (st, page) = http_get_text(
        srv.http_addr,
        &format!("/ui/message/{}", id_of("text mail")),
    )
    .await;
    assert_eq!(st, 200);
    assert!(page.contains("text mail"), "{page}");
    assert!(page.contains("https://x.io/a"));

    let (st, page) = http_get_text(
        srv.http_addr,
        &format!("/ui/message/{}", id_of("html mail")),
    )
    .await;
    assert_eq!(st, 200);
    assert!(page.contains("html mail"), "{page}");
    // The HTML is never in the page: a bare-sandbox frame loads the preview
    // document by its own route (decision 0135), default mode only.
    assert!(!page.contains("<b>rich"), "the html stays out of the page");
    assert!(
        !page.contains("&lt;b&gt;rich"),
        "the html stays out of the page"
    );
    assert!(!page.contains("srcdoc"), "{page}");
    let frame = format!(
        r#"<iframe sandbox title="HTML preview, scripts disabled" src="/ui/message/{}/preview"></iframe>"#,
        id_of("html mail")
    );
    assert!(page.contains(&frame), "{page}");
    assert!(!page.contains("remote=1"), "{page}");

    // A missing message is a status 404 (issue #56) — never a 200 card a
    // client would treat as a rendered message.
    let (st, page) = http_get_text(srv.http_addr, "/ui/message/does-not-exist").await;
    assert_eq!(st, 404, "a missing message must 404, not render a card");
    assert!(page.contains("not found"), "{page}");
}

/// A title containing `&` is escaped exactly once — in the `<title>` tab and
/// the `<h2>` alike (issue #56). A double escape (`&amp;amp;`) would show the
/// entity itself instead of the ampersand.
#[tokio::test]
async fn an_ampersand_title_is_escaped_exactly_once() {
    let srv = start().await;
    seed(
        srv.http_addr,
        "esc",
        r#"{"to": "u@x.io", "subject": "A & B", "text": "body"}"#,
    )
    .await;
    let (_, list) =
        common::http_json(srv.http_addr, "GET", "/api/v1/inboxes/esc/messages", None).await;
    let id = list["emails"][0]["id"].as_str().unwrap();
    let (st, page) = http_get_text(srv.http_addr, &format!("/ui/message/{id}")).await;
    assert_eq!(st, 200);
    assert!(
        page.contains("<title>A &amp; B · Swarmail</title>"),
        "{page}"
    );
    assert!(page.contains("<h2>A &amp; B</h2>"), "{page}");
    assert!(
        !page.contains("&amp;amp;"),
        "the ampersand must not be escaped twice: {page}"
    );
}

/// A non-URL-safe inbox name is percent-encoded in the href but shown
/// unharmed as the link's visible text (issue #56).
#[tokio::test]
async fn a_hash_inbox_name_is_url_encoded_in_the_href() {
    let srv = start().await;
    // Seed into `a#b` — the request path itself is percent-encoded.
    let (st, _) = common::http_json(
        srv.http_addr,
        "POST",
        "/api/v1/inboxes/a%23b/seed",
        Some(r#"{"to": "u@x.io", "subject": "hashy", "text": "body"}"#),
    )
    .await;
    assert_eq!(st, 200);
    let (st, index) = http_get_text(srv.http_addr, "/").await;
    assert_eq!(st, 200);
    assert!(
        index.contains(r#"href="/ui/inbox/a%23b""#),
        "the href is URL-encoded: {index}"
    );
    assert!(
        index.contains(">a#b<"),
        "the visible text is unharmed: {index}"
    );
    // The encoded href serves the same inbox back (round-trip).
    let (st, shell) = http_get_text(srv.http_addr, "/ui/inbox/a%23b").await;
    assert_eq!(st, 200);
    assert!(shell.contains(r#"data-inbox="a#b""#), "{shell}");
}

/// The served shell carries a CSP (issue #56): inline script/style stay
/// working (the page inlines both), same-origin SSE keeps connecting, and
/// remote loads — including anything a mail body might name — are blocked.
#[tokio::test]
async fn the_shell_ships_a_content_security_policy() {
    let srv = start().await;
    let (st, page) = http_get_text(srv.http_addr, "/ui/inbox/anywhere").await;
    assert_eq!(st, 200);
    let needle = r#"<meta http-equiv="Content-Security-Policy" content=""#;
    let at = page
        .find(needle)
        .unwrap_or_else(|| panic!("no CSP meta in the shell: {page}"));
    let rest = &page[at + needle.len()..];
    let end = rest.find('"').expect("CSP meta unterminated");
    let csp = &rest[..end];
    for directive in [
        "default-src 'none'",
        "script-src 'unsafe-inline'",
        "style-src 'unsafe-inline'",
        "connect-src 'self'",
        "img-src 'self' data:",
    ] {
        assert!(
            csp.contains(directive),
            "CSP must carry {directive:?}: {csp}"
        );
    }
    // And the live view stays live: the shell's own script is still there
    // under the policy.
    the_executable_script(&page);
}

/// A stale `load()` response cannot paint over a newer SSE frame (issue
/// #56): the served script guards every paint with a token that the SSE
/// handler invalidates. A browser-engine interleaving test is not demanded —
/// the guard is asserted in the served asset itself.
#[tokio::test]
async fn the_live_shell_guards_paints_with_a_token() {
    let srv = start().await;
    let (st, page) = http_get_text(srv.http_addr, "/ui/inbox/anywhere").await;
    assert_eq!(st, 200);
    let script = the_executable_script(&page);
    assert!(
        script.contains("paintSeq"),
        "the paint token must guard the paints: {script}"
    );
    assert!(
        script.contains("paintSeq++"),
        "the SSE handler must invalidate in-flight loads: {script}"
    );
    // The guard clause itself, not just its identifiers: without the
    // early return the token is counted but never consulted, and a stale
    // `load()` paints over newer mail again.
    assert!(
        script.contains("seen !== paintSeq"),
        "every paint must be gated by the token comparison: {script}"
    );
}

#[tokio::test]
async fn ui_is_escaped_not_injected() {
    let srv = start().await;
    seed(
        srv.http_addr,
        "xss",
        r#"{"to": "u@x.io", "subject": "<script>alert(1)</script>", "text": "<img onerror>"}"#,
    )
    .await;
    let (_, list) =
        common::http_json(srv.http_addr, "GET", "/api/v1/inboxes/xss/messages", None).await;
    let id = list["emails"][0]["id"].as_str().unwrap();
    let (st, page) = http_get_text(srv.http_addr, &format!("/ui/message/{id}")).await;
    assert_eq!(st, 200);
    assert!(
        !page.contains("<script>alert"),
        "subject was injected: {page}"
    );
    // Stronger than the string check: the message view ships no script
    // element at all, so nothing on it is executable even in principle.
    assert!(
        script_elements(&page).is_empty(),
        "the message view must not ship a script: {page}"
    );
}

/// A message with no normalizable subject joins its References chain without
/// a subject node: the subject-union arm is skipped, the grouping stands.
#[tokio::test]
async fn thread_grouping_survives_a_missing_subject() {
    let srv = start().await;
    let mut c = SmtpConn::connect(srv.smtp_addr).await;
    c.send("EHLO t").await;
    c.reply().await;
    c.send("MAIL FROM:<chain@x.io>").await;
    c.reply().await;
    c.send("RCPT TO:<nosubject@x.io>").await;
    c.reply().await;
    assert!(
        c.data("References: <anchor@x.io>\r\nMessage-ID: <kid@x.io>\r\n\r\nno subject here")
            .await
            .starts_with("250")
    );

    let (st, threads) = http_json(
        srv.http_addr,
        "GET",
        "/api/v1/inboxes/default/threads",
        None,
    )
    .await;
    assert_eq!(st, 200);
    let threads = threads.as_array().unwrap();
    assert_eq!(threads.len(), 1, "the chain groups alone: {threads:?}");
    assert_eq!(threads[0]["count"], 1);
    assert!(
        threads[0]["subject"].is_null(),
        "no subject means no subject label: {threads:?}"
    );
}

/// The message view renders extracted verification codes as pills, and the
/// mailpit shim's plain fallback serves html-only mail as text/plain.
#[tokio::test]
async fn message_view_renders_code_pills_and_compat_plain_falls_back() {
    let srv = start().await;
    seed(
        srv.http_addr,
        "pills",
        r#"{"to": "u@x.io", "subject": "coded", "text": "Your code is 555666 thanks"}"#,
    )
    .await;
    // HTML-only mail: no text part at all.
    seed(
        srv.http_addr,
        "pills",
        r#"{"to": "u@x.io", "subject": "rich only", "html": "<b>rich body</b>"}"#,
    )
    .await;

    let (_, list) = http_json(srv.http_addr, "GET", "/api/v1/inboxes/pills/messages", None).await;
    let id_of = |subject: &str| {
        list["emails"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["subject"] == subject)
            .unwrap()["id"]
            .as_str()
            .unwrap()
            .to_string()
    };

    let (st, page) = http_get_text(srv.http_addr, &format!("/ui/message/{}", id_of("coded"))).await;
    assert_eq!(st, 200);
    assert!(
        page.contains(r#"<span class="pill mono">555666</span>"#),
        "the extracted code renders as a pill: {page}"
    );

    // The mailpit plain shim: html-only mail falls back to the html body.
    let (st, plain) = http_get_text(
        srv.http_addr,
        &format!("/api/v1/messages/{}/plain", id_of("rich only")),
    )
    .await;
    assert_eq!(st, 200);
    assert_eq!(
        plain.trim(),
        "rich body",
        "the plain shim serves the ingested text: {plain}"
    );
}

/// References/In-Reply-To headers ride the SMTP ingest path: the thread ids
/// are extracted at ingest (`header_ids`) and the thread view groups by them.
#[tokio::test]
async fn smtp_thread_headers_extract_ids_at_ingest() {
    let srv = start().await;
    let mut c = SmtpConn::connect(srv.smtp_addr).await;
    c.send("EHLO t").await;
    c.reply().await;
    c.send("MAIL FROM:<thread@x.io>").await;
    assert!(c.reply().await.starts_with("250"));
    c.send("RCPT TO:<threads@x.io>").await;
    assert!(c.reply().await.starts_with("250"));
    assert!(
        c.data(
            "Subject: the reply\r\n\
             Message-ID: <reply@x.io>\r\n\
             In-Reply-To: <root@x.io>\r\n\
             References: <ancestor@x.io> <root@x.io>\r\n\
             \r\n\
             x"
        )
        .await
        .starts_with("250")
    );

    let (_, list) = http_json(
        srv.http_addr,
        "GET",
        "/api/v1/inboxes/default/messages",
        None,
    )
    .await;
    let mail = &list["emails"].as_array().unwrap()[0];
    // The parser normalizes the angle brackets away.
    assert_eq!(
        mail["in_reply_to"], "root@x.io",
        "In-Reply-To extracted at ingest: {mail}"
    );
    let refs: Vec<String> = mail["references"]
        .as_array()
        .expect("the references list")
        .iter()
        .map(|r| r.as_str().unwrap().to_string())
        .collect();
    assert_eq!(refs, vec!["ancestor@x.io", "root@x.io"], "{mail}");
}

// ---------- the run console (issue #355, decision 0134) ----------
//
// No JavaScript engine runs in any gate, so the script is asserted on the
// bytes the server hands out; what only a browser can show is listed in
// `specs/web-ui-run-console/spec.md` under "Not gate-provable".

const POLICY: &str = "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; connect-src 'self'; img-src 'self' data:; frame-src 'self'";

/// The three console routes for `inbox`, as `(path, served page)`. The
/// thread route needs a real key, so the inbox must hold a mail.
async fn console_pages(
    addr: std::net::SocketAddr,
    inbox: &str,
    key: &str,
) -> Vec<(String, String)> {
    let mut pages = Vec::new();
    for path in [
        "/".to_string(),
        format!("/ui/inbox/{inbox}"),
        format!("/ui/inbox/{inbox}/thread/{key}"),
    ] {
        let (st, page) = http_get_text(addr, &path).await;
        assert_eq!(st, 200, "{path}");
        pages.push((path, page));
    }
    pages
}

/// Seed one mail and return the key of the thread it opened.
async fn seeded_thread_key(addr: std::net::SocketAddr, inbox: &str) -> String {
    seed(addr, inbox, r#"{"to": "u@x.io", "subject": "console"}"#).await;
    let path = format!("/api/v1/inboxes/{inbox}/threads");
    let (_, threads) = http_json(addr, "GET", &path, None).await;
    threads[0]["key"].as_str().unwrap().to_string()
}

/// The served script of a console page.
async fn served_script(addr: std::net::SocketAddr) -> String {
    let (_, page) = http_get_text(addr, "/ui/inbox/script").await;
    the_executable_script(&page).to_string()
}

/// The inner text of the page's one `<style>` element.
fn style_element(page: &str) -> &str {
    let open = page.find("<style>").expect("a style element") + "<style>".len();
    let end = page[open..].find("</style>").expect("the style ends");
    &page[open..open + end]
}

/// `css` from the `{` after `head` to its matching `}`, braces balanced.
fn block_after<'a>(css: &'a str, head: &str) -> &'a str {
    let start = css
        .find(head)
        .unwrap_or_else(|| panic!("no {head} in the style"));
    let open = start + css[start..].find('{').unwrap();
    let mut depth = 0usize;
    for (i, c) in css[open..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return &css[open + 1..open + i];
                }
            }
            _ => {}
        }
    }
    panic!("{head} never closes");
}

fn squeezed(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

/// AC1, AC4 (ids): `/`, an inbox and a thread all serve one page: a status
/// bar over three panes, one script element, and the pane the server picks.
#[tokio::test]
async fn every_console_route_serves_the_three_panes_under_one_status_bar() {
    let srv = start().await;
    let key = seeded_thread_key(srv.http_addr, "panes").await;
    for (path, page) in console_pages(srv.http_addr, "panes", &key).await {
        for id in [
            "id=\"status\"",
            "id=\"panes\"",
            "id=\"inboxes\"",
            "id=\"stream\"",
            "id=\"reader\"",
            "id=\"view\"",
            "id=\"listener-smtp\"",
            "id=\"listener-pop3\"",
            "id=\"listener-http\"",
            "id=\"count-accepted\"",
            "id=\"count-dropped\"",
            "id=\"chaos\"",
            "id=\"live\"",
        ] {
            assert!(page.contains(id), "{path} lacks {id}");
        }
        assert_eq!(script_elements(&page).len(), 1, "{path}");
        // Decision 0148: `/` opens on the stream across every inbox, the
        // inbox routes on their inbox's messages.
        let main = if path == "/" {
            r#"<main id="panes" data-pane="stream" data-view="stream">"#
        } else {
            r#"<main id="panes" data-pane="stream">"#
        };
        assert!(page.contains(main), "{path}: {main}");
    }
    // The wall opens on its tiles and shares the status bar and the reader.
    let (st, wall) = http_get_text(srv.http_addr, "/ui/wall").await;
    assert_eq!(st, 200);
    for id in [
        "id=\"status\"",
        "id=\"panes\"",
        "id=\"wall\"",
        "id=\"reader\"",
        "id=\"reader-body\"",
        "id=\"view\"",
        "id=\"listener-smtp\"",
        "id=\"count-accepted\"",
        "id=\"count-dropped\"",
        "id=\"chaos\"",
        "id=\"live\"",
    ] {
        assert!(wall.contains(id), "the wall lacks {id}");
    }
    assert!(
        wall.contains(r#"<main id="panes" data-pane="wall" data-view="wall" data-open="false">"#),
        "{wall}"
    );
    assert_eq!(script_elements(&wall).len(), 1);
    // `#view` keeps its two data attributes; on `/` the inbox is empty.
    let (_, root) = http_get_text(srv.http_addr, "/").await;
    assert!(root.contains(r#"data-inbox="""#), "{root}");
    let (_, page) = http_get_text(srv.http_addr, &format!("/ui/inbox/panes/thread/{key}")).await;
    assert!(
        page.contains(r#"data-inbox="panes" data-thread=""#),
        "{page}"
    );
}

/// AC9 (attributes): the rail names the page the server validated, marks the
/// open inbox and only that one.
#[tokio::test]
async fn the_rail_carries_its_page_and_marks_the_open_inbox() {
    let srv = start().await;
    for inbox in ["pg-a", "pg-b", "pg-c"] {
        seed(srv.http_addr, inbox, r#"{"to": "u@x.io"}"#).await;
    }
    let (_, page) = http_get_text(srv.http_addr, "/?limit=1&offset=1").await;
    assert_eq!(attr(&page, "data-limit"), "1");
    assert_eq!(attr(&page, "data-offset"), "1");
    let (_, page) = http_get_text(srv.http_addr, "/ui/inbox/pg-b").await;
    assert_eq!(attr(&page, "data-limit"), "100");
    assert_eq!(attr(&page, "data-offset"), "0");
    assert!(
        page.contains(r#"<a class="inbox" href="/ui/inbox/pg%2Db" aria-current="true">"#),
        "the open inbox is marked: {page}"
    );
    for other in ["pg%2Da", "pg%2Dc"] {
        assert!(
            page.contains(&format!(r#"<a class="inbox" href="/ui/inbox/{other}">"#)),
            "{other} is a plain link: {page}"
        );
    }
    assert_eq!(page.matches("aria-current=\"true\">").count(), 1, "{page}");
}

/// AC10: the server chooses the empty sentence; the script only toggles it.
#[tokio::test]
async fn the_no_inboxes_sentence_is_chosen_by_the_server() {
    let srv = start().await;
    for (path, page) in console_pages(srv.http_addr, "nothing", "k").await {
        assert!(page.contains("No inboxes yet"), "{path}");
        assert!(
            page.contains(r#"id="inbox-empty">"#),
            "{path}: shown, not hidden"
        );
    }
    let key = seeded_thread_key(srv.http_addr, "something").await;
    for (path, page) in console_pages(srv.http_addr, "something", &key).await {
        assert!(!page.contains("No inboxes yet"), "{path}");
        assert!(
            page.contains(r#"id="inbox-empty" hidden>"#),
            "{path}: hidden"
        );
    }
    let script = served_script(srv.http_addr).await;
    assert!(script.contains("No inbox matches."));
    assert!(script.contains("Inboxes unavailable — retrying"));
    assert!(
        !script.contains("No inboxes"),
        "the script holds neither sentence"
    );
}

/// AC7: the demo-only controls of the prototype are not here. Decision 0148
/// admits toggle state for the stream's real filters and its Live/Paused
/// control only; the chaos state stays a read-only span.
#[tokio::test]
async fn the_console_ships_no_demo_controls() {
    let srv = start().await;
    let key = seeded_thread_key(srv.http_addr, "demo").await;
    let mut pages = console_pages(srv.http_addr, "demo", &key).await;
    let (_, wall) = http_get_text(srv.http_addr, "/ui/wall").await;
    pages.push(("/ui/wall".into(), wall));
    for (path, page) in &pages {
        for demo in ["Send sample mail", "Sample data"] {
            assert!(!page.contains(demo), "{path} ships {demo}");
        }
        assert!(
            page.contains(r#"<span class="chip chaos-unknown" id="chaos">"#),
            "{path}: the chaos state is a read-only span"
        );
        assert!(!page.contains("<button class=\"chip"), "{path}");
        // Every toggle in the served markup is a filter or the pause.
        let markup = page
            .replace(script_elements(page)[0], "")
            .replace(style_element(page), "");
        for (at, _) in markup.match_indices("aria-pressed") {
            let open = markup[..at].rfind('<').unwrap();
            let tag = &markup[open..at];
            assert!(
                tag.starts_with("<button class=\"fchip\"")
                    || tag.starts_with("<button class=\"btn pause\" id=\"pause\""),
                "{path}: a toggle that is not a filter or the pause: {tag}"
            );
        }
    }
    // In the script, toggle state is written in one place, and only the
    // filter and pause code calls it.
    let script = served_script(srv.http_addr).await;
    assert_eq!(script.matches("aria-pressed").count(), 1, "only setPressed");
    let allowed = [
        "paintChips",
        "paintPause",
        "bindStreamControls",
        "bindWallControls",
    ];
    for (at, _) in script.match_indices("setPressed(") {
        let before = &script[..at];
        if before.ends_with("function ") {
            continue;
        }
        let owner = before
            .rfind("\nfunction ")
            .map(|f| &before[f + 10..])
            .unwrap();
        let name = &owner[..owner.find('(').unwrap()];
        assert!(allowed.contains(&name), "{name} sets toggle state");
    }
}

/// AC4 (script): the status bar reads the health body before the code, the
/// chaos state read-only, and the live indicator follows the feed.
#[tokio::test]
async fn the_status_bar_is_wired_to_healthz_chaos_and_the_feed() {
    let srv = start().await;
    let script = served_script(srv.http_addr).await;
    for needle in [
        "'/healthz'",
        "degraded",
        "stopping",
        "emails_inserted_total",
        "emails_dropped_total",
        "'/api/v1/chaos'",
        "Chaos unknown",
        "Reconnecting",
        "Offline",
        "Idle",
    ] {
        assert!(script.contains(needle), "the script lacks {needle}");
    }
}

/// AC9 (script): the rail polls its own page, never reads the query string,
/// and the whole page opens one feed.
#[tokio::test]
async fn the_rail_polls_its_own_page_and_opens_one_feed() {
    let srv = start().await;
    let script = served_script(srv.http_addr).await;
    assert!(script.contains("'/api/v1/inboxes?limit='"));
    assert!(script.contains("dataset.limit") && script.contains("dataset.offset"));
    assert!(!script.contains("location.search"));
    assert_eq!(script.matches("new EventSource(").count(), 1);
    assert!(script.contains("sessionStorage"));
}

/// AC11, AC12: each enrichment route is named once, never with the opt-in
/// link probe, and the existing wiring assertions still hold.
#[tokio::test]
async fn enrichment_names_each_route_once_and_never_probes() {
    let srv = start().await;
    let script = served_script(srv.http_addr).await;
    for needle in [
        "api('threads')",
        "'threads/' + encodeURIComponent(threadKey)",
        "api('feed')",
        "paintSeq++",
        "seen !== paintSeq",
    ] {
        assert!(script.contains(needle), "the script lacks {needle}");
    }
    assert_eq!(script.matches("'/projection'").count(), 1);
    assert_eq!(script.matches("'/deliverability'").count(), 1);
    assert!(!script.contains("reachability"));
}

/// AC13: every stream state is its own sentence, none of them the shell's
/// forbidden "is empty", and a failed read is never the empty state.
#[tokio::test]
async fn the_stream_states_are_distinct_strings() {
    let srv = start().await;
    let script = served_script(srv.http_addr).await;
    // Decision 0148: `/` watches every inbox at once, so the unscoped
    // "pick an inbox" prompt gives way to the stream's own states —
    // connecting, empty and live, and nothing matching the filters — and
    // the inbox page keeps its scoped and failure states.
    assert!(!script.contains("Pick an inbox to watch its mail."));
    for needle in [
        "Connecting to the live feed…",
        "Empty and live. Send mail to any inbox",
        "No mail matches these filters.",
        "Empty and live. Send mail with SMTP AUTH user \"",
        "Stream unavailable — retrying",
        "newest ",
        "no findings",
    ] {
        assert!(script.contains(needle), "the script lacks {needle}");
    }
    let key = seeded_thread_key(srv.http_addr, "states").await;
    for (path, page) in console_pages(srv.http_addr, "states", &key).await {
        assert!(!page.contains("is empty"), "{path}");
    }
}

/// AC14: the console's only write is the confirmed clear, built on the
/// inbox's own messages path, and it never names another mutating route.
#[tokio::test]
async fn the_only_write_is_the_confirmed_clear() {
    let srv = start().await;
    let script = served_script(srv.http_addr).await;
    assert_eq!(script.matches("method: 'DELETE'").count(), 1);
    // Decision 0148: the clear names the inbox its confirmation was armed
    // for, and lapses if that is no longer the open inbox.
    assert!(script.contains("fetch(api('messages', target), { method: 'DELETE' })"));
    assert!(script.contains("const target = clearTarget;"));
    assert!(script.contains("if (target === null || target !== clearScope()) {"));
    assert!(script.contains("clearTarget = scope;"));
    assert_eq!(script.matches("/api/v1/chaos").count(), 1, "named to read");
    for needle in ["Clear inbox", "Keep", "Clear failed"] {
        assert!(script.contains(needle), "the script lacks {needle}");
    }
    for forbidden in [
        "'PUT'",
        "'POST'",
        "'PATCH'",
        "/seed",
        "/webhooks",
        "/dns",
        "/raw",
        "/attachments",
    ] {
        assert!(!script.contains(forbidden), "the script names {forbidden}");
    }
}

/// AC15: ingest-time data and the query-time report are labelled apart, no
/// chip claims a positive result, and every reader state has its sentence.
#[tokio::test]
async fn the_reader_labels_ingest_and_query_time_data_apart() {
    let srv = start().await;
    let script = served_script(srv.http_addr).await;
    for needle in [
        "'tab-preview'",
        "'tab-text'",
        "'tab-deliverability'",
        "'tab-tests'",
        "Extracted at ingest",
        "Authentication (query-time report)",
        "no finding",
        "not evaluated",
        "Pick a mail to read it.",
        "Details unavailable — retrying",
        "Deliverability unavailable — retrying",
        "Message not found (pruned or cleared).",
        "No HTML part.",
        "No text part.",
        "No findings does not mean the mail will be delivered.",
    ] {
        assert!(script.contains(needle), "the script lacks {needle}");
    }
    // Only ARC has a positive verdict: accepted 0133 section 2 gives the
    // report a typed chain state, which arcChip reads as it is. Everywhere
    // else no chip claims a positive result.
    let arc = script
        .split_once("function arcChip(arc) {")
        .and_then(|(_, rest)| rest.split_once("\n}\n"))
        .map(|(body, _)| body)
        .expect("the script has arcChip");
    assert!(
        arc.contains("arc.state"),
        "arcChip reads the report's member"
    );
    assert!(script.contains("arcChip(report.body.arc)"));
    let elsewhere = script.replacen(arc, "", 1);
    for positive in ["'pass'", "\"pass\"", "=pass"] {
        assert!(
            !elsewhere.contains(positive),
            "the script claims {positive}"
        );
    }
}

/// AC16: the preview frame is bare-sandboxed before it has content, and no
/// console page grants a token.
#[tokio::test]
async fn the_preview_frame_is_sandboxed_without_tokens() {
    let srv = start().await;
    let script = served_script(srv.http_addr).await;
    let sandbox = script
        .find("setAttribute('sandbox', '')")
        .expect("a bare sandbox");
    let src = script.find("frame.src = ").expect("the src assignment");
    assert!(sandbox < src, "the sandbox is set before the source");
    assert!(
        !script.contains("srcdoc"),
        "mail HTML never rides the parent page"
    );
    assert!(
        script.contains("'/ui/message/' + encodeURIComponent(id) + '/preview'"),
        "the frame loads the preview route"
    );
    let key = seeded_thread_key(srv.http_addr, "sand").await;
    for (path, page) in console_pages(srv.http_addr, "sand", &key).await {
        for token in [
            "allow-scripts",
            "allow-same-origin",
            "allow-top-navigation",
            "allow-popups",
            "allow-forms",
        ] {
            assert!(!page.contains(token), "{path} grants {token}");
        }
    }
}

/// AC17: the snippets use the page's own origin, build the MCP call with
/// `JSON.stringify`, and name only tools this server lists.
#[tokio::test]
async fn the_snippets_name_real_tools_and_quote_safely() {
    let srv = start().await;
    let script = served_script(srv.http_addr).await;
    assert!(script.contains("location.origin"));
    assert!(script.contains("JSON.stringify("));
    assert!(script.contains("shellSegment"));
    let (st, listed) = http_json(
        srv.http_addr,
        "POST",
        "/mcp",
        Some(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#),
    )
    .await;
    assert_eq!(st, 200);
    let tools: Vec<&str> = listed["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    let mut named = Vec::new();
    let mut rest = script.as_str();
    while let Some(at) = rest.find("swarmail_") {
        let tail = &rest[at..];
        let end = tail
            .find(|c: char| !(c.is_ascii_lowercase() || c == '_'))
            .unwrap_or(tail.len());
        named.push(&tail[..end]);
        rest = &tail[end..];
    }
    assert!(!named.is_empty(), "the snippets name a tool");
    for name in named {
        assert!(
            tools.contains(&name),
            "{name} is not in tools/list: {tools:?}"
        );
    }
}

/// AC25: no markup sink, no style write, no mail-built link or navigation.
#[tokio::test]
async fn the_script_has_no_markup_sink_no_style_write_and_no_mail_href() {
    let srv = start().await;
    let script = served_script(srv.http_addr).await;
    for sink in [
        "innerHTML",
        "outerHTML",
        "insertAdjacentHTML",
        "document.write",
        "eval(",
        "Function(",
        ".style",
        "window.open",
        "location.assign",
        "location.replace",
        "location.href =",
        "setAttribute('href'",
    ] {
        assert!(!script.contains(sink), "the script contains {sink}");
    }
    let mut seen = 0;
    for (at, _) in script.match_indices(".href =") {
        seen += 1;
        assert!(
            script[at + ".href =".len()..]
                .trim_start()
                .starts_with("'/ui/"),
            "a href not built from a console path: {}",
            &script[at..at + 60]
        );
    }
    assert!(seen > 0, "the script builds its links");
}

/// AC26: markup in every mail- and client-controlled field never reaches the
/// shell as markup, while the JSON the script paints from carries each one
/// as an equal string; a hostile inbox name is escaped in `data-inbox`.
#[tokio::test]
async fn hostile_mail_never_reaches_the_shell_as_markup() {
    const IMG: &str = "<img src=x onerror=alert(1)>";
    const SCRIPT_TAG: &str = "\"><script>alert(1)</script>";
    let srv = start().await;
    let mut conn = SmtpConn::connect(srv.smtp_addr).await;
    conn.send(&format!("EHLO {SCRIPT_TAG}")).await;
    conn.reply_multi().await;
    let auth = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, "\0hostile\0x");
    conn.send(&format!("AUTH PLAIN {auth}")).await;
    assert!(conn.reply().await.starts_with("235"));
    for line in ["MAIL FROM:<s@x.io>", "RCPT TO:<r@x.io>"] {
        conn.send(line).await;
        assert!(conn.reply().await.starts_with("250"));
    }
    let raw = format!(
        "From: \"{IMG}\" <s@x.io>\r\nTo: r@x.io\r\nSubject: {IMG}\r\nMIME-Version: 1.0\r\n\
         Content-Type: multipart/mixed; boundary=b\r\n\r\n\
         --b\r\nContent-Type: text/plain\r\n\r\nYour code is 424242 {IMG}\r\n\
         --b\r\nContent-Type: text/html\r\n\r\n<p><a href=\"https://a.example/p\">&lt;img src=x onerror=alert(1)&gt;</a></p>\r\n\
         --b\r\nContent-Type: application/pdf\r\nContent-Disposition: attachment; filename=\"{IMG}\"\r\n\r\npdf\r\n\
         --b\r\nContent-Type: text/calendar\r\n\r\nBEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nSUMMARY:{IMG}\r\nDTSTART:20261118T090000\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n\
         --b--"
    );
    let accepted = conn.data(&raw).await;
    assert!(accepted.starts_with("250"), "{accepted}");
    let id = accepted.split_whitespace().last().unwrap().to_string();

    let (_, threads) = http_json(
        srv.http_addr,
        "GET",
        "/api/v1/inboxes/hostile/threads",
        None,
    )
    .await;
    let key = threads[0]["key"].as_str().unwrap().to_string();
    let email = &threads[0]["emails"][0];
    assert_eq!(email["subject"], IMG);
    assert_eq!(email["from"]["name"], IMG);
    assert!(email["text"].as_str().unwrap().contains(IMG), "{email}");
    let (_, projection) = http_json(
        srv.http_addr,
        "GET",
        &format!("/api/v1/messages/{id}/projection"),
        None,
    )
    .await;
    assert_eq!(projection["smtp_helo"], SCRIPT_TAG, "{projection}");
    assert_eq!(
        projection["links"]["items"][0]["anchor_text"], IMG,
        "{projection}"
    );
    assert_eq!(projection["attachments"]["items"][0]["filename"], IMG);
    assert_eq!(projection["attachments"]["items"][1]["ics"]["summary"], IMG);

    for (path, page) in console_pages(srv.http_addr, "hostile", &key).await {
        assert!(!page.contains("<img src=x"), "{path}");
        assert!(!page.contains("<script>alert"), "{path}");
        assert_eq!(script_elements(&page).len(), 1, "{path}");
    }
    // The standalone permalink escapes the same payloads.
    let (_, page) = http_get_text(srv.http_addr, &format!("/ui/message/{id}")).await;
    assert!(!page.contains("<img src=x"), "{page}");
    assert!(!page.contains("<script>alert"), "{page}");

    let (st, page) = http_get_text(srv.http_addr, "/ui/inbox/a%22%3E%3Cb").await;
    assert_eq!(st, 200);
    assert!(page.contains(r#"data-inbox="a&quot;&gt;&lt;b""#), "{page}");
    assert!(!page.contains(r#"data-inbox="a">"#), "{page}");
}

/// AC27: one policy string, byte for byte, on every UI route.
#[tokio::test]
async fn every_ui_route_ships_the_one_policy_byte_for_byte() {
    let srv = start().await;
    let key = seeded_thread_key(srv.http_addr, "policy").await;
    let (_, list) = http_json(
        srv.http_addr,
        "GET",
        "/api/v1/inboxes/policy/messages",
        None,
    )
    .await;
    let id = list["emails"][0]["id"].as_str().unwrap().to_string();
    let mut pages = console_pages(srv.http_addr, "policy", &key).await;
    let (_, message) = http_get_text(srv.http_addr, &format!("/ui/message/{id}")).await;
    pages.push(("message".into(), message));
    let meta = format!(r#"<meta http-equiv="Content-Security-Policy" content="{POLICY}">"#);
    for (path, page) in pages {
        assert!(page.contains(&meta), "{path}");
    }
}

/// AC28: the console loads nothing from outside.
#[tokio::test]
async fn the_console_loads_nothing_from_outside() {
    let srv = start().await;
    // The one link a page carries is its same-origin tab icon.
    let icon = r#"<link rel="icon" href="/favicon.svg" type="image/svg+xml">"#;
    for (path, page) in console_pages(srv.http_addr, "benign", "k").await {
        assert_eq!(
            page.matches("<link").count(),
            1,
            "{path}: only the icon link"
        );
        let page = page.replacen(icon, "", 1);
        for external in [
            "http://",
            "https://",
            "<link",
            "@import",
            "url(",
            "@font-face",
            "src=\"//",
            "href=\"//",
        ] {
            assert!(!page.contains(external), "{path} contains {external}");
        }
    }
}

/// AC29: both themes, reduced motion, and exactly one pane at phone width.
#[tokio::test]
async fn the_stylesheet_shows_one_pane_at_phone_width_and_has_both_themes() {
    let srv = start().await;
    let (_, page) = http_get_text(srv.http_addr, "/").await;
    let css = style_element(&page);
    assert!(css.contains("@media (prefers-color-scheme: dark)"));
    assert!(css.contains("@media (prefers-reduced-motion: reduce)"));
    // The reduced-motion rule must name the selector that animates the ring
    // (a weaker selector loses the cascade whatever its order).
    let calm = squeezed(block_after(css, "@media (prefers-reduced-motion: reduce)"));
    assert!(calm.contains(".live-on.pulse::after"), "{calm}");
    assert!(calm.contains("animation:none"), "{calm}");
    assert_eq!(css.matches("@media (max-width: 680px)").count(), 1);
    let phone = squeezed(block_after(css, "@media (max-width: 680px)"));
    assert!(phone.contains("#panes>.pane{display:none}"), "{phone}");
    // Decision 0148: the list of visible panes covers the directory, the
    // stream, the reader and the wall; each value of `data-pane` shows
    // exactly one of them.
    assert!(
        phone.contains(
            r##"#panes[data-pane="inboxes"]>#inboxes,#panes[data-pane="stream"]>#stream,#panes[data-pane="reader"]>#reader,#panes[data-pane="wall"]>#wall{display:block}"##
        ),
        "{phone}"
    );
    assert_eq!(phone.matches("{display:block}").count(), 1, "{phone}");
    // Opening a tile shows the reader alone; closing it shows the wall alone.
    let script = served_script(srv.http_addr).await;
    let open = script
        .split_once("function openTile(item) {")
        .and_then(|(_, rest)| rest.split_once("\n}\n"))
        .unwrap()
        .0;
    assert!(open.contains("panes.dataset.pane = 'reader';"), "{open}");
    let back = script
        .split_once("$('back').addEventListener('click', () => {")
        .and_then(|(_, rest)| rest.split_once("\n});\n"))
        .unwrap()
        .0;
    assert!(back.contains("panes.dataset.pane = 'wall';"), "{back}");
    assert!(back.contains("panes.dataset.open = 'false';"), "{back}");
    // Wider than a phone, the wall's side panel shows only while open, and
    // at tablet width an open panel replaces the wall.
    assert!(
        squeezed(css).contains(
            r##"#panes[data-view="wall"]:not([data-open="true"])>#reader{display:none;}"##
        ),
        "the closed panel is hidden"
    );
    let tablet = squeezed(block_after(css, "@media (max-width: 1080px)"));
    assert!(
        tablet.contains(r##"#panes[data-pane="reader"]>#wall{display:none;}"##),
        "{tablet}"
    );
    let dark = block_after(css, "@media (prefers-color-scheme: dark)");
    assert!(squeezed(dark).contains("color-scheme:dark"));
    // The media query's own name ends in `color-scheme: dark` too.
    let outside = css
        .replace(dark, "")
        .replace("@media (prefers-color-scheme: dark)", "");
    assert!(
        !squeezed(&outside).contains("color-scheme:dark"),
        "only the dark block may ask for the dark scheme"
    );
}

/// Review finding (security): the console's Clear inbox is a destructive
/// control and the CSP is a meta tag (no `frame-ancestors`), so every UI
/// route, errors included, refuses framing by header.
#[tokio::test]
async fn every_ui_route_refuses_framing_by_header() {
    let srv = start().await;
    let key = seeded_thread_key(srv.http_addr, "framed").await;
    for path in [
        "/".to_string(),
        "/ui/inbox/framed".to_string(),
        format!("/ui/inbox/framed/thread/{key}"),
        "/ui/message/no-such-id".to_string(),
        "/ui/inbox/framed/thread/no-such-key".to_string(),
    ] {
        let (_, head) = http_head_text(srv.http_addr, &path).await;
        assert!(
            head.lines()
                .any(|l| l.eq_ignore_ascii_case("x-frame-options: DENY")),
            "{path} must carry X-Frame-Options: DENY: {head}"
        );
    }
}

/// Review findings (low): the poll must not rebuild interactive nodes when
/// nothing changed, and a deterministic analysis failure must not be
/// retried forever. No JavaScript engine runs in a gate, so both are pinned
/// on the served bytes.
#[tokio::test]
async fn the_script_keeps_unchanged_nodes_and_settles_a_failed_analysis() {
    let srv = start().await;
    let (_, page) = http_get_text(srv.http_addr, "/ui/inbox/anywhere").await;
    let script = the_executable_script(&page);
    for needle in [
        "if (key !== railKey) {",
        "if (key === clearKey) return;",
        "result.body.error === 'deliverability analysis failed'",
        "terminal: true",
        "record.retryAt = again ? tickCount + 1 : Infinity;",
    ] {
        assert!(script.contains(needle), "missing {needle:?}: {script}");
    }
}

/// R2.2: the counters say what they count, in the bar the server renders.
#[tokio::test]
async fn the_status_bar_labels_its_counters_as_lifetime_and_cap_eviction() {
    let srv = start().await;
    let (_, page) = http_get_text(srv.http_addr, "/").await;
    assert!(
        page.contains(r#"<b id="count-accepted">–</b> accepted (lifetime)"#),
        "{page}"
    );
    assert!(
        page.contains(r#"<b id="count-dropped">–</b> dropped (evicted by cap, lifetime)"#),
        "{page}"
    );
    assert!(
        page.contains(r#"title="Mail evicted by the per-inbox cap over the store's lifetime""#),
        "{page}"
    );
}

/// An inbox name is client-controlled (the SMTP AUTH user) and the rail
/// shows it to every visitor: the server-rendered rail label, `<title>` and
/// stream title must carry it as escaped text, never as markup.
#[tokio::test]
async fn a_markup_named_inbox_is_escaped_in_the_rail_title_and_stream_title() {
    const NAME: &str = "<img src=x onerror=alert(1)>";
    const ENCODED: &str = "%3Cimg%20src%3Dx%20onerror%3Dalert(1)%3E";
    let srv = start().await;
    send_headers(srv.smtp_addr, NAME, &[], "hello").await;
    let (_, names) = http_json(srv.http_addr, "GET", "/api/v1/inboxes", None).await;
    assert!(names.to_string().contains("onerror"), "seeded: {names}");

    for path in ["/".to_string(), format!("/ui/inbox/{ENCODED}")] {
        let (st, page) = http_get_text(srv.http_addr, &path).await;
        assert_eq!(st, 200, "{path}");
        assert!(!page.contains("<img src=x"), "{path}: raw markup in {page}");
        assert!(
            page.contains("&lt;img src=x onerror=alert(1)&gt;"),
            "{path}: the name is shown as escaped text"
        );
    }
    let (_, page) = http_get_text(srv.http_addr, &format!("/ui/inbox/{ENCODED}")).await;
    assert!(
        page.contains("<title>&lt;img src=x onerror=alert(1)&gt; · Swarmail</title>")
            || page.contains("&lt;img src=x onerror=alert(1)&gt; · Swarmail</title>"),
        "{page}"
    );
    assert!(
        page.contains(r#"id="stream-title">&lt;img src=x onerror=alert(1)&gt;</span>"#),
        "{page}"
    );
}

/// The legacy link list is a fallback for a settled projection that stored no
/// occurrences: capped like every list on the page, never painted while the
/// projection is loading or failed (one mail may carry millions of URLs).
#[tokio::test]
async fn the_bare_link_fallback_is_capped_and_waits_for_a_settled_projection() {
    let srv = start().await;
    let script = served_script(srv.http_addr).await;
    assert!(script.contains("const LIST_CAP = 250;"), "{script}");
    assert!(
        script.contains("Math.min(bare.length, LIST_CAP)"),
        "the fallback is bounded"
    );
    assert!(
        script.contains("} else if (ready) {\n    // The projection is settled"),
        "the fallback runs only for a settled projection"
    );
    assert!(
        !script.contains("for (const url of email.links"),
        "unbounded loop"
    );
    assert!(script.contains("'Links loading…'"));
    assert!(script.contains("'Links unavailable — retrying'"));
    // An in-flight fetch is never queued a second time.
    assert!(script.contains("if (id === fetching) return;"));
}

/// The console has a tab icon: every page links /favicon.svg, which is
/// served as SVG with no script, and /favicon.ico answers with the same mark.
#[tokio::test]
async fn every_page_links_a_served_favicon() {
    let srv = start().await;
    let addr = srv.http_addr;
    for path in ["/", "/ui/inbox/icon"] {
        let (status, page) = http_get_text(addr, path).await;
        assert_eq!(status, 200, "{path}");
        assert!(
            page.contains(r#"<link rel="icon" href="/favicon.svg" type="image/svg+xml">"#),
            "{path} links the icon"
        );
    }
    for path in ["/favicon.svg", "/favicon.ico"] {
        let (status, head) = http_head_text(addr, path).await;
        assert_eq!(status, 200, "{path}");
        let head = head.to_ascii_lowercase();
        assert!(
            head.contains("content-type: image/svg+xml"),
            "{path}: {head}"
        );
        let (_, body) = http_get_text(addr, path).await;
        assert!(body.starts_with("<svg"), "{path} is the SVG mark");
        assert!(
            !body.to_ascii_lowercase().contains("<script"),
            "{path} carries no script"
        );
    }
}

// ---------- the preview document (issue #374, decision 0135) ----------

const PREVIEW_CSP: &str = "default-src 'none'; img-src data:; style-src 'unsafe-inline'; script-src 'none'; object-src 'none'; frame-src 'none'; base-uri 'none'; form-action 'none'; frame-ancestors 'self'; sandbox";
const PREVIEW_REMOTE_CSP: &str = "default-src 'none'; img-src data: https: http:; style-src 'unsafe-inline' https: http:; font-src https: http:; script-src 'none'; object-src 'none'; frame-src 'none'; base-uri 'none'; form-action 'none'; frame-ancestors 'self'; sandbox";

/// One raw HTTP exchange: (status, head, body), any method and headers.
async fn exchange(
    addr: std::net::SocketAddr,
    method: &str,
    path: &str,
    headers: &[&str],
) -> (u16, String, String) {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let mut req = format!("{method} {path} HTTP/1.1\r\nConnection: close\r\n");
    if !headers.iter().any(|h| h.starts_with("Host:")) {
        req.push_str(&format!("Host: {addr}\r\n"));
    }
    for header in headers {
        req.push_str(header);
        req.push_str("\r\n");
    }
    req.push_str("Content-Length: 0\r\n\r\n");
    let mut stream = tokio::net::TcpStream::connect(addr).await.unwrap();
    stream.write_all(req.as_bytes()).await.unwrap();
    let mut buf = Vec::new();
    tokio::time::timeout(common::HELPER_DEADLINE, stream.read_to_end(&mut buf))
        .await
        .expect("the server answers within the helper deadline")
        .expect("the response reads to EOF");
    let text = String::from_utf8(buf).expect("a UTF-8 response");
    let (head, body) = text.split_once("\r\n\r\n").expect("a complete response");
    let status = head.split(' ').nth(1).unwrap().parse().unwrap();
    (status, head.to_string(), body.to_string())
}

/// The value of a response header, by case-insensitive name.
fn header<'h>(head: &'h str, name: &str) -> Option<&'h str> {
    head.lines().skip(1).find_map(|line| {
        let (key, value) = line.split_once(':')?;
        key.eq_ignore_ascii_case(name).then(|| value.trim())
    })
}

/// The document headers every preview answer carries (AC2).
fn assert_preview_headers(head: &str, policy: &str) {
    for (name, value) in [
        ("cache-control", "no-store"),
        ("x-content-type-options", "nosniff"),
        ("referrer-policy", "no-referrer"),
        ("x-frame-options", "SAMEORIGIN"),
        ("content-security-policy", policy),
    ] {
        assert_eq!(header(head, name), Some(value), "{name}: {head}");
    }
}

/// Deliver `raw` over real SMTP into `inbox`; the stored id.
async fn deliver(addr: std::net::SocketAddr, inbox: &str, raw: &str) -> String {
    let mut conn = SmtpConn::connect(addr).await;
    conn.send("EHLO preview-test").await;
    conn.reply_multi().await;
    let auth = base64::Engine::encode(
        &base64::engine::general_purpose::STANDARD,
        format!("\0{inbox}\0x"),
    );
    conn.send(&format!("AUTH PLAIN {auth}")).await;
    assert!(conn.reply().await.starts_with("235"));
    for line in ["MAIL FROM:<s@x.io>", "RCPT TO:<r@x.io>"] {
        conn.send(line).await;
        assert!(conn.reply().await.starts_with("250"));
    }
    let accepted = conn.data(raw).await;
    assert!(accepted.starts_with("250"), "{accepted}");
    accepted.split_whitespace().last().unwrap().to_string()
}

fn b64(bytes: &[u8]) -> String {
    base64::Engine::encode(&base64::engine::general_purpose::STANDARD, bytes)
}

const PIXEL: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x01\0\0\0\x01\x08\x06\0\0\0\x1f\x15\xc4\x89\0\0\0\rIDATx\x9cc\xf8\xcf\xc0\xf0\x1f\0\x05\0\x01\xff\x89\x99=\x1d\0\0\0\0IEND\xaeB`\x82";

/// A multipart/related mail: the HTML, then base64 parts with the headers
/// given.
fn related_mail(html: &str, parts: &[(&str, &[u8])]) -> String {
    let mut raw = String::from(
        "From: s@x.io\r\nTo: r@x.io\r\nSubject: preview\r\nMIME-Version: 1.0\r\n\
         Content-Type: multipart/related; boundary=b\r\n\r\n\
         --b\r\nContent-Type: text/html; charset=utf-8\r\n\r\n",
    );
    raw.push_str(html);
    raw.push_str("\r\n");
    for (headers, bytes) in parts {
        raw.push_str(&format!(
            "--b\r\n{headers}\r\nContent-Transfer-Encoding: base64\r\n\r\n{}\r\n",
            b64(bytes)
        ));
    }
    raw.push_str("--b--\r\n");
    raw
}

/// AC3–AC5 over the wire: a referenced inline PNG becomes a `data:` URI of
/// exactly the bytes sent; SVG, an attachment-disposition part, a missing
/// and an ambiguous ID, an unreferenced image and a remote image stay as
/// sent, and nothing but the referenced raster is published.
#[tokio::test]
async fn the_preview_inlines_only_referenced_stored_raster_parts() {
    let srv = start().await;
    let html = "<p><img src=\"cid:logo@x\"><img src=\"cid:vector\"><img src=\"cid:filed\">\
                <img src=\"cid:gone\"><img src=\"cid:twin\"><img src=\"https://tracker.example/p.gif\"></p>";
    let unreferenced: &[u8] = b"GIF89a unreferenced bytes";
    let raw = related_mail(
        html,
        &[
            ("Content-Type: image/png\r\nContent-ID: <logo@x>", PIXEL),
            (
                "Content-Type: image/svg+xml\r\nContent-ID: <vector>",
                b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>",
            ),
            (
                "Content-Type: image/png\r\nContent-ID: <filed>\r\nContent-Disposition: attachment; filename=f.png",
                PIXEL,
            ),
            ("Content-Type: image/png\r\nContent-ID: <twin>", PIXEL),
            ("Content-Type: image/gif\r\nContent-ID: <twin>", b"GIF89a"),
            (
                "Content-Type: image/gif\r\nContent-ID: <spare>",
                unreferenced,
            ),
        ],
    );
    let id = deliver(srv.smtp_addr, "pv-inline", &raw).await;
    let (status, head, body) = exchange(
        srv.http_addr,
        "GET",
        &format!("/ui/message/{id}/preview"),
        &[],
    )
    .await;
    assert_eq!(status, 200, "{head}{body}");
    assert_eq!(
        header(&head, "content-type"),
        Some("text/html; charset=utf-8")
    );
    assert_preview_headers(&head, PREVIEW_CSP);
    let inlined = format!("<img src=\"data:image/png;base64,{}\">", b64(PIXEL));
    assert_eq!(
        body,
        html.replace("<img src=\"cid:logo@x\">", &inlined),
        "only the referenced inline raster changes"
    );
    assert_eq!(body.matches("data:").count(), 1, "{body}");
    assert!(
        !body.contains(&b64(unreferenced)),
        "an unreferenced image is never published"
    );

    // The stored record is untouched: the HTML and the projection read as
    // they did, and the projection still carries no bytes.
    let (_, email) = http_json(
        srv.http_addr,
        "GET",
        &format!("/api/v1/messages/{id}"),
        None,
    )
    .await;
    assert_eq!(email["html"].as_str().unwrap(), html);
    let (_, projection) = http_json(
        srv.http_addr,
        "GET",
        &format!("/api/v1/messages/{id}/projection"),
        None,
    )
    .await;
    assert_eq!(projection["attachments"]["total"], 6, "{projection}");
    assert!(
        !projection.to_string().contains(&b64(PIXEL)),
        "{projection}"
    );
}

/// AC3: the preview of a restored mail equals the preview before the
/// restart — the identity lookup reads only what the store kept.
#[tokio::test]
async fn the_preview_survives_a_restart_byte_for_byte() {
    let dir = tempfile::TempDir::with_prefix("swarmail-e2e-preview-").unwrap();
    let db = dir.path().join("mail.db");
    let serve = || {
        let db = db.clone();
        common::start_with(move |mut c| {
            c.data_file = Some(db);
            c
        })
    };
    let srv = serve().await;
    let raw = related_mail(
        "<img src=cid:a>",
        &[("Content-Type: image/png\r\nContent-ID: <a>", PIXEL)],
    );
    let id = deliver(srv.smtp_addr, "pv-restart", &raw).await;
    let path = format!("/ui/message/{id}/preview");
    let (_, _, before) = exchange(srv.http_addr, "GET", &path, &[]).await;
    assert!(before.contains(&b64(PIXEL)), "{before}");
    srv.stop().await;
    let srv = serve().await;
    let (status, _, after) = exchange(srv.http_addr, "GET", &path, &[]).await;
    assert_eq!(status, 200);
    assert_eq!(after, before);
    srv.stop().await;
}

/// AC1–AC2: both policies, HEAD equal to GET without a body, and the
/// remote toggle changing only the policy.
#[tokio::test]
async fn the_preview_serves_both_policies_and_head() {
    let srv = start().await;
    let raw = "From: s@x.io\r\nTo: r@x.io\r\nSubject: p\r\nContent-Type: text/html\r\n\r\n\
               <link rel=stylesheet href=https://cdn.example/s.css><img src=https://cdn.example/i.png>\r\n";
    let id = deliver(srv.smtp_addr, "pv-policy", raw).await;
    let path = format!("/ui/message/{id}/preview");
    let (status, get_head, off) = exchange(srv.http_addr, "GET", &path, &[]).await;
    assert_eq!(status, 200);
    assert_preview_headers(&get_head, PREVIEW_CSP);
    let (status, remote_head, on) =
        exchange(srv.http_addr, "GET", &format!("{path}?remote=1"), &[]).await;
    assert_eq!(status, 200);
    assert_preview_headers(&remote_head, PREVIEW_REMOTE_CSP);
    assert_eq!(on, off, "the toggle changes the policy, not the document");
    for (query, policy) in [("", PREVIEW_CSP), ("?remote=1", PREVIEW_REMOTE_CSP)] {
        let (status, head, body) =
            exchange(srv.http_addr, "HEAD", &format!("{path}{query}"), &[]).await;
        assert_eq!(status, 200);
        assert_eq!(body, "", "HEAD has no body");
        assert_preview_headers(&head, policy);
        assert_eq!(
            header(&head, "content-type"),
            Some("text/html; charset=utf-8")
        );
    }
}

/// AC1–AC2, AC6: every refusal is the JSON error the API uses, under the
/// same document headers — a closed query, an unknown id, an unsupported
/// method, and HTML over the source cap.
#[tokio::test]
async fn the_preview_refusals_keep_the_document_headers() {
    let srv = start().await;
    let big = format!(
        "From: s@x.io\r\nTo: r@x.io\r\nSubject: big\r\nContent-Type: text/html\r\n\r\n{}\r\n",
        "x".repeat(2 << 20)
    );
    let id = deliver(srv.smtp_addr, "pv-refuse", &big).await;
    for (method, path, status, needle) in [
        (
            "GET",
            format!("/ui/message/{id}/preview?remote=0"),
            400,
            "exactly remote=1",
        ),
        (
            "GET",
            format!("/ui/message/{id}/preview?remote=1&x=1"),
            400,
            "exactly remote=1",
        ),
        (
            "GET",
            "/ui/message/no-such-id/preview".into(),
            404,
            "message not found",
        ),
        (
            "POST",
            format!("/ui/message/{id}/preview"),
            405,
            "GET and HEAD only",
        ),
        (
            "DELETE",
            format!("/ui/message/{id}/preview"),
            405,
            "GET and HEAD only",
        ),
        (
            "GET",
            format!("/ui/message/{id}/preview"),
            413,
            "byte budget",
        ),
    ] {
        let (st, head, body) = exchange(srv.http_addr, method, &path, &[]).await;
        assert_eq!(st, status, "{method} {path}: {body}");
        assert_eq!(
            header(&head, "content-type"),
            Some("application/json"),
            "{path}"
        );
        let error: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert!(
            error["error"].as_str().unwrap().contains(needle),
            "{path}: {body}"
        );
        assert_preview_headers(&head, PREVIEW_CSP);
    }
    let (_, head, _) = exchange(
        srv.http_addr,
        "PUT",
        &format!("/ui/message/{id}/preview"),
        &[],
    )
    .await;
    assert_eq!(header(&head, "allow"), Some("GET,HEAD"), "{head}");
}

/// AC5: scripts and forms are refused by the policy in both modes, and the
/// display transformation removes what CSP does not govern — clicked
/// navigation, refresh, base URLs and resource hints.
#[tokio::test]
async fn the_preview_refuses_scripts_forms_and_navigation() {
    let srv = start().await;
    let html = "<base href=https://t.example/><meta http-equiv=refresh content=\"0;url=https://t.example/r\">\
                <link rel=dns-prefetch href=//t.example><link rel=preconnect href=https://t.example>\
                <script>parent.document.title='x'</script><img src=x onerror=alert(1)>\
                <form action=https://t.example/f><input name=q><button>go</button></form>\
                <a href=https://t.example/c ping=https://t.example/p target=_top>click</a>\
                <iframe src=https://t.example/f></iframe><object data=https://t.example/o></object>";
    let raw = format!(
        "From: s@x.io\r\nTo: r@x.io\r\nSubject: h\r\nContent-Type: text/html\r\n\r\n{html}\r\n"
    );
    let id = deliver(srv.smtp_addr, "pv-hostile", &raw).await;
    for query in ["", "?remote=1"] {
        let (status, head, body) = exchange(
            srv.http_addr,
            "GET",
            &format!("/ui/message/{id}/preview{query}"),
            &[],
        )
        .await;
        assert_eq!(status, 200);
        let policy = header(&head, "content-security-policy").unwrap();
        for directive in [
            "script-src 'none'",
            "form-action 'none'",
            "object-src 'none'",
            "frame-src 'none'",
            "base-uri 'none'",
        ] {
            assert!(policy.split("; ").any(|d| d == directive), "{policy}");
        }
        assert!(policy.ends_with("; sandbox"), "a bare sandbox: {policy}");
        assert!(!policy.contains("allow-"), "{policy}");
        for gone in [
            "<base",
            "<meta",
            "<link",
            "href=https://t.example/c",
            "ping=",
        ] {
            assert!(!body.contains(gone), "{gone} survived: {body}");
        }
        assert!(body.contains("<a   target=_top>click</a>"), "{body}");
    }
}

/// AC2, AC10: the console and the legacy page keep DENY; the preview alone
/// is SAMEORIGIN. The plane guard refuses a hostile Origin, `null` and a
/// rebound Host before the route on every method, with its own envelope.
#[tokio::test]
async fn the_preview_sits_behind_the_guard_and_alone_admits_framing() {
    let srv = start().await;
    let id = deliver(
        srv.smtp_addr,
        "pv-guard",
        "From: s@x.io\r\nTo: r@x.io\r\nSubject: g\r\nContent-Type: text/html\r\n\r\n<p>g</p>\r\n",
    )
    .await;
    let path = format!("/ui/message/{id}/preview");
    let port = srv.http_addr.port();
    let hostile = format!("Origin: http://attacker.example:{port}");
    let rebound = format!("Host: attacker.example:{port}");
    let own = format!("Origin: http://127.0.0.1:{port}");
    for method in ["GET", "HEAD", "POST"] {
        for refused in [hostile.as_str(), rebound.as_str(), "Origin: null"] {
            let (status, head, _) = exchange(srv.http_addr, method, &path, &[refused]).await;
            assert_eq!(status, 403, "{method} {refused}: {head}");
            assert_eq!(
                header(&head, "content-security-policy"),
                None,
                "the guard's own envelope"
            );
        }
    }
    let (status, _, body) = exchange(srv.http_addr, "GET", &path, &[own.as_str()]).await;
    assert_eq!(status, 200);
    assert!(body.starts_with("<p>g</p>"), "{body}");
    let (_, head, _) = exchange(srv.http_addr, "GET", &format!("/ui/message/{id}"), &[]).await;
    assert_eq!(header(&head, "x-frame-options"), Some("DENY"));
    let (_, head, _) = exchange(srv.http_addr, "GET", &path, &[]).await;
    assert_eq!(header(&head, "x-frame-options"), Some("SAMEORIGIN"));
}

/// AC8–AC9 on the served bytes (no browser runs in a gate): the console's
/// button and warning, consent reset on a new selection, the stale-click
/// guard, the frame kept in its own slot, and the trusted note naming every
/// omission class with the numbers the server enforces — the same text the
/// legacy page carries.
#[tokio::test]
async fn the_console_offers_remote_content_per_selection_only() {
    let srv = start().await;
    let script = served_script(srv.http_addr).await;
    for needle in [
        "'Load remote content'",
        "Loading contacts the sender's hosts.",
        "if (id !== selectedId) remoteFor = null;",
        "if (selectedId !== id || previewFor !== id) return;",
        "load.disabled = true;",
        "frame.src = previewSrc(id, true);",
        "(remote ? '?remote=1' : '')",
        "previewSlot.hidden = !preview;",
    ] {
        assert!(script.contains(needle), "the script lacks {needle}");
    }
    assert!(
        !script.contains("remoteFor = localStorage"),
        "no stored consent"
    );
    let note_at = script.find("const PREVIEW_NOTE =").unwrap();
    let note = &script[note_at..];
    let note = &note[note.find('\'').unwrap() + 1..];
    let note = &note[..note.find('\'').unwrap()];
    for needle in [
        "PNG, JPEG, GIF or WebP",
        "256 KiB each and 2 MiB per preview",
        "Missing or ambiguous Content-IDs",
        "SVG",
        "parts marked as attachments",
        "CSS or srcset",
        "unstored or mismatched bytes",
        "mail over 8 MiB",
        "HTML over 2 MiB, or a preview over 4 MiB",
    ] {
        assert!(note.contains(needle), "the note lacks {needle}: {note}");
    }
    let id = deliver(
        srv.smtp_addr,
        "pv-note",
        "From: s@x.io\r\nTo: r@x.io\r\nSubject: n\r\nContent-Type: text/html\r\n\r\n<p>n</p>\r\n",
    )
    .await;
    let (_, page) = http_get_text(srv.http_addr, &format!("/ui/message/{id}")).await;
    assert!(page.contains(note), "the legacy page carries the same note");
}

// ---------- the live stream and the inbox wall (issue #507, decision 0148) ----------

/// The script's body of `function name(…) {`, to its closing brace at the
/// start of a line.
fn function_body<'s>(script: &'s str, head: &str) -> &'s str {
    script
        .split_once(head)
        .and_then(|(_, rest)| rest.split_once("\n}\n"))
        .unwrap_or_else(|| panic!("the script has no {head}"))
        .0
}

/// Each view has its own URL, so a reload keeps it: `/` is the stream and
/// `/ui/wall` the wall. The status bar switches between them with ordinary
/// links and marks the current one; an inbox page marks neither. The wall
/// takes no query.
#[tokio::test]
async fn the_stream_and_the_wall_have_their_own_urls() {
    let srv = start().await;
    let stream_link = r#"<a href="/" aria-current="page">Stream</a>"#;
    let wall_link = r#"<a href="/ui/wall" aria-current="page">Wall</a>"#;
    let (st, root) = http_get_text(srv.http_addr, "/").await;
    assert_eq!(st, 200);
    assert!(
        root.contains(stream_link) && !root.contains(wall_link),
        "{root}"
    );
    assert!(root.contains(r#"data-view="stream""#));
    assert!(root.contains("<title>stream · Swarmail</title>"));
    let (st, wall) = http_get_text(srv.http_addr, "/ui/wall").await;
    assert_eq!(st, 200);
    assert!(
        wall.contains(wall_link) && !wall.contains(stream_link),
        "{wall}"
    );
    assert!(wall.contains(
        r#"<div id="view" class="tiles" data-inbox="" data-view="wall" data-route-domain="">"#
    ));
    assert!(wall.contains("<title>wall · Swarmail</title>"));
    let (_, inbox) = http_get_text(srv.http_addr, "/ui/inbox/views").await;
    assert!(inbox.contains(
        r#"<nav class="views" aria-label="Views"><a href="/">Stream</a><a href="/ui/wall">Wall</a></nav>"#
    ));
    // One status bar per page, the same bar on every view.
    for page in [&root, &wall, &inbox] {
        assert_eq!(
            page.matches(r#"<header id="status" class="bar">"#).count(),
            1
        );
    }
    let (st, body) = http_json(srv.http_addr, "GET", "/ui/wall?sort=name", None).await;
    assert_eq!(st, 400, "{body}");
    assert!(
        body["error"]
            .as_str()
            .unwrap()
            .starts_with("invalid wall query")
    );
    // The script picks its console from the view the server named.
    let script = served_script(srv.http_addr).await;
    assert!(script.contains("view.dataset.view === 'stream' || view.dataset.view === 'wall'"));
}

/// The root keeps the paged inbox directory of decision 0044 §3 behind a
/// disclosure on the stream: closed by default, open when the request asks
/// for a page of it.
#[tokio::test]
async fn the_stream_keeps_the_paged_directory_behind_a_disclosure() {
    let srv = start().await;
    seed(srv.http_addr, "dir-a", r#"{"to": "u@x.io"}"#).await;
    let (_, page) = http_get_text(srv.http_addr, "/").await;
    assert!(
        page.contains(r#"<details class="directory" id="directory"><summary>Inbox directory</summary><nav id="inboxes""#),
        "{page}"
    );
    let (_, page) = http_get_text(srv.http_addr, "/?limit=1").await;
    assert!(
        page.contains(r#"<details class="directory" id="directory" open>"#),
        "{page}"
    );
    // The directory is read only while it is open on the stream.
    let script = served_script(srv.http_addr).await;
    assert!(script.contains("(mode === 'inbox' || (directory !== null && directory.open))"));
    assert!(script.contains("railWanted() ? readInboxes() : null"));
}

/// The stream opens the one store-wide feed; an inbox page opens its own;
/// the wall opens none at boot, and the store-wide feed only while a mail
/// search runs (decision 0148, mail search clarification). One
/// construction site, one connection per page: opening replaces the page's
/// connection, and a closed connection's late callbacks are ignored.
#[tokio::test]
async fn each_view_opens_at_most_one_feed() {
    let srv = start().await;
    let script = served_script(srv.http_addr).await;
    assert_eq!(script.matches("new EventSource(").count(), 1);
    let open = function_body(&script, "function openFeed(path) {");
    assert!(
        open.contains("const source = new EventSource(path);"),
        "{open}"
    );
    assert!(open.contains("feed = source;"), "{open}");
    assert!(
        open.contains("if (feed === source) handler(event);"),
        "{open}"
    );
    let path = function_body(&script, "function feedPath() {");
    assert!(
        path.contains("if (mode === 'stream') return STORE_FEED;"),
        "{path}"
    );
    assert!(
        path.contains("if (mode === 'inbox' && inbox && addressable(inbox)) return api('feed');"),
        "{path}"
    );
    assert!(path.contains("return null;"), "{path}");
    assert_eq!(script.matches("'/api/v1/feed'").count(), 1);
    assert!(script.contains("const STORE_FEED = '/api/v1/feed';"));
    // openFeed is called at boot with the page's path, and on the wall by
    // the search, which closes it again when the query is cleared.
    assert_eq!(
        script.matches("openFeed(").count(),
        3,
        "definition and two callers"
    );
    let edited = function_body(&script, "function searchEdited() {");
    assert!(
        edited.contains("if (mode === 'wall') openFeed(STORE_FEED);"),
        "{edited}"
    );
    let end = function_body(&script, "function endSearch() {");
    assert!(end.contains("if (mode === 'wall') closeFeed();"), "{end}");
    let close = function_body(&script, "function closeFeed() {");
    assert!(
        close.contains("feed.close();") && close.contains("feed = null;"),
        "{close}"
    );
    for event in ["'threads'", "'begin'", "'rows'", "'end'", "'arrival'"] {
        assert!(
            open.contains(&format!("source.addEventListener(\n    {event}"))
                || open.contains(&format!("source.addEventListener({event}")),
            "the feed listens for {event}"
        );
    }
    // The served route speaks those events.
    let mut feed = SseReader::open(srv.http_addr, "/api/v1/feed").await;
    assert_eq!(
        feed.next_frame().await,
        ("begin".into(), r#"{"reason":"initial"}"#.into())
    );
    assert_eq!(feed.next_frame().await, ("end".into(), "{}".into()));
}

/// An inbox may be named "." or "..": only blank and control-bearing names
/// are refused. A browser resolves such a path segment, percent-encoded or
/// not, before it sends the request, so `/api/v1/inboxes/../messages` would
/// reach `/api/v1/messages`. The console never builds an inbox route for
/// such a name: every function that calls `api(` checks `addressable`
/// first. The inspector says why it shows no history or Clear, and the
/// mail itself is still read by id.
#[tokio::test]
async fn a_dot_segment_inbox_is_never_put_in_a_request_path() {
    let srv = start().await;
    for name in [".", ".."] {
        send_headers(srv.smtp_addr, name, &[], "dotted").await;
    }
    let (_, list) = http_json(srv.http_addr, "GET", "/api/v1/inboxes", None).await;
    let names: Vec<&str> = list
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["name"].as_str().unwrap())
        .collect();
    assert!(names.contains(&".") && names.contains(&".."), "{list}");
    let script = served_script(srv.http_addr).await;
    assert!(
        function_body(&script, "function addressable(name) {")
            .contains("return name !== '.' && name !== '..';")
    );
    let mut calls = 0;
    for (at, _) in script.match_indices("api(") {
        let before = &script[..at];
        if before.ends_with("function ")
            || before
                .chars()
                .last()
                .is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '.')
        {
            continue;
        }
        let start = ["\nfunction ", "\nasync function "]
            .iter()
            .filter_map(|head| before.rfind(head))
            .max()
            .expect("an inbox route is built inside a function");
        let end = start + script[start..].find("\n}\n").unwrap();
        assert!(
            at < end,
            "an inbox route outside a function: {}",
            &script[at..at + 60]
        );
        let body = &script[start..end];
        // The clear's target must equal `clearScope()`, which checks.
        assert!(
            body.contains("addressable(") || body.contains("target !== clearScope()"),
            "an inbox route without the dot-segment check: {body}"
        );
        calls += 1;
    }
    assert_eq!(calls, 6, "clear, two thread reads, two history reads, feed");
    // The inspector names the reason, and Clear is never offered or sent.
    assert!(script.contains(
        "'A browser cannot send a request for an inbox named “' + name + '”. Its history and Clear are not shown here.'"
    ));
    assert!(
        function_body(&script, "function historyPanel() {")
            .contains("if (!addressable(history.inbox)) body.appendChild(note(unaddressableNote(history.inbox)));")
    );
    assert!(
        function_body(&script, "function clearScope() {")
            .contains("return scope !== null && addressable(scope) ? scope : null;")
    );
    // The mail is read by its id, which never names the inbox.
    assert!(script.contains("readJson('/api/v1/messages/' + encodeURIComponent(id))"));
    srv.stop().await;
}

/// A scan is staged by id and published only at its end; rows are kept by
/// id, so a repeated notification never adds a row or reorders one; a
/// repair after lag or a reconnect marks the history as interrupted.
#[tokio::test]
async fn the_stream_stages_scans_and_keeps_one_row_per_id() {
    let srv = start().await;
    let script = served_script(srv.http_addr).await;
    let begin = function_body(&script, "function onBegin(data) {");
    assert!(begin.contains("staged = new Map();"), "{begin}");
    assert!(
        begin.contains("if (begins > 1 || (data && data.reason === 'lag')) {"),
        "{begin}"
    );
    assert!(begin.contains("interrupted = true;"), "{begin}");
    let end = function_body(&script, "function onEnd() {");
    assert!(end.contains("members = staged;"), "{end}");
    let arrival = function_body(&script, "function onArrival(s) {");
    assert!(
        arrival.contains("if (members.has(s.id)) return;"),
        "{arrival}"
    );
    for needle in [
        "Catching up with the store…",
        "may be missing",
        "if (a.received_ms !== b.received_ms) return b.received_ms - a.received_ms;",
        "return a.id < b.id ? 1 : a.id > b.id ? -1 : 0;",
        "el('span', 'newmark', 'new')",
        "const STREAM_PAGE = 200;",
        "shownRows += STREAM_PAGE;",
    ] {
        assert!(script.contains(needle), "the script lacks {needle}");
    }
}

/// The filters: inbox chips are a union (none chosen shows every inbox),
/// the code, link and attachment filters an intersection over the stored
/// presence the summary carries, and "Show all" clears them back.
#[tokio::test]
async fn the_stream_filters_are_a_union_of_inboxes_and_an_intersection_of_contents() {
    let srv = start().await;
    let (_, page) = http_get_text(srv.http_addr, "/").await;
    for (filter, label) in [
        ("code", "Has a code"),
        ("link", "Has a link"),
        ("attachment", "Has an attachment"),
    ] {
        assert!(
            page.contains(&format!(
                r#"<button class="fchip" type="button" data-filter="{filter}" aria-pressed="false">{label}</button>"#
            )),
            "{filter}"
        );
    }
    assert!(page.contains(
        r#"<button class="btn ghost" id="clear-filters" type="button">Show all</button>"#
    ));
    let script = served_script(srv.http_addr).await;
    let matches = function_body(&script, "function matches(s) {");
    for needle in [
        "if (chosenInboxes.size && !chosenInboxes.has(s.inbox)) return false;",
        "if (predicates.has('code') && !(s.codes && s.codes.total > 0)) return false;",
        "if (predicates.has('link') && !(s.links && s.links.total > 0)) return false;",
        "if (predicates.has('attachment') && !(s.attachment_count > 0)) return false;",
    ] {
        assert!(matches.contains(needle), "{needle}: {matches}");
    }
    let clear = script.split_once("$('clear-filters')").unwrap().1;
    assert!(clear.contains("chosenInboxes.clear();") && clear.contains("predicates.clear();"));
    // A stable colour class per inbox name, always beside the name as text.
    assert!(script.contains("return 'ib-' + (hash % PALETTE);"));
    assert!(script.contains("el('span', 'ibox-name', name)"));
}

/// Pause holds the painted list: it is offered only after the first scan,
/// it freezes a copy, counts distinct receipts the copy lacks across every
/// inbox (a lower bound after an interruption), and resume adds each of
/// them once, even if the store removed it since.
#[tokio::test]
async fn pause_freezes_the_list_and_resume_paints_every_observed_receipt() {
    let srv = start().await;
    let (_, page) = http_get_text(srv.http_addr, "/").await;
    assert!(page.contains(
        r#"<button class="btn pause" id="pause" type="button" aria-pressed="false" disabled><span class="pulse"></span><span>Live</span></button>"#
    ));
    let script = served_script(srv.http_addr).await;
    let toggle = function_body(&script, "function togglePause() {");
    for needle in [
        "if (!baseline) return;",
        "if (manualPause) release('pause');",
        "else hold('pause');",
    ] {
        assert!(toggle.contains(needle), "{needle}: {toggle}");
    }
    // Pause and an active search are two holds on one baseline: the first
    // takes it, receipts are counted once, and they are painted only when
    // both have ended.
    let hold = function_body(&script, "function hold(kind) {");
    assert!(hold.contains("if (first && baseline) freeze();"), "{hold}");
    let freeze = function_body(&script, "function freeze() {");
    assert!(freeze.contains("frozen = new Map(members);") && freeze.contains("pending.clear();"));
    let release = function_body(&script, "function release(kind) {");
    for needle in [
        "if (held() || frozen === null) return;",
        "for (const [id, s] of pending) {",
        "if (!members.has(id)) members.set(id, s);",
        // A repair scan still running publishes its membership at its end:
        // a released receipt joins it, so one removed since stays shown.
        "if (staged !== null && !staged.has(id)) staged.set(id, s);",
        "pending.clear();",
        "frozen = null;",
    ] {
        assert!(release.contains(needle), "{needle}: {release}");
    }
    assert!(
        function_body(&script, "function held() {").contains("return manualPause || searchHold;")
    );
    // A hold taken before the first scan ends starts from that scan.
    assert!(
        function_body(&script, "function onEnd() {").contains("if (first && held()) freeze();")
    );
    let observe = function_body(&script, "function observe(s) {");
    assert!(observe.contains(
        "if (frozen !== null && !frozen.has(s.id) && !pending.has(s.id)) pending.set(s.id, s);"
    ));
    let pause = function_body(&script, "function paintPause() {");
    assert!(pause.contains("node.disabled = !baseline;"));
    assert!(pause.contains("setPressed(node, manualPause);"));
    assert!(
        pause.contains(
            "'Paused · ' + (pausedInterrupted ? 'at least ' : '') + pending.size + ' new'"
        )
    );
    // The painted list while held is the frozen copy; rows seen in a scan
    // are observed even when the scan never finishes.
    assert!(script.contains("return frozen !== null ? frozen : members;"));
    assert!(
        function_body(&script, "function onRows(list) {").contains("if (baseline) observe(s);")
    );
}

/// The wall: one walk of every page of the inbox list (no request per
/// tile), sorts by latest activity, name or most mail with ties in server
/// name order, and hides only inboxes measured idle for more than ten
/// minutes. The age is "new" under a minute, minutes through exactly ten,
/// "idle" beyond, and a future stamp counts as now.
#[tokio::test]
async fn the_wall_walks_the_list_sorts_and_hides_idle() {
    let srv = start().await;
    let (_, page) = http_get_text(srv.http_addr, "/ui/wall").await;
    assert!(page.contains(
        r#"<select id="wall-sort"><option value="latest">Latest activity</option><option value="name">Name</option><option value="count">Most mail</option></select>"#
    ));
    assert!(page.contains(
        r#"<button class="fchip" type="button" id="hide-idle" aria-pressed="false">Hide idle</button>"#
    ));
    let script = served_script(srv.http_addr).await;
    let walk = function_body(&script, "async function readWall() {");
    assert!(walk.contains("readJson('/api/v1/inboxes?limit=' + WALL_PAGE + '&offset=' + offset)"));
    assert!(walk.contains("if (result.body.length < WALL_PAGE) break;"));
    assert!(walk.contains("wallItems = Array.from(seen.values());"));
    assert!(!walk.contains("/messages"), "no per-tile read: {walk}");
    let tile = function_body(&script, "function tile(item, now) {");
    assert!(!tile.contains("readJson"), "{tile}");
    let label = function_body(&script, "function ageLabel(age) {");
    assert!(label.contains("if (age < 60000) return 'new';"));
    assert!(label.contains("if (age <= IDLE_MS) return Math.floor(age / 60000) + ' min ago';"));
    assert!(label.contains("return 'idle';"));
    assert!(script.contains("const IDLE_MS = 600000;"));
    assert!(
        function_body(&script, "function ageOf(ms, now) {")
            .contains("return Math.max(0, now - ms);")
    );
    let order = function_body(&script, "function wallOrder(now) {");
    for needle in [
        "!(hideIdle && item.latest && ageOf(item.latest.received_ms, now) > IDLE_MS)",
        "const byName = (a, b) => a.order - b.order;",
        "if (wallSort === 'name') return items.sort(byName);",
        "const countOf = (item) => (item.count === null ? -1 : item.count);",
        "if (wallSort === 'count') return items.sort((a, b) => countOf(b) - countOf(a) || byName(a, b));",
        "return b.latest.received_ms - a.latest.received_ms || byName(a, b);",
    ] {
        assert!(order.contains(needle), "{needle}: {order}");
    }
    // The tile's answer: the first code, else the first link, else the
    // first attachment; an inbox with no mail says so with its address.
    let code = tile.find("'answer code'").unwrap();
    let link = tile.find("'answer link'").unwrap();
    let file = tile.find("'answer file'").unwrap();
    assert!(code < link && link < file, "{tile}");
    assert!(tile.contains("'No mail yet'") && tile.contains("emptyAddress(item.name)"));
    assert!(script.contains("'agent@' + name + '.' + domain"));
    // The ages move with the clock even without mail.
    assert!(
        function_body(&script, "async function tick() {")
            .contains("if (mode === 'wall') paintWall();")
    );
}

/// The wall's empty sentence is the server's, shown on an empty store and
/// hidden otherwise; with a route domain the page carries it for the
/// empty-tile address.
#[tokio::test]
async fn the_wall_empty_sentence_and_route_domain_come_from_the_server() {
    let srv = common::start_with(|mut c| {
        c.smtp.route_domain = Some("swarmail.test".into());
        c
    })
    .await;
    let (_, page) = http_get_text(srv.http_addr, "/ui/wall").await;
    assert!(
        page.contains(r#"<div class="empty" id="wall-empty">No inboxes yet"#),
        "{page}"
    );
    assert!(
        page.contains(r#"data-route-domain="swarmail.test""#),
        "{page}"
    );
    seed(srv.http_addr, "walled", r#"{"to": "u@x.io"}"#).await;
    let (_, page) = http_get_text(srv.http_addr, "/ui/wall").await;
    assert!(
        page.contains(r#"<div class="empty" id="wall-empty" hidden>"#),
        "{page}"
    );
    srv.stop().await;
}

/// The shared inspector: codes in large type with copy, links as copyable
/// text, the open inbox's history in receipt order with the time between
/// stored stamps, the full mail from its existing read.
#[tokio::test]
async fn the_inspector_shows_history_gaps_and_copyable_links() {
    let srv = start().await;
    let script = served_script(srv.http_addr).await;
    let line = function_body(&script, "function linkLine(anchor, url, source) {");
    assert!(line.contains("copyControl(url, 'link')"), "{line}");
    assert!(line.contains("el('span', 'url', url)"), "{line}");
    assert!(script.contains("boxed.appendChild(copyControl(code, 'code'));"));
    let history = function_body(&script, "function historyPanel() {");
    assert!(
        history.contains("gapText(email.received_ms - older.received_ms)"),
        "{history}"
    );
    assert!(script.contains("readJson('/api/v1/messages/' + encodeURIComponent(id))"));
    assert!(script.contains("api('messages?limit=' + want + '&offset=0', history.inbox)"));
    assert!(script.contains("if (token !== history.token) return;"));
    // Opening another inbox voids the read still out for the previous one,
    // so its answer, dropped by the token, cannot leave the loader on.
    let open = function_body(&script, "function openHistory(name) {");
    for needle in [
        "history.loading = false;",
        "history.again = false;",
        "history.token++;",
        // The previous inbox's Clear goes at once.
        "renderClear();",
    ] {
        assert!(open.contains(needle), "{needle}: {open}");
    }
    assert!(
        open.find("history.loading = false;") < open.find("refreshHistory();"),
        "{open}"
    );
    // A refresh asked for while an older page was read runs after it.
    let older = function_body(&script, "async function olderHistory() {");
    assert!(
        older.contains(
            "if (history.again) {\n    history.again = false;\n    refreshHistory();\n  }"
        ),
        "{older}"
    );
    assert!(script.contains("'Loading the message…'"));
    assert!(script.contains("'History unavailable — retrying'"));
}

/// The standalone message page shows an extracted link as escaped text that
/// can be selected, never as a link.
#[tokio::test]
async fn the_message_page_shows_links_as_text() {
    let srv = start().await;
    seed(
        srv.http_addr,
        "plain-link",
        r#"{"to": "u@x.io", "subject": "l", "text": "see https://x.io/a?b=1&c=2"}"#,
    )
    .await;
    let (_, list) = http_json(
        srv.http_addr,
        "GET",
        "/api/v1/inboxes/plain-link/messages",
        None,
    )
    .await;
    let id = list["emails"][0]["id"].as_str().unwrap();
    let (_, page) = http_get_text(srv.http_addr, &format!("/ui/message/{id}")).await;
    assert!(
        page.contains(r#"<div class="card mono">https://x.io/a?b=1&amp;c=2</div>"#),
        "{page}"
    );
    assert!(!page.contains("<a href=\"https://"), "{page}");
    assert!(script_elements(&page).is_empty());
}

/// The wall carries the console's guarantees: the one policy byte for
/// byte, framing refused by header, nothing loaded from outside, the
/// favicon, no sandbox token, and a hostile inbox name never reaching it
/// as markup.
#[tokio::test]
async fn the_wall_keeps_every_shell_guarantee() {
    let srv = start().await;
    send_headers(
        srv.smtp_addr,
        "<img src=x onerror=alert(1)>",
        &[],
        "<b>hi</b>",
    )
    .await;
    let (st, page) = http_get_text(srv.http_addr, "/ui/wall").await;
    assert_eq!(st, 200);
    assert!(page.contains(&format!(
        r#"<meta http-equiv="Content-Security-Policy" content="{POLICY}">"#
    )));
    assert!(page.contains(r#"<link rel="icon" href="/favicon.svg" type="image/svg+xml">"#));
    assert_eq!(page.matches("<link").count(), 1);
    for external in [
        "http://",
        "https://",
        "@import",
        "url(",
        "@font-face",
        "<img",
        "<b>hi",
    ] {
        assert!(!page.contains(external), "the wall contains {external}");
    }
    for token in [
        "allow-scripts",
        "allow-same-origin",
        "allow-top-navigation",
        "allow-popups",
        "allow-forms",
    ] {
        assert!(!page.contains(token));
    }
    let (_, head) = http_head_text(srv.http_addr, "/ui/wall").await;
    assert!(
        head.lines()
            .any(|l| l.eq_ignore_ascii_case("x-frame-options: DENY")),
        "{head}"
    );
}

/// The colours the new controls read on are theme tokens defined in both
/// themes, so the dark theme follows the system for them too: the pressed
/// filter's ink and the paused control's darker warning ink. Their contrast
/// is computed in `every_text_colour_reads_at_four_and_a_half_to_one`.
#[tokio::test]
async fn the_new_controls_take_their_colours_from_both_themes() {
    let srv = start().await;
    let (_, page) = http_get_text(srv.http_addr, "/").await;
    let css = style_element(&page);
    let dark = block_after(css, "@media (prefers-color-scheme: dark)");
    let light = block_after(css, ":root");
    for token in ["--on-accent:", "--warn-ink:"] {
        assert!(light.contains(token), "light lacks {token}");
        assert!(dark.contains(token), "dark lacks {token}");
    }
    let squeezed_css = squeezed(css);
    assert!(squeezed_css.contains(r#".fchip[aria-pressed="true"]{background:var(--accent);border-color:var(--accent);color:var(--on-accent);}"#));
    assert!(squeezed_css.contains("color:var(--warn-ink);}"));
}

/// The stylesheet's plain rules, outside any at-rule: selector →
/// (property → value). A selector list is split, and a later rule for the
/// same selector overrides an earlier one property by property.
fn plain_rules(css: &str) -> HashMap<String, HashMap<String, String>> {
    let mut text = String::new();
    let mut rest = css;
    while let Some(open) = rest.find("/*") {
        text.push_str(&rest[..open]);
        let close = rest[open..].find("*/").expect("a comment closes");
        rest = &rest[open + close + 2..];
    }
    text.push_str(rest);
    let mut rules: HashMap<String, HashMap<String, String>> = HashMap::new();
    let mut rest = text.as_str();
    while let Some(open) = rest.find('{') {
        let head = rest[..open].trim();
        let mut depth = 0usize;
        let mut close = None;
        for (i, c) in rest[open..].char_indices() {
            match c {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        close = Some(open + i);
                        break;
                    }
                }
                _ => {}
            }
        }
        let close = close.unwrap_or_else(|| panic!("{head} never closes"));
        if !head.starts_with('@') {
            for selector in head.split(',') {
                let selector = selector.split_whitespace().collect::<Vec<_>>().join(" ");
                let props = rules.entry(selector).or_default();
                for decl in rest[open + 1..close].split(';') {
                    if let Some((prop, value)) = decl.split_once(':') {
                        props.insert(prop.trim().to_string(), value.trim().to_string());
                    }
                }
            }
        }
        rest = &rest[close + 1..];
    }
    rules
}

/// A colour as red, green, blue (0–255) and alpha (0–1), from `#rrggbb`
/// or `#rrggbbaa`.
fn rgba(hex: &str) -> [f64; 4] {
    let digits = hex
        .strip_prefix('#')
        .unwrap_or_else(|| panic!("{hex} is not a hex colour"));
    assert!(digits.len() == 6 || digits.len() == 8, "{hex}");
    let byte = |at: usize| f64::from(u8::from_str_radix(&digits[at..at + 2], 16).unwrap());
    let alpha = if digits.len() == 8 {
        byte(6) / 255.0
    } else {
        1.0
    };
    [byte(0), byte(2), byte(4), alpha]
}

/// WCAG 2 relative luminance of an opaque sRGB colour.
fn luminance(rgb: [f64; 3]) -> f64 {
    let linear = |channel: f64| {
        let v = channel / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(rgb[0]) + 0.7152 * linear(rgb[1]) + 0.0722 * linear(rgb[2])
}

/// Criterion 7: every text colour the stream, the wall, their shared
/// inspector and the status bar use reads at 4.5:1 or more on the
/// background it actually sits on, in both themes. Each pair names the rule
/// and property its ink and each background layer come from, so the table
/// follows the served stylesheet: a renamed rule or a changed token fails
/// here. A translucent tint is composited, in sRGB as browsers paint it,
/// over the opaque background of the element that holds it; a transparent
/// layer shows what is under it. Text with no colour of its own inherits
/// the body's.
#[tokio::test]
async fn every_text_colour_reads_at_four_and_a_half_to_one() {
    let srv = start().await;
    let (_, page) = http_get_text(srv.http_addr, "/").await;
    let css = style_element(&page);
    let rules = plain_rules(css);
    let light = rules[":root"].clone();
    let mut dark = light.clone();
    dark.extend(
        plain_rules(block_after(css, "@media (prefers-color-scheme: dark)"))[":root"].clone(),
    );
    type Rule = (&'static str, &'static str);
    const BODY_INK: Rule = ("body", "color");
    const PAGE: Rule = ("body", "background");
    const BAR: Rule = (".bar", "background");
    const PANEL: Rule = (".panel", "background");
    const FINDING: Rule = (".finding", "background");
    const ROW: Rule = (".srow", "background");
    const TILE: Rule = (".tile", "background");
    const RAIL: Rule = (".rail", "background");
    const NOTE: Rule = (".search-note", "background");
    let pairs: &[(&str, Rule, &[Rule])] = &[
        // the status bar
        ("status bar text", BODY_INK, &[BAR]),
        ("listener", (".ep", "color"), &[(".ep", "background")]),
        (
            "listener value",
            (".ep b", "color"),
            &[(".ep", "background")],
        ),
        (
            "listener ok",
            (".ep.ok b", "color"),
            &[(".ep", "background")],
        ),
        (
            "listener degraded",
            (".ep.degraded b", "color"),
            &[(".ep", "background")],
        ),
        ("counters", (".stats", "color"), &[BAR]),
        ("counter values", (".stats b", "color"), &[BAR]),
        ("feed idle", (".live", "color"), &[BAR]),
        ("feed live", (".live.live-on", "color"), &[BAR]),
        ("feed reconnecting", (".live.live-retry", "color"), &[BAR]),
        ("feed offline", (".live.live-off", "color"), &[BAR]),
        ("chaos off", BODY_INK, &[(".chip", "background")]),
        (
            "chaos on",
            (".chip.chaos-on", "color"),
            &[BAR, (".chip.chaos-on", "background")],
        ),
        (
            "chaos unknown",
            (".chip.chaos-unknown", "color"),
            &[(".chip", "background")],
        ),
        (
            "view switch",
            (".views a", "color"),
            &[(".views", "background")],
        ),
        (
            "current view",
            (".views a[aria-current=\"page\"]", "color"),
            &[(".views a[aria-current=\"page\"]", "background")],
        ),
        ("search label", (".search-label", "color"), &[BAR]),
        (
            "search box",
            (".search input", "color"),
            &[(".search input", "background")],
        ),
        (
            "search field",
            (".search select", "color"),
            &[(".search select", "background")],
        ),
        ("search note", (".search-note", "color"), &[NOTE]),
        (
            "search refusal",
            (".search-note .problem", "color"),
            &[NOTE],
        ),
        (
            "search gap warning",
            (".search-note .warn", "color"),
            &[NOTE],
        ),
        ("search aside", (".muted", "color"), &[NOTE]),
        // the stream
        (
            "pane title",
            BODY_INK,
            &[(".stream .pane-head", "background")],
        ),
        (
            "pane count",
            (".muted", "color"),
            &[(".stream .pane-head", "background")],
        ),
        ("button", BODY_INK, &[(".btn", "background")]),
        (
            "ghost button",
            (".btn.ghost", "color"),
            &[PAGE, (".btn.ghost", "background")],
        ),
        (
            "paused",
            (".pause[aria-pressed=\"true\"]", "color"),
            &[
                (".stream .pane-head", "background"),
                (".pause[aria-pressed=\"true\"]", "background"),
            ],
        ),
        (
            "pause not yet offered",
            (".pause:disabled", "color"),
            &[(".btn", "background")],
        ),
        (
            "filter chip",
            (".fchip", "color"),
            &[(".fchip", "background")],
        ),
        (
            "filter chip count",
            (".muted", "color"),
            &[(".fchip", "background")],
        ),
        (
            "pressed filter",
            (".fchip[aria-pressed=\"true\"]", "color"),
            &[(".fchip[aria-pressed=\"true\"]", "background")],
        ),
        (
            "filter set aside",
            (".fchip:disabled", "color"),
            &[(".fchip", "background")],
        ),
        (
            "feed note",
            (".feed-note", "color"),
            &[PAGE, (".feed-note", "background")],
        ),
        (
            "directory",
            (".directory > summary", "color"),
            &[(".directory", "background")],
        ),
        (
            "directory filter",
            (".filter input", "color"),
            &[(".filter input", "background")],
        ),
        ("directory row", BODY_INK, &[RAIL]),
        ("directory row count", (".inbox .count", "color"), &[RAIL]),
        ("directory row time", (".inbox .when", "color"), &[RAIL]),
        (
            "hovered directory row",
            (".inbox .when", "color"),
            &[RAIL, (".inbox:hover", "background")],
        ),
        (
            "open inbox",
            (".inbox[aria-current=\"true\"] .name", "color"),
            &[RAIL, (".inbox[aria-current=\"true\"]", "background")],
        ),
        (
            "open inbox time",
            (".inbox .when", "color"),
            &[RAIL, (".inbox[aria-current=\"true\"]", "background")],
        ),
        ("stream row", BODY_INK, &[ROW]),
        ("row time", (".srow .when", "color"), &[ROW]),
        ("row sender", (".srow .from", "color"), &[ROW]),
        ("row size", (".srow .size", "color"), &[ROW]),
        (
            "row chip",
            (".tag", "color"),
            &[ROW, (".tag", "background")],
        ),
        (
            "row code",
            (".tag.code", "color"),
            &[ROW, (".tag.code", "background")],
        ),
        (
            "row link",
            (".tag.link", "color"),
            &[ROW, (".tag", "background")],
        ),
        (
            "row attachment",
            (".tag.file", "color"),
            &[ROW, (".tag", "background")],
        ),
        (
            "new mark",
            (".newmark", "color"),
            &[(".newmark", "background")],
        ),
        ("empty state", (".empty", "color"), &[PAGE]),
        ("problem", (".empty.problem", "color"), &[PAGE]),
        ("problem in a panel", (".empty.problem", "color"), &[PANEL]),
        // the wall
        (
            "sort",
            (".sort", "color"),
            &[(".wall .pane-head", "background")],
        ),
        (
            "sort field",
            (".sort select", "color"),
            &[(".sort select", "background")],
        ),
        ("tile", BODY_INK, &[TILE]),
        ("tile sender", (".tile-from", "color"), &[TILE]),
        (
            "tile age",
            (".age", "color"),
            &[TILE, (".age", "background")],
        ),
        (
            "tile age new",
            (".age[data-age=\"new\"]", "color"),
            &[(".age[data-age=\"new\"]", "background")],
        ),
        (
            "tile age idle",
            (".age", "color"),
            &[TILE, (".age[data-age=\"idle\"]", "background")],
        ),
        ("tile code", (".answer.code", "color"), &[TILE]),
        ("tile link", (".answer.link", "color"), &[TILE]),
        ("tile without an answer", (".answer.none", "color"), &[TILE]),
        ("tile count", (".muted", "color"), &[TILE]),
        // the shared inspector
        (
            "reader inbox",
            BODY_INK,
            &[(".reader .pane-head", "background")],
        ),
        (
            "reader note",
            (".note", "color"),
            &[(".reader", "background")],
        ),
        (
            "standalone link",
            ("a", "color"),
            &[(".reader", "background")],
        ),
        (
            "meta label",
            (".meta dt", "color"),
            &[(".reader", "background")],
        ),
        ("panel label", (".label", "color"), &[PANEL]),
        ("panel note", (".note", "color"), &[PANEL]),
        ("link text", (".link .url", "color"), &[PANEL]),
        ("attachment detail", (".link .url.plain", "color"), &[PANEL]),
        ("code box", BODY_INK, &[(".codebox", "background")]),
        ("history time", (".hist-pick .time", "color"), &[PANEL]),
        (
            "hovered history",
            (".hist-pick .gap", "color"),
            &[PANEL, (".hist-pick:hover", "background")],
        ),
        (
            "open history mail",
            (".hist-pick .gap", "color"),
            &[PANEL, (".hist.current .hist-pick", "background")],
        ),
        ("tab", (".tab", "color"), &[PANEL]),
        (
            "chosen tab",
            (".tab[aria-selected=\"true\"]", "color"),
            &[PANEL],
        ),
        ("plain chip", (".sev", "color"), &[(".sev", "background")]),
        (
            "error chip",
            (".sev.error", "color"),
            &[PANEL, (".sev.error", "background")],
        ),
        (
            "warning chip",
            (".sev.warning", "color"),
            &[PANEL, (".sev.warning", "background")],
        ),
        (
            "info chip",
            (".sev.info", "color"),
            &[PANEL, (".sev.info", "background")],
        ),
        (
            "clean chip",
            (".sev.clean", "color"),
            &[PANEL, (".sev.clean", "background")],
        ),
        (
            "error chip in a finding",
            (".sev.error", "color"),
            &[FINDING, (".sev.error", "background")],
        ),
        (
            "warning chip in a finding",
            (".sev.warning", "color"),
            &[FINDING, (".sev.warning", "background")],
        ),
        (
            "info chip in a finding",
            (".sev.info", "color"),
            &[FINDING, (".sev.info", "background")],
        ),
        (
            "clean chip in a finding",
            (".sev.clean", "color"),
            &[FINDING, (".sev.clean", "background")],
        ),
        ("finding rule", BODY_INK, &[FINDING]),
        ("finding location", (".finding .loc", "color"), &[FINDING]),
        ("snippet", BODY_INK, &[(".snip pre", "background")]),
        ("toast", (".toast", "color"), &[(".toast", "background")]),
    ];
    let mut failures = Vec::new();
    for (theme, tokens) in [("light", &light), ("dark", &dark)] {
        // A rule's colour in this theme; `None` for a transparent layer.
        let colour = |(selector, property): Rule| -> Option<[f64; 4]> {
            let value = rules
                .get(selector)
                .and_then(|props| props.get(property))
                .unwrap_or_else(|| panic!("no {property} in {selector}"));
            if value == "transparent" {
                return None;
            }
            let hex = match value.strip_prefix("var(").and_then(|v| v.strip_suffix(')')) {
                Some(token) => tokens
                    .get(token)
                    .unwrap_or_else(|| panic!("{theme} has no {token}")),
                None => value,
            };
            Some(rgba(hex))
        };
        let paint = |under: [f64; 3], top: [f64; 4]| -> [f64; 3] {
            [0, 1, 2].map(|i| top[3] * top[i] + (1.0 - top[3]) * under[i])
        };
        for (what, ink, under) in pairs {
            let mut layers = under.iter().filter_map(|rule| colour(*rule));
            let base = layers
                .next()
                .unwrap_or_else(|| panic!("{what}: no background"));
            assert_eq!(base[3], 1.0, "{what}: the lowest background must be opaque");
            let background = layers.fold([base[0], base[1], base[2]], paint);
            let text = paint(background, colour(*ink).expect("text has a colour"));
            let (a, b) = (luminance(text), luminance(background));
            let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
            if ratio < 4.5 {
                failures.push(format!("{theme} {what}: {ratio:.2}:1"));
            }
        }
    }
    assert!(failures.is_empty(), "below 4.5:1: {failures:#?}");
}

// ---------- mail search in the stream and the wall (issue #507, 2026-12-08) ----------

/// One labelled search box in the status bar of both views, with the field
/// it searches beside it; an inbox page has none.
#[tokio::test]
async fn the_search_box_sits_in_the_status_bar_of_both_views() {
    let srv = start().await;
    let controls = r#"<div class="search" role="search"><label class="search-label" for="search-q">Search mail</label><select id="search-kind" aria-label="Search in"><option value="containing">Everything</option><option value="from">Sender</option><option value="to">Recipient</option><option value="subject">Subject</option></select><input id="search-q" type="search" placeholder="Sender, recipient, subject or text" autocomplete="off" spellcheck="false"></div>"#;
    for path in ["/", "/ui/wall"] {
        let (_, page) = http_get_text(srv.http_addr, path).await;
        let bar = page
            .split_once(r#"<header id="status" class="bar">"#)
            .and_then(|(_, rest)| rest.split_once("</header>"))
            .unwrap()
            .0;
        assert!(bar.contains(controls), "{path}: {bar}");
        assert_eq!(page.matches("id=\"search-q\"").count(), 1, "{path}");
        assert!(
            page.contains(
                r#"<div class="search-note" id="search-note" role="status" hidden></div>"#
            ),
            "{path}"
        );
    }
    let (_, inbox) = http_get_text(srv.http_addr, "/ui/inbox/searchless").await;
    assert!(!inbox.contains("id=\"search-q\""));
    // Its colours are theme tokens (their contrast is computed in
    // `every_text_colour_reads_at_four_and_a_half_to_one`), and at phone
    // width it takes a line of its own.
    let (_, root) = http_get_text(srv.http_addr, "/").await;
    let css = squeezed(style_element(&root));
    assert!(css.contains(".search-note{margin:016px10px;padding:8px12px;border-radius:7px;background:var(--surface);border:1pxsolidvar(--accent);color:var(--fg);"), "{css}");
    assert!(
        css.contains(".search-note.problem{color:var(--err);"),
        "{css}"
    );
    let phone = squeezed(block_after(
        style_element(&root),
        "@media (max-width: 680px)",
    ));
    assert!(
        phone.contains(".search{flex-basis:100%;max-width:none;order:10;}"),
        "{phone}"
    );
    let script = served_script(srv.http_addr).await;
    assert!(script.contains("if (searchInput) bindSearch();"));
    let bind = function_body(&script, "function bindSearch() {");
    assert!(bind.contains("searchInput.addEventListener('input', searchEdited);"));
    assert!(bind.contains("searchKind.addEventListener('change', searchEdited);"));
}

/// The box uses the existing route, named once, with every value encoded
/// by `URLSearchParams`: the trimmed query, the chosen field, the offset,
/// a 50-mail page and, for a scoped stream, one inbox per request. Requests
/// are debounced by 250 ms, one is outstanding at a time, one action sends
/// at most eight, and an answer for an older generation is dropped.
#[tokio::test]
async fn the_search_box_sends_bounded_requests_to_the_existing_route() {
    let srv = start().await;
    let script = served_script(srv.http_addr).await;
    assert_eq!(script.matches("/api/v1/search").count(), 1);
    let url = function_body(&script, "function searchUrl(query, kind, inbox, start) {");
    for needle in [
        "const params = new URLSearchParams();",
        "params.set('kind', kind);",
        "params.set('query', query);",
        "params.set('start', String(start));",
        "params.set('limit', String(SEARCH_PAGE));",
        "if (inbox !== null) params.set('inbox', inbox);",
        "return '/api/v1/search?' + params.toString();",
    ] {
        assert!(url.contains(needle), "{needle}: {url}");
    }
    for needle in [
        "const SEARCH_DELAY_MS = 250;",
        "const SEARCH_PAGE = 50;",
        "const SEARCH_BUDGET = 8;",
    ] {
        assert!(script.contains(needle), "{needle}");
    }
    let edited = function_body(&script, "function searchEdited() {");
    for needle in [
        "clearTimeout(search.timer);",
        "search.gen++;",
        "const query = searchInput.value.trim();",
        "if (!query) {\n    endSearch();\n    return;\n  }",
        "}, SEARCH_DELAY_MS);",
    ] {
        assert!(edited.contains(needle), "{needle}: {edited}");
    }
    // The old query's matches go at once, before the debounce, so no stale
    // row stays painted or clickable under the new query.
    let voided = edited.find("search.hits = new Map();").expect(edited);
    assert!(edited.contains("search.byInbox = new Map();"), "{edited}");
    assert!(voided < edited.find("SEARCH_DELAY_MS").unwrap(), "{edited}");
    let kick = function_body(&script, "function kickSearch() {");
    assert!(kick.contains(
        "if (search.inflight || search.ready !== search.gen || search.started === search.gen) return;"
    ));
    assert!(kick.contains("search.scopes = mode === 'stream' && chosen.length ? chosen : [null];"));
    let drive = function_body(&script, "async function driveSearch(gen) {");
    for needle in [
        "if (search.inflight || gen !== search.gen) return;",
        "let budget = mode === 'wall' ? 1 : SEARCH_BUDGET;",
        "while (budget > 0 && searchHasMore()) {",
        "search.inflight = true;",
        "search.inflight = false;",
        "if (gen !== search.gen) {\n      kickSearch();\n      return;\n    }",
    ] {
        assert!(drive.contains(needle), "{needle}: {drive}");
    }
    // The first scan opens the newest mail only when no search is showing
    // its results: that mail may not be one of them.
    assert!(function_body(&script, "function onEnd() {").contains(
        "if (first && mode === 'stream' && selectedId === null && !search.active && members.size) {"
    ));
    // Nothing but a person's edit or a click starts a search.
    for owner in [
        "function onArrival(s) {",
        "async function readWall() {",
        "function onEnd() {",
    ] {
        assert!(!function_body(&script, owner).contains("Search"), "{owner}");
    }
}

/// Over real SMTP, the existing route answers exactly what the box sends:
/// a `URLSearchParams` query with `+` for spaces and percent escapes finds
/// the mail by subject, by text and by the envelope sender; the answer
/// names each hit's stored id and inbox; a hostile subject comes back as
/// JSON data; an inbox scope narrows it; and field syntax in a default
/// search is refused by name, which the box shows as text.
#[tokio::test]
async fn the_existing_search_route_answers_what_the_box_sends() {
    const IMG: &str = "<img src=x onerror=alert(1)>";
    let srv = start().await;
    send_headers(srv.smtp_addr, "search-a", &[], &format!("{IMG} Reset & go")).await;
    send_headers(srv.smtp_addr, "search-b", &[], "Other subject").await;
    let addr = srv.http_addr;
    let get = |path: String| async move { http_json(addr, "GET", &path, None).await };
    // `URLSearchParams` spells "<img src=x" as %3Cimg+src%3Dx.
    let (st, body) =
        get("/api/v1/search?kind=containing&query=%3Cimg+src%3Dx&start=0&limit=50".into()).await;
    assert_eq!(st, 200, "{body}");
    assert_eq!(body["messages_count"], 1, "{body}");
    let hit = &body["messages"][0];
    assert_eq!(hit["Username"], "search-a");
    assert_eq!(hit["Subject"], format!("{IMG} Reset & go"));
    let id = hit["ID"].as_str().unwrap().to_string();
    let (_, stored) = http_json(
        srv.http_addr,
        "GET",
        &format!("/api/v1/messages/{id}"),
        None,
    )
    .await;
    assert_eq!(stored["inbox"], "search-a", "the hit's ID is the stored id");
    let (_, subject) =
        get("/api/v1/search?kind=subject&query=reset+%26+go&start=0&limit=50".into()).await;
    assert_eq!(subject["messages_count"], 1, "{subject}");
    let (_, sender) =
        get("/api/v1/search?kind=from&query=sender%40x.io&start=0&limit=50".into()).await;
    assert_eq!(sender["messages_count"], 2, "{sender}");
    let (_, scoped) =
        get("/api/v1/search?kind=from&query=sender%40x.io&start=0&limit=50&inbox=search-b".into())
            .await;
    assert_eq!(scoped["messages_count"], 1, "{scoped}");
    assert_eq!(scoped["messages"][0]["Username"], "search-b");
    let (st, refused) =
        get("/api/v1/search?kind=containing&query=go+to%3Ax&start=0&limit=50".into()).await;
    assert_eq!(st, 400, "{refused}");
    assert!(
        refused["error"]
            .as_str()
            .unwrap()
            .contains("unsupported search prefix")
    );
    // The box reads the count and the hits, and shows a refusal by name.
    let script = served_script(srv.http_addr).await;
    let take = function_body(&script, "function takeSearchPage(body) {");
    assert!(
        take.contains("search.total += body.messages_count;"),
        "{take}"
    );
    assert!(
        take.contains(
            "if (!search.byInbox.has(hit.Username)) search.byInbox.set(hit.Username, hit);"
        )
    );
    let drive = function_body(&script, "async function driveSearch(gen) {");
    assert!(drive.contains("const refused = Boolean(result) && result.status === 400;"));
    assert!(drive.contains(
        "search.problem = refused && body && typeof body.error === 'string' ? body.error : '';"
    ));
    srv.stop().await;
}

/// The query, the counts and every returned field reach the page as text:
/// the label is built from `el` nodes, the rows are the stream's own rows
/// from stored summaries, and a hit the live list cannot join is counted,
/// never painted from the search envelope's formatted fields.
#[tokio::test]
async fn search_text_is_painted_as_text_only() {
    let srv = start().await;
    let script = served_script(srv.http_addr).await;
    let label = function_body(&script, "function paintSearchNote(found) {");
    assert!(
        label.contains("const quoted = '“' + searchInput.value.trim() + '”';"),
        "{label}"
    );
    assert!(label.contains("node.replaceChildren(...parts);"), "{label}");
    for sink in [
        "innerHTML",
        "outerHTML",
        "insertAdjacentHTML",
        ".href",
        "style",
    ] {
        assert!(!label.contains(sink), "{sink}: {label}");
    }
    let rows = function_body(&script, "function searchRows() {");
    assert!(rows.contains("const s = summaryOf(hit.ID);"), "{rows}");
    assert!(rows.contains("else missing++;"), "{rows}");
    assert!(rows.contains("rows.sort(byReceipt);"), "{rows}");
    assert!(rows.contains("rows: rows.slice(0, SEARCH_PAGE)"), "{rows}");
    for state in [
        "'Searching for ' + quoted + '…'",
        "' was refused'",
        "' failed. '",
        "searchButton('Retry'",
        "searchButton('Continue'",
        "' · showing ' + found.rows.length + ' of ' + search.total",
        "' arrived meanwhile; clear the search to see '",
        "'No mail matches this search.'",
        "'No inbox has mail matching this search.'",
    ] {
        assert!(script.contains(state), "the script lacks {state}");
    }
}

/// Clearing the box returns at once to the live view: the search hold is
/// released (the list then shows every receipt counted meanwhile, unless
/// Pause still holds it), the content filters come back as they were, and
/// on the wall the search's feed is closed and the ordinary tiles return.
#[tokio::test]
async fn clearing_the_search_returns_to_the_live_view() {
    let srv = start().await;
    let script = served_script(srv.http_addr).await;
    let end = function_body(&script, "function endSearch() {");
    for needle in [
        "clearTimeout(search.timer);",
        "search.active = false;",
        "release('search');",
        "if (mode === 'wall') closeFeed();",
        "repaintView();",
    ] {
        assert!(end.contains(needle), "{needle}: {end}");
    }
    // The wall has no feed note: an interrupted search feed says so in the
    // search note, with the same warning the stream shows (criterion 12).
    let note = function_body(&script, "function paintSearchNote(found) {");
    assert!(
        note.contains("const gap = mode === 'wall' ? feedNoteText() : '';"),
        "{note}"
    );
    assert!(
        note.contains("if (gap) parts.push(el('span', 'warn', ' ' + gap));"),
        "{note}"
    );
    let feed_note = function_body(&script, "function paintFeedNote() {");
    assert!(
        feed_note.contains("const text = feedNoteText();"),
        "{feed_note}"
    );
    assert!(function_body(&script, "function feedNoteText() {").contains("if (interrupted) {"));
    let paint = function_body(&script, "function paintStream() {");
    assert!(paint.contains("for (const node of document.querySelectorAll('[data-filter]')) node.disabled = search.active;"));
    assert!(paint.contains("const all = found ? found.rows : Array.from(source.values()).filter(matches).sort(byReceipt);"));
    // A change of the stream's inbox chips re-scopes an active search.
    assert!(script.contains("if (search.active) searchEdited();"));
    // On the wall a search narrows the tiles to inboxes with a match, each
    // showing that match, with the inbox's own count and activity.
    let order = function_body(&script, "function wallOrder(now) {");
    assert!(
        order.contains("(search.active ? searchTiles() : wallItems)"),
        "{order}"
    );
    // An inbox the wall list has not shown yet has an unknown count and
    // activity: never "0 mails", and never the matching mail's age.
    let tiles = function_body(&script, "function searchTiles() {");
    assert!(
        tiles.contains("count: base ? base.count : null,"),
        "{tiles}"
    );
    assert!(
        tiles.contains("latest: base ? base.latest : null,"),
        "{tiles}"
    );
    let tile = function_body(&script, "function tile(item, now) {");
    assert!(
        tile.contains("item.count === null ? 'Count and activity not known yet' : plural(item.count, 'mail', 'mails')"),
        "{tile}"
    );
    assert!(tile.contains("if (item.latest) {"), "{tile}");
}

// ---- The console script, executed ----
//
// The assertions above read the served script and stylesheet as text. The
// four scenarios under `tests/ui_js/` run the served pages' own script: each
// starts this crate's `swarmail` binary, sends mail over real SMTP, fetches
// `/` or `/ui/wall`, builds a stand-in DOM from that page's markup and runs
// the page's script against it, so a control that is never bound, a filter
// that keeps the wrong rows or a pause that loses mail fails here. They need
// Node (standard library only, no package); `SWARMAIL_NODE` names another
// interpreter. A missing Node fails the test rather than skipping it: a
// skipped proof would read as a passing one.

fn run_ui_scenario(scenario: &str) {
    let node = std::env::var("SWARMAIL_NODE").unwrap_or_else(|_| "node".to_string());
    let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/ui_js")
        .join(scenario);
    let out = std::process::Command::new(&node)
        .arg(&script)
        .arg(env!("CARGO_BIN_EXE_swarmail"))
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap_or_else(|e| {
            panic!(
                "cannot run `{node}` for {scenario}: {e}. These tests need Node.js on PATH \
                 (or SWARMAIL_NODE naming it)"
            )
        });
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "{scenario} failed ({}):\n{stdout}\n{stderr}",
        out.status
    );
    assert!(
        stdout.contains(": all passed") && !stdout.contains("FAIL "),
        "{scenario} did not report a clean run:\n{stdout}\n{stderr}"
    );
}

#[test]
fn the_stream_runs_its_rows_filters_pause_inspector_and_clear() {
    run_ui_scenario("stream.js");
}

#[test]
fn the_wall_runs_its_tiles_sorts_idle_line_and_side_panel() {
    run_ui_scenario("wall.js");
}

#[test]
fn mail_search_runs_in_both_views_on_the_existing_route() {
    run_ui_scenario("search.js");
}

#[test]
fn the_scripts_ordered_races_hold_when_executed() {
    run_ui_scenario("races.js");
}
