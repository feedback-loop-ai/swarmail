//! The write-up's result sections, after losses first and the limits.

use std::fmt::Write;

use crate::derive::*;
use crate::limits::{future_reading, interval_ms};
use crate::markdown::table;
use crate::page::code;

fn or_dash(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::Null => "—".into(),
        serde_json::Value::String(x) => x.clone(),
        other => other.to_string(),
    }
}

pub fn targets_part(d: &Derived, o: &mut String) {
    let ev = &d.ev;
    writeln!(o, "## Targets\n").unwrap();
    writeln!(o, "Run `{RUN}`: the protocol's {} targets, each with its product record (the protocol's `products`) and its row labels as the report gives them (`labels`). The executable digest is the one every launch of the target carried; for an official, source-built or third-party row it equals the product's pinned digest, and the candidate has no pin. The retention cap is the launched cap; `—` is none set.\n", ev.targets().len()).unwrap();
    let mut rows = Vec::new();
    for t in ev.targets() {
        let p = ev.product(&t);
        let l = ev.label(&t);
        let digest = d
            .launches
            .iter()
            .find(|x| x.target == t)
            .map(|x| code(&x.executable_sha256))
            .unwrap_or_else(|| {
                format!(
                    "{} (pinned; never launched)",
                    code(s(&p["executable_sha256"]))
                )
            });
        rows.push(vec![
            code(&t),
            code(s(&p["scope"])),
            or_dash(&p["release_tag"]),
            digest,
            or_dash(&l["source"]),
            format!(
                "{}, search {}",
                or_dash(&l["read_path"]),
                or_dash(&l["search"])
            ),
            or_dash(&l["storage_backend"]),
            or_dash(&l["retention_cap"]),
            or_dash(&l["runtime"]),
            or_dash(&l["version"]),
            or_dash(&l["integrity"]),
            or_dash(&l["does_not_start"]),
        ]);
    }
    table(
        o,
        &[
            "Target".into(),
            "Scope".into(),
            "Release tag".into(),
            "Executable sha256".into(),
            "Source".into(),
            "Read path".into(),
            "Storage".into(),
            "Retention cap".into(),
            "Runtime".into(),
            "Version".into(),
            "Integrity".into(),
            "Does not start".into(),
        ],
        &rows,
    );
    writeln!(o, "There are three MailSlurper rows: the official release (`mailslurper`), whose executable does not start and which is blocked; `mailslurper-source-build`, the same release built from source with cgo, not an official artifact; and `alkemio-mailslurper`, a third-party image's extracted binary, never an official competitor row. GreenMail is read over POP3 (`read_path` `pop3`), as the protocol orders, although its REST API is available; the targets labelled `client-side-filter` are scanned completely and filtered on the client.\n").unwrap();
}

pub fn method_part(d: &Derived, o: &mut String) {
    let ev = &d.ev;
    let p = &ev.protocol;
    let w = ev.wait_profile();
    writeln!(o, "## Method, as run\n").unwrap();
    writeln!(o, "Everything in this section is protocol v3's own (the history bytes above) or the method its driver implements ([`README.md`](README.md), *Method, as built*); run `{RUN}` ran it unchanged.\n").unwrap();
    writeln!(
        o,
        "- **Corpus.** Seed {}, kinds {}.",
        u(&p["corpus"]["seed"]),
        arr(&p["corpus"]["kinds"])
            .iter()
            .map(|k| code(s(k)))
            .collect::<Vec<_>>()
            .join(", ")
    )
    .unwrap();
    writeln!(o, "- **Instances and order.** Every target runs natively from its pinned executable. Each profile's warmup sends go to a separate instance that is discarded; each measured repetition gets a freshly launched instance. Targets run one at a time, each repetition in one of the protocol's cyclic rotations of the targets (`statistics.orders`, the blocked target skipped since it never launches).").unwrap();
    writeln!(o, "- **Dispositions.** Closed-loop workers each keep one delivery outstanding, and every requested message gets one row: accepted, rejected, failed before the terminator, ambiguous (anything after the final dot left the client) or unstarted (cut off by the send deadline). Nothing is retried. `refused` is rejected plus failed before the terminator; `admitted` is the accepts.").unwrap();
    writeln!(o, "- **Visible mail.** An accepted id is visible when the target's reader (its read path and search, *Targets* above) observes it during verification, within the profile's verification budget. `visible_unique` counts accepted ids observed, `missing_accepted` accepted ids never observed, `duplicates` ids observed more than once and `unexpected_visible` visible ids the run did not send.").unwrap();
    writeln!(o, "- **Exact.** A cell is exact when every requested send was attempted and accepted, every accepted id is visible exactly once, nothing unexpected is visible and no visible message fails the fidelity check of its subject, text and HTML. The derivation recomputes this from the counts; it agrees with the report's `exact` in all {} send cells.", d.cells.len()).unwrap();
    writeln!(o, "- **Rates.** *Accepted per second* is the accepts divided by the send window (`send_window_ns`: from the first send's start to the last worker's end). *Verified per second* is the distinct accepted ids observed divided by the verified window (`verified_window_ns`: from the first send's start to the end of verification). The fidelity check runs after both windows close and is untimed.").unwrap();
    writeln!(
        o,
        "- **Units.** Time: {}. Rates: {}. Quantiles: {}.",
        s(&ev.report["units"]["time"]),
        s(&ev.report["units"]["rates"]),
        s(&ev.report["units"]["quantiles"])
    )
    .unwrap();
    writeln!(o, "- **Combining repetitions.** Protocol v3 fixes the nearest-rank p50, p95 and p99 within a cell and pools each wait over its repetitions; it fixes no rule for combining a send cell's repetitions. This page uses the median of the repetitions' values (an even count's median is the mean of its two central values) with the minimum and maximum beside it, as `median [min, max]`, and `(n=k of 6)` when only k repetitions carry the value. Send, scheduling, wait and readiness timings are descriptive and never ranked.").unwrap();
    writeln!(o, "- **Rounding.** Figures are converted to their unit (nanoseconds to milliseconds or seconds) and then printed to three decimals, to nearest with ties to even on the binary value; a whole number prints without decimals. Counts are exact integers, and an absent value prints `—`.\n").unwrap();
    writeln!(
        o,
        "The send profiles, as protocol v3 freezes them (run `{RUN}`):\n"
    )
    .unwrap();
    let rows: Vec<Vec<String>> = ev
        .profiles()
        .iter()
        .map(|p| {
            vec![
                code(s(&p["name"])),
                u(&p["sessions"]).to_string(),
                s(&p["connection"]).into(),
                u(&p["warmup_messages"]).to_string(),
                thousands(u(&p["messages"])),
                u(&p["repetitions"]).to_string(),
                format!("{} s", num(u(&p["send_deadline_ms"]) as f64 / 1000.0)),
                format!("{} s", num(u(&p["verify_deadline_ms"]) as f64 / 1000.0)),
            ]
        })
        .collect();
    table(
        o,
        &[
            "Profile".into(),
            "Sessions".into(),
            "Connection".into(),
            "Warmup sends (separate instance)".into(),
            "Measured sends per repetition".into(),
            "Repetitions".into(),
            "Send budget".into(),
            "Verification budget".into(),
        ],
        &rows,
    );
    writeln!(o, "The wait profile `{}` (run `{RUN}`): per target and repetition {} present, {} future and {} empty tokens over {} repetitions; a delivery cutoff of {} s and an empty cutoff of {} s; the common poll at {} ms. *Present*: the mail is acknowledged, then the wait is invoked, and latency is observed − invoked. *Future*: the wait is invoked first, and latency is observed − send start; the signed offset observed − acknowledgement is kept as it is. *Empty*: a token never sent, whose expected outcome is a timeout. A match first seen by a scan that ended after the cutoff is late and censored. Each target's observation, as frozen:\n", s(&w["name"]), u(&w["present"]), u(&w["future"]), u(&w["empty"]), u(&w["repetitions"]), num(u(&w["deadline_ms"]) as f64 / 1000.0), num(u(&w["empty_deadline_ms"]) as f64 / 1000.0), num(interval_ms(ev))).unwrap();
    let rows: Vec<Vec<String>> = arr(&w["observation"])
        .iter()
        .map(|x| {
            vec![
                code(s(&x["target"])),
                s(&x["mode"]).into(),
                format!("{} ms", u(&x["interval_ms"])),
                s(&x["justification"]).into(),
            ]
        })
        .collect();
    table(
        o,
        &[
            "Target".into(),
            "Mode".into(),
            "Interval".into(),
            "The protocol's justification".into(),
        ],
        &rows,
    );
}

/// The status of a group: exact in every repetition, or its shortfalls.
pub fn group_status(d: &Derived, g: &Group) -> String {
    if g.exact == d.reps() {
        format!("exact in {} of {}", g.exact, d.reps())
    } else {
        format!(
            "not exact ({} of {} exact), unranked: {}",
            g.exact,
            d.reps(),
            g.shortfalls()
        )
    }
}

pub fn throughput_part(d: &Derived, o: &mut String) {
    let reps = d.reps();
    writeln!(o, "## Throughput and stress\n").unwrap();
    writeln!(o, "One table per profile. A figure is `median [min, max]` over the {reps} repetitions, in messages per second, with its rank `(#k)` among the targets ranked in that profile and metric (*Losses first*), or `unranked` when not all {reps} of the target's repetitions are exact. *Limits beside these figures:* unenforced local measurements on a shared host, the load unrecorded between the wrapper's start and end; the spread is the only evidence of how much the host moved a figure (*Limits* 1 to 3). Every repetition is in the appendix.\n").unwrap();
    for p in d.ev.profiles() {
        let name = s(&p["name"]);
        writeln!(
            o,
            "### `{name}`: {} {}, {} connections\n",
            u(&p["sessions"]),
            if u(&p["sessions"]) == 1 {
                "session"
            } else {
                "sessions"
            },
            s(&p["connection"])
        )
        .unwrap();
        writeln!(o, "Run `{RUN}`, profile `{name}`: per target {reps} repetitions × {} requested sends ({} in all), after {} warmup sends on a separate instance.\n", thousands(u(&p["messages"])), thousands(reps as u64 * u(&p["messages"])), u(&p["warmup_messages"])).unwrap();
        let mut rows = Vec::new();
        for t in d.ev.targets() {
            if let Some(b) = d
                .blocked
                .iter()
                .find(|b| b.target == t && b.profile == name)
            {
                rows.push(vec![
                    code(&t),
                    "—".into(),
                    format!("0 of {} requested", thousands(b.repetitions * b.requested)),
                    "—".into(),
                    "—".into(),
                    format!("{}: {}", b.outcome, b.result),
                ]);
                continue;
            }
            let g = d.group(name, &t);
            rows.push(vec![
                code(&t),
                format!("{} of {}", g.exact, g.cells.len()),
                format!(
                    "{} of {}",
                    thousands(g.admitted()),
                    thousands(g.requested())
                ),
                d.ranked(g, "accepted"),
                d.ranked(g, "verified"),
                group_status(d, g),
            ]);
        }
        table(
            o,
            &[
                "Target".into(),
                "Exact repetitions".into(),
                "Admitted".into(),
                "Accepted per second (higher first)".into(),
                "Verified per second (higher first)".into(),
                "Status".into(),
            ],
            &rows,
        );
    }
}

/// The repetitions' quantile `i` of a distribution, as a spread.
pub fn q_spread(cells: &[Cell], pick: fn(&Cell) -> &Dist, i: usize) -> Option<Spread> {
    scale(
        spread(cells.iter().filter_map(|c| pick(c).q[i]).collect()),
        ms,
    )
}

/// One send-latency quantile of one profile on which Swarmail's median is
/// not the lowest among the targets whose repetitions are all exact.
#[derive(Clone, Debug, PartialEq)]
pub struct LatencyBehind {
    pub profile: String,
    pub quantile: u64,
    pub swarmail: Spread,
    pub lowest: Spread,
    pub lowest_targets: Vec<String>,
    pub compared: usize,
}

/// Send latency is never ranked, but a reader of the losses is told where
/// Swarmail's is not the lowest. Per profile and quantile, among the
/// targets whose repetitions are all exact and all carry the quantile: the
/// figures on which Swarmail's median is strictly above the lowest median,
/// and how many figures were compared at all.
pub fn latency_behind(d: &Derived) -> (Vec<LatencyBehind>, usize) {
    let reps = d.reps();
    let pick: fn(&Cell) -> &Dist = |c| &c.send;
    let (mut behind, mut compared) = (Vec::new(), 0);
    for p in d.ev.profile_names() {
        for (i, quantile) in QUANTILES.iter().enumerate() {
            let exact: Vec<(String, Spread)> =
                d.ev.measured()
                    .into_iter()
                    .filter_map(|t| {
                        let g = d.group(&p, &t);
                        let s = q_spread(&g.cells, pick, i)?;
                        (g.cells.len() == reps && g.exact == reps && s.n == reps).then_some((t, s))
                    })
                    .collect();
            let Some((_, mine)) = exact.iter().find(|(t, _)| t == SWARMAIL) else {
                continue;
            };
            compared += 1;
            let low = exact.iter().map(|(_, s)| s.med).fold(f64::MAX, f64::min);
            if mine.med > low {
                let lowest: Vec<&(String, Spread)> =
                    exact.iter().filter(|(_, s)| s.med == low).collect();
                behind.push(LatencyBehind {
                    profile: p.clone(),
                    quantile: *quantile,
                    swarmail: *mine,
                    lowest: lowest[0].1,
                    lowest_targets: lowest.iter().map(|(t, _)| t.clone()).collect(),
                    compared: exact.len(),
                });
            }
        }
    }
    (behind, compared)
}

/// The part of *Losses first* on send latency.
pub fn latency_behind_part(d: &Derived, o: &mut String) {
    let reps = d.reps();
    let (behind, compared) = latency_behind(d);
    writeln!(
        o,
        "### Unranked send latency: Swarmail's is not the lowest on {} of {compared} figures\n",
        behind.len()
    )
    .unwrap();
    writeln!(o, "Send latency takes no part in the ranks above (*Send latency*, below, gives every target's). It is listed here so that a reader of the losses sees it: per profile, the send latency p50, p95 and p99 on which Swarmail's median is above the lowest median among the targets whose {reps} repetitions of that profile are all exact. Run `{RUN}`; milliseconds, `median [min, max]` over {reps} repetitions, lower is better; unenforced local measurements on a shared host (*Limits* 1 to 3).\n").unwrap();
    if behind.is_empty() {
        writeln!(o, "None.\n").unwrap();
        return;
    }
    let rows: Vec<Vec<String>> = behind
        .iter()
        .map(|b| {
            vec![
                code(&b.profile),
                format!("p{}", b.quantile),
                show(Some(b.swarmail), reps),
                show(Some(b.lowest), reps),
                b.lowest_targets
                    .iter()
                    .map(|t| code(t))
                    .collect::<Vec<_>>()
                    .join(", "),
                b.compared.to_string(),
            ]
        })
        .collect();
    table(
        o,
        &[
            "Profile".into(),
            "Send latency".into(),
            "Swarmail ms".into(),
            "Lowest ms".into(),
            "Lowest is".into(),
            "Exact targets compared".into(),
        ],
        &rows,
    );
}

pub fn latency_part(d: &Derived, o: &mut String) {
    let reps = d.reps();
    writeln!(o, "## Send latency\n").unwrap();
    writeln!(o, "Run `{RUN}`, per profile and target: each repetition's nearest-rank send latency p50, p95 and p99 over its successful samples, in milliseconds, combined over the {reps} repetitions as `median [min, max]`, `(n=k of {reps})` when only k repetitions have a value; the samples and censored counts are summed over the repetitions. Descriptive and never ranked; unenforced local measurements on a shared host (*Limits* 1 to 3). Each repetition's figures, and its scheduling delay, are in the appendix.\n").unwrap();
    let mut rows = Vec::new();
    for p in d.ev.profile_names() {
        for t in d.ev.measured() {
            let g = d.group(&p, &t);
            let pick: fn(&Cell) -> &Dist = |c| &c.send;
            let mut row = vec![code(&p), code(&t)];
            for i in 0..3 {
                row.push(show(q_spread(&g.cells, pick, i), reps));
            }
            row.push(thousands(g.cells.iter().map(|c| c.send.samples).sum()));
            row.push(thousands(g.cells.iter().map(|c| c.send.censored).sum()));
            rows.push(row);
        }
    }
    table(
        o,
        &[
            "Profile".into(),
            "Target".into(),
            "Send p50 ms".into(),
            "Send p95 ms".into(),
            "Send p99 ms".into(),
            "Samples".into(),
            "Censored".into(),
        ],
        &rows,
    );
}

pub fn inexact_part(d: &Derived, o: &mut String) {
    let reps = d.reps();
    let short: Vec<&Group> = d.groups.iter().filter(|g| g.exact < reps).collect();
    let cells = d.cells.iter().filter(|c| !c.exact).count();
    writeln!(o, "## Cells that are not exact\n").unwrap();
    writeln!(o, "Run `{RUN}`: {cells} of the {} send cells are not exact, in {} of the {} target and profile groups. Each group below has its shortfalls summed over its {reps} repetitions, by the report's reconciliation fields; none of them is ranked. Each cell is in the appendix with its own counts.\n", d.cells.len(), short.len(), d.groups.len()).unwrap();
    let rows: Vec<Vec<String>> = short
        .iter()
        .map(|g| {
            vec![
                code(&g.profile),
                code(&g.target),
                format!("{} of {reps}", reps - g.exact),
                format!(
                    "{} of {}",
                    thousands(g.admitted()),
                    thousands(g.requested())
                ),
                g.shortfalls(),
            ]
        })
        .collect();
    table(
        o,
        &[
            "Profile".into(),
            "Target".into(),
            "Repetitions not exact".into(),
            "Admitted".into(),
            "Shortfalls, summed".into(),
        ],
        &rows,
    );
}

pub fn waits_part(d: &Derived, o: &mut String) {
    let w0 = d.ev.wait_profile();
    writeln!(o, "## Waits\n").unwrap();
    writeln!(o, "Run `{RUN}`, profile `{}`, per target: one aggregate pooled over {} repetitions of {} present, {} future and {} empty tokens, as the report gives it. Latencies are nearest-rank p50 / p95 / p99 over the successful observations, in milliseconds; the future − ack offset is signed. The outcome columns give every outcome the report counts, of the planned tokens. *Limits beside these figures:* the common {} ms poll for every target (*Limits* 4), pooled, so no per-repetition spread exists; unenforced local measurements on a shared host. Descriptive and never ranked.\n", s(&w0["name"]), u(&w0["repetitions"]), u(&w0["present"]), u(&w0["future"]), u(&w0["empty"]), num(interval_ms(&d.ev))).unwrap();
    let mut rows = Vec::new();
    for w in &d.waits {
        let l = d.ev.label(&w.target);
        rows.push(vec![
            code(&w.target),
            format!("{}, {}", s(&l["read_path"]), s(&l["search"])),
            format!(
                "{} ({}, {})",
                w.present.ms_text(),
                w.present.samples,
                w.present.censored
            ),
            format!(
                "{} ({}, {})",
                w.future.ms_text(),
                w.future.samples,
                w.future.censored
            ),
            format!(
                "{} ({}, {})",
                w.offset.ms_text(),
                w.offset.samples,
                w.offset.censored
            ),
            w.outcome_text("present"),
            w.outcome_text("future"),
            w.outcome_text("empty"),
            thousands(w.requests),
        ]);
    }
    table(
        o,
        &[
            "Target".into(),
            "Reader".into(),
            "Present p50 / p95 / p99 ms (samples, censored)".into(),
            "Future p50 / p95 / p99 ms (samples, censored)".into(),
            "Future − ack p50 / p95 / p99 ms (samples, censored)".into(),
            "Present outcomes".into(),
            "Future outcomes".into(),
            "Empty outcomes".into(),
            "Requests".into(),
        ],
        &rows,
    );
    writeln!(o, "{} The empty tokens' timeouts are the expected outcome. Where a target has errors, its quantiles are over the successful observations only and the errors stand beside them. A future p50 near the interval is what the poll itself produces, so it shows the poll and not the target; the pooled figures carry no spread between repetitions, and nothing here measures a native wait.\n", future_reading(d)).unwrap();
}

pub fn launches_part(d: &Derived, o: &mut String) {
    let ev = &d.ev;
    let n = d.launches.len();
    let in_rotation = d
        .launches
        .iter()
        .filter(|l| rotation_of(ev, l.ordinal, &l.target).is_some())
        .count();
    writeln!(o, "## Launches and readiness\n").unwrap();
    writeln!(o, "Run `{RUN}`: {n} launches, each with one cleanup receipt. They ran in blocks of {} per target and repetition, in the protocol's rotation for that repetition with the blocked target skipped ({in_rotation} of {n} launches stand where that order puts them). Each launch carries `ready_ns`, the controller's monotonic clock read when the launch was proved ready. It is a timestamp on the run's clock, not a startup duration: no per-launch start is recorded, so a launch's startup time cannot be derived from it, and the gap between two readings spans the work between them. The table gives each target's first and last reading in seconds; every launch's reading is in the appendix. Not ranked.\n", block_len(ev)).unwrap();
    let mut rows = Vec::new();
    for t in ev.measured() {
        let mine: Vec<&Launch> = d.launches.iter().filter(|l| l.target == t).collect();
        let digests: std::collections::BTreeSet<&str> =
            mine.iter().map(|l| l.executable_sha256.as_str()).collect();
        let members: std::collections::BTreeSet<usize> = mine.iter().map(|l| l.members).collect();
        rows.push(vec![
            code(&t),
            mine.len().to_string(),
            mine.iter().filter(|l| l.proved()).count().to_string(),
            digests
                .iter()
                .map(|x| code(x))
                .collect::<Vec<_>>()
                .join(", "),
            members
                .iter()
                .map(|x| x.to_string())
                .collect::<Vec<_>>()
                .join(", "),
            num(secs(mine.first().unwrap().ready_ns as f64)),
            num(secs(mine.last().unwrap().ready_ns as f64)),
        ]);
    }
    table(
        o,
        &[
            "Target".into(),
            "Launches".into(),
            "Cleanups proved".into(),
            "Executable sha256".into(),
            "Checked members per launch".into(),
            "First `ready_ns`, s".into(),
            "Last `ready_ns`, s".into(),
        ],
        &rows,
    );
}

pub fn blocked_part(d: &Derived, o: &mut String) {
    writeln!(o, "## The blocked target\n").unwrap();
    for t in d.ev.blocked_targets() {
        let mine: Vec<&Blocked> = d.blocked.iter().filter(|b| b.target == t).collect();
        writeln!(o, "Run `{RUN}`: `{t}` is never launched. The report gives its result as \"{}\", and one blocked cell per profile with its planned repetitions and requested count, and no observation.\n", mine[0].result).unwrap();
        let rows: Vec<Vec<String>> = mine
            .iter()
            .map(|b| {
                vec![
                    code(&b.profile),
                    b.repetitions.to_string(),
                    thousands(b.requested),
                    b.outcome.clone(),
                ]
            })
            .collect();
        table(
            o,
            &[
                "Profile".into(),
                "Repetitions".into(),
                "Requested per repetition".into(),
                "Outcome".into(),
            ],
            &rows,
        );
    }
}

pub fn reproduce_part(d: &Derived, o: &mut String) {
    writeln!(o, "## Reproduce\n").unwrap();
    writeln!(o, "The one command, as run, from [`v3-2026-12-07/reproduce.txt`](v3-2026-12-07/reproduce.txt):\n").unwrap();
    writeln!(o, "```bash\n{}```\n", d.ev.reproduce).unwrap();
    let lp = crate::limits::landing_places(&d.ev);
    writeln!(o, "`{{landing}}` is not part of the command: it stands for the host's landing directory, which is not published. To run it, put a directory of your own there that holds the pinned executables and runtimes, and an output path that does not exist yet. `report.json` carries the same placeholder in {} places, the paths of launched runtime members; replacing it with that directory gives back the sealed bytes whose digest `index.json` keeps. The committed evidence is under [`v3-2026-12-07/`](v3-2026-12-07/): `index.json`, `manifest.json`, `report.json`, `reproduce.txt`, `samples.sha256` and `published.sha256`; `tests/v3_publication.rs` derives this page and its appendix from them.\n", lp.values().sum::<usize>()).unwrap();
}
