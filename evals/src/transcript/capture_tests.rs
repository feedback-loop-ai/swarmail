//! The capture decision 0143 permits (accepted 2026-12-02), proved offline:
//! the committed shape-only fixtures of the live proof of 2026-12-03
//! (`specs/trial-transcripts/live-proof-2026-12-03/`) replayed through the
//! shipped parsers, the result-flag, failed-call and turn-boundary rules
//! they settled, the bounded reader, the dsh v4 session locator and the
//! shipped availability decision.
use super::*;
use serde_json::json;

const ID: &str = "0123456789abcdef0123456789abcdef";
fn agent(i: usize) -> Assigned {
    Assigned {
        identity: format!("{}.1a2b3@example.test", INBOX_NAMES[i]),
        inbox: format!("eval-89abcdef-{}", INBOX_NAMES[i]),
    }
}
const APP: &str = "http://127.0.0.1:41000";
const MCP: &str = "http://127.0.0.1:41001/mcp";
fn full(n: usize, registry: crate::toolvalues::Registry) -> Roster {
    Roster::assigned(
        (0..n).map(agent).collect(),
        APP.into(),
        MCP.into(),
        registry,
    )
    .unwrap()
}
fn lines(v: &[serde_json::Value]) -> Vec<u8> {
    v.iter()
        .map(|l| serde_json::to_string(l).unwrap() + "\n")
        .collect::<String>()
        .into_bytes()
}
fn wrapper_row(profile: crate::provenance::WrapperProfile, task: &str) -> TrialResult {
    let req = crate::runner::TrialRequest {
        task: Some(task.into()),
        agent: Some("w".into()),
        argv: vec!["/bin/agent".into()],
        agent_model: Some("claude-sonnet-5-5".into()),
        wrapper_profile: Some(profile),
        ..Default::default()
    };
    let mut r = crate::runner::refused_row(&req, ID);
    r.provenance.agent.tool_surface = crate::provenance::ToolSurface::declared(profile);
    r.provenance.task.definition_sha256 = crate::provenance::Availability::present(
        crate::provenance::task_hash(task).unwrap(),
        crate::provenance::Source::CatalogueDefinition,
    );
    r
}
fn exit(code: Option<i32>) -> crate::runner::AgentExit {
    crate::runner::AgentExit {
        identity: "x".into(),
        code,
        signal: None,
    }
}

// ------------------------------------------------- the live-proof fixtures

/// The committed shape-only captures, byte for byte.
const CLAUDE_2_1_329: &[u8] =
    include_bytes!("../../../specs/trial-transcripts/live-proof-2026-12-03/claude-2.1.329.ndjson");
const CLAUDE_2_1_335: &[u8] =
    include_bytes!("../../../specs/trial-transcripts/live-proof-2026-12-03/claude-2.1.335.ndjson");
const CODEX_0_172_0: &[u8] =
    include_bytes!("../../../specs/trial-transcripts/live-proof-2026-12-03/codex-0.172.0.ndjson");
const DSH_0_2_2_RC_1: &[u8] = include_bytes!(
    "../../../specs/trial-transcripts/live-proof-2026-12-03/dsh-0.2.2-rc.1.session.v4.ndjson"
);

/// One event's shape, for comparing a projected sequence.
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
/// The live session's exchange: the three named calls in order, each
/// answered by a reply to its ordinal, the first two succeeding and the
/// third a tool error; `before[i]` assistant messages precede call `i` and
/// `after` follow the last reply.
fn live_sequence(before: [usize; 3], after: usize) -> Vec<Sig> {
    let tools = [
        Tool::SwarmailGetLatestEmail,
        Tool::SwarmailWaitForCode,
        Tool::SwarmailListAttachments,
    ];
    let mut out = Vec::new();
    for (i, tool) in tools.into_iter().enumerate() {
        out.extend((0..before[i]).map(|_| Sig::M));
        out.push(Sig::C(i as u32, tool));
        let outcome = if i == 2 {
            Outcome::ToolError
        } else {
            Outcome::Ok
        };
        out.push(Sig::R(i as u32, outcome));
    }
    out.extend((0..after).map(|_| Sig::M));
    out
}
/// Each call carries its projected arguments, each message and reply its
/// scanned parts. Every source value was replaced, so every part is an
/// omission: nothing of the replacement strings is inferred.
fn assert_projected(s: &Session, argument: Argument) {
    for e in &s.events {
        match e {
            Event::Call { arguments, .. } => assert_eq!(arguments, &vec![argument], "{s:?}"),
            Event::Message { parts, .. } | Event::Result { parts, .. } => {
                assert_eq!(parts, &vec![omitted(Omission::Prose)], "{s:?}")
            }
        }
    }
    // The record passes the verifier's own session checks.
    assert_eq!(session(s, 0, 1), Ok(()));
}
fn untrusted(reason: Omission) -> Argument {
    Argument {
        key: Key::Untrusted,
        value: Value::Fact {
            fact: omitted(reason),
        },
    }
}

/// Both Claude captures (2.1.329, and 2.1.335 without two of the recipe's
/// flags) through the production entry point: the assistant text first and
/// last, the three named calls with their (redacted object) arguments, a
/// `rate_limit_event` between the first call and its reply, replies without
/// `is_error` as successes and the third, `is_error: true`, a tool error
/// with its string content scanned. The terminal `result` completes all four.
#[test]
fn the_live_claude_captures_project_all_four_components() {
    let r = full(1, crate::toolvalues::Registry::new());
    for fixture in [CLAUDE_2_1_329, CLAUDE_2_1_335] {
        let s = capture::direct_bytes(&r, 0, "claude", fixture, true);
        assert_eq!(sig(&s), live_sequence([1, 0, 0], 1), "{s:?}");
        assert_eq!(s.coverage, Coverage::observed());
        assert_eq!(s.truncation, Truncation::None);
        assert_projected(&s, untrusted(Omission::UntrustedKey));
        // Each event in its own source record, in file order.
        let groups: Vec<u32> = s.events.iter().map(|e| e.order().1).collect();
        assert!(groups.windows(2).all(|w| w[0] < w[1]), "{groups:?}");
    }
}

/// The result flag the live shape settled, on inert records: absent and
/// `false` are a success, `true` a tool error, and any other value
/// establishes neither, so the call is left without a reply. A
/// `rate_limit_event` between a call and its reply changes nothing.
#[test]
fn claude_result_flags_are_read_conservatively_across_a_rate_limit_record() {
    let r = full(1, crate::toolvalues::Registry::new());
    let run = |flag: Option<serde_json::Value>| {
        let mut block =
            json!({"type":"tool_result","tool_use_id":"t1","content":"eval-89abcdef-ada"});
        if let Some(f) = flag {
            block["is_error"] = f;
        }
        let bytes = lines(&[
            json!({"type":"assistant","message":{"content":[
                {"type":"tool_use","id":"t1","name":"mcp__swarmail__swarmail_get_latest_email","input":{"inbox":"eval-89abcdef-ada"}}]}}),
            json!({"type":"rate_limit_event","rate_limit_info":{"status":"allowed"}}),
            json!({"type":"user","message":{"content":[block]}}),
            json!({"type":"result","subtype":"success"}),
        ]);
        capture::direct_bytes(&r, 0, "claude", &bytes, true)
    };
    for (flag, outcome) in [
        (None, Outcome::Ok),
        (Some(json!(false)), Outcome::Ok),
        (Some(json!(true)), Outcome::ToolError),
    ] {
        let s = run(flag);
        assert_eq!(
            sig(&s),
            vec![Sig::C(0, Tool::SwarmailGetLatestEmail), Sig::R(0, outcome)]
        );
        let Event::Result { parts, .. } = &s.events[1] else {
            panic!("{s:?}")
        };
        assert_eq!(parts, &vec![Part::Inbox { agent: 0 }]);
        assert_eq!(s.coverage, Coverage::observed());
    }
    for malformed in [json!("false"), json!(0), json!(null), json!({})] {
        let s = run(Some(malformed.clone()));
        assert_eq!(
            sig(&s),
            vec![Sig::C(0, Tool::SwarmailGetLatestEmail)],
            "{malformed}"
        );
        assert_eq!(
            s.coverage.calls,
            Component::Partial(Reason::UnknownLifecycle)
        );
        assert_eq!(s.coverage.results, Component::Partial(Reason::MissingReply));
    }
}

/// The Codex capture through the production entry point: the two agent
/// messages around the three `mcp_tool_call` items, each seen started then
/// completed under one id and counted once, and the failed third
/// (`status: failed`, `error: null`) a tool error whose text comes from
/// `result.content`. `turn.completed` completes all four components.
#[test]
fn the_live_codex_capture_projects_all_four_components() {
    let r = full(1, crate::toolvalues::Registry::new());
    let s = capture::direct_bytes(&r, 0, "codex", CODEX_0_172_0, true);
    assert_eq!(sig(&s), live_sequence([1, 0, 0], 1), "{s:?}");
    assert_eq!(s.coverage, Coverage::observed());
    assert_projected(&s, untrusted(Omission::UntrustedKey));
    let Some(Event::Result { parts, .. }) = s.events.get(6) else {
        panic!("{s:?}")
    };
    assert!(!parts.is_empty(), "the failed reply's text is scanned");
}

/// Codex's failed completion: a usable `error.message` is the failure text;
/// an empty or absent one falls back to the result content, scanned either
/// way, never an empty reply.
#[test]
fn a_failed_codex_call_scans_its_message_or_its_result_content() {
    let r = full(1, crate::toolvalues::Registry::new());
    let item = |error: serde_json::Value| {
        json!({"type":"item.completed","item":{"id":"i1","type":"mcp_tool_call","server":"swarmail",
            "tool":"swarmail_list_attachments","arguments":{"id":"x"},"status":"failed","error":error,
            "result":{"content":[{"type":"text","text":"from eval-89abcdef-ada"}]}}})
    };
    let prose = omitted(Omission::Prose);
    let ada = Part::Inbox { agent: 0 };
    for (error, want) in [
        (
            json!({"message":"no eval-89abcdef-ada here"}),
            vec![prose, ada, prose],
        ),
        (json!({"message":""}), vec![prose, ada]),
        (json!(null), vec![prose, ada]),
    ] {
        let bytes = lines(&[item(error.clone()), json!({"type":"turn.completed"})]);
        let s = capture::direct_bytes(&r, 0, "codex", &bytes, true);
        assert_eq!(
            sig(&s),
            vec![
                Sig::C(0, Tool::SwarmailListAttachments),
                Sig::R(0, Outcome::ToolError)
            ]
        );
        let Event::Result { parts, .. } = &s.events[1] else {
            panic!()
        };
        assert_eq!(parts, &want, "{error}");
    }
}

/// The dsh v4 session file through the production entry point: the four
/// assistant messages' `text` blocks (reasoning dropped), the three calls
/// once each from `tool/call` (the assistant's mirrored `tool-call` blocks
/// ignored), each string argument one `structured` omission under an
/// `untrusted` key, and three replies linked by `toolCallId`, the third
/// (`isError: true`) a tool error. The observed exit after the closing
/// `turn/end` completes all four components.
#[test]
fn the_live_dsh_session_projects_all_four_components() {
    let r = full(1, crate::toolvalues::Registry::new());
    let s = capture::dsh(&r, 0, DSH_0_2_2_RC_1, true);
    assert_eq!(sig(&s), live_sequence([1, 1, 1], 1), "{s:?}");
    assert_eq!(s.coverage, Coverage::observed());
    assert_projected(&s, untrusted(Omission::Structured));
    // The same file without an observed exit is an interrupted prefix.
    let s = capture::dsh(&r, 0, DSH_0_2_2_RC_1, false);
    assert_eq!(sig(&s), live_sequence([1, 1, 1], 1));
    assert_eq!(s.coverage.messages, Component::Partial(Reason::Interrupted));
}

/// Only the closed last turn and an observed exit complete a dsh session:
/// a stream cut after a new `turn/start` is interrupted with or without an
/// exit, as is a file with no turn boundary; a malformed frame before a
/// reply ends the prefix as `format_unknown`.
#[test]
fn a_dsh_session_completes_only_on_an_exit_after_its_last_turn_closed() {
    let r = full(1, crate::toolvalues::Registry::new());
    let next_turn = lines(&[
        json!({"type":"turn/start","data":{"turn":1}}),
        json!({"type":"assistant/message","data":{"message":{"role":"assistant","content":[{"type":"text","text":"more"}]}}}),
    ]);
    let cut = [DSH_0_2_2_RC_1, &next_turn].concat();
    let interrupted = Component::Partial(Reason::Interrupted);
    for exited in [true, false] {
        let s = capture::dsh(&r, 0, &cut, exited);
        assert_eq!(s.events.len(), 11, "{s:?}");
        assert_eq!(
            s.coverage,
            Coverage {
                messages: interrupted,
                calls: interrupted,
                arguments: interrupted,
                results: interrupted,
            },
            "exited: {exited}"
        );
    }
    // A later `turn/end` closes the second turn too.
    let closed = [
        cut.as_slice(),
        &lines(&[json!({"type":"turn/end","data":{"turn":1}})]),
    ]
    .concat();
    assert_eq!(
        capture::dsh(&r, 0, &closed, true).coverage,
        Coverage::observed()
    );
    // No turn boundary at all: nothing closed, never complete.
    let frames: Vec<&[u8]> = DSH_0_2_2_RC_1.split_inclusive(|b| *b == b'\n').collect();
    let has = |l: &[u8], needle: &[u8]| l.windows(needle.len()).any(|w| w == needle);
    let bare: Vec<u8> = frames
        .iter()
        .filter(|l| !has(l, b"\"turn/"))
        .flat_map(|l| l.iter().copied())
        .collect();
    let s = capture::dsh(&r, 0, &bare, true);
    assert_eq!(s.events.len(), 10);
    assert_eq!(s.coverage.messages, interrupted);
    // A malformed frame after the first call, before its reply.
    let call = frames
        .iter()
        .position(|l| has(l, b"\"tool/call\""))
        .unwrap();
    let mut broken = frames[..=call].concat();
    broken.extend_from_slice(b"{not json\n");
    broken.extend(frames[call + 1..].concat());
    let s = capture::dsh(&r, 0, &broken, true);
    assert_eq!(
        sig(&s),
        vec![Sig::M, Sig::C(0, Tool::SwarmailGetLatestEmail)]
    );
    assert_eq!(
        s.coverage.messages,
        Component::Partial(Reason::FormatUnknown)
    );
    assert_eq!(
        s.coverage.results,
        Component::Unavailable(Reason::CoverageUnknown)
    );
}

/// What the dsh parser ignores and refuses, on inert records: reasoning
/// text, stream chunks and a mirrored `tool-call` block yield no message
/// and no second call; a non-MCP tool's call is the CLI's own and its reply
/// dropped; an unknown block or role, or a reply without a boolean
/// `isError` or a call id, is an unknown lifecycle; the string argument is
/// never decoded, even when it holds JSON naming a fixture fact.
#[test]
fn the_dsh_parser_ignores_mirrors_and_refuses_what_it_cannot_read() {
    let r = full(1, crate::toolvalues::Registry::new());
    let am = |content: serde_json::Value| {
        json!({"type":"assistant/message","data":{"message":{"role":"assistant","content":content},
            "stream":[{"type":"text-chunks","texts":["eval-89abcdef-ada"]}]}})
    };
    let args = "{\"inbox\":\"eval-89abcdef-ada\"}";
    let stream = lines(&[
        json!({"type":"turn/start","data":{"turn":0}}),
        am(json!([
            {"type":"reasoning","text":"eval-89abcdef-ada"},
            {"type":"text","text":"Checking."},
            {"type":"tool-call","id":"c1","name":"mcp__swarmail__swarmail_search_emails","arguments":args}])),
        json!({"type":"tool/call","data":{"callId":"c1","name":"mcp__swarmail__swarmail_search_emails","arguments":args}}),
        json!({"type":"tool/call","data":{"callId":"b1","name":"bash","arguments":"ls"}}),
        json!({"type":"tool/result","data":{"message":{"toolCallId":"b1","isError":false,"content":[{"type":"text","text":"x"}]}}}),
        json!({"type":"tool/result","data":{"message":{"toolCallId":"c1","isError":false,"content":[{"type":"text","text":"[]"}]}}}),
        json!({"type":"turn/end","data":{"turn":0}}),
    ]);
    let s = capture::dsh(&r, 0, &stream, true);
    assert_eq!(
        sig(&s),
        vec![
            Sig::M,
            Sig::C(0, Tool::SwarmailSearchEmails),
            Sig::R(0, Outcome::Empty)
        ]
    );
    assert_eq!(
        s.events[0],
        Event::Message {
            seq: 0,
            group: 1,
            parts: vec![omitted(Omission::Prose)]
        }
    );
    let Event::Call { arguments, .. } = &s.events[1] else {
        panic!()
    };
    assert_eq!(arguments, &vec![untrusted(Omission::Structured)]);
    assert_eq!(s.coverage.calls, Component::Partial(Reason::Builtin));
    assert_eq!(s.coverage.results, Component::Observed);
    for record in [
        am(json!([{"type":"image"}])),
        json!({"type":"assistant/message","data":{"message":{"role":"user","content":[]}}}),
        json!({"type":"tool/result","data":{"message":{"toolCallId":"c1","content":[]}}}),
        json!({"type":"tool/result","data":{"message":{"toolCallId":"c1","isError":"no","content":[]}}}),
        json!({"type":"tool/result","data":{"message":{"isError":false,"content":[]}}}),
    ] {
        assert!(
            dsh_session(&record).contains(&SourceEvent::Unknown),
            "{record}"
        );
    }
    // A call without an id is the CLI's own; other records carry nothing,
    // the pre-v4 `message` record included.
    assert_eq!(
        dsh_session(&json!({"type":"tool/call","data":{"name":"mcp__swarmail__x"}})),
        vec![SourceEvent::Builtin { id: None }]
    );
    for ignored in [
        "session",
        "user/message",
        "system/message",
        "step/end",
        "message",
    ] {
        assert_eq!(dsh_session(&json!({ "type": ignored })), Vec::new());
    }
    assert_eq!(
        parser("dsh")(&json!({"type":"turn/end"})),
        vec![SourceEvent::TurnEnd]
    );
    assert_eq!(
        parser("claude")(&json!({"type":"result"})),
        vec![SourceEvent::End]
    );
    assert_eq!(
        parser("codex")(&json!({"type":"turn.completed"})),
        vec![SourceEvent::End]
    );
    // An empty file establishes nothing.
    let s = capture::dsh(&r, 0, b"", true);
    assert_eq!(s.coverage, Coverage::unavailable(Reason::CoverageUnknown));
}

/// The runner's reader keeps at most the input cap plus one byte and stops
/// keeping one past the frame cap; the projector then names the limit. A
/// stream not seen to its end is interrupted.
#[test]
fn the_bounded_reader_keeps_within_the_caps_and_names_the_first_limit() {
    let r = full(1, crate::toolvalues::Registry::new());
    let rec = json!({"type":"assistant","message":{"content":[{"type":"text","text":"eval-89abcdef-ada"}]}});
    let mut reader = capture::Reader::default();
    reader.feed(&lines(std::slice::from_ref(&rec)));
    reader.feed(&vec![b'x'; FRAME_LIMIT + 10]);
    reader.feed(b"\n");
    reader.feed(&lines(std::slice::from_ref(&rec)));
    reader.eof = true;
    assert_eq!(
        reader.kept().len(),
        lines(std::slice::from_ref(&rec)).len() + FRAME_LIMIT + 1
    );
    let s = capture::direct(&r, 0, "claude", &reader);
    assert_eq!(s.truncation, Truncation::FrameCap);
    assert_eq!(s.events.len(), 1);
    assert_eq!(s.coverage.messages, Component::Partial(Reason::Truncated));
    // The input cap: newline-terminated frames past 4 MiB.
    let mut big = capture::Reader::default();
    big.feed(&lines(std::slice::from_ref(&rec)));
    let frame = lines(&[json!({"type":"noise","pad":"y".repeat(60_000)})]);
    while big.kept().len() < capture::KEEP_LIMIT {
        big.feed(&frame);
    }
    big.feed(&frame);
    assert_eq!(big.kept().len(), capture::KEEP_LIMIT);
    big.eof = true;
    assert_eq!(
        capture::direct(&r, 0, "claude", &big).truncation,
        Truncation::InputCap
    );
    // Behind the runner's 33-byte nonce line the cap is the same: the
    // header is kept past it, so what follows still reaches one byte over.
    let mut tapped = capture::Reader::tapped(33);
    tapped.feed(&[b'n'; 32]);
    tapped.feed(b"\n");
    tapped.feed(&lines(std::slice::from_ref(&rec)));
    while tapped.kept().len() < capture::KEEP_LIMIT + 33 {
        tapped.feed(&frame);
    }
    tapped.feed(&frame);
    assert_eq!(tapped.kept().len(), capture::KEEP_LIMIT + 33);
    let s = capture::direct_bytes(&r, 0, "claude", &tapped.kept()[33..], true);
    assert_eq!(s.truncation, Truncation::InputCap);
    // A stream that reached its terminal record but not EOF is cut.
    let mut open = capture::Reader::default();
    open.feed(&lines(&[rec.clone(), json!({"type":"result"})]));
    let s = capture::direct(&r, 0, "claude", &open);
    assert_eq!(s.coverage.messages, Component::Partial(Reason::Interrupted));
    open.eof = true;
    assert_eq!(
        capture::direct(&r, 0, "claude", &open).coverage,
        Coverage::observed()
    );
    // A Codex stream through the same reader.
    let mut codex = capture::Reader::default();
    codex.feed(&lines(&[
        json!({"type":"item.completed","item":{"id":"i0","type":"agent_message","text":"eval-89abcdef-ada"}}),
        json!({"type":"turn.completed"}),
    ]));
    codex.eof = true;
    let s = capture::direct(&r, 0, "codex", &codex);
    assert_eq!(s.events.len(), 1);
    assert!(!format!("{s:?}").contains("eval-89abcdef-ada"));
}

/// The dsh v4 session locator: exactly
/// `sessions/<cwd slug>/session-<id>/session.v4.jsonl`, one directory per
/// variable level, opened without following a link. Nothing written is no
/// evidence; a link, a special file, a second entry, a misplaced or
/// misnamed entry refuses, within the input cap; a repeated producer id in
/// another attempt's private `HOME` reads that attempt's file alone.
#[test]
fn the_dsh_locator_reads_only_the_one_v4_session_file() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::path::Path;
    let fresh = || {
        let d = crate::runner::private_tempdir("dsh-locator-").unwrap();
        let home = std::fs::canonicalize(d.path()).unwrap();
        (d, home)
    };
    const SLUG: &str = "--home-u-work--";
    const DIR: &str = "session-0123abcd-ef_9";
    let leaf = |home: &Path| {
        home.join("sessions")
            .join(SLUG)
            .join(DIR)
            .join(capture::DSH_LEAF)
    };
    let tree = |home: &Path, bytes: &[u8]| {
        std::fs::create_dir_all(leaf(home).parent().unwrap()).unwrap();
        std::fs::write(leaf(home), bytes).unwrap();
    };
    let refused = Err("session_locator_refused");

    let (_d, home) = fresh();
    assert_eq!(capture::dsh_file(&home), Ok(None), "no sessions root");
    std::fs::create_dir(home.join("sessions")).unwrap();
    assert_eq!(capture::dsh_file(&home), Ok(None), "an empty root");
    std::fs::create_dir(home.join("sessions").join(SLUG)).unwrap();
    assert_eq!(capture::dsh_file(&home), Ok(None), "an empty slug");
    std::fs::create_dir(home.join("sessions").join(SLUG).join(DIR)).unwrap();
    assert_eq!(capture::dsh_file(&home), Ok(None), "an absent leaf");
    tree(&home, DSH_0_2_2_RC_1);
    assert_eq!(capture::dsh_file(&home), Ok(Some(DSH_0_2_2_RC_1.to_vec())));
    // Other files beside the leaf are neither read nor refused.
    std::fs::write(leaf(&home).with_file_name("blobs"), b"x").unwrap();
    assert_eq!(capture::dsh_file(&home), Ok(Some(DSH_0_2_2_RC_1.to_vec())));
    // A competing session directory, then a competing cwd slug.
    std::fs::create_dir(home.join("sessions").join(SLUG).join("session-other")).unwrap();
    assert_eq!(capture::dsh_file(&home), Err("session_locator_ambiguous"));
    let (_d, home) = fresh();
    tree(&home, b"{}\n");
    std::fs::create_dir(home.join("sessions/--elsewhere--")).unwrap();
    assert_eq!(capture::dsh_file(&home), Err("session_locator_ambiguous"));

    // Wrong depth: a file where a directory belongs, at either level (the
    // second is the old pi-ai layout); a misnamed session directory; a
    // directory where the leaf belongs.
    let (_d, home) = fresh();
    std::fs::create_dir(home.join("sessions")).unwrap();
    std::fs::write(home.join("sessions/s.jsonl"), b"{}\n").unwrap();
    assert_eq!(capture::dsh_file(&home), refused);
    let (_d, home) = fresh();
    std::fs::create_dir_all(home.join("sessions").join(SLUG)).unwrap();
    std::fs::write(home.join("sessions").join(SLUG).join("s.jsonl"), b"{}\n").unwrap();
    assert_eq!(capture::dsh_file(&home), refused);
    let long = format!("session-{}", "a".repeat(129));
    for name in ["other", "session-", "session-a.b", long.as_str()] {
        let (_d, home) = fresh();
        std::fs::create_dir_all(home.join("sessions").join(SLUG).join(name)).unwrap();
        assert_eq!(capture::dsh_file(&home), refused, "{name}");
    }
    let (_d, home) = fresh();
    std::fs::create_dir_all(leaf(&home)).unwrap();
    assert_eq!(capture::dsh_file(&home), refused);

    // Substituted links: the root, the slug, the session directory, the leaf.
    let outside = |home: &Path| {
        let o = home.join("outside");
        std::fs::create_dir_all(o.join(SLUG).join(DIR)).unwrap();
        std::fs::write(o.join(SLUG).join(DIR).join(capture::DSH_LEAF), b"secret").unwrap();
        o
    };
    let (_d, home) = fresh();
    let o = outside(&home);
    symlink(&o, home.join("sessions")).unwrap();
    assert_eq!(capture::dsh_file(&home), refused);
    let (_d, home) = fresh();
    let o = outside(&home);
    std::fs::create_dir(home.join("sessions")).unwrap();
    symlink(o.join(SLUG), home.join("sessions").join(SLUG)).unwrap();
    assert_eq!(capture::dsh_file(&home), refused);
    let (_d, home) = fresh();
    let o = outside(&home);
    std::fs::create_dir_all(home.join("sessions").join(SLUG)).unwrap();
    symlink(
        o.join(SLUG).join(DIR),
        home.join("sessions").join(SLUG).join(DIR),
    )
    .unwrap();
    assert_eq!(capture::dsh_file(&home), refused);
    let (_d, home) = fresh();
    let o = outside(&home);
    std::fs::create_dir_all(leaf(&home).parent().unwrap()).unwrap();
    symlink(o.join(SLUG).join(DIR).join(capture::DSH_LEAF), leaf(&home)).unwrap();
    assert_eq!(capture::dsh_file(&home), refused);

    // A FIFO leaf refuses at once: the open never waits for a writer.
    let (_d, home) = fresh();
    std::fs::create_dir_all(leaf(&home).parent().unwrap()).unwrap();
    let fifo = std::ffi::CString::new(leaf(&home).to_str().unwrap()).unwrap();
    assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) }, 0);
    let started = std::time::Instant::now();
    assert_eq!(capture::dsh_file(&home), refused);
    assert!(started.elapsed() < std::time::Duration::from_secs(5));

    // A group-writable HOME is not this attempt's private scratch.
    let (_d, home) = fresh();
    tree(&home, b"{}\n");
    std::fs::set_permissions(&home, std::fs::Permissions::from_mode(0o770)).unwrap();
    assert_eq!(capture::dsh_file(&home), refused);

    // Reading stops one past the input cap; the projector names the cap.
    let (_d, home) = fresh();
    tree(&home, &vec![b'\n'; capture::KEEP_LIMIT + 100]);
    let kept = capture::dsh_file(&home).unwrap().unwrap();
    assert_eq!(kept.len(), capture::KEEP_LIMIT);
    let r = full(1, crate::toolvalues::Registry::new());
    assert_eq!(
        capture::dsh(&r, 0, &kept, true).truncation,
        Truncation::InputCap
    );

    // The same producer id in two attempts: each private HOME yields its own.
    let (_a, first) = fresh();
    let (_b, second) = fresh();
    tree(&first, b"first\n");
    tree(&second, b"second\n");
    assert_eq!(capture::dsh_file(&first), Ok(Some(b"first\n".to_vec())));
    assert_eq!(capture::dsh_file(&second), Ok(Some(b"second\n".to_vec())));
}

/// The shipped decision admits the three direct routes and the three listed
/// nested pairs (0145, listed 2026-12-07); only lifecycle evidence decides
/// which sessions a captured projection may stand for, and an exited
/// session with no capture keeps a finite typed absence: `coverage_unknown`
/// on a direct route, `source_unsupported` on a nested one (the runner's
/// own handoff projection names an admitted nested absence, see
/// `the_runner_projects_a_handoff_through_the_confined_read`).
#[test]
fn the_direct_routes_and_the_listed_nested_pairs_are_admitted() {
    use crate::provenance::WrapperProfile as W;
    // The harness admission is unset here: this is the shipped decision.
    assert_eq!(std::env::var(HARNESS_ADMISSION_ENV).ok(), None);
    let mut routes = std::collections::BTreeSet::new();
    for (p, direct) in [
        (W::Claude2_1_329, true),
        (W::Codex0_172_0, true),
        (W::Dsh0_2_2Rc1, true),
        (W::Claude2_1_329ViaBrokkr, false),
        (W::Codex0_172_0ViaBrokkr, false),
        (W::Dsh0_2_2Rc1ViaBrokkr, false),
    ] {
        let mut row = wrapper_row(p, "signup");
        let (source, route) = source_of(&row);
        routes.insert(format!("{source:?}/{route:?}"));
        assert_eq!(live_proved(p), direct, "{p:?}");
        assert!(admitted(&row), "{p:?}");
        row.agent_exits = vec![exit(Some(0))];
        let captured = vec![Some(capture::absent(0, Reason::FormatUnknown))];
        assert_eq!(observed(&row, &captured, false), unobserved(&row));
        // Admitted, the captured session stands with its own reason.
        let t = observed(&row, &captured, admitted(&row));
        assert_eq!(
            t.sessions[0].coverage,
            Coverage::unavailable(Reason::FormatUnknown),
            "{p:?}"
        );
        // No capture after an observed exit: a finite per-attempt absence.
        let absent_reason = match direct {
            true => Reason::CoverageUnknown,
            false => Reason::SourceUnsupported,
        };
        let none = observed(&row, &[None], admitted(&row));
        assert_eq!(
            none.sessions[0].coverage,
            Coverage::unavailable(absent_reason)
        );
        assert!(none.sessions[0].events.is_empty());
        assert!(verify(&encode(&none).unwrap(), &row, &[]).is_ok());
    }
    assert_eq!(routes.len(), 6, "{routes:?}");
    // A superseded or retired via-brokkr profile is no listed pair: never
    // admitted, its captured session never stands.
    for p in [
        W::Claude2_1_310ViaBrokkr,
        W::Codex0_164_0ViaBrokkr,
        W::Dsh0_1_5Rc1ViaBrokkr,
        W::Codex0_166_0ViaBrokkr,
    ] {
        let mut row = wrapper_row(p, "signup");
        assert_eq!(source_of(&row).1, Route::ViaBrokkr);
        assert!(!admitted(&row), "{p:?}");
        row.agent_exits = vec![exit(Some(0))];
        let captured = vec![Some(capture::absent(0, Reason::FormatUnknown))];
        assert_eq!(
            observed(&row, &captured, admitted(&row)).sessions[0].coverage,
            Coverage::unavailable(Reason::SourceUnsupported),
            "{p:?}"
        );
    }
    // The proof is by exact pin: another producer of a proved family and
    // route (the retired codex-cli 0.166.0, a superseded Claude) is not
    // admitted and records its outstanding proof.
    for p in [W::Codex0_166_0, W::Claude2_1_310, W::Dsh0_1_5Rc1] {
        let mut row = wrapper_row(p, "signup");
        assert_eq!(source_of(&row).1, Route::Direct);
        assert!(!live_proved(p) && !admitted(&row), "{p:?}");
        row.agent_exits = vec![exit(Some(0))];
        assert_eq!(
            observed(&row, &[None], admitted(&row)).sessions[0].coverage,
            Coverage::unavailable(Reason::LiveContractUnproved)
        );
    }
    // A slot with no launch evidence stays not_started, a launch with no
    // exit interrupted, even admitted; a mismatched ordinal is ignored.
    let mut row = wrapper_row(W::Claude2_1_329, "inbox-isolation");
    row.agent_exits = vec![exit(Some(0)), exit(None)];
    let captured = vec![
        Some(capture::absent(1, Reason::FormatUnknown)),
        None,
        Some(capture::absent(2, Reason::FormatUnknown)),
    ];
    let t = observed(&row, &captured, true);
    assert_eq!(
        t.sessions
            .iter()
            .map(|s| s.coverage.messages)
            .collect::<Vec<_>>(),
        vec![
            Component::Unavailable(Reason::CoverageUnknown),
            Component::Unavailable(Reason::Interrupted),
            Component::Unavailable(Reason::NotStarted),
        ]
    );
}
