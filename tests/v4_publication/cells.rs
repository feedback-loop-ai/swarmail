//! The appendix, `docs/evals/v4-2026-12-06-cells.md`: every chunk,
//! repetition and coordinate of the run.

use serde_json::Value;
use std::fmt::Write;

use crate::derive::*;
use crate::page::*;
use crate::render::*;
use crate::sections::*;

fn opt(v: &Value, k: impl Fn(f64) -> f64) -> String {
    v.as_f64().map(|x| num(k(x))).unwrap_or_else(|| "—".into())
}

fn id(x: f64) -> f64 {
    x
}

fn q3(v: &Value, k: impl Fn(f64) -> f64) -> String {
    [50, 95, 99]
        .iter()
        .map(|q| {
            quantile(v, *q)
                .map(|x| num(k(x)))
                .unwrap_or_else(|| "—".into())
        })
        .collect::<Vec<_>>()
        .join(" · ")
}

pub fn render(c: &Ctx) -> String {
    let mut o = String::new();
    let ev = c.ev;
    writeln!(o, "# Cells of run `{RUN}` (protocol v4, 2026-12-06)\n").unwrap();
    writeln!(o, "The appendix to [`v4-2026-12-06.md`](v4-2026-12-06.md): every chunk, every repetition and every coordinate of the run, measured, blocked or not launched. It is raw measurement, not a claim, under the same report fields, limits and rounding as the write-up: read its *Limits of this run* first. Every line is derived by `tests/v4_publication.rs` from the committed files under [`v4-2026-12-06/`](v4-2026-12-06/), and the test fails when a byte differs. Rows are keyed by chunk coordinate (`<section>.<target>.r<repetition>`, `api.<surface>.<target>.r<repetition>.f<fill>`, `testexec.<target>.p<parallelism>.r<repetition>`), which is also the key of the 1-minute loads the write-up shows.\n").unwrap();
    chunks_part(c, &mut o);
    cost_reps_part(c, &mut o);
    retention_part(c, &mut o);
    fills_part(c, &mut o);
    not_launched_part(ev, &mut o);
    api_aggregate_part(c, &mut o);
    api_cells_part(c, &mut o);
    waits_reps_part(c, &mut o);
    suites_part(c, &mut o);
    o
}

fn chunks_part(c: &Ctx, o: &mut String) {
    writeln!(o, "## Chunks\n").unwrap();
    writeln!(o, "Run `{RUN}`, `chunks.json`: all {} chunks in plan order, with exit, wall time and `/proc/loadavg` before and after (1, 5 and 15 minutes, runnable/total, last pid). {}\n", c.chunks.len(), load_sentence(c)).unwrap();
    let body: Vec<Vec<String>> = arr(&c.ev.chunks)
        .iter()
        .map(|ch| {
            vec![
                format!("`{}`", s(&ch["coordinate"])),
                ch["exit"].to_string(),
                ch["wall_ms"].to_string(),
                s(&ch["load_before"]).into(),
                s(&ch["load_after"]).into(),
                ch["scope_clean"].to_string(),
            ]
        })
        .collect();
    table(
        o,
        &[
            "Chunk",
            "Exit",
            "Wall ms",
            "Load before",
            "Load after",
            "Scope clean",
        ]
        .map(String::from),
        &body,
    );
}

fn cost_reps_part(c: &Ctx, o: &mut String) {
    let ev = c.ev;
    writeln!(o, "## Cost repetitions\n").unwrap();
    writeln!(o, "Run `{RUN}`: every cost repetition, `report.json` `throughput` joined with `cost.repetitions` by target, profile and repetition. Counts are the repetition's own; rates are over the stated window; CPU is the target's over the send-and-verify window; memory in MiB. Send latency is nearest-rank over the repetition's sends, in µs.\n").unwrap();
    let mut body = Vec::new();
    for p in profiles(ev) {
        for t in targets(ev) {
            let thr = find_all(&ev.report["throughput"], &[("profile", &p), ("target", &t)]);
            let reps = find_all(
                &ev.report["cost"]["repetitions"],
                &[("profile", &p), ("target", &t)],
            );
            if thr.is_empty() {
                let b = arr(&ev.report["blocked"])
                    .iter()
                    .find(|b| b["target"] == t.as_str())
                    .unwrap();
                let cell = find(&b["cells"], &[("profile", &p)]).unwrap();
                let mut v = vec![
                    format!("`cost.{t}` · `{p}`"),
                    format!(
                        "{} × {} requested",
                        u(&cell["repetitions"]),
                        u(&cell["requested"])
                    ),
                ];
                v.extend(std::iter::repeat_n("—".to_string(), 11));
                v.push(format!("{}: {}", s(&cell["outcome"]), s(&b["result"])));
                v.push("—".into());
                body.push(v);
                continue;
            }
            for (x, r) in thr.iter().zip(&reps) {
                assert_eq!(x["repetition"], r["repetition"]);
                let rec = &x["reconciliation"];
                let rep = u(&x["repetition"]);
                let chunk = format!("cost.{t}.r{rep}");
                let sf: Vec<&str> = arr(&r["shortfalls"]).iter().map(s).collect();
                body.push(vec![
                    format!("`{chunk}` · `{p}`"),
                    format!(
                        "{} · {} · {} · {}",
                        u(&x["requested"]),
                        u(&rec["attempted"]),
                        u(&rec["accepted"]),
                        u(&rec["visible_unique"])
                    ),
                    format!(
                        "{} · {} · {} · {}",
                        u(&x["refused"]),
                        u(&rec["rejected"]),
                        u(&rec["failed_before_terminator"]),
                        u(&x["unstarted"])
                    ),
                    format!(
                        "{} · {} · {} · {} · {}",
                        u(&rec["missing_accepted"]),
                        u(&rec["fidelity_mismatches"]),
                        u(&rec["ambiguous"]),
                        u(&rec["duplicates"]),
                        u(&rec["unexpected_visible"])
                    ),
                    format!(
                        "{} · {}",
                        opt(&x["verified_per_second"], id),
                        opt(&x["accepted_per_second"], id)
                    ),
                    format!(
                        "{} · {}",
                        opt(&rec["send_window_ns"], ms),
                        opt(&rec["verified_window_ns"], ms)
                    ),
                    q3(&x["send_latency"], us),
                    format!(
                        "{} · {} · {}",
                        opt(&r["cpu_user_usec"], |v| v / 1000.0),
                        opt(&r["cpu_system_usec"], |v| v / 1000.0),
                        opt(&r["cpu_total_usec"], |v| v / 1000.0)
                    ),
                    format!(
                        "{} · {}",
                        opt(&r["visible_per_cpu_second"], id),
                        opt(&r["cpu_ms_per_1k_visible"], id)
                    ),
                    format!(
                        "{} · {}",
                        opt(&r["peak_memory_bytes"], mib),
                        opt(&r["peak_anon_bytes"], mib)
                    ),
                    format!(
                        "{} · {}",
                        opt(&r["mean_memory_bytes"], mib),
                        opt(&r["mean_anon_bytes"], mib)
                    ),
                    format!(
                        "{} · {} · {}",
                        u(&r["nr_throttled"]),
                        u(&r["throttled_usec"]),
                        u(&r["oom_kills"])
                    ),
                    format!("{}", r["affinity_held"]),
                    format!(
                        "exact {}; window {}{}",
                        r["exact"],
                        s(&r["window_outcome"]),
                        if sf.is_empty() {
                            String::new()
                        } else {
                            format!("; {}", sf.join(", "))
                        }
                    ),
                    c.chunks[&chunk].b1.clone(),
                ]);
            }
        }
    }
    table(
        o,
        &[
            "Repetition · profile",
            "Requested · attempted · accepted · visible",
            "Refused · rejected · failed before terminator · unstarted",
            "Missing · fidelity mismatches · ambiguous · duplicates · unexpected visible",
            "Verified/s · accepted/s",
            "Send · verified window ms",
            "Send latency p50 · p95 · p99 µs",
            "Target CPU user · system · total ms",
            "Visible per CPU-s · CPU-ms per 1,000 visible",
            "Peak memory.current · anon MiB",
            "Mean memory.current · anon MiB",
            "Throttled periods · µs · OOM kills",
            "Affinity held",
            "Outcome",
            "1-min load before",
        ]
        .map(String::from),
        &body,
    );
}

fn retention_part(c: &Ctx, o: &mut String) {
    let ev = c.ev;
    writeln!(o, "## Retention endpoints (§5.4)\n").unwrap();
    writeln!(o, "Run `{RUN}`, native surface: each repetition's zero-fill and N-fill idle points from `report-api.json` (bytes), and its three deltas in MiB per 1,000 retained, or why it has none. The write-up's figures are the median [min, max] of these deltas over repetitions that share N.\n").unwrap();
    let mut body = Vec::new();
    for t in targets(ev) {
        if let Some(d) = does_not_start(ev, &t) {
            body.push(vec![
                format!("`{t}`"),
                "—".into(),
                "—".into(),
                "—".into(),
                "—".into(),
                "—".into(),
                format!("blocked: {d}"),
            ]);
            continue;
        }
        for (r, e) in endpoints(ev, &t).iter().enumerate() {
            match e {
                Ok(e) => body.push(vec![
                    format!("`{t}` r{r}"),
                    e.n.to_string(),
                    format!("`{}` · `{}`", e.chunks.0, e.chunks.1),
                    e.base
                        .iter()
                        .map(|x| num(*x))
                        .collect::<Vec<_>>()
                        .join(" · "),
                    e.filled
                        .iter()
                        .map(|x| num(*x))
                        .collect::<Vec<_>>()
                        .join(" · "),
                    (0..3)
                        .map(|i| num(e.delta(i)))
                        .collect::<Vec<_>>()
                        .join(" · "),
                    format!(
                        "{} / {}",
                        c.chunks[&e.chunks.0].b1, c.chunks[&e.chunks.1].b1
                    ),
                ]),
                Err(w) => body.push(vec![
                    format!("`{t}` r{r}"),
                    "—".into(),
                    "—".into(),
                    "—".into(),
                    "—".into(),
                    "—".into(),
                    w.clone(),
                ]),
            }
        }
    }
    table(
        o,
        &[
            "Target, repetition",
            "N",
            "Zero-fill · N-fill chunk",
            "Zero fill: memory.current · anon · disk bytes",
            "N fill: memory.current · anon · disk bytes",
            "MiB per 1,000 retained: memory.current · anon · disk",
            "1-min load before (zero / N) or why none",
        ]
        .map(String::from),
        &body,
    );
}

fn fills_part(c: &Ctx, o: &mut String) {
    let ev = c.ev;
    writeln!(o, "## API fills and idle points\n").unwrap();
    writeln!(o, "Run `{RUN}`: every API chunk's fill (sent over SMTP before any measured window) and the idle point after it, both surfaces.\n").unwrap();
    let body: Vec<Vec<String>> = arr(&ev.api["chunks"])
        .iter()
        .map(|ch| {
            let a = &ch["api"];
            let f = &a["fill"];
            let i = &a["idle_fill"];
            let name = s(&ch["chunk"]).to_owned();
            vec![
                format!("`{name}`"),
                u(&f["fill"]).to_string(),
                f["reached"].to_string(),
                format!(
                    "{} · {} · {} · {}",
                    u(&f["accepted"]),
                    u(&f["refused"]),
                    u(&f["failed"]),
                    u(&f["ambiguous"])
                ),
                f["retained"]
                    .as_u64()
                    .map(|x| x.to_string())
                    .unwrap_or_else(|| "—".into()),
                opt(&f["elapsed_ns"], ms),
                f["detail"].as_str().unwrap_or("—").into(),
                if i.is_null() {
                    "—".into()
                } else {
                    format!(
                        "{}: {} · {} MiB · {} bytes ({} samples)",
                        s(&i["label"]),
                        opt(&i["memory_current"], mib),
                        opt(&i["anon"], mib),
                        opt(&i["scratch_bytes"], id),
                        u(&i["samples"])
                    )
                },
                format!("{} · {}", u(&a["fixtures"]), u(&a["growth"])),
                c.chunks[&name].b1.clone(),
            ]
        })
        .collect();
    table(
        o,
        &[
            "Chunk",
            "Fill",
            "Reached",
            "Accepted · refused · failed · ambiguous",
            "Retained",
            "Fill ms",
            "Detail",
            "Idle point: memory.current · anon · disk",
            "Fixtures · growth",
            "1-min load before",
        ]
        .map(String::from),
        &body,
    );
}

fn not_launched_part(ev: &Ev, o: &mut String) {
    writeln!(o, "## API coordinates not launched\n").unwrap();
    writeln!(o, "Run `{RUN}`, `report-api.json` `not_launched`: every API coordinate with no launch, and why.\n").unwrap();
    let body: Vec<Vec<String>> = arr(&ev.api["not_launched"])
        .iter()
        .map(|n| {
            vec![
                format!(
                    "`api.{}.{}.r{}.f{}`",
                    s(&n["surface"]),
                    s(&n["target"]),
                    u(&n["repetition"]),
                    u(&n["fill"])
                ),
                not_launched_text(n),
            ]
        })
        .collect();
    table(o, &["Coordinate".into(), "Status".into()], &body);
}

fn api_aggregate_part(c: &Ctx, o: &mut String) {
    let ev = c.ev;
    writeln!(o, "## API cells by coordinate\n").unwrap();
    writeln!(o, "Run `{RUN}`: every API coordinate and target, combined over repetitions as in the write-up (median [min, max] of the per-repetition values; counts summed; `(#k)` the rank among rows at equal results). A clear of everything runs once per fill and repetition: its individual samples are in the *Clear samples* column, and it is not ranked. A target with no launch on a surface is in *API coordinates not launched*, and an operation a target does not support is in the write-up's *Capabilities not supported*; neither has a row here. The write-up's limits apply: the bridged MCP rows carry the bridge hop, and the cause of their blocked warmups is not recorded, so none is attributed to the target.\n").unwrap();
    for surface in ["native", "mcp"] {
        for fill in fills(ev) {
            writeln!(o, "### {surface}, fill {}\n", thousands(fill)).unwrap();
            let prefix = format!("{surface} · fill {fill} · ");
            // A target with no launch on the surface, or an operation it does
            // not support, has its own table above and no figure here.
            let rows: Vec<&Row> = c
                .rows
                .iter()
                .filter(|r| r.section == "api" && r.group.starts_with(&prefix))
                .filter(|r| {
                    !(r.figs.iter().all(|f| f.value.is_none()) && r.info.iter().all(|i| i == "—"))
                })
                .collect();
            rows_table(
                o,
                &rows,
                c.ranks,
                &API_INFO.iter().copied().enumerate().collect::<Vec<_>>(),
                &all(5),
                Some("Coordinate"),
            );
        }
    }
}

fn api_cells_part(c: &Ctx, o: &mut String) {
    let ev = c.ev;
    writeln!(o, "## API cells by repetition\n").unwrap();
    writeln!(o, "Run `{RUN}`, `report-api.json`: every cell of every API chunk, one row each. Quantiles are nearest-rank over the cell's successful operations, in µs; inexact-fidelity operations are kept apart with their own count, median (nearest rank) and maximum; the clear of everything has one sample. A blocked cell has no figure.\n").unwrap();
    let mut body = Vec::new();
    for ch in arr(&ev.api["chunks"]) {
        let a = &ch["api"];
        let name = s(&ch["chunk"]);
        let (surface, t) = (s(&a["surface"]), s(&a["target"]));
        for cell in arr(&a["cells"]) {
            let st = &cell["stats"];
            let mut inexact: Vec<f64> = arr(&st["inexact_ns"])
                .iter()
                .filter_map(Value::as_f64)
                .collect();
            inexact.sort_by(|x, y| x.partial_cmp(y).unwrap());
            let inexact_text = if inexact.is_empty() {
                "—".into()
            } else {
                format!(
                    "{} · {} · {}",
                    inexact.len(),
                    num(us(nearest_rank(&inexact, 50.0).unwrap())),
                    num(us(*inexact.last().unwrap()))
                )
            };
            let sf = cell_shortfall(surface, t, a, cell);
            body.push(vec![
                format!("`{name}`"),
                format!("`{}`", s(&cell["cell"])),
                s(&cell["method"]).into(),
                format!(
                    "{} · {} · {}",
                    u(&st["planned"]),
                    u(&st["started"]),
                    u(&st["exact"])
                ),
                failures(st)
                    .iter()
                    .map(|x| x.to_string())
                    .collect::<Vec<_>>()
                    .join(" · "),
                format!(
                    "{} · {} · {}",
                    opt(&st["p50_ns"], us),
                    opt(&st["p95_ns"], us),
                    opt(&st["p99_ns"], us)
                ),
                opt(&st["exact_per_second"], id),
                opt(&st["cpu_us_per_started"], id),
                format!(
                    "{} · {}",
                    opt(&cell["resource_window"]["cpu_usec"], id),
                    opt(&st["client_window_ns"], ms)
                ),
                opt(&cell["sample_ns"], us),
                inexact_text,
                if sf.is_empty() {
                    "at equal results".into()
                } else {
                    sf.join(", ")
                },
            ]);
        }
    }
    table(
        o,
        &[
            "Chunk",
            "Cell",
            "Method",
            "Planned · started · exact",
            "Failed · timeout · wrong_result · inexact_fidelity · unstarted",
            "p50 · p95 · p99 µs",
            "Exact/s",
            "CPU-µs per started",
            "Window CPU µs · client window ms",
            "Clear sample µs",
            "Inexact: n · p50 · max µs",
            "Status",
        ]
        .map(String::from),
        &body,
    );
}

fn waits_reps_part(c: &Ctx, o: &mut String) {
    let ev = c.ev;
    writeln!(o, "## Wait repetitions\n").unwrap();
    writeln!(o, "Run `{RUN}`, `report.json` `wait_profiles.repetitions`: every repetition of every profile. Quantiles are nearest-rank over the repetition's successful samples, in µs, with censored and sample counts; the write-up's figures are the report's pooled quantiles over all three. Outcomes are by kind of wait.\n").unwrap();
    let mut body = Vec::new();
    for p in wait_profiles(ev) {
        for t in targets(ev) {
            let reps = find_all(
                &ev.report["wait_profiles"]["repetitions"],
                &[("profile", &p), ("target", &t)],
            );
            if reps.is_empty() {
                let b = arr(&ev.report["blocked"])
                    .iter()
                    .find(|b| b["target"] == t.as_str())
                    .unwrap();
                let cell = find(&b["cells"], &[("profile", &p)]).unwrap();
                let mut v = vec![
                    format!("`waits.{t}` · `{p}`"),
                    format!("{}: {}", s(&cell["outcome"]), s(&b["result"])),
                ];
                v.extend(std::iter::repeat_n("—".to_string(), 9));
                body.push(v);
                continue;
            }
            for r in reps {
                let rep = u(&r["repetition"]);
                let chunk = format!("waits.{t}.r{rep}");
                let outcomes: Vec<String> = KINDS
                    .iter()
                    .map(|k| {
                        let m = r["outcomes"][*k].as_object().unwrap();
                        format!(
                            "{k}: {}",
                            m.iter()
                                .map(|(a, b)| format!("{a} {}", u(b)))
                                .collect::<Vec<_>>()
                                .join(", ")
                        )
                    })
                    .collect();
                let causes = r["causes"].as_object().unwrap();
                body.push(vec![
                    format!("`{chunk}` · `{p}`"),
                    format!(
                        "{}{}",
                        s(&r["method"]),
                        r["interval_ms"]
                            .as_u64()
                            .map(|i| format!(" {i} ms"))
                            .unwrap_or_default()
                    ),
                    format!(
                        "{} · {} · {}",
                        u(&r["sent"]),
                        u(&r["timely"]),
                        u(&r["requests"])
                    ),
                    outcomes.join(" · "),
                    format!(
                        "{} · {} · {} · {} · {}",
                        u(&r["missed"]),
                        u(&r["duplicate"]),
                        u(&r["unrelated"]),
                        u(&r["duplicate_and_unrelated"]),
                        u(&r["empty_correct"])
                    ),
                    format!(
                        "{} ({} · {})",
                        q3(&r["ack_to_return"], us),
                        u(&r["ack_to_return"]["censored"]),
                        u(&r["ack_to_return"]["samples"])
                    ),
                    format!(
                        "{} ({} · {})",
                        q3(&r["present_latency"], us),
                        u(&r["present_latency"]["censored"]),
                        u(&r["present_latency"]["samples"])
                    ),
                    if causes.is_empty() {
                        "—".into()
                    } else {
                        causes
                            .iter()
                            .map(|(a, b)| format!("{a} {}", u(b)))
                            .collect::<Vec<_>>()
                            .join(", ")
                    },
                    format!(
                        "{} · {} · {} · {}",
                        opt(&r["cpu_user_usec"], |v| v / 1000.0),
                        opt(&r["cpu_system_usec"], |v| v / 1000.0),
                        opt(&r["cpu_total_usec"], |v| v / 1000.0),
                        u(&r["nr_throttled"])
                    ),
                    format!(
                        "{} · {} · window {}",
                        opt(&r["peak_memory_bytes"], mib),
                        opt(&r["peak_anon_bytes"], mib),
                        s(&r["window_outcome"])
                    ),
                    c.chunks[&chunk].b1.clone(),
                ]);
            }
        }
    }
    table(
        o,
        &[
            "Repetition · profile",
            "Method",
            "Sent · timely · requests",
            "Outcomes",
            "Missed · duplicate · unrelated · both · empty correct",
            "Future ack_to_return p50 · p95 · p99 µs (censored · samples)",
            "Present p50 · p95 · p99 µs (censored · samples)",
            "Observed by",
            "Target CPU user · system · total ms · throttled",
            "Peak memory.current · anon MiB · window",
            "1-min load before",
        ]
        .map(String::from),
        &body,
    );
}

fn trio(v: &Value) -> String {
    format!(
        "{} · {} · {} ({})",
        opt(&v["p50"], ms),
        opt(&v["p95"], ms),
        opt(&v["max"], ms),
        u(&v["n"])
    )
}

fn suites_part(c: &Ctx, o: &mut String) {
    let ev = c.ev;
    writeln!(o, "## Test-execution repetitions\n").unwrap();
    writeln!(o, "Run `{RUN}`, `report-testexec.json`'s {} suites, one row each. The write-up's test-execution limit (its first in that section) is the reading of every `harness` count here, at each parallelism: the class holds a client read the strict pager refused, a transport error, a failed fixture delivery and the other causes it names; the report keeps no cause per test, so the dispatcher's cause split in #439's comment of 2026-12-07 is repeated there, not derived; on 2026-12-08 the operator ruled to keep the suite as frozen (#439, option 1). Timings are each suite's own p50 · p95 · max in ms with the sample count; CPU and memory are over the suite window.\n", arr(&ev.testexec["chunks"]).len()).unwrap();
    let mut body = Vec::new();
    for ch in arr(&ev.testexec["chunks"]) {
        let x = &ch["testexec"];
        let name = s(&ch["chunk"]);
        let res = &x["resources"];
        let tg = &res["target"];
        let flows: Vec<String> = x["by_flow"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(f, m)| {
                format!(
                    "{f}: {}",
                    m.as_object()
                        .unwrap()
                        .iter()
                        .map(|(k, v)| format!("{k} {}", u(v)))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            })
            .collect();
        let sf = suite_shortfall(x);
        body.push(vec![
            format!("`{name}`"),
            format!(
                "{} · {} · seed {}",
                s(&x["policy"]),
                suite_method(&x["method"]),
                u(&x["seed"])
            ),
            format!(
                "{} · {} · {}",
                u(&x["planned"]),
                u(&x["started"]),
                u(&x["unstarted"])
            ),
            CLASSES
                .iter()
                .map(|k| u(&x["by_class"][*k]).to_string())
                .collect::<Vec<_>>()
                .join(" · "),
            flows.join("; "),
            format!(
                "{} · {}",
                u(&x["foreign_seen"]),
                u(&x["trials_with_foreign_seen"])
            ),
            format!(
                "{} · {} · {}",
                u(&x["cleanup_failures"]),
                if x["final_cleanup"].is_null() {
                    "—".into()
                } else {
                    format!(
                        "{} {}",
                        s(&x["final_cleanup"]["status"]),
                        u(&x["final_cleanup"]["removed"])
                    )
                },
                u(&x["waits_absent"])
            ),
            opt(&x["suite_wall_ns"], ms),
            trio(&x["trial_wall_ns"]),
            trio(&x["wait_ns"]),
            trio(&x["ack_to_return_ns"]),
            format!(
                "{} · {} · {} · {} · {}",
                opt(&tg["user_usec"], |v| v / 1000.0),
                opt(&tg["system_usec"], |v| v / 1000.0),
                opt(&tg["usage_usec"], |v| v / 1000.0),
                u(&tg["nr_throttled"]),
                u(&tg["oom_kill"])
            ),
            format!(
                "{} · {} · {} ({})",
                opt(&res["peak_memory_current"], mib),
                opt(&res["peak_anon"], mib),
                opt(&res["mean_memory_current"], mib),
                u(&res["samples"])
            ),
            opt(&x["client_cpu_usec"], |v| v / 1000.0),
            format!(
                "{} · {}",
                s(&res["outcome"]),
                if sf.is_empty() {
                    "at equal results".into()
                } else {
                    sf.join(", ")
                }
            ),
            c.chunks[name].b1.clone(),
        ]);
    }
    table(
        o,
        &[
            "Suite",
            "Policy · method · seed",
            "Planned · started · unstarted",
            "Pass · wrong_message · timeout · interference · harness",
            "By flow",
            "foreign_seen · trials with it",
            "Cleanup failures · final clear · waits absent",
            "Suite wall ms",
            "Per-test wall ms",
            "Wait ms",
            "ack_to_return ms",
            "Target CPU user · system · total ms · throttled · OOM kills",
            "Peak memory.current · peak anon · mean MiB (samples)",
            "Client CPU ms",
            "Window · status",
            "1-min load before",
        ]
        .map(String::from),
        &body,
    );
}
