//! Decision 0145 (#426), proved offline: the committed shape-only
//! session files of the 2026-12-04 and 2026-12-05 driver proofs
//! (`specs/trial-transcripts/driver-proof-2026-12-0{4,5}/`) replayed through the
//! nested projections, each family's completion rule, the descriptor a
//! validated exchange names, the handoff line, the confined file selection
//! under a private `HOME`, and the admission that opens it for exactly the
//! three pairs listed on 2026-12-07 and keeps it dormant for every other.
use super::nested::{self, Descriptor, Ending};
use super::*;
use serde_json::json;
use std::path::{Path, PathBuf};

const CLAUDE: &[u8] = include_bytes!(
    "../../../specs/trial-transcripts/driver-proof-2026-12-04/claude-2.1.336.session.ndjson"
);
const CODEX: &[u8] = include_bytes!(
    "../../../specs/trial-transcripts/driver-proof-2026-12-04/codex-0.172.0.rollout.ndjson"
);
const DSH: &[u8] = include_bytes!(
    "../../../specs/trial-transcripts/driver-proof-2026-12-04/dsh-0.2.2-rc.1.driver-session.v4.ndjson"
);
/// Claude on the pinned 2.1.329 under driver 0.17.0, finished with exit
/// code 0 (2026-12-05).
const CLAUDE_PINNED: &[u8] = include_bytes!(
    "../../../specs/trial-transcripts/driver-proof-2026-12-05/claude-2.1.329.session.ndjson"
);
/// dsh 0.2.2-rc.1 under driver 0.17.0 with its result path inside its work
/// directory: `deepseek-harness-session-finished`, exit code 0, a
/// `succeeded` result (2026-12-05).
const DSH_EXITED: &[u8] = include_bytes!(
    "../../../specs/trial-transcripts/driver-proof-2026-12-05/dsh-0.2.2-rc.1.driver-session.v4.ndjson"
);
const UUID: &str = "0f8e7d6c-5b4a-4321-8fed-cba987654321";
const OTHER_UUID: &str = "11111111-2222-4333-8444-555555555555";
const SEAT: &str = "sessions/brokkr/seat-a1B2_c3-d4";

fn roster() -> Roster {
    Roster::assigned(
        vec![Assigned {
            identity: "ada.1a2b3@example.test".into(),
            inbox: "eval-89abcdef-ada".into(),
        }],
        "http://127.0.0.1:41000".into(),
        "http://127.0.0.1:41001/mcp".into(),
        crate::toolvalues::Registry::new(),
    )
    .unwrap()
}
fn lines(v: &[serde_json::Value]) -> Vec<u8> {
    v.iter()
        .map(|l| serde_json::to_string(l).unwrap() + "\n")
        .collect::<String>()
        .into_bytes()
}

#[derive(Debug, PartialEq)]
enum Sig {
    M,
    C(u32, Tool),
    R(u32, Outcome),
}
fn sig(s: &Session) -> Vec<Sig> {
    s.events
        .iter()
        .map(|e| match e {
            Event::Message { .. } => Sig::M,
            Event::Call { call, tool, .. } => Sig::C(*call, *tool),
            Event::Result { call, outcome, .. } => Sig::R(*call, *outcome),
        })
        .collect()
}
/// The proof's exchange: `before[i]` assistant messages, then call `i` and
/// its reply; the first two succeed, the third is a tool error; `after`
/// messages close it.
fn proof_sequence(before: [usize; 3], after: usize) -> Vec<Sig> {
    let tools = [
        Tool::SwarmailGetLatestEmail,
        Tool::SwarmailWaitForCode,
        Tool::SwarmailListAttachments,
    ];
    let mut out = Vec::new();
    for (i, tool) in tools.into_iter().enumerate() {
        out.extend((0..before[i]).map(|_| Sig::M));
        out.push(Sig::C(i as u32, tool));
        let o = if i == 2 {
            Outcome::ToolError
        } else {
            Outcome::Ok
        };
        out.push(Sig::R(i as u32, o));
    }
    out.extend((0..after).map(|_| Sig::M));
    out
}
/// Every call carries exactly `argument` (the fixtures' arguments are
/// placeholders: their values support no claim), every message and reply
/// only omissions, and the record passes the verifier's session checks.
fn assert_projected(s: &Session, argument: Value, key: Key) {
    for e in &s.events {
        match e {
            Event::Call { arguments, .. } => {
                assert_eq!(
                    arguments,
                    &vec![Argument {
                        key,
                        value: argument
                    }],
                    "{s:?}"
                )
            }
            Event::Message { parts, .. } | Event::Result { parts, .. } => {
                assert_eq!(parts, &vec![omitted(Omission::Prose)], "{s:?}")
            }
        }
    }
    assert_eq!(session(s, 0, 1), Ok(()));
}
fn structured(reason: Omission) -> Value {
    Value::Fact {
        fact: omitted(reason),
    }
}

// ------------------------------------------------------------ the fixtures

/// Claude 2.1.336's session file: the assistant text in file order, the
/// three Swarmail calls with their (placeholder object) arguments, two
/// successes and a tool error, linked by `tool_use_id`. The two built-in
/// tools the model also used (their names redacted to `s`) and their
/// replies add no event; thinking, API blobs carrying the same blocks, and
/// every other record type add nothing. A validated finish and an observed
/// exit complete it at its clean end; the built-in calls stay named.
#[test]
fn the_claude_session_file_projects_the_proof_exchange() {
    let r = roster();
    let s = nested::session(&r, 0, "claude", CLAUDE, true);
    assert_eq!(sig(&s), proof_sequence([2, 0, 0], 1), "{s:?}");
    assert_eq!(s.coverage.messages, Component::Observed);
    assert_eq!(s.coverage.arguments, Component::Observed);
    assert_eq!(s.coverage.results, Component::Observed);
    assert_eq!(s.coverage.calls, Component::Partial(Reason::Builtin));
    assert_eq!(s.truncation, Truncation::None);
    assert_projected(&s, structured(Omission::UntrustedKey), Key::Untrusted);
    // The same bytes without a finish keep the prefix as interrupted.
    let s = nested::session(&r, 0, "claude", CLAUDE, false);
    assert_eq!(sig(&s), proof_sequence([2, 0, 0], 1));
    assert_eq!(s.coverage.messages, Component::Partial(Reason::Interrupted));
}

/// Codex 0.172.0's rollout file: `item_completed` items alone. The
/// `custom_tool_call` records named `exec` and their outputs, the mirrored
/// `response_item` messages and reasoning add nothing; the closing
/// `task_complete` and an observed finish complete all four components.
#[test]
fn the_codex_rollout_file_projects_the_proof_exchange() {
    let r = roster();
    let s = nested::session(&r, 0, "codex", CODEX, true);
    assert_eq!(sig(&s), proof_sequence([1, 0, 0], 1), "{s:?}");
    assert_eq!(s.coverage, Coverage::observed());
    assert_projected(&s, structured(Omission::UntrustedKey), Key::Untrusted);
    let s = nested::session(&r, 0, "codex", CODEX, false);
    assert_eq!(sig(&s), proof_sequence([1, 0, 0], 1));
    assert_eq!(s.coverage.messages, Component::Partial(Reason::Interrupted));
}

/// dsh's file under the driver is the direct v4 shape: the same three
/// calls with their opaque string arguments and linked outcomes. That
/// session was ended by the 300-second timeout, so no finish was observed:
/// it stays an interrupted prefix even though its turn closed.
#[test]
fn the_dsh_driver_session_file_projects_the_proof_exchange() {
    let r = roster();
    let s = nested::session(&r, 0, "dsh", DSH, false);
    // Exactly the file's ten `assistant/message` records: one before each
    // Swarmail call and seven after; the six built-in calls and the
    // driver-only records (`approval/*`, `job/*`) add no event.
    assert_eq!(sig(&s), proof_sequence([1, 1, 1], 7), "{s:?}");
    assert_eq!(s.coverage.messages, Component::Partial(Reason::Interrupted));
    assert_eq!(s.coverage.calls, Component::Partial(Reason::Interrupted));
    for e in &s.events {
        if let Event::Call { arguments, .. } = e {
            assert_eq!(
                arguments,
                &vec![Argument {
                    key: Key::Untrusted,
                    value: structured(Omission::Structured)
                }]
            );
        }
    }
    assert_eq!(session(&s, 0, 1), Ok(()));
}

/// Claude on the pinned 2.1.329 (2026-12-05): the same blocks as 2.1.336,
/// with slightly different record types around them and the same trailing
/// `cost-state` with no terminal record. The three Swarmail calls in order,
/// two successes and the attachment tool error, linked by `tool_use_id`;
/// the two built-in calls (one before, one after, names redacted to `s`)
/// add no event and leave the calls partial. Its observed finish completes
/// it on the settled end; without the finish the prefix is interrupted.
#[test]
fn the_pinned_claude_session_file_completes_with_its_observed_finish() {
    let r = roster();
    let s = nested::session(&r, 0, "claude", CLAUDE_PINNED, true);
    assert_eq!(sig(&s), proof_sequence([1, 0, 0], 1), "{s:?}");
    assert_eq!(s.coverage.messages, Component::Observed);
    assert_eq!(s.coverage.arguments, Component::Observed);
    assert_eq!(s.coverage.results, Component::Observed);
    assert_eq!(s.coverage.calls, Component::Partial(Reason::Builtin));
    assert_eq!(s.truncation, Truncation::None);
    assert_projected(&s, structured(Omission::UntrustedKey), Key::Untrusted);
    let s = nested::session(&r, 0, "claude", CLAUDE_PINNED, false);
    assert_eq!(sig(&s), proof_sequence([1, 0, 0], 1));
    assert_eq!(s.coverage.messages, Component::Partial(Reason::Interrupted));
    assert_eq!(s.coverage.calls, Component::Partial(Reason::Interrupted));
}

/// dsh with an observed exit (2026-12-05): the three Swarmail calls and
/// their linked outcomes, then the built-in `write` (name redacted to `s`)
/// and its reply, which add no event; the file ends with `turn/end`. With
/// the driver's finish every component is observed (the built-in is not a
/// Swarmail call, as on the direct route); without it the closed turn alone
/// stays an interrupted prefix.
#[test]
fn the_exited_dsh_driver_session_file_completes_with_its_observed_finish() {
    let r = roster();
    let s = nested::session(&r, 0, "dsh", DSH_EXITED, true);
    assert_eq!(sig(&s), proof_sequence([1, 1, 1], 2), "{s:?}");
    assert_eq!(s.coverage.messages, Component::Observed);
    assert_eq!(s.coverage.arguments, Component::Observed);
    assert_eq!(s.coverage.results, Component::Observed);
    assert_eq!(s.coverage.calls, Component::Partial(Reason::Builtin));
    assert_eq!(s.truncation, Truncation::None);
    for e in &s.events {
        if let Event::Call { arguments, .. } = e {
            assert_eq!(
                arguments,
                &vec![Argument {
                    key: Key::Untrusted,
                    value: structured(Omission::Structured)
                }]
            );
        }
    }
    assert_eq!(session(&s, 0, 1), Ok(()));
    let s = nested::session(&r, 0, "dsh", DSH_EXITED, false);
    assert_eq!(sig(&s), proof_sequence([1, 1, 1], 2));
    assert_eq!(s.coverage.messages, Component::Partial(Reason::Interrupted));
}

// ------------------------------------------------------------ completion

/// Claude's file has no terminal record. A trailing `cost-state` alone
/// proves nothing; a lost finish, a cut tail, an unterminated last line and
/// a call still awaiting its reply each keep an interrupted prefix; a
/// repeated API blob carrying blocks adds no event.
#[test]
fn a_claude_session_file_completes_only_on_a_clean_settled_finish() {
    let r = roster();
    let interrupted = Component::Partial(Reason::Interrupted);
    let say = |t: &str| json!({"type":"assistant","message":{"role":"assistant","content":[{"type":"text","text":t}]}});
    let call = json!({"type":"assistant","message":{"role":"assistant","content":[{"type":"tool_use","id":"t1","name":"mcp__swarmail__swarmail_get_latest_email","input":{}}]}});
    let blob = json!({"type":"api-request-blob","message":{"role":"assistant","content":[{"type":"text","text":"x"},{"type":"tool_use","id":"t9","name":"mcp__swarmail__swarmail_wait_for_code","input":{}}]}});
    let cost = json!({"type":"cost-state","totalCostUSD":0});
    // Only a cost record: no recognized activity, never complete.
    let s = nested::session(&r, 0, "claude", &lines(std::slice::from_ref(&cost)), true);
    assert_eq!(s.coverage, Coverage::unavailable(Reason::CoverageUnknown));
    assert!(s.events.is_empty());
    // A message and a blob: one event, complete.
    let whole = lines(&[say("hello"), blob.clone(), cost.clone()]);
    let s = nested::session(&r, 0, "claude", &whole, true);
    assert_eq!(sig(&s), vec![Sig::M]);
    assert_eq!(s.coverage, Coverage::observed());
    // A lost exit or finish.
    let s = nested::session(&r, 0, "claude", &whole, false);
    assert_eq!(s.coverage.messages, interrupted);
    // An unterminated last line, and a cut one.
    let s = nested::session(&r, 0, "claude", whole.strip_suffix(b"\n").unwrap(), true);
    assert_eq!(s.coverage.messages, interrupted);
    let s = nested::session(&r, 0, "claude", &whole[..whole.len() - 5], true);
    assert_eq!(
        s.coverage.messages,
        Component::Partial(Reason::FormatUnknown)
    );
    // A call awaiting its reply.
    let s = nested::session(&r, 0, "claude", &lines(&[say("a"), call, cost]), true);
    assert_eq!(
        sig(&s),
        vec![Sig::M, Sig::C(0, Tool::SwarmailGetLatestEmail)]
    );
    assert_eq!(s.coverage.calls, interrupted);
    // A `result` record is not a terminal record in the session file.
    assert!(nested::claude_session(&json!({"type":"result"})).is_empty());
    assert_eq!(
        claude_stream(&json!({"type":"result"})),
        vec![SourceEvent::End]
    );
}

/// Codex completes only at a final `task_complete` with an observed
/// finish; a later `task_started` reopens it. An `exec` custom tool call is
/// never an MCP call; a reply whose status and `isError` disagree, or that
/// lacks either, establishes no reply.
#[test]
fn a_codex_rollout_completes_on_its_last_task_complete_and_reads_replies_conservatively() {
    let r = roster();
    let interrupted = Component::Partial(Reason::Interrupted);
    let ev = |p: serde_json::Value| json!({"type":"event_msg","payload":p});
    let started = ev(json!({"type":"task_started"}));
    let done = ev(json!({"type":"task_complete"}));
    let say = ev(
        json!({"type":"item_completed","item":{"type":"AgentMessage","id":"m","content":[{"type":"Text","text":"hi"}]}}),
    );
    let exec = json!({"type":"response_item","payload":{"type":"custom_tool_call","name":"exec","call_id":"c","input":"s"}});
    let mcp = |id: &str, status: serde_json::Value, err: serde_json::Value| {
        ev(
            json!({"type":"item_completed","item":{"type":"McpToolCall","id":id,"server":"swarmail","tool":"swarmail_get_latest_email","arguments":{},"status":status,"result":{"content":[{"type":"text","text":"s"}],"isError":err}}}),
        )
    };
    let s = nested::session(
        &r,
        0,
        "codex",
        &lines(&[started.clone(), say.clone(), exec.clone(), done.clone()]),
        true,
    );
    assert_eq!(sig(&s), vec![Sig::M]);
    assert_eq!(s.coverage, Coverage::observed());
    // No final task_complete, or a later open turn, or a lost exit.
    for (bytes, finished) in [
        (lines(&[started.clone(), say.clone()]), true),
        (
            lines(&[started.clone(), say.clone(), done.clone(), started.clone()]),
            true,
        ),
        (lines(&[started.clone(), say.clone(), done.clone()]), false),
    ] {
        let s = nested::session(&r, 0, "codex", &bytes, finished);
        assert_eq!(s.coverage.messages, interrupted);
    }
    // Consistent pairs reply; inconsistent or missing ones do not.
    let ok = nested::session(
        &r,
        0,
        "codex",
        &lines(&[
            started.clone(),
            mcp("a", json!("completed"), json!(false)),
            mcp("b", json!("failed"), json!(true)),
            done.clone(),
        ]),
        true,
    );
    assert_eq!(
        sig(&ok),
        vec![
            Sig::C(0, Tool::SwarmailGetLatestEmail),
            Sig::R(0, Outcome::Ok),
            Sig::C(1, Tool::SwarmailGetLatestEmail),
            Sig::R(1, Outcome::ToolError)
        ]
    );
    for (status, err) in [
        (json!("completed"), json!(true)),
        (json!("failed"), json!(false)),
        (json!("completed"), json!(null)),
        (json!(null), json!(false)),
    ] {
        let s = nested::session(
            &r,
            0,
            "codex",
            &lines(&[started.clone(), mcp("a", status, err), done.clone()]),
            true,
        );
        assert_eq!(
            sig(&s),
            vec![Sig::C(0, Tool::SwarmailGetLatestEmail)],
            "{s:?}"
        );
        assert_eq!(s.coverage.results, Component::Partial(Reason::MissingReply));
        assert_eq!(
            s.coverage.calls,
            Component::Partial(Reason::UnknownLifecycle)
        );
    }
    // Unknown items are an unknown lifecycle; user and reasoning items
    // carry nothing.
    let other = ev(json!({"type":"item_completed","item":{"type":"WebSearch","id":"w"}}));
    let quiet = ev(json!({"type":"item_completed","item":{"type":"Reasoning","id":"q"}}));
    let s = nested::session(
        &r,
        0,
        "codex",
        &lines(&[started, say, quiet, other, done]),
        true,
    );
    assert_eq!(sig(&s), vec![Sig::M]);
    assert_eq!(
        s.coverage.calls,
        Component::Partial(Reason::UnknownLifecycle)
    );
}

/// dsh keeps its direct rule under the driver: a finish after the last
/// closed turn completes it; the timeout fixture's own turn/end does not
/// without a finish.
#[test]
fn a_dsh_driver_session_keeps_the_direct_completion_rule() {
    let r = roster();
    let s = nested::session(&r, 0, "dsh", DSH, true);
    assert_eq!(s.coverage.messages, Component::Observed);
    let s = nested::session(&r, 0, "dsh", DSH, false);
    assert_eq!(s.coverage.messages, Component::Partial(Reason::Interrupted));
}

// ------------------------------------------------------------ descriptor

fn cp(v: serde_json::Value) -> serde_json::Map<String, serde_json::Value> {
    v.as_object().unwrap().clone()
}
fn named(kind: &str, locator: &str, home: &str) -> serde_json::Value {
    json!({"kind": kind, "locator": locator, "home": home})
}

/// The descriptor reads only the `transcript` checkpoint and the family's
/// session-finished checkpoint; identical repeats collapse to one, and
/// every conflict, malformed field, foreign kind, out-of-shape locator or
/// broken exchange refuses; a failed session stays unfinished. Injected `data.event` content is never read.
#[test]
fn the_descriptor_takes_one_locator_from_the_validated_exchange() {
    let home = "/h/.claude/projects";
    let t = named("claude-session", UUID, home);
    let start = cp(json!({"step":"transcript","transcript":t}));
    let finish = cp(json!({"step":"claude-code-session-finished","input_tokens":1,"transcript":t}));
    let event = cp(
        json!({"step":"x","event":{"type":"assistant"},"transcript":named("claude-session", OTHER_UUID, home)}),
    );
    let d = nested::descriptor(
        "claude",
        &[start.clone(), event.clone(), finish.clone()],
        Ending::Completed,
    );
    assert_eq!(
        d,
        Descriptor::Named {
            kind: "claude-session".into(),
            locator: UUID.into(),
            home: home.into(),
            finished: true
        }
    );
    // The start alone: named, not finished.
    let d = nested::descriptor("claude", std::slice::from_ref(&start), Ending::Completed);
    assert!(matches!(
        d,
        Descriptor::Named {
            finished: false,
            ..
        }
    ));
    // A finish without a locator still finishes the named one.
    let bare = cp(json!({"step":"claude-code-session-finished"}));
    assert!(matches!(
        nested::descriptor("claude", &[start.clone(), bare.clone()], Ending::Completed),
        Descriptor::Named { finished: true, .. }
    ));
    // Nothing named.
    assert_eq!(
        nested::descriptor("claude", &[bare, event], Ending::Completed),
        Descriptor::Absent
    );
    assert_eq!(
        nested::descriptor("claude", &[], Ending::Completed),
        Descriptor::Absent
    );
    // A broken exchange supplies nothing, not even a format fault, whatever
    // its checkpoints held; a valid one whose session the driver reports
    // failed (a timeout) keeps its locator unfinished, even past a finish
    // checkpoint.
    assert_eq!(
        nested::descriptor("claude", std::slice::from_ref(&start), Ending::Broken),
        Descriptor::Absent
    );
    let malformed = cp(json!({"step":"transcript","transcript":{"kind":"x"}}));
    assert_eq!(
        nested::descriptor("claude", &[malformed], Ending::Broken),
        Descriptor::Absent
    );
    assert_eq!(
        nested::descriptor("claude", &[start.clone(), finish.clone()], Ending::Failed),
        Descriptor::Named {
            kind: "claude-session".into(),
            locator: UUID.into(),
            home: home.into(),
            finished: false
        }
    );
    assert_eq!(
        nested::descriptor("claude", &[], Ending::Broken),
        Descriptor::Absent
    );
    // Conflicts, malformed objects, foreign kinds and ids.
    let with = |t: serde_json::Value| cp(json!({"step":"transcript","transcript":t}));
    for bad in [
        vec![
            start.clone(),
            with(named("claude-session", OTHER_UUID, home)),
        ],
        vec![
            start.clone(),
            with(named("claude-session", UUID, "/elsewhere")),
        ],
        vec![with(named("codex-thread", UUID, home))],
        vec![with(named("file", UUID, home))],
        vec![with(named("claude-session", "../../etc/passwd", home))],
        vec![with(named("claude-session", &UUID.replace('-', "_"), home))],
        vec![with(json!({"kind":"claude-session","locator":UUID}))],
        vec![with(
            json!({"kind":"claude-session","locator":UUID,"home":home,"extra":1}),
        )],
        vec![with(
            json!({"kind":"claude-session","locator":7,"home":home}),
        )],
        vec![with(json!("a string"))],
        vec![with(named("claude-session", UUID, &"/a".repeat(3000)))],
    ] {
        assert_eq!(
            nested::descriptor("claude", &bad, Ending::Completed),
            Descriptor::Invalid,
            "{bad:?}"
        );
    }
    // Each family's own kind and locator shape.
    let codex = cp(
        json!({"step":"codex-session-finished","transcript":named("codex-thread", UUID, "/h/.codex")}),
    );
    assert!(matches!(
        nested::descriptor("codex", &[codex], Ending::Completed),
        Descriptor::Named { finished: true, .. }
    ));
    let dsh =
        |l: &str| cp(json!({"step":"transcript","transcript":named("dsh-session", l, "/h/.dsh")}));
    assert!(matches!(
        nested::descriptor("dsh", &[dsh(SEAT)], Ending::Completed),
        Descriptor::Named {
            finished: false,
            ..
        }
    ));
    let long = format!("sessions/brokkr/seat-{}", "a".repeat(129));
    for l in [
        "sessions/brokkr/seat-",
        "sessions/brokkr/seat-a/b",
        "sessions/brokkr/../seat-a",
        "/sessions/brokkr/seat-a",
        "sessions/other/seat-a",
        UUID,
        long.as_str(),
    ] {
        assert_eq!(
            nested::descriptor("dsh", &[dsh(l)], Ending::Completed),
            Descriptor::Invalid,
            "{l}"
        );
    }
}

/// The handoff is one bounded line: the encoded descriptor decodes; a cut
/// line, a second line, an unknown field or an overlong frame does not.
#[test]
fn the_handoff_is_one_bounded_descriptor_line() {
    for d in [
        Descriptor::Absent,
        Descriptor::Invalid,
        Descriptor::Named {
            kind: "codex-thread".into(),
            locator: UUID.into(),
            home: "/h/.codex".into(),
            finished: true,
        },
    ] {
        let line = nested::encode(&d);
        assert_eq!(nested::decode(&line), Some(d.clone()));
        assert_eq!(nested::decode(line.strip_suffix(b"\n").unwrap()), None);
        assert_eq!(nested::decode(&[line.clone(), line].concat()), None);
    }
    assert_eq!(
        nested::decode(b"{\"descriptor\":\"absent\",\"x\":1}\n"),
        None
    );
    assert_eq!(nested::decode(b"\n"), None);
    let big = format!(
        "{{\"descriptor\":\"named\",\"kind\":\"k\",\"locator\":\"{}\",\"home\":\"h\",\"finished\":true}}\n",
        "a".repeat(FRAME_LIMIT)
    );
    assert_eq!(nested::decode(big.as_bytes()), None);
}

// ------------------------------------------------------------ the file

const FAMILIES: [&str; 3] = ["claude", "codex", "dsh"];
const ROLLOUT: &str = "rollout-2026-12-04T10-11-12-";
fn fresh() -> (tempfile::TempDir, PathBuf) {
    let d = crate::runner::private_tempdir("nested-locator-").unwrap();
    let home = std::fs::canonicalize(d.path()).unwrap();
    (d, home)
}
fn locator(family: &str) -> &'static str {
    if family == "dsh" { SEAT } else { UUID }
}
fn claimed(home: &Path, family: &str) -> String {
    let root = nested::home_of(family)
        .iter()
        .fold(home.to_path_buf(), |p, c| p.join(c));
    root.to_str().unwrap().to_string()
}
/// The discovered levels of each layout, outermost first, and the leaf.
fn levels(home: &Path, family: &str) -> (Vec<PathBuf>, PathBuf) {
    let root = PathBuf::from(claimed(home, family));
    match family {
        "claude" => {
            let slug = root.join("-home-u-work");
            (vec![slug.clone()], slug.join(format!("{UUID}.jsonl")))
        }
        "codex" => {
            let y = root.join("sessions/2026");
            let m = y.join("12");
            let d = m.join("04");
            let leaf = d.join(format!("{ROLLOUT}{UUID}.jsonl"));
            (vec![y, m, d], leaf)
        }
        _ => {
            let slug = root.join(SEAT).join("-home-u-work");
            let dir = slug.join("session-0123abcd-ef_9");
            let leaf = dir.join(capture::DSH_LEAF);
            (vec![slug, dir], leaf)
        }
    }
}
fn tree(home: &Path, family: &str, bytes: &[u8]) -> PathBuf {
    let (_, leaf) = levels(home, family);
    std::fs::create_dir_all(leaf.parent().unwrap()).unwrap();
    std::fs::write(&leaf, bytes).unwrap();
    leaf
}
fn read(home: &Path, family: &str) -> Result<Option<Vec<u8>>, &'static str> {
    nested::file(
        home,
        family,
        nested::kind_of(family),
        locator(family),
        &claimed(home, family),
    )
}

/// Each family's exact layout under a private `HOME`: nothing written is
/// no evidence; the named file is read; a file beside a discovered entry
/// that is not itself discovered is neither read nor refused.
#[test]
fn each_locator_reads_its_one_file_under_the_private_home() {
    for family in FAMILIES {
        let (_d, home) = fresh();
        assert_eq!(read(&home, family), Ok(None), "{family}: no root");
        let (dirs, leaf) = levels(&home, family);
        std::fs::create_dir_all(dirs[0].parent().unwrap()).unwrap();
        assert_eq!(read(&home, family), Ok(None), "{family}: an empty root");
        std::fs::create_dir_all(leaf.parent().unwrap()).unwrap();
        assert_eq!(read(&home, family), Ok(None), "{family}: no leaf");
        tree(&home, family, b"{}\n");
        assert_eq!(read(&home, family), Ok(Some(b"{}\n".to_vec())), "{family}");
        if family != "codex" {
            std::fs::write(leaf.with_file_name("other.jsonl"), b"x").unwrap();
            assert_eq!(read(&home, family), Ok(Some(b"{}\n".to_vec())), "{family}");
        }
    }
}

/// Shapes refused before anything is looked up: a claimed home that is not
/// the family's root under this `HOME` (another HOME, a sibling sharing its
/// prefix, traversal, a trailing separator), a wrong kind, a locator id or
/// path outside the observed shape.
#[test]
fn a_locator_outside_the_observed_shape_refuses() {
    for family in FAMILIES {
        let (_d, home) = fresh();
        let (_e, other) = fresh();
        tree(&home, family, b"{}\n");
        tree(&other, family, b"{}\n");
        let root = claimed(&home, family);
        let sibling = format!("{}x{}", home.display(), &root[home.as_os_str().len()..]);
        let traversal = format!(
            "{}/../{}",
            root,
            Path::new(&root).file_name().unwrap().to_str().unwrap()
        );
        for bad in [
            claimed(&other, family),
            sibling,
            traversal,
            format!("{root}/"),
            format!("{root}/."),
            root.replacen('/', "//", 1),
            "relative/.dsh".into(),
        ] {
            let got = nested::file(
                &home,
                family,
                nested::kind_of(family),
                locator(family),
                &bad,
            );
            assert_eq!(got, Err(nested::REFUSED), "{family}: {bad}");
        }
        for kind in ["file", "claude-session", "codex-thread", "dsh-session"] {
            if kind != nested::kind_of(family) {
                assert_eq!(
                    nested::file(&home, family, kind, locator(family), &root),
                    Err(nested::REFUSED),
                    "{family}: {kind}"
                );
            }
        }
        for id in [
            "../x",
            "",
            UUID.trim_end_matches('1'),
            "sessions/brokkr/seat-a/../../x",
            "seat-a",
        ] {
            if id == locator(family) {
                continue;
            }
            let got = nested::file(&home, family, nested::kind_of(family), id, &root);
            assert_eq!(got, Err(nested::REFUSED), "{family}: {id}");
        }
    }
    // A Codex rollout of another day, another thread, or another stamp.
    for name in [
        format!("rollout-2026-12-05T10-11-12-{UUID}.jsonl"),
        format!("{ROLLOUT}{OTHER_UUID}.jsonl"),
        format!("rollout-2026-12-04-10-11-12-{UUID}.jsonl"),
        format!("{ROLLOUT}{UUID}.json"),
        format!("rollout-2026-12-04T24-11-12-{UUID}.jsonl"),
        format!("rollout-2026-12-04T10-60-12-{UUID}.jsonl"),
        format!("rollout-2026-12-04T10-11-60-{UUID}.jsonl"),
        "notes.txt".into(),
    ] {
        let (_d, home) = fresh();
        let (dirs, _) = levels(&home, "codex");
        std::fs::create_dir_all(&dirs[2]).unwrap();
        std::fs::write(dirs[2].join(&name), b"{}\n").unwrap();
        assert_eq!(read(&home, "codex"), Err(nested::REFUSED), "{name}");
    }
    // A misnamed or out-of-calendar Codex date level, a misnamed dsh
    // session directory.
    for days in [
        "sessions/26/12/04",
        "sessions/2026/13/04",
        "sessions/2026/00/04",
        "sessions/2026/12/32",
        "sessions/2026/12/00",
    ] {
        let (_d, home) = fresh();
        std::fs::create_dir_all(PathBuf::from(claimed(&home, "codex")).join(days)).unwrap();
        assert_eq!(read(&home, "codex"), Err(nested::REFUSED), "{days}");
    }
    let (_d, home) = fresh();
    let (dirs, _) = levels(&home, "dsh");
    std::fs::create_dir_all(dirs[0].join("session-a.b")).unwrap();
    assert_eq!(read(&home, "dsh"), Err(nested::REFUSED));
}

/// Links at every level, a hard-linked leaf, a file where a directory
/// belongs, a directory where the leaf belongs, a FIFO leaf (refused at
/// once, never waited on), a second entry at every discovery level, and a
/// group-writable HOME.
#[test]
fn links_special_files_and_second_entries_refuse() {
    use std::os::unix::fs::{PermissionsExt as _, symlink};
    for family in FAMILIES {
        let (dirs, _) = levels(Path::new("/x"), family);
        for level in 0..dirs.len() {
            // A link standing for a discovered directory.
            let (_d, home) = fresh();
            let (dirs, _) = levels(&home, family);
            let target = home.join("outside");
            std::fs::create_dir(&target).unwrap();
            std::fs::create_dir_all(dirs[level].parent().unwrap()).unwrap();
            symlink(&target, &dirs[level]).unwrap();
            assert_eq!(
                read(&home, family),
                Err(nested::REFUSED),
                "{family}: link at {level}"
            );
            // A file standing for it.
            let (_d, home) = fresh();
            let (dirs, _) = levels(&home, family);
            std::fs::create_dir_all(dirs[level].parent().unwrap()).unwrap();
            std::fs::write(&dirs[level], b"x").unwrap();
            let got = read(&home, family);
            assert!(
                got == Err(nested::REFUSED),
                "{family}: file at {level}: {got:?}"
            );
            // A second entry beside it.
            let (_d, home) = fresh();
            let (dirs, _) = levels(&home, family);
            tree(&home, family, b"{}\n");
            let twin = dirs[level].with_file_name(if family == "codex" {
                "99"
            } else {
                "session-twin"
            });
            std::fs::create_dir(&twin).unwrap();
            assert_eq!(
                read(&home, family),
                Err(nested::AMBIGUOUS),
                "{family}: twin at {level}"
            );
        }
        // A second rollout beside the thread's in its day directory.
        if family == "codex" {
            let (_d, home) = fresh();
            let leaf = tree(&home, family, b"{}\n");
            std::fs::write(
                leaf.with_file_name(format!("{ROLLOUT}{OTHER_UUID}.jsonl")),
                b"{}\n",
            )
            .unwrap();
            assert_eq!(
                read(&home, family),
                Err(nested::AMBIGUOUS),
                "codex: second rollout"
            );
        }
        // The family root itself and the HOME's fixed components as links.
        let (_d, home) = fresh();
        let outside = home.join("outside");
        std::fs::create_dir(&outside).unwrap();
        let first = home.join(nested::home_of(family)[0]);
        symlink(&outside, &first).unwrap();
        assert_eq!(
            read(&home, family),
            Err(nested::REFUSED),
            "{family}: root link"
        );
        // The leaf: a link, a hard link, a directory, a FIFO.
        let (_d, home) = fresh();
        let leaf = tree(&home, family, b"{}\n");
        let real = home.join("real.jsonl");
        std::fs::rename(&leaf, &real).unwrap();
        symlink(&real, &leaf).unwrap();
        assert_eq!(
            read(&home, family),
            Err(nested::REFUSED),
            "{family}: leaf link"
        );
        std::fs::remove_file(&leaf).unwrap();
        std::fs::hard_link(&real, &leaf).unwrap();
        assert_eq!(
            read(&home, family),
            Err(nested::REFUSED),
            "{family}: hard link"
        );
        std::fs::remove_file(&leaf).unwrap();
        std::fs::create_dir(&leaf).unwrap();
        assert_eq!(
            read(&home, family),
            Err(nested::REFUSED),
            "{family}: leaf dir"
        );
        std::fs::remove_dir(&leaf).unwrap();
        let fifo = std::ffi::CString::new(leaf.to_str().unwrap()).unwrap();
        assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) }, 0);
        // A blocking open would hang here; the read refuses at once.
        assert_eq!(read(&home, family), Err(nested::REFUSED), "{family}: fifo");
        // A group-writable HOME is not the agent's private scratch.
        let (_d, home) = fresh();
        tree(&home, family, b"{}\n");
        std::fs::set_permissions(&home, std::fs::Permissions::from_mode(0o770)).unwrap();
        assert_eq!(
            read(&home, family),
            Err(nested::REFUSED),
            "{family}: shared home"
        );
    }
}

/// The same ids under two private HOMEs: each read sees its own file.
/// Exactly the input cap is read whole and names no excess; one byte more
/// is kept one past the cap and the projector names the input cap.
#[test]
fn two_homes_stay_apart_and_the_input_cap_is_exact() {
    for family in FAMILIES {
        let (_a, first) = fresh();
        let (_b, second) = fresh();
        tree(&first, family, b"first\n");
        tree(&second, family, b"second\n");
        assert_eq!(read(&first, family), Ok(Some(b"first\n".to_vec())));
        assert_eq!(read(&second, family), Ok(Some(b"second\n".to_vec())));
        let r = roster();
        for (len, kept, cut) in [
            (INPUT_LIMIT, INPUT_LIMIT, Truncation::None),
            (INPUT_LIMIT + 1, capture::KEEP_LIMIT, Truncation::InputCap),
            (INPUT_LIMIT + 100, capture::KEEP_LIMIT, Truncation::InputCap),
        ] {
            let (_d, home) = fresh();
            tree(&home, family, &vec![b'\n'; len]);
            let bytes = read(&home, family).unwrap().unwrap();
            assert_eq!(bytes.len(), kept, "{family}: {len}");
            assert_eq!(
                nested::session(&r, 0, family, &bytes, true).truncation,
                cut,
                "{family}: {len}"
            );
        }
    }
}

// ------------------------------------------------------------ admission

/// The shipped table lists exactly the three pairs whose three 0145 proofs
/// are recorded (2026-12-07, `evals/wrappers.md`): Claude Code 2.1.329,
/// codex-cli 0.172.0 and dsh 0.2.2-rc.1, each via brokkr under driver
/// 0.17.0. Checked against an enumeration written here, not read back from
/// the table: the runner's lookup ([`nested::proved`], by the via-brokkr
/// profile provenance names) and the wrapper's ([`nested::launch_admitted`],
/// by the direct paid selection) admit those three and nothing else; every
/// superseded or retired via-brokkr profile, every direct profile and every
/// other driver version (the earlier pin 0.15.2, a future one) refuse. A
/// synthetic pair still admits exactly itself.
#[test]
fn the_three_proved_nested_pairs_ship_and_nothing_else_admits() {
    use crate::provenance::WrapperProfile as W;
    let listed = [
        W::Claude2_1_329ViaBrokkr,
        W::Codex0_172_0ViaBrokkr,
        W::Dsh0_2_2Rc1ViaBrokkr,
    ];
    assert_eq!(
        nested::NESTED_LIVE_PROVED,
        &[
            (W::Claude2_1_329ViaBrokkr, "0.17.0"),
            (W::Codex0_172_0ViaBrokkr, "0.17.0"),
            (W::Dsh0_2_2Rc1ViaBrokkr, "0.17.0"),
        ]
    );
    // The pinned launch version the rows name.
    assert_eq!(crate::wrappers::DRIVER_VERSION, "0.17.0");
    let every = <W as clap::ValueEnum>::value_variants();
    assert_eq!(every.len(), 14, "a new profile joins this audit");
    for &p in every {
        let admits = listed.contains(&p);
        assert_eq!(nested::proved(p), admits, "{p:?}");
        assert_eq!(
            nested::proved_in(
                nested::NESTED_LIVE_PROVED,
                p,
                crate::wrappers::DRIVER_VERSION
            ),
            admits,
            "{p:?}"
        );
        // The wrapper reads the paid selection, always the direct profile.
        if !p.via_brokkr() {
            assert_eq!(
                nested::launch_admitted(p),
                listed.contains(&p.via()),
                "{p:?}"
            );
        }
        for other in ["0.15.2", "0.17.1", "0.18.0", "0.16.1", "", "0.17"] {
            assert!(
                !nested::proved_in(nested::NESTED_LIVE_PROVED, p, other),
                "{p:?} {other}"
            );
            assert!(!nested::launch_admitted_in(
                nested::NESTED_LIVE_PROVED,
                p.direct(),
                other
            ));
        }
    }
    for f in FAMILIES {
        assert!(nested::family_proved(f), "{f}");
    }
    assert!(!nested::family_proved("antigravity"));
    let table = [(W::Codex0_172_0ViaBrokkr, "0.17.0")];
    assert!(nested::proved_in(
        &table,
        W::Codex0_172_0ViaBrokkr,
        "0.17.0"
    ));
    assert!(!nested::proved_in(
        &table,
        W::Codex0_172_0ViaBrokkr,
        "0.15.2"
    ));
    assert!(!nested::proved_in(
        &table,
        W::Codex0_166_0ViaBrokkr,
        "0.17.0"
    ));
    assert!(!nested::proved_in(
        &table,
        W::Claude2_1_329ViaBrokkr,
        "0.17.0"
    ));
    let direct = [(W::Codex0_172_0, "0.17.0")];
    assert!(!nested::proved_in(&direct, W::Codex0_172_0, "0.17.0"));
    // Each listed pair alone in a synthetic table admits exactly itself
    // under exactly the pinned driver, on both the runner's side (its
    // via-brokkr profile) and the wrapper's (its direct selection), so no
    // row of the shipped table leans on another. Every other profile, every
    // superseded via-brokkr profile among them, another driver version and
    // a direct profile stay refused.
    let superseded = [
        W::Claude2_1_310ViaBrokkr,
        W::Codex0_164_0ViaBrokkr,
        W::Dsh0_1_5Rc1ViaBrokkr,
        W::Codex0_166_0ViaBrokkr,
    ];
    for s in superseded {
        assert!(!nested::proved(s), "{s:?}");
        assert!(!nested::launch_admitted(s.direct()), "{s:?}");
    }
    for listed in listed {
        let table = [(listed, "0.17.0")];
        for &p in every {
            let admits = p == listed;
            assert_eq!(nested::proved_in(&table, p, "0.17.0"), admits, "{p:?}");
            for other in ["0.15.2", "0.17.1", "0.16.1", "", "0.17"] {
                assert!(!nested::proved_in(&table, p, other), "{p:?} {other}");
                assert!(!nested::launch_admitted_in(&table, p.direct(), other));
            }
            if !p.via_brokkr() {
                assert_eq!(
                    nested::launch_admitted_in(&table, p, "0.17.0"),
                    p.via() == listed,
                    "{p:?}"
                );
            }
        }
        for s in superseded {
            assert_eq!(s.family(), s.direct().family());
            assert!(!nested::proved_in(&table, s, "0.17.0"), "{s:?}");
            assert!(!nested::launch_admitted_in(&table, s.direct(), "0.17.0"));
        }
    }
}

/// The live observation of 2026-12-06: every dsh session directory held
/// `session.lock` beside `session.v4.jsonl`. The reader discovers the one
/// `session-<id>` directory and opens its fixed leaf, so the lock neither
/// refuses the read nor is read; a lock alone is no evidence; a second
/// session directory still refuses. Shape-only bytes, nothing of a real
/// session.
#[test]
fn a_dsh_session_lock_beside_its_session_file_is_neither_refused_nor_read() {
    let (_d, home) = fresh();
    let (dirs, leaf) = levels(&home, "dsh");
    let lock = leaf.with_file_name("session.lock");
    std::fs::create_dir_all(&dirs[1]).unwrap();
    std::fs::write(&lock, b"lock-bytes-never-read\n").unwrap();
    // The lock alone: the named leaf was never written.
    assert_eq!(read(&home, "dsh"), Ok(None));
    std::fs::write(&leaf, b"{\"v4\":\"session\"}\n").unwrap();
    assert_eq!(
        read(&home, "dsh"),
        Ok(Some(b"{\"v4\":\"session\"}\n".to_vec()))
    );
    // The lock is untouched, and a lock that is not a regular file (as
    // nothing opens it) still does not refuse.
    assert_eq!(std::fs::read(&lock).unwrap(), b"lock-bytes-never-read\n");
    std::fs::remove_file(&lock).unwrap();
    std::fs::create_dir(&lock).unwrap();
    assert_eq!(
        read(&home, "dsh"),
        Ok(Some(b"{\"v4\":\"session\"}\n".to_vec()))
    );
    std::fs::remove_dir(&lock).unwrap();
    std::fs::write(&lock, b"lock-bytes-never-read\n").unwrap();
    // The v4 file removed: absence again, not the lock.
    std::fs::remove_file(&leaf).unwrap();
    assert_eq!(read(&home, "dsh"), Ok(None));
    // A second session directory, each with its lock: ambiguous.
    std::fs::write(&leaf, b"{}\n").unwrap();
    let twin = dirs[1].with_file_name("session-twin");
    std::fs::create_dir(&twin).unwrap();
    std::fs::write(twin.join("session.lock"), b"x").unwrap();
    std::fs::write(twin.join(capture::DSH_LEAF), b"{}\n").unwrap();
    assert_eq!(read(&home, "dsh"), Err(nested::AMBIGUOUS));
}

/// The runner's projection of a nested handoff: no handoff is no evidence
/// (the lifecycle stands without an exit), an unreadable or invalid one
/// and a refused locator are `format_unknown`, a named file projects
/// through its family's rule, and a finish counts only with an observed
/// exit.
#[test]
fn the_runner_projects_a_handoff_through_the_confined_read() {
    let r = roster();
    let (_d, home) = fresh();
    tree(&home, "codex", CODEX);
    let unknown = Some(capture::absent(0, Reason::CoverageUnknown));
    let format = Some(capture::absent(0, Reason::FormatUnknown));
    assert_eq!(nested::project(&r, 0, "codex", &home, b"", false), None);
    assert_eq!(nested::project(&r, 0, "codex", &home, b"", true), unknown);
    let absent = nested::encode(&Descriptor::Absent);
    assert_eq!(nested::project(&r, 0, "codex", &home, &absent, false), None);
    assert_eq!(
        nested::project(&r, 0, "codex", &home, &absent, true),
        unknown
    );
    let invalid = nested::encode(&Descriptor::Invalid);
    assert_eq!(
        nested::project(&r, 0, "codex", &home, &invalid, true),
        format
    );
    assert_eq!(
        nested::project(&r, 0, "codex", &home, b"garbage\n", true),
        format
    );
    let named = |home: &Path, finished: bool| {
        nested::encode(&Descriptor::Named {
            kind: "codex-thread".into(),
            locator: UUID.into(),
            home: claimed(home, "codex"),
            finished,
        })
    };
    let s = nested::project(&r, 0, "codex", &home, &named(&home, true), true).unwrap();
    assert_eq!(sig(&s), proof_sequence([1, 0, 0], 1));
    assert_eq!(s.coverage, Coverage::observed());
    for (finished, exited) in [(true, false), (false, true)] {
        let s = nested::project(&r, 0, "codex", &home, &named(&home, finished), exited).unwrap();
        assert_eq!(s.coverage.messages, Component::Partial(Reason::Interrupted));
    }
    // Another HOME's claimed root refuses here.
    let (_e, other) = fresh();
    assert_eq!(
        nested::project(&r, 0, "codex", &home, &named(&other, true), true),
        format
    );
    // A named file not written is no evidence.
    assert_eq!(
        nested::project(&r, 0, "codex", &other, &named(&other, true), true),
        unknown
    );
}
