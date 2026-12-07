//! The write-up, `docs/evals/v3-2026-12-07.md`: its head, losses first and
//! the run's limits. The result sections are in `sections.rs`.

use std::fmt::Write;

use crate::derive::*;
use crate::markdown::table;

pub const PAGE: &str = "docs/evals/v3-2026-12-07.md";
pub const CELLS: &str = "docs/evals/v3-2026-12-07-cells.md";
pub const RECEIPT: &str = "specs/v3-publication/collection-2026-12-07/RECEIPT.md";
pub const RECEIPT_LINK: &str = "../../specs/v3-publication/collection-2026-12-07/RECEIPT.md";

/// The facts this page takes from the staging receipt and not from the
/// report: provenance and the host, each as the receipt words it. A test
/// finds every one in the receipt.
pub const RECEIPT_FACTS: [&str; 12] = [
    "\"admitted with 1772571 rows\"",
    "with the same driver executable, outside the wrapper: exit 0",
    "2026-12-07T12:25:58+02:00, wrapper exit 1, about 10 h 57 min",
    "2026-12-07T01:28:53+02:00 (the wrapper)",
    "The driver printed 214 workload-failure lines before the seal",
    "pinned to CPUs 0 to 31 of 128 logical CPUs",
    "siblings of those CPUs (64 to 95)",
    "read `powersave` when checked after the run",
    "28.71, 22.53, 18.70",
    "56.22, 34.50, 23.23",
    "pinned to CPUs 32 to 63 and 96 to 127",
    "under the driver's artifact bound of 1,536 MiB (1,610,612,736 bytes)",
];

/// The future-wait reading's band: a p50 at least the poll interval and
/// below the interval plus this fraction of it reads "at the interval".
pub const AT_INTERVAL: f64 = 0.1;

pub fn render(d: &Derived) -> String {
    let mut o = String::new();
    head_part(d, &mut o);
    losses_part(d, &mut o);
    crate::limits::limits_part(d, &mut o);
    crate::sections::targets_part(d, &mut o);
    crate::sections::method_part(d, &mut o);
    crate::sections::throughput_part(d, &mut o);
    crate::sections::latency_part(d, &mut o);
    crate::sections::inexact_part(d, &mut o);
    crate::limits::listings_part(d, &mut o);
    crate::sections::waits_part(d, &mut o);
    crate::sections::launches_part(d, &mut o);
    crate::sections::blocked_part(d, &mut o);
    crate::sections::reproduce_part(d, &mut o);
    o
}

pub fn code(s: &str) -> String {
    format!("`{s}`")
}

fn head_part(d: &Derived, o: &mut String) {
    let ev = &d.ev;
    let r = &ev.report;
    let m = &ev.manifest;
    let res = &ev.protocol["resources"];
    writeln!(o, "# Protocol v3 collection, 2026-12-07: throughput, stress and the common wait, nine targets\n").unwrap();
    writeln!(o, "This page publishes the admitted protocol v3 collection of 2026-12-07 (#491, part of #349). It is **raw measurement, not a claim**. It says what the report says of itself, and nothing more:\n").unwrap();
    let rows = vec![
        vec!["`evidence`".into(), format!("`{}`", r["evidence"])],
        vec![
            "`storage_profile`".into(),
            format!(
                "`{}`: each target keeps its own backend and cap (*Targets*, below)",
                s(&r["storage_profile"])
            ),
        ],
        vec![
            "`resource_profile`".into(),
            format!(
                "`{}`: the protocol declares {} CPUs and {} MiB per target with `enforced: {}`, and nothing enforced them",
                s(&r["resource_profile"]),
                u(&res["cpus"]),
                u(&res["memory_mib"]),
                res["enforced"]
            ),
        ],
        vec!["`claim.scope`".into(), code(s(&r["claim"]["scope"]))],
        vec!["`mode`".into(), code(s(&r["mode"]))],
    ];
    table(o, &["Report field".into(), "Value".into()], &rows);
    writeln!(o, "The report's `claim.statement`, verbatim:\n").unwrap();
    writeln!(o, "> {}\n", s(&r["claim"]["statement"])).unwrap();
    writeln!(o, "**Every figure on this page is an unenforced local measurement.** Protocol v3 enforces no resource budget, so each tool's figure includes whatever CPU and memory it took on the {}-CPU set the run was given, a set it shared with the driver, on a host shared with work the run did not control (*Limits* 1 to 3). Storage is unmatched: each target ran with its own backend and cap. No CPU time or memory was recorded, so nothing here is a cost to operate; the claim is throughput and observed visibility within the declared deadline, and nothing more.\n", u(&m["cpus"])).unwrap();
    writeln!(o, "These are protocol v3's figures, from one run. They are never merged with, averaged with or ranked against a figure of protocol v2 or of protocol v4 (0130; 0132 §13.3): the protocol v2 publication is [`throughput-2026-11-07.md`](throughput-2026-11-07.md) and the protocol v4 publication is [`v4-2026-12-06.md`](v4-2026-12-06.md), linked here and compared with nothing. This page changes nothing that the top-level README or [`docs/guide/benchmarks.md`](../guide/benchmarks.md) says; what the README may quote is a separate proposal (#490). Every send cell, wait aggregate, launch and blocked cell of the run is in the appendix, [`v3-2026-12-07-cells.md`](v3-2026-12-07-cells.md).\n").unwrap();
    run_part(d, o);
}

fn run_part(d: &Derived, o: &mut String) {
    let ev = &d.ev;
    let r = &ev.report;
    let m = &ev.manifest;
    writeln!(o, "## The run\n").unwrap();
    let planned = arr(&m["planned"]);
    let phases = ["send", "visible", "verified", "present", "future", "empty"];
    let plan = phases
        .iter()
        .map(|p| {
            format!(
                "{p} {}",
                planned.iter().filter(|e| s(&e["phase"]) == *p).count()
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    let stated: u64 = planned.iter().filter_map(|e| e["rows"].as_u64()).sum();
    let proved = d.launches.iter().filter(|l| l.proved()).count();
    let idx = crate::evidence::json("index.json");
    let samples = &idx["artifacts"]["samples.jsonl"];
    let rows = vec![
        vec![
            "Run".into(),
            format!(
                "`{}`, `mode: {}`, prelaunch `{}` (the manifest)",
                s(&m["run_id"]),
                s(&m["mode"]),
                s(&m["prelaunch_utc"])
            ),
        ],
        vec![
            "Protocol".into(),
            format!(
                "`{}`, status `{}`, sha256 `{}`, byte-identical to [`history/2026-11-07-protocol.v3.json`](history/2026-11-07-protocol.v3.json)",
                s(&m["protocol_id"]),
                s(&ev.protocol["status"]),
                s(&m["protocol_sha256"])
            ),
        ],
        vec![
            "Source lock".into(),
            format!(
                "lock v4, sha256 `{}`, byte-identical to [`history/2026-11-07-sources.lock.v4.json`](history/2026-11-07-sources.lock.v4.json)",
                s(&m["sources_sha256"])
            ),
        ],
        vec![
            "Candidate".into(),
            format!(
                "main `{}` (#485, #437's artifact bound), `candidate_dirty` {}",
                s(&m["candidate_commit"]),
                m["candidate_dirty"]
            ),
        ],
        vec![
            "Host (the manifest)".into(),
            format!(
                "{}, {}, kernel `{}`, `cpus` {}",
                s(&m["os"]),
                s(&m["arch"]),
                s(&m["kernel"]),
                u(&m["cpus"])
            ),
        ],
        vec![
            "Plan (the manifest)".into(),
            format!(
                "{} planned entries ({plan}); {} of them state a row count, {} rows in all; the visible phase's count is not known before its launch",
                planned.len(),
                planned.iter().filter(|e| e["rows"].is_u64()).count(),
                thousands(stated)
            ),
        ],
        vec![
            "Send cells".into(),
            format!(
                "{} measured targets × {} profiles × {} repetitions = {} cells in `report.json`'s `throughput`",
                ev.measured().len(),
                ev.profiles().len(),
                d.reps(),
                d.cells.len()
            ),
        ],
        vec![
            "Wait aggregates".into(),
            format!(
                "{} in `report.json`'s `waits`, one per measured target, each pooled over {} repetitions",
                d.waits.len(),
                d.reps()
            ),
        ],
        vec![
            "Blocked".into(),
            format!(
                "{}: {} blocked cells, no launch (*The blocked target*, below)",
                ev.blocked_targets()
                    .iter()
                    .map(|t| code(t))
                    .collect::<Vec<_>>()
                    .join(", "),
                d.blocked.len()
            ),
        ],
        vec![
            "Launches".into(),
            format!(
                "{} in `report.json`'s `launches`, {} cleanup receipts, {proved} of them proved: reaped, group gone, listeners closed, scratch removed, no forced kill",
                d.launches.len(),
                arr(&r["cleanups"]).len()
            ),
        ],
        vec![
            "Samples".into(),
            format!(
                "`samples.jsonl`, {} bytes, sha256 `{}` (`index.json`); the raw samples are not in the repository",
                thousands(u(&samples[1])),
                s(&samples[0])
            ),
        ],
        vec![
            "Admission".into(),
            format!(
                "admitted twice, 1,772,571 rows each time: the wrapper's `admit` printed {}; on 2026-12-07 the dispatcher ran `mail_compare admit` on the sealed directory against the protocol v3 history bytes, {}, with the same words. Against protocol v4 and against protocol v2 the same directory is refused, exit 2 ([staging receipt]({RECEIPT_LINK}))",
                RECEIPT_FACTS[0], RECEIPT_FACTS[1]
            ),
        ],
        vec![
            "Wrapper".into(),
            format!(
                "started {}, ended {}: sealed and admitted, with targets' own failures. {}, each a measured row of the report; no launch ended in an infrastructure failure, and the run was not resumed (staging receipt)",
                RECEIPT_FACTS[3], RECEIPT_FACTS[2], RECEIPT_FACTS[4]
            ),
        ],
    ];
    table(o, &["Fact".into(), "Value".into()], &rows);
    writeln!(o, "Protocol v3's first full collection, run `collect-20261206T001512Z-3911849`, could not be sealed and stays unpublished ([its receipt](../../specs/artifact-bound/failed-run-2026-12-06/RECEIPT.md)); run `{RUN}` is a new collection that reuses nothing from it.\n").unwrap();
}

/// The losses section: before every other result.
fn losses_part(d: &Derived, o: &mut String) {
    let losses = d.losses();
    let reps = d.reps();
    let n_prof = d.ev.profiles().len();
    writeln!(o, "## Losses first\n").unwrap();
    writeln!(o, "This section comes before every other result, by a rule and not by judgment. It is computed by the same derivation as every table below, from the same cells of run `{RUN}`. In each of the {n_prof} send profiles two figures are ranked, separately and higher first: accepted per second and verified per second. A target's figure in a profile is ranked only when all {reps} of its repetitions are exact and all {reps} carry the figure; a target that is not is never ranked against one that is, and its figures stay published beside its shortfalls. The ranked value is the median of the {reps} repetitions' figures, unrounded; a rank is one more than the number of ranked targets with a strictly greater median, so equal medians share a rank. Every ranked figure on which Swarmail's rank is not 1 is listed, and every Swarmail cell that is not exact. Send latency is not ranked; the figures on which Swarmail's is not the lowest are listed here as well.\n").unwrap();
    writeln!(o, "*Limits beside these figures:* every figure in this section is a median [min, max] over {reps} repetitions, an unenforced local measurement on a shared host (*Limits* 1 to 3); the spread between a target's {reps} repetitions is the only evidence on this page of how much the host moved it.\n").unwrap();
    let ranked_sw = |m: &str| {
        d.ranks
            .keys()
            .filter(|(_, t, mm)| t == SWARMAIL && mm == m)
            .count()
    };
    let total: usize = METRICS.iter().map(|m| ranked_sw(m)).sum();
    writeln!(
        o,
        "### Where Swarmail is not first: {} of {total} ranked figures\n",
        losses.len()
    )
    .unwrap();
    writeln!(o, "Run `{RUN}`, by metric: Swarmail's ranked figures (one per profile in which all {reps} of its repetitions are exact), and how many are not ranked first.\n").unwrap();
    let counts: Vec<Vec<String>> = METRICS
        .iter()
        .map(|m| {
            vec![
                metric_name(m).into(),
                losses.iter().filter(|l| l.metric == *m).count().to_string(),
                ranked_sw(m).to_string(),
            ]
        })
        .collect();
    table(
        o,
        &[
            "Metric".into(),
            "Swarmail not first".into(),
            "Swarmail figures ranked".into(),
        ],
        &counts,
    );
    if losses.is_empty() {
        writeln!(
            o,
            "None: Swarmail is ranked first on every ranked figure.\n"
        )
        .unwrap();
    } else {
        writeln!(o, "Run `{RUN}`. Messages per second, median [min, max] over {reps} repetitions of {} requested sends each; `#k of n` is Swarmail's rank among the n ranked targets.\n", thousands(d.cells[0].requested)).unwrap();
        let body: Vec<Vec<String>> = losses
            .iter()
            .map(|l| {
                vec![
                    code(&l.profile),
                    metric_name(l.metric).into(),
                    format!("{} (#{} of {})", l.swarmail, l.rank, l.of),
                    l.first.clone(),
                    l.first_targets
                        .iter()
                        .map(|t| code(t))
                        .collect::<Vec<_>>()
                        .join(", "),
                ]
            })
            .collect();
        table(
            o,
            &[
                "Profile".into(),
                "Metric".into(),
                "Swarmail".into(),
                "First".into(),
                "First is".into(),
            ],
            &body,
        );
    }
    crate::sections::latency_behind_part(d, o);
    let mine = d.cells.iter().filter(|c| c.target == SWARMAIL).count();
    let short = d.swarmail_inexact();
    writeln!(
        o,
        "### Swarmail cells that are not exact: {} of {mine}\n",
        short.len()
    )
    .unwrap();
    if short.is_empty() {
        writeln!(o, "None. All {mine} of Swarmail's send cells ({n_prof} profiles × {reps} repetitions) are exact: every requested send attempted and accepted, every accepted id visible once, nothing unexpected visible and no fidelity mismatch.\n").unwrap();
    } else {
        writeln!(o, "Run `{RUN}`, every Swarmail send cell that is not exact, with its shortfalls by the report's reconciliation fields:\n").unwrap();
        let body: Vec<Vec<String>> = short
            .iter()
            .map(|c| vec![code(&c.coord()), c.shortfalls().join("; ")])
            .collect();
        table(o, &["Cell".into(), "Shortfalls".into()], &body);
    }
    let w = d.wait(SWARMAIL);
    let wsf = w.shortfalls().len();
    writeln!(
        o,
        "Swarmail's wait aggregate, which is never ranked, has {wsf} {}: present {}, future {}, empty {}.\n",
        if wsf == 1 { "shortfall" } else { "shortfalls" },
        w.outcome_text("present"),
        w.outcome_text("future"),
        w.outcome_text("empty")
    )
    .unwrap();
    writeln!(o, "### Ranks and display precision\n").unwrap();
    writeln!(o, "{}\n", precision_note(d)).unwrap();
}

/// Ranked medians that print alike but rank apart, if any.
pub fn precision_note(d: &Derived) -> String {
    let mut alike = Vec::new();
    for p in d.ev.profile_names() {
        for m in METRICS {
            let ranked: Vec<&Group> = d
                .groups
                .iter()
                .filter(|g| g.profile == p && d.rank(g, m).is_some())
                .collect();
            for (i, a) in ranked.iter().enumerate() {
                for b in &ranked[i + 1..] {
                    let (x, y) = (a.spread(m).unwrap().med, b.spread(m).unwrap().med);
                    if num(x) == num(y) && x != y {
                        alike.push(format!(
                            "`{p}` {}: `{}` and `{}`",
                            metric_name(m),
                            a.target,
                            b.target
                        ));
                    }
                }
            }
        }
    }
    if alike.is_empty() {
        format!(
            "Figures print to three decimals (*Method*, below); ranks are taken on the unrounded medians. Of the {} ranked figures of run `{RUN}`, no two in the same profile and metric print alike while ranking apart, so every printed order is the ranked order.",
            d.ranks.len()
        )
    } else {
        format!(
            "Figures print to three decimals; ranks are taken on the unrounded medians. These ranked medians of run `{RUN}` print alike and rank apart: {}.",
            alike.join("; ")
        )
    }
}
