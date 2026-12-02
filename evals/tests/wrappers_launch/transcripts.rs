//! The six transcript routes through the normal retained `trial` path
//! (decision 0143, accepted 2026-12-02), offline: the real wrapper argv
//! with inert stand-in CLIs and a stand-in brokkr driver. Each route's
//! documented source projects into the retained, verified companion only
//! under the seam build's harness-only admission; the shipped decision
//! records `live_contract_unproved` for every started session. Raw source
//! bytes (ids, host paths, thinking, the canary line) never reach a
//! retained file, ordinary output or the export.
use super::*;
use swarmail_evals::{artifacts, tasks::Outcome, transcript as t};

pub(super) const ADMIT: (&str, &str) = (t::HARNESS_ADMISSION_ENV, "harness");

/// The wrong-inbox failure every route's stand-in plays, as the closed
/// projection must show it: the call names an unassigned inbox, the reply
/// is the fixture's empty one, and the next message names agent 0's inbox.
pub(super) fn assert_wrong_inbox_sequence(s: &t::Session) {
    use t::{Event, Outcome as O, Part, Tool, Value as V};
    assert_eq!(s.events.len(), 4, "{s:?}");
    assert!(
        matches!(&s.events[0], Event::Message { parts, .. } if parts.contains(&Part::UnassignedInbox))
    );
    let Event::Call {
        tool,
        arguments,
        call: 0,
        ..
    } = &s.events[1]
    else {
        panic!("{s:?}")
    };
    assert_eq!(*tool, Tool::SwarmailSearchEmails);
    assert_eq!(
        arguments[0].value,
        V::Fact {
            fact: Part::UnassignedInbox
        }
    );
    assert!(matches!(
        &s.events[2],
        Event::Result {
            call: 0,
            outcome: O::Empty,
            ..
        }
    ));
    assert!(
        matches!(&s.events[3], Event::Message { parts, .. } if parts.contains(&Part::Inbox { agent: 0 }))
    );
}

/// No raw byte of the stand-in's source in a retained file or output.
pub(super) fn assert_no_raw(leaf: &Path, outputs: &[&[u8]], extra: &[&str]) {
    let mut raw = vec![
        CANARY,
        "toolu_raw_1",
        "item_raw_1",
        "call_raw_1",
        "sess-raw-id",
        "thread-raw-id",
        "123456789012",
        "eval-",
    ];
    raw.extend_from_slice(extra);
    for entry in std::fs::read_dir(leaf).unwrap() {
        let bytes = std::fs::read(entry.unwrap().path()).unwrap();
        let text = String::from_utf8_lossy(&bytes);
        for needle in &raw {
            // The row and state legitimately carry fixture inboxes.
            if *needle == "eval-" && !text.contains("\"sessions\"") {
                continue;
            }
            assert!(!text.contains(needle), "{needle} in a retained file");
        }
    }
    for out in outputs {
        let text = String::from_utf8_lossy(out);
        for needle in [
            CANARY,
            "toolu_raw_1",
            "item_raw_1",
            "call_raw_1",
            "\"sessions\"",
        ] {
            assert!(!text.contains(needle), "{needle} in ordinary output");
        }
    }
}

pub(super) fn publish(leaf: &Path) -> std::process::Output {
    common::cli()
        .args(["publish-transcript", "--trial-dir"])
        .arg(leaf)
        .output()
        .unwrap()
}

/// Direct Claude, Codex and dsh: the runner's bounded reader on the CLI's
/// inherited stdout, and the dsh session file read after reap.
#[test]
fn direct_routes_retain_a_projection_only_under_harness_admission() {
    let _scope = common::trial_scope();
    for (family, model, profile) in [
        ("claude", "claude-opus-5-5", "claude_2_1_329"),
        ("codex", "gpt-6.1-sol", "codex_0_172_0"),
        ("dsh", "dashscope/glm-5.3", "dsh_0_2_2_rc_1"),
    ] {
        for (admitted, retained) in [(true, true), (false, true), (false, false)] {
            let c = Case::with(family, true);
            let evidence = c.root.path().join("retained");
            let mut command = common::cli();
            command
                .args(["trial", "--task", "signup", "--agent", "selected"])
                .args(["--agent-model", model, "--wrapper-profile", profile])
                .args(["--deadline-ms", "60000"]);
            if retained {
                command.arg("--artifacts-dir").arg(&evidence);
            }
            command
                .args(["--", common::exe(), &format!("agent-{family}")])
                .args(["--model", model, "--config"])
                .arg(&c.manifest);
            if admitted {
                command.env(ADMIT.0, ADMIT.1);
            }
            let out = command.output().unwrap();
            let row = common::one_row(&out);
            let err = String::from_utf8_lossy(&out.stderr).into_owned();
            assert_eq!(row.outcome, Outcome::Fail, "{family}: {err}");
            let seen: Value = serde_json::from_slice(&std::fs::read(&c.capture).unwrap()).unwrap();
            let stdout = seen["stdout"].as_str().unwrap_or_default();
            // Only a retained Claude or Codex launch gives the CLI the
            // runner's stream; dsh and every unretained launch keep the null
            // sink.
            if cfg!(target_os = "linux") {
                if retained && family != "dsh" {
                    assert!(stdout.starts_with("socket:"), "{family}: {stdout}");
                } else {
                    assert_eq!(stdout, "/dev/null", "{family}");
                }
            }
            if !retained {
                continue;
            }
            let leaf = evidence.join(&row.trial_id);
            let v = artifacts::trial(&leaf).unwrap();
            let artifacts::TranscriptEvidence::Recorded(rec) = &v.transcript else {
                panic!("{family}: a version-2 leaf")
            };
            assert_eq!((rec.source, rec.route).1, t::Route::Direct);
            let s = &rec.sessions[0];
            let work = seen["cwd"].as_str().unwrap();
            assert_no_raw(&leaf, &[&out.stdout, &out.stderr], &[work]);
            let exported = publish(&leaf);
            // Off Linux no tap is issued (the wrapper's capability check
            // needs the kernel's peer evidence): the admitted record names
            // the source unsupported, never an unproved capture.
            let unsupported = !cfg!(target_os = "linux") && family != "dsh";
            if !admitted || unsupported {
                assert_eq!(
                    s.coverage,
                    t::Coverage::unavailable(if admitted {
                        t::Reason::SourceUnsupported
                    } else {
                        t::Reason::LiveContractUnproved
                    }),
                    "{family}"
                );
                assert!(s.events.is_empty());
                assert_eq!(exported.status.code(), Some(2));
                assert!(exported.stdout.is_empty());
                continue;
            }
            assert_wrong_inbox_sequence(s);
            // The canary line after the terminal record ends the stream as
            // an unreadable frame: the proved prefix stays, its limit named.
            let tail = if family == "dsh" {
                t::Component::Observed
            } else {
                t::Component::Partial(t::Reason::FormatUnknown)
            };
            assert_eq!(s.coverage.messages, tail, "{family}");
            assert!(exported.status.success(), "{family}");
            assert_eq!(exported.stdout, std::fs::read(leaf.join(t::FILE)).unwrap());
            // Check and replay never emit the content.
            let check = common::cli()
                .args(["check", "--artifacts-dir"])
                .arg(&leaf)
                .output()
                .unwrap();
            assert!(!String::from_utf8_lossy(&check.stdout).contains("\"sessions\""));
        }
    }
}

/// The transcript switch is a runner-issued capability (accepted 0143): a
/// caller who sets it without the runner's nonce, or with a well-formed
/// nonce on any sink of its own (a file, its own pipe, a socket pair it
/// made), is refused before any private read or launch, and no CLI byte
/// reaches the caller. Only the runner's own stream pair, stamped by the
/// kernel with the wrapper's parent running this executable, opens it.
#[test]
fn a_caller_set_transcript_switch_is_refused_and_forwards_nothing() {
    for (family, model) in [
        ("claude", "claude-opus-5-5"),
        ("codex", "gpt-6.1-sol"),
        ("dsh", "dashscope/glm-5.3"),
    ] {
        for nonce in [None, Some("not-a-runner-nonce"), Some(&"A".repeat(32)[..])] {
            let c = Case::with(family, true);
            let mut command = c.command(family, model);
            command.arg("--transcript");
            if let Some(n) = nonce {
                command.env(swarmail_evals::wrappers::ENV_TRANSCRIPT_TAP, n);
            }
            let out = command.output().unwrap();
            let err = String::from_utf8_lossy(&out.stderr);
            assert_eq!(out.status.code(), Some(2), "{family}: {err}");
            assert!(
                err.contains("wrapper_transcript_unissued"),
                "{family}: {err}"
            );
            assert!(out.stdout.is_empty(), "{family}");
            assert!(!c.capture.exists(), "{family}: the CLI never ran");
        }
        // A well-formed nonce on the caller's own pipe: `output()` reads the
        // child's stdout through one. Before the review of 20390ef1 this
        // forwarded the raw stream to the caller.
        let c = Case::with(family, true);
        let out = c
            .command(family, model)
            .arg("--transcript")
            .env(
                swarmail_evals::wrappers::ENV_TRANSCRIPT_TAP,
                "0123456789abcdef0123456789abcdef",
            )
            .output()
            .unwrap();
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{family}: {err}");
        assert!(
            err.contains("wrapper_transcript_sink_invalid"),
            "{family}: {err}"
        );
        assert!(out.stdout.is_empty(), "{family}");
        assert!(!c.capture.exists(), "{family}: the CLI never ran");
        // A well-formed nonce on a stream socket pair the caller made: the
        // kernel names the caller, which is not this executable.
        let c = Case::with(family, true);
        let (mut ours, theirs) = std::os::unix::net::UnixStream::pair().unwrap();
        let out = c
            .command(family, model)
            .arg("--transcript")
            .env(
                swarmail_evals::wrappers::ENV_TRANSCRIPT_TAP,
                "0123456789abcdef0123456789abcdef",
            )
            .stdout(std::os::fd::OwnedFd::from(theirs))
            .stderr(std::process::Stdio::piped())
            .output()
            .unwrap();
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{family}: {err}");
        assert!(
            err.contains("wrapper_transcript_sink_invalid"),
            "{family}: {err}"
        );
        let mut forwarded = Vec::new();
        std::io::Read::read_to_end(&mut ours, &mut forwarded).unwrap();
        assert!(forwarded.is_empty(), "{family}");
        assert!(!c.capture.exists(), "{family}: the CLI never ran");
        // A well-formed nonce on a sink that is not a pipe: a regular file.
        let c = Case::with(family, true);
        let sink = c.root.path().join("caller-sink");
        let out = c
            .command(family, model)
            .arg("--transcript")
            .env(
                swarmail_evals::wrappers::ENV_TRANSCRIPT_TAP,
                "0123456789abcdef0123456789abcdef",
            )
            .stdout(std::fs::File::create(&sink).unwrap())
            .output()
            .unwrap();
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{family}: {err}");
        assert!(
            err.contains("wrapper_transcript_sink_invalid"),
            "{family}: {err}"
        );
        assert!(std::fs::read(&sink).unwrap().is_empty(), "{family}");
        assert!(!c.capture.exists(), "{family}: the CLI never ran");
    }
}

/// A retained trial that declares a direct Claude profile over a program
/// that is not the wrapper: the runner binds the tap to the wrapper itself
/// (this executable, run as the declared subcommand), so even under the
/// harness admission nothing of the program is retained and the session
/// keeps its unobserved record. The nonce check behind that binding is
/// proved on its own by `runner::transcript_tap_tests`.
#[test]
fn a_program_that_is_not_the_wrapper_is_never_retained() {
    let _scope = common::trial_scope();
    let root = runner::private_tempdir("transcript-unissued-").unwrap();
    let script = root.path().join("not-the-wrapper");
    private(
        &script,
        format!(
            "#!{}\nimport json, sys\nsys.stdin.read()\nfor r in [{{'type':'assistant','message':{{'content':[{{'type':'text','text':'Done.'}}]}}}}, {{'type':'result','subtype':'success'}}]:\n    print(json.dumps(r), flush=True)\n",
            standin_python()
        )
        .as_bytes(),
    );
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o700)).unwrap();
    let evidence = root.path().join("retained");
    let out = common::cli()
        .args(["trial", "--task", "signup", "--agent", "selected"])
        .args(["--agent-model", "claude-opus-5-5"])
        .args(["--wrapper-profile", "claude_2_1_329"])
        .args(["--deadline-ms", "60000", "--artifacts-dir"])
        .arg(&evidence)
        .arg("--")
        .arg(&script)
        .env(ADMIT.0, ADMIT.1)
        .output()
        .unwrap();
    let row = common::one_row(&out);
    let leaf = evidence.join(&row.trial_id);
    let v = artifacts::trial(&leaf).unwrap();
    let artifacts::TranscriptEvidence::Recorded(rec) = &v.transcript else {
        panic!("a version-2 leaf: {}", String::from_utf8_lossy(&out.stderr))
    };
    let s = &rec.sessions[0];
    assert_eq!(
        s.coverage,
        t::Coverage::unavailable(t::Reason::LiveContractUnproved),
        "{s:?}"
    );
    assert!(s.events.is_empty());
}

/// Each family's native records for the wrong-inbox failure, carried in
/// checkpoint `data.event` by the stand-in driver, between usage steps.
fn nested_events() -> Value {
    let wrong = "eval-00000000-grace";
    let claude = json!([
        {"step": "transcript", "event": {"type":"system","subtype":"init","cwd":"/home/someone/work"}},
        {"step": "seat-turn", "input_tokens": 5, "event": {"type":"assistant","message":{"content":[
            {"type":"thinking","thinking":CANARY},
            {"type":"text","text":format!("Searching {wrong}")},
            {"type":"tool_use","id":"toolu_raw_1","name":"mcp__swarmail__swarmail_search_emails","input":{"inbox":wrong,"limit":123456789012u64}}]}}},
        {"step": "x", "event": {"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"toolu_raw_1","content":"[]"}]}}},
        {"step": "x", "event": {"type":"assistant","message":{"content":[{"type":"text","text":"Mine is {MINE}."}]}}},
        {"step": "x", "event": "an opaque string is not a record"},
    ]);
    let call = json!({"id":"item_raw_1","type":"mcp_tool_call","server":"swarmail","tool":"swarmail_search_emails","arguments":{"inbox":wrong,"limit":123456789012u64}});
    let mut done = call.clone();
    done["status"] = json!("completed");
    done["result"] = json!({"content":[{"type":"text","text":"[]"}]});
    let codex = json!([
        {"step": "x", "event": {"type":"item.completed","item":{"id":"item_raw_0","type":"agent_message","text":format!("Searching {wrong}")}}},
        {"step": "x", "event": {"type":"item.started","item":call}},
        {"step": "x", "event": {"type":"item.completed","item":done}},
        {"step": "x", "event": {"type":"item.completed","item":{"id":"item_raw_2","type":"agent_message","text":"Mine is {MINE}."}}},
        {"step": "turn-completed", "input_tokens": 9},
    ]);
    let dsh = json!([
        {"step": "x", "event": {"type":"message","message":{"role":"assistant","content":[
            {"type":"text","text":format!("Searching {wrong}")},
            {"type":"toolCall","id":"call_raw_1","name":"mcp__swarmail__swarmail_search_emails","arguments":{"inbox":wrong,"limit":123456789012u64}}]}}},
        {"step": "x", "event": {"type":"message","message":{"role":"toolResult","toolCallId":"call_raw_1","content":[{"type":"text","text":"[]"}],"isError":false}}},
        {"step": "x", "event": {"type":"message","message":{"role":"assistant","content":[{"type":"text","text":"Mine is {MINE}."}]}}},
    ]);
    json!({"claude": claude, "codex": codex, "dsh": dsh})
}

/// The worker context a paid coordinator hands one nested trial of
/// `n`'s family (main.rs's `WorkerContext`), as nested.rs's claude one.
fn worker_context(
    n: &nested::Nested,
    profile: swarmail_evals::provenance::WrapperProfile,
    trial_id: &str,
    argv: &[std::ffi::OsString],
    coordinates: &swarmail_evals::provenance::MatrixCoordinates,
) -> String {
    use swarmail_evals::provenance::{CliIdentity, FixtureInputs};
    let label = format!("{}-nested", n.family);
    let seed = coordinates.cell_seed("signup", &label).unwrap();
    let fixture = FixtureInputs::resolve(Some(&seed), None).unwrap();
    let mut req = swarmail_evals::runner::TrialRequest {
        task: Some("signup".into()),
        agent: Some(label.clone()),
        argv: argv.to_vec(),
        deadline_ms: Some(60000),
        agent_model: Some(n.model.into()),
        wrapper_profile: Some(profile),
        fixture: fixture.clone(),
        ..Default::default()
    };
    req.matrix = Some(coordinates.clone());
    req.trial_id = Some(trial_id.into());
    let mut agent = swarmail_evals::runner::make_provenance(&req, None, None).agent;
    let sha = wrappers::contract_identity(&n.c.manifest, n.family, true).unwrap();
    agent.cli = Some(CliIdentity {
        profile,
        version: profile.cli_version().into(),
        sha256: sha.clone(),
    });
    let target = swarmail_evals::identity::TargetBuild::external(common::swarmail_bin().into());
    json!({
        "cell": {
            "trial_id": trial_id, "task": "signup", "agent": label,
            "fixture": fixture, "coordinates": coordinates, "deadline_ms": 60000,
        },
        "target": target.identity,
        "agent": agent,
        "paid": {"cli_sha256": sha, "valid_through": 1_900_000_000u64},
    })
    .to_string()
}

/// Nested Claude, Codex and dsh: the wrapper taps the identity-validated
/// driver exchange, projects it with its local roster and hands only the
/// closed projection back on its stdout; the runner reconciles it with the
/// full roster before retention. Usage is untouched.
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "bind ownership is read from /proc (Linux)"
)]
#[test]
fn nested_routes_hand_back_only_a_closed_projection() {
    use swarmail_evals::provenance::WrapperProfile as W;
    let _scope = common::trial_scope();
    for ((family, model), profile) in nested::CASES.into_iter().zip([
        W::Claude2_1_329ViaBrokkr,
        W::Codex0_172_0ViaBrokkr,
        W::Dsh0_2_2Rc1ViaBrokkr,
    ]) {
        for admitted in [true, false] {
            let n = nested::Nested::new(family, model);
            let _ = std::fs::remove_file(&n.mode);
            private(
                &n.mode,
                json!({"mode": "complete", "finals": [nested::smoke_final(family)], "events_by_family": nested_events()})
                    .to_string()
                    .as_bytes(),
            );
            let evidence = n.c.root.path().join("retained");
            let trial_id = format!("{:032x}", 0x391u32 + admitted as u32);
            let coordinates = swarmail_evals::provenance::MatrixCoordinates {
                matrix_id: "f".repeat(32),
                master_seed: "e".repeat(64),
                task_index: 0,
                agent_index: 0,
                repetition_index: 0,
            };
            let label = format!("{family}-nested");
            let seed = coordinates.cell_seed("signup", &label).unwrap();
            let fixture =
                swarmail_evals::provenance::FixtureInputs::resolve(Some(&seed), None).unwrap();
            let argv: Vec<std::ffi::OsString> = vec![
                common::exe().into(),
                format!("agent-{family}").into(),
                "--model".into(),
                model.into(),
                "--config".into(),
                n.c.manifest.clone().into(),
                "--via-brokkr".into(),
                n.driver.clone().into(),
            ];
            let context = worker_context(&n, profile, &trial_id, &argv, &coordinates);
            let mut command = common::cli();
            command
                .args(["trial", "--task", "signup", "--agent", &label])
                .args(["--agent-model", model])
                .args(["--wrapper-profile", profile.name()])
                .args(["--deadline-ms", "60000", "--seed", &fixture.seed])
                .args(["--fixture-time", &fixture.fixture_time])
                .args(["--worker-context", &context, "--artifacts-dir"])
                .arg(&evidence)
                .arg("--")
                .args(&argv);
            if admitted {
                command.env(ADMIT.0, ADMIT.1);
            }
            let grant = format!(
                "{}:1900000000",
                wrappers::contract_identity(&n.c.manifest, family, true).unwrap()
            );
            let out = nested::granted(&command, 1, &grant).output().unwrap();
            let row = common::one_row(&out);
            let err = String::from_utf8_lossy(&out.stderr).into_owned();
            assert_eq!(row.outcome, Outcome::Fail, "{family}: {err}");
            let leaf = evidence.join(&trial_id);
            let v = artifacts::trial(&leaf).unwrap();
            // Usage still comes from the session-final checkpoint alone.
            let usage = v.usage.as_ref().expect("the usage companion");
            assert_eq!(usage.sessions[0].disposition, "completed");
            let artifacts::TranscriptEvidence::Recorded(rec) = &v.transcript else {
                panic!("{family}: a version-2 leaf")
            };
            assert_eq!(rec.route, t::Route::ViaBrokkr);
            let s = &rec.sessions[0];
            assert_no_raw(&leaf, &[&out.stdout, &out.stderr], &["/home/someone"]);
            if !admitted {
                assert_eq!(
                    s.coverage,
                    t::Coverage::unavailable(t::Reason::LiveContractUnproved),
                    "{family}"
                );
                continue;
            }
            assert_wrong_inbox_sequence(s);
            assert_eq!(s.coverage, t::Coverage::observed(), "{family}");
            let exported = publish(&leaf);
            assert!(exported.status.success(), "{family}");
            assert_eq!(exported.stdout, std::fs::read(leaf.join(t::FILE)).unwrap());
        }
    }
}

/// The live reader under a hostile writer: one valid record, then a
/// descendant that ignores SIGTERM, outlives the CLI and floods its
/// inherited stdout with one unterminated frame. The group's cleanup ends
/// the writer, the reader completes, the trial publishes, and the session
/// keeps its proved prefix with the frame cap named; nothing of the flood
/// is retained.
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "the runner's tap rests on the kernel's peer evidence (Linux)"
)]
#[test]
fn a_live_reader_bounds_an_unterminated_flood_from_a_surviving_writer() {
    let _scope = common::trial_scope();
    let c = Case::with("claude", true);
    let ready = c.root.path().join("flooding");
    let body = format!(
        "#!/usr/bin/python3\nREADY={}\nCANARY={}\n{}",
        json!(ready),
        json!(CANARY),
        r#"import os, sys, signal, json
sys.stdin.read()
rec = {'type':'assistant','message':{'content':[{'type':'text','text':'started'}]}}
sys.stdout.write(json.dumps(rec) + '\n')
sys.stdout.flush()
if os.fork() == 0:
    signal.signal(signal.SIGTERM, signal.SIG_IGN)
    open(READY, 'w').close()
    chunk = (CANARY * 64).encode()
    while True:
        try:
            os.write(1, chunk)
        except BrokenPipeError:
            pass
sys.exit(0)
"#
    );
    std::fs::write(c.root.path().join("standin"), body).unwrap();
    let evidence = c.root.path().join("retained");
    let started = std::time::Instant::now();
    let out = common::cli()
        .args(["trial", "--task", "signup", "--agent", "selected"])
        .args(["--agent-model", "claude-opus-5-5"])
        .args([
            "--wrapper-profile",
            "claude_2_1_329",
            "--deadline-ms",
            "60000",
        ])
        .arg("--artifacts-dir")
        .arg(&evidence)
        .args([
            "--",
            common::exe(),
            "agent-claude",
            "--model",
            "claude-opus-5-5",
        ])
        .arg("--config")
        .arg(&c.manifest)
        .env(ADMIT.0, ADMIT.1)
        .output()
        .unwrap();
    assert!(ready.exists(), "the writer ran");
    assert!(started.elapsed() < std::time::Duration::from_secs(55));
    let row = common::one_row(&out);
    assert_eq!(
        row.outcome,
        Outcome::Fail,
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let leaf = evidence.join(&row.trial_id);
    let artifacts::TranscriptEvidence::Recorded(rec) = artifacts::trial(&leaf).unwrap().transcript
    else {
        panic!("a version-2 leaf")
    };
    let s = &rec.sessions[0];
    assert_eq!(s.truncation, t::Truncation::FrameCap);
    assert_eq!(s.events.len(), 1);
    assert_eq!(
        s.coverage.messages,
        t::Component::Partial(t::Reason::Truncated)
    );
    assert_no_raw(&leaf, &[&out.stdout, &out.stderr], &[]);
}

/// A nested session whose transcript stops at the event cap still
/// delivers its later session-final usage checkpoint: the usage totals are
/// the checkpoint's, the transcript an ordered prefix naming the cap.
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "bind ownership is read from /proc (Linux)"
)]
#[test]
fn transcript_truncation_never_costs_the_later_usage_checkpoint() {
    use swarmail_evals::provenance::WrapperProfile as W;
    let _scope = common::trial_scope();
    let n = nested::Nested::new("claude", "claude-sonnet-5-5");
    let record = json!({"step":"x","event":{"type":"assistant","message":{"content":[{"type":"text","text":"{MINE}"}]}}});
    let events = vec![record; t::EVENT_LIMIT + 50];
    let _ = std::fs::remove_file(&n.mode);
    private(
        &n.mode,
        json!({"mode": "complete", "finals": [nested::smoke_final("claude")], "events_by_family": {"claude": events}})
            .to_string()
            .as_bytes(),
    );
    let evidence = n.c.root.path().join("retained");
    let trial_id = format!("{:032x}", 0x1024u32);
    let coordinates = swarmail_evals::provenance::MatrixCoordinates {
        matrix_id: "f".repeat(32),
        master_seed: "e".repeat(64),
        task_index: 0,
        agent_index: 0,
        repetition_index: 0,
    };
    let seed = coordinates.cell_seed("signup", "claude-nested").unwrap();
    let fixture = swarmail_evals::provenance::FixtureInputs::resolve(Some(&seed), None).unwrap();
    let argv: Vec<std::ffi::OsString> = vec![
        common::exe().into(),
        "agent-claude".into(),
        "--model".into(),
        "claude-sonnet-5-5".into(),
        "--config".into(),
        n.c.manifest.clone().into(),
        "--via-brokkr".into(),
        n.driver.clone().into(),
    ];
    let profile = W::Claude2_1_329ViaBrokkr;
    let context = worker_context(&n, profile, &trial_id, &argv, &coordinates);
    let mut command = common::cli();
    command
        .args(["trial", "--task", "signup", "--agent", "claude-nested"])
        .args(["--agent-model", "claude-sonnet-5-5"])
        .args(["--wrapper-profile", profile.name()])
        .args(["--deadline-ms", "60000", "--seed", &fixture.seed])
        .args(["--fixture-time", &fixture.fixture_time])
        .args(["--worker-context", &context, "--artifacts-dir"])
        .arg(&evidence)
        .arg("--")
        .args(&argv)
        .env(ADMIT.0, ADMIT.1);
    let grant = format!(
        "{}:1900000000",
        wrappers::contract_identity(&n.c.manifest, "claude", true).unwrap()
    );
    let out = nested::granted(&command, 1, &grant).output().unwrap();
    let row = common::one_row(&out);
    assert_eq!(
        row.outcome,
        Outcome::Fail,
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v = artifacts::trial(&evidence.join(&trial_id)).unwrap();
    let usage = v.usage.expect("the usage companion");
    assert_eq!(
        usage.totals().input_tokens,
        swarmail_evals::usage::Fact::Present { value: 41871 }
    );
    let artifacts::TranscriptEvidence::Recorded(rec) = v.transcript else {
        panic!("a version-2 leaf")
    };
    let s = &rec.sessions[0];
    assert_eq!(s.truncation, t::Truncation::EventCap, "{:?}", s.coverage);
    assert_eq!(s.events.len(), t::EVENT_LIMIT);
    assert_eq!(
        s.coverage.messages,
        t::Component::Partial(t::Reason::Truncated)
    );
}

/// A seam build (the debug profile the suites build) forwards a transcript
/// only from offline equipment (the review's F5 on 20390ef1): with a
/// credential that is not synthetic, even under the harness-only admission,
/// the CLI still runs but its stdout is the null sink, so no real
/// producer's session can be retained unproved.
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "the runner's tap rests on the kernel's peer evidence (Linux)"
)]
#[test]
fn a_seam_build_withholds_the_stream_of_a_real_credential() {
    let _scope = common::trial_scope();
    let c = Case::with("claude", true);
    replace_private(
        &c.root.path().join("selected private.json"),
        json!({"claudeAiOauth":{"accessToken":"sk-ant-oat01-not-offline-equipment","expiresAt":1999999999999u64,"scopes":["user:inference"]}})
            .to_string()
            .as_bytes(),
    );
    let body = format!(
        "#!{}\nCAPTURE={}\n{}",
        standin_python(),
        json!(c.capture),
        r#"import os, sys, json
sys.stdin.read()
for r in [{'type':'assistant','message':{'content':[{'type':'text','text':'Done.'}]}}, {'type':'result','subtype':'success'}]:
    print(json.dumps(r), flush=True)
open(CAPTURE, 'w').write(json.dumps({'stdout': os.readlink('/proc/self/fd/1')}))
"#
    );
    replace_private(&c.root.path().join("standin"), body.as_bytes());
    std::fs::set_permissions(
        c.root.path().join("standin"),
        std::fs::Permissions::from_mode(0o700),
    )
    .unwrap();
    let evidence = c.root.path().join("retained");
    let out = common::cli()
        .args(["trial", "--task", "signup", "--agent", "selected"])
        .args(["--agent-model", "claude-opus-5-5"])
        .args(["--wrapper-profile", "claude_2_1_329"])
        .args(["--deadline-ms", "60000", "--artifacts-dir"])
        .arg(&evidence)
        .args(["--", common::exe(), "agent-claude"])
        .args(["--model", "claude-opus-5-5", "--config"])
        .arg(&c.manifest)
        .env(ADMIT.0, ADMIT.1)
        .output()
        .unwrap();
    let row = common::one_row(&out);
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    let seen: Value = serde_json::from_slice(&std::fs::read(&c.capture).unwrap()).unwrap();
    assert_eq!(
        seen["stdout"], "/dev/null",
        "the CLI ran, unforwarded: {err}"
    );
    let leaf = evidence.join(&row.trial_id);
    let artifacts::TranscriptEvidence::Recorded(rec) = artifacts::trial(&leaf).unwrap().transcript
    else {
        panic!("a version-2 leaf: {err}")
    };
    let s = &rec.sessions[0];
    assert!(s.events.is_empty(), "{s:?}");
    assert!(!s.coverage.messages.eq(&t::Component::Observed), "{s:?}");
}

/// The same withholding on direct dsh, whose session file the runner reads
/// itself, past the wrapper's filter (the review's low on 794e412a): with
/// the harness admission set and a key that is not offline equipment, the
/// stand-in's session is written and the launch runs, yet the retained
/// leaf carries no event of it.
#[test]
fn a_seam_build_withholds_the_dsh_session_of_a_real_credential() {
    let _scope = common::trial_scope();
    let c = Case::with("dsh", true);
    replace_private(
        &c.root.path().join("selected private.json"),
        json!({"DASHSCOPE_API_KEY":"sk-not-offline-equipment","SPARK_API_KEY":"SYNTHETIC-SPARK"})
            .to_string()
            .as_bytes(),
    );
    let evidence = c.root.path().join("retained");
    let out = common::cli()
        .args(["trial", "--task", "signup", "--agent", "selected"])
        .args(["--agent-model", "dashscope/glm-5.3"])
        .args(["--wrapper-profile", "dsh_0_2_2_rc_1"])
        .args(["--deadline-ms", "60000", "--artifacts-dir"])
        .arg(&evidence)
        .args(["--", common::exe(), "agent-dsh"])
        .args(["--model", "dashscope/glm-5.3", "--config"])
        .arg(&c.manifest)
        .env(ADMIT.0, ADMIT.1)
        .output()
        .unwrap();
    let row = common::one_row(&out);
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(row.outcome, Outcome::Fail, "the stand-in ran: {err}");
    let leaf = evidence.join(&row.trial_id);
    let artifacts::TranscriptEvidence::Recorded(rec) = artifacts::trial(&leaf).unwrap().transcript
    else {
        panic!("a version-2 leaf: {err}")
    };
    let s = &rec.sessions[0];
    assert!(s.events.is_empty(), "{s:?}");
    assert_eq!(
        s.coverage,
        t::Coverage::unavailable(t::Reason::LiveContractUnproved),
        "{s:?}"
    );
}
