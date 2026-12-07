//! Markdown for the two pages: shared helpers.

use crate::derive::*;
use std::fmt::Write;

pub const PAGE: &str = "docs/evals/v4-2026-12-06.md";
pub const CELLS: &str = "docs/evals/v4-2026-12-06-cells.md";

pub fn esc(s: &str) -> String {
    s.replace('|', "\\|")
}

pub fn table(out: &mut String, heads: &[String], rows: &[Vec<String>]) {
    writeln!(
        out,
        "| {} |",
        heads.iter().map(|h| esc(h)).collect::<Vec<_>>().join(" | ")
    )
    .unwrap();
    writeln!(out, "|{}", "---|".repeat(heads.len())).unwrap();
    for r in rows {
        assert_eq!(r.len(), heads.len(), "{heads:?} {r:?}");
        writeln!(
            out,
            "| {} |",
            r.iter().map(|c| esc(c)).collect::<Vec<_>>().join(" | ")
        )
        .unwrap();
    }
    out.push('\n');
}

pub fn head(metric: &str) -> String {
    let (name, dir) = match metric {
        "visible_per_cpu_second" => ("Visible mail per target CPU-second", "higher"),
        "cpu_ms_per_1k_visible" => ("Target CPU-ms per 1,000 visible", "lower"),
        "peak_memory_mib" => ("Peak memory.current MiB", "lower"),
        "peak_anon_mib" => ("Peak anon MiB", "lower"),
        "idle_memory_mib" => ("idle_ready memory.current MiB", "lower"),
        "idle_anon_mib" => ("idle_ready anon MiB", "lower"),
        "idle_scratch_bytes" => ("idle_ready disk bytes", "lower"),
        "ready_ms" => ("Ready ms", "lower"),
        "cpu_ms_to_ready" => ("Target CPU-ms to ready", "lower"),
        "download_bytes" => ("Download bytes", "lower"),
        "installed_bytes" => ("Installed bytes", "lower"),
        "mib_per_1k_retained_current" => ("memory.current MiB per 1,000 retained", "lower"),
        "mib_per_1k_retained_anon" => ("anon MiB per 1,000 retained", "lower"),
        "mib_per_1k_retained_disk" => ("Disk MiB per 1,000 retained", "lower"),
        "p50_us" => ("p50 µs", "lower"),
        "p95_us" => ("p95 µs", "lower"),
        "p99_us" => ("p99 µs", "lower"),
        "exact_per_second" => ("Exact operations per second", "higher"),
        "cpu_us_per_started" => ("Target CPU-µs per started operation", "lower"),
        "ack_to_return_p50_us" => ("Future ack_to_return p50 µs", "lower"),
        "ack_to_return_p95_us" => ("Future ack_to_return p95 µs", "lower"),
        "ack_to_return_p99_us" => ("Future ack_to_return p99 µs", "lower"),
        "present_p50_us" => ("Present p50 µs", "lower"),
        "present_p95_us" => ("Present p95 µs", "lower"),
        "present_p99_us" => ("Present p99 µs", "lower"),
        "future_p50_us" => ("Future latency p50 µs", "lower"),
        "future_p95_us" => ("Future latency p95 µs", "lower"),
        "future_p99_us" => ("Future latency p99 µs", "lower"),
        "target_cpu_ms" => ("Target CPU-ms per repetition", "lower"),
        "suite_wall_ms" => ("Suite wall ms", "lower"),
        "trial_wall_p50_ms" => ("Per-test wall p50 ms", "lower"),
        "trial_wall_p95_ms" => ("Per-test wall p95 ms", "lower"),
        "wait_p50_ms" => ("Wait call → return p50 ms", "lower"),
        "wait_p95_ms" => ("Wait call → return p95 ms", "lower"),
        "ack_to_return_p50_ms" => ("ack_to_return p50 ms", "lower"),
        "ack_to_return_p95_ms" => ("ack_to_return p95 ms", "lower"),
        "client_cpu_ms" => ("Client CPU-ms", "lower"),
        other => panic!("no heading for {other}"),
    };
    format!("{name} ({dir} first)")
}

/// A figure with its rank, when it has one.
pub fn ranked(row: &Row, f: &Fig, ranks: &Ranks) -> String {
    match ranks.get(&(
        row.section.into(),
        row.group.clone(),
        row.target.clone(),
        f.metric.into(),
    )) {
        Some(k) => format!("{} (#{k})", f.text),
        None => f.text.clone(),
    }
}

/// The status of a row: at equal results, or its shortfalls named.
pub fn status(row: &Row) -> String {
    if row.eligible {
        "at equal results".into()
    } else if row.figs.iter().all(|f| f.value.is_none()) && row.info.iter().all(|i| i == "—") {
        row.why.clone()
    } else {
        format!("not at equal results, unranked: {}", row.why)
    }
}

/// One section table: the target, the chosen descriptive and ranked
/// columns, the status and the per-repetition load.
pub fn rows_table(
    out: &mut String,
    rows: &[&Row],
    ranks: &Ranks,
    info: &[(usize, &str)],
    figs: &[usize],
    first: Option<&str>,
) {
    let mut heads: Vec<String> = Vec::new();
    if let Some(f) = first {
        heads.push(f.into());
    }
    heads.push("Target".into());
    heads.extend(info.iter().map(|(_, h)| h.to_string()));
    if let Some(r) = rows.first() {
        heads.extend(figs.iter().map(|&i| head(r.figs[i].metric)));
    }
    heads.push("Status".into());
    heads.push("1-min load before each repetition".into());
    let body: Vec<Vec<String>> = rows
        .iter()
        .map(|r| {
            let mut v = Vec::new();
            if first.is_some() {
                v.push(r.group.clone());
            }
            v.push(format!("`{}`", r.target));
            v.extend(
                info.iter()
                    .map(|(i, _)| r.info.get(*i).cloned().unwrap_or_else(|| "—".into())),
            );
            v.extend(figs.iter().map(|&i| ranked(r, &r.figs[i], ranks)));
            v.push(status(r));
            v.push(r.load.clone());
            v
        })
        .collect();
    table(out, &heads, &body);
}

pub fn group<'a>(rows: &'a [Row], section: &str, group: &str) -> Vec<&'a Row> {
    rows.iter()
        .filter(|r| r.section == section && r.group == group)
        .collect()
}

pub fn find_row<'a>(rows: &'a [Row], section: &str, group: &str, target: &str) -> Option<&'a Row> {
    rows.iter()
        .find(|r| r.section == section && r.group == group && r.target == target)
}

/// The figures and their headings a section table shows.
pub fn all(n: usize) -> Vec<usize> {
    (0..n).collect()
}

pub fn thousands(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}
