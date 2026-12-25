//! Shared end-to-end helpers: real servers, real protocol, no mocks.
#![allow(dead_code)] // compiled per test binary; not every binary uses every helper

use std::collections::HashSet;
use std::time::Duration;

use swarmail::RunningServer;
use swarmail::config::Config;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio_rustls::rustls::pki_types::{CertificateDer, ServerName};
use tokio_rustls::{TlsConnector, rustls};

// Each integration binary has its own process-global CA executor and fixture.
// Hold this guard for success-dependent admission, owned replies and cleanup;
// dedicated contention tests keep their competing operations inside one fixture.
pub static CA_CONTRACTS: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

mod metrics;
#[allow(unused_imports)]
pub use metrics::parse_prometheus;

#[allow(dead_code)]
pub async fn start() -> RunningServer {
    start_with(|c| c).await
}
pub async fn start_with(override_cfg: impl FnOnce(Config) -> Config) -> RunningServer {
    let cfg = override_cfg(Config {
        smtp_listen: "127.0.0.1:0".into(),
        http_listen: "127.0.0.1:0".into(),
        pop3_listen: "127.0.0.1:0".into(),
        mailslurper_listen: None,
        max_per_inbox: 0,
        data_file: None,
        tls_cert: None,
        tls_key: None,
        smtp: Default::default(),
        pop3_idle_timeout: swarmail::pop3::DEFAULT_IDLE_TIMEOUT,
        dns_policy: None,
        link_reachability: swarmail::deliverability::LinkReachability::Off,
    });
    // Another test in this process may be starting a child process. Until that
    // child has replaced itself with its program it holds a copy of every open
    // file, a just-stopped server's data-file lock included, so a restart on
    // the same file can find it in use for a moment. Wait for that to pass; a
    // lock that is never released still fails, at the deadline.
    let deadline = tokio::time::Instant::now() + HELPER_DEADLINE;
    loop {
        match swarmail::run_on(&cfg).await {
            Err(e)
                if cfg.data_file.is_some()
                    && e.to_string().contains("already in use by another server")
                    && tokio::time::Instant::now() < deadline =>
            {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
            started => return started.unwrap(),
        }
    }
}

/// Minimal raw-SMTP client: returns the final reply line of the session,
/// failing on any 4xx/5xx (which is exactly what chaos tests need).
pub async fn smtp_send(
    addr: std::net::SocketAddr,
    inbox: Option<&str>,
    from: &str,
    to: &str,
    subject: &str,
    body: &str,
) -> Result<String, String> {
    let stream = TcpStream::connect(addr).await.unwrap();
    let (r, mut w) = stream.into_split();
    let mut reader = BufReader::new(r);
    let mut line;

    // read greeting
    line = read_line_named(&mut reader, "smtp_send: the greeting").await;
    if !line.starts_with("220") {
        return Err(line.trim_end().to_string());
    }

    // EHLO (read multi-line reply)
    w.write_all(b"EHLO swarmail-test\r\n").await.unwrap();
    loop {
        line = read_line_named(&mut reader, "smtp_send: the EHLO reply").await;
        if !line.starts_with("250-") {
            break;
        }
    }

    // Optional AUTH PLAIN — username names the inbox.
    if let Some(inbox) = inbox {
        let plain = format!("\u{0}{inbox}\u{0}whatever");
        let b64 = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, plain);
        w.write_all(format!("AUTH PLAIN {b64}\r\n").as_bytes())
            .await
            .unwrap();
        line = read_line_named(&mut reader, "smtp_send: the AUTH PLAIN reply").await;
        if !line.starts_with("235") {
            return Err(line.trim_end().to_string());
        }
    }

    for cmd in [format!("MAIL FROM:<{from}>"), format!("RCPT TO:<{to}>")] {
        w.write_all(format!("{cmd}\r\n").as_bytes()).await.unwrap();
        line = read_line_named(&mut reader, "smtp_send: the envelope reply").await;
        if !line.starts_with("250") {
            return Err(line.trim_end().to_string());
        }
    }

    w.write_all(b"DATA\r\n").await.unwrap();
    line = read_line_named(&mut reader, "smtp_send: the DATA reply").await;
    if !line.starts_with("354") {
        return Err(line.trim_end().to_string());
    }

    let message = format!("From: {from}\r\nTo: {to}\r\nSubject: {subject}\r\n\r\n{body}\r\n.\r\n");
    w.write_all(message.as_bytes()).await.unwrap();
    line = read_line_named(&mut reader, "smtp_send: the accepted reply").await;
    if !line.starts_with("250") {
        return Err(line.trim_end().to_string());
    }

    w.write_all(b"QUIT\r\n").await.unwrap();
    Ok(line.trim_end().to_string())
}

/// A raw POP3 client — enough of RFC 1939 to exercise the server over the
/// wire, like the SMTP client above. No client crate: plain TCP.
pub struct Pop3 {
    reader: BufReader<tokio::net::tcp::OwnedReadHalf>,
    writer: tokio::net::tcp::OwnedWriteHalf,
}

#[allow(dead_code)]
impl Pop3 {
    /// Connect and check the greeting.
    pub async fn connect(addr: std::net::SocketAddr) -> Pop3 {
        let stream = TcpStream::connect(addr).await.unwrap();
        let (r, w) = stream.into_split();
        let mut c = Pop3 {
            reader: BufReader::new(r),
            writer: w,
        };
        let greeting = read_line_named(&mut c.reader, "Pop3::connect: the greeting").await;
        let greeting = greeting.trim_end();
        assert!(
            greeting.starts_with("+OK"),
            "unexpected greeting: {greeting}"
        );
        c
    }

    pub async fn send(&mut self, line: &str) {
        self.writer
            .write_all(format!("{line}\r\n").as_bytes())
            .await
            .unwrap();
    }

    /// Write raw bytes with no line ending added — a bare-LF command, or
    /// one that is not UTF-8.
    pub async fn send_bytes(&mut self, bytes: &[u8]) {
        self.writer.write_all(bytes).await.unwrap();
    }

    /// Read one reply line, trimmed of its CRLF.
    pub async fn reply(&mut self) -> String {
        read_line_named(&mut self.reader, "Pop3::reply: the reply line")
            .await
            .trim_end()
            .to_string()
    }

    /// Send a command and read its single-line reply.
    pub async fn cmd(&mut self, line: &str) -> String {
        self.send(line).await;
        self.reply().await
    }

    /// Read a multi-line reply body up to the terminating "." line, with
    /// dot-stuffing undone and CRLF line endings restored.
    pub async fn data_bytes(&mut self) -> Vec<u8> {
        let mut out = Vec::new();
        loop {
            let line_step = "Pop3::data_bytes: a multi-line body line";
            let mut line = read_until_named(&mut self.reader, b'\n', line_step).await;
            assert!(!line.is_empty(), "{line_step}: connection closed mid-data");
            let terminated = line.ends_with(b"\n");
            while line.last() == Some(&b'\n') || line.last() == Some(&b'\r') {
                line.pop();
            }
            if line == b"." {
                return out;
            }
            if line.first() == Some(&b'.') {
                line.remove(0);
            }
            out.extend_from_slice(&line);
            if terminated {
                out.extend_from_slice(b"\r\n");
            }
        }
    }

    /// The multi-line body as text (LIST/UIDL/CAPA/TOP assertions).
    pub async fn data(&mut self) -> String {
        String::from_utf8(self.data_bytes().await).unwrap()
    }

    /// The multi-line reply body verbatim — no dot-unstuffing, no CRLF
    /// restoration — up to (not including) the terminating "." line: what
    /// RETR actually transmitted, for octet-count assertions (decision
    /// 0028 §1). A stuffed "." line arrives as "..", so a bare ".\r\n" line
    /// can only be the terminator.
    pub async fn raw_bytes(&mut self) -> Vec<u8> {
        let mut out = Vec::new();
        loop {
            let line_step = "Pop3::raw_bytes: a multi-line body line";
            let line = read_until_named(&mut self.reader, b'\n', line_step).await;
            assert!(!line.is_empty(), "{line_step}: connection closed mid-data");
            if line == b".\r\n" {
                return out;
            }
            out.extend_from_slice(&line);
        }
    }

    /// USER + PASS round-trip; any password is accepted (decision 0004).
    pub async fn login(&mut self, user: &str) {
        assert!(self.cmd(&format!("USER {user}")).await.starts_with("+OK"));
        assert!(self.cmd("PASS whatever").await.starts_with("+OK"));
    }

    /// Read the connection to EOF and return whatever came since the last
    /// reply. How a server shutdown shows up on a session: the socket
    /// closes with no goodbye — an abort is no QUIT, so no update state.
    /// The per-read deadline turns a session that never ends into a failed
    /// test instead of a hung one.
    pub async fn read_to_eof(&mut self) -> String {
        read_lines_to_eof_named(&mut self.reader, "Pop3::read_to_eof: the session's EOF").await
    }
}

/// Start with a custom SMTP config (auth flags, message-size limit).
pub async fn start_smtp(smtp_cfg: swarmail::smtp::SmtpConfig) -> RunningServer {
    start_with(|mut c| {
        c.smtp = smtp_cfg;
        c
    })
    .await
}

/// Step-by-step SMTP client for edge-case protocol tests: full control over
/// every line, no strictness — that is the point.
pub struct SmtpConn {
    reader: BufReader<tokio::net::tcp::OwnedReadHalf>,
    write: tokio::net::tcp::OwnedWriteHalf,
}

impl SmtpConn {
    /// Connect without asserting the greeting (chaos may replace it).
    pub async fn connect_raw(addr: std::net::SocketAddr) -> SmtpConn {
        let stream = TcpStream::connect(addr).await.unwrap();
        let (r, w) = stream.into_split();
        SmtpConn {
            reader: BufReader::new(r),
            write: w,
        }
    }

    pub async fn connect(addr: std::net::SocketAddr) -> SmtpConn {
        let mut conn = SmtpConn::connect_raw(addr).await;
        let greeting = read_line_named(&mut conn.reader, "SmtpConn::connect: the greeting").await;
        let greeting = greeting.trim_end();
        assert!(greeting.starts_with("220"), "bad greeting: {greeting}");
        conn
    }

    pub async fn send(&mut self, line: &str) {
        self.write
            .write_all(format!("{line}\r\n").as_bytes())
            .await
            .unwrap();
    }

    /// Read exactly one wire line, preserving spaces and CRLF (including
    /// the empty AUTH PLAIN continuation prompt). Uses the owned read bound.
    pub async fn reply_raw(&mut self) -> String {
        read_line_named(&mut self.reader, "SmtpConn::reply_raw: a reply line").await
    }

    /// Read one reply line (final line of multi-line replies).
    pub async fn reply(&mut self) -> String {
        loop {
            let line = read_line_named(&mut self.reader, "SmtpConn::reply: a reply line").await;
            let cont = line.starts_with("250-");
            if !cont {
                return line.trim_end().to_string();
            }
        }
    }

    /// Read the connection to EOF and return whatever came since the last
    /// reply. How a server shutdown shows up on a session: the socket
    /// closes with no goodbye. The per-read deadline turns a session that
    /// never ends into a failed test instead of a hung one.
    pub async fn read_to_eof(&mut self) -> String {
        read_lines_to_eof_named(&mut self.reader, "SmtpConn::read_to_eof: the session's EOF").await
    }

    /// Read a full multi-line reply (EHLO etc.), lines joined with \n.
    pub async fn reply_multi(&mut self) -> String {
        let mut all = Vec::new();
        loop {
            let line =
                read_line_named(&mut self.reader, "SmtpConn::reply_multi: a reply line").await;
            let cont = line.starts_with("250-");
            all.push(line.trim_end().to_string());
            if !cont {
                return all.join("\n");
            }
        }
    }

    /// Send a DATA payload and return the final reply.
    pub async fn data(&mut self, body: &str) -> String {
        self.send("DATA").await;
        let resp = self.reply().await;
        assert!(resp.starts_with("354"), "DATA refused: {resp}");
        self.send(body).await;
        self.send(".").await;
        self.reply().await
    }

    /// Close the write half: the server sees a clean EOF (the peer vanished
    /// mid-conversation, e.g. mid-DATA) while this side can still read.
    pub async fn shutdown_write(&mut self) {
        self.write.shutdown().await.unwrap();
    }

    /// Write raw bytes with no line-ending massage — for payloads whose
    /// terminator deliberately differs from CRLF (RFC 5321 §4.5.2 edges).
    pub async fn send_bytes(&mut self, bytes: &[u8]) {
        self.write.write_all(bytes).await.unwrap();
    }

    /// Read the server's side to EOF (after `shutdown_write`), if it closes.
    pub async fn read_to_end(&mut self) -> Vec<u8> {
        read_to_end_named(&mut self.reader, "SmtpConn::read_to_end: the session's EOF").await
    }
}

/// GET a path and return (status, body-as-text) — for metrics, docs and UI.
pub async fn http_get_text(addr: std::net::SocketAddr, path: &str) -> (u16, String) {
    let mut stream = TcpStream::connect(addr).await.unwrap();
    stream
        .write_all(
            format!("GET {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n").as_bytes(),
        )
        .await
        .unwrap();
    let (status, _, body) = read_http_response(&mut stream, "http_get_text: the HTTP response")
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    (status, String::from_utf8_lossy(&body).into_owned())
}

/// Read one metric's value out of a `/metrics` body (Prometheus text
/// format). `None` when the row is absent — the caller decides whether that
/// is a red test or a poll that must keep waiting.
pub fn metric_value(text: &str, name: &str) -> Option<u64> {
    metric_row_value(text, name)
}

/// Read one metric row's value, matched on the row's whole first token:
/// `swarmail_awaits_active` matches only the unlabeled total and
/// `swarmail_awaits_active{inbox="x"}` only that label's sample — a label
/// can never be confused with its family's aggregate row.
pub fn metric_row_value(text: &str, row: &str) -> Option<u64> {
    text.lines()
        .filter(|line| !line.starts_with('#'))
        .find_map(|line| {
            let mut parts = line.split_whitespace();
            if parts.next() == Some(row) {
                parts.next().and_then(|value| value.parse().ok())
            } else {
                None
            }
        })
}

/// One scrape of `name` off `/metrics`, over real HTTP — the reading leg of
/// the gauge pair (issue #51).
pub async fn metric_now(addr: std::net::SocketAddr, name: &str) -> u64 {
    let (status, text) = http_get_text(addr, "/metrics").await;
    assert_eq!(status, 200, "metrics must answer while reading {name}");
    metric_value(&text, name).unwrap_or_else(|| panic!("metrics missing {name}:\n{text}"))
}

/// Poll `/metrics` (deadline-bounded) until `name` has risen by `delta`
/// over `baseline`, then return the value. Capture the baseline with
/// [`metric_now`] BEFORE the trigger exists (before the request whose park
/// is awaited is spawned): a baseline taken afterwards can already observe
/// the awaited state, and a delta over an already-satisfied state can
/// never fire — the sleep's race in a nicer dress.
///
/// This shape is sound **only for monotonic counters** (`*_total`): a
/// counter never falls, so only new activity can satisfy the delta. A
/// *gauge* can fall (parallel tests' units resolve while the poll runs),
/// so a delta over a baseline is a coin flip on one — gauge polls go
/// through [`wait_for_metric_row`] instead, whose labeled row is
/// per-test-unique (decision 0004) and cannot be raised by another test.
pub async fn wait_for_metric_from(
    addr: std::net::SocketAddr,
    name: &str,
    baseline: u64,
    delta: u64,
) -> u64 {
    let deadline = std::time::Instant::now() + Duration::from_secs(15);
    loop {
        let value = metric_now(addr, name).await;
        if value >= baseline + delta {
            return value;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "{name} never rose by {delta} over {baseline} (last value {value})"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

/// Poll `/metrics` (deadline-bounded) until the exact row `row` —
/// `family{inbox="…"}` — reaches `wanted`, then return it. The labeled row
/// is the sound gauge poll: the label names the caller's own unit (the
/// per-test inbox, decision 0004), so a parallel test's parked wait or
/// mid-commit delivery can never satisfy it, and the row's very existence
/// is the unit's liveness — a resolved unit renders no row at all.
pub async fn wait_for_metric_row(addr: std::net::SocketAddr, row: &str, wanted: u64) -> u64 {
    let deadline = std::time::Instant::now() + Duration::from_secs(15);
    loop {
        let (status, text) = http_get_text(addr, "/metrics").await;
        assert_eq!(status, 200, "metrics must answer while polling {row}");
        if let Some(value) = metric_row_value(&text, row)
            && value >= wanted
        {
            return value;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "{row} never reached {wanted}; last /metrics body:\n{text}"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

/// The body-honest GET: `(status, body as raw octets)`. `http_get_text`'s
/// lossy read is exactly what masked the raw-bytes defect — never use it on
/// a body that must round-trip. Stringification stays confined to the ASCII
/// status-line/head; see `http_head_text`.
pub async fn http_bytes(addr: std::net::SocketAddr, path: &str) -> (u16, Vec<u8>) {
    let (status, _, body) = http_get_parts(addr, path).await;
    (status, body)
}

/// The ASCII head of a GET — status line plus headers, never the body.
pub async fn http_head_text(addr: std::net::SocketAddr, path: &str) -> (u16, String) {
    let (status, head, _) = http_get_parts(addr, path).await;
    (status, head)
}

/// One raw GET, split byte-exactly on the first `\r\n\r\n` (bodies like
/// `/raw` carry `\r\n\r\n` of their own): (status, head-as-text, body octets).
async fn http_get_parts(addr: std::net::SocketAddr, path: &str) -> (u16, String, Vec<u8>) {
    let mut stream = TcpStream::connect(addr).await.unwrap();
    stream
        .write_all(
            format!("GET {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n").as_bytes(),
        )
        .await
        .unwrap();
    read_http_response(&mut stream, "http_get_parts: the HTTP response")
        .await
        .unwrap_or_else(|e| panic!("{e}"))
}

/// The deadline every helper read runs under (issue #102): a peer that
/// accepts and never replies fails the helper within the bound, its panic
/// naming the step, instead of hanging the whole suite. The actual bound is
/// 30 seconds, independent of the server's accepted 60-second long-poll
/// maximum and the production stdio bridge's derived 65-second budget.
/// Long-wait tests must release waits through observed events or use their
/// own suitable harness; this helper does not narrow the server contract.
pub const HELPER_DEADLINE: Duration = Duration::from_secs(30);

/// One named read deadline for a helper's line read (issue #102): a wedged
/// peer fails the test in seconds, naming the step, instead of hanging the
/// CI slot. A timeout bounds *failure*; it opens no validity window — 0020
/// rule 5's "real deadline", at the drain-deadline fence's scale (0027 §7).
pub(crate) async fn read_line_named<R: tokio::io::AsyncBufRead + Unpin>(
    reader: &mut R,
    step: &'static str,
) -> String {
    let mut line = String::new();
    match tokio::time::timeout(HELPER_DEADLINE, reader.read_line(&mut line)).await {
        Ok(Ok(_)) => line,
        Ok(Err(e)) => panic!("{step}: the read failed: {e}"),
        Err(_) => panic!("{step}: no reply within {HELPER_DEADLINE:?}"),
    }
}

/// One named read deadline for a helper's read-to-EOF. It guards a peer
/// that never answers at all, not a timing pin: a blocked commit answers
/// within the server's own 5 s busy bound (persist.rs pins it) plus
/// scheduling, so the deadline clears a loaded CI runner by a wide margin
/// — 10 s lost to runner load on macos three runs running (the landed
/// #107 batch's blocked-commit family). Read errors stay
/// tolerated where the EOF itself is the answer; the deadline is only for
/// a peer that never answers at all.
pub(crate) async fn read_to_end_named<R: tokio::io::AsyncRead + Unpin>(
    reader: &mut R,
    step: &'static str,
) -> Vec<u8> {
    use tokio::io::AsyncReadExt;
    let mut buf = Vec::new();
    match tokio::time::timeout(HELPER_DEADLINE, reader.read_to_end(&mut buf)).await {
        Ok(Ok(_)) | Ok(Err(_)) => buf,
        Err(_) => panic!("{step}: no EOF within {HELPER_DEADLINE:?}"),
    }
}

/// HTTP observation is strict, unlike a raw SMTP session whose reset is
/// itself an outcome. Never parse bytes left over from a failed read.
/// Returning the diagnostic lets the helper regressions prove the actual
/// read failure, rather than accepting an unrelated parsing panic.
pub(crate) async fn read_http_response<R: tokio::io::AsyncRead + Unpin>(
    reader: &mut R,
    step: &'static str,
) -> Result<(u16, String, Vec<u8>), String> {
    let mut buf = Vec::new();
    match tokio::time::timeout(HELPER_DEADLINE, reader.read_to_end(&mut buf)).await {
        Ok(Ok(_)) => parse_http_response(&buf, step),
        Ok(Err(e)) => Err(format!("{step}: the read failed: {e}")),
        Err(_) => Err(format!("{step}: no EOF within {HELPER_DEADLINE:?}")),
    }
}

/// Only the identity, connection-close responses used by these helpers.
/// Keep the body as octets and validate framing before any text conversion.
pub(crate) fn parse_http_response(
    buf: &[u8],
    step: &'static str,
) -> Result<(u16, String, Vec<u8>), String> {
    let fail = |reason: &str| format!("{step}: invalid HTTP response: {reason}");
    if buf.is_empty() {
        return Err(fail("empty response"));
    }
    let split = buf
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(|| fail("incomplete header/body boundary"))?;
    let head = std::str::from_utf8(&buf[..split])
        .map_err(|e| fail(&format!("invalid header text: {e}")))?;
    let mut lines = head.split("\r\n");
    let mut status_line = lines.next().unwrap_or_default().split_whitespace();
    let version = status_line.next().unwrap_or_default();
    let code = status_line.next().unwrap_or_default();
    let status = code.parse::<u16>().ok().filter(|n| (100..=599).contains(n));
    if !matches!(version, "HTTP/1.0" | "HTTP/1.1") || code.len() != 3 || status.is_none() {
        return Err(fail("malformed status line"));
    }
    let body = &buf[split + 4..];
    let mut length = None;
    for line in lines {
        let (name, value) = line
            .split_once(':')
            .ok_or_else(|| fail("malformed header"))?;
        if name.eq_ignore_ascii_case("content-length") {
            let n = value
                .trim()
                .parse::<usize>()
                .map_err(|_| fail("invalid Content-Length"))?;
            if length.replace(n).is_some() {
                return Err(fail("duplicate Content-Length"));
            }
        }
        if name.eq_ignore_ascii_case("transfer-encoding") {
            return Err(fail("unsupported Transfer-Encoding in identity helper"));
        }
    }
    if let Some(n) = length
        && body.len() != n
    {
        return Err(fail(&format!(
            "Content-Length {n}, received {} body bytes",
            body.len()
        )));
    }
    Ok((
        status.expect("validated status"),
        head.to_owned(),
        body.to_vec(),
    ))
}

/// [`read_line_named`]'s byte form: one `read_until` under the helper
/// deadline, for multi-line bodies that need not be UTF-8 (issue #143).
pub(crate) async fn read_until_named<R: tokio::io::AsyncBufRead + Unpin>(
    reader: &mut R,
    byte: u8,
    step: &'static str,
) -> Vec<u8> {
    let mut line = Vec::new();
    match tokio::time::timeout(HELPER_DEADLINE, reader.read_until(byte, &mut line)).await {
        Ok(Ok(_)) => line,
        Ok(Err(e)) => panic!("{step}: the read failed: {e}"),
        Err(_) => panic!("{step}: no reply within {HELPER_DEADLINE:?}"),
    }
}

/// The per-line deadline of the line-wise read-to-EOF helpers: a session or
/// feed that should be ending sends its next line (or its EOF) within this,
/// or the helper fails naming its step.
pub const EOF_LINE_DEADLINE: Duration = Duration::from_secs(10);

/// Read lines until EOF, each under [`EOF_LINE_DEADLINE`], returning the
/// text that came. A read error ends the read like an EOF — a reset is how
/// an aborted session can end — but silence fails, naming `step`.
pub(crate) async fn read_lines_to_eof_named<R: tokio::io::AsyncBufRead + Unpin>(
    reader: &mut R,
    step: &'static str,
) -> String {
    let mut all = String::new();
    loop {
        let mut line = String::new();
        match tokio::time::timeout(EOF_LINE_DEADLINE, reader.read_line(&mut line)).await {
            Ok(Ok(0)) | Ok(Err(_)) => return all,
            Ok(Ok(_)) => all.push_str(&line),
            Err(_) => panic!("{step}: no line or EOF within {EOF_LINE_DEADLINE:?}"),
        }
    }
}

/// Like `http_send_text`, but fallible at the connection level: a peer
/// that answers nothing — zero bytes (accepted and closed) or a reset —
/// maps to `(0, "")` (issue #102). It performs its own `read_to_end`
/// (about ten duplicated lines beat a mode-flag parameter on
/// `http_send_text`) so the no-answer case can be told apart from the
/// empty-body case: a real status is **never** rewritten — a 503 with an
/// empty body stays 503 (0018 §2's outcome table). Proven on real
/// sockets, not mocks (0004).
pub async fn http_send_text_allow_eof(
    addr: std::net::SocketAddr,
    method: &str,
    path: &str,
    body: Option<&str>,
) -> (u16, String) {
    let mut stream = TcpStream::connect(addr).await.unwrap();
    let mut req = format!("{method} {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n");
    if let Some(b) = body {
        req.push_str(&format!(
            "Content-Type: application/json\r\nContent-Length: {}\r\n",
            b.len()
        ));
    }
    req.push_str("\r\n");
    if let Some(b) = body {
        req.push_str(b);
    }
    match stream.write_all(req.as_bytes()).await {
        Ok(()) => {}
        // A reset before the request is even out: no answer will come.
        Err(e) if e.kind() == std::io::ErrorKind::ConnectionReset => return (0, String::new()),
        Err(e) => panic!("http_send_text_allow_eof: write to {addr} failed: {e}"),
    }
    let mut buf = Vec::new();
    match tokio::time::timeout(
        HELPER_DEADLINE,
        tokio::io::AsyncReadExt::read_to_end(&mut stream, &mut buf),
    )
    .await
    {
        Ok(Ok(_)) => {}
        // Reset mid-exchange: the peer died before a complete answer.
        Ok(Err(e)) if e.kind() == std::io::ErrorKind::ConnectionReset => return (0, String::new()),
        Ok(Err(e)) => panic!("http_send_text_allow_eof: read from {addr} failed: {e}"),
        Err(_) => panic!(
            "http_send_text_allow_eof: the HTTP response: {addr} never finished answering within {HELPER_DEADLINE:?}"
        ),
    }
    if buf.is_empty() {
        // Accepted and closed with no answer at all.
        return (0, String::new());
    }
    let (status, _, body) =
        parse_http_response(&buf, "http_send_text_allow_eof: the HTTP response")
            .unwrap_or_else(|e| panic!("{e}"));
    (status, String::from_utf8_lossy(&body).into_owned())
}

/// The raw-HTTP text client: `(status, body as String)` for any method.
/// `http_json` parses on top of this; a caller that *expects* a non-JSON
/// body (axum's text rejections, a no-content 202) comes here instead —
/// reading a text response as JSON is exactly the dishonesty issue #50
/// named, and so is silencing it back into `{}`.
pub async fn http_send_text(
    addr: std::net::SocketAddr,
    method: &str,
    path: &str,
    body: Option<&str>,
) -> (u16, String) {
    http_send_text_with_headers(addr, method, path, &[], body).await
}

/// Send raw HTTP with the required `Host` value sent verbatim. The
/// DNS-rebinding legs use this to preserve the caller's chosen spelling.
pub async fn send_with_host(
    addr: std::net::SocketAddr,
    method: &str,
    path: &str,
    host: &str,
    body: Option<&str>,
) -> (u16, String) {
    let mut stream = TcpStream::connect(addr).await.unwrap();
    let mut req = format!("{method} {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n");
    if let Some(b) = body {
        req.push_str("Content-Type: application/json\r\n");
        req.push_str(&format!("Content-Length: {}\r\n", b.len()));
    }
    req.push_str("\r\n");
    if let Some(b) = body {
        req.push_str(b);
    }
    stream.write_all(req.as_bytes()).await.unwrap();
    let (status, _, body) = read_http_response(&mut stream, "send_with_host: the HTTP response")
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    (status, String::from_utf8_lossy(&body).into_owned())
}

/// `http_send_text` with extra request headers. The Origin guard's raw
/// HTTP legs use this to send attacker-spelled `Origin` values verbatim.
pub async fn http_send_text_with_headers(
    addr: std::net::SocketAddr,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: Option<&str>,
) -> (u16, String) {
    let mut stream = TcpStream::connect(addr).await.unwrap();
    let mut req = format!("{method} {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n");
    for (name, value) in headers {
        req.push_str(&format!("{name}: {value}\r\n"));
    }
    if let Some(b) = body {
        req.push_str(&format!(
            "Content-Type: application/json\r\nContent-Length: {}\r\n",
            b.len()
        ));
    }
    req.push_str("\r\n");
    if let Some(b) = body {
        req.push_str(b);
    }
    stream.write_all(req.as_bytes()).await.unwrap();
    let (status, _, body) = read_http_response(
        &mut stream,
        "http_send_text_with_headers: the HTTP response",
    )
    .await
    .unwrap_or_else(|e| panic!("{e}"));
    (status, String::from_utf8_lossy(&body).into_owned())
}

/// Tiny raw-HTTP client — enough for Swarmail's own JSON API, no client dep.
///
/// A non-JSON body is a loud failure, never a silent `{}`: the old
/// `unwrap_or(json!({}))` could turn a 404's HTML error page — or a UI
/// route answering an accidental wrong path — into an empty object, and an
/// assertion against the empty object passes vacuously (issue #50). A
/// caller that expects JSON gets JSON or a red test that names the method,
/// the path and the status, without response or parser text; a caller that expects anything else
/// has `http_send_text`. A genuinely empty body on a no-content status
/// (204/304) stays absence — garbage and absence are different failures
/// and only the first is dishonest (decision in the framing, R7).
pub async fn http_json(
    addr: std::net::SocketAddr,
    method: &str,
    path: &str,
    body: Option<&str>,
) -> (u16, serde_json::Value) {
    let (status, body) = http_send_text(addr, method, path, body).await;
    match serde_json::from_str(&body) {
        Ok(parsed) => (status, parsed),
        Err(_) if body.is_empty() && (status == 204 || status == 304) => {
            (status, serde_json::Value::Null)
        }
        Err(_) => {
            panic!("http_json {method} {path}: status {status} body is not JSON")
        }
    }
}

/// Every id an inbox holds, read the way any client must: through pages of
/// the shared cap (decision 0030 §3) — no harness asks for an unbounded
/// page, so the paged read is what "the whole inbox" means.
pub async fn list_all_ids(addr: std::net::SocketAddr, inbox: &str) -> HashSet<String> {
    let mut ids = HashSet::new();
    for page in 0.. {
        let (st, list) = http_json(
            addr,
            "GET",
            &format!(
                "/api/v1/inboxes/{inbox}/messages?limit=250&offset={}",
                page * 250
            ),
            None,
        )
        .await;
        assert_eq!(st, 200, "the paged read never refuses: {list}");
        let emails = list["emails"].as_array().expect("email list");
        let got = emails.len();
        ids.extend(
            emails
                .iter()
                .map(|e| e["id"].as_str().expect("id").to_string()),
        );
        if got < 250 {
            return ids;
        }
    }
    unreachable!("the paging loop always returns")
}

/// A rustls client that trusts exactly one root — the cert the server is
/// expected to present. Real verification; no `danger` shortcuts anywhere.
fn tls_connector(root: CertificateDer<'static>) -> TlsConnector {
    let mut roots = rustls::RootCertStore::empty();
    roots.add(root).unwrap();
    TlsConnector::from(std::sync::Arc::new(
        rustls::ClientConfig::builder_with_provider(std::sync::Arc::new(
            rustls::crypto::ring::default_provider(),
        ))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_root_certificates(roots)
        .with_no_client_auth(),
    ))
}

/// An SMTP session speaking over a negotiated TLS transport.
pub struct TlsSmtp {
    reader: BufReader<tokio_rustls::client::TlsStream<TcpStream>>,
}

impl TlsSmtp {
    pub async fn send(&mut self, line: &str) {
        self.reader
            .get_mut()
            .write_all(format!("{line}\r\n").as_bytes())
            .await
            .unwrap();
    }

    /// Write raw octets with no line-ending massage: a DATA payload that is
    /// not UTF-8 (8BITMIME) or whose terminator is spelled by hand.
    pub async fn send_bytes(&mut self, bytes: &[u8]) {
        self.reader.get_mut().write_all(bytes).await.unwrap();
    }

    /// Read a single reply line.
    pub async fn reply_raw(&mut self) -> String {
        read_line_named(&mut self.reader, "TlsSmtp::reply_raw: a reply line")
            .await
            .trim_end()
            .to_string()
    }

    /// Read the connection to EOF and return whatever came since the last
    /// reply. How a server shutdown shows up on a session: the socket
    /// closes with no goodbye. The per-read deadline turns a session that
    /// never ends into a failed test instead of a hung one.
    pub async fn read_to_eof(&mut self) -> String {
        read_lines_to_eof_named(&mut self.reader, "TlsSmtp::read_to_eof: the session's EOF").await
    }

    /// Read a full multi-line reply (EHLO etc.), lines joined with \n.
    pub async fn reply_multi(&mut self) -> String {
        let mut all = Vec::new();
        loop {
            let line =
                read_line_named(&mut self.reader, "TlsSmtp::reply_multi: a reply line").await;
            let cont = line.starts_with("250-");
            all.push(line.trim_end().to_string());
            if !cont {
                return all.join("\n");
            }
        }
    }

    /// Send a DATA payload and return the final reply.
    pub async fn data(&mut self, body: &str) -> String {
        self.send("DATA").await;
        let resp = self.reply_raw().await;
        assert!(resp.starts_with("354"), "DATA refused: {resp}");
        self.send(body).await;
        self.send(".").await;
        self.reply_raw().await
    }
}

/// A raw server-sent-events reader over a persistent connection: the feed's
/// frames as `(event, data)` pairs, read line by line off real HTTP —
/// tolerant of the keep-alive comment lines axum interleaves.
pub struct SseReader {
    reader: BufReader<tokio::net::tcp::OwnedReadHalf>,
    // Held for the reader's lifetime: dropping the write half would
    // half-close the connection and cancel the streaming response.
    _write: tokio::net::tcp::OwnedWriteHalf,
}

impl SseReader {
    /// GET the path and skip the response head, leaving the event stream.
    pub async fn open(addr: std::net::SocketAddr, path: &str) -> SseReader {
        let stream = TcpStream::connect(addr).await.unwrap();
        let (r, mut w) = stream.into_split();
        w.write_all(
            format!("GET {path} HTTP/1.1\r\nHost: {addr}\r\nAccept: text/event-stream\r\n\r\n")
                .as_bytes(),
        )
        .await
        .unwrap();
        let mut reader = BufReader::new(r);
        loop {
            let line = read_line_named(&mut reader, "SseReader::open: a response head line").await;
            if line == "\r\n" || line == "\n" || line.is_empty() {
                break;
            }
        }
        SseReader { reader, _write: w }
    }

    /// The next event frame: (event name, data). Wrapped in a timeout so a
    /// missing push fails the test with a message instead of hanging it.
    pub async fn next_frame(&mut self) -> (String, String) {
        let deadline = std::time::Duration::from_secs(5);
        let mut event = "message".to_string();
        let mut data = String::new();
        loop {
            let mut line = String::new();
            let read = tokio::time::timeout(deadline, self.reader.read_line(&mut line))
                .await
                .expect("SseReader::next_frame: no feed frame line within 5s")
                .expect("SseReader::next_frame: the feed connection failed");
            assert!(
                read > 0,
                "SseReader::next_frame: the feed closed before a frame arrived"
            );
            let line = line.trim_end_matches(['\r', '\n']);
            if line.is_empty() {
                if data.is_empty() {
                    continue; // a keep-alive comment frame: keep reading
                }
                return (event, data);
            }
            if let Some(rest) = line.strip_prefix("event:") {
                event = rest.trim().to_string();
            } else if let Some(rest) = line.strip_prefix("data:") {
                if !data.is_empty() {
                    data.push('\n');
                }
                data.push_str(rest.trim_start());
            }
            // anything else (comments, field names we do not use) is ignored
        }
    }

    /// Read the connection to EOF, returning everything after the last
    /// frame. How a server shutdown shows up on an open feed: the response
    /// body terminates and the socket closes. The per-read deadline turns a
    /// feed that never ends into a failed test instead of a hung one.
    pub async fn read_until_eof(&mut self) -> String {
        read_lines_to_eof_named(
            &mut self.reader,
            "SseReader::read_until_eof: the feed's EOF",
        )
        .await
    }
}

/// The plaintext half of a STARTTLS session: greeting read, EHLO sent (with
/// the STARTTLS extension advertised), each `before` command sent with its
/// reply checked against the expected prefix, STARTTLS written in the same
/// segment as `pipelined` (which the server must then discard, RFC 3207
/// §4.2), the "220 Ready" reply read — and the raw socket returned for the
/// handshake.
async fn plaintext_starttls_phase(
    addr: std::net::SocketAddr,
    before: &[(&str, &str)],
    pipelined: &[&str],
) -> (TcpStream, String, String) {
    let stream = TcpStream::connect(addr).await.unwrap();
    let (r, mut w) = stream.into_split();
    let mut reader = BufReader::new(r);
    let mut line = read_line_named(&mut reader, "plaintext_starttls_phase: the greeting").await;
    assert!(line.starts_with("220"), "bad greeting: {line}");

    w.write_all(b"EHLO swarmail-tls-test\r\n").await.unwrap();
    let mut ehlo = Vec::new();
    loop {
        line = read_line_named(&mut reader, "plaintext_starttls_phase: the EHLO reply").await;
        let cont = line.starts_with("250-");
        ehlo.push(line.trim_end().to_string());
        if !cont {
            break;
        }
    }
    let ehlo = ehlo.join("\n");
    assert!(ehlo.contains("250-STARTTLS"), "no STARTTLS offer: {ehlo}");

    for (cmd, want) in before {
        w.write_all(format!("{cmd}\r\n").as_bytes()).await.unwrap();
        line = read_line_named(
            &mut reader,
            "plaintext_starttls_phase: a reply before STARTTLS",
        )
        .await;
        assert!(line.starts_with(want), "{cmd} before STARTTLS: {line}");
    }

    let mut burst = String::from("STARTTLS\r\n");
    for extra in pipelined {
        burst.push_str(extra);
        burst.push_str("\r\n");
    }
    w.write_all(burst.as_bytes()).await.unwrap();

    line = read_line_named(&mut reader, "plaintext_starttls_phase: the STARTTLS reply").await;
    let ready = line.trim_end().to_string();
    assert!(ready.starts_with("220"), "STARTTLS refused: {ready}");

    (reader.into_inner().reunite(w).unwrap(), ehlo, ready)
}

/// Complete a STARTTLS upgrade with a real rustls client: the handshake runs
/// against `root` as the only trusted cert, under `server_name`.
pub async fn starttls(
    addr: std::net::SocketAddr,
    server_name: &str,
    root: CertificateDer<'static>,
) -> TlsSmtp {
    starttls_discarding_pipelined(addr, server_name, root, &[]).await
}

/// [`starttls`], but with extra commands riding in the same TCP segment as
/// the STARTTLS command — a client that pipelines plaintext behind it. The
/// server must throw those away, not act on them after the upgrade.
pub async fn starttls_discarding_pipelined(
    addr: std::net::SocketAddr,
    server_name: &str,
    root: CertificateDer<'static>,
    pipelined: &[&str],
) -> TlsSmtp {
    starttls_upgrading(addr, server_name, root, &[], pipelined).await
}

/// [`starttls`] after a plaintext epoch of its own: each `before` command is
/// spoken (and its reply prefix checked) before STARTTLS, so a test can
/// prove what the upgrade forgets.
pub async fn starttls_after(
    addr: std::net::SocketAddr,
    server_name: &str,
    root: CertificateDer<'static>,
    before: &[(&str, &str)],
) -> TlsSmtp {
    starttls_upgrading(addr, server_name, root, before, &[]).await
}

async fn starttls_upgrading(
    addr: std::net::SocketAddr,
    server_name: &str,
    root: CertificateDer<'static>,
    before: &[(&str, &str)],
    pipelined: &[&str],
) -> TlsSmtp {
    let (tcp, _, _) = plaintext_starttls_phase(addr, before, pipelined).await;
    let handshake =
        tls_connector(root).connect(ServerName::try_from(server_name.to_string()).unwrap(), tcp);
    let tls = tokio::time::timeout(HELPER_DEADLINE, handshake)
        .await
        .expect("starttls_upgrading: no TLS handshake reply within the helper deadline")
        .expect("STARTTLS handshake");
    TlsSmtp {
        reader: BufReader::new(tls),
    }
}

/// The raw socket of a session that has been offered TLS and never takes
/// it: greeting read, EHLO answered, `STARTTLS` sent, `220 Ready` read —
/// and then nothing. The handshake is stalled by hand; the caller holds
/// the socket open to wait out the server's handshake deadline.
pub async fn stalled_starttls(addr: std::net::SocketAddr) -> TcpStream {
    let (tcp, _, _) = plaintext_starttls_phase(addr, &[], &[]).await;
    tcp
}

/// The client must refuse the handshake — wrong name or untrusted root —
/// and the server then has no choice but to drop the session.
pub async fn assert_starttls_handshake_fails(
    addr: std::net::SocketAddr,
    server_name: &str,
    root: CertificateDer<'static>,
) {
    let (tcp, _, _) = plaintext_starttls_phase(addr, &[], &[]).await;
    let handshake =
        tls_connector(root).connect(ServerName::try_from(server_name.to_string()).unwrap(), tcp);
    let res = tokio::time::timeout(HELPER_DEADLINE, handshake)
        .await
        .expect(
            "assert_starttls_handshake_fails: the handshake never ended within the helper deadline",
        );
    assert!(res.is_err(), "handshake unexpectedly succeeded");
}

/// Implicit TLS (RFC 8314 §3.3; decision 0116): a real rustls handshake
/// the moment the TCP connection opens, before any SMTP byte, then the
/// `220` greeting read over TLS. The client verifies the served cert
/// against `root` — no `danger` shortcut — which is the stricter side of
/// what Kratos' `skip_ssl_verify=true` relaxes.
pub async fn implicit_tls(
    addr: std::net::SocketAddr,
    server_name: &str,
    root: CertificateDer<'static>,
) -> TlsSmtp {
    let mut session = implicit_tls_raw(addr, server_name, root).await;
    let greeting = session.reply_raw().await;
    assert!(
        greeting.starts_with("220"),
        "bad greeting over implicit TLS: {greeting}"
    );
    session
}

/// The handshake half of [`implicit_tls`], no greeting read: for a session
/// whose first line is not a `220` (a chaos-injected error).
pub async fn implicit_tls_raw(
    addr: std::net::SocketAddr,
    server_name: &str,
    root: CertificateDer<'static>,
) -> TlsSmtp {
    let tcp = TcpStream::connect(addr).await.unwrap();
    let handshake =
        tls_connector(root).connect(ServerName::try_from(server_name.to_string()).unwrap(), tcp);
    let tls = tokio::time::timeout(HELPER_DEADLINE, handshake)
        .await
        .expect("implicit_tls: no TLS handshake reply within the helper deadline")
        .expect("implicit TLS handshake");
    TlsSmtp {
        reader: BufReader::new(tls),
    }
}

/// One implicit-TLS dial that may be refused: `None` when the handshake
/// fails (the cap's plaintext `421` is not a ClientHello reply), the
/// greeted session otherwise.
pub async fn try_implicit_tls(
    addr: std::net::SocketAddr,
    server_name: &str,
    root: CertificateDer<'static>,
) -> Option<TlsSmtp> {
    let tcp = TcpStream::connect(addr).await.unwrap();
    let handshake =
        tls_connector(root).connect(ServerName::try_from(server_name.to_string()).unwrap(), tcp);
    let tls = tokio::time::timeout(HELPER_DEADLINE, handshake)
        .await
        .expect("try_implicit_tls: the handshake never ended within the helper deadline")
        .ok()?;
    let mut session = TlsSmtp {
        reader: BufReader::new(tls),
    };
    let greeting = session.reply_raw().await;
    assert!(
        greeting.starts_with("220"),
        "bad greeting over implicit TLS: {greeting}"
    );
    Some(session)
}

/// An implicit-TLS dial whose handshake must end in an error (the server
/// answered the ClientHello with something that is not a TLS handshake, or
/// closed): never a hang and never a success. The error comes back to the
/// caller for the helper-deadline-bounded assertion.
pub async fn implicit_tls_handshake_fails(
    addr: std::net::SocketAddr,
    server_name: &str,
    root: CertificateDer<'static>,
) {
    let tcp = TcpStream::connect(addr).await.unwrap();
    let handshake =
        tls_connector(root).connect(ServerName::try_from(server_name.to_string()).unwrap(), tcp);
    let res = tokio::time::timeout(HELPER_DEADLINE, handshake)
        .await
        .expect(
            "implicit_tls_handshake_fails: the handshake never ended within the helper deadline",
        );
    assert!(res.is_err(), "handshake unexpectedly succeeded");
}

/// A live second connection holding SQLite's writer lock (`BEGIN
/// IMMEDIATE`) against the server's WAL data file. Any commit the server
/// attempts while this is held blocks on the WAL write lock, burns its
/// busy timeout and fails with `SQLITE_BUSY` — the deterministic refusal
/// of decision 0012 §3, no fault-injection needed: the conflict is real,
/// at the real layer, through a real second connection. Dropping the value
/// rolls the empty transaction back and frees the lock, so later legs see
/// a clean database.
pub struct WriteLock {
    _conn: rusqlite::Connection,
}

impl Drop for WriteLock {
    fn drop(&mut self) {
        let _ = self._conn.execute_batch("ROLLBACK;");
    }
}

pub fn hold_write_lock(db: &std::path::Path) -> WriteLock {
    let conn = rusqlite::Connection::open(db).expect("second connection opens the data file");
    conn.busy_timeout(std::time::Duration::from_secs(10))
        .expect("busy timeout set");
    conn.execute_batch("BEGIN IMMEDIATE;")
        .expect("second connection takes the writer lock");
    WriteLock { _conn: conn }
}

/// A real rejecting trigger on the real data file — the failure injection of
/// issue #31's findings 2 and 3, at the real layer and through a real
/// SQLite constraint: every `INSERT` (kind `"insert"`) or `DELETE` (kind
/// `"delete"`) the server's own connection runs is `RAISE(ABORT, 'refused')`d
/// while the guard lives. [`refusing_trigger_except`] is the selective form:
/// one refused id, every other delete allowed (decision 0015's mid-loop
/// instrument). No fault-injection framework, no mock: the refusal
/// is the database's own, and it hits every writer — the store's commits
/// included — whatever connection issues it. [`RefusingTrigger::remove`]
/// drops the trigger early so a later leg can commit normally; the guard's
/// `Drop` drops it too, so an assert-panic never poisons the file.
pub struct RefusingTrigger {
    conn: Option<rusqlite::Connection>,
    name: &'static str,
}

impl RefusingTrigger {
    fn take(&mut self) {
        if let Some(conn) = self.conn.take() {
            conn.execute_batch(&format!("DROP TRIGGER {}", self.name))
                .expect("trigger dropped");
        }
    }

    /// Drop the trigger now: later legs must commit again (the retry leg).
    pub fn remove(mut self) {
        self.take();
    }
}

impl Drop for RefusingTrigger {
    fn drop(&mut self) {
        self.take();
    }
}

pub fn refusing_trigger(db: &std::path::Path, kind: &str) -> RefusingTrigger {
    let (name, sql): (&'static str, &'static str) = match kind {
        "insert" => (
            "refuse_insert",
            "CREATE TRIGGER refuse_insert BEFORE INSERT ON emails \
             BEGIN SELECT RAISE(ABORT, 'refused'); END;",
        ),
        "delete" => (
            "refuse_delete",
            "CREATE TRIGGER refuse_delete BEFORE DELETE ON emails \
             BEGIN SELECT RAISE(ABORT, 'refused'); END;",
        ),
        other => panic!("unknown refusing-trigger kind: {other}"),
    };
    install_refusing_trigger(db, name, sql)
}

/// A *selective* refusing delete trigger (decision 0015's instrument): it
/// `RAISE(ABORT, 'refused')`s exactly the one named id and lets every other
/// delete through. This is the only way a wire leg can reach a `QUIT`
/// failure *mid-loop* — an all-refusing trigger fails on the first delete,
/// so the committed prefix it would prove stays empty. Same guard, same
/// `Drop` cleanup as [`refusing_trigger`].
pub fn refusing_trigger_except(db: &std::path::Path, id: &str) -> RefusingTrigger {
    // The id is ours (a UUIDv7 the server minted), but the quote-doubling
    // keeps the injection honest for any payload.
    let sql = format!(
        "CREATE TRIGGER refuse_delete_except BEFORE DELETE ON emails \
         WHEN OLD.id = '{}' BEGIN SELECT RAISE(ABORT, 'refused'); END;",
        id.replace('\'', "''")
    );
    install_refusing_trigger(db, "refuse_delete_except", &sql)
}

fn install_refusing_trigger(
    db: &std::path::Path,
    name: &'static str,
    sql: &str,
) -> RefusingTrigger {
    let conn = rusqlite::Connection::open(db).expect("second connection opens the data file");
    conn.busy_timeout(std::time::Duration::from_secs(10))
        .expect("busy timeout set");
    conn.execute_batch(sql)
        .expect("trigger created on the data file");
    RefusingTrigger {
        conn: Some(conn),
        name,
    }
}

/// Deliver exact raw DATA bytes (including final CRLF) into a named test inbox.
pub async fn smtp_raw(addr: std::net::SocketAddr, inbox: &str, raw: &[u8]) -> String {
    let mut conn = SmtpConn::connect(addr).await;
    conn.send("EHLO report-test").await;
    assert!(conn.reply().await.starts_with("250"));
    let auth = base64::Engine::encode(
        &base64::engine::general_purpose::STANDARD,
        format!("\0{inbox}\0x"),
    );
    conn.send(&format!("AUTH PLAIN {auth}")).await;
    assert!(conn.reply().await.starts_with("235"));
    for line in ["MAIL FROM:<sender@x.io>", "RCPT TO:<rcpt@x.io>"] {
        conn.send(line).await;
        assert!(conn.reply().await.starts_with("250"));
    }
    conn.send("DATA").await;
    assert!(conn.reply().await.starts_with("354"));
    conn.send_bytes(raw).await;
    conn.send(".").await;
    let accepted = conn.reply().await;
    assert!(accepted.starts_with("250"), "{accepted}");
    accepted.split_whitespace().last().unwrap().into()
}
