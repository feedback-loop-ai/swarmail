//! The six transcript routes through the normal retained `trial` path
//! (decision 0143, accepted 2026-12-02), offline: the real wrapper argv
//! with inert stand-in CLIs and a stand-in brokkr driver. The three direct
//! routes, live-proved on 2026-12-03, project their source into the
//! retained, verified companion under the shipped decision, the harness
//! admission unset; the three nested pairs listed under decision 0145
//! (2026-12-07) project the session file their validated driver locator
//! names, and never anything a driver checkpoint carries. Raw source bytes (ids, host
//! paths, thinking, the canary line) never reach a retained file, ordinary
//! output or the export.
use super::*;
use swarmail_evals::{artifacts, tasks::Outcome, transcript as t};

pub(super) const ADMIT: (&str, &str) = (t::HARNESS_ADMISSION_ENV, "harness");

/// The wrong-inbox failure every direct stand-in plays, as the closed
/// projection must show it: the call names an unassigned inbox (dsh's
/// string arguments are one `structured` omission, never decoded), the
/// reply is the fixture's empty one, and the next message names agent 0's
/// inbox.
pub(super) fn assert_wrong_inbox_sequence(s: &t::Session, family: &str) {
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
    if family == "dsh" {
        assert_eq!(
            arguments,
            &vec![t::Argument {
                key: t::Key::Untrusted,
                value: V::Fact {
                    fact: Part::Omitted {
                        reason: t::Omission::Structured
                    }
                }
            }]
        );
    } else {
        assert_eq!(
            arguments[0].value,
            V::Fact {
                fact: Part::UnassignedInbox
            }
        );
    }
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
/// inherited stdout, and the dsh v4 session file read after reap. Each is
/// live-proved, so the shipped decision retains the verified projection
/// with the harness admission unset, exactly as with it set; an unretained
/// trial keeps the null sinks.
#[test]
fn direct_routes_retain_their_projection_under_the_shipped_decision() {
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
            // needs the kernel's peer evidence): the record names the
            // source unsupported, never an unproved capture.
            if !cfg!(target_os = "linux") && family != "dsh" {
                assert_eq!(
                    s.coverage,
                    t::Coverage::unavailable(t::Reason::SourceUnsupported),
                    "{family}"
                );
                assert!(s.events.is_empty());
                assert_eq!(exported.status.code(), Some(2));
                assert!(exported.stdout.is_empty());
                continue;
            }
            assert_wrong_inbox_sequence(s, family);
            // The canary line after the terminal record ends the stream as
            // an unreadable frame: the proved prefix stays, its limit named.
            // dsh's file closes its turn and the exit completes it.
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
        // A nested launch of a listed family: the caller's switch is no
        // issued capability there either. Without a nonce it is unissued;
        // with a well-formed one on the caller's own pipe the kernel's peer
        // evidence refuses it, before the driver, its pin or anything
        // private is read.
        for (nonce, refusal) in [
            (None, "wrapper_transcript_unissued"),
            (
                Some("0123456789abcdef0123456789abcdef"),
                "wrapper_transcript_sink_invalid",
            ),
        ] {
            let c = Case::with(family, true);
            let mut command = c.command(family, model);
            command.args(["--via-brokkr", "/nonexistent/brokkr", "--transcript"]);
            if let Some(n) = nonce {
                command.env(swarmail_evals::wrappers::ENV_TRANSCRIPT_TAP, n);
            }
            let out = command.output().unwrap();
            let err = String::from_utf8_lossy(&out.stderr);
            assert_eq!(out.status.code(), Some(2), "{family}: {err}");
            assert!(err.contains(refusal), "{family}: {err}");
            assert!(out.stdout.is_empty(), "{family}");
            assert!(!c.capture.exists(), "{family}: the CLI never ran");
        }
    }
}

/// A retained trial that declares a direct Claude profile over a program
/// that is not the wrapper: the runner binds the tap to the wrapper itself
/// (this executable, run as the declared subcommand), so even under the
/// harness admission nothing of the program is retained and the session
/// keeps its unobserved record: an exited session of a live-proved route
/// with nothing captured, `coverage_unknown`. The nonce check behind that binding is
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
        t::Coverage::unavailable(t::Reason::CoverageUnknown),
        "{s:?}"
    );
    assert!(s.events.is_empty());
}

/// Each family's native records for the wrong-inbox failure, injected as
/// checkpoint `data.event` by the stand-in driver between usage steps, and
/// a checkpoint naming a `transcript` locator as driver 0.15.2 did live
/// (here an unusable one): neither may supply transcript content.
fn nested_events() -> Value {
    let wrong = "eval-00000000-grace";
    let locator = json!({"step": "transcript", "transcript": {"kind": "file",
        "locator": "/home/someone/.brokkr/sessions/raw.jsonl", "home": "/home/someone"},
        "observation": {"call": "call_raw_1", "format": "s", "tool": {"kind": "mcp",
        "server": "swarmail", "tool": "swarmail_search_emails"}}});
    let claude = json!([
        {"step": "transcript", "event": {"type":"system","subtype":"init","cwd":"/home/someone/work"}},
        {"step": "seat-turn", "input_tokens": 5, "event": {"type":"assistant","message":{"content":[
            {"type":"thinking","thinking":CANARY},
            {"type":"text","text":format!("Searching {wrong}")},
            {"type":"tool_use","id":"toolu_raw_1","name":"mcp__swarmail__swarmail_search_emails","input":{"inbox":wrong,"limit":123456789012u64}}]}}},
        {"step": "x", "event": {"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"toolu_raw_1","content":"[]"}]}}},
        {"step": "x", "event": {"type":"assistant","message":{"content":[{"type":"text","text":"Mine is {MINE}."}]}}},
        {"step": "x", "event": "an opaque string is not a record"},
        locator.clone(),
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
        locator.clone(),
    ]);
    let args = json!({"inbox":wrong,"limit":123456789012u64}).to_string();
    let name = "mcp__swarmail__swarmail_search_emails";
    let say = |text: String| json!({"type":"assistant/message","data":{"message":{"role":"assistant","content":[{"type":"text","text":text}]}}});
    let dsh = json!([
        {"step": "x", "event": {"type":"turn/start","data":{"turn":0}}},
        {"step": "x", "event": say(format!("Searching {wrong}"))},
        {"step": "x", "event": {"type":"tool/call","data":{"callId":"call_raw_1","name":name,"arguments":args}}},
        {"step": "x", "event": {"type":"tool/result","data":{"message":{"toolCallId":"call_raw_1","isError":false,"content":[{"type":"text","text":"[]"}]}}}},
        {"step": "x", "event": say("Mine is {MINE}.".into())},
        {"step": "x", "event": {"type":"turn/end","data":{"turn":0}}},
        locator,
    ]);
    // Driver 0.17.0's locator shape (the file proof of 2026-12-04), valid
    // for each family. Beside the unusable one above it is a second,
    // conflicting locator: the handoff refuses and nothing is read.
    let shaped = |kind: &str, locator: &str, home: &str| json!({"step": "transcript", "transcript": {"kind": kind, "locator": locator, "home": home}});
    let uuid = "0f8e7d6c-5b4a-4321-8fed-cba987654321";
    let mut all = json!({"claude": claude, "codex": codex, "dsh": dsh});
    for (family, kind, locator, home) in [
        (
            "claude",
            "claude-session",
            uuid,
            "/home/someone/.claude/projects",
        ),
        ("codex", "codex-thread", uuid, "/home/someone/.codex"),
        (
            "dsh",
            "dsh-session",
            "sessions/brokkr/seat-a1",
            "/home/someone/.dsh",
        ),
    ] {
        all[family]
            .as_array_mut()
            .unwrap()
            .push(shaped(kind, locator, home));
    }
    all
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

/// Each listed pair's session file as its family's driver proof recorded
/// it, shape-only (`specs/trial-transcripts/driver-proof-2026-12-0{4,5}/`):
/// Claude Code 2.1.329 and dsh 0.2.2-rc.1 with their observed exits, and
/// codex-cli 0.172.0's completed rollout.
fn nested_session(family: &str) -> &'static str {
    match family {
        "claude" => include_str!(
            "../../../specs/trial-transcripts/driver-proof-2026-12-05/claude-2.1.329.session.ndjson"
        ),
        "codex" => include_str!(
            "../../../specs/trial-transcripts/driver-proof-2026-12-04/codex-0.172.0.rollout.ndjson"
        ),
        _ => include_str!(
            "../../../specs/trial-transcripts/driver-proof-2026-12-05/dsh-0.2.2-rc.1.driver-session.v4.ndjson"
        ),
    }
}

/// One retained nested trial of `n`'s family under `profile`, through the
/// normal `trial` path and a paid grant: the row, the run's output and the
/// trial's evidence leaf.
fn nested_trial(
    n: &nested::Nested,
    profile: swarmail_evals::provenance::WrapperProfile,
    trial: u32,
    mode: Value,
    harness_admission: bool,
) -> (
    swarmail_evals::runner::TrialResult,
    std::process::Output,
    PathBuf,
) {
    let (family, model) = (n.family, n.model);
    let _ = std::fs::remove_file(&n.mode);
    private(&n.mode, mode.to_string().as_bytes());
    let evidence = n.c.root.path().join("retained");
    let trial_id = format!("{trial:032x}");
    let coordinates = swarmail_evals::provenance::MatrixCoordinates {
        matrix_id: "f".repeat(32),
        master_seed: "e".repeat(64),
        task_index: 0,
        agent_index: 0,
        repetition_index: 0,
    };
    let label = format!("{family}-nested");
    let seed = coordinates.cell_seed("signup", &label).unwrap();
    let fixture = swarmail_evals::provenance::FixtureInputs::resolve(Some(&seed), None).unwrap();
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
    let context = worker_context(n, profile, &trial_id, &argv, &coordinates);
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
    if harness_admission {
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
    (row, out, evidence.join(&trial_id))
}

/// Nested Claude, Codex and dsh, each a pair listed under decision 0145
/// (2026-12-07), launched through the pinned driver 0.17.0 in a retained
/// trial: the runner issues the wrapper its switch, the wrapper hands over
/// the locator its validated driver exchange names, and after the group's
/// cleanup the runner reads that file under the agent's private HOME (dsh's
/// beside its `session.lock`). The retained transcript projects the file's
/// events and the driver's observed finish completes it, the same with or
/// without the harness admission (which never widens a nested route). The
/// usage companion is still the session-final checkpoint's alone.
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "bind ownership is read from /proc (Linux)"
)]
#[test]
fn each_listed_nested_pair_reads_its_named_session_file_and_keeps_its_usage() {
    use swarmail_evals::provenance::WrapperProfile as W;
    let _scope = common::trial_scope();
    for ((family, model), profile) in nested::CASES.into_iter().zip([
        W::Claude2_1_329ViaBrokkr,
        W::Codex0_172_0ViaBrokkr,
        W::Dsh0_2_2Rc1ViaBrokkr,
    ]) {
        assert!(t::nested::proved(profile), "{profile:?}");
        for admitted in [true, false] {
            let n = nested::Nested::new(family, model);
            let mode = json!({"mode": "complete", "descriptor": true,
                "finals": [nested::smoke_final(family)],
                "session_by_family": {family: nested_session(family)}});
            let (_, out, leaf) = nested_trial(&n, profile, 0x426 + admitted as u32, mode, admitted);
            let v = artifacts::trial(&leaf).unwrap();
            let usage = v.usage.as_ref().expect("the usage companion");
            assert_eq!(usage.sessions[0].disposition, "completed");
            let artifacts::TranscriptEvidence::Recorded(rec) = &v.transcript else {
                panic!("{family}: a version-2 leaf")
            };
            assert_eq!(rec.route, t::Route::ViaBrokkr);
            let s = &rec.sessions[0];
            // The file's three Swarmail calls, in order, with the replies
            // the driver proofs recorded: two successes and the attachment
            // tool error. Built-in calls add no event (Claude's and dsh's
            // `calls` name them); every component is established.
            let calls: Vec<_> = s
                .events
                .iter()
                .filter_map(|e| match e {
                    t::Event::Call { tool, .. } => Some(*tool),
                    _ => None,
                })
                .collect();
            let outcomes: Vec<_> = s
                .events
                .iter()
                .filter_map(|e| match e {
                    t::Event::Result { outcome, .. } => Some(*outcome),
                    _ => None,
                })
                .collect();
            assert_eq!(
                calls,
                [
                    t::Tool::SwarmailGetLatestEmail,
                    t::Tool::SwarmailWaitForCode,
                    t::Tool::SwarmailListAttachments,
                ],
                "{family}"
            );
            assert_eq!(
                outcomes,
                [t::Outcome::Ok, t::Outcome::Ok, t::Outcome::ToolError],
                "{family}"
            );
            let builtin = match family {
                "codex" => t::Component::Observed,
                _ => t::Component::Partial(t::Reason::Builtin),
            };
            assert_eq!(
                s.coverage,
                t::Coverage {
                    messages: t::Component::Observed,
                    calls: builtin,
                    arguments: t::Component::Observed,
                    results: t::Component::Observed,
                },
                "{family}"
            );
            assert_eq!(s.truncation, t::Truncation::None);
            assert_no_raw(&leaf, &[&out.stdout, &out.stderr], &["/home/someone"]);
            let exported = publish(&leaf);
            assert!(exported.status.success(), "{family}");
            assert_eq!(exported.stdout, std::fs::read(leaf.join(t::FILE)).unwrap());
        }
    }
}

/// A listed pair whose exchange names no file, or names its locator
/// ambiguously, retains nothing of a file: with no descriptor (or a
/// descriptor whose file was never written) the observed exit leaves
/// `coverage_unknown`; checkpoint `data.event` records and a second,
/// conflicting locator (an unusable `kind: "file"` one beside the family's
/// valid driver 0.17.0 shape) make the handoff refuse, `format_unknown`
/// with no event, though the named file exists. Usage is untouched either
/// way.
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "bind ownership is read from /proc (Linux)"
)]
#[test]
fn a_listed_nested_pair_with_no_or_a_conflicting_locator_records_no_event() {
    use swarmail_evals::provenance::WrapperProfile as W;
    let _scope = common::trial_scope();
    for ((family, model), profile) in nested::CASES.into_iter().zip([
        W::Claude2_1_329ViaBrokkr,
        W::Codex0_172_0ViaBrokkr,
        W::Dsh0_2_2Rc1ViaBrokkr,
    ]) {
        for (case, mode, reason) in [
            (
                0u32,
                json!({"mode": "complete", "finals": [nested::smoke_final(family)]}),
                t::Reason::CoverageUnknown,
            ),
            (
                1,
                json!({"mode": "complete", "descriptor": true,
                    "finals": [nested::smoke_final(family)]}),
                t::Reason::CoverageUnknown,
            ),
            (
                2,
                json!({"mode": "complete", "descriptor": true,
                    "finals": [nested::smoke_final(family)],
                    "session_by_family": {family: nested_session(family)},
                    "events_by_family": nested_events()}),
                t::Reason::FormatUnknown,
            ),
        ] {
            let n = nested::Nested::new(family, model);
            let (_, out, leaf) = nested_trial(&n, profile, 0x391 + case, mode, false);
            let v = artifacts::trial(&leaf).unwrap();
            let usage = v.usage.as_ref().expect("the usage companion");
            assert_eq!(usage.sessions[0].disposition, "completed");
            let artifacts::TranscriptEvidence::Recorded(rec) = &v.transcript else {
                panic!("{family}: a version-2 leaf")
            };
            let s = &rec.sessions[0];
            assert_no_raw(&leaf, &[&out.stdout, &out.stderr], &["/home/someone"]);
            assert_eq!(
                s.coverage,
                t::Coverage::unavailable(reason),
                "{family} case {case}"
            );
            assert!(s.events.is_empty(), "{family}");
            let exported = publish(&leaf);
            assert_eq!(exported.status.code(), Some(2), "{family}");
            assert!(exported.stdout.is_empty());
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

/// A nested exchange flooded with more `data.event` checkpoints than a
/// session's event cap still delivers its later session-final usage
/// checkpoint: the usage totals are the checkpoint's, and none of the flood
/// reaches the transcript. The pair is listed, but its exchange names no
/// locator, so the exited session records `coverage_unknown` with no event.
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "bind ownership is read from /proc (Linux)"
)]
#[test]
fn a_flood_of_checkpoint_events_never_reaches_the_transcript_or_costs_usage() {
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
    assert_eq!(s.truncation, t::Truncation::None);
    assert!(s.events.is_empty());
    assert!(t::nested::proved(profile));
    assert_eq!(
        s.coverage,
        t::Coverage::unavailable(t::Reason::CoverageUnknown)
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
        t::Coverage::unavailable(t::Reason::CoverageUnknown),
        "{s:?}"
    );
}
