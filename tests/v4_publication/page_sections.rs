//! The write-up's section parts.

use std::collections::BTreeMap;
use std::fmt::Write;

use crate::derive::*;
use crate::page::*;
use crate::render::*;
use crate::sections::*;

fn or_dash(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::Null => "—".into(),
        serde_json::Value::String(x) => x.clone(),
        other => other.to_string(),
    }
}

pub fn targets_part(c: &Ctx, o: &mut String) {
    let ev = c.ev;
    writeln!(o, "## Targets\n").unwrap();
    writeln!(o, "Run `{RUN}`: the nine targets and their labels, as `report.json` states them (`labels`). The read path is the cost section's visibility check; the API and test-execution sections read every target over its HTTP API, GreenMail included.\n").unwrap();
    let body: Vec<Vec<String>> = arr(&ev.report["labels"])
        .iter()
        .map(|l| {
            vec![
                format!("`{}`", s(&l["target"])),
                or_dash(&l["source"]),
                or_dash(&l["version"]),
                or_dash(&l["runtime"]),
                or_dash(&l["storage_backend"]),
                or_dash(&l["search"]),
                or_dash(&l["read_path"]),
                or_dash(&l["retention_cap"]),
                or_dash(&l["integrity"]),
                or_dash(&l["does_not_start"]),
            ]
        })
        .collect();
    table(
        o,
        &[
            "Target",
            "Source",
            "Version",
            "Runtime",
            "Storage backend",
            "Search",
            "Read path (cost)",
            "Retention cap",
            "Integrity",
            "Does not start",
        ]
        .map(String::from),
        &body,
    );
}

pub fn method_part(c: &Ctx, o: &mut String) {
    let ev = c.ev;
    let p = &ev.protocol;
    let res = &p["resources"];
    let api = &p["api"];
    let te = &p["testexec"];
    let thr = &arr(&p["throughput"])[0];
    let w = &arr(&p["waits"])[0];
    writeln!(o, "## Method as run\n").unwrap();
    writeln!(o, "Everything below is the frozen protocol v4 ([`protocol.json`](protocol.json)) as the run executed it; 0132 §4 to §11 give the definitions.\n").unwrap();
    let mut prefixes: BTreeMap<String, usize> = BTreeMap::new();
    for ch in arr(&ev.chunks) {
        let cmd = s(&ch["command"]);
        let pre = cmd.split(" --unit=").next().unwrap().trim_end();
        let pre = pre.split(" -- ").next().unwrap();
        *prefixes.entry(pre.to_owned()).or_default() += 1;
    }
    let pre: Vec<String> = prefixes
        .iter()
        .map(|(k, v)| format!("`{k}` ({v} chunks)"))
        .collect();
    writeln!(o, "- **Chunks.** One driver or eval process per chunk, in plan order, under {}; the chunk deadline is {} ms. `/proc/loadavg` was read before and after each chunk.", pre.join(" or "), u(&res["chunk_deadline_ms"])).unwrap();
    writeln!(o, "- **Rotations.** Targets follow the protocol's cyclic orders by repetition (`statistics.orders`); the order each kind of chunk ran in, from the manifest's plan, is in the table below.").unwrap();
    writeln!(o, "- **Budget and placement.** Each target ran in its own cgroup v2 leaf (`{}`, placement `{}`): {} CPUs, {} MiB, swap {} MiB, {} tasks, {} open files; startup deadline {} ms, request deadline {} ms, cleanup deadline {} ms.",
        s(&res["mechanism"]), s(&res["cpu_placement"]), u(&res["cpus"]), u(&res["memory_mib"]), u(&res["swap_mib"]), u(&res["tasks"]), u(&res["open_files"]),
        u(&res["startup_deadline_ms"]), u(&res["request_deadline_ms"]), u(&res["cleanup_deadline_ms"])).unwrap();
    writeln!(o, "- **Sampling and windows.** A sampler on the client CPUs read the target leaf every {} ms (`memory.current`, `anon`, `file`, `kernel`, `pids.current`); `cpu.stat` and `memory.events` were read at the start and end of every measured window, and the leaf's `memory.peak` at teardown. A window is a cost cell's send-and-verify window, an API cell, a wait profile instance or a test-execution suite (§4.2). Its CPU is the target's user plus system time over the window; the sampler's own CPU is the driver's.", u(&res["sample_interval_ms"])).unwrap();
    writeln!(o, "- **Cost (§4.6, §5).** Four profiles, `{}`; each runs {} warmup and {} measured messages, {} repetitions, closed-loop sessions with one delivery outstanding each, send deadline {} ms and verify deadline {} ms. Idle points: 5 s after readiness with no traffic, the mean of the last 2 s (`idle_ready`). Startup is ready time and the target CPU to readiness.",
        profiles(ev).join("`, `"), u(&thr["warmup_messages"]), u(&thr["messages"]), u(&thr["repetitions"]), u(&thr["send_deadline_ms"]), u(&thr["verify_deadline_ms"])).unwrap();
    writeln!(o, "- **API (§6).** Surfaces `{}` (MCP revision `{}`); fills {} sent over SMTP at {} sessions to {} background recipients within {} ms, outside every measured window, with an idle point after each fill; the measured recipient holds {} messages. Each cell is {} warmup operations, then {} measured operations or {} ms, whichever comes first, at concurrency {}; operations the bound cut are `unstarted`. A clear of everything runs once per fill and repetition, as the last step, and its samples are published one by one. Before each MCP cell the surface idles at least one second (0132's addendum of 2026-11-18).",
        arr(&api["surfaces"]).iter().map(s).collect::<Vec<_>>().join("` and `"), s(&api["mcp_revision"]),
        arr(&api["fills"]).iter().map(|f| thousands(u(f))).collect::<Vec<_>>().join(", "),
        u(&api["fill_sessions"]), u(&api["background_recipients"]), u(&api["fill_deadline_ms"]), u(&api["recipient_messages"]),
        u(&api["warmup"]), u(&api["measured"]), u(&api["cell_deadline_ms"]),
        arr(&api["concurrency"]).iter().map(|x| u(x).to_string()).collect::<Vec<_>>().join(", ")).unwrap();
    writeln!(o, "- **Waits (§7).** Profiles `{}`, each on a fresh instance: {} present, {} future and {} empty waits per repetition, {} repetitions, deadline {} ms ({} ms for an empty wait). Each target's method per profile is in the waits tables.",
        wait_profiles(ev).join("`, `"), u(&w["present"]), u(&w["future"]), u(&w["empty"]), u(&w["repetitions"]), u(&w["deadline_ms"]), u(&w["empty_deadline_ms"])).unwrap();
    writeln!(o, "- **Test execution (§8).** {} tests per run, 20 per flow (`{}`), in the order `{}`, at parallelism {}, {} repetitions, each run on a fresh instance with the target's `{}` method; per-test deadline {} ms, suite deadline {} ms; recipients `{}`. Cleanup policy per tool is a label on its row.",
        u(&te["trials"]), arr(&te["flows"]).iter().map(s).collect::<Vec<_>>().join("`, `"), s(&te["order"]),
        parallelisms(ev).iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", "), u(&te["repetitions"]), s(&te["wait_profile"]),
        u(&te["test_deadline_ms"]), u(&te["suite_deadline_ms"]), s(&te["recipient_scheme"])).unwrap();
    writeln!(o, "- **Cleanup.** Every launch has a cleanup receipt in `launches.json`, and admission requires each (0132 §11.4).\n").unwrap();
    writeln!(o, "The order in which targets ran, by kind of chunk and repetition (run `{RUN}`, from `manifest.json`):\n").unwrap();
    let rot = rotations(ev);
    let n = repetitions(ev);
    let mut heads = vec!["Kind".to_string()];
    heads.extend((0..n).map(|r| format!("r{r}")));
    let body: Vec<Vec<String>> = rot
        .iter()
        .map(|(k, per)| {
            let mut v = vec![k.clone()];
            v.extend(per.iter().map(|ts| ts.join(", ")));
            v
        })
        .collect();
    table(o, &heads, &body);
    writeln!(o, "### Reading the tables\n").unwrap();
    let units = &ev.report["units"];
    writeln!(o, "- **Units.** Times are the controller's monotonic clock (`units.time`: \"{}\"); quantiles are \"{}\"; rates are \"{}\". Nanoseconds are shown as µs or ms, bytes as MiB (1,048,576 bytes) where a column says so.", s(&units["time"]), s(&units["quantiles"]), s(&units["rates"])).unwrap();
    writeln!(o, "- **Repetitions.** Where 0132 fixes the combination, the page follows it: cost, idle and startup figures are the report's own median over repetitions with the minimum and maximum beside it (§5.3), and wait timings are the report's pooled nearest-rank quantiles over every repetition's successful samples. Where 0132 does not fix it (API cells, test-execution suites, retention slopes), the page shows the median of the per-repetition values with their minimum and maximum, as `median [min, max]`: the middle value of an odd count, the mean of the two central values of an even one. A per-repetition percentile combined this way is a median of percentiles, not a pooled percentile. `(n=k of 3)` marks a figure that fewer repetitions than planned contributed to.").unwrap();
    writeln!(o, "- **Rounding.** Every figure that is not a whole number is rounded to three decimal places, to nearest with ties to even, at the final formatting step only; a whole number prints without decimals. Ranks compare the unrounded values, so two figures that print alike can rank apart. Loads are printed as `chunks.json` records them (two decimals).").unwrap();
    writeln!(o, "- **At equal results, and ranks.** Only a row at equal results by its section's rule is ranked, and only against rows of the same coordinate: cost, a cell the report ranks with no shortfall and every repetition exact (requested = accepted = visible, no fidelity mismatch, §5.2); idle and startup, the report's `ranked` with no shortfall; API, every planned repetition measured with exact = started = planned, a clean postcheck and the report's `at_equal_results`; waits, every repetition's window measured with every present and future wait observed, every empty wait correct, and no miss, duplicate, unrelated return or censored sample; test execution, every repetition's `at_equal_results` (every planned test passed with its cleanup proved). A rank is shown as `(#k)`. A row that is not at equal results keeps its figures and its shortfalls are named in its status. Fixed facts are ranked as facts; retention slopes are ranked only against the same N; a clear of everything is descriptive and never ranked.").unwrap();
    writeln!(o, "- **Load.** The last column of every per-target table of the four sections gives the 1-minute load before each repetition's chunk (for retention, before the zero-fill and the N-fill chunk). {}\n", load_sentence(c)).unwrap();
}

fn caption(o: &mut String, text: String) {
    writeln!(o, "{text}\n").unwrap();
}

pub fn cost_part(c: &Ctx, o: &mut String) {
    let ev = c.ev;
    writeln!(o, "## Cost to operate (0132 §4, §5)\n").unwrap();
    writeln!(o, "*Limits beside these figures:* the shared host's load (last column; *Limits* 1), the target CPUs' SMT siblings outside the owned set and the `powersave` governor (2), the CPU ceiling and `memory.current`'s reclaimable cache (3), and GreenMail's POP3 read path in this section (4).\n").unwrap();
    for (i, p) in profiles(ev).iter().enumerate() {
        let t = &arr(&ev.protocol["throughput"])[i];
        writeln!(o, "### `{p}`\n").unwrap();
        caption(
            o,
            format!(
                "Run `{RUN}`, profile `{p}`: {} {} session(s), {} measured messages per repetition after {} warmup, {} repetitions per target. Visible mail is an accepted id observed after the send window with subject, text and HTML checked; CPU is the target's user plus system over the send-and-verify window; peaks are sampled over that window. Figures are the report's median [min, max] over repetitions; counts are summed over them.",
                u(&t["sessions"]),
                s(&t["connection"]),
                u(&t["messages"]),
                u(&t["warmup_messages"]),
                u(&t["repetitions"])
            ),
        );
        rows_table(
            o,
            &group(c.rows, "cost", p),
            c.ranks,
            &COST_INFO.iter().copied().enumerate().collect::<Vec<_>>(),
            &all(4),
            None,
        );
    }
    writeln!(o, "### Idle memory and startup\n").unwrap();
    caption(
        o,
        format!(
            "Run `{RUN}`: the `idle_ready` point of each cost launch (mean `memory.current` and `anon` over the last 2 s of 5 s without traffic after readiness, and the scratch tree's allocated bytes), and its startup (ready time and target CPU to readiness). Figures are the report's median [min, max] over the repetitions of each profile."
        ),
    );
    let idle: Vec<&Row> = c.rows.iter().filter(|r| r.section == "idle").collect();
    rows_table(o, &idle, c.ranks, &[], &all(3), Some("Profile"));
    let start: Vec<&Row> = c.rows.iter().filter(|r| r.section == "startup").collect();
    rows_table(o, &start, c.ranks, &[], &all(2), Some("Profile"));
    writeln!(o, "### Fixed facts\n").unwrap();
    caption(
        o,
        format!(
            "Run `{RUN}`, `footprint.json`, computed once from the pinned bytes with no measurement window (§4.5). The bases differ by tool and are given per row; a runtime marked unpinned is not counted in the installed bytes, never counted as zero."
        ),
    );
    rows_table(
        o,
        &group(c.rows, "footprint", "fixed facts"),
        c.ranks,
        &FOOT_INFO.iter().copied().enumerate().collect::<Vec<_>>(),
        &all(2),
        None,
    );
    writeln!(o, "### MiB per 1,000 retained (§5.4)\n").unwrap();
    writeln!(o, "Run `{RUN}`, native surface. `report.json`'s own `mib_per_1k_retained` reads `{}`; that field is still owed. This page derives §5.4's figure from the committed `report-api.json` by its definition: within each repetition of a target's native surface, the zero-fill chunk's idle point (fill reached, retained 0) and the idle point of the largest fill that repetition reached with every message retained (retained = N), each from its own fresh launch; (idle_fill_N − idle_fill_0) × 1000 ÷ (N × 1,048,576), for `memory.current`, `anon` and the scratch tree's allocated bytes. Deltas keep their sign. Repetitions are combined only when they share N, as median [min, max]; endpoints are never mixed across repetitions or surfaces. Each repetition's endpoints are in the appendix. The MCP chunks' idle points are in the appendix too and are not used here.\n", s(&ev.report["mib_per_1k_retained"]["status"])).unwrap();
    let ret: Vec<&Row> = c.rows.iter().filter(|r| r.section == "retention").collect();
    rows_table(o, &ret, c.ranks, &[(0, "N")], &all(3), Some("Coordinate"));
}

/// One row per surface and target: how each fill level went, per repetition.
pub fn fill_rows(c: &Ctx) -> Vec<Vec<String>> {
    let ev = c.ev;
    let api = api_chunks(ev);
    let n = repetitions(ev);
    let mut out = Vec::new();
    for surface in ["native", "mcp"] {
        for t in targets(ev) {
            let mut v = vec![surface.to_string(), format!("`{t}`")];
            if let Some(nl) = not_launched(ev, surface, &t) {
                v.push(not_launched_text(nl));
                v.extend(fills(ev).iter().map(|_| "—".to_string()));
                out.push(v);
                continue;
            }
            let store = api[&(surface.to_string(), t.clone(), 0)][0].2["store"].clone();
            v.push(s(&store).into());
            for f in fills(ev) {
                let reps = &api[&(surface.to_string(), t.clone(), f)];
                let reached = reps
                    .iter()
                    .filter(|x| x.2["fill"]["reached"] == true)
                    .count();
                let mut cell = format!("{reached}/{n} reached");
                let misses: Vec<String> = reps
                    .iter()
                    .filter(|x| x.2["fill"]["reached"] != true)
                    .map(|x| format!("r{}: {}", x.0, s(&x.2["fill"]["detail"])))
                    .collect();
                if !misses.is_empty() {
                    cell = format!("{cell} ({})", misses.join("; "));
                }
                v.push(cell);
            }
            out.push(v);
        }
    }
    out
}

/// Per surface and target: every cell-repetition by its outcome.
pub fn coverage_rows(c: &Ctx) -> Vec<Vec<String>> {
    let ev = c.ev;
    let mut out = Vec::new();
    for surface in ["native", "mcp"] {
        for t in targets(ev) {
            let nl = arr(&ev.api["not_launched"])
                .iter()
                .filter(|x| x["surface"] == surface && x["target"] == t.as_str())
                .count();
            let cells: Vec<(&serde_json::Value, &serde_json::Value)> = arr(&ev.api["chunks"])
                .iter()
                .filter(|ch| ch["api"]["surface"] == surface && ch["api"]["target"] == t.as_str())
                .flat_map(|ch| {
                    arr(&ch["api"]["cells"])
                        .iter()
                        .map(move |c| (&ch["api"], c))
                })
                .collect();
            let eq = cells
                .iter()
                .filter(|(_, x)| x["status"] == "measured" && x["at_equal_results"] == true)
                .count();
            let ne = cells
                .iter()
                .filter(|(_, x)| x["status"] == "measured" && x["at_equal_results"] != true)
                .count();
            let fnr = cells
                .iter()
                .filter(|(_, x)| x["blocked"] == "fill_not_reached")
                .count();
            let wf = cells
                .iter()
                .filter(|(_, x)| x["blocked"] == "warmup_failed")
                .count();
            let other = cells.len() - eq - ne - fnr - wf;
            let ns: Vec<&str> = OPS
                .iter()
                .copied()
                .filter(|op| capability(ev, surface, &t, op).is_some())
                .collect();
            let wf_text = if wf > 0 && bridged(surface, &t) {
                format!("{wf} (cause not recorded; bridged)")
            } else {
                wf.to_string()
            };
            out.push(vec![
                surface.into(),
                format!("`{t}`"),
                cells.len().to_string(),
                eq.to_string(),
                ne.to_string(),
                fnr.to_string(),
                wf_text,
                other.to_string(),
                if ns.is_empty() {
                    "—".into()
                } else {
                    ns.join(", ")
                },
                if nl > 0 {
                    format!(
                        "{nl} ({})",
                        not_launched_text(not_launched(ev, surface, &t).unwrap())
                    )
                } else {
                    "0".into()
                },
            ]);
        }
    }
    out
}

pub fn capability_rows(ev: &Ev) -> Vec<Vec<String>> {
    let mut seen = Vec::new();
    let mut out = Vec::new();
    for ch in arr(&ev.api["chunks"]) {
        let a = &ch["api"];
        for cap in arr(&a["capabilities"]) {
            let key = (
                s(&a["surface"]).to_owned(),
                s(&a["target"]).to_owned(),
                s(&cap["operation"]).to_owned(),
            );
            if seen.contains(&key) {
                continue;
            }
            seen.push(key.clone());
            out.push(vec![
                key.0,
                format!("`{}`", key.1),
                format!("`{}`", key.2),
                s(&cap["status"]).into(),
                s(&cap["detail"]).into(),
                arr(&cap["cites"])
                    .iter()
                    .map(|x| format!("`{}`", s(x)))
                    .collect::<Vec<_>>()
                    .join("; "),
            ]);
        }
    }
    out.sort();
    out
}

pub fn api_part(c: &Ctx, o: &mut String) {
    let ev = c.ev;
    writeln!(o, "## API level, native and MCP (0132 §6)\n").unwrap();
    writeln!(o, "*Limits beside these figures:* the shared host's load (last column; *Limits* 1), the CPU layout and governor (2), the ceiling budget (3), the per-tool read paths and stores (4), and, for the MCP rows of Mailpit, MailHog and the MailSlurper source build, our bridge and adapters (5): the cause of their blocked warmups is not recorded, so none is attributed to the target, and the bridge hop is in their times. Swarmail answers `extract_code` and `extract_link` from fields extracted at ingest (0005, method `ingest`); for every other tool the client reads the message and runs the frozen extractor (`client_extract`), and that time is counted. GreenMail is read over its REST API here.\n").unwrap();
    writeln!(o, "### Fills and stores\n").unwrap();
    caption(
        o,
        format!(
            "Run `{RUN}`: each API chunk's fill (one fresh launch per surface, target, repetition and fill level). A fill not reached within its deadline blocks that chunk's cells as `fill_not_reached`."
        ),
    );
    let mut heads = vec!["Surface".to_string(), "Target".into(), "Store".into()];
    heads.extend(fills(ev).iter().map(|f| format!("Fill {}", thousands(*f))));
    table(o, &heads, &fill_rows(c));
    writeln!(o, "### Every cell-repetition by outcome\n").unwrap();
    caption(
        o,
        format!(
            "Run `{RUN}`: every API cell of every repetition and fill, counted by outcome. Each is listed one by one in the appendix, *API cells by repetition*."
        ),
    );
    table(
        o,
        &[
            "Surface",
            "Target",
            "Cell-repetitions",
            "Measured, at equal results",
            "Measured, not at equal results",
            "Blocked: fill_not_reached",
            "Blocked: warmup_failed",
            "Other",
            "Operations not supported",
            "Chunks not launched",
        ]
        .map(String::from),
        &coverage_rows(c),
    );
    writeln!(o, "### Capabilities not supported\n").unwrap();
    caption(
        o,
        format!(
            "Run `{RUN}`: each operation a target does not support on a surface, with the citation `report-api.json` gives. Unsupported is a row (§6.3)."
        ),
    );
    table(
        o,
        &[
            "Surface",
            "Target",
            "Operation",
            "Status",
            "Detail",
            "Citations",
        ]
        .map(String::from),
        &capability_rows(ev),
    );
    for surface in ["native", "mcp"] {
        writeln!(
            o,
            "### {} surface at fill 10,000 and concurrency 8\n",
            if surface == "native" { "Native" } else { "MCP" }
        )
        .unwrap();
        caption(
            o,
            format!(
                "Run `{RUN}`, surface `{surface}`, fill 10,000, 8 closed-loop clients: per repetition {} measured operations after {} warmup, or fewer when the {} ms bound cut them. p50, p95 and p99 are nearest-rank over each repetition's successful operations; exact operations per second are over the cell's client window; CPU is the target's per started operation. Figures are median [min, max] over repetitions; counts are summed. A cell answered with inexact fidelity has no quantile here, because these are over successful operations only (0132 §6.6); its latency is kept (§6.1), and the appendix's by-cell rows give the inexact operations' count, median and maximum. Every other fill and concurrency, and each repetition, is in the appendix.{}",
                u(&ev.protocol["api"]["measured"]),
                u(&ev.protocol["api"]["warmup"]),
                u(&ev.protocol["api"]["cell_deadline_ms"]),
                if surface == "mcp" {
                    " The bridged rows carry the bridge hop, and the cause of their blocked warmups is not recorded, so none is attributed to the target."
                } else {
                    ""
                }
            ),
        );
        let rows: Vec<&Row> = c
            .rows
            .iter()
            .filter(|r| {
                r.section == "api"
                    && r.group.starts_with(&format!("{surface} · fill 10000 · "))
                    && r.group.ends_with(" · c8")
            })
            .collect();
        rows_table(
            o,
            &rows,
            c.ranks,
            &[(0, API_INFO[0]), (1, API_INFO[1]), (2, API_INFO[2])],
            &all(5),
            Some("Coordinate"),
        );
    }
}

pub fn waits_part(c: &Ctx, o: &mut String) {
    let ev = c.ev;
    writeln!(o, "## Waits (0132 §7)\n").unwrap();
    writeln!(o, "*Limits beside these figures:* the shared host's load (last column; *Limits* 1), the CPU layout and governor (2) and the ceiling budget (3). The primary figure is future mail's `ack_to_return`, SMTP `250` to the waiting client's return, signed: a negative value would be a return before the acknowledgement.\n").unwrap();
    for p in wait_profiles(ev) {
        let w = find(&ev.protocol["waits"], &[("name", &p)]).unwrap();
        writeln!(o, "### `{p}`\n").unwrap();
        caption(
            o,
            format!(
                "Run `{RUN}`, profile `{p}`: per repetition {} present, {} future and {} empty waits, {} repetitions on fresh instances, deadline {} ms ({} ms empty). Timings are the report's pooled nearest-rank quantiles over every repetition's successful samples, in µs; a censored wait is counted, not timed. Outcomes are summed over repetitions; target CPU and peak memory are median [min, max] over the repetitions' windows.",
                u(&w["present"]),
                u(&w["future"]),
                u(&w["empty"]),
                u(&w["repetitions"]),
                u(&w["deadline_ms"]),
                u(&w["empty_deadline_ms"])
            ),
        );
        let rows = group(c.rows, "waits", &p);
        rows_table(o, &rows, c.ranks, &[(0, WAIT_INFO[0])], &all(9), None);
        rows_table(
            o,
            &rows,
            c.ranks,
            &[
                (0, WAIT_INFO[0]),
                (1, WAIT_INFO[1]),
                (2, WAIT_INFO[2]),
                (3, WAIT_INFO[3]),
            ],
            &[9, 10],
            None,
        );
    }
}

pub fn testexec_part(c: &Ctx, o: &mut String) {
    let ev = c.ev;
    writeln!(o, "## Test execution (0132 §8)\n").unwrap();
    writeln!(o, "*Limits beside these figures, the first one first:*\n").unwrap();
    writeln!(o, "1. {}", harness_reading(c.ev)).unwrap();
    writeln!(o, "2. The shared host's load is in the last column (*Limits* 1); the CPU layout and governor (2) and the ceiling budget (3) hold here too. `foreign_seen` is an observation, not a failure: other tests' messages the tool's own filter returned and the exact match dropped. 0132 §8.5 reports it per test; the committed report keeps each suite's total and the number of its trials with any (`trials_with_foreign_seen`), and the per-test values are in the sealed chunks, which are not in the repository.\n").unwrap();
    let te = &ev.protocol["testexec"];
    for p in parallelisms(ev) {
        let g = format!("parallelism {p}");
        writeln!(o, "### Parallelism {p}\n").unwrap();
        caption(
            o,
            format!(
                "Run `{RUN}`, parallelism {p}: {} tests per run, {} repetitions, each on a fresh instance with the target's `{}` method. Suite wall is first test start to last test end; per-test wall, wait and `ack_to_return` are each repetition's own p50 or p95, shown as the median [min, max] of the three; target CPU and peak memory are over the suite window, client CPU from `rusage`. Class counts are summed over repetitions, per flow in the appendix.",
                u(&te["trials"]),
                u(&te["repetitions"]),
                s(&te["wait_profile"])
            ),
        );
        let rows = group(c.rows, "testexec", &g);
        rows_table(o, &rows, c.ranks, &[(0, TEST_INFO[0])], &all(7), None);
        rows_table(
            o,
            &rows,
            c.ranks,
            &[
                (1, TEST_INFO[1]),
                (2, TEST_INFO[2]),
                (3, TEST_INFO[3]),
                (4, TEST_INFO[4]),
                (5, TEST_INFO[5]),
            ],
            &[7, 8, 9],
            None,
        );
    }
}

/// One figure of the operator's table: the section's own text and rank, or
/// the figure marked unranked.
fn op_fig(c: &Ctx, row: Option<&Row>, metric: &str) -> String {
    let Some(r) = row else { return "—".into() };
    let f = r.figs.iter().find(|f| f.metric == metric).unwrap();
    if f.value.is_none() {
        return "—".into();
    }
    let t = ranked(r, f, c.ranks);
    if r.eligible {
        t
    } else {
        format!("{t} (unranked)")
    }
}

/// The rows 0132 §13.2's table reads for one target: the headline cost
/// profile, its idle point and startup, the fixed facts, the retention
/// slope, native `get` and `search` at fill 10,000 and concurrency 8,
/// `wait-best` and the suite at parallelism 8. The operator's table and the
/// README lead (decision 0146) both select through this one function.
pub struct Pick<'a> {
    pub cost: Option<&'a Row>,
    pub idle: Option<&'a Row>,
    pub start: Option<&'a Row>,
    pub foot: Option<&'a Row>,
    pub ret: Option<&'a Row>,
    pub get: Option<&'a Row>,
    pub search: Option<&'a Row>,
    pub wait: Option<&'a Row>,
    pub suite: Option<&'a Row>,
}

pub fn pick<'a>(c: &Ctx<'a>, t: &str) -> Pick<'a> {
    let headline = s(&c.ev.protocol["headline"]["profile"]);
    let rows: &'a [Row] = c.rows;
    let key = |op: usize| Key {
        op,
        conc: 8,
        scope: String::new(),
    };
    Pick {
        cost: find_row(rows, "cost", headline, t),
        idle: find_row(rows, "idle", headline, t),
        start: find_row(rows, "startup", headline, t),
        foot: find_row(rows, "footprint", "fixed facts", t),
        ret: rows
            .iter()
            .find(|r| r.section == "retention" && r.target == t),
        get: find_row(rows, "api", &api_group("native", 10000, &key(2)), t),
        search: find_row(rows, "api", &api_group("native", 10000, &key(1)), t),
        wait: find_row(rows, "waits", "wait-best", t),
        suite: find_row(rows, "testexec", "parallelism 8", t),
    }
}

pub fn operator_rows(c: &Ctx) -> Vec<Vec<String>> {
    let ev = c.ev;
    let mut out = Vec::new();
    for t in targets(ev) {
        let Pick {
            cost,
            idle,
            start,
            foot,
            ret,
            get,
            search,
            wait,
            suite,
        } = pick(c, &t);
        let mut short = Vec::new();
        for (name, r) in [
            ("cost", cost),
            ("idle", idle),
            ("startup", start),
            ("retention", ret),
            ("get", get),
            ("search", search),
            ("wait-best", wait),
            ("suite", suite),
        ] {
            if let Some(r) = r
                && !r.eligible
                && !r.why.is_empty()
                && !short.iter().any(|(_, w): &(&str, String)| *w == r.why)
            {
                short.push((name, r.why.clone()));
            }
        }
        let shortfalls = if short.is_empty() {
            "at equal results".into()
        } else {
            short
                .iter()
                .map(|(n, w)| format!("{n}: {w}"))
                .collect::<Vec<_>>()
                .join("; ")
        };
        out.push(vec![
            format!("`{t}`"),
            op_fig(c, cost, "visible_per_cpu_second"),
            format!(
                "{} · anon {}",
                op_fig(c, cost, "peak_memory_mib"),
                op_fig(c, cost, "peak_anon_mib")
            ),
            op_fig(c, idle, "idle_memory_mib"),
            match ret {
                Some(r) if r.eligible => format!(
                    "{} (N = {})",
                    op_fig(c, Some(r), "mib_per_1k_retained_current"),
                    r.info[0]
                ),
                _ => "—".into(),
            },
            op_fig(c, foot, "installed_bytes"),
            format!(
                "{} · {}",
                op_fig(c, start, "ready_ms"),
                op_fig(c, start, "cpu_ms_to_ready")
            ),
            format!(
                "{} · {}",
                op_fig(c, get, "p50_us"),
                op_fig(c, get, "p95_us")
            ),
            format!(
                "{} · {}",
                op_fig(c, search, "p50_us"),
                op_fig(c, search, "p95_us")
            ),
            match wait {
                Some(w) if w.figs[0].value.is_some() => format!(
                    "{} · {} ({})",
                    op_fig(c, wait, "ack_to_return_p50_us"),
                    op_fig(c, wait, "ack_to_return_p95_us"),
                    w.info[0]
                ),
                Some(w) if w.info[0] != "—" => format!("— ({})", w.info[0]),
                _ => "—".into(),
            },
            match suite {
                Some(r) if r.info[0] != "—" => {
                    format!("{} · {}", op_fig(c, suite, "suite_wall_ms"), r.info[2])
                }
                _ => "—".into(),
            },
            shortfalls,
        ]);
    }
    out
}

pub fn operator_part(c: &Ctx, o: &mut String) {
    let ev = c.ev;
    writeln!(o, "## The operator's table (0132 §13.2)\n").unwrap();
    writeln!(o, "*Limits beside these figures:* the shared host's load and CPU layout (*Limits* 1, 2), the ceiling budget and reclaimable cache (3), unmatched storage and per-tool read paths (4), and for the suite column the `harness` class (6), with the suite kept as frozen by the operator's ruling of 2026-12-08 (#439, option 1). Agent success is not a server measure here, and nothing ranks servers by agent-session time (0132 §9.7).\n").unwrap();
    writeln!(o, "The row 0132 §13.2 describes, as an ordinary table of this page so the operator can rule from it; it is not README text and claims nothing. Every figure is the same row, eligibility, rank and spread as in the section tables above, from run `{RUN}`: cost to operate at `{}` (visible mail per target CPU-second, peak `memory.current` and `anon` MiB), its `idle_ready` MiB, MiB per 1,000 retained (`memory.current`, at the N shown, derived on this page while the report's own field is owed), installed bytes, startup (ready ms · target CPU-ms to ready, at `{}`); native `get` and `search` p50 · p95 µs at fill 10,000 and concurrency 8 (a `get` answered with inexact fidelity shows `— · —` and its shortfall: its latency is kept, in the appendix's by-cell rows); `wait-best` future `ack_to_return` p50 · p95 µs with each tool's method; and the suite wall ms at parallelism 8 with the class counts summed over its three runs (pass · wrong_message · timeout · interference · harness, of 300). Cost, idle and startup are the report's median [min, max]; the others are as their sections say. `(#k)` is the rank among the rows at equal results at that coordinate; in the MiB per 1,000 retained column the coordinate includes the N shown, so a rank there compares only rows of the same N. The 1-minute load each repetition ran under stands beside the same figures in the section tables.\n",
        s(&ev.protocol["headline"]["profile"]), s(&ev.protocol["headline"]["profile"])).unwrap();
    table(
        o,
        &[
            "Target",
            "Visible per target CPU-s",
            "Peak MiB · anon",
            "idle_ready MiB",
            "MiB per 1,000 retained",
            "Installed bytes",
            "Ready ms · CPU-ms to ready",
            "get p50 · p95 µs",
            "search p50 · p95 µs",
            "wait-best ack_to_return p50 · p95 µs (method)",
            "Suite wall ms · classes (p8)",
            "Shortfalls",
        ]
        .map(String::from),
        &operator_rows(c),
    );
}

pub fn reproduce_part(c: &Ctx, o: &mut String) {
    let ev = c.ev;
    writeln!(o, "## Reproduce\n").unwrap();
    writeln!(
        o,
        "The one command of 0132 §11, as `reproduce.txt` records it:\n"
    )
    .unwrap();
    writeln!(o, "```bash\n{}```\n", ev.reproduce).unwrap();
    let count = ev.reproduce.matches("{landing}").count();
    writeln!(o, "`{{landing}}` is not part of the command. It stands for the dispatcher host's landing directory, a path under a home directory that is not committed: `reproduce.txt` writes it as `{{landing}}` in {count} places, `chunks.json` and `launches.json` in theirs, and nothing else in those files changed. `published.sha256` names each file's sealed digest; replacing `{{landing}}` with the directory restores the sealed bytes, which the staging checked (receipt). To reproduce, give the command an empty output directory of your own and the pinned executables lock v5 names. A new run starts empty; this one is never resumed (0091 §6).\n").unwrap();
    writeln!(o, "## Files\n").unwrap();
    writeln!(o, "Run `{RUN}`. Every figure on this page and in the appendix is derived by `tests/v4_publication.rs` from these committed files, and the test fails when a page and the derivation differ in any byte. The raw samples are not in the repository; `samples.sha256` gives each chunk's digest and size, and no figure needs them.\n").unwrap();
    let body: Vec<Vec<String>> = crate::evidence::SEALED
        .iter()
        .chain(["index.json", "samples.sha256", "published.sha256"].iter())
        .map(|f| vec![format!("[`{f}`](v4-2026-12-06/{f})")])
        .collect();
    table(o, &["File (under `v4-2026-12-06/`)".into()], &body);
    writeln!(o, "The appendix: [`v4-2026-12-06-cells.md`](v4-2026-12-06-cells.md). The staging receipt: [`specs/v4-publication/collection-2026-12-06/RECEIPT.md`](../../specs/v4-publication/collection-2026-12-06/RECEIPT.md).").unwrap();
}
