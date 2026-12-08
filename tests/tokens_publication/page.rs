//! `docs/evals/tokens-2026-12-01.md`, rendered whole from the reconciled
//! run: the outsider's opening, the method, the authorization record, the
//! limits, both tables with the rerun sessions between them, provenance,
//! what is committed, and the harness command that recomputes the figures.

use std::collections::BTreeMap;
use std::fmt::Write;

use serde_json::Value;

use crate::accounting::{Group, group, show, show_per_success};
use crate::evidence::{FIELDS, Fact, MODELS, ROOT, Run, SUMS, SUMS_SHA256, Unscored};
use crate::markdown::table;
use crate::numbers::thousands;

pub const PAGE: &str = "docs/evals/tokens-2026-12-01.md";

/// The facts the page states that are not figures: counted from the
/// reconciled run and the committed listing.
pub struct Counts {
    pub files: usize,
    pub bytes: u64,
}

/// The model-wide group, over its scored trials in `paid.jsonl` order.
pub fn model_group(run: &Run, model: &str) -> Group {
    let trials: Vec<_> = run.scored.iter().filter(|t| t.model == model).collect();
    group(&trials)
}

/// One task × model cell.
pub fn cell_group(run: &Run, task: &str, model: &str) -> Group {
    let trials: Vec<_> = run
        .scored
        .iter()
        .filter(|t| t.model == model && t.task == task)
        .collect();
    group(&trials)
}

/// A model's identity as its rows record it: the declared model and the
/// client profile, each the same on every one of its rows.
pub fn identity(run: &Run, model: &str) -> (String, String) {
    let mut seen: Vec<(String, String)> = Vec::new();
    for row in run.rows.iter().filter(|r| r["agent"] == model) {
        let a = &row["provenance"]["agent"];
        let pair = (
            a["model"]["value"].as_str().unwrap_or("").to_string(),
            a["cli"]["profile"].as_str().unwrap_or("").to_string(),
        );
        if !seen.contains(&pair) {
            seen.push(pair);
        }
    }
    assert_eq!(seen.len(), 1, "{model}: one model and profile on every row");
    seen.remove(0)
}

/// One value every scored row carries at `path`, the same on all of them.
pub fn uniform(run: &Run, path: &[&str]) -> String {
    let mut seen: Vec<String> = Vec::new();
    for row in &run.rows {
        let v = path.iter().fold(row, |v, k| &v[*k]);
        let s = match v {
            Value::String(s) => s.clone(),
            other => other.to_string(),
        };
        if !seen.contains(&s) {
            seen.push(s);
        }
    }
    assert_eq!(seen.len(), 1, "{path:?}: one value on every row");
    seen.remove(0)
}

/// Leaf reasons per model and field over the scored sessions: the reason a
/// session's own fact is unavailable, and on how many sessions.
pub fn leaf_gaps(run: &Run) -> BTreeMap<(usize, usize), BTreeMap<String, usize>> {
    let mut out: BTreeMap<(usize, usize), BTreeMap<String, usize>> = BTreeMap::new();
    for t in &run.scored {
        let m = MODELS.iter().position(|x| *x == t.model).unwrap();
        for s in &t.sessions {
            for (f, fact) in s.facts.iter().enumerate() {
                if let Fact::Gap(reason) = fact {
                    *out.entry((m, f))
                        .or_default()
                        .entry(reason.clone())
                        .or_default() += 1;
                }
            }
        }
    }
    out
}

fn sessions_of(run: &Run, model: &str) -> usize {
    run.scored
        .iter()
        .filter(|t| t.model == model)
        .map(|t| t.sessions.len())
        .sum()
}

/// The by-model rows, in `MODELS` order: the model, its declared model and
/// its formatted figures under `FIGURE_HEADS`. The page's by-model table and
/// the results page's compact table are both cut from these.
pub fn model_rows(run: &Run) -> Vec<(String, String, Vec<String>)> {
    MODELS
        .iter()
        .map(|m| {
            let (declared, _) = identity(run, m);
            (m.to_string(), declared, row_of(&model_group(run, m)))
        })
        .collect()
}

/// The public results page (#506) and its token block.
pub const RESULTS: &str = "docs/results.md";
pub const RESULTS_BEGIN: &str = "<!-- results-tokens:begin. Derived from docs/evals/reference-2026-12-01/ by tests/tokens_publication.rs; a hand edit fails that test. -->";
pub const RESULTS_END: &str = "<!-- results-tokens:end -->";
/// The columns of the by-model table the results page shows, by heading.
pub const COMPACT: [&str; 3] = ["scored trials", "tokens per success", "cost (USD)"];

/// The results page's token table: the by-model rows with the model and
/// the `COMPACT` columns only, the same formatted strings, between its
/// markers.
pub fn compact(run: &Run) -> String {
    let at: Vec<usize> = COMPACT
        .iter()
        .map(|h| FIGURE_HEADS.iter().position(|f| f == h).unwrap())
        .collect();
    let rows: Vec<Vec<String>> = model_rows(run)
        .into_iter()
        .map(|(m, _, figures)| {
            let mut r = vec![m];
            r.extend(at.iter().map(|i| figures[*i].clone()));
            r
        })
        .collect();
    let heads: Vec<String> = std::iter::once("model")
        .chain(COMPACT)
        .map(String::from)
        .collect();
    let mut out = format!("{RESULTS_BEGIN}\n\n");
    table(&mut out, &heads, &rows);
    out.push_str(RESULTS_END);
    out
}

fn row_of(g: &Group) -> Vec<String> {
    vec![
        g.scored.to_string(),
        g.passes.to_string(),
        show_per_success(&g.per_success),
        show(&g.input),
        show(&g.output),
        show(&g.cache_read),
        show(&g.cache_write),
        show(&g.turns),
        show(&g.cost),
    ]
}

pub const FIGURE_HEADS: [&str; 9] = [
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

fn heads(lead: &[&str]) -> Vec<String> {
    lead.iter()
        .chain(FIGURE_HEADS.iter())
        .map(|s| s.to_string())
        .collect()
}

/// What an unscored leaf's usage record says, in words.
fn recorded(u: &Unscored) -> String {
    match &u.sessions {
        None => "no usage record: the leaf commits no session receipt".into(),
        Some(list) => {
            let codes: Vec<String> = list
                .iter()
                .map(|s| format!("`{}`", s.disposition))
                .collect();
            if list.len() == 1 {
                format!("its one session: {}", codes[0])
            } else {
                format!(
                    "its {} sessions, in assignment order: {}",
                    list.len(),
                    codes.join(", ")
                )
            }
        }
    }
}

fn short(id: &str) -> String {
    format!("`{}…`", &id[..8])
}

/// The page, whole.
pub fn render(run: &Run, receipt: &Value, counts: &Counts) -> String {
    let mut out = String::new();
    opening(&mut out, run);
    authorization(&mut out);
    limits(&mut out, run, receipt);
    figures(&mut out, run);
    provenance(&mut out, run);
    committed(&mut out, counts);
    reproduce(&mut out);
    out
}

fn opening(out: &mut String, run: &Run) {
    let scored = run.scored.len();
    let passed = run.scored.iter().filter(|t| t.pass).count();
    assert_eq!(
        (passed, crate::evidence::TRIALS),
        (scored, 5),
        "all passed, five times"
    );
    writeln!(
        out,
        "# Tokens per success: the token reference run of 2026-12-01\n\n\
         On 1 December 2026 six AI models each tried the same {tasks} small tasks five times, \
         {scored} scored attempts in all. Each task asks an agent to finish one step of a test web \
         application that depends on an email (confirm a sign-up, enter a one-time code, follow a \
         login link, reset a password, answer a support message) by reading the mail that \
         Swarmail, the test mail server this repository builds, received. A program, not a person, \
         scored every attempt, and all {passed} passed. A model reads and writes text \
         in tokens, pieces of words that providers count and bill by. This page gives, for each \
         model and for each task-and-model pair, its **tokens per success**: the input tokens plus \
         the output tokens of every scored attempt, as the model's own client reported them at the \
         end of each session, divided by the number of attempts that passed. It is not a bill: the \
         counts are the client's report, not a provider's invoice, each family counts tokens in \
         its own units, and only the Claude client reported a dollar cost. It is not a measurement \
         of Swarmail or of any other mail server, and it compares this run with nothing: it is the \
         fixed reference a later run can be measured against (accepted decision \
         [0136](../decisions/0136-paid-token-reference.md)). Its limits stand below, before the \
         figures.\n",
        tasks = run.tasks.len(),
    )
    .unwrap();
    writeln!(
        out,
        "**Method.** The harness `swarmail-evals` ran one product of `swarmail-evals baseline \
         --via-brokkr`. Each model's client ran inside brokkr's nested driver; at the end of each \
         agent session the driver's forge-driver/v1 `checkpoint` and `result` fields carry six \
         figures: input tokens, output tokens, cache reads, cache writes, turns and cost in US \
         dollars. The harness writes them, one entry per agent session, into a `usage.json` beside \
         each attempt's scored result and binds it there by digest (route (b) of accepted 0136's \
         2026-11-23 addendum). For a group, one model's 80 scored attempts or one task-and-model \
         pair's five, tokens per success is the checked sum of input plus output tokens over every \
         session of every scored attempt, divided once by the group's passes; a failed attempt \
         would count in the sum too, and there were none. `inbox-isolation` runs three agents at \
         once, so each of its attempts adds three sessions. Cache reads and cache writes are \
         reported beside the total and never added to it. Every column stands on its own \
         availability: if any scored attempt in a group lacks a figure, the group's figure is \
         unavailable and the table prints the reason the harness types \
         (`missing_required_count`), never a zero and never an estimate. Counts are exact \
         integers; tokens per success is printed to four decimal places, exact for the \
         denominators here (5 and 80); dollars are added in the row order of `paid.jsonl` and \
         printed to six decimals. The page is byte for byte the output of \
         `tests/tokens_publication.rs`, which reads only the committed evidence under \
         [`reference-2026-12-01/`](reference-2026-12-01/), and `evals/tests/report.rs` checks \
         every figure and every gap in both tables against the harness's own accounting over the \
         same files (*Reproduce*, below).\n"
    )
    .unwrap();
}

fn authorization(out: &mut String) {
    out.push_str(
        "## Authorization\n\n\
         Accepted decision [0136](../decisions/0136-paid-token-reference.md) designates this run \
         as the token reference for #164's \"30% below the baseline\" (its 2026-12-02 addendum: \
         the operator's ruling \"2. yes\"), and says its figures are published through the report \
         page under #163. Issue #500 records the authorization to publish in two parts, kept \
         apart here as they are there. The operator's words: on 2026-12-08 the dispatcher asked \
         \"Say whether I may publish them for item 5, as you did for the comparison\", as item 2 \
         of a list of five, and the operator answered \"go with recommended everywhere\". The \
         dispatcher's reading of them: \"The dispatcher reads that as yes and records the reading \
         here; the operator can still say otherwise before this merges.\" The paragraph of #500 \
         that holds both is copied in `specs/token-reference-page/issue-500-authorization.md`.\n\n",
    );
}

/// "a, b and c".
fn and_list(items: &[&str]) -> String {
    match items {
        [] => String::new(),
        [one] => one.to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// The models whose every scored session reports exactly one turn; the
/// others report more than one on every session.
fn one_turn_models(run: &Run) -> Vec<&'static str> {
    let mut out = Vec::new();
    for m in MODELS {
        let turns: Vec<u64> = run
            .scored
            .iter()
            .filter(|t| t.model == m)
            .flat_map(|t| &t.sessions)
            .map(|s| match s.facts[4] {
                Fact::Count(n) => n,
                _ => panic!("{m}: turns present on every session"),
            })
            .collect();
        if turns.iter().all(|n| *n == 1) {
            out.push(m);
        } else {
            assert!(
                turns.iter().all(|n| *n > 1),
                "{m}: more than one turn on every session"
            );
        }
    }
    assert_eq!(
        out,
        ["codex-sol", "codex-luna"],
        "the page names the Codex models"
    );
    out
}

/// Cache reads at most the input count on every scored session, as the
/// page states.
fn reads_within_input(run: &Run) -> bool {
    run.scored
        .iter()
        .flat_map(|t| &t.sessions)
        .all(|s| matches!((&s.facts[0], &s.facts[2]), (Fact::Count(i), Fact::Count(r)) if r <= i))
}

/// "7 codex-luna and 1 glm-dashscope", in model order.
fn by_model(unscored: &[Unscored]) -> String {
    let parts: Vec<String> = MODELS
        .iter()
        .filter_map(|m| {
            let n = unscored.iter().filter(|u| u.model == *m).count();
            (n > 0).then(|| format!("{n} {m}"))
        })
        .collect();
    parts.join(" and ")
}

/// The sessions of a model's unscored leaves that ended with `code`.
fn ended(unscored: &[Unscored], model: &str, code: &str) -> usize {
    unscored
        .iter()
        .filter(|u| u.model == model)
        .flat_map(|u| u.sessions.iter().flatten())
        .filter(|s| s.disposition == code)
        .count()
}

/// The models whose every scored session lacks `field` for one reason,
/// with that reason and the session count; panics on a mixed picture,
/// which the page would then have to describe differently.
fn absent_everywhere(run: &Run, field: usize) -> (Vec<&'static str>, String, Vec<usize>) {
    let gaps = leaf_gaps(run);
    let mut models = Vec::new();
    let mut reasons = Vec::new();
    let mut sessions = Vec::new();
    for (m, model) in MODELS.iter().enumerate() {
        if let Some(by_reason) = gaps.get(&(m, field)) {
            assert_eq!(
                by_reason.len(),
                1,
                "{model} {}: one leaf reason",
                FIELDS[field]
            );
            let (reason, n) = by_reason.iter().next().unwrap();
            assert_eq!(*n, sessions_of(run, model), "{model}: every session");
            models.push(*model);
            reasons.push(reason.clone());
            sessions.push(*n);
        }
    }
    reasons.dedup();
    assert_eq!(reasons.len(), 1, "{}: one leaf reason", FIELDS[field]);
    (models, reasons.remove(0), sessions)
}

fn limits(out: &mut String, run: &Run, receipt: &Value) {
    let unscored = &run.unscored;
    let passes = run.scored.iter().filter(|t| t.pass).count();
    let fails = run.scored.len() - passes;
    let groups = run.tasks.len() * MODELS.len();
    let all_pass = (0..groups).all(|i| {
        let g = cell_group(run, &run.tasks[i / MODELS.len()], MODELS[i % MODELS.len()]);
        g.passes == g.scored
    });
    assert!(
        all_pass && fails == 0,
        "the limits below say every group passed"
    );
    assert_eq!(ended(unscored, "codex-luna", "driver_result_missing"), 6);
    let (cost_models, cost_reason, cost_sessions) = absent_everywhere(run, 5);
    let (write_models, write_reason, _) = absent_everywhere(run, 3);
    assert_eq!(cost_models, write_models, "the same models lack both");
    assert_eq!(cost_models.len(), 4, "the page says four models");
    assert_eq!(unscored.len(), 8, "the page says eight sessions");
    for f in [0, 1, 2, 4] {
        assert!(
            leaf_gaps(run).keys().all(|(_, g)| *g != f),
            "{} present on every scored session",
            FIELDS[f]
        );
    }
    let with_cost: Vec<&str> = MODELS
        .iter()
        .copied()
        .filter(|m| !cost_models.contains(m))
        .collect();
    let one_turn = one_turn_models(run);
    assert!(
        reads_within_input(run),
        "the page says reads never exceed input"
    );
    let receipt_attempts: u64 = receipt["groups"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g["attempts"].as_u64().unwrap())
        .sum();
    let note = receipt["tool_surface_note"].as_str().unwrap();
    let auth: Vec<String> = run.manifest["contracts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["family"] == "claude")
        .map(|c| format!("`{}`", c["auth_shape"].as_str().unwrap()))
        .collect();
    assert!(cost_sessions.iter().all(|n| *n == cost_sessions[0]));
    writeln!(
        out,
        "## Limits and disclosures\n\n\
         These stand beside every figure below.\n\n\
         1. **Eight sessions were rerun, and their tokens are in no figure.** The run retained \
         {leaves} paid trial leaves; {scored} are the scored population. The other eight ended as \
         harness errors, and each slot was run again until it scored, as accepted \
         [0137](../decisions/0137-paid-baseline.md) provides: {who} (*The rerun sessions*, \
         below). 0136's 2026-12-02 addendum records why: five codex-luna sessions did their work \
         but wrote no result file (`driver_result_missing`); one was the dispatcher's own \
         interruption; in two `inbox-isolation` trials one of the three agent sessions exited with \
         an error. Whatever those eight attempts spent is counted nowhere on this page: a figure \
         here covers the attempts that were scored, not everything the run used.\n\
         2. **codex-luna's passes are not a compliance rate.** A session that does not write its \
         result file is rerun, not failed. The leaves record `driver_result_missing` on six \
         codex-luna sessions (the five above and the third agent of its rerun `inbox-isolation` \
         trial), and codex-luna's {luna} passes were reached only after those reruns, so they say \
         nothing about how often it follows the instruction to write the file.\n\
         3. **The pass rate separates nothing.** Every one of the {groups} task-and-model groups \
         passed every scored trial ({passes} passes, {fails} failures). Tokens per success is \
         therefore the same as tokens per scored attempt here, and the pass rate tells no model or \
         task apart.\n\
         4. **Five trials per cell, prospective only.** Each task-and-model cell has five scored \
         trials and each model 80, from one run on one day. No spread or interval is given for any \
         token figure, and a cell's five attempts can differ widely. The run is a prospective \
         reference: it says nothing about costs before #152, attributes no saving to any change, \
         and no candidate is compared with it here; this page does not evaluate #164's \"30% below \
         the baseline\".\n\
         5. **Cost only for Claude.** The cost column is present for {with_cost}: Claude Code's \
         own session figure in US dollars, under the login shape {auth} the manifest records, not \
         checked against any invoice. For {without_cost} every scored session's record lacks the \
         field (`{cost_reason}`, on all {sessions} scored sessions of each), so each of their groups' cost is \
         unavailable (`missing_required_count`). Cache writes are lacking the same way \
         (`{write_reason}`) for the same four models. `{cost_reason}` is a session's own reason; \
         `missing_required_count` is the group's: one session without the field withholds the \
         group's figure.\n\
         6. **The driver's counts, not an invoice.** Every figure is a field of the nested \
         driver's forge-driver/v1 `checkpoint` and `result` messages, as each client reported it \
         to the driver; it carries no provider's invoice authority. Each family counts in its own \
         tokenizer's units, and whether a family's input count already includes its cache reads \
         is that client's definition, which this page does not check (on every scored session of \
         every model the cache reads are at most the input count). A figure compares most safely \
         within one model.\n\
         7. **Turns are the client's count.** {one_turn} report one turn on every scored session, \
         so their turns column counts sessions, not the model's steps; the Claude and dsh clients \
         report more than one turn on every session.\n\
         8. **The models did not have the same tools.** The run's report says: \"{note}\" Token \
         counts reflect those surfaces as well as the models.\n\
         9. **Session time ranks no mail server.** Agent-session wall time is never used as a \
         server measure ([0132 §9.7](../decisions/0132-mail-comparison-protocol-v4.md)): it is the \
         model's time to first token, its turns and its context. This page reports no session or \
         wall time. Every attempt ran against the same Swarmail executable (*Provenance*); nothing here \
         compares Swarmail with another server.\n\
         10. **The run's own report counts eight more attempts.** The run's `report.json`, kept \
         unchanged as its receipt, counts the eight harness errors among its {receipt_attempts} \
         attempts; the replay (*Reproduce*) reads `paid.jsonl`, which holds the {scored} scored \
         rows, and counts {scored}. Every token, cache, turn and cost figure of their {groups} \
         groups is the same, and the suite checks it.\n",
        leaves = run.leaves,
        scored = run.scored.len(),
        who = by_model(unscored),
        luna = model_group(run, "codex-luna").passes,
        with_cost = and_list(&with_cost),
        one_turn = and_list(&one_turn),
        auth = auth.join(", "),
        without_cost = and_list(&cost_models),
        sessions = cost_sessions[0],
    )
    .unwrap();
}

fn figures(out: &mut String, run: &Run) {
    out.push_str("## Tokens per success by model\n\n");
    let rows: Vec<Vec<String>> = model_rows(run)
        .into_iter()
        .map(|(m, declared, figures)| {
            let mut r = vec![m, format!("`{declared}`")];
            r.extend(figures);
            r
        })
        .collect();
    table(out, &heads(&["model", "declared model"]), &rows);
    out.push_str(
        "Each row pools the model's 80 scored attempts. The limits above apply to every row: \
         every attempt passed, the eight rerun sessions are in no figure, and a cost or cache-write \
         gap is the client's, not a zero.\n\n",
    );

    out.push_str(
        "## The rerun sessions\n\n\
         The eight retained leaves outside the scored population, each a harness error whose slot \
         a later attempt scored. None of their tokens is in any figure on this page.\n\n",
    );
    let rows: Vec<Vec<String>> = run
        .unscored
        .iter()
        .map(|u| {
            vec![
                u.model.clone(),
                format!("`{}`", u.task),
                u.rep.to_string(),
                short(&u.attempt),
                short(&u.trial_id),
                recorded(u),
                short(&u.replaced_by),
            ]
        })
        .collect();
    table(
        out,
        &[
            "model",
            "task",
            "repetition index",
            "attempt",
            "trial",
            "what the leaf records",
            "slot scored by trial",
        ]
        .map(String::from),
        &rows,
    );

    out.push_str(
        "## Tokens per success by task and model\n\n\
         Each row is one task-and-model cell of five scored attempts, in the manifest's task and \
         model order. The limits above apply to every row.\n\n",
    );
    let mut rows = Vec::new();
    for task in &run.tasks {
        for m in MODELS {
            let mut r = vec![format!("`{task}`"), m.to_string()];
            r.extend(row_of(&cell_group(run, task, m)));
            rows.push(r);
        }
    }
    table(out, &heads(&["task", "model"]), &rows);
}

fn provenance(out: &mut String, run: &Run) {
    let m = &run.manifest;
    let present = |v: &Value| v["value"].as_str().unwrap().to_string();
    let tasks: Vec<String> = run.tasks.iter().map(|t| format!("`{t}`")).collect();
    let clients: Vec<String> = m["contracts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            format!(
                "{} `{}` version {}, sha256 `{}`, login shape `{}`",
                c["family"].as_str().unwrap(),
                c["cli"]["profile"].as_str().unwrap(),
                c["cli"]["version"].as_str().unwrap(),
                c["cli"]["sha256"].as_str().unwrap(),
                c["auth_shape"].as_str().unwrap(),
            )
        })
        .collect();
    let models: Vec<String> = MODELS
        .iter()
        .map(|a| {
            let (declared, profile) = identity(run, a);
            format!("{a}: `{declared}` under `{profile}`")
        })
        .collect();
    let causes: BTreeMap<&str, usize> =
        run.attempts.values().fold(BTreeMap::new(), |mut acc, c| {
            *acc.entry(c.as_str()).or_default() += 1;
            acc
        });
    let causes: Vec<String> = causes.iter().map(|(c, n)| format!("{n} `{c}`")).collect();
    let holding: std::collections::BTreeSet<&str> =
        run.scored.iter().map(|t| t.attempt.as_str()).collect();
    let mut controls: BTreeMap<(String, String), usize> = BTreeMap::new();
    for c in &run.controls {
        let key = (
            c["agent"].as_str().unwrap().to_string(),
            c["outcome"].as_str().unwrap().to_string(),
        );
        *controls.entry(key).or_default() += 1;
    }
    let controls: Vec<String> = controls
        .iter()
        .map(|((agent, outcome), n)| format!("{agent}: {n} `{outcome}`"))
        .collect();
    let rows: Vec<Vec<String>> = vec![
        vec![
            "Product".into(),
            format!(
                "`{}` (the manifest), designated by 0136's 2026-12-02 addendum",
                m["product_id"].as_str().unwrap()
            ),
        ],
        vec![
            "Cohort".into(),
            format!(
                "{} tasks ({}) × {} models × {} trials: {} paid slots, all scored",
                run.tasks.len(),
                tasks.join(", "),
                MODELS.len(),
                crate::evidence::TRIALS,
                run.scored.len()
            ),
        ],
        vec![
            "Harness".into(),
            format!(
                "`{}` {}, built from main `{}` with a clean tree (`source_dirty` {}), executable sha256 `{}`",
                m["harness"]["package"].as_str().unwrap(),
                m["harness"]["version"].as_str().unwrap(),
                present(&m["harness"]["build_commit"]),
                m["harness"]["source_dirty"]["value"],
                present(&m["harness"]["executable_sha256"]),
            ),
        ],
        vec![
            "Target".into(),
            format!(
                "`swarmail` executable sha256 `{}`; its build commit is unavailable in the record (`{}`)",
                present(&m["target"]["executable_sha256"]),
                m["target"]["build_commit"]["reason"].as_str().unwrap(),
            ),
        ],
        vec![
            "Catalogue and scorer".into(),
            format!(
                "catalogue sha256 `{}`, scorer `{}` (every row)",
                uniform(run, &["provenance", "task", "catalogue_sha256"]),
                uniform(run, &["provenance", "task", "scorer_id"]),
            ),
        ],
        vec![
            "Fixture time".into(),
            format!("`{}` (the manifest)", m["master"]["fixture_time"].as_str().unwrap()),
        ],
        vec!["Clients (the manifest)".into(), clients.join("; ")],
        vec!["Models (the rows)".into(), models.join("; ")],
        vec![
            "Driver".into(),
            "brokkr v0.15.2's nested driver, as 0136's 2026-12-02 addendum records; the rows do not name the driver's version"
                .into(),
        ],
        vec![
            "Accounting channel".into(),
            "`via_brokkr_driver` on every usage record (version 1)".into(),
        ],
        vec![
            "Settings (every row)".into(),
            format!(
                "concurrency {}, `{}`, agent deadline {} ms",
                uniform(run, &["concurrency"]),
                uniform(run, &["confinement"]),
                uniform(run, &["provenance", "limits", "agent_deadline_ms", "value"]),
            ),
        ],
        vec![
            "Paid attempts".into(),
            format!(
                "{} attempt directories, each with its record and closing ({}); {} of them hold a scored trial; {} paid trial leaves",
                run.attempts.len(),
                causes.join(", "),
                holding.len(),
                run.leaves,
            ),
        ],
        vec![
            "Free controls".into(),
            format!(
                "{} rows in `controls.jsonl` and {} leaves under `controls/` ({}); in no figure",
                run.controls.len(),
                run.control_leaves,
                controls.join(", "),
            ),
        ],
    ];
    out.push_str("## Provenance\n\n");
    table(out, &["Fact".to_string(), "Value".to_string()], &rows);
}

fn committed(out: &mut String, counts: &Counts) {
    writeln!(
        out,
        "## What is committed\n\n\
         Everything the run retained is committed, unchanged, under \
         [`reference-2026-12-01/`](reference-2026-12-01/): {files} files, {bytes} bytes, each \
         listed by sha256 in the run's own [`{SUMS}`](reference-2026-12-01/{SUMS}), whose sha256 \
         is `{SUMS_SHA256}`. No staged file was left out. The one file of the run's root that is \
         not here is its transient `run.lock`, left out before staging; it has no recorded \
         digest. The replay below reads `paid.jsonl` and `paid/`; the suite reads every file and \
         refuses a changed, missing or extra one, a link, a repeated or missing scored slot, and \
         any byte of this page that differs from its derivation. `report.json` is the run's own \
         receipt and is checked, not rewritten; `controls.jsonl` and `controls/` hold the free \
         controls, which are in no figure.\n",
        files = thousands(counts.files as u64),
        bytes = thousands(counts.bytes),
    )
    .unwrap();
}

fn reproduce(out: &mut String) {
    writeln!(
        out,
        "## Reproduce\n\n\
         From the repository root, with a fresh destination for the page (`--page` never replaces \
         a file):\n\n\
         ```sh\n\
         cargo build --locked --manifest-path evals/Cargo.toml --bin swarmail-evals\n\
         export PATH=\"$PWD/evals/target/debug:$PATH\"\n\
         out=$(mktemp -d)\n\
         swarmail-evals report --input {ROOT}/paid.jsonl --usage-from {ROOT}/paid --page \"$out/accounting.md\" > \"$out/report.json\"\n\
         ```\n\n\
         `$out/report.json` holds one group per task and model; each group's `nested_usage` has \
         its `scored_trials`, `passes`, `total_tokens` (input plus output), `tokens_per_success`, \
         `cache_read_tokens`, `cache_write_tokens`, `num_turns` and `total_cost_usd`, each a value \
         or its typed reason, and `$out/accounting.md` is the harness's own task-by-model table. \
         The harness reports the token total, not input and output apart, and no model-wide row: \
         the page's split and its model rows are the same `usage.json` files summed by the \
         harness's `Companion::totals` and `usage::summarize`, which is how \
         `evals/tests/report.rs` checks them. The replay runs the checkout's harness, not the \
         run's own executable; the run's own figures are in `report.json`, and they agree.\n\n\
         The proofs:\n\n\
         ```sh\n\
         cargo test --locked --test tokens_publication\n\
         cargo test --manifest-path evals/Cargo.toml --locked --test report token_reference\n\
         ```"
    )
    .unwrap();
}
