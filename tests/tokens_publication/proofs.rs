//! The proofs: the committed root against its listing, the reconciled run,
//! the accounting rules on synthetic sessions, the run's own report against
//! the derivation, and the committed page byte for byte.

use std::sync::OnceLock;

use serde_json::Value;

use crate::accounting::{Figure, PerSuccess, group, ratio4, show};
use crate::evidence::{
    Fact, Files, LIMIT, Listed, MODELS, Run, SUMS, Session, Trial, check_tree, json, parse_sums,
    read_tree, reconcile, verify,
};
use crate::inventory::{root, sha256_hex};
use crate::markdown::{compare, same};
use crate::page::{Counts, PAGE, cell_group, model_group, render};

struct Loaded {
    files: Files,
    counts: Counts,
    run: Run,
    receipt: Value,
}

/// The committed root, verified and reconciled once per test binary.
fn loaded() -> &'static Loaded {
    static LOADED: OnceLock<Loaded> = OnceLock::new();
    LOADED.get_or_init(|| {
        let files = read_tree();
        let (files_n, bytes) = verify(&files).unwrap();
        let run = reconcile(&files).unwrap();
        let receipt = json(&files, "report.json").unwrap();
        Loaded {
            files,
            counts: Counts {
                files: files_n,
                bytes,
            },
            run,
            receipt,
        }
    })
}

fn derived() -> String {
    let l = loaded();
    render(&l.run, &l.receipt, &l.counts)
}

#[test]
fn the_page_is_its_derivation_byte_for_byte() {
    same(PAGE, &derived()).unwrap();
}

#[test]
fn one_changed_byte_of_the_page_refuses() {
    let page = derived();
    let mut bytes = page.clone().into_bytes();
    let at = page.find("| claude-opus |").unwrap() + 2;
    bytes[at] ^= 0x20;
    let changed = String::from_utf8(bytes).unwrap();
    assert!(compare(PAGE, &page, &changed).is_err());
    assert!(
        compare(PAGE, &page, page.trim_end()).is_err(),
        "the final newline"
    );
    assert!(
        compare(PAGE, &page, &format!("{page}\n")).is_err(),
        "an extra line"
    );
}

#[test]
fn the_page_has_six_model_rows_and_ninety_six_cell_rows() {
    let page = derived();
    let section = |head: &str| {
        let from = page.find(head).unwrap();
        let rest = &page[from..];
        let end = rest[3..].find("\n## ").map_or(rest.len(), |i| i + 3);
        rest[..end]
            .lines()
            .filter(|l| {
                l.starts_with("| ") && !l.starts_with("| model |") && !l.starts_with("| task |")
            })
            .count()
    };
    assert_eq!(section("## Tokens per success by model"), 6);
    assert_eq!(section("## Tokens per success by task and model"), 96);
    assert_eq!(section("## The rerun sessions"), 8);
    assert!(page.ends_with("```\n") && !page.ends_with("\n\n"));
}

#[test]
fn the_root_is_its_pinned_listing() {
    let l = loaded();
    assert_eq!((l.counts.files, l.counts.bytes), (2_981, 5_051_965));
    let sums = l.files[SUMS].as_ref().unwrap();
    assert_eq!(sha256_hex(sums), crate::evidence::SUMS_SHA256);
}

fn listed(files: &Files) -> Vec<Listed> {
    parse_sums(std::str::from_utf8(files[SUMS].as_ref().unwrap()).unwrap()).unwrap()
}

#[test]
fn a_changed_missing_extra_or_linked_file_refuses() {
    let l = loaded();
    let list = listed(&l.files);
    let leaf = list
        .iter()
        .find(|e| e.path.ends_with("/usage.json"))
        .unwrap()
        .path
        .clone();

    let mut changed = l.files.clone();
    changed.get_mut(&leaf).unwrap().as_mut().unwrap()[0] ^= 1;
    assert!(check_tree(&list, &changed).unwrap_err().contains("digest"));

    let mut missing = l.files.clone();
    missing.remove(&leaf);
    assert!(
        check_tree(&list, &missing)
            .unwrap_err()
            .contains("not in the tree")
    );

    let mut extra = l.files.clone();
    extra.insert("paid/extra.json".into(), Some(b"{}".to_vec()));
    assert!(
        check_tree(&list, &extra)
            .unwrap_err()
            .contains("not in the listing")
    );

    let mut linked = l.files.clone();
    linked.insert(leaf.clone(), None);
    assert!(
        check_tree(&list, &linked)
            .unwrap_err()
            .contains("not a regular file")
    );

    // A changed listing: its pin refuses before anything in it is read.
    let mut relisted = l.files.clone();
    relisted
        .get_mut(SUMS)
        .unwrap()
        .as_mut()
        .unwrap()
        .push(b'\n');
    assert!(verify(&relisted).unwrap_err().contains("pinned"));
    let mut gone = l.files.clone();
    gone.remove(SUMS);
    assert!(verify(&gone).is_err());
}

#[test]
fn the_listing_grammar_refuses_traversal_duplicates_and_bad_lines() {
    let sha = "a".repeat(64);
    assert!(parse_sums(&format!("{sha}  ./a/b\n")).is_ok());
    for bad in [
        format!("{sha}  ./a/../b\n"),
        format!("{sha}  ./a//b\n"),
        format!("{sha}  ./a/./b\n"),
        format!("{sha}  /etc/passwd\n"),
        format!("{sha}  ./a\n{sha}  ./a\n"),
        format!("{}  ./a\n", "A".repeat(64)),
        format!("{}  ./a\n", "a".repeat(63)),
        format!("{sha}  ./a"),
    ] {
        assert!(parse_sums(&bad).is_err(), "{bad:?}");
    }
}

#[test]
fn the_run_reconciles_to_the_designated_population() {
    let run = &loaded().run;
    assert_eq!(run.scored.len(), 480);
    assert_eq!(run.leaves, 488);
    assert_eq!(run.unscored.len(), 8);
    assert_eq!(run.attempts.len(), 104);
    assert!(run.attempts.values().all(|c| c == "owned_cleanup"));
    assert_eq!((run.controls.len(), run.control_leaves), (32, 32));
    for m in MODELS {
        let mine: Vec<&Trial> = run.scored.iter().filter(|t| t.model == m).collect();
        assert_eq!(mine.len(), 80, "{m}");
        assert!(mine.iter().all(|t| t.pass), "{m}");
    }
    for t in &run.scored {
        let agents = if t.task == "inbox-isolation" { 3 } else { 1 };
        assert_eq!(t.sessions.len(), agents, "{}", t.trial_id);
    }
    // The eight, as 0136's 2026-12-02 addendum describes them.
    let luna: Vec<_> = run
        .unscored
        .iter()
        .filter(|u| u.model == "codex-luna")
        .collect();
    let dash: Vec<_> = run
        .unscored
        .iter()
        .filter(|u| u.model == "glm-dashscope")
        .collect();
    assert_eq!((luna.len(), dash.len()), (7, 1));
    let single_missing = luna
        .iter()
        .filter(|u| {
            u.sessions
                .as_ref()
                .is_some_and(|s| s.len() == 1 && s[0].disposition == "driver_result_missing")
        })
        .count();
    assert_eq!(single_missing, 5, "five sessions wrote no result file");
    let receiptless = run.unscored.iter().filter(|u| u.sessions.is_none()).count();
    assert_eq!(
        receiptless, 1,
        "the dispatcher's interruption committed no receipt"
    );
    let isolation: Vec<_> = run
        .unscored
        .iter()
        .filter(|u| u.task == "inbox-isolation")
        .collect();
    assert_eq!(isolation.len(), 2);
    for u in isolation {
        let s = u.sessions.as_ref().unwrap();
        assert_eq!(s.len(), 3);
        assert_eq!(s.iter().filter(|s| s.disposition != "completed").count(), 1);
    }
    for u in &run.unscored {
        assert_ne!(u.replaced_by, u.trial_id);
        let filler = run
            .scored
            .iter()
            .find(|t| t.trial_id == u.replaced_by)
            .unwrap();
        assert_eq!(
            (&filler.task, &filler.model, filler.rep),
            (&u.task, &u.model, u.rep)
        );
        assert_ne!(filler.attempt, u.attempt, "rerun in a later attempt");
    }
}

/// The committed tree with `paid.jsonl` replaced by `rows`.
fn with_rows(rows: &[&str]) -> Files {
    let mut files = loaded().files.clone();
    let text: String = rows.iter().map(|r| format!("{r}\n")).collect();
    files.insert("paid.jsonl".into(), Some(text.into_bytes()));
    files
}

fn row_lines() -> Vec<&'static str> {
    std::str::from_utf8(loaded().files["paid.jsonl"].as_ref().unwrap())
        .unwrap()
        .lines()
        .collect()
}

#[test]
fn a_repeated_or_missing_scored_slot_refuses() {
    let lines = row_lines();
    // A duplicate standing in for a missing row keeps the count at 480.
    let mut dup = lines.clone();
    dup[1] = dup[0];
    assert_eq!(dup.len(), 480);
    let err = reconcile(&with_rows(&dup)).unwrap_err();
    assert!(err.contains("already scored"), "{err}");

    let short = &lines[..479];
    let err = reconcile(&with_rows(short)).unwrap_err();
    assert!(err.contains("479 scored slots"), "{err}");

    // A rerun leaf promoted into the scored rows is not a scored outcome.
    let u = &loaded().run.unscored[0];
    let leaf = format!("paid/{}/trials/{}/result.json", u.attempt, u.trial_id);
    let promoted = std::str::from_utf8(loaded().files[&leaf].as_ref().unwrap())
        .unwrap()
        .trim_end();
    let mut more = lines.clone();
    more.push(promoted);
    let err = reconcile(&with_rows(&more)).unwrap_err();
    assert!(err.contains("not a scored outcome"), "{err}");
}

#[test]
fn a_changed_companion_or_row_refuses() {
    let l = loaded();
    let t = &l.run.scored[0];
    let usage = format!("paid/{}/trials/{}/usage.json", t.attempt, t.trial_id);
    let mut files = l.files.clone();
    let text = String::from_utf8(files[&usage].clone().unwrap()).unwrap();
    files.insert(
        usage.clone(),
        Some(text.replacen("\"value\":", "\"value\":1", 1).into_bytes()),
    );
    let err = reconcile(&files).unwrap_err();
    assert!(err.contains("not the bytes its metadata binds"), "{err}");

    let mut lines = row_lines();
    let changed = lines[0].replacen("\"wall_time_ms\":", "\"wall_time_ms\":1", 1);
    lines[0] = &changed;
    let err = reconcile(&with_rows(&lines)).unwrap_err();
    assert!(err.contains("another row"), "{err}");
}

fn session(facts: [Fact; 6]) -> Session {
    Session {
        attempt_id: String::new(),
        disposition: "completed".into(),
        facts: facts.to_vec(),
    }
}

fn counts(input: u64, output: u64) -> [Fact; 6] {
    [
        Fact::Count(input),
        Fact::Count(output),
        Fact::Count(7),
        Fact::Count(0),
        Fact::Count(3),
        Fact::Usd(0.25),
    ]
}

fn trial(pass: bool, sessions: Vec<Session>) -> Trial {
    Trial {
        task: "t".into(),
        model: "m".into(),
        rep: 0,
        trial_id: "x".into(),
        attempt: "a".into(),
        pass,
        sessions,
    }
}

#[test]
fn the_accounting_sums_sessions_then_trials_and_divides_once() {
    // A three-session trial and a scored failure, whose tokens count.
    let three = trial(
        true,
        vec![
            session(counts(10, 1)),
            session(counts(20, 2)),
            session(counts(30, 3)),
        ],
    );
    let failed = trial(false, vec![session(counts(100, 10))]);
    let g = group(&[&three, &failed]);
    assert_eq!((g.scored, g.passes), (2, 1));
    assert_eq!(g.input, Figure::Count(160));
    assert_eq!(g.output, Figure::Count(16));
    assert_eq!(g.total, Figure::Count(176));
    assert_eq!(
        g.per_success,
        PerSuccess::Ratio {
            total: 176,
            passes: 1
        }
    );
    assert_eq!(g.cache_read, Figure::Count(28));
    assert_eq!(show(&g.cache_write), "0", "a measured zero stays a zero");
    assert_eq!(g.turns, Figure::Count(12));
    assert_eq!(g.cost, Figure::Usd(1.0));

    // One field missing on one session withholds that column only.
    let mut gap = counts(5, 5);
    gap[3] = Fact::Gap("field_absent".into());
    gap[5] = Fact::Gap("field_absent".into());
    let partial = trial(true, vec![session(gap)]);
    let g = group(&[&three, &partial]);
    assert_eq!(
        g.per_success,
        PerSuccess::Ratio {
            total: 76,
            passes: 2
        }
    );
    assert_eq!(g.cache_write, Figure::Gap("missing_required_count"));
    assert_eq!(g.cost, Figure::Gap("missing_required_count"));
    assert_eq!(g.cache_read, Figure::Count(28));
    assert_eq!(show(&g.cost), "unavailable: `missing_required_count`");

    // A missing input withholds the total and tokens per success.
    let mut no_input = counts(5, 5);
    no_input[0] = Fact::Gap("receipt_missing".into());
    let g = group(&[&trial(true, vec![session(no_input)])]);
    assert_eq!(g.per_success, PerSuccess::Gap("missing_required_count"));
    assert_eq!(g.output, Figure::Count(5));

    // No passes.
    let g = group(&[&failed]);
    assert_eq!(g.per_success, PerSuccess::Gap("no_passes"));
    assert_eq!(g.total, Figure::Count(110));

    // Overflow: within a trial (the trial's figure is withheld), across
    // trials, and in input plus output.
    let big = |i: u64, o: u64| trial(true, vec![session(counts(i, o))]);
    let within = trial(true, vec![session(counts(LIMIT, 0)), session(counts(1, 0))]);
    assert_eq!(
        group(&[&within]).input,
        Figure::Gap("missing_required_count")
    );
    let half = LIMIT / 2 + 1;
    assert_eq!(
        group(&[&big(half, 0), &big(half, 0)]).input,
        Figure::Gap("sum_overflow")
    );
    let g = group(&[&big(half, half)]);
    assert_eq!(g.total, Figure::Gap("sum_overflow"));
    assert_eq!(g.per_success, PerSuccess::Gap("sum_overflow"));
    assert_eq!(g.input, Figure::Count(half));
}

#[test]
fn ratios_print_four_exact_places_for_the_observed_denominators() {
    assert_eq!(ratio4(477_307, 5), ("95,461.4000".to_string(), true));
    assert_eq!(ratio4(1, 80), ("0.0125".to_string(), true));
    assert_eq!(ratio4(2, 3), ("0.6667".to_string(), false));
    assert_eq!(ratio4(1, 20_000), ("0.0001".to_string(), false));
    let run = &loaded().run;
    for m in MODELS {
        let g = model_group(run, m);
        let PerSuccess::Ratio { total, passes } = g.per_success else {
            panic!("{m}: no figure");
        };
        assert_eq!(passes, 80);
        assert!(ratio4(total, passes).1, "{m}");
        for task in &run.tasks {
            let PerSuccess::Ratio { total, passes } = cell_group(run, task, m).per_success else {
                panic!("{task} {m}");
            };
            assert!(ratio4(total, passes).1, "{task} {m}");
        }
    }
}

fn reported(v: &Value) -> Result<u64, String> {
    match v["status"].as_str() {
        Some("present") => Ok(v["value"].as_u64().unwrap()),
        _ => Err(v["reason"].as_str().unwrap().to_string()),
    }
}

fn ours(f: &Figure) -> Result<u64, String> {
    match f {
        Figure::Count(n) => Ok(*n),
        Figure::Gap(r) => Err(r.to_string()),
        Figure::Usd(_) => panic!("not a count"),
    }
}

#[test]
fn the_runs_own_report_agrees_with_every_cell() {
    let l = loaded();
    let groups = l.receipt["groups"].as_array().unwrap();
    assert_eq!(groups.len(), 96);
    let mut attempts = 0;
    for g in groups {
        let (task, model) = (g["task"].as_str().unwrap(), g["agent"].as_str().unwrap());
        let ours_g = cell_group(&l.run, task, model);
        let n = &g["nested_usage"];
        attempts += g["attempts"].as_u64().unwrap();
        assert_eq!(n["source"], "via_brokkr_driver");
        assert_eq!(
            n["scored_trials"].as_u64(),
            Some(ours_g.scored),
            "{task} {model}"
        );
        assert_eq!(n["passes"].as_u64(), Some(ours_g.passes), "{task} {model}");
        assert_eq!(reported(&n["total_tokens"]), ours(&ours_g.total));
        assert_eq!(reported(&n["cache_read_tokens"]), ours(&ours_g.cache_read));
        assert_eq!(
            reported(&n["cache_write_tokens"]),
            ours(&ours_g.cache_write)
        );
        assert_eq!(reported(&n["num_turns"]), ours(&ours_g.turns));
        let PerSuccess::Ratio { total, passes } = ours_g.per_success else {
            panic!("{task} {model}");
        };
        assert_eq!(
            n["tokens_per_success"]["value"].as_f64(),
            Some(total as f64 / passes as f64)
        );
        match (&ours_g.cost, n["total_cost_usd"]["value"].as_f64()) {
            (Figure::Usd(a), Some(b)) => {
                assert_eq!(format!("{a:.6}"), format!("{b:.6}"), "{task} {model}");
                assert!(*a > 0.0);
            }
            (Figure::Gap(r), None) => assert_eq!(n["total_cost_usd"]["reason"], *r),
            other => panic!("{task} {model}: {other:?}"),
        }
    }
    assert_eq!(attempts, 488, "the receipt counts the eight harness errors");
}

/// Where the dispatcher copied the paragraph of issue #500 that records the
/// authorization (the issue itself cannot be read from this tree).
const ISSUE_COPY: &str = "specs/token-reference-page/issue-500-authorization.md";

/// The words the page quotes: the dispatcher's question, the operator's
/// answer, and the dispatcher's reading of it.
const AUTHORIZATION_WORDS: [&str; 3] = [
    "Say whether I may publish them for item 5, as you did for the comparison",
    "go with recommended everywhere",
    "The dispatcher reads that as yes and records the reading here; the operator can still say otherwise before this merges.",
];

#[test]
fn the_authorization_words_are_those_of_the_issue_copy() {
    let copy = std::fs::read_to_string(root().join(ISSUE_COPY)).unwrap();
    let quoted: Vec<&str> = copy.lines().filter(|l| l.starts_with("> ")).collect();
    assert_eq!(quoted.len(), 1, "the copy holds one quoted paragraph");
    let page = derived();
    let from = page.find("## Authorization\n").unwrap();
    let rest = &page[from + 3..];
    let section = &rest[..rest.find("\n## ").unwrap()];
    for words in AUTHORIZATION_WORDS {
        assert!(quoted[0].contains(words), "the copy lacks: {words}");
        assert!(section.contains(words), "the page lacks: {words}");
    }
    assert!(section.contains(ISSUE_COPY), "the page names the copy");
}

// ---------------------------------------------------------------- results page

use crate::page::{COMPACT, RESULTS, RESULTS_BEGIN, RESULTS_END, compact, model_rows};

/// The section of the results page that holds the token table.
const RESULTS_SECTION: &str = "## Tokens per success";

/// The results page's token block (#506): the derivation's, whole, once,
/// inside its section.
fn check_results(page: &str, want: &str) -> Result<(), String> {
    let (b, e) = (
        page.matches(RESULTS_BEGIN).count(),
        page.matches(RESULTS_END).count(),
    );
    if b != 1 || e != 1 {
        return Err(format!("{RESULTS}: {b} begin and {e} end markers"));
    }
    let start = page.find(RESULTS_BEGIN).unwrap();
    let end = page.find(RESULTS_END).unwrap();
    if end < start {
        return Err(format!(
            "{RESULTS}: the end marker precedes the begin marker"
        ));
    }
    compare(RESULTS, &page[start..end + RESULTS_END.len()], want)?;
    let section = page[..start].lines().rev().find(|l| l.starts_with("## "));
    if section != Some(RESULTS_SECTION) {
        return Err(format!("{RESULTS}: the token table is in {section:?}"));
    }
    Ok(())
}

fn read_results() -> String {
    std::fs::read_to_string(root().join(RESULTS)).unwrap()
}

#[test]
fn the_results_page_carries_the_compact_token_table() {
    let want = compact(&loaded().run);
    check_results(&read_results(), &want)
        .inspect_err(|_| {
            let out = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("results-tokens.md");
            std::fs::write(&out, &want).unwrap();
            eprintln!("the derived block is {}", out.display());
        })
        .unwrap();
}

/// Every compact row is the published by-model row's model and the three
/// named columns, the same strings, in the same order.
#[test]
fn the_compact_table_is_a_projection_of_the_published_model_table() {
    let page = derived();
    let section = &page[page.find("## Tokens per success by model").unwrap()..];
    let lines: Vec<&str> = section.lines().filter(|l| l.starts_with("| ")).collect();
    let cells = |l: &str| -> Vec<String> {
        l.trim_start_matches("| ")
            .trim_end_matches(" |")
            .split(" | ")
            .map(String::from)
            .collect()
    };
    let heads = cells(lines[0]);
    let at: Vec<usize> = std::iter::once("model")
        .chain(COMPACT)
        .map(|h| heads.iter().position(|x| x == h).unwrap())
        .collect();
    let block = compact(&loaded().run);
    let mine: Vec<Vec<String>> = block
        .lines()
        .filter(|l| l.starts_with("| "))
        .map(cells)
        .collect();
    assert_eq!(
        mine[0],
        ["model", "scored trials", "tokens per success", "cost (USD)"]
    );
    assert_eq!(mine.len(), 7, "a heading and six models");
    for (row, published) in mine[1..].iter().zip(&lines[1..7]) {
        let p = cells(published);
        let want: Vec<String> = at.iter().map(|i| p[*i].clone()).collect();
        assert_eq!(row, &want);
    }
    let models: Vec<String> = model_rows(&loaded().run).into_iter().map(|r| r.0).collect();
    assert_eq!(models, MODELS);
    // The two costs the clients reported and the four typed gaps.
    assert!(block.contains("| claude-opus | 80 | 121,384.5125 | 11.469158 |"));
    assert_eq!(
        block
            .matches("unavailable: `missing_required_count`")
            .count(),
        4
    );
}

#[test]
fn a_damaged_results_token_table_is_refused() {
    let want = compact(&loaded().run);
    let page = read_results();
    assert_eq!(check_results(&page, &want), Ok(()));
    let damaged = |edit: &dyn Fn(&str) -> String| {
        let d = edit(&page);
        assert!(d != page, "the damage changed nothing");
        assert!(check_results(&d, &want).is_err(), "the damage passed");
    };
    // A typed gap printed as a zero.
    damaged(&|s| {
        s.replacen(
            "| codex-sol | 80 | 126,907.4875 | unavailable: `missing_required_count` |",
            "| codex-sol | 80 | 126,907.4875 | 0 |",
            1,
        )
    });
    // Scored trials and tokens per success interchanged.
    damaged(&|s| {
        s.replacen(
            "| glm-spark | 80 | 91,381.3750 |",
            "| glm-spark | 91,381.3750 | 80 |",
            1,
        )
    });
    // A changed precision, a dropped row, a moved or second block.
    damaged(&|s| s.replacen("140,935.7625", "140,935.763", 1));
    damaged(&|s| {
        let line = s
            .lines()
            .find(|l| l.starts_with("| glm-dashscope |"))
            .unwrap();
        s.replacen(&format!("{line}\n"), "", 1)
    });
    damaged(&|s| format!("{s}\n{want}\n"));
    damaged(&|s| {
        s.replacen(&want, "", 1).replacen(
            "\n## How to check",
            &format!("\n{want}\n\n## How to check"),
            1,
        )
    });
}
