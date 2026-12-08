//! The token reference page of 2026-12-01 (#500) against the harness's own
//! accounting: the replay command the page prints is run on the committed
//! root, and every figure and typed gap of the page's 6 model rows and 96
//! cell rows is compared, by column name, with what the harness computes
//! from the same files: `nested_usage` from the CLI's report for the cells,
//! `usage::summarize` over each model's rows for the model rows, and
//! `Companion::totals` for input and output apart (the report carries only
//! their sum). The page itself is derived by the root suite
//! `tests/tokens_publication.rs`; nothing here shares its arithmetic.

use super::*;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use swarmail_evals::usage::{Companions, Fact};

const EVIDENCE: &str = "docs/evals/reference-2026-12-01";
const PAGE: &str = "docs/evals/tokens-2026-12-01.md";
const MODELS: [&str; 6] = [
    "claude-opus",
    "claude-sonnet",
    "codex-sol",
    "codex-luna",
    "glm-dashscope",
    "glm-spark",
];
const COLUMNS: [&str; 9] = [
    "scored trials",
    "passes",
    "tokens per success",
    "input tokens",
    "output tokens",
    "cache reads",
    "cache writes",
    "turns",
    "cost (USD)",
];

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

/// A row key: the model, or the task and the model.
type Key = (Option<String>, String);
/// A row: column name → cell text.
type Cells = BTreeMap<String, String>;

/// The page's table under `heading`, every row keyed and split by column
/// name.
fn page_table(page: &str, heading: &str) -> Result<BTreeMap<Key, Cells>, String> {
    let from = page
        .find(&format!("\n{heading}\n"))
        .ok_or(format!("no {heading}"))?;
    let lines: Vec<&str> = page[from..]
        .lines()
        .skip_while(|l| !l.starts_with("| "))
        .take_while(|l| l.starts_with('|'))
        .collect();
    let split = |l: &str| -> Vec<String> {
        l.trim_matches('|')
            .split(" | ")
            .map(|c| c.trim().to_string())
            .collect()
    };
    let heads = split(lines.first().ok_or("no table")?);
    let mut out = BTreeMap::new();
    for line in lines.iter().skip(2) {
        let cells: Cells = heads.iter().cloned().zip(split(line)).collect();
        if cells.len() != heads.len() {
            return Err(format!("ragged row: {line}"));
        }
        let task = cells.get("task").map(|t| t.trim_matches('`').to_string());
        let key = (task, cells["model"].clone());
        if out.insert(key.clone(), cells).is_some() {
            return Err(format!("row twice: {key:?}"));
        }
    }
    Ok(out)
}

fn commas(digits: &str) -> String {
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

fn gap(reason: &str) -> String {
    format!("unavailable: `{reason}`")
}

/// A harness figure as displayed: a count with separators, a ratio to four
/// places, dollars to six, or the typed reason.
fn shown(v: &Value, kind: &str) -> String {
    if v["status"] != "present" {
        return gap(v["reason"].as_str().expect("a typed reason"));
    }
    match kind {
        "count" => commas(&v["value"].as_u64().expect("a count").to_string()),
        "ratio" => {
            let text = format!("{:.4}", v["value"].as_f64().unwrap());
            let (whole, frac) = text.split_once('.').unwrap();
            format!("{}.{frac}", commas(whole))
        }
        _ => format!("{:.6}", v["value"].as_f64().unwrap()),
    }
}

/// Input or output tokens over the group's scored rows, from each trial's
/// companion totals: the checked sum, or the reason it is withheld.
fn split(rows: &[&TrialResult], usage: &Companions, input: bool) -> String {
    let mut sum = 0u64;
    for r in rows.iter().filter(|r| r.outcome != Outcome::HarnessError) {
        let Some(c) = usage.get(&r.trial_id) else {
            return gap("incomplete_attribution");
        };
        let t = c.totals();
        let fact = if input {
            t.input_tokens
        } else {
            t.output_tokens
        };
        let Fact::Present { value } = fact else {
            return gap("missing_required_count");
        };
        match sum.checked_add(value) {
            Some(n) if n <= swarmail_evals::usage::COUNT_LIMIT => sum = n,
            _ => return gap("sum_overflow"),
        }
    }
    commas(&sum.to_string())
}

/// What the page must show for one group, from the harness's
/// `nested_usage` and the companions.
fn expected_row(nested: &Value, rows: &[&TrialResult], usage: &Companions) -> Cells {
    let total = &nested["total_tokens"];
    let (input, output) = (split(rows, usage, true), split(rows, usage, false));
    // The split must add up to the harness's own total.
    if let (Some(t), Ok(i), Ok(o)) = (
        total["value"].as_u64(),
        input.replace(',', "").parse::<u64>(),
        output.replace(',', "").parse::<u64>(),
    ) {
        assert_eq!(i + o, t, "input plus output is the harness's total");
    }
    let values = [
        nested["scored_trials"].as_u64().unwrap().to_string(),
        nested["passes"].as_u64().unwrap().to_string(),
        shown(&nested["tokens_per_success"], "ratio"),
        input,
        output,
        shown(&nested["cache_read_tokens"], "count"),
        shown(&nested["cache_write_tokens"], "count"),
        shown(&nested["num_turns"], "count"),
        shown(&nested["total_cost_usd"], "usd"),
    ];
    COLUMNS.iter().map(|c| c.to_string()).zip(values).collect()
}

/// The harness's view of both tables, computed once per test binary: the
/// printed replay run through the CLI, and the library over the same root.
struct Harness {
    models: BTreeMap<Key, Cells>,
    cells: BTreeMap<Key, Cells>,
}

fn harness() -> &'static Harness {
    static HARNESS: OnceLock<Harness> = OnceLock::new();
    HARNESS.get_or_init(|| {
        let repo = repo();
        let out = tempdir();
        let page = out.path().join("accounting.md");
        let run = cli()
            .current_dir(&repo)
            .args([
                "report",
                "--input",
                &format!("{EVIDENCE}/paid.jsonl"),
                "--usage-from",
                &format!("{EVIDENCE}/paid"),
                "--page",
            ])
            .arg(&page)
            .output()
            .unwrap();
        assert!(
            run.status.success(),
            "{}",
            String::from_utf8_lossy(&run.stderr)
        );
        let report: Value = serde_json::from_slice(&run.stdout).unwrap();
        // The emitted accounting page is the harness's rendering of the
        // same report, one row per group.
        let emitted = std::fs::read_to_string(&page).unwrap();
        assert_eq!(emitted, swarmail_evals::toolvalues::render_page(&report));
        assert_eq!(
            emitted
                .lines()
                .filter(|l| l.starts_with("| ") && !l.starts_with("| task |"))
                .count(),
            96
        );

        let text = std::fs::read_to_string(repo.join(EVIDENCE).join("paid.jsonl")).unwrap();
        let rows = swarmail_evals::report::parse_rows(&text).unwrap();
        let usage = swarmail_evals::artifacts::companions(&repo.join(EVIDENCE).join("paid"), &rows)
            .unwrap();

        let mut cells = BTreeMap::new();
        for g in report["groups"].as_array().unwrap() {
            let (task, model) = (g["task"].as_str().unwrap(), g["agent"].as_str().unwrap());
            let mine: Vec<&TrialResult> = rows
                .iter()
                .filter(|r| r.task.as_deref() == Some(task) && r.agent.as_deref() == Some(model))
                .collect();
            cells.insert(
                (Some(task.to_string()), model.to_string()),
                expected_row(&g["nested_usage"], &mine, &usage),
            );
        }
        let mut models = BTreeMap::new();
        for m in MODELS {
            let mine: Vec<&TrialResult> = rows
                .iter()
                .filter(|r| r.agent.as_deref() == Some(m))
                .collect();
            let nested = swarmail_evals::usage::summarize(&mine, &usage).unwrap();
            models.insert((None, m.to_string()), expected_row(&nested, &mine, &usage));
        }
        Harness { models, cells }
    })
}

/// The page's two tables against the harness: the same row keys, and in
/// every row the same text under every figure column.
fn check(page: &str, harness: &Harness) -> Result<(), String> {
    for (heading, want) in [
        ("## Tokens per success by model", &harness.models),
        ("## Tokens per success by task and model", &harness.cells),
    ] {
        let got = page_table(page, heading)?;
        if got.keys().collect::<Vec<_>>() != want.keys().collect::<Vec<_>>() {
            return Err(format!("{heading}: not the harness's rows"));
        }
        for (key, cells) in want {
            for (column, value) in cells {
                let shown = got[key].get(column).map(String::as_str);
                if shown != Some(value.as_str()) {
                    return Err(format!(
                        "{heading} {key:?} {column}: page {shown:?}, harness {value:?}"
                    ));
                }
            }
        }
    }
    Ok(())
}

fn committed_page() -> String {
    std::fs::read_to_string(repo().join(PAGE)).unwrap()
}

#[test]
fn token_reference_the_printed_replay_agrees_with_every_row() {
    let page = committed_page();
    assert!(page.contains(&format!(
        "swarmail-evals report --input {EVIDENCE}/paid.jsonl --usage-from {EVIDENCE}/paid --page \"$out/accounting.md\""
    )));
    let h = harness();
    assert_eq!((h.models.len(), h.cells.len()), (6, 96));
    check(&page, h).unwrap();
    // The typed gaps are the harness's: Claude carries cost and cache
    // writes, Codex and dsh withhold both for the same group reason.
    for ((_, model), cells) in &h.models {
        let claude = model.starts_with("claude-");
        for column in ["cost (USD)", "cache writes"] {
            assert_eq!(
                cells[column] == gap("missing_required_count"),
                !claude,
                "{model} {column}"
            );
        }
    }
}

#[test]
fn token_reference_the_comparison_catches_a_swap_and_a_changed_reason() {
    let page = committed_page();
    let h = harness();
    let opus = &h.models[&(None, "claude-opus".to_string())];
    let (input, output) = (&opus["input tokens"], &opus["output tokens"]);
    let row = page
        .lines()
        .find(|l| l.starts_with("| claude-opus |"))
        .unwrap();
    let swapped_row = row
        .replacen(&format!("| {input} |"), "| INPUT |", 1)
        .replacen(&format!("| {output} |"), &format!("| {input} |"), 1)
        .replacen("| INPUT |", &format!("| {output} |"), 1);
    assert_ne!(row, swapped_row);
    let swapped = page.replacen(row, &swapped_row, 1);
    assert!(check(&swapped, h).unwrap_err().contains("input tokens"));

    let gapped = page
        .lines()
        .find(|l| l.starts_with("| `otp` | codex-sol |"))
        .unwrap();
    let reason = page.replacen(
        gapped,
        &gapped.replacen("`missing_required_count`", "`field_absent`", 1),
        1,
    );
    assert!(check(&reason, h).unwrap_err().contains("page"));

    let dropped = page.replacen(row, "", 1);
    assert!(check(&dropped, h).is_err());
}
