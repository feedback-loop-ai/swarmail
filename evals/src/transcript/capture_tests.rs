//! The capture decision 0143 permits (accepted 2026-12-02), proved offline:
//! the dsh session parser, the nested checkpoint tap, the wrapper-local
//! roster and the runner's reconciliation, the bounded reader, the nested
//! projection's framing, the dsh session locator and the shipped
//! availability decision.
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

/// The documented dsh session shape: assistant text and MCP `toolCall`
/// blocks, `toolResult` messages; thinking and the header carry nothing,
/// and an unknown role or block is an unknown lifecycle.
#[test]
fn dsh_session_records_project_in_order_and_complete_only_on_an_observed_exit() {
    let r = full(1, crate::toolvalues::Registry::new());
    let stream = lines(&[
        json!({"type":"session","version":3,"id":"s","cwd":"/home/u/work"}),
        json!({"type":"message","message":{"role":"user","content":"do it"}}),
        json!({"type":"message","message":{"role":"assistant","content":[
            {"type":"thinking","thinking":"private"},
            {"type":"text","text":"Checking eval-89abcdef-ada."},
            {"type":"toolCall","id":"c1","name":"mcp__swarmail__swarmail_search_emails","arguments":{"inbox":"eval-89abcdef-ada"}},
            {"type":"toolCall","id":"c2","name":"bash","arguments":{"cmd":"ls"}}]}}),
        json!({"type":"message","message":{"role":"toolResult","toolCallId":"c2","content":[{"type":"text","text":"x"}],"isError":false}}),
        json!({"type":"message","message":{"role":"toolResult","toolCallId":"c1","content":[{"type":"text","text":"[]"}],"isError":false}}),
    ]);
    let s = capture::dsh(&r, 0, &stream, true);
    assert_eq!(s.events.len(), 3, "{s:?}");
    assert!(
        matches!(&s.events[0], Event::Message { parts, .. } if parts.contains(&Part::Inbox { agent: 0 }))
    );
    assert!(matches!(
        &s.events[1],
        Event::Call {
            tool: Tool::SwarmailSearchEmails,
            call: 0,
            ..
        }
    ));
    assert!(matches!(
        &s.events[2],
        Event::Result {
            call: 0,
            outcome: Outcome::Empty,
            ..
        }
    ));
    assert_eq!(s.coverage.messages, Component::Observed);
    assert_eq!(s.coverage.calls, Component::Partial(Reason::Builtin));
    assert_eq!(s.coverage.results, Component::Observed);
    // Without an observed exit the same file is an interrupted prefix.
    let s = capture::dsh(&r, 0, &stream, false);
    assert_eq!(s.events.len(), 3);
    assert_eq!(s.coverage.messages, Component::Partial(Reason::Interrupted));
    // An unknown role and an unknown block are unknown lifecycles; an
    // empty file establishes nothing.
    let odd = lines(&[
        json!({"type":"message","message":{"role":"system","content":[]}}),
        json!({"type":"message","message":{"role":"assistant","content":[{"type":"image"}]}}),
    ]);
    let s = capture::dsh(&r, 0, &odd, true);
    assert_eq!(
        s.coverage.calls,
        Component::Partial(Reason::UnknownLifecycle)
    );
    let s = capture::dsh(&r, 0, b"", true);
    assert_eq!(s.coverage, Coverage::unavailable(Reason::CoverageUnknown));
    // A tool-call block without an id is the CLI's own.
    assert_eq!(
        dsh_session(
            &json!({"type":"message","message":{"role":"assistant","content":[{"type":"toolCall","name":"mcp__swarmail__x"}]}})
        ),
        vec![SourceEvent::Assistant, SourceEvent::Builtin { id: None }]
    );
    assert_eq!(parser("dsh")(&json!({"type":"x"})), Vec::new());
    assert_eq!(
        parser("claude")(&json!({"type":"result"})),
        vec![SourceEvent::End]
    );
    assert_eq!(
        parser("codex")(&json!({"type":"turn.completed"})),
        vec![SourceEvent::End]
    );
}

/// The nested tap reads only `data.event` objects with the family's own
/// parser; usage checkpoints carry nothing, and only the exchange's
/// terminal result completes the session. The runner reconciles what the
/// wrapper projected against the full roster and its registry.
#[test]
fn nested_checkpoints_project_with_the_local_roster_and_reconcile_at_the_runner() {
    let local = Roster::local(agent(1), 3, APP.into(), MCP.into()).unwrap();
    assert_eq!(local.local, Some(1));
    let cp = |v: serde_json::Value| v.as_object().unwrap().clone();
    let checkpoints = vec![
        cp(json!({"step":"harness-started"})),
        cp(json!({"step":"seat-turn","input_tokens":3})),
        cp(
            json!({"step":"x","event":{"type":"assistant","message":{"content":[
            {"type":"text","text":"Me: eval-89abcdef-grace, not eval-89abcdef-ada or eval-00000000-barbara or zed@example.test"},
            {"type":"tool_use","id":"t1","name":"mcp__swarmail__swarmail_search_emails","input":{"inbox":"eval-89abcdef-ada","to":"grace.1a2b3@example.test","from":"ada.1a2b3@example.test"}}]}}}),
        ),
        cp(
            json!({"step":"x","event":{"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"t1","content":"[]"}]}}}),
        ),
        cp(json!({"step":"x","event":"not an object"})),
    ];
    let s = capture::nested(&local, "claude", &checkpoints, true);
    assert_eq!(s.session, 1);
    assert_eq!(s.coverage, Coverage::observed());
    let Event::Message { parts, .. } = &s.events[0] else {
        panic!("{s:?}")
    };
    // Every assigned inbox shares the trial's shape and resolves; another
    // inbox-shaped value is unassigned; an address not its own is withheld.
    assert_eq!(
        parts
            .iter()
            .filter(|p| !matches!(p, Part::Omitted { .. }))
            .collect::<Vec<_>>(),
        vec![
            &Part::Inbox { agent: 1 },
            &Part::Inbox { agent: 0 },
            &Part::UnassignedInbox
        ]
    );
    let Event::Call { arguments, .. } = &s.events[1] else {
        panic!("{s:?}")
    };
    let dynamic = Value::Fact {
        fact: omitted(Omission::DynamicValue),
    };
    let arg = |args: &[Argument], key: Key| args.iter().find(|a| a.key == key).unwrap().value;
    assert_eq!(
        arg(arguments, Key::Inbox),
        Value::Fact {
            fact: Part::Inbox { agent: 0 }
        }
    );
    assert_eq!(
        arg(arguments, Key::To),
        Value::Fact {
            fact: Part::Identity { agent: 1 }
        }
    );
    assert_eq!(
        arg(arguments, Key::From),
        dynamic,
        "a sibling's identity is unknown"
    );
    // A one-agent task has no sibling: another name is unassigned.
    let alone = Roster::local(agent(0), 1, APP.into(), MCP.into()).unwrap();
    assert_eq!(
        alone.fact("eval-89abcdef-grace"),
        Some(Part::UnassignedInbox)
    );
    assert_eq!(
        alone.fact("eval-89abcdef-ada"),
        Some(Part::Inbox { agent: 0 })
    );
    assert_eq!(alone.fact("zed@example.test"), None);
    // No terminal result: interrupted.
    let cut = capture::nested(&local, "claude", &checkpoints, false);
    assert_eq!(
        cut.coverage.messages,
        Component::Partial(Reason::Interrupted)
    );
    // Usage-only exchanges establish nothing.
    let bare = capture::nested(&local, "codex", &checkpoints[..2], true);
    assert_eq!(
        bare.coverage,
        Coverage::unavailable(Reason::CoverageUnknown)
    );
    assert_eq!(nested_checkpoint("dsh", &checkpoints[1]), Vec::new());
    let dsh = cp(json!({"event":{"type":"message","message":{"role":"assistant","content":[]}}}));
    assert_eq!(nested_checkpoint("dsh", &dsh), vec![SourceEvent::Assistant]);
    // The session input cap applies to what the tap reads.
    let pad = cp(json!({"pad": "z".repeat(60_000)}));
    let flood = vec![pad; INPUT_LIMIT / 60_000 + 2];
    // Cut before anything was established: every component names the
    // limit, and the record still verifies.
    let first = capture::nested(&local, "claude", &flood, true);
    assert_eq!(first.truncation, Truncation::InputCap);
    assert_eq!(first.coverage, Coverage::unavailable(Reason::Truncated));
    assert_eq!(session(&first, 1, 3), Ok(()));
    let mut flood = flood;
    flood.insert(0, checkpoints[2].clone());
    let capped = capture::nested(&local, "claude", &flood, true);
    assert_eq!(capped.truncation, Truncation::InputCap);

    // Reconciled against the full three-agent roster at index 1.
    let three = full(3, crate::toolvalues::Registry::new());
    assert_eq!(reconcile(s.clone(), 1, &three).unwrap(), s);
    assert_eq!(
        reconcile(s.clone(), 0, &three).unwrap_err(),
        "session_ordinal"
    );
    // A role the registry withholds becomes an omission.
    let mut reg = crate::toolvalues::Registry::new();
    reg.register(&agent(1).identity);
    let withheld = reconcile(s.clone(), 1, &full(3, reg)).unwrap();
    let Event::Call { arguments, .. } = &withheld.events[1] else {
        panic!()
    };
    assert_eq!(arg(arguments, Key::To), dynamic);
    assert_eq!(
        arg(arguments, Key::Inbox),
        Value::Fact {
            fact: Part::Inbox { agent: 0 }
        }
    );
    let mut poisoned = crate::toolvalues::Registry::new();
    poisoned.poison();
    let all = reconcile(s.clone(), 1, &full(3, poisoned)).unwrap();
    let Event::Message { parts, .. } = &all.events[0] else {
        panic!()
    };
    assert!(parts.iter().all(|p| matches!(p, Part::Omitted { .. })));
    // A wrapper that names another agent, or an unassigned fact, refuses.
    for (bad, why) in [
        (Part::Inbox { agent: 3 }, "foreign_reference"),
        (Part::Identity { agent: 0 }, "foreign_reference"),
        (Part::Identity { agent: 2 }, "foreign_reference"),
        (Part::UnassignedIdentity, "unresolved_reference"),
    ] {
        let mut forged = s.clone();
        forged.events[0] = Event::Message {
            seq: 0,
            group: 0,
            parts: vec![bad],
        };
        assert_eq!(reconcile(forged, 1, &three).unwrap_err(), why);
    }
    let mut forged = s.clone();
    forged.events[2] = Event::Result {
        seq: 2,
        group: 3,
        call: 0,
        outcome: Outcome::Ok,
        parts: vec![
            Part::AppUrl,
            Part::McpUrl,
            Part::Inbox { agent: 2 },
            Part::UnassignedInbox,
        ],
    };
    assert!(reconcile(forged, 1, &three).is_ok());
    // A local roster needs an assigned inbox shape within the task's count.
    let mut stray = agent(0);
    stray.inbox = "someone".into();
    assert!(Roster::local(stray, 1, APP.into(), MCP.into()).is_err());
    assert!(Roster::local(agent(2), 2, APP.into(), MCP.into()).is_err());
    assert!(Roster::local(agent(0), 4, APP.into(), MCP.into()).is_err());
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

/// What a nested wrapper hands back: exactly one canonical session line,
/// read only after EOF; anything else is refused by a finite label.
#[test]
fn a_nested_projection_crosses_as_one_canonical_line_or_is_refused() {
    let three = full(3, crate::toolvalues::Registry::new());
    let local = Roster::local(agent(0), 3, APP.into(), MCP.into()).unwrap();
    let cp = json!({"event":{"type":"assistant","message":{"content":[{"type":"text","text":"eval-89abcdef-ada"}]}}});
    let s = capture::nested(&local, "claude", &[cp.as_object().unwrap().clone()], true);
    let line = capture::nested_line(&s).unwrap();
    let read = |bytes: &[u8], eof: bool, index: usize| {
        let mut r = capture::Reader::default();
        r.feed(bytes);
        r.eof = eof;
        capture::from_wrapper(&three, index, &r)
    };
    assert_eq!(read(&line, true, 0).unwrap(), s);
    assert_eq!(read(&line, false, 0).unwrap_err(), "projection_framing");
    let cut = &line[..line.len() - 1];
    assert_eq!(read(cut, true, 0).unwrap_err(), "projection_framing");
    let twice = [line.clone(), line.clone()].concat();
    assert_eq!(read(&twice, true, 0).unwrap_err(), "projection_framing");
    assert_eq!(
        read(b"{not json}\n", true, 0).unwrap_err(),
        "projection_invalid"
    );
    let text = String::from_utf8(line.clone()).unwrap();
    for bad in [
        text.replacen('{', "{ ", 1),
        text.replacen("{\"session\":0", "{\"session\":0,\"session\":0", 1),
        text.replacen("{\"session\":0", "{\"raw\":\"x\",\"session\":0", 1),
        format!("{}{}\n", "[".repeat(40), "]".repeat(40)),
    ] {
        assert_eq!(
            read(bad.as_bytes(), true, 0).unwrap_err(),
            "projection_invalid",
            "{bad}"
        );
    }
    // A projection line longer than a source frame still crosses whole on
    // the projection reader, never on a source reader.
    let mut long = s.clone();
    long.events = (0..EVENT_LIMIT as u32)
        .map(|seq| Event::Message {
            seq,
            group: seq,
            parts: vec![Part::Inbox { agent: 0 }],
        })
        .collect();
    let long_line = capture::nested_line(&long).unwrap();
    assert!(long_line.len() > FRAME_LIMIT);
    let mut r = capture::Reader::projection();
    r.feed(&long_line);
    r.eof = true;
    assert_eq!(capture::from_wrapper(&three, 0, &r).unwrap(), long);
    let mut r = capture::Reader::default();
    r.feed(&long_line);
    r.eof = true;
    assert_eq!(
        capture::from_wrapper(&three, 0, &r).unwrap_err(),
        "projection_framing"
    );
    // Reconciliation runs on what parses: another agent's projection.
    assert_eq!(read(&line, true, 1).unwrap_err(), "session_ordinal");
    // A projection over the budget is never dropped whole (AC5): the line
    // carries its ordered prefix within the budget, named `trial_budget`,
    // and the runner reads it back as exactly that prefix.
    let mut huge = s.clone();
    huge.events = (0..EVENT_LIMIT as u32)
        .map(|seq| Event::Message {
            seq,
            group: seq,
            parts: vec![Part::Inbox { agent: 0 }; 20],
        })
        .collect();
    assert!(serde_json::to_vec(&huge).unwrap().len() > TRIAL_LIMIT);
    let line = capture::nested_line(&huge).unwrap();
    assert!(line.len() <= TRIAL_LIMIT);
    let mut r = capture::Reader::projection();
    r.feed(&line);
    r.eof = true;
    let back = capture::from_wrapper(&three, 0, &r).unwrap();
    assert_eq!(back.truncation, Truncation::TrialBudget);
    assert_eq!(
        back.coverage.messages,
        Component::Partial(Reason::Truncated)
    );
    assert!(!back.events.is_empty() && back.events.len() < huge.events.len());
    assert_eq!(back.events[..], huge.events[..back.events.len()]);
    // The next event would not have fitted: the prefix is the longest.
    let mut one_more = back.clone();
    one_more.events.push(huge.events[back.events.len()].clone());
    assert!(serde_json::to_vec(&one_more).unwrap().len() + 1 > TRIAL_LIMIT - 1);
    // A session that fits is written unchanged.
    assert_eq!(fit_session(s.clone(), TRIAL_LIMIT - 1), s);
    // A first event alone over the budget leaves an empty, named prefix.
    let tiny = fit_session(huge.clone(), 64);
    assert!(tiny.events.is_empty());
    assert_eq!(tiny.truncation, Truncation::TrialBudget);
}

/// The dsh session file: one attributable regular file under `sessions/`,
/// at most one directory down; a link, a special file, a second or deeper
/// entry refuses; no file is no evidence.
#[test]
fn the_dsh_locator_admits_one_regular_file_and_refuses_everything_else() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let fresh = || {
        let d = crate::runner::private_tempdir("dsh-locator-").unwrap();
        let home = std::fs::canonicalize(d.path()).unwrap();
        (d, home)
    };
    let (_d, home) = fresh();
    assert_eq!(capture::dsh_file(&home), Ok(None), "no sessions root");
    std::fs::create_dir(home.join("sessions")).unwrap();
    assert_eq!(capture::dsh_file(&home), Ok(None), "an empty root");
    std::fs::write(home.join("sessions/a.jsonl"), b"{}\n").unwrap();
    assert_eq!(capture::dsh_file(&home), Ok(Some(b"{}\n".to_vec())));
    std::fs::write(home.join("sessions/b.jsonl"), b"{}\n").unwrap();
    assert_eq!(capture::dsh_file(&home), Err("session_locator_ambiguous"));

    let (_d2, home) = fresh();
    std::fs::create_dir_all(home.join("sessions/--work--")).unwrap();
    assert_eq!(capture::dsh_file(&home), Ok(None));
    std::fs::write(home.join("sessions/--work--/s.jsonl"), b"x").unwrap();
    assert_eq!(capture::dsh_file(&home), Ok(Some(b"x".to_vec())));
    std::fs::write(home.join("sessions/--work--/t.jsonl"), b"x").unwrap();
    assert_eq!(capture::dsh_file(&home), Err("session_locator_ambiguous"));

    let (_d3, home) = fresh();
    std::fs::create_dir_all(home.join("sessions/a/b")).unwrap();
    assert_eq!(capture::dsh_file(&home), Err("session_locator_refused"));

    let (_d4, home) = fresh();
    let outside = home.join("outside.jsonl");
    std::fs::write(&outside, b"secret").unwrap();
    std::fs::create_dir(home.join("sessions")).unwrap();
    symlink(&outside, home.join("sessions/s.jsonl")).unwrap();
    assert_eq!(capture::dsh_file(&home), Err("session_locator_refused"));

    let (_d5, home) = fresh();
    std::fs::create_dir(home.join("elsewhere")).unwrap();
    std::fs::write(home.join("elsewhere/s.jsonl"), b"secret").unwrap();
    symlink(home.join("elsewhere"), home.join("sessions")).unwrap();
    assert_eq!(capture::dsh_file(&home), Err("session_locator_refused"));

    let (_d6, home) = fresh();
    std::fs::create_dir(home.join("sessions")).unwrap();
    let fifo = std::ffi::CString::new(home.join("sessions/p").to_str().unwrap()).unwrap();
    assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) }, 0);
    assert_eq!(capture::dsh_file(&home), Err("session_locator_refused"));

    // A group-writable HOME is not this attempt's private scratch.
    let (_d7, home) = fresh();
    std::fs::create_dir(home.join("sessions")).unwrap();
    std::fs::set_permissions(&home, std::fs::Permissions::from_mode(0o770)).unwrap();
    assert_eq!(capture::dsh_file(&home), Err("session_locator_refused"));

    // Reading stops one past the input cap.
    let (_d8, home) = fresh();
    std::fs::create_dir(home.join("sessions")).unwrap();
    let big = vec![b'a'; capture::KEEP_LIMIT + 100];
    std::fs::write(home.join("sessions/big"), big).unwrap();
    let kept = capture::dsh_file(&home).unwrap().unwrap();
    assert_eq!(kept.len(), capture::KEEP_LIMIT);
}

/// The shipped decision admits no route; only lifecycle evidence decides
/// which sessions a captured projection may stand for.
#[test]
fn every_route_records_live_contract_unproved_until_its_live_proof_is_recorded() {
    use crate::provenance::WrapperProfile as W;
    let all = [
        W::Claude2_1_329,
        W::Codex0_172_0,
        W::Dsh0_2_2Rc1,
        W::Claude2_1_329ViaBrokkr,
        W::Codex0_172_0ViaBrokkr,
        W::Dsh0_2_2Rc1ViaBrokkr,
    ];
    let mut routes = std::collections::BTreeSet::new();
    for p in all {
        let mut row = wrapper_row(p, "signup");
        let (source, route) = source_of(&row);
        routes.insert(format!("{source:?}/{route:?}"));
        assert!(!live_proved(source, route), "{p:?}");
        row.agent_exits = vec![exit(Some(0))];
        let captured = vec![Some(capture::absent(0, Reason::FormatUnknown))];
        // Unadmitted: the typed absence, whatever was captured.
        let t = observed(&row, &captured, false);
        assert_eq!(t, unobserved(&row));
        assert_eq!(
            t.sessions[0].coverage,
            Coverage::unavailable(Reason::LiveContractUnproved)
        );
        // Admitted (the harness-only path): the captured session stands.
        assert_eq!(
            observed(&row, &captured, true).sessions[0].coverage,
            Coverage::unavailable(Reason::FormatUnknown)
        );
    }
    assert_eq!(routes.len(), 6, "{routes:?}");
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
            Component::Unavailable(Reason::LiveContractUnproved),
            Component::Unavailable(Reason::Interrupted),
            Component::Unavailable(Reason::NotStarted),
        ]
    );
    // The seam build reads the harness admission from the runner's own
    // environment alone; it is unset here.
    assert_eq!(std::env::var(HARNESS_ADMISSION_ENV).ok(), None);
    assert!(!admitted(SourceKind::Claude, Route::Direct));
}
