//! The README lead and the landing page's comparison block (accepted
//! decision 0146): the cells of 0132 §13.2's table, selected by the same
//! `pick` as the write-up's operator table, from the same rows, ranks and
//! rounding, rendered as Markdown for `README.md` and as HTML for
//! `docs/index.html`. Each block is compared whole with what is committed
//! between its markers.

use crate::derive::*;
use crate::numbers::thousands;
use crate::page::Ctx;
use crate::page_sections::{Pick, pick};
use crate::render::PAGE;
use crate::sections::*;

pub const README: &str = "README.md";
pub const LANDING: &str = "docs/index.html";
pub const DECISION: &str = "docs/decisions/0146-v4-readme-claim.md";
pub const AGENT_PAGE: &str = "docs/evals/agent-comparison-2026-11-09.md";
pub const CELLS_PAGE: &str = "docs/evals/v4-2026-12-06-cells.md";
pub const BEGIN: &str = "<!-- v4-lead:begin. Derived from docs/evals/v4-2026-12-06/ by tests/v4_publication.rs (decision 0146); a hand edit fails that test. -->";
pub const END: &str = "<!-- v4-lead:end -->";
/// Where a landing-page link resolves: the repository on GitHub, because
/// the landing page is served apart from the repository's tree.
pub const SITE: &str = "https://github.com/feedback-loop-ai/swarmail/blob/main/";

/// The sections of the published page the lead links, by GitHub's heading
/// anchor.
pub const COST_AT: &str = "cost-c8-reused";
pub const IDLE_AT: &str = "idle-memory-and-startup";
pub const RETAINED_AT: &str = "mib-per-1000-retained-54";
pub const FIXED_AT: &str = "fixed-facts";
pub const READS_AT: &str = "native-surface-at-fill-10000-and-concurrency-8";
pub const WAIT_AT: &str = "wait-best";
pub const SUITE_AT: &str = "parallelism-8";
pub const LIMITS_AT: &str = "limits-of-this-run";
pub const REPRODUCE_AT: &str = "reproduce";
pub const ANCHORS: [&str; 9] = [
    COST_AT,
    IDLE_AT,
    RETAINED_AT,
    FIXED_AT,
    READS_AT,
    WAIT_AT,
    SUITE_AT,
    LIMITS_AT,
    REPRODUCE_AT,
];

/// The name a reader knows each target by. A target without one fails the
/// derivation.
pub fn display(target: &str) -> &'static str {
    match target {
        "swarmail" => "Swarmail",
        "mailpit" => "Mailpit",
        "mailhog" => "MailHog",
        "mailslurper" => "MailSlurper, official release",
        "mailslurper-source-build" => "MailSlurper, built from source",
        "smtp4dev" => "smtp4dev",
        "inbucket" => "Inbucket",
        "greenmail" => "GreenMail",
        "alkemio-mailslurper" => "MailSlurper, Alkemio's patched image",
        other => panic!("no reader's name for target {other}"),
    }
}

/// One run of prose: text (backticks in it are code spans), a code span,
/// bold text, or a link to a repository file with an optional anchor.
#[derive(Clone, Debug)]
pub enum Seg {
    Text(String),
    Code(String),
    Strong(String),
    Link(String, &'static str, &'static str),
}

fn t(x: impl Into<String>) -> Seg {
    Seg::Text(x.into())
}

fn link(label: &str, path: &'static str, at: &'static str) -> Seg {
    Seg::Link(label.into(), path, at)
}

pub fn rank_of(c: &Ctx, r: &Row, metric: &str) -> Option<usize> {
    c.ranks
        .get(&(
            r.section.into(),
            r.group.clone(),
            r.target.clone(),
            metric.into(),
        ))
        .copied()
}

/// One figure: its median in the column's unit, printed by the page's
/// rounding rule ([`num`]), and its tail — the rank of its row, or
/// `unranked` when the row is not at equal results. `None` when the row
/// has no figure.
pub fn figure(
    c: &Ctx,
    row: Option<&Row>,
    metric: &str,
    conv: fn(f64) -> f64,
) -> Option<(String, String)> {
    let r = row?;
    let f = r.figs.iter().find(|f| f.metric == metric).unwrap();
    let v = f.value?;
    let mut text = num(conv(v));
    // A figure fewer repetitions contributed to keeps the page's marker.
    if let Some(at) = f.text.rfind(" (n=") {
        text.push_str(&f.text[at..]);
    }
    let tail = match rank_of(c, r, metric) {
        Some(k) => format!(" (#{k})"),
        None if !r.eligible => " (unranked)".into(),
        None => String::new(),
    };
    Some((text, tail))
}

fn same(x: f64) -> f64 {
    x
}

/// A shortfall word of the report, in plain words.
fn plain(token: &str) -> String {
    match token.trim() {
        "timeout" => "timed out".into(),
        "lost" => "mail lost".into(),
        "fidelity" => "content mismatch".into(),
        other => other.into(),
    }
}

/// The cell-level shortfalls of a row, before its per-repetition detail.
fn head_why(r: &Row) -> String {
    let first = r.why.split("; ").next().unwrap_or("");
    first.split(", ").map(plain).collect::<Vec<_>>().join(", ")
}

/// The integers of a ` · `-joined count column of a row.
fn counts(info: &str) -> Vec<u64> {
    info.split(" · ").map(|x| x.parse().unwrap()).collect()
}

/// The distinct per-repetition reasons of a row, each cut at its first
/// colon: `r0: no zero-fill baseline: …` reads `no zero-fill baseline`.
fn rep_reasons(r: &Row) -> String {
    let mut out: Vec<&str> = Vec::new();
    for part in r.why.split("; ") {
        let reason = part.split_once(": ").map_or(part, |(_, x)| x);
        let reason = reason.split(':').next().unwrap();
        if !out.contains(&reason) {
            out.push(reason);
        }
    }
    out.join("; ")
}

/// What stopped an API cell, in plain words with its counts.
fn api_reason(r: &Row) -> String {
    if r.why.contains("fill_not_reached") {
        return "the fill of 10,000 was not reached".into();
    }
    let planned = counts(&r.info[1])[0];
    let names = [
        "failed",
        "timed out",
        "wrong result",
        "inexact answer",
        "not started",
    ];
    counts(&r.info[2])
        .iter()
        .zip(names)
        .filter(|(n, _)| **n > 0)
        .map(|(n, name)| format!("{name}, {} of {}", thousands(*n), thousands(planned)))
        .collect::<Vec<_>>()
        .join("; ")
}

pub const BLOCKED: &str = "—, does not start";

/// The four measure columns of one target's row, line by line.
pub fn cells(c: &Ctx, target: &str) -> [Vec<String>; 4] {
    if does_not_start(c.ev, target).is_some() {
        return [0; 4].map(|_| vec![BLOCKED.to_owned()]);
    }
    let p = pick(c, target);
    [
        cost_cell(c, &p),
        footprint_cell(c, &p),
        reads_cell(c, &p),
        wait_suite_cell(c, &p),
    ]
}

fn cost_cell(c: &Ctx, p: &Pick) -> Vec<String> {
    let r = p.cost.unwrap();
    let [req, acc, vis, fid] = counts(&r.info[0])[..] else {
        panic!("a cost row's counts: {}", r.info[0])
    };
    let Some((v, tail)) = figure(c, p.cost, "visible_per_cpu_second", same) else {
        return vec![format!(
            "—, {}: {} of {} accepted",
            head_why(r),
            thousands(acc),
            thousands(req)
        )];
    };
    let mut out = vec![format!("{v} mail per CPU-second{tail}")];
    for (label, metric) in [("peak", "peak_memory_mib"), ("anon", "peak_anon_mib")] {
        let (v, tail) = figure(c, p.cost, metric, same).unwrap();
        out.push(format!("{label} {v} MiB{tail}"));
    }
    if !r.eligible {
        let mut why = format!("{} of {} seen", thousands(vis), thousands(req));
        if acc < req {
            why.push_str(&format!(", {} not accepted", thousands(req - acc)));
        }
        if fid > 0 {
            why.push_str(&format!(", {} with content mismatches", thousands(fid)));
        }
        out.push(format!("short: {why}"));
    }
    out
}

fn footprint_cell(c: &Ctx, p: &Pick) -> Vec<String> {
    let mut out = Vec::new();
    match figure(c, p.idle, "idle_memory_mib", same) {
        Some((v, tail)) => out.push(format!("idle {v} MiB{tail}")),
        None => out.push(format!("idle —, {}", head_why(p.idle.unwrap()))),
    }
    let ret = p.ret.unwrap();
    match figure(c, p.ret, "mib_per_1k_retained_current", same) {
        Some((v, tail)) if ret.eligible => out.push(format!(
            "per 1,000 kept {v} MiB{tail} at N = {}",
            thousands(ret.info[0].parse().unwrap())
        )),
        _ => out.push(format!("per 1,000 kept —, {}", rep_reasons(ret))),
    }
    let (v, tail) = figure(c, p.foot, "installed_bytes", mib).unwrap();
    out.push(format!("installed {v} MiB{tail}"));
    match (
        figure(c, p.start, "ready_ms", same),
        figure(c, p.start, "cpu_ms_to_ready", same),
    ) {
        (Some((a, at)), Some((b, bt))) => {
            out.push(format!("ready {a} ms{at}"));
            out.push(format!("CPU to ready {b} ms{bt}"));
        }
        _ => out.push(format!("startup —, {}", head_why(p.start.unwrap()))),
    }
    out
}

fn reads_cell(c: &Ctx, p: &Pick) -> Vec<String> {
    let mut out = Vec::new();
    for (name, row) in [("get", p.get), ("search", p.search)] {
        let r = row.unwrap();
        match (
            figure(c, row, "p50_us", same),
            figure(c, row, "p95_us", same),
        ) {
            (Some((a, at)), Some((b, bt))) => {
                out.push(format!("{name} p50 {a}{at}"));
                out.push(format!("{name} p95 {b}{bt}"));
                if !r.eligible {
                    out.push(format!("{name} short: {}", api_reason(r)));
                }
            }
            _ => out.push(format!("{name} —, {}", api_reason(r))),
        }
    }
    out
}

fn wait_suite_cell(c: &Ctx, p: &Pick) -> Vec<String> {
    let w = p.wait.unwrap();
    let mut out = vec![format!("wait by {}", w.info[0])];
    match (
        figure(c, p.wait, "ack_to_return_p50_us", same),
        figure(c, p.wait, "ack_to_return_p95_us", same),
    ) {
        (Some((a, at)), Some((b, bt))) => {
            out.push(format!("p50 {a}{at}"));
            out.push(format!("p95 {b}{bt}"));
            if !w.eligible {
                let reps = find_all(
                    &c.ev.report["wait_profiles"]["repetitions"],
                    &[("profile", w.group.as_str()), ("target", w.target.as_str())],
                );
                let total: u64 = ["present", "future"]
                    .iter()
                    .map(|k| {
                        sum_outcomes(&reps, k)
                            .as_object()
                            .unwrap()
                            .values()
                            .map(u)
                            .sum::<u64>()
                    })
                    .sum();
                out.push(format!(
                    "short: {} of {} waits missed",
                    thousands(counts(&w.info[2])[0]),
                    thousands(total)
                ));
            }
        }
        _ if w.why.contains("chunk_deadline") => out.push("—, timed out".into()),
        _ => out.push(format!("—, {}", w.why)),
    }
    let s = p.suite.unwrap();
    let (v, tail) = figure(c, p.suite, "suite_wall_ms", same).unwrap();
    out.push(format!("suite {v} ms{tail}"));
    let classes = counts(&s.info[2]);
    let planned = counts(&s.info[1])[0];
    let mut line = format!("{} of {} passed", thousands(classes[0]), thousands(planned));
    let names = ["wrong mail", "timeout", "interference", "harness"];
    let failed: Vec<String> = classes[1..]
        .iter()
        .zip(names)
        .filter(|(n, _)| **n > 0)
        .map(|(n, name)| format!("{name} {}", thousands(*n)))
        .collect();
    if !failed.is_empty() {
        line.push_str(&format!("; {}", failed.join(", ")));
    }
    out.push(line);
    out
}

/// The lead's ranked measures: a reader's label, the row and the metric.
pub fn measures<'a>(p: &Pick<'a>) -> [(&'static str, Option<&'a Row>, &'static str); 15] {
    [
        ("mail per CPU-second", p.cost, "visible_per_cpu_second"),
        ("peak memory", p.cost, "peak_memory_mib"),
        ("peak anon memory", p.cost, "peak_anon_mib"),
        ("idle memory", p.idle, "idle_memory_mib"),
        (
            "memory per 1,000 kept",
            p.ret,
            "mib_per_1k_retained_current",
        ),
        ("installed size", p.foot, "installed_bytes"),
        ("ready time", p.start, "ready_ms"),
        ("CPU to ready", p.start, "cpu_ms_to_ready"),
        ("get p50", p.get, "p50_us"),
        ("get p95", p.get, "p95_us"),
        ("search p50", p.search, "p50_us"),
        ("search p95", p.search, "p95_us"),
        ("wait p50", p.wait, "ack_to_return_p50_us"),
        ("wait p95", p.wait, "ack_to_return_p95_us"),
        ("suite time", p.suite, "suite_wall_ms"),
    ]
}

/// Every lead figure on which Swarmail ranks below first, with the
/// targets ranked first there.
pub fn swarmail_losses(c: &Ctx) -> Vec<String> {
    let p = pick(c, SWARMAIL);
    let mut out = Vec::new();
    for (label, row, metric) in measures(&p) {
        let r = row.unwrap();
        let Some(k) = rank_of(c, r, metric).filter(|k| *k > 1) else {
            continue;
        };
        let first: Vec<&str> = c
            .rows
            .iter()
            .filter(|o| o.section == r.section && o.group == r.group)
            .filter(|o| rank_of(c, o, metric) == Some(1))
            .map(|o| display(&o.target))
            .collect();
        out.push(format!("{label} #{k}, {} first", first.join(" and ")));
    }
    out
}

/// The first word of a decision's own `Status` header.
pub fn status_word(record: &str) -> String {
    let line = record
        .lines()
        .find_map(|l| l.strip_prefix("- **Status:** "))
        .expect("the decision carries a Status header");
    line.trim_start_matches('*')
        .split(|ch: char| !ch.is_ascii_alphabetic())
        .next()
        .unwrap()
        .to_owned()
}

/// The prose before the table.
pub fn intro(status: &str) -> Vec<Vec<Seg>> {
    vec![
        vec![
            Seg::Strong("How it compares.".into()),
            t(
                " Seven mail servers for tests, in nine rows (MailSlurper three times: its official release, a build from source and Alkemio's patched image), measured by one method in one run, ",
            ),
            Seg::Code(RUN.into()),
            t(", collected on 2026-12-06 and published on "),
            link("the results page", PAGE, ""),
            t(
                ". Every figure in the table is derived from that run's committed files by the derivation that writes the page. What may be quoted from it is set by ",
            ),
            link("decision 0146", DECISION, ""),
            t(format!(" (status: {status}).")),
        ],
        vec![t(
            "What the columns measure: the cost of taking mail from 8 clients sending at once, as mail seen (accepted, then read back with its subject, text and HTML checked) per second of the server's own CPU time, and the server's peak memory meanwhile (peak is all the memory charged to it, cached files included; anon is the part that is the program's own data); its memory at rest after startup; the memory each 1,000 stored messages added, measured at N stored messages and ranked only against servers measured at the same N; the size of one installation; the time from launch to ready, and the CPU time that took; reading one message by its id (get) and searching, through each server's own interface, with 10,000 other messages stored and 8 clients at once; the time from the server's acknowledgement of a new message to the return of a caller already waiting for it, by the way each server offers to wait (native, the server's own wait call; a poll every 100 ms; or a stream with a 1000 ms backstop); and a suite of 100 tests run three times by 8 workers at once, with its wall time and how many of its 300 tests passed. A test that did not pass is counted by what went wrong: wrong mail (it read mail that was not its own, or the wrong content), timeout, interference (another test's mail or cleanup reached it) or harness (the test's fixture, its connection or its own reading of the server failed, so a pass could not be confirmed).",
        )],
        vec![t(
            "How to read it: a figure is the median of three repetitions, with three exceptions: the installed size is one measurement of the pinned files; the wait times are percentiles over the three repetitions' waits taken together; and the suite's pass and failure counts are sums over its three runs. A whole number prints as it is; any other figure is rounded once, to three decimals. `(#k)` is the server's rank among the servers that got every result of that measure right, and equal values share a rank. A server that did not is marked unranked, with its shortfall beside it; — means there is no figure, and the reason follows it. p50 is the median and p95 the value 95 in 100 stayed within. MiB is 1,048,576 bytes, µs a microsecond, ms a millisecond.",
        )],
    ]
}

/// The lines after the table.
pub fn outro(c: &Ctx) -> Vec<Vec<Seg>> {
    let l = load_summary(c.chunks);
    vec![
        vec![t(format!(
            "Where Swarmail is not first in this table: {}.",
            swarmail_losses(c).join("; ")
        ))],
        vec![
            t(format!(
                "Scope: Swarmail ran as built from main at the run's freeze; each other server ran as the release lock v5 pins (the file of exact release digests), except the two MailSlurper rows named as not official; each kept mail in its own storage (the unmatched storage profile); each ran under an enforced budget of 2 CPUs and 2 GiB of memory. All of it ran on one shared host on one day, and the host was busy: the 1-minute load before a measurement ran from {} to {} (median {}), other work could share the measured CPUs' cores, and the clock speed was not fixed. Read a close rank against the spread between repetitions on the page (",
                l.min,
                l.max,
                f3(l.median),
            )),
            link("limits", PAGE, LIMITS_AT),
            t(")."),
        ],
        vec![t(
            "On 2026-12-08 the operator ruled on both questions this line used to call open, and changed neither the suite nor the measurement: a test whose own reading failed still counts as a harness result, which leaves MailHog's suite time unranked (#439), and parallel tests and mail nobody in the run sent are checked as before (#438).",
        )],
        vec![
            t("Agents: the "),
            link("agent trial of 2026-11-09", AGENT_PAGE, ""),
            t(
                " did not separate the four mail servers it ran. An agent session's time measures the model, so nothing here ranks servers by it.",
            ),
        ],
        vec![
            t(
                "Each figure's spread from lowest to highest repetition, every other measure, and Swarmail's losses listed first are on ",
            ),
            link("the results page", PAGE, ""),
            t(" and in "),
            link("its appendix", CELLS_PAGE, ""),
            t(". To reproduce, run "),
            link("its one command", PAGE, REPRODUCE_AT),
            t(" into an empty directory, with the executables lock v5 pins."),
        ],
    ]
}

/// The column headings, each linking the page section its figures are from.
pub fn heads() -> Vec<Vec<Seg>> {
    vec![
        vec![t("Server")],
        vec![
            link("Cost at 8 sessions", PAGE, COST_AT),
            t(": mail seen per CPU-second, peak memory"),
        ],
        vec![
            link("Idle", PAGE, IDLE_AT),
            t(", "),
            link("per 1,000 kept", PAGE, RETAINED_AT),
            t(", "),
            link("installed", PAGE, FIXED_AT),
            t(", "),
            link("startup", PAGE, IDLE_AT),
        ],
        vec![
            link("Reads at 10,000 stored, 8 clients", PAGE, READS_AT),
            t(", µs"),
        ],
        vec![
            link("Wait for new mail", PAGE, WAIT_AT),
            t(", µs; "),
            link("test suite at 8 workers", PAGE, SUITE_AT),
        ],
    ]
}

/// The table body: every target, in the page's order.
pub fn body(c: &Ctx) -> Vec<(String, [Vec<String>; 4])> {
    targets(c.ev)
        .into_iter()
        .map(|tg| {
            let cols = cells(c, &tg);
            (tg, cols)
        })
        .collect()
}

// ---------------------------------------------------------------- Markdown

/// A repository path as a link from a page in directory `dir` (`""` for
/// the repository root, `"docs/"` for a page under `docs/`). Only the
/// destination changes with the page; the label and anchor never do.
pub fn rel(path: &str, dir: &str) -> String {
    match path.strip_prefix(dir) {
        Some(inside) => inside.to_owned(),
        None => format!("{}{path}", "../".repeat(dir.matches('/').count())),
    }
}

fn md(segs: &[Seg], dir: &str) -> String {
    segs.iter()
        .map(|seg| match seg {
            Seg::Text(x) => x.clone(),
            Seg::Code(x) => format!("`{x}`"),
            Seg::Strong(x) => format!("**{x}**"),
            Seg::Link(label, path, "") => format!("[{label}]({})", rel(path, dir)),
            Seg::Link(label, path, at) => format!("[{label}]({}#{at})", rel(path, dir)),
        })
        .collect()
}

/// The comparison table in Markdown, its heading links resolved from a page
/// in `dir`: the one table the README lead and the results page both carry.
pub fn table_md(c: &Ctx, dir: &str) -> String {
    let heads: Vec<String> = heads().iter().map(|h| md(h, dir)).collect();
    let mut o = format!("| {} |\n", heads.join(" | "));
    o.push_str(&format!("|{}\n", "---|".repeat(heads.len())));
    for (tg, cols) in body(c) {
        let name = if tg == SWARMAIL {
            format!("**{}**", display(&tg))
        } else {
            display(&tg).to_owned()
        };
        let cols: Vec<String> = cols.iter().map(|l| l.join("<br>")).collect();
        o.push_str(&format!("| {name} | {} |\n", cols.join(" | ")));
    }
    o
}

pub fn readme_block(c: &Ctx, status: &str) -> String {
    let mut o = format!("{BEGIN}\n\n");
    for p in intro(status) {
        o.push_str(&md(&p, ""));
        o.push_str("\n\n");
    }
    o.push_str(&table_md(c, ""));
    o.push('\n');
    for p in outro(c) {
        o.push_str(&md(&p, ""));
        o.push_str("\n\n");
    }
    o.push_str(END);
    o
}

// ---------------------------------------------------------------- results page

/// The public results page (#506), which carries the lead's table as a
/// third copy, beside the README and the landing page. Decision 0146 names
/// only those two pages; decision 0147 (accepted 2026-12-08) adds this one.
pub const RESULTS: &str = "docs/results.md";
pub const RESULTS_DIR: &str = "docs/";
pub const RESULTS_BEGIN: &str = "<!-- results-comparison:begin. Derived from docs/evals/v4-2026-12-06/ by tests/v4_publication.rs; a hand edit fails that test. -->";
pub const RESULTS_END: &str = "<!-- results-comparison:end -->";
/// The heading that opens the block: Swarmail's losses come first.
pub const LOSSES_HEAD: &str = "### Where Swarmail is not first";

/// The lead's sentence on the rulings of 2026-12-08, in the README's words.
pub fn rulings(c: &Ctx) -> String {
    md(&outro(c)[2], "")
}

/// The results page's comparison block: Swarmail's losses, then the lead's
/// table, its two explaining paragraphs, its scope and the README's
/// sentence on the operator's rulings, all from the lead's own segments.
pub fn results_block(c: &Ctx) -> String {
    let intro = intro("");
    let outro = outro(c);
    let mut o = format!("{RESULTS_BEGIN}\n\n{LOSSES_HEAD}\n\n");
    o.push_str(&format!(
        "Each figure of the table below on which Swarmail ranks lower than first, with the server ranked first there: {}.\n\n",
        swarmail_losses(c).join("; ")
    ));
    o.push_str("### The table\n\n");
    o.push_str(&table_md(c, RESULTS_DIR));
    o.push('\n');
    for p in [&intro[1], &intro[2]] {
        o.push_str(&md(p, RESULTS_DIR));
        o.push_str("\n\n");
    }
    o.push_str("### Scope and limits\n\n");
    o.push_str(&md(&outro[1], RESULTS_DIR));
    o.push_str("\n\n");
    o.push_str(&format!(
        "The README's lead records the operator's rulings on the two questions about the test suite in this sentence: \"{}\"\n\n",
        rulings(c)
    ));
    o.push_str(RESULTS_END);
    o
}

// ---------------------------------------------------------------- HTML

pub fn esc_html(x: &str) -> String {
    x.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

const CODE: &str = "<code style=\"font-family:var(--mono)\">";

/// A text run: backtick pairs become code elements.
fn html_text(x: &str) -> String {
    x.split('`')
        .enumerate()
        .map(|(i, part)| {
            if i % 2 == 1 {
                format!("{CODE}{}</code>", esc_html(part))
            } else {
                esc_html(part)
            }
        })
        .collect()
}

fn html(segs: &[Seg]) -> String {
    segs.iter()
        .map(|seg| match seg {
            Seg::Text(x) => html_text(x),
            Seg::Code(x) => format!("{CODE}{}</code>", esc_html(x)),
            Seg::Strong(x) => format!("<strong>{}</strong>", esc_html(x)),
            Seg::Link(label, path, at) => {
                let at = if at.is_empty() {
                    String::new()
                } else {
                    format!("#{at}")
                };
                format!(
                    "<a href=\"{SITE}{path}{at}\" style=\"color:var(--amber)\">{}</a>",
                    esc_html(label)
                )
            }
        })
        .collect()
}

pub fn landing_block(c: &Ctx, status: &str) -> String {
    let mut o = format!("{BEGIN}\n");
    for p in intro(status) {
        o.push_str(&format!("    <p class=\"sub\">{}</p>\n", html(&p)));
    }
    o.push_str("    <div class=\"tbl-wrap\">\n      <table>\n        <thead>\n          <tr>");
    for h in heads() {
        o.push_str(&format!("<th>{}</th>", html(&h)));
    }
    o.push_str("</tr>\n        </thead>\n        <tbody>\n");
    for (tg, cols) in body(c) {
        let class = if tg == SWARMAIL { " class=\"us\"" } else { "" };
        o.push_str(&format!(
            "          <tr><td{class}>{}</td>",
            esc_html(display(&tg))
        ));
        for lines in cols {
            let cell: Vec<String> = lines.iter().map(|l| html_text(l)).collect();
            o.push_str(&format!("<td{class}>{}</td>", cell.join("<br>")));
        }
        o.push_str("</tr>\n");
    }
    o.push_str("        </tbody>\n      </table>\n    </div>\n");
    for p in outro(c) {
        o.push_str(&format!(
            "    <p class=\"sub\" style=\"margin-top:16px; margin-bottom:0; font-size:13px\">{}</p>\n",
            html(&p)
        ));
    }
    o.push_str(&format!("    {END}"));
    o
}
