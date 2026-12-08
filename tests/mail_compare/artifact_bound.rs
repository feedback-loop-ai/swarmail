//! The artifact bound of a whole-run collection (issue #437): the fixed
//! bound sized for conforming runs only, its derivation from the committed
//! plans and the producers' row widths, the seal's and admission's
//! refusal at it, and the whole-run collect loop's stop between launches.
//! A conforming run is one in which every visible row is a mail the run
//! sent; the bound is not a proof for any other run. #438 asked how such a
//! run is measured; on 2026-12-08 the operator ruled option 1, "Leave it:
//! such a run fails at sealing, as now" (0132's addendum of that date).
//!
//! Nothing here writes hundreds of MiB: the boundaries are proved at
//! in-code limits (`finalize_within`, `admit_within`, `run_within`) and the
//! real constant only through a sparse file, whose length is refused before
//! a byte of it is read.

use super::*;

const MIB_128: u64 = 128 << 20;

/// The failed protocol v3 collection's receipt, as committed.
const RECEIPT: &str = include_str!("../../specs/artifact-bound/failed-run-2026-12-06/RECEIPT.md");

fn stated_and_sends(p: &Protocol) -> (u128, u128) {
    let planned = runner::plan(p);
    let stated = planned.iter().filter_map(|e| e.rows).map(u128::from).sum();
    let sends = planned
        .iter()
        .filter(|e| e.phase == Phase::Send)
        .filter_map(|e| e.rows)
        .map(u128::from)
        .sum();
    (stated, sends)
}

#[test]
fn the_bound_is_protocol_v3s_conforming_size_rounded_up_to_128_mib() {
    let v3 = Protocol::parse(PROTOCOL_V3).unwrap();
    let (stated, sends) = stated_and_sends(&v3);
    assert_eq!((stated, sends), (1_018_896, 1_008_000));
    let planned = runner::plan(&v3);
    let estimate = records::conforming_samples_bytes(&planned);
    assert_eq!(records::CONFORMING_ROW_BYTES, 768);
    assert_eq!(
        estimate,
        (stated + sends) * u128::from(records::CONFORMING_ROW_BYTES)
    );
    assert_eq!(estimate, 1_556_656_128);
    // Rounded up to the next 128 MiB, and nothing more.
    let rounded = estimate.div_ceil(u128::from(MIB_128)) * u128::from(MIB_128);
    assert_eq!(rounded, u128::from(records::MAX_ARTIFACT_BYTES));
    assert_eq!(records::MAX_ARTIFACT_BYTES, 1536 << 20);
    assert_eq!(records::MAX_ARTIFACT_BYTES, 1_610_612_736);
    assert_eq!(
        u128::from(records::MAX_ARTIFACT_BYTES) - estimate,
        53_956_608
    );
    // v3's plan fits; it would fit exactly at its own estimate (equality
    // fits) and not one byte below it.
    records::conforming_plan_fits(&planned, records::MAX_ARTIFACT_BYTES).unwrap();
    records::conforming_plan_fits(&planned, estimate as u64).unwrap();
    let why = records::conforming_plan_fits(&planned, estimate as u64 - 1).unwrap_err();
    for want in [
        "blocked prerequisite",
        "samples.jsonl",
        "1556656128 bytes",
        "for a conforming run only",
        "artifact bound of 1556656127 bytes",
    ] {
        assert!(why.contains(want), "{want:?} in {why}");
    }
}

#[test]
fn every_other_committed_whole_run_plan_is_smaller_than_v3s() {
    let v3 =
        records::conforming_samples_bytes(&runner::plan(&Protocol::parse(PROTOCOL_V3).unwrap()));
    let v2 = Protocol::parse(PROTOCOL).unwrap();
    assert_eq!(stated_and_sends(&v2), (382_086, 378_000));
    let others: [(&str, &[u8]); 8] = [
        ("v2", PROTOCOL),
        (
            "draft-2",
            include_bytes!("../../docs/evals/history/2026-10-28-protocol.draft-2.json"),
        ),
        (
            "draft-3",
            include_bytes!("../../docs/evals/history/2026-10-29-protocol.draft-3.json"),
        ),
        // Protocol 4 is collected in chunks; its whole plan is smaller still.
        ("v4", ACTIVE_PROTOCOL),
        ("swarmail smoke", SMOKE),
        ("three-target smoke", THREE),
        (
            "eight-target smoke",
            include_bytes!("eight-target-smoke.json"),
        ),
        ("v4 smoke", include_bytes!("v4-smoke.json")),
    ];
    for (name, bytes) in others {
        let p = Protocol::parse(bytes).unwrap();
        let e = records::conforming_samples_bytes(&runner::plan(&p));
        assert!(e < v3, "{name}: {e} is not below v3's {v3}");
        records::conforming_plan_fits(&runner::plan(&p), records::MAX_ARTIFACT_BYTES).unwrap();
    }
    let smoke_rows = |b: &[u8]| {
        let (s, n) = stated_and_sends(&Protocol::parse(b).unwrap());
        s + n
    };
    assert_eq!(smoke_rows(SMOKE), 66);
    assert_eq!(smoke_rows(THREE), 1_926);
    assert_eq!(smoke_rows(include_bytes!("eight-target-smoke.json")), 392);
}

#[test]
fn the_failed_v3_receipt_is_conforming_and_under_the_estimate_not_reproduced() {
    // Recorded facts of one failed run (the committed receipt), not a
    // comparison result and not a reproduction of that run.
    let stated: u128 = 1_018_896;
    let sends: u128 = 1_008_000;
    let visible_written: u128 = 748_073;
    let rows_written: u128 = 1_766_969;
    let bytes_written: u128 = 673_805_342;
    for figure in [
        "1,018,896",
        "1,008,000",
        "748,073",
        "1,766,969",
        "673,805,342",
        "426",
    ] {
        assert!(RECEIPT.contains(figure), "the receipt records {figure}");
    }
    let v3 = Protocol::parse(PROTOCOL_V3).unwrap();
    assert_eq!(stated_and_sends(&v3), (stated, sends));
    // Every stated row was written, and the rest were visible rows.
    assert_eq!(stated + visible_written, rows_written);
    // Conforming: no more visible rows than sends.
    assert!(visible_written <= sends);
    let estimate = records::conforming_samples_bytes(&runner::plan(&v3));
    assert_eq!(
        estimate,
        (stated + sends) * u128::from(records::CONFORMING_ROW_BYTES)
    );
    assert!(bytes_written <= estimate);
    assert!(bytes_written > 512 << 20, "it outgrew the old bound");
    assert!(bytes_written <= u128::from(records::MAX_ARTIFACT_BYTES));
}

/// A whole-run row (protocols 1 to 3) with every field at its producer's
/// widest: 64-byte names, the largest numbers and the given strings. The
/// protocol 4 wait fields (`expected`, `unrelated`, `cause`) are absent: the
/// driver sets them only on protocol 4 (`observe`'s `facts`), whose chunks
/// are sealed on their own and are not what the allowance sizes.
fn widest(target: TargetKind, phase: Phase, outcome: &str, token: &str, reason: &str) -> Row {
    Row {
        row_version: records::ROW_VERSION,
        run_id: "r".repeat(64),
        target,
        profile: "p".repeat(64),
        repetition: u32::MAX,
        phase,
        sample: u32::MAX,
        token: Some(token.to_owned()),
        outcome: outcome.to_owned(),
        reason: Some(reason.to_owned()),
        code: Some(u16::MAX),
        invoked_ns: Some(u64::MAX),
        start_ns: Some(u64::MAX),
        ack_ns: Some(u64::MAX),
        observed_ns: Some(u64::MAX),
        occurrences: Some(u64::MAX),
        fidelity_ok: Some(false),
        requests: Some(u64::MAX),
        expected: None,
        unrelated: None,
        cause: None,
    }
}

fn serialized_len(r: &Row) -> u64 {
    // RunDir::append's own line: the serializer's bytes and a newline.
    serde_json::to_vec(r).unwrap().len() as u64 + 1
}

/// The JSON bytes `s` takes as a row's string value, quotes and escapes
/// included.
fn json_len(s: &str) -> usize {
    serde_json::to_string(s).unwrap().len()
}

/// The widest of `candidates` as a row writes it: escaped JSON length.
fn widest_of(candidates: &[String]) -> &str {
    candidates
        .iter()
        .max_by_key(|s| json_len(s))
        .expect("a non-empty vocabulary")
}

/// Every reason and every outcome a whole-run row (protocols 1 to 3) can be
/// written with, taken from the producers' own lists and composed by the
/// production writers themselves, never copied here (issue #441):
///
/// - the runner's own words (`runner::reasons::ALL`) and a cause's
///   (`runner::Cause::REASONS`, written by protocol 4 only; kept as a
///   conservative input);
/// - a wire error's (`wire::WireError::REASONS`): a verification listing's
///   and a native wait's failure, and a poll's transport failure, which
///   forwards the wire label;
/// - a poll's tool error (`mcp::ToolError::FIXED` and `BUDGETS`): the
///   driver's poll writes only `operation deadline` and transport labels;
///   the adapter-only labels are kept as a conservative input;
/// - every send disposition (`wire::Disposition::PHASES`, `OWN_REASONS` and
///   the wire errors) through `runner::fill`, and a wait's failed send
///   through `runner::fill` then `runner::send_failed`;
/// - every connect failure through `runner::connect_failure`, with and
///   without a reply code, and `runner::connect_reason`.
///
/// Every outcome a writer here produced must be one of
/// `runner::outcomes::ALL`, which is the outcome vocabulary returned.
fn whole_run_vocabulary() -> (Vec<String>, Vec<String>) {
    use runner::outcomes;
    use wire::{Disposition, WireError};
    assert_eq!(
        WireError::ALL.map(WireError::reason),
        WireError::REASONS,
        "every wire error, in its list's order"
    );
    let lists: [&[&str]; 7] = [
        &runner::reasons::ALL,
        &runner::Cause::REASONS,
        &WireError::REASONS,
        &Disposition::OWN_REASONS,
        &Disposition::PHASES,
        &mcp::ToolError::FIXED,
        &mcp::ToolError::BUDGETS,
    ];
    let mut reasons: Vec<String> = lists
        .iter()
        .flat_map(|l| l.iter().map(|s| (*s).to_owned()))
        .collect();
    let mut written: Vec<String> = Vec::new();
    let blank = || {
        runner::row(
            "r",
            TargetKind::Swarmail,
            "p",
            0,
            Phase::Send,
            0,
            outcomes::UNSTARTED,
        )
    };
    let mut keep = |r: &Row, reasons: &mut Vec<String>| {
        written.push(r.outcome.clone());
        reasons.extend(r.reason.clone());
    };
    for e in WireError::ALL {
        reasons.push(runner::connect_reason(e));
        for code in [0, u16::MAX] {
            let mut r = blank();
            runner::connect_failure(&mut r, code, e);
            keep(&r, &mut reasons);
        }
    }
    let mut dispositions = vec![Disposition::Accepted { code: u16::MAX }];
    for phase in Disposition::PHASES {
        dispositions.push(Disposition::Rejected {
            phase,
            code: u16::MAX,
        });
        for reason in WireError::REASONS {
            dispositions.push(Disposition::FailedBeforeTerminator { phase, reason });
        }
    }
    for reason in Disposition::OWN_REASONS
        .into_iter()
        .chain(WireError::REASONS)
    {
        dispositions.push(Disposition::Ambiguous { reason });
    }
    for d in &dispositions {
        let mut r = blank();
        let accepted = runner::fill(&mut r, d);
        keep(&r, &mut reasons);
        if !accepted {
            runner::send_failed(&mut r);
            keep(&r, &mut reasons);
        }
    }
    for o in &written {
        assert!(outcomes::ALL.contains(&o.as_str()), "{o} is not listed");
    }
    let outcomes = outcomes::ALL.iter().map(|s| (*s).to_owned()).collect();
    (reasons, outcomes)
}

#[test]
fn rows_at_the_producers_widest_fields_fit_the_row_allowance() {
    // The authored token at its widest: the run tag's digest, target,
    // profile and repetition tags at three digits, the largest index.
    let tag = format!("{}t9p999r999", "f".repeat(8));
    let token = wire::authored(1, &tag, u32::MAX, &[protocol::MessageKind::Plain]).token;
    assert!(token.starts_with("mc-") && token.len() <= 64, "{token}");
    // The widest reason and the widest outcome, each chosen on its own (a
    // row's fields are independent), with every other field at its widest
    // and every target and phase. A stream observation (protocol 4's best
    // wait only, by validation) never runs in a whole run.
    let (reasons, outcomes) = whole_run_vocabulary();
    let (reason, outcome) = (widest_of(&reasons), widest_of(&outcomes));
    let phases = [
        Phase::Send,
        Phase::Visible,
        Phase::Verified,
        Phase::Present,
        Phase::Future,
        Phase::Empty,
    ];
    let mut longest = 0;
    for target in TargetKind::ALL {
        for phase in phases {
            let n = serialized_len(&widest(target, phase, outcome, &token, reason));
            longest = longest.max(n);
        }
    }
    // Within the 768-byte allowance first, so a longer producer string is
    // diagnosed against the allowance itself; then under 700 bytes, the
    // derivation's figure.
    assert!(
        longest <= records::CONFORMING_ROW_BYTES,
        "the widest generated row is {longest} bytes, over the {}-byte row allowance \
         (reason {reason:?}, outcome {outcome:?})",
        records::CONFORMING_ROW_BYTES
    );
    assert!(longest < 700, "the widest generated row is {longest} bytes");
    const { assert!(700 <= records::CONFORMING_ROW_BYTES) };
    // The padded specimen of the derivation: a 64-byte token and a 64-byte
    // reason, the widest outcome and everything else at its widest stays
    // under 700 bytes; every listed reason is within the 64-byte budget.
    assert!(json_len(reason) <= 64 + 2, "{reason:?}");
    let specimen = widest(
        TargetKind::MailslurperSourceBuild,
        Phase::Verified,
        outcome,
        &"t".repeat(64),
        &"x".repeat(64),
    );
    let n = serialized_len(&specimen);
    assert!(n < 700, "the padded specimen is {n} bytes");
    // Each row stays far inside the reader's own row bound.
    const { assert!(records::CONFORMING_ROW_BYTES < records::MAX_ROW_BYTES as u64) };
}

/// A valid run directory, unsealed, whose largest artifact is
/// `samples.jsonl`: the tiny plan's sends and verification, and enough
/// visible rows to outgrow the manifest.
fn fixture(path: &Path) -> (records::RunDir, u64) {
    let p = tiny();
    let m = manifest(&p, "bound-run");
    let mut dir = records::RunDir::create(path, &m).unwrap();
    let profile = p.throughput[0].name.clone();
    let mk = |phase, sample, outcome: &str| {
        let mut r = runner::row(
            "bound-run",
            TargetKind::Swarmail,
            &profile,
            0,
            phase,
            sample,
            outcome,
        );
        r.code = Some(250);
        r.start_ns = Some(1);
        r
    };
    for i in 0..p.throughput[0].messages {
        dir.append(&mk(Phase::Send, i, "accepted")).unwrap();
    }
    for i in 0..64 {
        dir.append(&mk(Phase::Visible, i, "visible")).unwrap();
    }
    dir.append(&mk(Phase::Verified, 0, "verified")).unwrap();
    dir.write_artifact("report.json", b"{}").unwrap();
    let len = std::fs::metadata(path.join("samples.jsonl")).unwrap().len();
    let manifest_len = std::fs::metadata(path.join("manifest.json")).unwrap().len();
    assert!(len > manifest_len, "samples.jsonl is the largest artifact");
    (dir, len)
}

fn names_samples(why: &str, len: u64, limit: u64) -> bool {
    why.contains(&format!(
        "samples.jsonl: {len} bytes, larger than the artifact bound of {limit} bytes"
    ))
}

#[test]
fn a_run_at_or_under_the_bound_seals_and_admits_and_one_over_refuses_by_name() {
    let root = tempfile::tempdir().unwrap();
    // One byte under, and equality: both seal and admit.
    for (name, slack) in [("under", 1u64), ("equal", 0)] {
        let path = root.path().join(name);
        let (dir, len) = fixture(&path);
        let sealed = dir.finalize_within(true, len + slack).expect("it seals");
        records::admit_within(&sealed, len + slack).expect("it admits");
        records::admit_within(&sealed, len).expect("equality admits");
        // The same independently valid seal, admitted against a bound one
        // byte below its samples, refuses by name.
        let why = records::admit_within(&sealed, len - 1).unwrap_err();
        assert!(names_samples(&why, len, len - 1), "{why}");
    }
    // One byte over: the seal refuses by name, no index appears and the
    // rows stay as written.
    let path = root.path().join("over");
    let (dir, len) = fixture(&path);
    let before = std::fs::read(path.join("samples.jsonl")).unwrap();
    let why = dir.finalize_within(true, len - 1).unwrap_err();
    assert!(names_samples(&why, len, len - 1), "{why}");
    assert!(!path.join("index.json").exists());
    assert_eq!(std::fs::read(path.join("samples.jsonl")).unwrap(), before);
    assert!(records::admit(&path).unwrap_err().contains("incomplete"));
}

#[test]
fn the_real_bound_refuses_one_byte_over_at_seal_and_admission_before_reading() {
    // A sparse samples.jsonl one byte over the real constant: its length is
    // refused before a byte of it is read, so nothing is allocated.
    let root = tempfile::tempdir().unwrap();
    let (max, over) = (records::MAX_ARTIFACT_BYTES, records::MAX_ARTIFACT_BYTES + 1);
    let grow = |p: &Path| {
        std::fs::OpenOptions::new()
            .write(true)
            .open(p.join("samples.jsonl"))
            .unwrap()
            .set_len(over)
            .unwrap();
    };
    let path = root.path().join("seal");
    let (dir, _) = fixture(&path);
    grow(&path);
    let why = dir.finalize(true).unwrap_err();
    assert!(names_samples(&why, over, max), "{why}");
    assert!(!path.join("index.json").exists());
    // A valid sealed run whose samples.jsonl then grows past the bound.
    let path = root.path().join("admit");
    let (dir, _) = fixture(&path);
    let sealed = dir
        .finalize(true)
        .expect("the small run seals at the real bound");
    records::admit(&sealed).expect("and admits");
    grow(&sealed);
    let why = records::admit(&sealed).unwrap_err();
    assert!(names_samples(&why, over, max), "{why}");
}

#[test]
fn the_between_launch_check_reads_the_length_only_and_equality_fits() {
    let root = tempfile::tempdir().unwrap();
    let run = root.path().join("run");
    let (_dir, len) = fixture(&run);
    records::samples_within(&run, len).unwrap();
    records::samples_within(&run, len + 1).unwrap();
    let why = records::samples_within(&run, len - 1).unwrap_err();
    assert!(
        why.contains(&format!(
            "samples.jsonl: {len} bytes, above the artifact bound of {} bytes",
            len - 1
        )),
        "{why}"
    );
    let why = records::samples_within(&root.path().join("absent"), 0).unwrap_err();
    assert!(why.starts_with("samples.jsonl: "), "{why}");
}

/// `p` against the real binary into `root/out`, in `mode`, with the
/// collect loop's bound at `limit`.
async fn run_limited(
    p: Protocol,
    root: &Path,
    mode: &str,
    limit: u64,
) -> (runner::Verdict, runner::Lifecycle, Option<PathBuf>) {
    let mut m = manifest(&p, "bound-loop");
    m.mode = mode.into();
    let cfg = runner::Config {
        manifest: m,
        specs: [(
            TargetKind::Swarmail,
            swarmail_spec(targets::swarmail_template(0)),
        )]
        .into(),
        output: root.join("out"),
        scratch: root.join("s"),
        protocol: p,
        keepers: targets::Keepers::default(),
    };
    std::fs::create_dir(root.join("s")).unwrap();
    runner::run_within(cfg, wire::Clock(Instant::now()), limit).await
}

/// Two throughput jobs, no warmup, no waits: the smallest two-launch plan.
fn two_jobs() -> Protocol {
    let mut v = json(SMOKE);
    let mut a = v["throughput"][1].clone();
    a["messages"] = 4.into();
    a["warmup_messages"] = 0.into();
    let mut b = a.clone();
    b["name"] = "smoke-c4-fresh-b".into();
    v["throughput"] = serde_json::json!([a, b]);
    v["waits"] = serde_json::json!([]);
    protocol_from(v).unwrap()
}

#[tokio::test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "bind ownership is read from /proc (Linux)"
)]
async fn a_collection_over_the_bound_stops_after_the_crossing_launch_with_cleanup_proved() {
    // Two jobs, a one-byte bound: the first launch's rows cross it, and the
    // run stops before the second launch, through the infrastructure path.
    let root = tempfile::tempdir().unwrap();
    let (verdict, life, sealed) = run_limited(two_jobs(), root.path(), "collect", 1).await;
    let runner::Verdict::Infrastructure(why) = &verdict else {
        panic!("{verdict:?}");
    };
    assert!(
        why.contains("samples.jsonl") && why.contains("artifact bound of 1 bytes"),
        "{why}"
    );
    assert_eq!(verdict.exit_code(), 2);
    assert!(sealed.is_none());
    assert_eq!(life.launches.len(), 1, "no launch after the crossing one");
    assert_eq!(life.cleanups.len(), 1);
    assert!(life.cleanups.iter().all(targets::CleanupFacts::proved));
    let out = root.path().join("out");
    assert!(!out.join("index.json").exists());
    assert!(!out.join("report.json").exists());
    // The crossing job's rows stay, whole: its four sends and its
    // verification, under the first profile only.
    let text = std::fs::read_to_string(out.join("samples.jsonl")).unwrap();
    let rows: Vec<Row> = text
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert!(rows.iter().all(|r| r.profile == "smoke-c4-fresh"));
    assert_eq!(rows.iter().filter(|r| r.phase == Phase::Send).count(), 4);
    assert_eq!(
        rows.iter().filter(|r| r.phase == Phase::Verified).count(),
        1
    );
    assert!(records::admit(&out).unwrap_err().contains("incomplete"));

    // A single, final job: the stop comes before the report is read.
    let root = tempfile::tempdir().unwrap();
    let (verdict, life, sealed) = run_limited(tiny(), root.path(), "collect", 1).await;
    assert!(
        matches!(&verdict, runner::Verdict::Infrastructure(w) if w.contains("samples.jsonl")),
        "{verdict:?}"
    );
    assert!(sealed.is_none());
    assert_eq!((life.launches.len(), life.cleanups.len()), (1, 1));
    assert!(life.cleanups.iter().all(targets::CleanupFacts::proved));
    assert!(!root.path().join("out/report.json").exists());
    assert!(!root.path().join("out/index.json").exists());

    // At the real bound both jobs launch and the collection seals.
    let root = tempfile::tempdir().unwrap();
    let (verdict, life, sealed) = run_limited(
        two_jobs(),
        root.path(),
        "collect",
        records::MAX_ARTIFACT_BYTES,
    )
    .await;
    assert_eq!(verdict, runner::Verdict::Clean);
    assert_eq!(life.launches.len(), 2);
    records::admit(&sealed.unwrap()).unwrap();

    // A smoke run is not held to the loop's check.
    let root = tempfile::tempdir().unwrap();
    let (verdict, life, sealed) = run_limited(two_jobs(), root.path(), "smoke", 1).await;
    assert_eq!(verdict, runner::Verdict::Clean);
    assert_eq!(life.launches.len(), 2);
    assert!(sealed.is_some());
}

// ---- the driver's preparation order, gate-run (issue #441) ----------------
//
// `prepare::output_and_scratch` is the one function the driver's
// `prepare_for` calls to order the existing-output refusal, the whole-run
// size refusal, a chunk's host preparation and the scratch's creation. This
// proof drives that same function with real paths on disk, offline, with no
// launch and no built driver: it turns red if the size refusal is deleted,
// moved after scratch is created, applied to a chunk or moved before the
// existing-output refusal.

/// What the chunk's host preparation answers here: proof that the chunk got
/// as far as its host, past every refusal before it, and no further.
const HOST_ENTERED: &str = "host preparation entered (test witness)";

/// The shared preparation of `p` in `mode` for `chunk`, with `--output` and
/// `--scratch` as given; the host preparation answers [`HOST_ENTERED`].
fn prepare_paths(
    p: &Protocol,
    mode: &str,
    chunk: Option<&runner::Chunk>,
    output: &Path,
    scratch: &Path,
) -> Result<prepare::Prepared, String> {
    let args: Vec<String> = ["--output", "--scratch"]
        .into_iter()
        .zip([output, scratch])
        .flat_map(|(k, v)| [k.to_owned(), v.display().to_string()])
        .collect();
    let f = runner::flags(&args).unwrap();
    let mut specs = std::collections::BTreeMap::new();
    prepare::output_and_scratch(&f, p, mode, chunk, &mut specs, |_| {
        Err(HOST_ENTERED.to_owned())
    })
}

/// A directory holding one file, `sentinel`, and what it holds.
fn sentinel_dir(d: &Path) {
    std::fs::create_dir(d).unwrap();
    std::fs::write(d.join("sentinel"), b"untouched").unwrap();
}

/// `d` holds exactly its sentinel, byte for byte.
fn sentinel_untouched(d: &Path) {
    let names: Vec<_> = std::fs::read_dir(d)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(names, ["sentinel"], "{}", d.display());
    assert_eq!(std::fs::read(d.join("sentinel")).unwrap(), b"untouched");
}

#[test]
fn the_shared_preparation_refuses_an_oversized_whole_run_after_output_and_before_scratch() {
    let tmp = tempfile::tempdir().unwrap();
    // The v3 history plan enlarged by one profile: validated, and past the
    // bound for a conforming run.
    let big = Protocol::parse(&std::fs::read(enlarged_v3(tmp.path(), 1)).unwrap()).unwrap();
    big.validate().unwrap();
    let estimate = records::conforming_samples_bytes(&runner::plan(&big));
    assert!(estimate > u128::from(records::MAX_ARTIFACT_BYTES));

    // 1. Fresh paths: the size refusal, and neither path made. Read before
    // the temporary directory is torn down.
    let (out, scratch) = (tmp.path().join("out1"), tmp.path().join("scratch1"));
    let Err(why) = prepare_paths(&big, "collect", None, &out, &scratch) else {
        panic!("an oversized whole-run collection was prepared");
    };
    for want in [
        "blocked prerequisite: samples.jsonl".to_owned(),
        format!("estimated at {estimate} bytes for a conforming run only"),
        format!("artifact bound of {} bytes", records::MAX_ARTIFACT_BYTES),
    ] {
        assert!(why.contains(&want), "{want:?} in {why}");
    }
    assert!(
        !scratch.exists(),
        "scratch was made before the size refusal"
    );
    assert!(!out.exists(), "output was made");

    // 2. An existing output refuses first: the size check is not reached,
    // the output keeps exactly its entries and bytes, no scratch is made.
    let (out, scratch) = (tmp.path().join("out2"), tmp.path().join("scratch2"));
    sentinel_dir(&out);
    let why = prepare_paths(&big, "collect", None, &out, &scratch)
        .err()
        .unwrap();
    assert!(
        why.starts_with("--output already exists") && !why.contains("samples.jsonl"),
        "{why}"
    );
    sentinel_untouched(&out);
    assert!(!scratch.exists());

    // 3. A smoke run of the same plan is not held to the bound: it reaches
    // the scratch's creation.
    let (out, scratch) = (tmp.path().join("out3"), tmp.path().join("scratch3"));
    let made = prepare_paths(&big, "smoke", None, &out, &scratch).unwrap();
    assert!(made.whole.is_none() && made.scope.is_none());
    assert!(scratch.is_dir() && !out.exists());
}

#[test]
fn the_shared_preparation_passes_a_fitting_whole_run_to_the_scratch_refusal() {
    let tmp = tempfile::tempdir().unwrap();
    let v3 = Protocol::parse(PROTOCOL_V3).unwrap();
    v3.validate().unwrap();
    // An existing scratch: v3's conforming size fits, so the run passes the
    // size check and the scratch refusal wins; the sentinel stays and no
    // output appears.
    let (out, scratch) = (tmp.path().join("out1"), tmp.path().join("scratch1"));
    sentinel_dir(&scratch);
    let why = prepare_paths(&v3, "collect", None, &out, &scratch)
        .err()
        .unwrap();
    assert!(
        why.starts_with("--scratch must be a new directory") && !why.contains("samples.jsonl"),
        "{why}"
    );
    sentinel_untouched(&scratch);
    assert!(!out.exists());

    // Fresh paths: the checked plan is the manifest's, the scratch is a new
    // mode-0700 directory, the output is left for the run, and the host is
    // never prepared for a whole run.
    let (out, scratch) = (tmp.path().join("out2"), tmp.path().join("scratch2"));
    let made = prepare_paths(&v3, "collect", None, &out, &scratch).unwrap();
    assert_eq!(made.whole, Some(runner::plan(&v3)));
    assert!(made.scope.is_none());
    assert_eq!(
        (made.output, made.scratch.clone()),
        (out.clone(), scratch.clone())
    );
    let mode = std::fs::metadata(&scratch).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o700);
    assert!(!out.exists());
}

#[test]
fn a_chunk_is_never_held_to_the_whole_run_refusal_and_reaches_its_host_first() {
    let tmp = tempfile::tempdir().unwrap();
    // A real protocol 4 cost coordinate, validated, then enlarged in memory
    // past validation (an internal input, not an admissible protocol): both
    // the whole plan's and the chunk's own conforming estimates exceed the
    // bound, so checking either would refuse.
    let mut p = Protocol::parse(ACTIVE_PROTOCOL).unwrap();
    p.validate().unwrap();
    let chunk = runner::Chunk::parse("cost.swarmail.r0", &p).unwrap();
    for t in &mut p.throughput {
        t.messages = 2_000_000;
    }
    let ceiling = u128::from(records::MAX_ARTIFACT_BYTES);
    assert!(records::conforming_samples_bytes(&runner::plan(&p)) > ceiling);
    assert!(records::conforming_samples_bytes(&runner::plan_chunk(&p, &chunk).0) > ceiling);
    for mode in ["collect", "smoke"] {
        let (out, scratch) = (
            tmp.path().join(format!("out-{mode}")),
            tmp.path().join(format!("scratch-{mode}")),
        );
        let why = prepare_paths(&p, mode, Some(&chunk), &out, &scratch)
            .err()
            .unwrap();
        assert_eq!(why, HOST_ENTERED, "{mode}");
        assert!(!out.exists() && !scratch.exists(), "{mode}");
    }
}

#[test]
fn a_prepared_chunk_hands_its_host_scope_to_every_spec_before_the_scratch_is_made() {
    let tmp = tempfile::tempdir().unwrap();
    let p = Protocol::parse(ACTIVE_PROTOCOL).unwrap();
    p.validate().unwrap();
    let chunk = runner::Chunk::parse("cost.swarmail.r0", &p).unwrap();
    let (out, scratch) = (tmp.path().join("out"), tmp.path().join("scratch"));
    let args: Vec<String> = ["--output", "--scratch"]
        .into_iter()
        .zip([&out, &scratch])
        .flat_map(|(k, v)| [k.to_owned(), v.display().to_string()])
        .collect();
    let f = runner::flags(&args).unwrap();
    // Two specs, neither with a scope yet. Their binaries are inert: the
    // preparation launches nothing.
    let mut specs = std::collections::BTreeMap::new();
    for kind in [TargetKind::Swarmail, TargetKind::Mailpit] {
        let spec = targets::LaunchSpec::new(kind, "/never/launched".into(), None, Vec::new());
        assert!(spec.extra.scope.is_none());
        specs.insert(kind, spec);
    }
    // The host preparation answers a scope here. It records where it was
    // asked to prepare and whether the scratch already existed: the scratch
    // is made only after the host is prepared.
    let mut asked = None;
    let made = prepare::output_and_scratch(&f, &p, "collect", Some(&chunk), &mut specs, |d| {
        asked = Some((d.to_path_buf(), scratch.exists()));
        Ok(resources::Scope::new(
            resources::host(),
            d.join("scope-never-made"),
            resources::Layout {
                target_cpus: vec![0, 1],
                idle_siblings: Vec::new(),
                client_cpus: vec![2],
                siblings_outside_set: Vec::new(),
            },
        ))
    })
    .unwrap();
    assert_eq!(asked, Some((tmp.path().to_path_buf(), false)));
    // Every spec holds the one scope the preparation returned, not a copy
    // and not none: dropping the adoption, or adopting before the host is
    // prepared, fails here.
    let scope = made.scope.expect("a chunk's scope");
    assert_eq!(specs.len(), 2);
    for (kind, spec) in &specs {
        let held = spec.extra.scope.as_ref();
        assert!(
            held.is_some_and(|s| std::sync::Arc::ptr_eq(s, &scope)),
            "{kind:?} did not adopt the chunk's scope"
        );
    }
    // A chunk has no whole-run plan; its scratch is new and private, and
    // nothing else was made: no output, and no scope directory.
    assert!(made.whole.is_none());
    let mode = std::fs::metadata(&scratch).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o700);
    assert!(!out.exists() && !tmp.path().join("scope-never-made").exists());
}

// ---- the driver's own collect preparation, through its CLI ---------------
//
// `v4::protocol_v3_collects_from_its_history_bytes_by_the_documents_route_up_to_launch`
// re-enacts the preparation as library calls; this proof drives the built
// driver itself (`run --mode collect`) with the v3 history pair and
// `--documents docs/evals`, up to and never past a launch. It proves the
// built executable; the order of the refusals is proved in the ordinary
// test gate by the `prepare::output_and_scratch` tests above, which drive
// the one function the driver calls (issue #441). Every binary path
// is inert (`/never/...`): a launch would fail, and none is reached. Run it
// by exact name with the driver from Cargo's artifact record:
//
//   cargo bench --locked --no-run --bench mail_compare --message-format=json
//   MAIL_COMPARE_BIN=<that executable> cargo test --locked --test mail_compare \
//     artifact_bound::the_driver_refuses_v3_collection_only_where_it_must_before_any_launch \
//     -- --ignored --exact --nocapture

const V3_HISTORY: &str = "docs/evals/history/2026-11-07-protocol.v3.json";
const V4_LOCK_HISTORY: &str = "docs/evals/history/2026-11-07-sources.lock.v4.json";

/// `mail_compare run --mode collect` for `protocol` with the v3 history
/// lock and `--documents docs/evals`; its exit code and stderr.
fn driver_collect(protocol: &Path, output: &Path, scratch: &Path) -> (i32, String) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let bin = std::env::var_os("MAIL_COMPARE_BIN").expect("MAIL_COMPARE_BIN names the driver");
    let p = Protocol::parse(&std::fs::read(protocol).unwrap()).unwrap();
    let mut cmd = std::process::Command::new(bin);
    cmd.current_dir(root)
        .args(["run", "--mode", "collect", "--protocol"])
        .arg(protocol)
        .arg("--sources")
        .arg(root.join(V4_LOCK_HISTORY))
        .arg("--documents")
        .arg(root.join("docs/evals"))
        .arg("--output")
        .arg(output)
        .arg("--scratch")
        .arg(scratch)
        .args(["--run-id", "bound-cli", "--bin", "swarmail=/never/swarmail"]);
    for t in protocol::declared_competitors(&p) {
        cmd.args(["--bin", &format!("{t}=/never/{t}")]);
    }
    cmd.args([
        "--runtime",
        "greenmail=/never/jre",
        "--runtime",
        "alkemio-mailslurper=/never/musl",
    ]);
    let out = cmd.output().unwrap();
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    eprintln!("exit {:?}: {}", out.status.code(), err.trim_end());
    (out.status.code().unwrap_or(-1), err)
}

/// The v3 history bytes with `extra` more throughput profiles, each a
/// uniquely named copy of its first: an otherwise valid plan that cannot
/// fit the bound for a conforming run.
fn enlarged_v3(dir: &Path, extra: usize) -> PathBuf {
    let mut v = json(PROTOCOL_V3);
    let first = v["throughput"][0].clone();
    let list = v["throughput"].as_array_mut().unwrap();
    for i in 0..extra {
        let mut t = first.clone();
        t["name"] = format!("throughput-c1-fresh-x{i}").into();
        list.push(t);
    }
    let path = dir.join("enlarged-v3.json");
    std::fs::write(&path, serde_json::to_vec_pretty(&v).unwrap()).unwrap();
    path
}

#[test]
#[ignore = "driver proof: needs MAIL_COMPARE_BIN, the built mail_compare bench executable"]
fn the_driver_refuses_v3_collection_only_where_it_must_before_any_launch() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let v3 = root.join(V3_HISTORY);
    let tmp = tempfile::tempdir().unwrap();
    let sentinel = |d: &Path| {
        std::fs::create_dir(d).unwrap();
        std::fs::write(d.join("sentinel"), b"untouched").unwrap();
    };
    let untouched = |d: &Path| {
        assert_eq!(std::fs::read(d.join("sentinel")).unwrap(), b"untouched");
        assert_eq!(std::fs::read_dir(d).unwrap().count(), 1, "{}", d.display());
    };

    // 1. The v3 history pair by the documents route reaches the existing
    // output refusal: nothing before it refuses, scratch is never made.
    let (out, scratch) = (tmp.path().join("out1"), tmp.path().join("scratch1"));
    sentinel(&out);
    let (code, err) = driver_collect(&v3, &out, &scratch);
    assert_eq!(code, 2);
    assert!(
        err.contains("refused before launch: --output already exists"),
        "{err}"
    );
    untouched(&out);
    assert!(!scratch.exists());

    // 2. With a fresh output it passes the size check under the new bound
    // and reaches the later scratch refusal: v3's conforming size fits.
    let (out, scratch) = (tmp.path().join("out2"), tmp.path().join("scratch2"));
    sentinel(&scratch);
    let (code, err) = driver_collect(&v3, &out, &scratch);
    assert_eq!(code, 2);
    assert!(!err.contains("samples.jsonl"), "{err}");
    assert!(
        err.contains("refused before launch: --scratch must be a new directory"),
        "{err}"
    );
    untouched(&scratch);
    assert!(!out.exists());

    // 3. An otherwise valid v3 plan enlarged past the bound: refused as a
    // blocked prerequisite naming samples.jsonl, the estimate and the bound,
    // with neither directory made and nothing launched.
    let big = enlarged_v3(tmp.path(), 1);
    let p = Protocol::parse(&std::fs::read(&big).unwrap()).unwrap();
    let estimate = records::conforming_samples_bytes(&runner::plan(&p));
    assert!(estimate > u128::from(records::MAX_ARTIFACT_BYTES));
    let (out, scratch) = (tmp.path().join("out3"), tmp.path().join("scratch3"));
    let (code, err) = driver_collect(&big, &out, &scratch);
    assert_eq!(code, 2);
    for want in [
        "refused before launch: blocked prerequisite: samples.jsonl".to_owned(),
        format!("estimated at {estimate} bytes for a conforming run only"),
        format!("artifact bound of {} bytes", records::MAX_ARTIFACT_BYTES),
    ] {
        assert!(err.contains(&want), "{want:?} in {err}");
    }
    assert!(!out.exists() && !scratch.exists());

    // 4. Precedence: an existing output still refuses first.
    let (out, scratch) = (tmp.path().join("out4"), tmp.path().join("scratch4"));
    sentinel(&out);
    let (code, err) = driver_collect(&big, &out, &scratch);
    assert_eq!(code, 2);
    assert!(
        err.contains("--output already exists") && !err.contains("samples.jsonl"),
        "{err}"
    );
    untouched(&out);
    assert!(!scratch.exists());
}
