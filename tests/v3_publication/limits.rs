//! The run's limits, gathered near the top of the write-up, and the
//! listings section (#438) they point to. Every observation is computed
//! from the report when rendered.

use std::collections::BTreeMap;
use std::fmt::Write;

use crate::derive::*;
use crate::markdown::table;
use crate::page::{AT_INTERVAL, RECEIPT_FACTS, RECEIPT_LINK, code};

/// The common poll's interval: the protocol's budget, which every
/// target's observation uses.
pub fn interval_ms(ev: &Ev) -> f64 {
    let i = u(&ev.protocol["budgets"]["poll_interval_ms"]);
    for o in arr(&ev.wait_profile()["observation"]) {
        assert_eq!(s(&o["mode"]), "poll");
        assert_eq!(u(&o["interval_ms"]), i);
    }
    i as f64
}

/// Each target's future p50 against the interval: below it, at it (at
/// least the interval and below the interval plus [`AT_INTERVAL`] of it)
/// or above it.
pub fn future_classes(d: &Derived) -> BTreeMap<&'static str, Vec<&Wait>> {
    let i = interval_ms(&d.ev);
    let mut out: BTreeMap<&'static str, Vec<&Wait>> = BTreeMap::new();
    for w in &d.waits {
        let p50 = ms(w.future.q[0].expect("a future p50"));
        let class = if p50 < i {
            "below"
        } else if p50 < upper(i) {
            "at"
        } else {
            "above"
        };
        out.entry(class).or_default().push(w);
    }
    out
}

fn wait_figure(w: &Wait) -> String {
    let mut t = format!(
        "`{}` {} ms (future − ack p50 {} ms)",
        w.target,
        num(ms(w.future.q[0].unwrap())),
        num(ms(w.offset.q[0].unwrap()))
    );
    if w.short("future") > 0 {
        t.push_str(&format!(
            ", over {} successful observations of {}, beside {}",
            w.future.samples,
            w.planned["future"],
            w.shortfalls()
                .iter()
                .find(|x| x.starts_with("future"))
                .unwrap()
                .trim_start_matches("future ")
        ));
    }
    t
}

/// The band's upper end: the interval plus [`AT_INTERVAL`] of it.
pub fn upper(i: f64) -> f64 {
    i + i * AT_INTERVAL
}

/// The future-wait reading, by the stated rule, from the report.
pub fn future_reading(d: &Derived) -> String {
    let i = interval_ms(&d.ev);
    let c = future_classes(d);
    let part = |k: &str, name: &str| -> Option<String> {
        let ws = c.get(k)?;
        Some(format!(
            "{name}, {}: {}",
            ws.len(),
            ws.iter()
                .map(|w| wait_figure(w))
                .collect::<Vec<_>>()
                .join("; ")
        ))
    };
    let parts: Vec<String> = [
        ("at", "At the interval"),
        ("above", "Above it"),
        ("below", "Below it"),
    ]
    .iter()
    .filter_map(|(k, n)| part(k, n))
    .collect();
    format!(
        "Reading each target's pooled future p50 against the {} ms interval, by one rule (*at the interval*: at least {} ms and below {} ms), run `{RUN}` gives the following. {}.",
        num(i),
        num(i),
        num(upper(i)),
        parts.join(". ")
    )
}

/// The places `report.json` writes the landing directory as `{landing}`,
/// by target: the runtime members of a launch.
pub fn landing_places(ev: &Ev) -> BTreeMap<String, usize> {
    let mut out = BTreeMap::new();
    for l in arr(&ev.report["launches"]) {
        for m in arr(&l["members"]) {
            if s(&m[0]).contains("{landing}") {
                *out.entry(s(&l["target"]).to_owned()).or_default() += 1;
            }
        }
    }
    out
}

pub fn limits_part(d: &Derived, o: &mut String) {
    let ev = &d.ev;
    let res = &ev.protocol["resources"];
    let reps = d.reps();
    writeln!(o, "## Limits of this run\n").unwrap();
    writeln!(
        o,
        "Gathered here once; each result section below repeats the limits that touch its figures.\n"
    )
    .unwrap();
    writeln!(o, "1. **No resource budget was enforced.** Protocol v3 declares {} CPUs and {} MiB per target with `enforced: {}`; the report's profile is `{}`. A tool's figure includes whatever CPU and memory it took on the {}-CPU set the run was given, shared with the driver. No CPU time or memory was recorded.", u(&res["cpus"]), u(&res["memory_mib"]), res["enforced"], s(&ev.report["resource_profile"]), u(&ev.manifest["cpus"])).unwrap();
    writeln!(o, "2. **A shared host, its load known at two points only.** Unlike protocol v4's chunk ledger, nothing recorded the load during this run. The load average was {} (1, 5 and 15 minutes) when the wrapper started and {} when it ended, so the one-minute load is known only at the start (28.71) and at the end (56.22), and nothing in between. The spread between a cell's {reps} repetitions is the only evidence on this page of how much the host moved a figure, and it cannot separate a load effect from anything else that varied.", RECEIPT_FACTS[8], RECEIPT_FACTS[9]).unwrap();
    writeln!(o, "3. **CPU layout and governor.** The collection ran {}; the SMT {} were outside the set the run was given. For the whole run the dispatcher's own delivery runs and merge gates ran on the same host, {}; other sessions' work was not under the dispatcher's control and was not pinned away from the measurement CPUs. The frequency governor {}; it was not recorded during it ([staging receipt]({RECEIPT_LINK})).", RECEIPT_FACTS[5], RECEIPT_FACTS[6], RECEIPT_FACTS[10], RECEIPT_FACTS[7]).unwrap();
    writeln!(o, "4. **The wait is the common poll.** Every target is observed by the same client poll at the protocol's {} ms interval: a complete scan when the wait is invoked, then one scan {} ms after each completed scan, until the cutoff. It shows when a client polling that way first saw a mail. Where the scan before a mail's arrival had already completed, the next look comes one interval later, so the poll cannot show that target's own time from acknowledgement to visibility below about one interval. The report does not record which scan first saw a mail, so this page does not say why the two targets listed last read below the interval. The poll measures no native wait: Swarmail's own wait is not measured here. {} (*Waits*, below.)", num(interval_ms(ev)), num(interval_ms(ev)), future_reading(d)).unwrap();
    writeln!(o, "5. **Listings (#438, ruled 2026-12-08).** How a target that lists mail the run did not send, or whose own listing moves while it is read, is to be measured was the operator's open question (#438). On 2026-12-08 the operator chose its option 1, \"Leave it: such a run fails at sealing, as now.\" It leaves the driver as this run used it. {}. (*Listings*, below.)", listing_summary(d)).unwrap();
    let idx = crate::evidence::json("index.json");
    writeln!(o, "6. **The samples and the artifact bound.** The run's samples are {} bytes, under the driver's artifact bound of 1,536 MiB (1,610,612,736 bytes), and stay out of the repository ([staging receipt]({RECEIPT_LINK})).", thousands(u(&idx["artifacts"]["samples.jsonl"][1]))).unwrap();
    let lp = landing_places(ev);
    writeln!(o, "7. **The landing directory.** `report.json` and `reproduce.txt` write the host's landing directory as `{{landing}}`. In `report.json` it stands in {} places, the paths of launched runtime members ({}); `index.json` keeps the sealed report's digest (*Reproduce*, below).", lp.values().sum::<usize>(), lp.iter().map(|(t, n)| format!("`{t}` {n}")).collect::<Vec<_>>().join(", ")).unwrap();
    writeln!(o, "8. **Pooled waits and readiness readings.** The report gives one wait aggregate per target, pooled over {reps} repetitions, so no wait figure has a per-repetition spread. A launch carries `ready_ns`, a reading of the controller's monotonic clock when the launch was proved ready, not a duration: no per-launch start is recorded, so no startup time can be derived.\n").unwrap();
}

/// Send cells with a non-zero count of a field, by target.
pub fn with(d: &Derived, target: &str, field: &str) -> (usize, u64) {
    let cs: Vec<&Cell> = d
        .cells
        .iter()
        .filter(|c| c.target == target && c.field(field) > 0)
        .collect();
    (cs.len(), cs.iter().map(|c| c.field(field)).sum())
}

pub fn listing_summary(d: &Derived) -> String {
    let n = d.cells.len();
    let count = |f: &str| d.cells.iter().filter(|c| c.field(f) > 0).count();
    let missing: Vec<String> =
        d.ev.measured()
            .iter()
            .filter_map(|t| {
                let (k, _) = with(d, t, "missing");
                let all = d.cells.iter().filter(|c| &c.target == t).count();
                (k > 0).then(|| format!("`{t}` in {k} of its {all}"))
            })
            .collect();
    format!(
        "In this run's report, `unexpected_visible` is non-zero in {} of the {n} send cells and `duplicates` in {}; `missing_accepted` is non-zero in {} cells ({}), and `fidelity_mismatches` in {}. The report keeps no reason for an incomplete or changing listing, so a missing id or a wait error cannot show a moving listing, and this page does not say what caused either",
        count("unexpected visible"),
        count("duplicates"),
        count("missing"),
        missing.join(", "),
        count("fidelity")
    )
}

pub fn listings_part(d: &Derived, o: &mut String) {
    writeln!(o, "## Listings (#438)\n").unwrap();
    writeln!(o, "Issue #438 asked how a target that lists mail the run did not send, or whose own listing moves while it is read, is to be measured. On 2026-12-08 the operator ruled option 1, \"Leave it: such a run fails at sealing, as now\", which leaves the driver as this run used it. This section rules nothing and characterises no product beyond the cells: it gives, per target, what the report's reconciliation fields and wait outcomes show. {}.\n", listing_summary(d)).unwrap();
    writeln!(o, "Run `{RUN}`, per target: send cells with a non-zero count of each field, out of the target's {} send cells, with the count summed over them; and the target's wait outcomes other than the expected ones (*Waits*, below).\n", d.reps() * d.ev.profiles().len()).unwrap();
    let mut rows = Vec::new();
    for t in d.ev.measured() {
        let cell = |f: &str| {
            let (k, n) = with(d, &t, f);
            if k == 0 {
                "0".to_string()
            } else {
                format!("{k} ({} in all)", thousands(n))
            }
        };
        let w = d.wait(&t).shortfalls();
        rows.push(vec![
            code(&t),
            cell("unexpected visible"),
            cell("duplicates"),
            cell("missing"),
            cell("fidelity"),
            if w.is_empty() {
                "none".into()
            } else {
                w.join("; ")
            },
        ]);
    }
    table(
        o,
        &[
            "Target".into(),
            "Unexpected visible".into(),
            "Duplicates".into(),
            "Missing accepted".into(),
            "Fidelity mismatches".into(),
            "Wait outcomes not as expected".into(),
        ],
        &rows,
    );
    let fid: Vec<&Cell> = d.cells.iter().filter(|c| c.fidelity > 0).collect();
    writeln!(o, "Run `{RUN}`, the {} send cells with a fidelity mismatch, in report numbering (repetitions from r0), with every shortfall of the cell:\n", fid.len()).unwrap();
    let rows: Vec<Vec<String>> = fid
        .iter()
        .map(|c| {
            vec![
                code(&c.coord()),
                format!(
                    "{} of {}",
                    thousands(c.visible_unique),
                    thousands(c.accepted)
                ),
                c.shortfalls().join("; "),
            ]
        })
        .collect();
    table(
        o,
        &[
            "Cell".into(),
            "Visible of accepted".into(),
            "Shortfalls".into(),
        ],
        &rows,
    );
    writeln!(o, "Every send cell with a missing accepted id is in the appendix with its counts. How a target with such cells is to be measured is not decided here.\n").unwrap();
}
