//! The pages against the derivation, and the derivation's rules.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use serde_json::Value;

use crate::derive::*;
use crate::evidence::root;
use crate::markdown::{compare, same};
use crate::page::{CELLS, PAGE, RECEIPT, RECEIPT_FACTS};

pub struct Pages {
    pub d: Derived,
    pub page: String,
    pub cells: String,
}

/// The derivation, once per test process.
pub fn derive_pages() -> &'static Pages {
    static PAGES: OnceLock<Pages> = OnceLock::new();
    PAGES.get_or_init(|| {
        let d = derive(Ev::load());
        let page = crate::page::render(&d);
        let cells = crate::cells::render(&d);
        Pages { d, page, cells }
    })
}

#[test]
fn the_write_up_is_the_derivation_byte_for_byte() {
    same(PAGE, &derive_pages().page).unwrap();
}

#[test]
fn the_cell_appendix_is_the_derivation_byte_for_byte() {
    same(CELLS, &derive_pages().cells).unwrap();
}

#[test]
fn a_changed_figure_a_swapped_column_or_a_dropped_row_fails_the_comparison() {
    let p = derive_pages();
    let page = &p.page;
    assert!(compare("p", page, page).is_ok());
    // A changed figure: the one loss's Swarmail median.
    assert!(page.contains("15277.494 [12946.098, 20314.241] (#2 of 4)"));
    assert!(compare("p", &page.replacen("15277.494", "15277.495", 1), page).is_err());
    // Two distinct columns exchanged in a profile table.
    let line = page
        .lines()
        .find(|l| l.starts_with("| `mailhog` | 6 of 6 | 18,000 of 18,000 |"))
        .unwrap();
    let mut cols: Vec<&str> = line.split(" | ").collect();
    assert_ne!(cols[3], cols[4]);
    cols.swap(3, 4);
    assert!(compare("p", &page.replacen(line, &cols.join(" | "), 1), page).is_err());
    // A dropped appendix row.
    let row = p
        .cells
        .lines()
        .find(|l| l.starts_with("| `greenmail · stress-c1000-fresh · r3` |"))
        .unwrap();
    let dropped = p.cells.replacen(&format!("{row}\n"), "", 1);
    assert!(compare("c", &dropped, &p.cells).is_err());
}

/// The coordinates of a table's first column that start with `prefix`,
/// read from a page's text.
fn first_column(text: &str, from: &str, to: &str) -> Vec<String> {
    let at = text.find(from).unwrap();
    let end = text[at..].find(to).map(|e| at + e).unwrap_or(text.len());
    text[at..end]
        .lines()
        .filter(|l| l.starts_with("| `"))
        .map(|l| {
            let c = &l[3..];
            c[..c.find('`').unwrap()].to_owned()
        })
        .collect()
}

/// Expected keys against found keys: each found once, none missing, none
/// extra.
fn match_keys(expected: &[String], found: &[String]) -> Result<(), String> {
    let e: BTreeSet<&String> = expected.iter().collect();
    if e.len() != expected.len() {
        return Err("the expected keys repeat".into());
    }
    let mut seen = BTreeSet::new();
    for f in found {
        if !seen.insert(f) {
            return Err(format!("{f}: found twice"));
        }
        if !e.contains(f) {
            return Err(format!("{f}: not planned"));
        }
    }
    if let Some(m) = expected.iter().find(|k| !seen.contains(k)) {
        return Err(format!("{m}: planned, not found"));
    }
    Ok(())
}

#[test]
fn every_planned_coordinate_of_the_run_is_reachable() {
    let p = derive_pages();
    let d = &p.d;
    let ev = &d.ev;
    // The plan, expanded independently from the frozen protocol.
    let blocked: Vec<&str> = arr(&ev.protocol["does_not_start"])
        .iter()
        .map(|x| s(&x["target"]))
        .collect();
    let mut send = Vec::new();
    for t in arr(&ev.protocol["targets"]).iter().map(s) {
        if blocked.contains(&t) {
            continue;
        }
        for pr in arr(&ev.protocol["throughput"]) {
            for r in 0..u(&pr["repetitions"]) {
                send.push(format!("{t} · {} · r{r}", s(&pr["name"])));
            }
        }
    }
    assert_eq!(send.len(), 336);
    // The manifest's send, visible and verified entries are that plan.
    for phase in ["send", "visible", "verified"] {
        let planned: Vec<String> = arr(&ev.manifest["planned"])
            .iter()
            .filter(|x| s(&x["phase"]) == phase)
            .map(|x| {
                format!(
                    "{} · {} · r{}",
                    s(&x["target"]),
                    s(&x["profile"]),
                    u(&x["repetition"])
                )
            })
            .collect();
        match_keys(&send, &planned).unwrap_or_else(|e| panic!("{phase}: {e}"));
    }
    // The report's cells, and the appendix's rows.
    let report: Vec<String> = arr(&ev.report["throughput"])
        .iter()
        .map(|c| cell(c).coord())
        .collect();
    match_keys(&send, &report).unwrap();
    let appendix = first_column(&p.cells, "## Send cells", "## Wait coordinates");
    match_keys(&send, &appendix).unwrap();
    // A missing, a doubled and a foreign key are refused.
    assert!(
        match_keys(&send, &appendix[1..])
            .unwrap_err()
            .contains("not found")
    );
    let mut doubled = appendix.clone();
    doubled.push(appendix[0].clone());
    assert!(match_keys(&send, &doubled).unwrap_err().contains("twice"));
    let mut foreign = appendix.clone();
    foreign[0] = "mailslurper · throughput-c1-fresh · r0".into();
    assert!(match_keys(&send, &foreign).is_err());
    // Waits: every planned coordinate, by kind and repetition, is listed
    // with the one pooled aggregate of its target.
    let w = ev.wait_profile();
    let mut waits = Vec::new();
    for t in ev.measured() {
        for r in 0..u(&w["repetitions"]) {
            for k in KINDS {
                waits.push(format!("{t} · {} · r{r} · {k}", s(&w["name"])));
            }
        }
    }
    let listed = first_column(&p.cells, "## Wait coordinates", "pooled aggregates");
    match_keys(&waits, &listed).unwrap();
    let pooled: Vec<String> = d.waits.iter().map(|w| w.target.clone()).collect();
    match_keys(&ev.measured(), &pooled).unwrap();
    for wt in &d.waits {
        for k in KINDS {
            assert_eq!(
                wt.planned[k],
                u(&w["repetitions"]) * u(&w[k]),
                "{} {k}",
                wt.target
            );
            let total: u64 = wt.outcomes[k].values().sum();
            assert_eq!(
                total, wt.planned[k],
                "every planned {k} token of {}",
                wt.target
            );
        }
    }
    // Launches: every ordinal once, in order, with its cleanup.
    let rows: Vec<&str> = p.cells[p.cells.find("## Launches").unwrap()..]
        .lines()
        .filter(|l| l.starts_with("| ") && l[2..].starts_with(|c: char| c.is_ascii_digit()))
        .collect();
    assert_eq!(rows.len(), 720);
    for (i, l) in rows.iter().enumerate() {
        assert!(l.starts_with(&format!("| {i} | `{}` |", d.launches[i].target)));
    }
    // Blocked: one per profile, the wait included, for the blocked target.
    let mut want: Vec<String> = ev.profile_names();
    want.push(s(&w["name"]).into());
    let want: Vec<String> = want.iter().map(|x| format!("mailslurper · {x}")).collect();
    let got = first_column(&p.cells, "## Blocked cells", "\n## ");
    match_keys(&want, &got).unwrap();
    for b in &d.blocked {
        let pr = arr(&ev.protocol["throughput"])
            .iter()
            .find(|x| s(&x["name"]) == b.profile);
        let (reps, req) = match pr {
            Some(x) => (u(&x["repetitions"]), u(&x["messages"])),
            None => (
                u(&w["repetitions"]),
                u(&w["present"]) + u(&w["future"]) + u(&w["empty"]),
            ),
        };
        assert_eq!(
            (b.repetitions, b.requested, b.outcome.as_str()),
            (reps, req, "blocked")
        );
    }
}

#[test]
fn every_cell_balances_and_its_exact_flag_and_rates_are_its_counts() {
    let d = &derive_pages().d;
    for c in &d.cells {
        c.balance().unwrap();
        let acc = c.accepted as f64 * 1e9 / c.send_window_ns as f64;
        let ver = c.visible_unique as f64 * 1e9 / c.verified_window_ns as f64;
        let close = |a: f64, b: f64| (a - b).abs() <= 1e-9 * b.max(1.0);
        assert!(close(c.accepted_per_second.unwrap(), acc), "{}", c.coord());
        assert!(close(c.verified_per_second.unwrap(), ver), "{}", c.coord());
        assert_eq!(c.send.samples, c.accepted, "{}", c.coord());
    }
    // A cell whose counts do not balance, or whose flag is not its counts',
    // is refused.
    let mut c = d.cells[0].clone();
    c.ambiguous += 1;
    assert!(c.balance().unwrap_err().contains("dispositions"));
    let mut c = d.cells[0].clone();
    c.unstarted = 1;
    c.attempted -= 1;
    c.accepted -= 1;
    c.admitted -= 1;
    c.visible_unique -= 1;
    assert!(c.balance().unwrap_err().contains("exact flag"));
}

/// A group of `n` repetitions with the given figures, all exact or not.
fn group(target: &str, exact: usize, vals: &[Option<f64>]) -> Group {
    let base = derive_pages().d.cells[0].clone();
    let cells: Vec<Cell> = vals
        .iter()
        .enumerate()
        .map(|(i, v)| Cell {
            target: target.into(),
            profile: "p".into(),
            rep: i as u64,
            exact: i < exact,
            accepted_per_second: *v,
            verified_per_second: *v,
            ..base.clone()
        })
        .collect();
    Group {
        profile: "p".into(),
        target: target.into(),
        exact,
        accepted: spread(cells.iter().filter_map(|c| c.accepted_per_second).collect()),
        verified: spread(cells.iter().filter_map(|c| c.verified_per_second).collect()),
        cells,
    }
}

#[test]
fn an_inexact_group_is_never_ranked_and_never_beats_an_exact_one() {
    let six = |x: f64| vec![Some(x); 6];
    let gs = vec![
        group(SWARMAIL, 6, &six(10.0)),
        // Faster, with one repetition not exact.
        group("fast", 5, &six(99.0)),
        // A shared median.
        group("tie", 6, &six(10.0)),
        // Two medians that print alike and differ.
        group("a", 6, &six(5.0004)),
        group("b", 6, &six(5.0001)),
        // A missing figure in one repetition.
        group(
            "gap",
            6,
            &[
                Some(50.0),
                Some(50.0),
                None,
                Some(50.0),
                Some(50.0),
                Some(50.0),
            ],
        ),
    ];
    let r = ranks(&gs, 6);
    let k = |t: &str| r.get(&("p".into(), t.into(), "verified".into())).copied();
    assert_eq!(k(SWARMAIL), Some(1));
    assert_eq!(k("tie"), Some(1), "equal medians share a rank");
    assert_eq!(k("fast"), None, "one inexact repetition: unranked");
    assert_eq!(k("gap"), None, "five figures of six: unranked");
    assert_eq!(k("a"), Some(3));
    assert_eq!(k("b"), Some(4), "ranked on the unrounded value");
    assert!(losses(&gs, &r, 6).is_empty());
    check_ranks(&gs, &r, 6).unwrap();
    // A rank given to the inexact group, a wrong rank, and an eligible
    // group left without its rank are all refused.
    let mut bad = r.clone();
    bad.insert(("p".into(), "fast".into(), "verified".into()), 1);
    assert!(check_ranks(&gs, &bad, 6).unwrap_err().contains("not exact"));
    let mut bad = r.clone();
    bad.insert(("p".into(), "b".into(), "verified".into()), 3);
    assert!(check_ranks(&gs, &bad, 6).unwrap_err().contains("rule"));
    let mut bad = r.clone();
    bad.remove(&("p".into(), "a".into(), "verified".into()));
    assert!(check_ranks(&gs, &bad, 6).is_err());
    // Once the faster group is exact it ranks first and Swarmail loses.
    let mut gs2 = gs.clone();
    gs2[1] = group("fast", 6, &six(99.0));
    let r2 = ranks(&gs2, 6);
    let l = losses(&gs2, &r2, 6);
    assert_eq!(l.len(), 2);
    // Five ranked: the gap group stays out.
    assert_eq!(
        (l[0].rank, l[0].of, l[0].first_targets.clone()),
        (2, 5, vec!["fast".to_string()])
    );
}

#[test]
fn medians_and_rounding_follow_the_stated_rule() {
    assert_eq!(spread(vec![3.0, 1.0, 2.0]).unwrap().med, 2.0);
    assert_eq!(spread(vec![4.0, 1.0, 3.0, 2.0]).unwrap().med, 2.5);
    assert_eq!(spread(vec![]), None);
    assert_eq!(f3(2.0625), "2.062", "a tie goes to even");
    assert_eq!(num(110.0), "110");
    assert_eq!(num(ms(101_067_043.0)), "101.067");
    let s1 = Spread {
        med: 1.0,
        min: 0.5,
        max: 2.0,
        n: 5,
    };
    assert_eq!(show(Some(s1), 6), "1 [0.500, 2] (n=5 of 6)");
    assert_eq!(show(None, 6), "—");
}

#[test]
fn every_rank_is_an_exact_groups_and_the_losses_are_the_independent_enumeration() {
    let p = derive_pages();
    let d = &p.d;
    check_ranks(&d.groups, &d.ranks, 6).unwrap();
    // An independent walk of the report: per profile and metric, the
    // targets whose six cells are all exact, their medians, Swarmail's
    // place among them.
    let mut by: BTreeMap<(String, String), Vec<&Value>> = BTreeMap::new();
    for c in arr(&d.ev.report["throughput"]) {
        by.entry((s(&c["profile"]).into(), s(&c["target"]).into()))
            .or_default()
            .push(c);
    }
    let mut want = Vec::new();
    for profile in d.ev.profile_names() {
        for (metric, field) in [
            ("accepted", "accepted_per_second"),
            ("verified", "verified_per_second"),
        ] {
            let med = |cs: &Vec<&Value>| {
                let mut v: Vec<f64> = cs.iter().map(|c| c[field].as_f64().unwrap()).collect();
                v.sort_by(|a, b| a.partial_cmp(b).unwrap());
                (v[2] + v[3]) / 2.0
            };
            let ok: Vec<(String, f64)> = by
                .iter()
                .filter(|((p, _), cs)| *p == profile && cs.len() == 6)
                .filter(|(_, cs)| cs.iter().all(|c| c["exact"] == true))
                .map(|((_, t), cs)| (t.clone(), med(cs)))
                .collect();
            let Some(&(_, mine)) = ok.iter().find(|(t, _)| t == SWARMAIL) else {
                continue;
            };
            let above = ok.iter().filter(|(_, v)| *v > mine).count();
            if above > 0 {
                let top = ok.iter().map(|x| x.1).fold(f64::MIN, f64::max);
                let first: Vec<String> = ok
                    .iter()
                    .filter(|x| x.1 == top)
                    .map(|x| x.0.clone())
                    .collect();
                want.push((profile.clone(), metric, above + 1, ok.len(), first));
            }
        }
    }
    let got: Vec<_> = d
        .losses()
        .iter()
        .map(|l| {
            (
                l.profile.clone(),
                l.metric,
                l.rank,
                l.of,
                l.first_targets.clone(),
            )
        })
        .collect();
    assert_eq!(got, want);
    // This run: one loss, verified per second at 1,000 fresh sessions.
    assert_eq!(
        want,
        vec![(
            "stress-c1000-fresh".to_string(),
            "verified",
            2,
            4,
            vec!["inbucket".to_string()]
        )]
    );
    // And no Swarmail cell is inexact, counted from the report itself.
    let inexact = arr(&d.ev.report["throughput"])
        .iter()
        .filter(|c| c["target"] == SWARMAIL && c["exact"] != true)
        .count();
    assert_eq!(inexact, 0);
    assert_eq!(d.swarmail_inexact().len(), inexact);
    // The page states both counts, before any other result.
    let losses_at = p.page.find("## Losses first").unwrap();
    assert!(
        p.page
            .contains("### Where Swarmail is not first: 1 of 14 ranked figures")
    );
    assert!(
        p.page
            .contains("### Swarmail cells that are not exact: 0 of 42")
    );
    for later in [
        "## Throughput and stress",
        "## Send latency",
        "## Waits",
        "## Launches and readiness",
        "## Cells that are not exact",
    ] {
        assert!(p.page.find(later).unwrap() > losses_at, "{later}");
    }
    let loss_row = p
        .page
        .lines()
        .find(|l| l.starts_with("| `stress-c1000-fresh` | Verified per second |"))
        .unwrap();
    let g = d.group("stress-c1000-fresh", "inbucket");
    assert!(loss_row.contains(&show(g.verified, 6)));
    assert!(loss_row.ends_with("| `inbucket` |"));
}

#[test]
fn every_shortfall_is_named_beside_an_unranked_figure() {
    let p = derive_pages();
    let d = &p.d;
    for pr in d.ev.profile_names() {
        let at = p.page.find(&format!("### `{pr}`:")).unwrap();
        let section = &p.page[at..];
        for g in d.groups.iter().filter(|g| g.profile == pr) {
            let row = section
                .lines()
                .find(|l| l.starts_with(&format!("| `{}` |", g.target)))
                .unwrap();
            if g.exact < 6 {
                assert!(!row.contains("(#"), "{row}");
                assert_eq!(row.matches(", unranked |").count(), 2, "{row}");
                assert!(row.contains(&g.shortfalls()), "{row}");
                assert!(!g.shortfalls().is_empty());
            } else {
                assert_eq!(row.matches("(#").count(), 2, "{row}");
            }
        }
    }
    // Each inexact appendix cell names its shortfalls by field.
    for c in d.cells.iter().filter(|c| !c.exact) {
        let row = p
            .cells
            .lines()
            .find(|l| l.starts_with(&format!("| `{}` |", c.coord())))
            .unwrap();
        assert!(row.ends_with(&format!("| not exact: {} |", c.shortfalls().join("; "))));
    }
    // Mailpit's and GreenMail's stress refusals are failures before the
    // terminator, named in each cell.
    for t in ["mailpit", "greenmail"] {
        let g = d.group("stress-c1000-fresh", t);
        assert_eq!(g.exact, 0);
        for c in &g.cells {
            assert!(c.shortfalls()[0].starts_with("refused"));
            assert!(c.shortfalls()[0].contains("failed before terminator"));
        }
    }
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
    let p = derive_pages();
    let r = &p.d.ev.report;
    tables_are_captioned(&p.page, "## Losses first").unwrap();
    tables_are_captioned(&p.cells, "## Send cells").unwrap();
    assert!(tables_are_captioned("## L\n\nNo run.\n\n| a |\n|---|\n", "## L").is_err());
    assert!(p.page.contains("| `evidence` | `false` |"));
    assert!(p.page.contains("| `storage_profile` | `unmatched`"));
    assert!(p.page.contains("| `resource_profile` | `unenforced_local`"));
    assert!(p.page.contains("| `claim.scope` | `official_artifact` |"));
    assert!(
        p.page
            .contains(&format!("> {}\n", s(&r["claim"]["statement"])))
    );
    assert_eq!(
        p.page
            .matches(&format!("```bash\n{}```", p.d.ev.reproduce))
            .count(),
        1
    );
    assert_eq!(p.page.matches("```").count(), 2, "one command block");
    assert!(p.page.contains("`{landing}` is not part of the command"));
    for text in [&p.page, &p.cells] {
        assert!(!text.contains("/home/") && !text.contains("/Users/") && !text.contains("~/"));
    }
    // The other protocols' pages are linked and nothing is compared with
    // them: no figure of theirs appears.
    assert!(
        p.page
            .contains("[`throughput-2026-11-07.md`](throughput-2026-11-07.md)")
    );
    assert!(p.page.contains("[`v4-2026-12-06.md`](v4-2026-12-06.md)"));
    for run in [
        "collect-20261107T112319Z-3344019",
        "collect-v4-20261206T173114Z-2242409",
    ] {
        assert!(!p.page.contains(run) && !p.cells.contains(run), "{run}");
    }
}

#[test]
fn the_limits_stand_near_the_top_and_the_receipts_facts_are_its_words() {
    let p = derive_pages();
    let page = &p.page;
    let first_figure = page.find("## Losses first").unwrap();
    let caveat = page
        .find("**Every figure on this page is an unenforced local measurement.**")
        .unwrap();
    assert!(caveat < first_figure);
    let limits = page.find("## Limits of this run").unwrap();
    assert!(limits < page.find("## Targets").unwrap());
    assert!(limits < page.find("## Throughput and stress").unwrap());
    // The receipt says each quoted fact in those words.
    let receipt = std::fs::read_to_string(root().join(RECEIPT)).unwrap();
    let flat = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ");
    let receipt = flat(&receipt);
    for f in RECEIPT_FACTS {
        assert!(receipt.contains(&flat(f)), "the receipt says {f:?}");
        assert!(page.contains(f), "the page quotes {f:?}");
    }
    for needle in [
        "known only at the start (28.71) and at the end (56.22), and nothing in between",
        "The spread between a cell's 6 repetitions is the only evidence on this page of how much the host moved a figure",
        "Unlike protocol v4's chunk ledger, nothing recorded the load during this run.",
        "**Listings (#438, ruled 2026-12-08).**",
        "On 2026-12-08 the operator chose its option 1, \"Leave it: such a run fails at sealing, as now.\" It leaves the driver as this run used it.",
        "675,791,667 bytes, under the driver's artifact bound of 1,536 MiB",
    ] {
        let at = page.find(needle).unwrap_or_else(|| panic!("{needle}"));
        assert!(at < page.find("## Targets").unwrap(), "{needle}");
    }
    // Every result section repeats the limits beside its figures.
    for (from, to) in [
        ("## Throughput and stress", "## Send latency"),
        ("## Send latency", "## Cells that are not exact"),
        ("## Waits", "## Launches and readiness"),
    ] {
        let a = page.find(from).unwrap();
        let b = page.find(to).unwrap();
        assert!(page[a..b].contains("unenforced local"), "{from}");
    }
    assert!(p.cells.contains("*Limits beside every figure here:*"));
}

#[test]
fn the_wait_reading_and_the_listings_are_the_reports() {
    let p = derive_pages();
    let d = &p.d;
    // The interval and each class, independently of the renderer.
    assert_eq!(u(&d.ev.protocol["budgets"]["poll_interval_ms"]), 100);
    let mut at = Vec::new();
    let mut above = Vec::new();
    let mut below = Vec::new();
    for w in arr(&d.ev.report["waits"]) {
        let p50 = w["future_latency"]["values"][0][1].as_f64().unwrap() / 1e6;
        let t = s(&w["target"]).to_owned();
        if p50 < 100.0 {
            below.push(t)
        } else if p50 < 110.0 {
            at.push(t)
        } else {
            above.push(t)
        }
    }
    assert_eq!(
        (at.len(), above, below.clone()),
        (
            5,
            vec!["greenmail".to_string()],
            vec![
                "mailslurper-source-build".to_string(),
                "alkemio-mailslurper".to_string()
            ]
        )
    );
    let reading = crate::limits::future_reading(d);
    assert!(reading.contains("below 110 ms"));
    assert!(reading.contains("At the interval, 5:"));
    assert!(reading.contains("Above it, 1: `greenmail` 12517.802 ms"));
    assert!(reading.contains("over 511 successful observations of 600, beside error 89 of 600"));
    assert!(reading.contains("over 577 successful observations of 600, beside error 23 of 600"));
    assert_eq!(
        p.page.matches(&reading).count(),
        2,
        "in the limits and the waits"
    );
    // The source build's present errors stand beside its figures.
    assert!(p.page.contains("| error 6, observed 594 of 600 |"));
    // Pooled waits and readiness carry no invented spread or duration.
    let waits = &p.page
        [p.page.find("## Waits").unwrap()..p.page.find("## Launches and readiness").unwrap()];
    assert!(!waits.contains(" ["), "no spread on a pooled wait");
    assert!(p.page.contains("not a startup duration"));
    assert!(p.cells.contains("a timestamp and not a duration"));
    // #438: no cell lists mail the run did not send or one twice; the
    // missing ids are the source build's and Alkemio's, every cell of both.
    let cells = arr(&d.ev.report["throughput"]);
    let nonzero = |f: &str| {
        cells
            .iter()
            .filter(|c| u(&c["reconciliation"][f]) > 0)
            .map(|c| s(&c["target"]).to_owned())
            .collect::<Vec<_>>()
    };
    assert!(nonzero("unexpected_visible").is_empty());
    assert!(nonzero("duplicates").is_empty());
    let missing = nonzero("missing_accepted");
    assert_eq!(missing.len(), 84);
    assert_eq!(
        missing
            .iter()
            .filter(|t| *t == "mailslurper-source-build")
            .count(),
        42
    );
    assert_eq!(
        missing
            .iter()
            .filter(|t| *t == "alkemio-mailslurper")
            .count(),
        42
    );
    assert_eq!(
        nonzero("fidelity_mismatches"),
        vec!["mailslurper-source-build"; 4]
    );
    let listings =
        &p.page[p.page.find("## Listings (#438)").unwrap()..p.page.find("## Waits").unwrap()];
    for c in d.cells.iter().filter(|c| c.fidelity > 0) {
        assert!(listings.contains(&format!("| `{}` |", c.coord())));
    }
    assert!(listings.contains(
        "On 2026-12-08 the operator ruled option 1, \"Leave it: such a run fails at sealing, as now\", which leaves the driver as this run used it."
    ));
    assert!(
        p.cells.contains(
            "which the operator's ruling of 2026-12-08 leaves unchanged (#438, option 1)"
        )
    );
    for text in [&p.page, &p.cells] {
        assert!(!text.contains("ruling open"));
        assert!(!text.contains("open ruling"));
        assert!(!text.contains("is open."));
    }
    assert!(
        p.page
            .contains("The report keeps no reason for an incomplete or changing listing")
    );
}

#[test]
fn the_launches_are_proved_in_rotation_and_the_landing_places_are_the_receipts() {
    let d = &derive_pages().d;
    assert_eq!(d.launches.len(), 720);
    assert!(d.launches.iter().all(Launch::proved));
    assert!(d.launches.windows(2).all(|w| w[0].ready_ns < w[1].ready_ns));
    for l in &d.launches {
        assert!(
            rotation_of(&d.ev, l.ordinal, &l.target).is_some(),
            "{}",
            l.ordinal
        );
        let pin = &d.ev.product(&l.target)["executable_sha256"];
        if !pin.is_null() {
            assert_eq!(s(pin), l.executable_sha256);
        }
    }
    // A launch out of its rotation place is noticed.
    assert!(rotation_of(&d.ev, 0, "mailpit").is_none());
    let lp = crate::limits::landing_places(&d.ev);
    assert_eq!(
        lp.values().sum::<usize>(),
        crate::evidence::REPORT_PLACEHOLDERS
    );
    assert_eq!(lp["greenmail"], 180);
    assert_eq!(lp["alkemio-mailslurper"], 90);
}

#[test]
fn the_navigation_points_at_the_write_up_with_dated_notes_and_quotes_nothing() {
    let read = |p: &str| std::fs::read_to_string(root().join(p)).unwrap();
    let evals = read("docs/evals/README.md");
    let guide = read("docs/guide/benchmarks.md");
    let testing = read("docs/guide/testing.md");
    let link = "[`v3-2026-12-07.md`](v3-2026-12-07.md)";
    let status = "**Status, 2026-12-07 (#491): protocol v3's collection of 2026-12-07 is published as raw measurement.** ";
    assert!(evals.contains(&format!("{status}{link}")));
    // The newest status stands first.
    assert!(evals.find(status).unwrap() < evals.find("**Status, 2026-12-07 (#487)").unwrap());
    // Each statement that protocol v3's collection was owed, or could not
    // be sealed, keeps its words and gains a dated note beside it.
    for (kept, note) in [
        (
            "could not be sealed and is unpublished, #437 below",
            "; *dated note, 2026-12-07 (#491):* collected again on 2026-12-07",
        ),
        (
            "artifact bound* below, which also gives the bound that replaced it).\n",
            "*Dated note, 2026-12-07 (#491):* a second full v3 collection ran",
        ),
        (
            "Collection itself was not run; that is a separate story.\n",
            "*Dated note, 2026-12-07 (#491):* that story ran on 2026-12-07",
        ),
        (
            "rulings (named below). Nothing here is a comparison claim.\n",
            "*Dated note, 2026-12-07 (#491):* the collection has since run",
        ),
        (
            "and the artifact bound*, below). ",
            "*Dated note, 2026-12-07 (#491):* a second v3 collection,",
        ),
        (
            "(*Protocol v3's full collection and the artifact bound*, below).\n",
            "*Dated note, 2026-12-07 (#491):* the same command, run from main `7cb9fdd9`",
        ),
        (
            "figure is taken or quoted from the run.\n",
            "*Dated note, 2026-12-07 (#491):* protocol v3 was collected again on 2026-12-07,",
        ),
    ] {
        let at = evals.find(kept).unwrap_or_else(|| panic!("{kept}"));
        assert!(evals[at + kept.len()..].starts_with(note), "{note}");
    }
    assert!(guide.contains("[`docs/evals/v3-2026-12-07.md`](../evals/v3-2026-12-07.md)"));
    assert!(guide.contains("*Dated note, 2026-12-07 (#491):*"));
    assert!(testing.contains("| `tests/v3_publication.rs` |"));
    // Nothing is quoted from this run. Its status and its note in the guide
    // say so in their own words, protocol v2 keeps its line, and the
    // top-level README is not pointed at the run. What the README quotes is
    // protocol v4, under decision 0146 (#490); the v4 suite proves that.
    assert!(evals.contains("The README and [`docs/guide/benchmarks.md`](../guide/benchmarks.md) quote no figure from it; what the README may quote is a separate proposal (#490)."));
    assert!(guide.contains(
        "(../evals/v3-2026-12-07.md). This guide quotes\nnothing from it: no resource budget was enforced in that run"
    ));
    assert!(evals.contains("Until then the README and [`docs/guide/benchmarks.md`](../guide/benchmarks.md) quote no figure from it, and the statuses below are kept as they were."));
    assert!(!read("README.md").contains("v3-2026-12-07"));
}

/// Send latency is never ranked, but *Losses first* lists where Swarmail's
/// is not the lowest. The list is recounted here from the report itself:
/// per profile and quantile, the targets whose six cells are all exact and
/// all carry the quantile, their medians, and whether Swarmail's is above
/// the lowest.
#[test]
fn the_unranked_send_latency_list_is_the_independent_enumeration() {
    let p = derive_pages();
    let d = &p.d;
    let mut by: BTreeMap<(String, String), Vec<&Value>> = BTreeMap::new();
    for c in arr(&d.ev.report["throughput"]) {
        by.entry((s(&c["profile"]).into(), s(&c["target"]).into()))
            .or_default()
            .push(c);
    }
    let (mut want, mut compared) = (Vec::new(), 0);
    for profile in d.ev.profile_names() {
        for q in [50u64, 95, 99] {
            let med = |cs: &Vec<&Value>| {
                let mut v: Vec<f64> = cs
                    .iter()
                    .filter_map(|c| {
                        arr(&c["send_latency"]["values"])
                            .iter()
                            .find(|pair| u(&pair[0]) == q)
                            .and_then(|pair| pair[1].as_f64())
                    })
                    .collect();
                v.sort_by(|a, b| a.partial_cmp(b).unwrap());
                (v.len() == 6).then(|| (v[2] + v[3]) / 2.0)
            };
            let ok: Vec<(String, f64)> = by
                .iter()
                .filter(|((p, _), cs)| *p == profile && cs.len() == 6)
                .filter(|(_, cs)| cs.iter().all(|c| c["exact"] == true))
                .filter_map(|((_, t), cs)| med(cs).map(|m| (t.clone(), m)))
                .collect();
            let Some(&(_, mine)) = ok.iter().find(|(t, _)| t == SWARMAIL) else {
                continue;
            };
            compared += 1;
            let low = ok.iter().map(|x| x.1).fold(f64::MAX, f64::min);
            if mine > low {
                let mut lowest: Vec<String> = ok
                    .iter()
                    .filter(|x| x.1 == low)
                    .map(|x| x.0.clone())
                    .collect();
                lowest.sort();
                want.push((profile.clone(), q, lowest, ok.len()));
            }
        }
    }
    let (got, got_compared) = crate::sections::latency_behind(d);
    assert_eq!(got_compared, compared);
    let got: Vec<_> = got
        .iter()
        .map(|b| {
            let mut lowest = b.lowest_targets.clone();
            lowest.sort();
            (b.profile.clone(), b.quantile, lowest, b.compared)
        })
        .collect();
    assert_eq!(got, want);
    // This run: 7 of the 21 figures, none of them at one or ten sessions.
    assert_eq!((want.len(), compared), (7, 21));
    assert!(
        want.iter()
            .all(|w| w.0.contains("c100") || w.0.contains("c1000"))
    );
    // The page says so inside *Losses first*, before the limits.
    let at = p
        .page
        .find("### Unranked send latency: Swarmail's is not the lowest on 7 of 21 figures")
        .unwrap();
    assert!(p.page.find("## Losses first").unwrap() < at);
    assert!(at < p.page.find("## Limits of this run").unwrap());
}
