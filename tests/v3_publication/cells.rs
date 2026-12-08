//! The appendix, `docs/evals/v3-2026-12-07-cells.md`: every send cell,
//! every planned wait coordinate and the aggregate it pools into, every
//! launch with its cleanup, and every blocked cell.

use std::fmt::Write;

use crate::derive::*;
use crate::markdown::table;
use crate::page::code;

fn dist_text(x: &Dist) -> String {
    format!("{} ({}, {})", x.ms_text(), x.samples, x.censored)
}

fn opt(x: Option<f64>) -> String {
    x.map(num).unwrap_or_else(|| "—".into())
}

pub fn render(d: &Derived) -> String {
    let mut o = String::new();
    let reps = d.reps();
    writeln!(o, "# Protocol v3 collection, 2026-12-07: every cell\n").unwrap();
    writeln!(o, "The appendix of [`v3-2026-12-07.md`](v3-2026-12-07.md): every send cell, wait coordinate, launch and blocked cell of run `{RUN}`, derived from the committed report and manifest by the same procedure as the page. It is raw measurement, not a claim (`\"evidence\": false`, the unmatched storage profile, the unenforced local resource profile). *Limits beside every figure here:* no resource budget was enforced, so a figure includes whatever CPU and memory the tool took on the shared 32-CPU set; the host's load is known only at the wrapper's start and end; the spread between a cell's repetitions is the only evidence of how much the host moved it; the wait is the common poll; and targets with missing or moving listings are measured as in this run, which the operator's ruling of 2026-12-08 leaves unchanged (#438, option 1). The page states each in full. Nothing here is ranked; ranks are on the page.\n").unwrap();
    writeln!(o, "## Send cells\n").unwrap();
    writeln!(o, "Coordinates are `target · profile · r<repetition>`, in report numbering (r0 to r{}). Refused is rejected plus failed before the terminator. Windows are in milliseconds; rates in messages per second; scheduling delay and send latency are the cell's nearest-rank p50 / p95 / p99 in milliseconds over its successful samples, with the samples and censored counts.\n", reps - 1).unwrap();
    for t in d.ev.measured() {
        let mine: Vec<&Cell> =
            d.ev.profile_names()
                .iter()
                .flat_map(|p| {
                    let mut v: Vec<&Cell> = d
                        .cells
                        .iter()
                        .filter(|c| &c.profile == p && c.target == t)
                        .collect();
                    v.sort_by_key(|c| c.rep);
                    v
                })
                .collect();
        writeln!(o, "### `{t}`: {} send cells\n", mine.len()).unwrap();
        writeln!(o, "Run `{RUN}`, target `{t}`: {} profiles × {reps} repetitions, each of {} requested sends.\n", d.ev.profiles().len(), thousands(mine[0].requested)).unwrap();
        let rows: Vec<Vec<String>> = mine
            .iter()
            .map(|c| {
                vec![
                    code(&c.coord()),
                    c.sessions.to_string(),
                    c.requested.to_string(),
                    c.attempted.to_string(),
                    c.unstarted.to_string(),
                    c.admitted.to_string(),
                    format!(
                        "{} ({} / {})",
                        c.refused, c.rejected, c.failed_before_terminator
                    ),
                    c.ambiguous.to_string(),
                    c.visible_unique.to_string(),
                    c.missing.to_string(),
                    c.duplicates.to_string(),
                    c.unexpected.to_string(),
                    c.fidelity.to_string(),
                    num(ms(c.send_window_ns as f64)),
                    num(ms(c.verified_window_ns as f64)),
                    opt(c.accepted_per_second),
                    opt(c.verified_per_second),
                    dist_text(&c.scheduling),
                    dist_text(&c.send),
                    c.status(),
                ]
            })
            .collect();
        table(
            &mut o,
            &[
                "Cell".into(),
                "Sessions".into(),
                "Requested".into(),
                "Attempted".into(),
                "Unstarted".into(),
                "Admitted".into(),
                "Refused (rejected / failed before terminator)".into(),
                "Ambiguous".into(),
                "Visible".into(),
                "Missing".into(),
                "Duplicates".into(),
                "Unexpected visible".into(),
                "Fidelity".into(),
                "Send window ms".into(),
                "Verified window ms".into(),
                "Accepted per second".into(),
                "Verified per second".into(),
                "Scheduling p50 / p95 / p99 ms (samples, censored)".into(),
                "Send p50 / p95 / p99 ms (samples, censored)".into(),
                "Status".into(),
            ],
            &rows,
        );
    }
    waits_part(d, &mut o);
    launches_part(d, &mut o);
    blocked_part(d, &mut o);
    o
}

fn waits_part(d: &Derived, o: &mut String) {
    writeln!(o, "## Wait coordinates\n").unwrap();
    writeln!(o, "Run `{RUN}`: the manifest plans each target's waits per repetition and kind; the report pools each target's repetitions into one aggregate, so a coordinate's own timings are not in the report and none is given here. Each planned coordinate is listed with its planned tokens and the aggregate it pools into; the aggregate's figures are on the page (*Waits*) and below.\n").unwrap();
    let mut rows = Vec::new();
    for p in arr(&d.ev.manifest["planned"]) {
        let phase = s(&p["phase"]);
        if !KINDS.contains(&phase) {
            continue;
        }
        rows.push(vec![
            code(&format!(
                "{} · {} · r{} · {phase}",
                s(&p["target"]),
                s(&p["profile"]),
                u(&p["repetition"])
            )),
            u(&p["rows"]).to_string(),
            code(&format!("{} · {}", s(&p["target"]), s(&p["profile"]))),
        ]);
    }
    table(
        o,
        &[
            "Planned coordinate".into(),
            "Planned tokens".into(),
            "Pooled into".into(),
        ],
        &rows,
    );
    writeln!(o, "Run `{RUN}`, the {} pooled aggregates: nearest-rank p50 / p95 / p99 in milliseconds over successful observations (samples, censored), every outcome of the planned tokens, and the poll requests.\n", d.waits.len()).unwrap();
    let rows: Vec<Vec<String>> = d
        .waits
        .iter()
        .map(|w| {
            vec![
                code(&format!("{} · {}", w.target, w.profile)),
                w.repetitions.to_string(),
                dist_text(&w.present),
                dist_text(&w.future),
                dist_text(&w.offset),
                w.outcome_text("present"),
                w.outcome_text("future"),
                w.outcome_text("empty"),
                w.requests.to_string(),
                w.status(),
            ]
        })
        .collect();
    table(
        o,
        &[
            "Aggregate".into(),
            "Repetitions".into(),
            "Present".into(),
            "Future".into(),
            "Future − ack".into(),
            "Present outcomes".into(),
            "Future outcomes".into(),
            "Empty outcomes".into(),
            "Requests".into(),
            "Shortfalls".into(),
        ],
        &rows,
    );
}

fn yes(b: bool) -> String {
    if b { "yes" } else { "no" }.into()
}

fn launches_part(d: &Derived, o: &mut String) {
    writeln!(o, "## Launches\n").unwrap();
    writeln!(o, "Run `{RUN}`: all {} launches in report order, each with its cleanup receipt. The repetition and rotation position are the protocol's order for that block of {} launches; `ready_ns` is the controller's monotonic clock in seconds when the launch was proved ready, a timestamp and not a duration.\n", d.launches.len(), block_len(&d.ev)).unwrap();
    let rows: Vec<Vec<String>> = d
        .launches
        .iter()
        .map(|l| {
            let (rep, pos) = rotation_of(&d.ev, l.ordinal, &l.target)
                .map(|(r, p)| (format!("r{r}"), (p + 1).to_string()))
                .unwrap_or_else(|| ("—".into(), "—".into()));
            vec![
                l.ordinal.to_string(),
                code(&l.target),
                rep,
                pos,
                code(&l.executable_sha256),
                l.members.to_string(),
                num(secs(l.ready_ns as f64)),
                yes(l.forced_kill),
                yes(l.reaped),
                yes(l.group_gone),
                l.listeners
                    .iter()
                    .map(|(r, c)| format!("{r} {}", if *c { "closed" } else { "open" }))
                    .collect::<Vec<_>>()
                    .join(", "),
                yes(l.scratch_removed),
            ]
        })
        .collect();
    table(
        o,
        &[
            "Launch".into(),
            "Target".into(),
            "Repetition".into(),
            "Rotation position".into(),
            "Executable sha256".into(),
            "Checked members".into(),
            "`ready_ns`, s".into(),
            "Forced kill".into(),
            "Reaped".into(),
            "Group gone".into(),
            "Listeners".into(),
            "Scratch removed".into(),
        ],
        &rows,
    );
}

fn blocked_part(d: &Derived, o: &mut String) {
    writeln!(o, "## Blocked cells\n").unwrap();
    writeln!(o, "Run `{RUN}`: every blocked cell, as the report gives it; none was launched and none has an observation.\n").unwrap();
    let rows: Vec<Vec<String>> = d
        .blocked
        .iter()
        .map(|b| {
            vec![
                code(&format!("{} · {}", b.target, b.profile)),
                b.repetitions.to_string(),
                b.requested.to_string(),
                b.outcome.clone(),
                b.result.clone(),
            ]
        })
        .collect();
    table(
        o,
        &[
            "Cell".into(),
            "Repetitions".into(),
            "Requested per repetition".into(),
            "Outcome".into(),
            "Result".into(),
        ],
        &rows,
    );
}
