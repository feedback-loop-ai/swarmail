//! Paid evidence retained under the retired driver pin (accepted 0145's
//! 2026-12-05 addendum, following 0142's pattern): rows and usage
//! companions a coordinator bound while the nested driver was brokkr
//! 0.15.2 keep their original product identity and bindings, read back and
//! report as before, and refuse a missing or substituted companion. They
//! grant nothing new: the retired selection refuses before any spend, and a
//! launch or resume bound to the retired identity drifts against the
//! current pin at the same executable path.
//!
//! The retained inputs are fixed literals, independent of today's pin: each
//! family's CLI digest, the 0.15.2 release executable's digest and version,
//! and the nested identity a 0.15.2 coordinator derived from them
//! (`swarmail-nested-pin/1`), frozen here as recorded bytes.
use super::nested::{self, Nested};
use super::*;
use swarmail_evals::artifacts::{self, Authority, TranscriptEvidence};
use swarmail_evals::provenance::{CliIdentity, WrapperProfile as W};
use swarmail_evals::runner::{self, TrialResult};
use swarmail_evals::tasks::Outcome;
use swarmail_evals::transcript as t;
use swarmail_evals::usage::{Companion, Fact};

/// The retired release: brokkr 0.15.2's extracted executable and version.
const RETIRED_RELEASE: &str = "61cba4ee438eb0bd0dbc223f7d394219238aeecc061250e36281a4989e455062";
const RETIRED_ARCHIVE: &str = "ecce9b5acea9e07eb5b9f978b87272aa87273add34f1f215cdc400aeb2f52eb3";
const RETIRED_VERSION: &str = "0.15.2";

/// One family's retained generation: its via-brokkr profile, the CLI digest
/// its selection pinned, its driver flags, and the nested identity the
/// 0.15.2 coordinator recorded for them.
struct Retired {
    family: &'static str,
    profile: W,
    cli_sha256: &'static str,
    effort: &'static str,
    sandbox: &'static str,
    identity: &'static str,
    /// The session-final facts the companion recorded, and their
    /// input + output total.
    facts: &'static str,
    input: u64,
    output: u64,
}

const RETIRED: [Retired; 3] = [
    Retired {
        family: "claude",
        profile: W::Claude2_1_329ViaBrokkr,
        cli_sha256: "a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1",
        effort: "medium",
        sandbox: "-",
        identity: "1adc890a66d194dbf0eb753bb38366e5ae783ed5c6f0265effd9d0290fb06bfd",
        facts: r#"{"input_tokens":{"status":"present","value":41871},"output_tokens":{"status":"present","value":180},"cache_read_tokens":{"status":"present","value":41867},"cache_write_tokens":{"status":"present","value":18455},"num_turns":{"status":"present","value":2},"total_cost_usd":{"status":"present","value":0.0798147}}"#,
        input: 41871,
        output: 180,
    },
    Retired {
        family: "codex",
        profile: W::Codex0_172_0ViaBrokkr,
        cli_sha256: "b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2",
        effort: "low",
        sandbox: "workspace-write",
        identity: "6e373cd4620c3addb1536a8114293563915d60404cc202449e76ed2133293cc0",
        facts: r#"{"input_tokens":{"status":"present","value":45729},"output_tokens":{"status":"present","value":244},"cache_read_tokens":{"status":"present","value":41600},"cache_write_tokens":{"status":"unavailable","reason":"field_absent"},"num_turns":{"status":"present","value":1},"total_cost_usd":{"status":"unavailable","reason":"field_absent"}}"#,
        input: 45729,
        output: 244,
    },
    Retired {
        family: "dsh",
        profile: W::Dsh0_2_2Rc1ViaBrokkr,
        cli_sha256: "c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3",
        effort: "-",
        sandbox: "-",
        identity: "43673bad04ae1fb7db5c6c8e6061391c88efdfa119645b9e9af8c415df60a755",
        facts: r#"{"input_tokens":{"status":"present","value":11497},"output_tokens":{"status":"present","value":323},"cache_read_tokens":{"status":"present","value":4096},"cache_write_tokens":{"status":"unavailable","reason":"field_absent"},"num_turns":{"status":"present","value":2},"total_cost_usd":{"status":"unavailable","reason":"field_absent"}}"#,
        input: 11497,
        output: 323,
    },
];

/// The `swarmail-nested-pin/1` digest over the retired release: what a
/// 0.15.2 coordinator bound, recomputed from the literal recipe alone.
fn retired_identity(cli: &str, effort: &str, sandbox: &str) -> String {
    swarmail_evals::provenance::sha256(
        format!(
            "swarmail-nested-pin/1\ncli {cli}\ndriver {RETIRED_RELEASE} {RETIRED_VERSION} linux-x86_64\neffort {effort}\nsandbox {sandbox}\n"
        )
        .as_bytes(),
    )
}

/// A scored retained row of `r`'s family, bound to its 0.15.2 identity.
fn retained_row(r: &Retired, n: u32) -> TrialResult {
    let model = nested::CASES
        .iter()
        .find(|(f, _)| *f == r.family)
        .unwrap()
        .1;
    let req = runner::TrialRequest {
        task: Some("signup".into()),
        agent: Some(format!("{}-nested", r.family)),
        argv: vec!["/bin/agent".into()],
        agent_model: Some(model.into()),
        wrapper_profile: Some(r.profile),
        ..Default::default()
    };
    let mut row = runner::refused_row(&req, &format!("{n:032x}"));
    row.outcome = Outcome::Pass;
    row.failure_class = None;
    row.agent_exit_status = Some(0);
    row.provenance.agent.cli = Some(CliIdentity {
        profile: r.profile,
        version: r.profile.cli_version().into(),
        sha256: r.identity.into(),
    });
    row.validate().unwrap();
    row
}

/// The companion's recorded bytes for `row`, as a 0.15.2 run committed it.
fn companion_bytes(r: &Retired, row: &TrialResult, attempt: &str) -> String {
    format!(
        r#"{{"version":1,"source":"via_brokkr_driver","trial_id":"{}","slot":null,"profile":"{}","sessions":[{{"agent":0,"attempt_id":"{attempt}","disposition":"completed","facts":{}}}]}}"#,
        row.trial_id,
        r.profile.name(),
        r.facts
    )
}

/// One state snapshot of the signup task, taken from an offline oracle
/// trial and re-bound to each retained row.
fn signup_state(root: &Path) -> swarmail_evals::state::Snapshot {
    let out = common::cli()
        .args(["trial", "--task", "signup", "--agent", "oracle"])
        .args(["--seed", &"0".repeat(64)])
        .args(["--fixture-time", "2026-10-24T12:00:00Z", "--artifacts-dir"])
        .arg(root)
        .output()
        .unwrap();
    let row = common::one_row(&out);
    assert_ne!(
        row.outcome,
        Outcome::HarnessError,
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&std::fs::read(root.join(&row.trial_id).join("state.json")).unwrap())
        .unwrap()
}

fn leaf_bytes(leaf: &Path) -> std::collections::BTreeMap<String, Vec<u8>> {
    std::fs::read_dir(leaf)
        .unwrap()
        .map(|e| {
            let e = e.unwrap();
            (
                e.file_name().into_string().unwrap(),
                std::fs::read(e.path()).unwrap(),
            )
        })
        .collect()
}

fn copy_tree(from: &Path, to: &Path) {
    dir(to);
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// Rebind a leaf's marker to a replaced companion, so only the companion's
/// own binding to the row can refuse it.
fn rebind_usage(leaf: &Path, bytes: &[u8]) {
    std::fs::write(leaf.join("usage.json"), bytes).unwrap();
    let mut meta: Value =
        serde_json::from_slice(&std::fs::read(leaf.join("metadata.json")).unwrap()).unwrap();
    meta["usage"]["length"] = json!(bytes.len());
    meta["usage"]["sha256"] = json!(swarmail_evals::provenance::sha256(bytes));
    std::fs::write(leaf.join("metadata.json"), meta.to_string()).unwrap();
}

/// Retained 0.15.2 rows of all three families, in leaves written before
/// 0143 (version 1, no transcript) and after it (version 2, the nested
/// route's `source_unsupported` record), read back under their original
/// profile, identity and contract binding, and reported from their
/// companions with the recorded totals. Reading changes no byte. A deleted
/// companion and another trial's valid companion, rebound in the marker,
/// both refuse the leaf and the report.
#[test]
fn retained_0_15_2_rows_read_and_report_under_their_original_identity() {
    let _scope = common::trial_scope();
    let base = common::tempdir();
    let state = signup_state(&base.path().join("oracle"));
    let paid = base.path().join("product").join("paid");
    let attempt = paid.join("a".repeat(32));
    let trials = attempt.join("trials");
    for d in [base.path().join("product"), paid.clone(), attempt] {
        dir(&d);
    }
    // The frozen identities are the 0.15.2 recipe's, which today's pin
    // could never produce.
    assert_ne!(wrappers::DRIVER_RELEASE_SHA256, RETIRED_RELEASE);
    let mut rows = Vec::new();
    let mut leaves = Vec::new();
    for (i, r) in RETIRED.iter().enumerate() {
        assert_eq!(
            retired_identity(r.cli_sha256, r.effort, r.sandbox),
            r.identity
        );
        for (j, authority) in [Authority::Pending, Authority::Accepted]
            .into_iter()
            .enumerate()
        {
            let n = 0x4260 + 2 * i as u32 + j as u32;
            let row = retained_row(r, n);
            let bytes = companion_bytes(r, &row, &format!("a{n:x}"));
            let usage: Companion = serde_json::from_str(&bytes).unwrap();
            assert_eq!(serde_json::to_string(&usage).unwrap(), bytes);
            let mut snap = state.clone();
            snap.trial_id = row.trial_id.clone();
            artifacts::retain_trial_under(
                &trials,
                &row,
                Some(&snap),
                Some(&usage),
                None,
                authority,
            )
            .unwrap();
            let leaf = trials.join(&row.trial_id);
            let before = leaf_bytes(&leaf);
            let v = artifacts::trial(&leaf).unwrap();
            assert_eq!(v.row, row);
            let cli = v.row.provenance.agent.cli.as_ref().unwrap();
            assert_eq!(
                (cli.profile, cli.version.as_str(), cli.sha256.as_str()),
                (r.profile, r.profile.cli_version(), r.identity),
                "{}",
                r.family
            );
            assert_eq!(v.usage.as_ref(), Some(&usage));
            let totals = usage.totals();
            assert_eq!(
                (totals.input_tokens, totals.output_tokens),
                (
                    Fact::Present { value: r.input },
                    Fact::Present { value: r.output }
                )
            );
            // Historical transcript presence or absence, as committed:
            // nothing is backfilled and nothing is promoted.
            match (authority, &v.transcript) {
                (Authority::Pending, TranscriptEvidence::LegacyNotRecorded) => {}
                (Authority::Accepted, TranscriptEvidence::Recorded(rec)) => {
                    // The nested route's unobserved record, exactly as
                    // committed: no event, every component unavailable.
                    assert_eq!(rec, &t::unobserved(&row));
                    assert_eq!(rec.route, t::Route::ViaBrokkr);
                    for s in &rec.sessions {
                        assert!(s.events.is_empty());
                        assert!(matches!(s.coverage.messages, t::Component::Unavailable(_)));
                    }
                }
                (a, _) => panic!("{}: {a:?}", r.family),
            }
            assert_eq!(leaf_bytes(&leaf), before, "a read changes no byte");
            rows.push(row);
            leaves.push(leaf);
        }
    }
    // The report reads every retained companion: each family's group sums
    // its two rows' recorded totals.
    let input = base.path().join("paid.jsonl");
    let text: String = rows
        .iter()
        .map(|r| serde_json::to_string(r).unwrap() + "\n")
        .collect();
    std::fs::write(&input, &text).unwrap();
    let report = |root: &Path| {
        common::cli()
            .arg("report")
            .arg("--input")
            .arg(&input)
            .arg("--usage-from")
            .arg(root)
            .output()
            .unwrap()
    };
    let before: Vec<_> = leaves.iter().map(|l| leaf_bytes(l)).collect();
    let out = report(&paid);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let page: Value = serde_json::from_slice(&out.stdout).unwrap();
    let groups = page["groups"].as_array().unwrap();
    assert_eq!(groups.len(), 3, "{page}");
    for r in &RETIRED {
        let g = groups
            .iter()
            .find(|g| g["agent"] == format!("{}-nested", r.family))
            .unwrap();
        assert_eq!(g["nested_usage"]["scored_trials"], 2, "{g}");
        assert_eq!(
            g["nested_usage"]["total_tokens"],
            json!({"status": "present", "value": 2 * (r.input + r.output)}),
            "{g}"
        );
    }
    let after: Vec<_> = leaves.iter().map(|l| leaf_bytes(l)).collect();
    assert_eq!(after, before, "the report changes no byte");
    // A missing companion: the leaf and the report refuse.
    let missing = base.path().join("missing");
    copy_tree(&paid, &missing);
    let rel = leaves[0].strip_prefix(&paid).unwrap();
    std::fs::remove_file(missing.join(rel).join("usage.json")).unwrap();
    assert!(artifacts::trial(&missing.join(rel)).is_err());
    let out = report(&missing);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("usage_unverified"));
    // Another trial's valid companion, rebound in the marker: the
    // companion's own binding to the row refuses it.
    let substituted = base.path().join("substituted");
    copy_tree(&paid, &substituted);
    let other = std::fs::read(leaves[1].join("usage.json")).unwrap();
    let target = substituted.join(rel);
    rebind_usage(&target, &other);
    assert_eq!(
        artifacts::trial(&target).unwrap_err(),
        "usage_binding_mismatch"
    );
    let out = report(&substituted);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("usage_binding_mismatch"));
    // The untouched original still reads.
    assert_eq!(report(&paid).status.code(), Some(0));
}

/// History grants no launch. For each family at the same driver and CLI
/// paths: the retired 0.15.2 selection refuses `driver_version_unsupported`
/// before any identity is derived; the current selection's contract
/// identity differs from the retained one, so a resume's live recheck
/// (`contract_drift`, which compares the contracts carrying it) refuses
/// before any chunk starts; and a launch bound to the retained identity
/// drifts before the driver runs.
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "bind ownership is read from /proc (Linux)"
)]
#[test]
fn a_retained_0_15_2_binding_never_launches_under_the_current_pin() {
    for (family, model) in nested::CASES {
        let n = Nested::new(family, model);
        let selection: Value =
            serde_json::from_slice(&std::fs::read(&n.c.manifest).unwrap()).unwrap();
        let selected = &selection["families"][family];
        let cli = selected["cli_sha256"].as_str().unwrap().to_string();
        let effort = selected["nested"]["effort"].as_str().unwrap_or("-");
        let sandbox = selected["nested"]["codex_sandbox"].as_str().unwrap_or("-");
        let retained = retired_identity(&cli, effort, sandbox);
        // A resume's live recheck compares the manifest's recorded
        // contracts with the selection's: the nested identity is the only
        // member the driver pin moves, and at the same CLI, flags and paths
        // the current one differs from the retained one.
        let live = wrappers::contract_identity(&n.c.manifest, family, true).unwrap();
        assert_ne!(live, retained, "{family}");
        // The retired selection itself.
        n.select(json!({
            "driver_version": RETIRED_VERSION,
            "archive_sha256": RETIRED_ARCHIVE,
            "driver_sha256": RETIRED_RELEASE,
        }));
        let refused = wrappers::contract_identity(&n.c.manifest, family, true).unwrap_err();
        assert_eq!(refused, "driver_version_unsupported");
        let refused = wrappers::paid_contracts(&n.c.manifest, &[family], true).unwrap_err();
        assert_eq!(refused, format!("{family}: driver_version_unsupported"));
        // The current selection at the same paths, launched under the
        // retained binding.
        n.select(json!({}));
        let future = 1_900_000_000u64;
        let binding = format!("{retained}:{future}");
        let mut cmd = n.c.command(family, model);
        cmd.arg("--via-brokkr")
            .arg(&n.driver)
            .arg("--paid-launch")
            .arg(&binding);
        let out = nested::granted(&cmd, 1, &binding).output().unwrap();
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{family}: {err}");
        assert!(err.contains("wrapper_contract_drift"), "{family}: {err}");
        assert!(
            !n.c.root.path().join("driver-record.json").exists(),
            "{family}: the driver ran under a retained binding"
        );
    }
}

/// The 2026-12-06 placement run's contract identities (`cli.sha256` of its
/// rows, `specs/trial-transcripts/placement-proof-2026-12-06/README.md`):
/// what a coordinator bound under driver 0.17.0 while no nested pair was
/// listed.
const PLACEMENT_RUN: [(&str, W, &str); 3] = [
    (
        "claude",
        W::Claude2_1_329ViaBrokkr,
        "64aa24cca1b587448cdd5432d5a534a3b4ace6b4b140e1025df68b14e7c0b14f",
    ),
    (
        "codex",
        W::Codex0_172_0ViaBrokkr,
        "f9b1f861565539ceaf75e341460f1a77f49ce37cdd8cf3bbe980c2025e2790c7",
    ),
    (
        "dsh",
        W::Dsh0_2_2Rc1ViaBrokkr,
        "0e138b53761aa110470ccae7e4b8a64d8df49cc29bcff5b55ef619af5eabdc9b",
    ),
];

/// A row of the 2026-12-06 kind, written while `NESTED_LIVE_PROVED` was
/// empty: a scored via-brokkr row under driver 0.17.0, a completed
/// `via_brokkr_driver` usage companion and a version-2 transcript leaf
/// whose every component is `source_unsupported`. It reads back and
/// reports under its original binding with its recorded usage, whatever
/// the table lists today: neither the read nor the report consults
/// admission, so listing a pair later grants it no transcript, and the
/// committed bytes survive both. Shape-only usage figures.
#[test]
fn an_unadmitted_0_17_0_row_keeps_its_unsupported_transcript_and_reports() {
    let _scope = common::trial_scope();
    let base = common::tempdir();
    let state = signup_state(&base.path().join("oracle"));
    let paid = base.path().join("product").join("paid");
    let attempt = paid.join("b".repeat(32));
    let trials = attempt.join("trials");
    for d in [base.path().join("product"), paid.clone(), attempt] {
        dir(&d);
    }
    assert_eq!(wrappers::DRIVER_VERSION, "0.17.0");
    let mut rows = Vec::new();
    let mut leaves = Vec::new();
    for (i, (family, profile, identity)) in PLACEMENT_RUN.into_iter().enumerate() {
        let r = RETIRED.iter().find(|r| r.family == family).unwrap();
        assert_eq!(r.profile, profile);
        // The shape of a listed pair changes nothing here: the row is the
        // same whether or not its profile would be admitted today.
        let synthetic = [(profile, wrappers::DRIVER_VERSION)];
        assert!(t::nested::proved_in(
            &synthetic,
            profile,
            wrappers::DRIVER_VERSION
        ));
        let mut row = retained_row(r, 0x1206 + i as u32);
        row.provenance.agent.cli.as_mut().unwrap().sha256 = identity.into();
        // The session ran to an observed exit, as every one of the 30 did.
        row.agent_exits = vec![runner::AgentExit {
            identity: format!("{:064x}", 0x1206 + i),
            code: Some(0),
            signal: None,
        }];
        row.validate().unwrap();
        let bytes = companion_bytes(r, &row, &format!("b{i:x}"));
        let usage: Companion = serde_json::from_str(&bytes).unwrap();
        let mut snap = state.clone();
        snap.trial_id = row.trial_id.clone();
        artifacts::retain_trial_under(
            &trials,
            &row,
            Some(&snap),
            Some(&usage),
            None,
            Authority::Accepted,
        )
        .unwrap();
        let leaf = trials.join(&row.trial_id);
        let before = leaf_bytes(&leaf);
        let v = artifacts::trial(&leaf).unwrap();
        assert_eq!(v.row, row);
        let cli = v.row.provenance.agent.cli.as_ref().unwrap();
        assert_eq!(
            (cli.profile, cli.version.as_str(), cli.sha256.as_str()),
            (profile, profile.cli_version(), identity),
            "{family}"
        );
        assert_eq!(v.usage.as_ref(), Some(&usage));
        assert_eq!(usage.sessions[0].disposition, "completed");
        let TranscriptEvidence::Recorded(rec) = &v.transcript else {
            panic!("{family}: {:?}", v.transcript);
        };
        assert_eq!(rec, &t::unobserved(&row));
        assert_eq!(rec.route, t::Route::ViaBrokkr);
        assert!(!rec.sessions.is_empty());
        let unsupported = t::Component::Unavailable(t::Reason::SourceUnsupported);
        for s in &rec.sessions {
            assert!(s.events.is_empty(), "{family}");
            for c in [
                &s.coverage.messages,
                &s.coverage.calls,
                &s.coverage.arguments,
                &s.coverage.results,
            ] {
                assert_eq!(c, &unsupported, "{family}");
            }
        }
        assert_eq!(leaf_bytes(&leaf), before, "a read changes no byte");
        rows.push(row);
        leaves.push((leaf, before));
    }
    let input = base.path().join("paid.jsonl");
    let text: String = rows
        .iter()
        .map(|r| serde_json::to_string(r).unwrap() + "\n")
        .collect();
    std::fs::write(&input, &text).unwrap();
    let out = common::cli()
        .arg("report")
        .arg("--input")
        .arg(&input)
        .arg("--usage-from")
        .arg(&paid)
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let page: Value = serde_json::from_slice(&out.stdout).unwrap();
    for (family, _, _) in PLACEMENT_RUN {
        let r = RETIRED.iter().find(|r| r.family == family).unwrap();
        let g = page["groups"]
            .as_array()
            .unwrap()
            .iter()
            .find(|g| g["agent"] == format!("{family}-nested"))
            .unwrap();
        assert_eq!(g["nested_usage"]["scored_trials"], 1, "{g}");
        assert_eq!(
            g["nested_usage"]["total_tokens"],
            json!({"status": "present", "value": r.input + r.output}),
            "{g}"
        );
    }
    for (leaf, before) in &leaves {
        assert_eq!(&leaf_bytes(leaf), before, "the report changes no byte");
    }
}

/// Listing a pair changes no identity a paid via-brokkr product binds. A
/// family's contract identity is `swarmail-nested-pin/1` over the CLI pin,
/// the driver's bytes, version and platform and the family's driver flags,
/// and nothing else: recomputed here from the selection's own fields, it
/// equals what the coordinator derives, while the switch decision for the
/// very same selection differs between the shipped (empty) table and a
/// synthetic one listing the pair. The recipe itself is frozen by a fixed
/// literal under the 0.17.0 release.
#[test]
fn listing_a_pair_changes_no_contract_identity() {
    let recipe = |cli: &str, release: &str, effort: &str, sandbox: &str| {
        swarmail_evals::provenance::sha256(
            format!(
                "swarmail-nested-pin/1\ncli {cli}\ndriver {release} {} {}\neffort {effort}\nsandbox {sandbox}\n",
                wrappers::DRIVER_VERSION,
                wrappers::DRIVER_PLATFORM,
            )
            .as_bytes(),
        )
    };
    assert_eq!(
        (wrappers::DRIVER_VERSION, wrappers::DRIVER_PLATFORM),
        ("0.17.0", "linux-x86_64")
    );
    assert_eq!(
        recipe(
            &"a1".repeat(32),
            wrappers::DRIVER_RELEASE_SHA256,
            "medium",
            "-"
        ),
        "ad2c1d15f38e6a7b8a9a8fd8402d2a2162a52e4d2c66cc3d91f65ee7c73080bb"
    );
    for (family, model) in nested::CASES {
        let n = Nested::new(family, model);
        let selection: Value =
            serde_json::from_slice(&std::fs::read(&n.c.manifest).unwrap()).unwrap();
        let selected = &selection["families"][family];
        let pin = &selected["nested"];
        let expected = recipe(
            selected["cli_sha256"].as_str().unwrap(),
            pin["driver_sha256"].as_str().unwrap(),
            pin["effort"].as_str().unwrap_or("-"),
            pin["codex_sandbox"].as_str().unwrap_or("-"),
        );
        let live = wrappers::contract_identity(&n.c.manifest, family, true).unwrap();
        assert_eq!(live, expected, "{family}");
        let direct: W = serde_json::from_value(selected["profile"].clone()).unwrap();
        let listed = [(direct.via(), wrappers::DRIVER_VERSION)];
        assert!(!t::nested::launch_admitted(direct), "{family}");
        assert!(
            t::nested::launch_admitted_in(&listed, direct, wrappers::DRIVER_VERSION),
            "{family}"
        );
        assert_eq!(
            wrappers::contract_identity(&n.c.manifest, family, true).unwrap(),
            live,
            "{family}"
        );
    }
}
