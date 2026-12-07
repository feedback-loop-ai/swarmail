//! The one derivation behind the publication of run
//! `collect-v4-20261206T173114Z-2242409` (#487, deliverable 3): rows,
//! eligibility, ranks and losses, read from the committed report files and
//! the frozen protocol alone. The pages are rendered from what this returns.

use serde_json::Value;
use std::collections::BTreeMap;

use crate::evidence::{DIR, root};

pub const RUN: &str = "collect-v4-20261206T173114Z-2242409";
pub const SWARMAIL: &str = "swarmail";

pub struct Ev {
    pub report: Value,
    pub api: Value,
    pub testexec: Value,
    pub manifest: Value,
    pub chunks: Value,
    pub footprint: Value,
    pub host: Value,
    pub protocol: Value,
    pub reproduce: String,
}

fn json(path: &std::path::Path) -> Value {
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

impl Ev {
    pub fn load() -> Ev {
        let d = root().join(DIR);
        Ev {
            report: json(&d.join("report.json")),
            api: json(&d.join("report-api.json")),
            testexec: json(&d.join("report-testexec.json")),
            manifest: json(&d.join("manifest.json")),
            chunks: json(&d.join("chunks.json")),
            footprint: json(&d.join("footprint.json")),
            host: json(&d.join("host.json")),
            protocol: json(&root().join("docs/evals/protocol.json")),
            reproduce: std::fs::read_to_string(d.join("reproduce.txt")).unwrap(),
        }
    }
}

pub fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
pub fn u(v: &Value) -> u64 {
    v.as_u64().unwrap_or(0)
}
pub fn arr(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or(&[])
}

// ---------------------------------------------------------------- numbers

/// Three decimal places, to nearest with ties to even on the exact binary
/// value, applied only here, at the final formatting step.
pub fn f3(x: f64) -> String {
    format!("{x:.3}")
}

/// A whole number prints as an integer; anything else by [`f3`].
pub fn num(x: f64) -> String {
    if x.fract() == 0.0 && x.abs() < 1e15 {
        format!("{}", x as i64)
    } else {
        f3(x)
    }
}

/// Nanoseconds as microseconds, and as milliseconds.
pub fn us(ns: f64) -> f64 {
    ns / 1_000.0
}
pub fn ms(ns: f64) -> f64 {
    ns / 1_000_000.0
}
pub fn mib(bytes: f64) -> f64 {
    bytes / 1_048_576.0
}

/// A median over observations with the minimum and maximum beside it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spread {
    pub med: f64,
    pub min: f64,
    pub max: f64,
    pub n: usize,
}

/// The median of an odd count is its middle value; of an even count, the
/// mean of its two central values.
pub fn spread(mut v: Vec<f64>) -> Option<Spread> {
    if v.is_empty() {
        return None;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = v.len();
    let med = if n % 2 == 1 {
        v[n / 2]
    } else {
        (v[n / 2 - 1] + v[n / 2]) / 2.0
    };
    Some(Spread {
        med,
        min: v[0],
        max: v[n - 1],
        n,
    })
}

/// A report's own `{median, min, max, n}`.
pub fn reported(v: &Value) -> Option<Spread> {
    Some(Spread {
        med: v["median"].as_f64()?,
        min: v["min"].as_f64()?,
        max: v["max"].as_f64()?,
        n: v["n"].as_u64()? as usize,
    })
}

pub fn scale(s: Option<Spread>, k: impl Fn(f64) -> f64) -> Option<Spread> {
    s.map(|s| Spread {
        med: k(s.med),
        min: k(s.min),
        max: k(s.max),
        n: s.n,
    })
}

/// `median [min, max]`, with `(n of N)` when fewer observations than
/// repetitions contributed.
pub fn show(s: Option<Spread>, of: usize) -> String {
    match s {
        None => "—".into(),
        Some(s) => {
            let mut t = format!("{} [{}, {}]", num(s.med), num(s.min), num(s.max));
            if s.n != of {
                t.push_str(&format!(" (n={} of {of})", s.n));
            }
            t
        }
    }
}

/// Nearest-rank quantile over a sorted sample.
pub fn nearest_rank(sorted: &[f64], q: f64) -> Option<f64> {
    if sorted.is_empty() {
        return None;
    }
    let rank = ((q / 100.0) * sorted.len() as f64).ceil().max(1.0) as usize;
    Some(sorted[rank.min(sorted.len()) - 1])
}

// ---------------------------------------------------------------- loads

#[derive(Clone, Debug)]
pub struct Chunk {
    pub exit: i64,
    pub wall_ms: i64,
    pub b1: String,
    pub b1v: f64,
}

pub fn chunk_map(ev: &Ev) -> BTreeMap<String, Chunk> {
    arr(&ev.chunks)
        .iter()
        .map(|c| {
            let before = s(&c["load_before"]).to_owned();
            let b1 = before.split_whitespace().next().unwrap().to_owned();
            (
                s(&c["coordinate"]).to_owned(),
                Chunk {
                    exit: c["exit"].as_i64().unwrap(),
                    wall_ms: c["wall_ms"].as_i64().unwrap(),
                    b1v: b1.parse().unwrap(),
                    b1,
                },
            )
        })
        .collect()
}

pub struct LoadSummary {
    pub n: usize,
    pub min: String,
    pub max: String,
    pub median: f64,
    pub at16: usize,
    pub at32: usize,
}

pub fn load_summary(chunks: &BTreeMap<String, Chunk>) -> LoadSummary {
    let mut v: Vec<&Chunk> = chunks.values().collect();
    v.sort_by(|a, b| a.b1v.partial_cmp(&b.b1v).unwrap());
    let sp = spread(v.iter().map(|c| c.b1v).collect()).unwrap();
    LoadSummary {
        n: v.len(),
        min: v[0].b1.clone(),
        max: v[v.len() - 1].b1.clone(),
        median: sp.med,
        at16: v.iter().filter(|c| c.b1v >= 16.0).count(),
        at32: v.iter().filter(|c| c.b1v >= 32.0).count(),
    }
}

// ---------------------------------------------------------------- rows

/// One figure of a row. `higher` is `Some(true)` when more is better,
/// `Some(false)` when less is, and `None` for a descriptive figure that is
/// never ranked.
#[derive(Clone, Debug)]
pub struct Fig {
    pub metric: &'static str,
    pub value: Option<f64>,
    pub text: String,
    pub higher: Option<bool>,
}

pub fn fig(metric: &'static str, s: Option<Spread>, of: usize, higher: Option<bool>) -> Fig {
    Fig {
        metric,
        value: s.map(|s| s.med),
        text: show(s, of),
        higher,
    }
}

pub fn single(metric: &'static str, v: Option<f64>, higher: Option<bool>) -> Fig {
    Fig {
        metric,
        value: v,
        text: v.map(num).unwrap_or_else(|| "—".into()),
        higher,
    }
}

/// A row: one target at one coordinate of one section.
#[derive(Clone, Debug)]
pub struct Row {
    pub section: &'static str,
    /// The coordinate without the target: the comparison group.
    pub group: String,
    pub target: String,
    /// At equal results, by the section's rule: the only rows ranked.
    pub eligible: bool,
    /// The shortfalls, named; empty when eligible.
    pub why: String,
    /// Descriptive columns.
    pub info: Vec<String>,
    pub figs: Vec<Fig>,
    /// The repetitions and the 1-minute load before each one's chunk.
    pub load: String,
}

/// Rank within a group and metric: one more than the eligible rows strictly
/// better on the unrounded value. Equal values share a rank, so a shared
/// optimum is first. An ineligible row, or one without a value, has none,
/// and is never counted against another.
pub fn rank(rows: &[Row], row: &Row, metric: &str) -> Option<usize> {
    let f = row.figs.iter().find(|f| f.metric == metric)?;
    let higher = f.higher?;
    let v = f.value.filter(|_| row.eligible)?;
    let better = rows
        .iter()
        .filter(|o| o.section == row.section && o.group == row.group && o.eligible)
        .filter_map(|o| o.figs.iter().find(|f| f.metric == metric)?.value)
        .filter(|&x| if higher { x > v } else { x < v })
        .count();
    Some(1 + better)
}

/// Every rank of every row, keyed by (section, group, target, metric).
pub type Ranks = BTreeMap<(String, String, String, String), usize>;

pub fn ranks(rows: &[Row]) -> Ranks {
    let mut by_group: BTreeMap<(&str, &str), Vec<&Row>> = BTreeMap::new();
    for r in rows {
        by_group.entry((r.section, &r.group)).or_default().push(r);
    }
    let mut out = Ranks::new();
    for group in by_group.values() {
        let owned: Vec<Row> = group.iter().map(|r| (*r).clone()).collect();
        for r in &owned {
            for f in &r.figs {
                if let Some(k) = rank(&owned, r, f.metric) {
                    out.insert(
                        (
                            r.section.into(),
                            r.group.clone(),
                            r.target.clone(),
                            f.metric.into(),
                        ),
                        k,
                    );
                }
            }
        }
    }
    out
}

/// A ranked figure on which Swarmail is not first.
#[derive(Clone, Debug, PartialEq)]
pub struct Loss {
    pub section: &'static str,
    pub group: String,
    pub metric: &'static str,
    pub rank: usize,
    pub of: usize,
    pub swarmail: String,
    pub first: String,
    pub first_targets: Vec<String>,
}

pub fn losses(rows: &[Row], ranks: &Ranks) -> Vec<Loss> {
    let mut out = Vec::new();
    for r in rows.iter().filter(|r| r.target == SWARMAIL) {
        for f in &r.figs {
            let key = (
                r.section.to_owned(),
                r.group.clone(),
                r.target.clone(),
                f.metric.to_owned(),
            );
            let Some(&k) = ranks.get(&key) else { continue };
            if k == 1 {
                continue;
            }
            let peers: Vec<&Row> = rows
                .iter()
                .filter(|o| o.section == r.section && o.group == r.group)
                .collect();
            let firsts: Vec<&Row> = peers
                .iter()
                .copied()
                .filter(|o| {
                    ranks.get(&(
                        o.section.into(),
                        o.group.clone(),
                        o.target.clone(),
                        f.metric.into(),
                    )) == Some(&1)
                })
                .collect();
            let of = peers
                .iter()
                .filter(|o| {
                    ranks.contains_key(&(
                        o.section.into(),
                        o.group.clone(),
                        o.target.clone(),
                        f.metric.into(),
                    ))
                })
                .count();
            let first_fig = firsts[0]
                .figs
                .iter()
                .find(|g| g.metric == f.metric)
                .unwrap();
            out.push(Loss {
                section: r.section,
                group: r.group.clone(),
                metric: f.metric,
                rank: k,
                of,
                swarmail: f.text.clone(),
                first: first_fig.text.clone(),
                first_targets: firsts.iter().map(|o| o.target.clone()).collect(),
            });
        }
    }
    out
}

/// Swarmail's rows that are not at equal results.
pub fn short_rows(rows: &[Row]) -> Vec<&Row> {
    rows.iter()
        .filter(|r| r.target == SWARMAIL && !r.eligible)
        .collect()
}
