//! A nested trial's session file, named by its brokkr driver's transcript
//! locator (decision 0145, accepted 2026-12-05, #426). Only the exact pairs
//! in [`NESTED_LIVE_PROVED`] are issued a transcript switch; every other
//! via-brokkr profile or driver version records `source_unsupported` as the
//! operator ruled on 2026-12-03.
//!
//! The pieces an admitted pair uses, proved offline
//! against the shape-only files of the 2026-12-04 and 2026-12-05 driver
//! proofs (`specs/trial-transcripts/driver-proof-2026-12-0{4,5}/`):
//!
//! - [`descriptor`]: the one locator a wrapper's validated driver exchange
//!   names, from its `transcript` and session-finished checkpoints alone;
//! - [`encode`] / [`decode`]: the single bounded line the wrapper hands the
//!   runner on the issued transcript socket, after its nonce;
//! - [`file`]: the confined read of the named file under the agent's
//!   private `HOME`;
//! - [`session`]: the family's projection, with its completion rule.
use super::*;
use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::os::unix::ffi::OsStrExt as _;
use std::path::Path;

// ---------------------------------------------------------------- admission

/// The exact nested pairs whose three proofs decision 0145 asks for are
/// recorded (`evals/wrappers.md`, "What remains, per family"): a via-brokkr
/// wrapper profile (the pinned CLI) and the launch driver's version, each
/// row's version a literal so a later pin bump transfers no eligibility.
/// Listed 2026-12-07 on the on-disk file proofs (2026-12-04/05), the
/// observed finishes (2026-12-04/05) and the placement inside the trial's
/// private HOME under the eval wrapper (2026-12-06). A listed pair is
/// issued its switch; its file is still read only through that attempt's
/// validated driver locator, under the bounds below.
pub const NESTED_LIVE_PROVED: &[(crate::provenance::WrapperProfile, &str)] = &[
    (
        crate::provenance::WrapperProfile::Claude2_1_329ViaBrokkr,
        "0.17.0",
    ),
    (
        crate::provenance::WrapperProfile::Codex0_172_0ViaBrokkr,
        "0.17.0",
    ),
    (
        crate::provenance::WrapperProfile::Dsh0_2_2Rc1ViaBrokkr,
        "0.17.0",
    ),
];

/// Whether `profile`, launched through this build's pinned driver, is an
/// admitted nested pair. Read from the harness-resolved profile and the
/// build's driver pin alone.
pub fn proved(profile: crate::provenance::WrapperProfile) -> bool {
    proved_in(NESTED_LIVE_PROVED, profile, crate::wrappers::DRIVER_VERSION)
}
/// [`proved`] against an explicit table: the offline proofs inject a
/// synthetic eligible pair here, never through an environment or flag.
pub fn proved_in(
    table: &[(crate::provenance::WrapperProfile, &str)],
    profile: crate::provenance::WrapperProfile,
    driver: &str,
) -> bool {
    profile.via_brokkr() && table.iter().any(|(p, d)| *p == profile && *d == driver)
}
/// Whether the wrapper may forward a nested transcript switch for the paid
/// selection it launches. A selection always names the *direct* profile
/// (`paid_selection` refuses a via-brokkr one); the nested launch is that
/// profile's via-brokkr twin, which is what the table and the runner's
/// provenance name.
pub fn launch_admitted(selected: crate::provenance::WrapperProfile) -> bool {
    launch_admitted_in(
        NESTED_LIVE_PROVED,
        selected,
        crate::wrappers::DRIVER_VERSION,
    )
}
/// [`launch_admitted`] against an explicit table, for the offline proofs.
pub fn launch_admitted_in(
    table: &[(crate::provenance::WrapperProfile, &str)],
    selected: crate::provenance::WrapperProfile,
    driver: &str,
) -> bool {
    proved_in(table, selected.via(), driver)
}
/// Whether any admitted pair names `family` under this build's driver: the
/// wrapper refuses a nested transcript switch before reading anything when
/// none does.
pub fn family_proved(family: &str) -> bool {
    NESTED_LIVE_PROVED
        .iter()
        .any(|(p, d)| p.family() == family && *d == crate::wrappers::DRIVER_VERSION)
}

// ---------------------------------------------------------------- locator

/// The locator kind each family's driver names (driver 0.17.0, 2026-12-04).
pub fn kind_of(family: &str) -> &'static str {
    match family {
        "claude" => "claude-session",
        "codex" => "codex-thread",
        _ => "dsh-session",
    }
}
/// The family's home, relative to the agent's private `HOME`.
pub fn home_of(family: &str) -> &'static [&'static str] {
    match family {
        "claude" => &[".claude", "projects"],
        "codex" => &[".codex"],
        _ => &[".dsh"],
    }
}

/// What a wrapper's validated driver exchange names: nothing, something
/// that refuses, or exactly one locator. `finished` is the driver's
/// session-finished checkpoint with an exchange that completed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "descriptor", rename_all = "snake_case", deny_unknown_fields)]
pub enum Descriptor {
    Absent,
    Invalid,
    Named {
        kind: String,
        locator: String,
        home: String,
        finished: bool,
    },
}

/// How a launched driver exchange ended, for [`descriptor`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    /// The driver reported the session completed.
    Completed,
    /// The exchange stayed valid to its end; the driver reported the
    /// session failed.
    Failed,
    /// A protocol or identity failure after acceptance.
    Broken,
}

/// A checkpoint's `transcript` object: exactly `kind`, `locator` and
/// `home`, each a non-empty string of at most 4096 bytes.
fn named(v: &serde_json::Value) -> Option<(String, String, String)> {
    let o = v.as_object().filter(|o| o.len() == 3)?;
    let s = |k: &str| {
        o.get(k)
            .and_then(serde_json::Value::as_str)
            .filter(|s| !s.is_empty() && s.len() <= 4096)
            .map(String::from)
    };
    Some((s("kind")?, s("locator")?, s("home")?))
}

/// The one locator an exchange's accepted checkpoints name, for `family`.
/// Only the `transcript` checkpoint and the family's session-finished
/// checkpoint are read, and only their `transcript` object; every other
/// checkpoint, and any `data.event`, is ignored. Identical repeats collapse
/// to one; a malformed object, another family's kind, a locator outside
/// the observed shape or two different locators are [`Descriptor::Invalid`].
/// `ending` is how the driver exchange ended: a protocol or identity
/// failure supplies nothing ([`Descriptor::Absent`], no evidence), and
/// none of its checkpoints is read;
/// a validated exchange whose session the driver reports failed (a
/// timeout, a missing result) keeps its locator unfinished, so the file's
/// proved prefix stays `interrupted`.
pub fn descriptor(
    family: &str,
    checkpoints: &[serde_json::Map<String, serde_json::Value>],
    ending: Ending,
) -> Descriptor {
    if ending == Ending::Broken {
        return Descriptor::Absent;
    }
    let finish = crate::usage::final_step(family);
    let mut found: Option<(String, String, String)> = None;
    let mut finished = false;
    for data in checkpoints {
        let step = data.get("step").and_then(serde_json::Value::as_str);
        let is_finish = step.is_some() && step == finish;
        if !(step == Some("transcript") || is_finish) {
            continue;
        }
        finished |= is_finish;
        let Some(t) = data.get("transcript") else {
            continue;
        };
        let Some(n) = named(t) else {
            return Descriptor::Invalid;
        };
        if n.0 != kind_of(family) || !locator_shaped(family, &n.1) {
            return Descriptor::Invalid;
        }
        match &found {
            Some(f) if *f != n => return Descriptor::Invalid,
            _ => found = Some(n),
        }
    }
    match found {
        Some((kind, locator, home)) => Descriptor::Named {
            kind,
            locator,
            home,
            finished: finished && ending == Ending::Completed,
        },
        None => Descriptor::Absent,
    }
}

/// A hexadecimal UUID, `8-4-4-4-12`.
fn uuid(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 36
        && b.iter().enumerate().all(|(i, c)| match i {
            8 | 13 | 18 | 23 => *c == b'-',
            _ => c.is_ascii_hexdigit(),
        })
}
/// One to 128 ASCII letters, digits, `-` or `_`: direct dsh's session-id
/// grammar, used for dsh's seat token too.
fn token(s: &str) -> bool {
    (1..=128).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}
/// The dsh driver's locator: literally `sessions/brokkr/seat-<token>`.
fn dsh_seat(locator: &str) -> Option<&str> {
    locator
        .strip_prefix("sessions/brokkr/seat-")
        .filter(|t| token(t))
}
/// Whether a locator has the observed shape for its family.
pub fn locator_shaped(family: &str, locator: &str) -> bool {
    match family {
        "claude" | "codex" => uuid(locator),
        _ => dsh_seat(locator).is_some(),
    }
}

/// The handoff line: the descriptor as one JSON line.
pub fn encode(d: &Descriptor) -> Vec<u8> {
    let mut line = serde_json::to_vec(d).expect("a descriptor encodes");
    line.push(b'\n');
    line
}
/// The handoff from the bytes the runner kept past its nonce: exactly one
/// newline-terminated line within [`FRAME_LIMIT`] holding a descriptor.
/// Only the canonical line [`encode`] writes is read: anything else (a cut
/// line, a second line, an extra or reordered field, an overlong frame) is
/// `None`.
pub fn decode(bytes: &[u8]) -> Option<Descriptor> {
    let line = bytes.strip_suffix(b"\n")?;
    if line.len() > FRAME_LIMIT || line.contains(&b'\n') {
        return None;
    }
    serde_json::from_slice(line)
        .ok()
        .filter(|d| encode(d) == bytes)
}

// ---------------------------------------------------------------- the file

/// A path whose shape is refused, or a component that is not what the
/// layout needs (a link, a special file, a file where a directory belongs,
/// a multiply linked leaf).
pub const REFUSED: &str = "session_locator_refused";
/// A discovery level that holds more than one entry.
pub const AMBIGUOUS: &str = "session_locator_ambiguous";

/// One component, relative to its parent's descriptor, never following a
/// link and never waiting on a special file. A missing entry is `None`.
fn child(parent: &File, name: &OsStr, dir: bool) -> Result<Option<File>, &'static str> {
    use std::os::fd::{AsRawFd as _, FromRawFd as _};
    if name.is_empty() || name == "." || name == ".." || name.as_bytes().contains(&b'/') {
        return Err(REFUSED);
    }
    let c = std::ffi::CString::new(name.as_bytes()).map_err(|_| REFUSED)?;
    let flags = libc::O_RDONLY
        | libc::O_NOFOLLOW
        | libc::O_CLOEXEC
        | libc::O_NONBLOCK
        | if dir { libc::O_DIRECTORY } else { 0 };
    let fd = unsafe { libc::openat(parent.as_raw_fd(), c.as_ptr(), flags) };
    if fd < 0 {
        return match std::io::Error::last_os_error().raw_os_error() {
            Some(libc::ENOENT) => Ok(None),
            _ => Err(REFUSED),
        };
    }
    let f = unsafe { File::from_raw_fd(fd) };
    let m = f.metadata().map_err(|_| REFUSED)?;
    let ok = if dir {
        m.is_dir()
    } else {
        use std::os::unix::fs::MetadataExt as _;
        m.is_file() && m.nlink() == 1
    };
    if !ok {
        return Err(REFUSED);
    }
    Ok(Some(f))
}
/// The sole entry of an open directory, read from that descriptor (never
/// by path): `None` when it is empty, [`AMBIGUOUS`] at a second entry.
fn sole(dir: &File) -> Result<Option<OsString>, &'static str> {
    use std::os::fd::AsRawFd as _;
    let fd = unsafe { libc::fcntl(dir.as_raw_fd(), libc::F_DUPFD_CLOEXEC, 0) };
    if fd < 0 {
        return Err(REFUSED);
    }
    let d = unsafe { libc::fdopendir(fd) };
    if d.is_null() {
        unsafe { libc::close(fd) };
        return Err(REFUSED);
    }
    // The duplicate shares its offset with `dir`: start from the top.
    unsafe { libc::rewinddir(d) };
    let mut names = Vec::new();
    loop {
        let e = unsafe { libc::readdir(d) };
        if e.is_null() {
            break;
        }
        let name = unsafe { std::ffi::CStr::from_ptr((*e).d_name.as_ptr()) };
        let name = OsStr::from_bytes(name.to_bytes());
        if name == "." || name == ".." {
            continue;
        }
        names.push(name.to_os_string());
        if names.len() > 1 {
            break;
        }
    }
    unsafe { libc::closedir(d) };
    match names.len() {
        0 => Ok(None),
        1 => Ok(names.pop()),
        _ => Err(AMBIGUOUS),
    }
}
/// The leaf's bytes, one past the input cap at most, so the projector names
/// the cap.
fn read(f: File) -> Result<Vec<u8>, &'static str> {
    use std::io::Read as _;
    let mut bytes = Vec::new();
    f.take(capture::KEEP_LIMIT as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| REFUSED)?;
    Ok(bytes)
}
/// Descend `names` from `at`, each a directory.
fn descend(mut at: File, names: &[&str]) -> Result<Option<File>, &'static str> {
    for n in names {
        match child(&at, n.as_ref(), true)? {
            Some(d) => at = d,
            None => return Ok(None),
        }
    }
    Ok(Some(at))
}
/// Descend into the sole entry of `at`, which must be a directory whose
/// name `shaped` accepts.
fn descend_sole(
    at: &File,
    shaped: impl Fn(&str) -> bool,
) -> Result<Option<(File, String)>, &'static str> {
    let Some(name) = sole(at)? else {
        return Ok(None);
    };
    let text = name.to_str().filter(|n| shaped(n)).ok_or(REFUSED)?;
    let d = child(at, &name, true)?.ok_or(REFUSED)?;
    Ok(Some((d, text.to_string())))
}
/// A path whose components are plain names: absolute, no empty, `.` or
/// `..` component, no trailing separator.
fn plain(path: &str) -> bool {
    path.strip_prefix('/').is_some_and(|rest| {
        rest.split('/')
            .all(|c| !c.is_empty() && c != "." && c != "..")
    })
}
/// An `n`-digit decimal level name.
fn digits(n: usize) -> impl Fn(&str) -> bool {
    move |s: &str| s.len() == n && s.bytes().all(|b| b.is_ascii_digit())
}
/// Two digits within the calendar range `lo..=hi` (a month, a day, an
/// hour, a minute or a second of a rollout's directories and stamp).
fn ranged(lo: u8, hi: u8) -> impl Fn(&str) -> bool {
    move |s: &str| digits(2)(s) && s.parse::<u8>().is_ok_and(|v| (lo..=hi).contains(&v))
}
/// A Codex rollout file name for the day `y/m/d` and `thread`:
/// `rollout-YYYY-MM-DDThh-mm-ss-<thread>.jsonl`.
fn rollout(name: &str, (y, m, d): (&str, &str, &str), thread: &str) -> bool {
    let Some(rest) = name
        .strip_prefix("rollout-")
        .and_then(|r| r.strip_suffix(".jsonl"))
    else {
        return false;
    };
    let Some((stamp, id)) = rest.split_at_checked(19) else {
        return false;
    };
    let shaped = stamp.bytes().enumerate().all(|(i, c)| match i {
        4 | 7 | 13 | 16 => c == b'-',
        10 => c == b'T',
        _ => c.is_ascii_digit(),
    });
    shaped
        && ranged(0, 23)(&stamp[11..13])
        && ranged(0, 59)(&stamp[14..16])
        && ranged(0, 59)(&stamp[17..19])
        && stamp[..4] == *y
        && stamp[5..7] == *m
        && stamp[8..10] == *d
        && id.strip_prefix('-') == Some(thread)
}

/// The session file a validated locator names, read under the agent's
/// private `home` and nowhere else (0145). The claimed home must
/// be, component for component, the family's root under `home`; the
/// locator must have the observed shape. Then each component is opened
/// relative to its parent's descriptor without following a link, each
/// discovered level must hold exactly one entry, and the leaf must be a
/// singly linked regular file, opened without waiting:
///
/// - Claude: `<home>/.claude/projects/<cwd slug>/<locator>.jsonl`;
/// - Codex: `<home>/.codex/sessions/YYYY/MM/DD/rollout-<YYYY-MM-DD>T<hh-mm-ss>-<locator>.jsonl`,
///   the day's sole entry, its date matching its directories, month, day
///   and time within their calendar ranges (lexical: a 31st of a short
///   month is not refused);
/// - dsh: `<home>/.dsh/<locator>/<cwd slug>/session-<id>/session.v4.jsonl`.
///
/// Nothing written is `Ok(None)`; every refusal is [`REFUSED`] or
/// [`AMBIGUOUS`]; reading stops one past the input cap.
pub fn file(
    home: &Path,
    family: &str,
    kind: &str,
    locator: &str,
    claimed: &str,
) -> Result<Option<Vec<u8>>, &'static str> {
    // Lexical checks first: nothing is looked up for a refused shape.
    let root = home_of(family);
    let expected = root.iter().fold(home.to_path_buf(), |p, c| p.join(c));
    if kind != kind_of(family)
        || !locator_shaped(family, locator)
        || !plain(claimed)
        || Path::new(claimed).as_os_str() != expected.as_os_str()
    {
        return Err(REFUSED);
    }
    let home_fd = crate::wrappers::directory(home).map_err(|_| REFUSED)?;
    let Some(root) = descend(home_fd, root)? else {
        return Ok(None);
    };
    let leaf = match family {
        "claude" => {
            let Some((slug, _)) = descend_sole(&root, |_| true)? else {
                return Ok(None);
            };
            child(&slug, format!("{locator}.jsonl").as_ref(), false)?
        }
        "codex" => {
            let Some(sessions) = descend(root, &["sessions"])? else {
                return Ok(None);
            };
            let Some((year, y)) = descend_sole(&sessions, digits(4))? else {
                return Ok(None);
            };
            let Some((month, m)) = descend_sole(&year, ranged(1, 12))? else {
                return Ok(None);
            };
            let Some((day, d)) = descend_sole(&month, ranged(1, 31))? else {
                return Ok(None);
            };
            let Some(name) = sole(&day)? else {
                return Ok(None);
            };
            let date = (y.as_str(), m.as_str(), d.as_str());
            if !name.to_str().is_some_and(|n| rollout(n, date, locator)) {
                return Err(REFUSED);
            }
            child(&day, &name, false)?
        }
        _ => {
            let seat = format!("seat-{}", dsh_seat(locator).expect("a shaped locator"));
            let Some(seat) = descend(root, &["sessions", "brokkr", &seat])? else {
                return Ok(None);
            };
            let Some((slug, _)) = descend_sole(&seat, |_| true)? else {
                return Ok(None);
            };
            let session = |n: &str| n.strip_prefix("session-").is_some_and(token);
            let Some((dir, _)) = descend_sole(&slug, session)? else {
                return Ok(None);
            };
            child(&dir, capture::DSH_LEAF.as_ref(), false)?
        }
    };
    leaf.map(read).transpose()
}

// ---------------------------------------------------------------- projection

/// Claude Code's session file (`<session id>.jsonl`, the shape the
/// 2026-12-04 proof recorded with 2.1.336): only `assistant` and `user`
/// records are read, through the stream's own block projection
/// ([`claude_stream`]); every other record type (`session-owner`,
/// `attachment`, `api-request-*`, `data-flow-records`, `cost-state`, and a
/// `result` record should one appear) carries nothing. The file has no
/// terminal record: [`session`] decides completion.
pub fn claude_session(v: &serde_json::Value) -> Vec<SourceEvent> {
    match v["type"].as_str() {
        Some("assistant" | "user") => claude_stream(v),
        _ => Vec::new(),
    }
}

/// Codex's rollout file (`rollout-*.jsonl`, codex-cli 0.172.0, the
/// 2026-12-04 proof), not the `exec --json` stream. Records are
/// `{type, payload}`; only `event_msg` records are read:
///
/// - `task_started` opens a turn, `task_complete` closes it;
/// - `item_completed` carries an `item`: an `AgentMessage` projects its
///   `Text` content blocks; an `McpToolCall` is the call (`id`, `server`,
///   `tool`, `arguments`) and its reply, `result.content`: `status:
///   completed` with `result.isError: false` a success, `status: failed`
///   with `isError: true` a tool error, and any other pairing an unknown
///   lifecycle that leaves the call awaiting a reply it never gets;
///   `UserMessage` and `Reasoning` carry nothing; any other item is unknown.
///
/// `response_item` records mirror the same turn (messages, reasoning, and
/// the `custom_tool_call` records named `exec` through which the model
/// reached its tools): they are never read, so nothing is counted twice and
/// an `exec` record is never an MCP call.
pub fn codex_rollout(v: &serde_json::Value) -> Vec<SourceEvent> {
    let p = &v["payload"];
    if v["type"].as_str() != Some("event_msg") {
        return Vec::new();
    }
    match p["type"].as_str() {
        Some("task_started") => vec![SourceEvent::TurnStart],
        Some("task_complete") => vec![SourceEvent::TurnEnd],
        Some("item_completed") => codex_item(&p["item"]),
        _ => Vec::new(),
    }
}
fn codex_item(item: &serde_json::Value) -> Vec<SourceEvent> {
    match item["type"].as_str() {
        Some("AgentMessage") => {
            let Some(blocks) = item["content"].as_array() else {
                return vec![SourceEvent::Unknown];
            };
            std::iter::once(SourceEvent::Assistant)
                .chain(
                    blocks
                        .iter()
                        .map(|b| match (b["type"].as_str(), b["text"].as_str()) {
                            (Some("Text"), Some(t)) => SourceEvent::Message(t.into()),
                            _ => SourceEvent::Unknown,
                        }),
                )
                .collect()
        }
        Some("McpToolCall") => {
            let Some(id) = item["id"].as_str().filter(|i| !i.is_empty()) else {
                return vec![SourceEvent::Unknown];
            };
            let call = SourceEvent::Call {
                id: id.into(),
                server: item["server"].as_str().unwrap_or_default().into(),
                tool: item["tool"].as_str().unwrap_or_default().into(),
                arguments: item["arguments"].clone(),
            };
            let result = &item["result"];
            let flag = match (item["status"].as_str(), result["isError"].as_bool()) {
                (Some("completed"), Some(false)) => Some(false),
                (Some("failed"), Some(true)) => Some(true),
                _ => None,
            };
            let reply = match (flag, result.get("content")) {
                (Some(is_error), Some(content)) => SourceEvent::Result {
                    id: id.into(),
                    is_error,
                    content: content.clone(),
                },
                _ => SourceEvent::Unknown,
            };
            vec![SourceEvent::Assistant, call, reply]
        }
        Some("UserMessage" | "Reasoning") => Vec::new(),
        _ => vec![SourceEvent::Unknown],
    }
}

/// One nested session from its file's bytes. `finished` is the wrapper's
/// validated session-finished checkpoint on a completed exchange together
/// with the runner's observed exit; without it every family keeps its
/// proved prefix as `interrupted`.
///
/// - Claude completes at a clean end of a fully read file (the last line
///   terminated, nothing cut by a cap or an unreadable frame) with
///   recognized assistant activity and no call awaiting its reply; a
///   trailing record of any other type proves nothing.
/// - Codex completes when its last turn boundary is a `task_complete`; a
///   later `task_started` opens it again.
/// - dsh keeps its direct rule ([`capture::dsh`]): its last turn closed.
pub fn session(
    roster: &Roster,
    index: usize,
    family: &str,
    bytes: &[u8],
    finished: bool,
) -> Session {
    if family == "dsh" {
        return capture::dsh(roster, index, bytes, finished);
    }
    let mut p = SessionProjector::new(roster, index as u32);
    let complete = if family == "claude" {
        p.stream(bytes, claude_session);
        finished && bytes.ends_with(b"\n") && p.settled()
    } else {
        p.stream(bytes, codex_rollout);
        finished && p.turn_closed()
    };
    if complete {
        p.record(vec![SourceEvent::End]);
    } else {
        p.interrupted();
    }
    p.finish()
}

/// The runner's projection of a nested tap: the handoff it kept past its
/// nonce, then the file under the agent's private `home`. An unreadable
/// handoff or a refused locator is `format_unknown`; no handoff, or no
/// file, is no evidence: the lifecycle stands when no exit was observed,
/// `coverage_unknown` after one.
pub fn project(
    roster: &Roster,
    index: usize,
    family: &str,
    home: &Path,
    handoff: &[u8],
    exited: bool,
) -> Option<Session> {
    let absent = |reason| Some(capture::absent(index, reason));
    let nothing = || exited.then(|| capture::absent(index, Reason::CoverageUnknown));
    if handoff.is_empty() {
        return nothing();
    }
    match decode(handoff) {
        None | Some(Descriptor::Invalid) => absent(Reason::FormatUnknown),
        Some(Descriptor::Absent) => nothing(),
        Some(Descriptor::Named {
            kind,
            locator,
            home: claimed,
            finished,
        }) => match file(home, family, &kind, &locator, &claimed) {
            Ok(Some(bytes)) => Some(session(roster, index, family, &bytes, finished && exited)),
            Ok(None) => nothing(),
            Err(_) => absent(Reason::FormatUnknown),
        },
    }
}
