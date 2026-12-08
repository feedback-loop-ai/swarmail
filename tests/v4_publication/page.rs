//! The write-up, `docs/evals/v4-2026-12-06.md`.

use std::collections::BTreeMap;
use std::fmt::Write;

use crate::derive::*;
use crate::render::*;
use crate::sections::*;

pub struct Ctx<'a> {
    pub ev: &'a Ev,
    pub chunks: &'a BTreeMap<String, Chunk>,
    pub rows: &'a [Row],
    pub ranks: &'a Ranks,
}

/// The kind of a chunk: its section, and the surface for the API.
pub fn kind(chunk: &str) -> String {
    let mut p = chunk.split('.');
    let first = p.next().unwrap();
    if first == "api" {
        format!("api.{}", p.next().unwrap())
    } else {
        first.into()
    }
}

pub const KIND_NAMES: [(&str, &str); 5] = [
    ("cost", "cost"),
    ("waits", "waits"),
    ("api.native", "API, native"),
    ("api.mcp", "API, MCP"),
    ("testexec", "test execution"),
];

/// The order in which targets ran in each kind of chunk and repetition,
/// read from the manifest's plan.
pub fn rotations(ev: &Ev) -> Vec<(String, Vec<Vec<String>>)> {
    let n = repetitions(ev);
    KIND_NAMES
        .iter()
        .map(|(k, name)| {
            let mut per: Vec<Vec<String>> = vec![Vec::new(); n];
            for c in arr(&ev.manifest["chunks"]).iter().map(s) {
                if kind(c) != *k {
                    continue;
                }
                let parts: Vec<&str> = c.split('.').collect();
                let (t, r) = match *k {
                    "api.native" | "api.mcp" => (parts[2], parts[3]),
                    "testexec" => (parts[1], parts[3]),
                    _ => (parts[1], parts[2]),
                };
                let r: usize = r[1..].parse().unwrap();
                if !per[r].iter().any(|x| x == t) {
                    per[r].push(t.into());
                }
            }
            (name.to_string(), per)
        })
        .collect()
}

pub fn exits(ev: &Ev, chunks: &BTreeMap<String, Chunk>) -> Vec<(String, usize, usize, usize, i64)> {
    KIND_NAMES
        .iter()
        .map(|(k, name)| {
            let mine: Vec<&Chunk> = arr(&ev.manifest["chunks"])
                .iter()
                .map(s)
                .filter(|c| kind(c) == *k)
                .map(|c| &chunks[c])
                .collect();
            (
                name.to_string(),
                mine.len(),
                mine.iter().filter(|c| c.exit == 0).count(),
                mine.iter().filter(|c| c.exit == 1).count(),
                mine.iter().map(|c| c.wall_ms).sum(),
            )
        })
        .collect()
}

pub fn render(c: &Ctx) -> String {
    let mut o = String::new();
    head_part(c, &mut o);
    losses_part(c, &mut o);
    limits_part(c, &mut o);
    crate::page_sections::targets_part(c, &mut o);
    crate::page_sections::method_part(c, &mut o);
    crate::page_sections::cost_part(c, &mut o);
    crate::page_sections::api_part(c, &mut o);
    crate::page_sections::waits_part(c, &mut o);
    crate::page_sections::testexec_part(c, &mut o);
    crate::page_sections::operator_part(c, &mut o);
    crate::page_sections::reproduce_part(c, &mut o);
    o
}

fn head_part(c: &Ctx, o: &mut String) {
    let ev = c.ev;
    let r = &ev.report;
    let m = &ev.manifest;
    let res = &ev.protocol["resources"];
    let n_chunks = arr(&m["chunks"]).len();
    writeln!(o, "# Protocol v4 collection, 2026-12-06: cost to operate, API level, waits and test execution\n").unwrap();
    writeln!(o, "This page publishes the admitted protocol v4 collection of 2026-12-06 (story E of accepted decision [0132](../decisions/0132-mail-comparison-protocol-v4.md), §12; part of #351 and #349). It is **raw measurement, not a claim**. It says what the report says of itself, and nothing more:\n").unwrap();
    let rows = vec![
        vec!["`evidence`".into(), format!("`{}`", r["evidence"])],
        vec![
            "`storage_profile`".into(),
            format!(
                "`{}`: each target keeps its own backend",
                s(&r["storage_profile"])
            ),
        ],
        vec![
            "`resource_profile`".into(),
            format!(
                "`{}`: the cgroup v2 profile of {} CPUs and {} MiB per target (`{}`)",
                s(&r["resource_profile"]),
                u(&res["cpus"]),
                u(&res["memory_mib"]),
                s(&res["mechanism"])
            ),
        ],
        vec![
            "`claim.scope`".into(),
            format!("`{}`", s(&r["claim"]["scope"])),
        ],
        vec!["`mode`".into(), format!("`{}`", s(&r["mode"]))],
    ];
    table(o, &["Report field".into(), "Value".into()], &rows);
    writeln!(o, "The report's `claim.statement`, verbatim:\n").unwrap();
    writeln!(o, "> {}\n", s(&r["claim"]["statement"])).unwrap();
    writeln!(o, "No comparison figure on this page is a claim, and nothing here changes what the top-level README or [`docs/guide/benchmarks.md`](../guide/benchmarks.md) may quote: lifting their \"no comparison figure\" lines, and what the README headline may say, is the operator's ruling after this page is on main (0132 §13). The table that ruling would read from is [below](#the-operators-table-0132-132), as an ordinary table of this page. Every cell, repetition and coordinate of the run is in the appendix, [`v4-2026-12-06-cells.md`](v4-2026-12-06-cells.md).\n").unwrap();

    writeln!(o, "## The run\n").unwrap();
    let (nl, nc) = launch_totals(c);
    let mut rows = vec![
        vec![
            "Run".into(),
            format!("`{}`, `mode: {}`", s(&m["run_id"]), s(&m["mode"])),
        ],
        vec![
            "Protocol".into(),
            format!(
                "`{}`, status `{}`, sha256 `{}`, byte-identical to the active [`protocol.json`](protocol.json)",
                s(&m["protocol_id"]),
                s(&m["protocol_status"]),
                s(&m["protocol_sha256"])
            ),
        ],
        vec![
            "Source lock".into(),
            format!(
                "lock v5, sha256 `{}`, byte-identical to the active [`sources.lock.json`](sources.lock.json)",
                s(&m["sources_sha256"])
            ),
        ],
        vec![
            "Candidate".into(),
            format!(
                "main `{}` (the freeze, #442), `candidate_dirty` {}; built by the wrapper as `cargo build --release --locked --bin swarmail`",
                s(&m["candidate_commit"]),
                m["candidate_dirty"]
            ),
        ],
        vec![
            "Chunks".into(),
            format!(
                "{n_chunks} planned, {n_chunks} run, {n_chunks} sealed, every scope clean (`chunks.json`)"
            ),
        ],
    ];
    let ex = exits(ev, c.chunks);
    let total0: usize = ex.iter().map(|e| e.2).sum();
    let total1: usize = ex.iter().map(|e| e.3).sum();
    rows.push(vec!["Exits".into(), format!(
        "{total0} chunks exit 0 and {total1} exit 1. Exit 1 is the wrapper's code for a sealed chunk with a target's own failure (a wrong result, a failure or a timeout in a measured row, 0132 §11.3); no chunk exited 2, and none ran twice")]);
    rows.push(vec!["Launches".into(), format!(
        "{nl} launches in `launches.json`, each with a cleanup receipt ({nc}), every one with `cgroup_removed: true`")]);
    rows.push(vec!["Admission".into(), "admitted twice. The wrapper ran `admit-v4 --seal`, then `admit-v4`: \"sealed with 264 chunks\", \"admitted with 264 chunks\". On 2026-12-07 the dispatcher ran `admit-v4` again on the sealed directory, outside the wrapper, with the same frozen driver and executables: exit 0, \"admitted with 264 chunks\", and the eleven artifacts `index.json` names matched their digests ([staging receipt](../../specs/v4-publication/collection-2026-12-06/RECEIPT.md))".into()]);
    rows.push(vec![
        "Overall wrapper exit".into(),
        "1: sealed, with targets' own failures (staging receipt)".into(),
    ]);
    table(o, &["Fact".into(), "Value".into()], &rows);
    let mut exrows = Vec::new();
    for (name, n, e0, e1, wall) in &ex {
        exrows.push(vec![
            name.clone(),
            n.to_string(),
            e0.to_string(),
            e1.to_string(),
            format!("{} min", f3(*wall as f64 / 60_000.0)),
        ]);
    }
    writeln!(o, "Chunks by kind, from `chunks.json` (run `{RUN}`; wall time summed over the kind's chunks):\n").unwrap();
    table(
        o,
        &[
            "Kind".into(),
            "Chunks".into(),
            "Exit 0".into(),
            "Exit 1".into(),
            "Summed wall time".into(),
        ],
        &exrows,
    );
}

/// Launches and cleanup receipts in `launches.json`; every cleanup must
/// have removed its cgroup.
pub fn launch_totals(_c: &Ctx) -> (usize, usize) {
    let l = crate::evidence::root()
        .join(crate::evidence::DIR)
        .join("launches.json");
    let v: serde_json::Value = serde_json::from_slice(&std::fs::read(l).unwrap()).unwrap();
    let launches = arr(&v).iter().map(|x| arr(&x["launches"]).len()).sum();
    let cleanups: Vec<&serde_json::Value> =
        arr(&v).iter().flat_map(|x| arr(&x["cleanups"])).collect();
    assert!(cleanups.iter().all(|x| x["cgroup_removed"] == true));
    (launches, cleanups.len())
}

pub fn section_name(section: &str) -> &'static str {
    match section {
        "cost" => "Cost to operate (§5.3)",
        "idle" => "Idle memory (`idle_ready`, §5.4)",
        "startup" => "Startup (§5.5)",
        "footprint" => "Fixed facts (§5.5)",
        "retention" => "MiB per 1,000 retained (§5.4)",
        "api" => "API level (§6)",
        "waits" => "Waits (§7)",
        "testexec" => "Test execution (§8)",
        other => panic!("{other}"),
    }
}

pub const SECTIONS: [&str; 8] = [
    "cost",
    "idle",
    "startup",
    "footprint",
    "retention",
    "api",
    "waits",
    "testexec",
];

fn losses_part(c: &Ctx, o: &mut String) {
    let losses = losses(c.rows, c.ranks);
    let short = short_rows(c.rows);
    writeln!(o, "## Losses first\n").unwrap();
    writeln!(o, "This section comes before every other result, by a rule and not by judgment (0132 §9.6). It is computed by the same derivation as every table below, from the same rows of run `{RUN}`. A figure is ranked only when its row is at equal results by its section's rule (*Reading the tables*, below); a row that is not is never ranked against one that is, and its figures stay published beside its shortfall. Within one coordinate, a ranked figure's rank is one more than the number of ranked rows with a strictly better unrounded value, so a shared optimum is first. Every figure on which Swarmail's rank is not 1 is listed, and every Swarmail row that is not at equal results.\n").unwrap();
    writeln!(o, "*Limits beside these figures:* every figure below, from run `{RUN}`, is a median [min, max] over repetitions run on a shared host (*Limits* 1, 2); the 1-minute load each repetition ran under stands beside the same figure in its section's table, so a gap smaller than the spread between repetitions can be read against it. The test-execution rows carry the `harness` limit (6).\n").unwrap();
    writeln!(
        o,
        "### Where Swarmail is not first: {} ranked figures\n",
        losses.len()
    )
    .unwrap();
    let mut counts = Vec::new();
    for sec in SECTIONS {
        let ranked_sw = c
            .ranks
            .keys()
            .filter(|(s2, _, t, _)| s2 == sec && t == SWARMAIL)
            .count();
        let lost = losses.iter().filter(|l| l.section == sec).count();
        counts.push(vec![
            section_name(sec).into(),
            lost.to_string(),
            ranked_sw.to_string(),
        ]);
    }
    table(
        o,
        &[
            "Section".into(),
            "Swarmail not first".into(),
            "Swarmail figures ranked".into(),
        ],
        &counts,
    );
    writeln!(o, "Run `{RUN}`. Each list gives the coordinate, the metric, Swarmail's figure with its rank among the ranked rows, and the first figure and target. Figures are `median [min, max]` over repetitions unless the section says otherwise.\n").unwrap();
    for sec in SECTIONS {
        let mine: Vec<&Loss> = losses.iter().filter(|l| l.section == sec).collect();
        if mine.is_empty() {
            continue;
        }
        writeln!(o, "#### {}: {}\n", section_name(sec), mine.len()).unwrap();
        let body: Vec<Vec<String>> = mine
            .iter()
            .map(|l| {
                vec![
                    l.group.clone(),
                    head(l.metric),
                    format!("{} (#{} of {})", l.swarmail, l.rank, l.of),
                    l.first.clone(),
                    l.first_targets
                        .iter()
                        .map(|t| format!("`{t}`"))
                        .collect::<Vec<_>>()
                        .join(", "),
                ]
            })
            .collect();
        table(
            o,
            &[
                "Coordinate".into(),
                "Metric".into(),
                "Swarmail".into(),
                "First".into(),
                "First is".into(),
            ],
            &body,
        );
    }
    writeln!(
        o,
        "### Swarmail rows not at equal results: {}\n",
        short.len()
    )
    .unwrap();
    if short.is_empty() {
        let mut parts = Vec::new();
        for sec in SECTIONS {
            let n = c
                .rows
                .iter()
                .filter(|r| r.section == sec && r.target == SWARMAIL)
                .count();
            parts.push(format!("{} {n}", section_name(sec)));
        }
        writeln!(o, "None. Every Swarmail row of the run is at equal results by its section's rule, in every repetition: {}.\n", parts.join(", ")).unwrap();
    } else {
        let body: Vec<Vec<String>> = short
            .iter()
            .map(|r| {
                vec![
                    section_name(r.section).into(),
                    r.group.clone(),
                    r.why.clone(),
                ]
            })
            .collect();
        table(
            o,
            &["Section".into(), "Coordinate".into(), "Shortfalls".into()],
            &body,
        );
    }
}

/// Bridged MCP cells blocked at warmup, by target; and the native ones.
pub fn warmup_blocks(ev: &Ev) -> (BTreeMap<String, usize>, BTreeMap<String, usize>) {
    let mut mcp = BTreeMap::new();
    let mut native = BTreeMap::new();
    for ch in arr(&ev.api["chunks"]) {
        let a = &ch["api"];
        let n = arr(&a["cells"])
            .iter()
            .filter(|c| c["blocked"] == "warmup_failed")
            .count();
        if n == 0 {
            continue;
        }
        let t = s(&a["target"]).to_owned();
        if bridged(s(&a["surface"]), &t) {
            *mcp.entry(t).or_default() += n;
        } else {
            let fill = s(&ch["chunk"]).rsplit_once(".f").unwrap().1.to_owned();
            *native
                .entry(format!("{t}, {} surface, fill {fill}", s(&a["surface"])))
                .or_default() += n;
        }
    }
    (mcp, native)
}

pub fn counts_text(m: &BTreeMap<String, usize>) -> String {
    m.iter()
        .map(|(k, v)| format!("{k}: {v}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The reports' raw bytes name neither admission refusal.
pub fn busy_absent() -> bool {
    let d = crate::evidence::root().join(crate::evidence::DIR);
    [
        "report.json",
        "report-api.json",
        "report-cost.json",
        "report-testexec.json",
        "report-waits.json",
    ]
    .iter()
    .all(|f| {
        let t = std::fs::read_to_string(d.join(f)).unwrap();
        !t.contains("busy_bridge") && !t.contains("busy_adapter")
    })
}

pub fn limits(ev: &Ev) -> serde_json::Value {
    let l = crate::evidence::root()
        .join(crate::evidence::DIR)
        .join("launches.json");
    let v: serde_json::Value = serde_json::from_slice(&std::fs::read(l).unwrap()).unwrap();
    let all: Vec<&serde_json::Value> = arr(&v)
        .iter()
        .flat_map(|x| arr(&x["launches"]))
        .map(|x| &x["limits"])
        .collect();
    assert!(
        all.iter().all(|x| *x == all[0]),
        "every launch has the same limits"
    );
    let _ = ev;
    all[0].clone()
}

/// `harness` totals per target and parallelism, summed over repetitions,
/// in the report's target order; only targets with any.
pub fn harness_totals(ev: &Ev) -> Vec<(String, [u64; 3])> {
    let mut out: Vec<(String, [u64; 3])> = Vec::new();
    for ch in arr(&ev.testexec["chunks"]) {
        let x = &ch["testexec"];
        let coord: Vec<&str> = s(&x["coordinate"]).split('.').collect();
        let slot = match coord[2] {
            "p1" => 0,
            "p8" => 1,
            "p32" => 2,
            p => panic!("parallelism {p}"),
        };
        let i = match out.iter().position(|(t, _)| t == coord[1]) {
            Some(i) => i,
            None => {
                out.push((coord[1].to_string(), [0; 3]));
                out.len() - 1
            }
        };
        out[i].1[slot] += u(&x["by_class"]["harness"]);
    }
    out.retain(|(_, h)| h.iter().any(|n| *n > 0));
    out
}

pub fn harness_reading(ev: &Ev) -> String {
    let totals: Vec<String> = harness_totals(ev)
        .iter()
        .map(|(t, h)| format!("{} · {} · {} for `{t}`", h[0], h[1], h[2]))
        .collect();
    let mut r = String::from(HARNESS_HEAD);
    r.push_str(&totals.join(", "));
    r.push_str(HARNESS_MID);
    r.push_str(HARNESS_REST);
    r
}

const HARNESS_HEAD: &str = "**Test execution: the suite's `harness` class.** On 2026-12-08 the operator ruled on the suite (#439), option 1: keep the suite as frozen and say this on the published page, first among the limits of the MailSlurper rows. The dispatcher's reading, in #439's comments of 2026-12-07: the strict client's refusal of a moving listing shows at every parallelism, 1, 8 and 32, and grows with it; every MailSlurper `harness` row but one is `operation: scan: incomplete`; MailHog's one `harness` row at parallelism 8 is `operation: scan: incomplete` too; and of MailHog's 37 at parallelism 32, 34 are in one repetition (`testexec.mailhog.p32.r0`) and are transport failures (fixture deliveries, reads and cleanups that failed in transport, and a reset stream), and the other three are by-id reads answered with another id (`operation: fetch: wrong_id`). That reading rests on the per-test rows of the sealed chunks, which are not in the repository: the committed report keeps only class totals, so this page can check the totals and not the cause split. The totals agree: summed over the three repetitions, `harness` at parallelism 1 · 8 · 32 is ";
const HARNESS_MID: &str = ", and every other target has none.";
const HARNESS_REST: &str = " What the frozen source shows, checked for this page: `evals/src/testexec.rs` classes a test `harness` when the client's own read ended in `Failure::Operation`, and `evals/src/native_source.rs` maps every client error other than the operation's own deadline to `Failure::Operation` (its `op`): a transport error, an undocumented status, a malformed or oversized answer, a by-id read answered with another id, and a listing the shared pager refused as incomplete. That pager, `scan_pages` and `complete` in `benches/mail_compare/clients/mod.rs`, refuses any listing whose stated count moves between pages, that repeats an id, or whose page is short before the count. The native source reads such a listing again only on the paths that allow it (a cleanup's own listing, and a search beside neighbours whose listing spans other tests' mail); elsewhere the refusal ends the test as `harness`. On a shared-mailbox tool, where at parallelism 8 and 32 other workers deliver and delete beside the test, a `harness` count can therefore be the strict client refusing a moving listing rather than a fault the tool showed; by the dispatcher's reading that holds at parallelism 1 as well. The same class also holds a transport error (by that reading, 34 of MailHog's 37 at parallelism 32), a by-id read answered with another id (MailHog's other three), a fixture delivery that failed, a fixture, admin-plane, snapshot or scorer failure, a worker that was lost, and a scored pass whose cleanup was not proved. The report keeps only the class totals, with no cause per test, so it cannot tell these apart: no `harness` figure on this page is attributed to a target, and none is read as the client's either.";

pub fn cpu_list(v: &serde_json::Value) -> String {
    let ids: Vec<u64> = arr(v).iter().map(u).collect();
    if ids.len() > 2 && ids.windows(2).all(|w| w[1] == w[0] + 1) {
        format!("{} to {}", ids[0], ids[ids.len() - 1])
    } else {
        ids.iter()
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join(" and ")
    }
}

pub fn load_sentence(c: &Ctx) -> String {
    let l = load_summary(c.chunks);
    format!(
        "Over the {} chunks, the 1-minute load before a chunk ran from {} to {}, median {} (the mean of the two central readings); {} chunks started at a 1-minute load of 16 or more, and {} at 32 or more.",
        l.n,
        l.min,
        l.max,
        f3(l.median),
        l.at16,
        l.at32
    )
}

fn limits_part(c: &Ctx, o: &mut String) {
    let ev = c.ev;
    let h = &ev.host;
    let lay = &h["cpu_layout"];
    let lim = limits(ev);
    let (mcp, native) = warmup_blocks(ev);
    let res = &ev.protocol["resources"];
    let owed = &ev.report["mib_per_1k_retained"];
    writeln!(o, "## Limits of this run\n").unwrap();
    writeln!(o, "Each limit is repeated beside the figures it touches.\n").unwrap();
    writeln!(o, "1. **The host was shared.** Other sessions ran builds and test suites on it for the whole run, on the measurement CPUs as well, and the dispatcher could not stop them (staging receipt). `chunks.json` records `/proc/loadavg` before and after every chunk. {} Every per-target table of the four sections gives, in its last column, the 1-minute load before each repetition's chunk (`r0`, `r1`, `r2`), so the spread between repetitions can be set against it; the loss tables and the operator's table repeat figures of those tables, and their loads stand there; the appendix lists every chunk's three load averages before and after.", load_sentence(c)).unwrap();
    writeln!(o, "2. **CPU layout and governor.** `host.json`: {}, {} logical CPUs, {}, {}, frequency governor `{}`. Targets ran on CPUs {} and the client on CPUs {}. The SMT siblings of the target CPUs ({}) were outside the set the run owned (`siblings_outside_set`): other work on the host could share a target CPU's core, and the clock was not fixed.",
        s(&h["cpu_model"]), u(&h["nproc"]), s(&h["kernel"]), s(&h["systemd"]), s(&h["governor"]),
        cpu_list(&lay["target_cpus"]), cpu_list(&lay["client_cpus"]), cpu_list(&lay["siblings_outside_set"])).unwrap();
    writeln!(o, "3. **The budget is a ceiling.** Every launch read back `cpu.max` `{}`, `memory.max` `{}`, `memory.swap.max` `{}` and `pids.max` `{}` (`launches.json`), placement `{}`: {} CPUs and {} MiB. The CPU allowance is a ceiling, not a reservation, and `memory.current` includes reclaimable cache beside `anon`; both are given wherever memory is.",
        s(&lim["cpu_max"]), s(&lim["memory_max"]), s(&lim["memory_swap_max"]), s(&lim["pids_max"]),
        s(&res["cpu_placement"]), u(&res["cpus"]), u(&res["memory_mib"])).unwrap();
    writeln!(o, "4. **Storage is unmatched, and reads differ by tool.** Each target keeps its own backend (*Targets*, below). Targets without a verified server search are scanned completely and filtered on the client. GreenMail is read over its REST API in the API and test-execution sections and over POP3 in the cost section's visibility check. Swarmail's per-test inboxes and Inbucket's per-mailbox store put the API fill outside the measured mailbox, while a shared-store tool lists or scans it: that is the product difference §6.4 measures.").unwrap();
    writeln!(o, "5. **The MCP surface goes through our bridge and adapters.** Mailpit, MailHog and the MailSlurper source build are reached over MCP through the eval runner's bridge and their 0129 adapters, so the bridge hop is in every MCP figure of those rows; Swarmail serves `POST /mcp` itself. A refusal by the bridge's or an adapter's own admission (`busy_bridge`, `busy_adapter`) is a limit of our bridge and adapters, not the target's failure ({}). The report records a blocked warmup only as `warmup_failed`, and the driver sets that for any warmup with a failed, timed-out, wrong or unstarted operation: what ended it, our bridge or adapter or the target's own answer, is not recorded. {} MCP cells of the bridged rows are `warmup_failed` ({}). Each is labelled “cause not recorded” where it appears: with our bridge and adapters in its path it is not attributed to the target, and it is not attributed to our bridge either. The {} `warmup_failed` cells off the MCP surface ({}) have no bridge or adapter in their path and are shown as plain blocked cells, so a blocked warmup is not always the bridge's. A failed operation on a bridged row is counted as `failed` without the refuser's name, so it is not attributed to the target either.",
        if busy_absent() { "`busy_bridge` and `busy_adapter` occur in none of the committed reports" } else { "the reports name some refusals" },
        mcp.values().sum::<usize>(), counts_text(&mcp), native.values().sum::<usize>(), counts_text(&native)).unwrap();
    writeln!(o, "6. {}", harness_reading(ev)).unwrap();
    writeln!(o, "7. **MiB per 1,000 retained.** `report.json`'s own `mib_per_1k_retained` field reads `{}` (`owed_by`: \"{}\"). §5.4's figure is derivable from the committed files by its definition: `report-api.json` carries each native chunk's idle point at its fill. This page derives it by the committed procedure (*MiB per 1,000 retained*, below), and the report's own field is still owed.",
        s(&owed["status"]), s(&owed["owed_by"])).unwrap();
    writeln!(o, "8. **The official MailSlurper executable does not start.** Its row is published as blocked with no number in every section, citing `sources/mailslurper/mailslurper-official-failure.txt`. The `mailslurper-source-build` row is a different executable, built from source with cgo on a host glibc (unpinned), and `alkemio-mailslurper` is a third-party image's extracted binary, never counted as an official competitor row (`claim.statement`).\n").unwrap();
}
