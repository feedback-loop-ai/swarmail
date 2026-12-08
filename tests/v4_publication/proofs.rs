//! The pages against the derivation, and the derivation's rules.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use serde_json::Value;

use crate::derive::*;
use crate::evidence::root;
use crate::page::Ctx;
use crate::render::{CELLS, PAGE};
use crate::sections::*;

pub struct Pages {
    pub ev: Ev,
    pub chunks: BTreeMap<String, Chunk>,
    pub rows: Vec<Row>,
    pub ranks: Ranks,
    pub page: String,
    pub cells: String,
}

/// The derivation, once per test process.
pub fn derive_pages() -> &'static Pages {
    static PAGES: OnceLock<Pages> = OnceLock::new();
    PAGES.get_or_init(|| {
        let ev = Ev::load();
        let chunks = chunk_map(&ev);
        let rows = crate::sections::all_rows(&ev, &chunks);
        let ranks = ranks(&rows);
        let (page, cells) = {
            let c = Ctx {
                ev: &ev,
                chunks: &chunks,
                rows: &rows,
                ranks: &ranks,
            };
            (crate::page::render(&c), crate::cells::render(&c))
        };
        Pages {
            ev,
            chunks,
            rows,
            ranks,
            page,
            cells,
        }
    })
}

/// The byte-for-byte comparison is the publication suites' shared code.
pub use crate::markdown::{compare, same};

#[test]
fn the_write_up_is_the_derivation_byte_for_byte() {
    same(PAGE, &derive_pages().page).unwrap();
}

#[test]
fn the_cell_appendix_is_the_derivation_byte_for_byte() {
    same(CELLS, &derive_pages().cells).unwrap();
}

fn row(group: &str, target: &str, eligible: bool, v: Option<f64>, higher: bool) -> Row {
    Row {
        section: "api",
        group: group.into(),
        target: target.into(),
        eligible,
        why: if eligible {
            String::new()
        } else {
            "timeout 1".into()
        },
        info: vec![],
        figs: vec![Fig {
            metric: "p50_us",
            value: v,
            text: v.map(num).unwrap_or_else(|| "—".into()),
            higher: Some(higher),
        }],
        load: "—".into(),
    }
}

#[test]
fn an_inexact_row_is_never_ranked_and_never_beats_an_exact_one() {
    // A faster contender that lost one operation, a shared optimum, two
    // values that print alike, and a missing value beside a zero.
    let rows = vec![
        row("g", SWARMAIL, true, Some(10.0), false),
        row("g", "fast-but-inexact", false, Some(1.0), false),
        row("g", "tied", true, Some(10.0), false),
        row("g", "slower", true, Some(10.0004), false),
        row("g", "missing", true, None, false),
        row("h", SWARMAIL, true, Some(1.0001), false),
        row("h", "prints-alike", true, Some(1.0004), false),
        row("h", "zero", true, Some(0.0), false),
        row("i", SWARMAIL, false, Some(0.5), true),
        row("i", "exact", true, Some(0.1), true),
    ];
    let r = ranks(&rows);
    let k = |g: &str, t: &str| {
        r.get(&("api".into(), g.into(), t.into(), "p50_us".into()))
            .copied()
    };
    assert_eq!(k("g", SWARMAIL), Some(1), "a shared optimum is first");
    assert_eq!(k("g", "tied"), Some(1));
    assert_eq!(k("g", "slower"), Some(3), "prints as 10.000, ranks apart");
    assert_eq!(num(10.0004), "10.000");
    assert_eq!(k("g", "fast-but-inexact"), None);
    assert_eq!(k("g", "missing"), None, "missing is not zero");
    assert_eq!(k("h", "zero"), Some(1), "zero is a value");
    assert_eq!(k("h", SWARMAIL), Some(2));
    assert_eq!(num(1.0001), num(1.0004));
    assert_eq!(k("i", SWARMAIL), None);
    let l = losses(&rows, &r);
    assert_eq!(l.len(), 1, "{l:?}");
    assert_eq!((l[0].group.as_str(), l[0].rank, l[0].of), ("h", 2, 3));
    assert_eq!(l[0].first_targets, vec!["zero".to_string()]);
    let short: Vec<&str> = short_rows(&rows).iter().map(|r| r.group.as_str()).collect();
    assert_eq!(short, vec!["i"]);
}

#[test]
fn every_rank_is_an_eligible_rows_and_the_losses_are_the_independent_enumeration() {
    let d = derive_pages();
    for (sec, g, t, m) in d.ranks.keys() {
        let r = d
            .rows
            .iter()
            .find(|r| r.section == sec && &r.group == g && &r.target == t)
            .unwrap();
        assert!(
            r.eligible,
            "{sec} {g} {t} {m} is ranked but not at equal results"
        );
        assert!(
            r.figs
                .iter()
                .any(|f| f.metric == m && f.higher.is_some() && f.value.is_some())
        );
    }
    // Brute force: every ranked figure of an eligible Swarmail row with an
    // eligible peer strictly better, by its direction.
    let mut want = BTreeSet::new();
    for sw in d.rows.iter().filter(|r| r.target == SWARMAIL && r.eligible) {
        for f in sw.figs.iter().filter(|f| f.higher.is_some()) {
            let Some(v) = f.value else { continue };
            let better = |x: f64| if f.higher == Some(true) { x > v } else { x < v };
            let beaten = d.rows.iter().any(|o| {
                o.section == sw.section
                    && o.group == sw.group
                    && o.target != SWARMAIL
                    && o.eligible
                    && o.figs
                        .iter()
                        .any(|g| g.metric == f.metric && g.value.is_some_and(better))
            });
            if beaten {
                want.insert((sw.section, sw.group.clone(), f.metric));
            }
        }
    }
    let got: BTreeSet<(&str, String, &str)> = losses(&d.rows, &d.ranks)
        .into_iter()
        .map(|l| (l.section, l.group, l.metric))
        .collect();
    assert_eq!(got, want);
    assert_eq!(got.len(), 211);
    assert!(d.page.contains(&format!(
        "### Where Swarmail is not first: {} ranked figures\n",
        got.len()
    )));
    // The page lists them before any other result.
    let losses_at = d.page.find("## Losses first").unwrap();
    for h in [
        "## Limits of this run",
        "## Targets",
        "## Cost to operate",
        "## API level",
        "## Waits",
        "## Test execution",
        "## The operator's table",
    ] {
        assert!(d.page.find(h).unwrap() > losses_at, "{h}");
    }
    // Swarmail is at equal results everywhere in this run, and the page says so.
    assert!(short_rows(&d.rows).is_empty());
    assert!(
        d.page
            .contains("### Swarmail rows not at equal results: 0\n\nNone.")
    );
}

#[test]
fn every_shortfall_is_named_beside_an_unranked_row() {
    let d = derive_pages();
    for r in d.rows.iter().filter(|r| !r.eligible) {
        assert!(!r.why.is_empty(), "{} {} {}", r.section, r.group, r.target);
        assert!(
            !d.ranks
                .keys()
                .any(|(s2, g, t, _)| s2 == r.section && *g == r.group && *t == r.target)
        );
    }
    for word in [
        "lost",
        "fidelity",
        "timeout",
        "target_exited",
        "fill_not_reached",
        "warmup_failed",
        "does not start",
        "no MCP surface",
        "not_supported",
        "inexact_fidelity",
        "wrong_message",
        "harness",
        "chunk_deadline",
    ] {
        assert!(d.page.contains(word), "{word}");
    }
}

#[test]
fn every_measured_coordinate_of_the_run_is_reachable() {
    let d = derive_pages();
    let ev = &d.ev;
    let count = |text: &str, needle: &str| text.lines().filter(|l| l.starts_with(needle)).count();
    // Every chunk of the plan, by the manifest: once in the chunk table,
    // and a suite once more in its own.
    let from = |h: &str| d.cells[d.cells.find(h).unwrap()..].to_owned();
    let chunk_table = from("## Chunks\n");
    let chunk_table = &chunk_table[..chunk_table.find("## Cost repetitions\n").unwrap()];
    let suites = from("## Test-execution repetitions\n");
    for ch in arr(&ev.manifest["chunks"]).iter().map(s) {
        assert_eq!(count(chunk_table, &format!("| `{ch}` | ")), 1, "{ch}");
        if ch.starts_with("testexec") {
            assert_eq!(count(&suites, &format!("| `{ch}` | ")), 1, "{ch}");
        }
    }
    // Every API cell of every chunk, once each, and every coordinate never
    // launched.
    let mut cells = 0;
    for ch in arr(&ev.api["chunks"]) {
        let name = s(&ch["chunk"]);
        for cell in arr(&ch["api"]["cells"]) {
            cells += 1;
            let key = format!("| `{name}` | `{}` | ", s(&cell["cell"]));
            assert_eq!(count(&d.cells, &key), 1, "{key}");
        }
    }
    assert_eq!(cells, 2700);
    for n in arr(&ev.api["not_launched"]) {
        let key = format!(
            "| `api.{}.{}.r{}.f{}` | ",
            s(&n["surface"]),
            s(&n["target"]),
            u(&n["repetition"]),
            u(&n["fill"])
        );
        assert_eq!(count(&d.cells, &key), 1, "{key}");
    }
    assert_eq!(arr(&ev.api["not_launched"]).len(), 72);
    // Every cost and wait repetition, and the blocked target's cells.
    let reps = [
        ("cost", &ev.report["throughput"]),
        ("waits", &ev.report["wait_profiles"]["repetitions"]),
    ];
    for (sec, list) in reps {
        assert_eq!(arr(list).len(), if sec == "cost" { 96 } else { 72 });
        for r in arr(list) {
            let key = format!(
                "| `{sec}.{}.r{}` · `{}` | ",
                s(&r["target"]),
                u(&r["repetition"]),
                s(&r["profile"])
            );
            assert_eq!(count(&d.cells, &key), 1, "{key}");
        }
    }
    for cell in arr(&arr(&ev.report["blocked"])[0]["cells"]) {
        let p = s(&cell["profile"]);
        let sec = if p.starts_with("cost") {
            "cost"
        } else {
            "waits"
        };
        assert_eq!(
            count(&d.cells, &format!("| `{sec}.mailslurper` · `{p}` | ")),
            1
        );
    }
    // Every row with a figure stands, with every figure, on a page.
    for r in d
        .rows
        .iter()
        .filter(|r| r.figs.iter().any(|f| f.value.is_some()))
    {
        let target = format!("`{}` |", r.target);
        for f in r.figs.iter().filter(|f| f.value.is_some()) {
            let has = |text: &str| {
                text.lines().any(|l| {
                    l.contains(&target)
                        && l.contains(&f.text)
                        && (r.section != "api" || l.starts_with(&format!("| {} | ", r.group)))
                })
            };
            assert!(
                has(&d.page) || has(&d.cells),
                "{} {} {} {}",
                r.section,
                r.group,
                r.target,
                f.metric
            );
        }
    }
}

#[test]
fn the_host_load_and_layout_are_the_committed_ones_and_stand_near_the_top() {
    let d = derive_pages();
    let l = load_summary(&d.chunks);
    assert_eq!(
        (l.n, l.min.as_str(), l.max.as_str(), l.at16, l.at32),
        (264, "3.37", "109.83", 113, 22)
    );
    assert_eq!(f3(l.median), "13.405");
    let h = &d.ev.host;
    assert_eq!(h["governor"], "powersave");
    assert_eq!(h["nproc"], 128);
    assert_eq!(h["cpu_layout"]["target_cpus"], serde_json::json!([0, 1]));
    assert_eq!(
        h["cpu_layout"]["siblings_outside_set"],
        serde_json::json!([64, 65])
    );
    let sentence = "Over the 264 chunks, the 1-minute load before a chunk ran from 3.37 to 109.83, median 13.405 (the mean of the two central readings); 113 chunks started at a 1-minute load of 16 or more, and 22 at 32 or more.";
    let top = &d.page
        [d.page.find("## Limits of this run").unwrap()..d.page.find("## Cost to operate").unwrap()];
    assert!(top.contains(sentence));
    assert!(top.contains("frequency governor `powersave`"));
    assert!(top.contains(
        "The SMT siblings of the target CPUs (64 and 65) were outside the set the run owned"
    ));
    // Every ranked row carries each repetition's chunk load.
    for r in d
        .rows
        .iter()
        .filter(|r| r.eligible && r.section != "footprint")
    {
        assert_eq!(
            r.load.matches(" · ").count(),
            2,
            "{} {} {}",
            r.group,
            r.target,
            r.load
        );
    }
    let r = d
        .rows
        .iter()
        .find(|r| r.section == "cost" && r.target == SWARMAIL)
        .unwrap();
    let b = |c: &str| d.chunks[c].b1.clone();
    assert_eq!(
        r.load,
        format!(
            "r0 {} · r1 {} · r2 {}",
            b("cost.swarmail.r0"),
            b("cost.swarmail.r1"),
            b("cost.swarmail.r2")
        )
    );
}

/// The source needles pin the three files as they stood at the run's
/// candidate (`321f0445`), which is how main still has them. The page
/// describes the run's source, not main's: when a later change moves one of
/// these lines, retire that needle here and leave the page as published.
/// The operator's ruling on #439 of 2026-12-08 (option 1, decision 0132's
/// addendum of that date) kept the suite as frozen, so none moved and every
/// needle still applies.
#[test]
fn the_harness_reading_is_the_frozen_sources_and_leads_the_suite_limits() {
    let read = |p: &str| std::fs::read_to_string(root().join(p)).unwrap();
    let testexec = read("evals/src/testexec.rs");
    let native = read("evals/src/native_source.rs");
    let clients = read("benches/mail_compare/clients/mod.rs");
    for (src, needle) in [
        (
            &testexec,
            "Some(f @ Failure::Operation(_)) => (Outcome::Harness, Some(f.text()), Vec::new()),",
        ),
        (
            &testexec,
            "Some(f @ Failure::Identity(_)) => (Outcome::WrongMessage, Some(f.text()), Vec::new()),",
        ),
        (
            &testexec,
            "return Err(Harness(format!(\"fixture delivery failed: {prepared}\")));",
        ),
        (
            &testexec,
            "Some(format!(\"scored pass, cleanup not proved: {:?}\", r.cleanup)),",
        ),
        (
            &native,
            "e => Failure::Operation(format!(\"{what}: {}\", e.reason())),",
        ),
        (
            &native,
            "Err(OpError::Incomplete) if reread => last = last.moved(),",
        ),
        (&native, ".map_err(|e| op(\"fetch\", e))?;"),
        (&clients, "pub async fn scan_pages<F, Fut>("),
        (
            &clients,
            "pub fn complete(items: Vec<Summary>, total: u64) -> Result<Vec<Summary>, OpError> {",
        ),
        (
            &clients,
            "if total > MAX_STORE || *expected.get_or_insert(total) != total {",
        ),
        (&clients, "if !seen.insert(s.id.clone()) {"),
        (
            &clients,
            "std::cmp::Ordering::Less if got < size as usize => return Err(OpError::Incomplete),",
        ),
        (
            &clients,
            "/// Connect, reset or another transport error.\n    Transport,",
        ),
    ] {
        assert!(src.contains(needle), "{needle}");
    }
    let d = derive_pages();
    let ev = crate::derive::Ev::load();
    let reading = crate::page::harness_reading(&ev);
    // The dispatcher's reading, repeated at every parallelism, and the
    // totals the committed report can check: summed over repetitions,
    // rising with parallelism for both MailSlurper rows, every other
    // target at zero.
    let totals = crate::page::harness_totals(&ev);
    assert_eq!(
        totals,
        vec![
            ("mailhog".to_string(), [0, 1, 37]),
            ("mailslurper-source-build".to_string(), [2, 12, 29]),
            ("alkemio-mailslurper".to_string(), [69, 97, 132]),
        ]
    );
    for (t, h) in &totals {
        if t.contains("mailslurper") {
            assert!(h[0] > 0 && h[0] < h[1] && h[1] < h[2], "{t} grows: {h:?}");
        }
    }
    for needle in [
        "#439's comments of 2026-12-07",
        "On 2026-12-08 the operator ruled on the suite (#439), option 1: keep the suite as frozen and say this on the published page, first among the limits of the MailSlurper rows.",
        "at every parallelism, 1, 8 and 32, and grows with it",
        "every MailSlurper `harness` row but one is `operation: scan: incomplete`",
        "of MailHog's 37 at parallelism 32, 34 are in one repetition (`testexec.mailhog.p32.r0`) and are transport failures",
        "the other three are by-id reads answered with another id (`operation: fetch: wrong_id`)",
        "MailHog's one `harness` row at parallelism 8 is `operation: scan: incomplete` too",
        "this page can check the totals and not the cause split",
        "0 · 1 · 37 for `mailhog`",
        "2 · 12 · 29 for `mailslurper-source-build`",
        "69 · 97 · 132 for `alkemio-mailslurper`",
        "holds at parallelism 1 as well",
        "a transport error",
        "a fixture delivery that failed",
        "`scan_pages` and `complete`",
    ] {
        assert!(reading.contains(needle), "{needle}");
    }
    // First among the limits of the section it touches, and in the list.
    let sec = &d.page[d.page.find("## Test execution (0132 §8)").unwrap()..];
    let first = sec.find("\n1. ").unwrap();
    assert!(sec[first..].starts_with(&format!("\n1. {reading}")));
    assert!(sec.find("\n1. ").unwrap() < sec.find("### Parallelism 1").unwrap());
    assert!(d.page.contains(&format!("6. {reading}")));
    assert!(
        d.cells.contains(
            "on 2026-12-08 the operator ruled to keep the suite as frozen (#439, option 1)"
        )
    );
    assert!(d.page.contains(
        "the `harness` class (6), with the suite kept as frozen by the operator's ruling of 2026-12-08 (#439, option 1)."
    ));
    // The ruling asks for this limit first among the limits of the
    // MailSlurper rows: in the test-execution section it is item 1 of the
    // one list, and both measured MailSlurper rows stand in each table
    // after that list, so no other suite limit comes before it.
    let limits = &sec[..sec.find("### Parallelism 1").unwrap()];
    assert_eq!(limits.matches("\n1. ").count(), 1);
    assert!(limits.find("\n1. ").unwrap() < limits.find("\n2. ").unwrap());
    for p in [
        "### Parallelism 1",
        "### Parallelism 8",
        "### Parallelism 32",
    ] {
        let table = &sec[sec.find(p).unwrap()..];
        for t in ["mailslurper-source-build", "alkemio-mailslurper"] {
            assert!(table.contains(&format!("| `{t}` | ")), "{p} {t}");
        }
    }
    // Neither page still calls the suite's ruling open.
    for text in [&d.page, &d.cells] {
        assert!(!text.contains("ruling on the suite is open"));
        assert!(!text.contains("whose ruling is open (#439)"));
    }
}

/// A suite limit placed before the harness reading in the test-execution
/// section is refused by the section-local check, even though the general
/// list's item 6 still carries the reading.
#[test]
fn a_harness_limit_moved_below_another_suite_limit_is_refused() {
    let d = derive_pages();
    let reading = crate::page::harness_reading(&crate::derive::Ev::load());
    let moved = d.page.replacen(
        &format!("\n1. {reading}"),
        &format!("\n1. Another limit.\n2. {reading}"),
        1,
    );
    assert_ne!(moved, d.page);
    assert!(moved.contains(&format!("6. {reading}")));
    let sec = &moved[moved.find("## Test execution (0132 §8)").unwrap()..];
    let first = sec.find("\n1. ").unwrap();
    assert!(!sec[first..].starts_with(&format!("\n1. {reading}")));
}

#[test]
fn a_bridged_warmup_block_has_no_recorded_cause_and_is_never_the_targets() {
    let d = derive_pages();
    assert!(crate::page::busy_absent());
    let mut ours = 0;
    for ch in arr(&d.ev.api["chunks"]) {
        let a = &ch["api"];
        let (surface, target) = (s(&a["surface"]), s(&a["target"]));
        for cell in arr(&a["cells"])
            .iter()
            .filter(|c| c["blocked"] == "warmup_failed")
        {
            let text = cell_shortfall(surface, target, a, cell).join(", ");
            let labelled =
                text.contains("cause not recorded; our bridge and adapters are in the path, so not attributed to the target");
            assert_eq!(labelled, bridged(surface, target), "{text}");
            ours += usize::from(labelled);
        }
    }
    assert_eq!(ours, 193);
    assert!(d.page.contains(
        "what ended it, our bridge or adapter or the target's own answer, is not recorded"
    ));
    // No bridged row's block appears without the label.
    for text in [&d.page, &d.cells] {
        for l in text
            .lines()
            .filter(|l| l.contains("`api.mcp.") || l.contains("| mcp · "))
        {
            assert!(!l.contains("blocked (warmup_failed)"), "{l}");
        }
    }
}

#[test]
fn retention_is_derived_by_its_definition_and_the_reports_field_is_still_owed() {
    let d = derive_pages();
    assert_eq!(d.ev.report["mib_per_1k_retained"]["status"], "owed");
    let n: BTreeMap<&str, &str> = d
        .rows
        .iter()
        .filter(|r| r.section == "retention")
        .map(|r| (r.target.as_str(), r.info[0].as_str()))
        .collect();
    let want: BTreeMap<&str, &str> = [
        ("swarmail", "100000"),
        ("mailpit", "100000"),
        ("mailhog", "100000"),
        ("mailslurper", "—"),
        ("mailslurper-source-build", "—"),
        ("smtp4dev", "10000"),
        ("inbucket", "100000"),
        ("greenmail", "—"),
        ("alkemio-mailslurper", "10000"),
    ]
    .into_iter()
    .collect();
    assert_eq!(n, want);
    let why = |t: &str| {
        d.rows
            .iter()
            .find(|r| r.section == "retention" && r.target == t)
            .unwrap()
            .why
            .clone()
    };
    assert!(
        why("greenmail").contains("no zero-fill baseline: retained count unreadable: status_400")
    );
    assert!(
        why("mailslurper-source-build")
            .contains("no positive fill reached with every message retained")
    );
    assert!(why("mailslurper").contains("does not start"));
    // By hand, from the raw JSON: Swarmail's first repetition.
    let idle = |name: &str| {
        find(&d.ev.api["chunks"], &[("chunk", name)]).unwrap()["api"]["idle_fill"].clone()
    };
    let (z, f) = (
        idle("api.native.swarmail.r0.f0"),
        idle("api.native.swarmail.r0.f100000"),
    );
    let by_hand = (f["memory_current"].as_f64().unwrap() - z["memory_current"].as_f64().unwrap())
        * 1000.0
        / (100_000.0 * 1_048_576.0);
    assert_eq!(
        endpoints(&d.ev, SWARMAIL)[0].as_ref().unwrap().delta(0),
        by_hand
    );
    assert!(
        d.page
            .contains("`report.json`'s own `mib_per_1k_retained` field reads `owed`")
    );
    assert!(d.page.contains("and the report's own field is still owed"));
}

#[test]
fn the_reports_own_aggregates_agree_with_their_repetitions() {
    let d = derive_pages();
    let r = &d.ev.report;
    // §5.3's median over repetitions, recomputed from the repetitions.
    for cell in arr(&r["cost"]["cells"]) {
        let pairs = [
            ("profile", s(&cell["profile"])),
            ("target", s(&cell["target"])),
        ];
        let reps = find_all(&r["cost"]["repetitions"], &pairs);
        for k in ["visible_per_cpu_second", "cpu_ms_per_1k_visible"] {
            let mine = spread(reps.iter().filter_map(|x| x[k].as_f64()).collect());
            assert_eq!(mine, reported(&cell[k]), "{pairs:?} {k}");
        }
    }
    // The pooled future offsets are the cells' ack_to_return.
    for w in arr(&r["waits"]) {
        let pairs = [("profile", s(&w["profile"])), ("target", s(&w["target"]))];
        let cell = find(&r["wait_profiles"]["cells"], &pairs).unwrap();
        // The same samples and quantiles; the cell counts the censored
        // waits, which is the count the write-up shows.
        let (a, b) = (&w["future_offset_from_ack"], &cell["ack_to_return"]);
        assert_eq!(
            (&a["values"], &a["samples"]),
            (&b["values"], &b["samples"]),
            "{pairs:?}"
        );
    }
    // The section reports are report.json's sections.
    let section = |f: &str| -> Value {
        serde_json::from_slice(&std::fs::read(root().join(crate::evidence::DIR).join(f)).unwrap())
            .unwrap()
    };
    let cost = section("report-cost.json");
    for k in [
        "cost",
        "idle",
        "startup",
        "headline",
        "mib_per_1k_retained",
        "blocked",
    ] {
        assert_eq!(cost[k], r[k], "{k}");
    }
    assert_eq!(
        section("report-waits.json")["wait_profiles"],
        r["wait_profiles"]
    );
}

#[test]
fn medians_and_rounding_follow_the_stated_rule() {
    assert_eq!(spread(vec![3.0, 1.0, 2.0]).unwrap().med, 2.0);
    assert_eq!(
        spread(vec![4.0, 1.0]).unwrap().med,
        2.5,
        "even: the mean of the two central"
    );
    assert_eq!(spread(vec![]), None);
    assert_eq!(f3(2.0625), "2.062", "a tie goes to even");
    assert_eq!(num(28672.0), "28672");
    assert_eq!(nearest_rank(&[1.0, 2.0, 3.0, 4.0], 50.0), Some(2.0));
    assert_eq!(nearest_rank(&[1.0, 2.0, 3.0, 4.0], 95.0), Some(4.0));
    let s1 = Spread {
        med: 1.0,
        min: 0.5,
        max: 2.0,
        n: 1,
    };
    assert_eq!(show(Some(s1), 3), "1 [0.500, 2] (n=1 of 3)");
}

#[test]
fn a_changed_figure_a_swapped_column_or_a_dropped_row_fails_the_comparison() {
    let d = derive_pages();
    let page = &d.page;
    assert!(compare("p", &page.replacen("8903.451", "8903.452", 1), page).is_err());
    let line = page
        .lines()
        .find(|l| l.starts_with("| `swarmail` | 9000 ·"))
        .unwrap();
    let mut cols: Vec<&str> = line.split(" | ").collect();
    cols.swap(5, 6);
    assert!(compare("p", &page.replacen(line, &cols.join(" | "), 1), page).is_err());
    let row = d
        .cells
        .lines()
        .find(|l| l.starts_with("| `api.native.swarmail.r0.f0` | `get.c8` |"))
        .unwrap();
    let dropped = d.cells.replacen(&format!("{row}\n"), "", 1);
    assert!(compare("c", &dropped, &d.cells).is_err());
    assert!(compare("c", &d.cells, &d.cells).is_ok());
}

/// Every table names its run in the paragraph that introduces it.
fn tables_are_captioned(text: &str, from: &str) -> Result<(), String> {
    let mut caption = String::new();
    let mut in_table = false;
    for line in text[text.find(from).unwrap()..].lines() {
        if line.starts_with('|') {
            if !in_table && !caption.contains(RUN) {
                return Err(format!("a table without its run: {line}"));
            }
            in_table = true;
        } else {
            in_table = false;
            if !line.is_empty() && !line.starts_with('#') {
                caption = line.to_owned();
            }
        }
    }
    Ok(())
}

#[test]
fn every_table_names_its_run_and_the_page_its_scope_and_command() {
    let d = derive_pages();
    tables_are_captioned(&d.page, "## Losses first").unwrap_or_else(|e| panic!("{e}"));
    tables_are_captioned(&d.cells, "## Chunks").unwrap_or_else(|e| panic!("{e}"));
    assert!(tables_are_captioned("## L\n\nNo run.\n\n| a |\n|---|\n", "## L").is_err());
    let r = &d.ev.report;
    assert!(d.page.contains("| `evidence` | `false` |"));
    assert!(d.page.contains("| `storage_profile` | `unmatched`"));
    assert!(d.page.contains(
        "| `resource_profile` | `enforced`: the cgroup v2 profile of 2 CPUs and 2048 MiB"
    ));
    assert!(
        d.page
            .contains(&format!("> {}\n", s(&r["claim"]["statement"])))
    );
    assert_eq!(
        d.page
            .matches(&format!("```bash\n{}```", d.ev.reproduce))
            .count(),
        1
    );
    assert_eq!(d.page.matches("```").count(), 2, "one command block");
    assert!(d.page.contains("`{landing}` is not part of the command"));
    for text in [&d.page, &d.cells] {
        assert!(!text.contains("/home/") && !text.contains("/Users/") && !text.contains("~/"));
    }
    // The operator's table: every target once, from the section rows.
    let op = &d.page
        [d.page.find("## The operator's table").unwrap()..d.page.find("## Reproduce").unwrap()];
    for t in targets(&d.ev) {
        let n = op
            .lines()
            .filter(|l| l.starts_with(&format!("| `{t}` |")))
            .count();
        assert_eq!(n, 1, "{t}");
    }
    let api = |g: &str, t: &str| {
        d.rows
            .iter()
            .find(|r| r.section == "api" && r.group == g && r.target == t)
            .unwrap()
    };
    let get = api("native · fill 10000 · get · c8", SWARMAIL);
    let search = api("native · fill 10000 · search · c8", SWARMAIL);
    let sw = op
        .lines()
        .find(|l| l.starts_with("| `swarmail` |"))
        .unwrap();
    for f in [&get.figs[0], &get.figs[1], &search.figs[0], &search.figs[1]] {
        assert!(sw.contains(&f.text), "{}", f.text);
    }
    let wait = d
        .rows
        .iter()
        .find(|r| r.section == "waits" && r.group == "wait-best" && r.target == "mailhog")
        .unwrap();
    let mh = op.lines().find(|l| l.starts_with("| `mailhog` |")).unwrap();
    let want = format!(
        "{} (#2) · {} (#2) (stream, 1000 ms backstop)",
        wait.figs[0].text, wait.figs[1].text
    );
    assert!(mh.contains(&want), "{mh}");
}

#[test]
fn the_navigation_points_at_the_write_up_and_the_lead_with_dated_notes() {
    let read = |p: &str| std::fs::read_to_string(root().join(p)).unwrap();
    let evals = read("docs/evals/README.md");
    let guide = read("docs/guide/benchmarks.md");
    let link = "[`v4-2026-12-06.md`](v4-2026-12-06.md)";
    assert!(evals.contains(&format!(
        "**Status, 2026-12-07 (#487): protocol v4's collection of 2026-12-06 is published as raw measurement.** {link}"
    )));
    // Each statement that the collection was pending keeps its words and
    // gains a dated note beside it.
    for (kept, note) in [
        (
            "is protocol v4, **frozen** on 2026-12-06 and not yet collected (story E, #436, below; ",
            "*dated note, 2026-12-07 (#487):* collected on 2026-12-06",
        ),
        (
            "The collection, item\n4, is the one step left.\n\n",
            "*Dated note, 2026-12-07 (#487):* item 4 is done.",
        ),
        (
            "and launches nothing\n(`v4::collect_v4_dry_run_prints_all_264_coordinates_with_their_owners`).\n\n",
            "*Dated note, 2026-12-07 (#487):* this step ran on 2026-12-06",
        ),
        (
            "is still the one step left in its ledger above; this record is not it.\n",
            "*Dated note, 2026-12-07 (#487):* that collection has since run",
        ),
    ] {
        let at = evals.find(kept).unwrap_or_else(|| panic!("{kept}"));
        assert!(evals[at + kept.len()..].starts_with(note), "{note}");
    }
    assert!(guide.contains("[`docs/evals/v4-2026-12-06.md`](../evals/v4-2026-12-06.md)"));
    assert!(guide.contains("*Dated note, 2026-12-07 (#487):*"));
    // The lines that said no comparison figure may be quoted are replaced
    // by dated lines that cite the run and the proposed decision (#490),
    // and the statuses of the earlier runs keep their words.
    let decision = "[0146](../decisions/0146-v4-readme-claim.md)";
    // The rulings of 2026-12-08 on #438 and #439 (#501) lead the statuses;
    // the #490 status follows it, with its words.
    let first = evals.find("**Status, ").unwrap();
    assert!(
        evals[first..].starts_with(
            "**Status, 2026-12-08 (#501, part of #349): the operator has ruled on #438 and #439, option 1 on each.**"
        ),
        "the #501 status leads the statuses"
    );
    let rulings = &evals[first..evals[first + 1..].find("**Status, ").unwrap() + first + 1];
    for needle in [
        "\"Leave it: such a run fails at sealing, as now.\"",
        "\"Keep the suite as frozen and say this on the published page, first among the limits of the MailSlurper rows.\"",
        "Options 2 and 3 of #438 and option 2 of #439 were not taken.",
        "The statuses below are kept as they were.",
    ] {
        assert!(rulings.contains(needle), "{needle}");
    }
    let second = first + rulings.len();
    assert!(
        evals[second..].starts_with(&format!(
            "**Status, 2026-12-07 (#490, part of #349): the README's lead quotes protocol v4's run of 2026-12-06, under decision {decision}.**"
        )),
        "the #490 status follows it"
    );
    for note in [
        "the suite's `harness` class, whose ruling is open (#439; *dated note, 2026-12-08:* ruled, option 1, in the #501 status above).",
        "the listings ruling that is open (#438; *dated note, 2026-12-08:* ruled, option 1, in the #501 status above).",
        "*Dated note, 2026-12-08 (#501):* the operator has ruled #438, option 1,",
    ] {
        assert!(evals.contains(note), "{note}");
    }
    assert!(evals.contains(RUN) && evals.contains("only once the operator has accepted 0146"));
    assert!(evals.contains(&format!(
        "*Dated note, 2026-12-07 (#490):* what the top-level README may say from it is proposed in {decision}"
    )));
    assert!(guide.contains("*Dated note, 2026-12-07 (#490):* the README's lead quotes that run,"));
    assert!(guide.contains(decision) && guide.contains(RUN));
    assert!(guide.contains("only once the operator has accepted 0146"));
    for gone in [
        "comparative numbers until admitted evidence exists to cite.",
        "and so far no results",
        "nothing from it: what this guide and the README may state from that run is",
    ] {
        assert!(!guide.contains(gone), "{gone}");
    }
    assert!(!evals.contains("until then the README and [`docs/guide/benchmarks.md`](../guide/benchmarks.md) quote no figure from it"));
    // The v2 throughput status keeps its words: no v2 figure is quoted.
    assert!(evals.contains("Until then the README and [`docs/guide/benchmarks.md`](../guide/benchmarks.md) quote no figure from it, and the statuses below are kept as they were."));
    // The README points at the run only from its lead.
    let readme = read("README.md");
    let lead = crate::lead_proofs::block("README.md", &readme).unwrap();
    assert!(!readme.replacen(lead, "", 1).contains("v4-2026-12-06"));
}
