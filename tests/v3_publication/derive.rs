//! The one derivation behind the publication of run
//! `collect-20261206T233031Z-1907890` (#491, deliverable 3): send cells,
//! their exactness and shortfalls, the per-profile groups, ranks and
//! losses, the pooled waits, the launches and the blocked target, read
//! from the committed report and manifest and the frozen protocol v3. The
//! pages are rendered from what this returns.

use serde_json::Value;
use std::collections::BTreeMap;

pub use crate::numbers::*;

use crate::evidence::{DIR, PROTOCOL_V3, json, root};

pub const RUN: &str = "collect-20261206T233031Z-1907890";
pub const SWARMAIL: &str = "swarmail";

pub struct Ev {
    pub report: Value,
    pub manifest: Value,
    pub protocol: Value,
    pub reproduce: String,
}

impl Ev {
    pub fn load() -> Ev {
        Ev {
            report: json("report.json"),
            manifest: json("manifest.json"),
            protocol: serde_json::from_slice(&std::fs::read(root().join(PROTOCOL_V3)).unwrap())
                .unwrap(),
            reproduce: std::fs::read_to_string(root().join(DIR).join("reproduce.txt")).unwrap(),
        }
    }

    /// The protocol's targets, in its order.
    pub fn targets(&self) -> Vec<String> {
        arr(&self.protocol["targets"])
            .iter()
            .map(|t| s(t).to_owned())
            .collect()
    }

    /// The targets the protocol publishes as not starting.
    pub fn blocked_targets(&self) -> Vec<String> {
        arr(&self.protocol["does_not_start"])
            .iter()
            .map(|d| s(&d["target"]).to_owned())
            .collect()
    }

    /// The targets launched and measured, in the protocol's order.
    pub fn measured(&self) -> Vec<String> {
        let blocked = self.blocked_targets();
        self.targets()
            .into_iter()
            .filter(|t| !blocked.contains(t))
            .collect()
    }

    /// The send profiles (throughput and stress), in the protocol's order.
    pub fn profiles(&self) -> Vec<&Value> {
        arr(&self.protocol["throughput"]).iter().collect()
    }

    pub fn profile_names(&self) -> Vec<String> {
        self.profiles()
            .iter()
            .map(|p| s(&p["name"]).to_owned())
            .collect()
    }

    pub fn wait_profile(&self) -> &Value {
        &arr(&self.protocol["waits"])[0]
    }

    pub fn repetitions(&self) -> usize {
        u(&self.profiles()[0]["repetitions"]) as usize
    }

    pub fn label(&self, target: &str) -> &Value {
        arr(&self.report["labels"])
            .iter()
            .find(|l| s(&l["target"]) == target)
            .unwrap()
    }

    pub fn product(&self, target: &str) -> &Value {
        arr(&self.protocol["products"])
            .iter()
            .find(|l| s(&l["target"]) == target)
            .unwrap()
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

/// Nanoseconds as seconds.
pub fn secs(ns: f64) -> f64 {
    ns / 1_000_000_000.0
}

/// A distribution as the report gives it: sample and censored counts and
/// its nearest-rank p50, p95 and p99 in nanoseconds (absent when no sample
/// succeeded).
#[derive(Clone, Debug, PartialEq)]
pub struct Dist {
    pub samples: u64,
    pub censored: u64,
    pub q: [Option<f64>; 3],
}

pub const QUANTILES: [u64; 3] = [50, 95, 99];

pub fn dist(v: &Value) -> Dist {
    let mut q = [None; 3];
    for pair in arr(&v["values"]) {
        let at = QUANTILES
            .iter()
            .position(|&k| k == u(&pair[0]))
            .expect("a frozen quantile");
        q[at] = pair[1].as_f64();
    }
    Dist {
        samples: u(&v["samples"]),
        censored: u(&v["censored"]),
        q,
    }
}

impl Dist {
    /// `p50 / p95 / p99` in milliseconds.
    pub fn ms_text(&self) -> String {
        self.q
            .iter()
            .map(|x| x.map(|x| num(ms(x))).unwrap_or_else(|| "—".into()))
            .collect::<Vec<_>>()
            .join(" / ")
    }
}

// ---------------------------------------------------------------- send cells

/// One send cell: a target at one repetition of one throughput or stress
/// profile, with every count and figure the report gives it.
#[derive(Clone, Debug)]
pub struct Cell {
    pub target: String,
    pub profile: String,
    pub rep: u64,
    pub requested: u64,
    pub unstarted: u64,
    pub sessions: u64,
    pub admitted: u64,
    pub refused: u64,
    pub attempted: u64,
    pub accepted: u64,
    pub rejected: u64,
    pub failed_before_terminator: u64,
    pub ambiguous: u64,
    pub visible_unique: u64,
    pub duplicates: u64,
    pub missing: u64,
    pub unexpected: u64,
    pub fidelity: u64,
    pub send_window_ns: u64,
    pub verified_window_ns: u64,
    /// The report's own `exact`.
    pub exact: bool,
    pub accepted_per_second: Option<f64>,
    pub verified_per_second: Option<f64>,
    pub scheduling: Dist,
    pub send: Dist,
}

pub fn cell(v: &Value) -> Cell {
    let r = &v["reconciliation"];
    Cell {
        target: s(&v["target"]).into(),
        profile: s(&v["profile"]).into(),
        rep: u(&v["repetition"]),
        requested: u(&v["requested"]),
        unstarted: u(&v["unstarted"]),
        sessions: u(&v["sessions"]),
        admitted: u(&v["admitted"]),
        refused: u(&v["refused"]),
        attempted: u(&r["attempted"]),
        accepted: u(&r["accepted"]),
        rejected: u(&r["rejected"]),
        failed_before_terminator: u(&r["failed_before_terminator"]),
        ambiguous: u(&r["ambiguous"]),
        visible_unique: u(&r["visible_unique"]),
        duplicates: u(&r["duplicates"]),
        missing: u(&r["missing_accepted"]),
        unexpected: u(&r["unexpected_visible"]),
        fidelity: u(&r["fidelity_mismatches"]),
        send_window_ns: u(&r["send_window_ns"]),
        verified_window_ns: u(&r["verified_window_ns"]),
        exact: v["exact"] == true,
        accepted_per_second: v["accepted_per_second"].as_f64(),
        verified_per_second: v["verified_per_second"].as_f64(),
        scheduling: dist(&v["scheduling_delay"]),
        send: dist(&v["send_latency"]),
    }
}

pub fn cells(ev: &Ev) -> Vec<Cell> {
    arr(&ev.report["throughput"]).iter().map(cell).collect()
}

impl Cell {
    pub fn coord(&self) -> String {
        format!("{} · {} · r{}", self.target, self.profile, self.rep)
    }

    /// Protocol v3's exactness, from the counts alone: every requested send
    /// attempted and accepted, every accepted id visible exactly once, no
    /// visible id the run did not send, and no fidelity mismatch.
    pub fn counted_exact(&self) -> bool {
        self.unstarted == 0
            && self.attempted == self.requested
            && self.accepted == self.attempted
            && self.visible_unique == self.accepted
            && self.missing == 0
            && self.duplicates == 0
            && self.unexpected == 0
            && self.fidelity == 0
    }

    /// The counts balance: requested = attempted + unstarted; attempted =
    /// accepted + rejected + failed before the terminator + ambiguous;
    /// refused = rejected + failed before the terminator; admitted =
    /// accepted; accepted = visible + missing.
    pub fn balance(&self) -> Result<(), String> {
        let c = self.coord();
        if self.requested != self.attempted + self.unstarted {
            return Err(format!("{c}: requested ≠ attempted + unstarted"));
        }
        if self.attempted
            != self.accepted + self.rejected + self.failed_before_terminator + self.ambiguous
        {
            return Err(format!("{c}: attempted ≠ the sum of its dispositions"));
        }
        if self.refused != self.rejected + self.failed_before_terminator {
            return Err(format!(
                "{c}: refused ≠ rejected + failed before terminator"
            ));
        }
        if self.admitted != self.accepted {
            return Err(format!("{c}: admitted ≠ accepted"));
        }
        if self.accepted != self.visible_unique + self.missing {
            return Err(format!("{c}: accepted ≠ visible + missing"));
        }
        if self.exact != self.counted_exact() {
            return Err(format!("{c}: the report's exact flag is not the counts'"));
        }
        Ok(())
    }

    /// Every shortfall, named by the report's reconciliation field.
    pub fn shortfalls(&self) -> Vec<String> {
        let mut out = Vec::new();
        if self.unstarted > 0 {
            out.push(format!("unstarted {}", self.unstarted));
        }
        if self.refused > 0 {
            let mut parts = Vec::new();
            if self.rejected > 0 {
                parts.push(format!("rejected {}", self.rejected));
            }
            if self.failed_before_terminator > 0 {
                parts.push(format!(
                    "failed before terminator {}",
                    self.failed_before_terminator
                ));
            }
            out.push(format!("refused {} ({})", self.refused, parts.join(", ")));
        }
        for (name, n) in [
            ("ambiguous", self.ambiguous),
            ("missing", self.missing),
            ("duplicates", self.duplicates),
            ("unexpected visible", self.unexpected),
            ("fidelity", self.fidelity),
        ] {
            if n > 0 {
                out.push(format!("{name} {n}"));
            }
        }
        out
    }

    pub fn status(&self) -> String {
        if self.exact {
            "exact".into()
        } else {
            format!("not exact: {}", self.shortfalls().join("; "))
        }
    }
}

// ---------------------------------------------------------------- groups

pub const METRICS: [&str; 2] = ["accepted", "verified"];

pub fn metric_name(metric: &str) -> &'static str {
    match metric {
        "accepted" => "Accepted per second",
        "verified" => "Verified per second",
        other => panic!("{other}"),
    }
}

/// The shortfall fields, in the order the pages name them.
pub const SHORT_FIELDS: [&str; 7] = [
    "unstarted",
    "refused",
    "ambiguous",
    "missing",
    "duplicates",
    "unexpected visible",
    "fidelity",
];

impl Cell {
    pub fn field(&self, name: &str) -> u64 {
        match name {
            "unstarted" => self.unstarted,
            "refused" => self.refused,
            "ambiguous" => self.ambiguous,
            "missing" => self.missing,
            "duplicates" => self.duplicates,
            "unexpected visible" => self.unexpected,
            "fidelity" => self.fidelity,
            other => panic!("{other}"),
        }
    }
}

/// One target's six repetitions of one profile.
#[derive(Clone, Debug)]
pub struct Group {
    pub profile: String,
    pub target: String,
    pub cells: Vec<Cell>,
    pub exact: usize,
    pub accepted: Option<Spread>,
    pub verified: Option<Spread>,
}

impl Group {
    pub fn spread(&self, metric: &str) -> Option<Spread> {
        match metric {
            "accepted" => self.accepted,
            "verified" => self.verified,
            other => panic!("{other}"),
        }
    }

    /// Ranked only with every repetition exact and every repetition's
    /// figure defined.
    pub fn eligible(&self, metric: &str, reps: usize) -> bool {
        self.cells.len() == reps
            && self.exact == reps
            && self.spread(metric).is_some_and(|s| s.n == reps)
    }

    /// The shortfalls, summed over the repetitions, by field.
    pub fn shortfalls(&self) -> String {
        SHORT_FIELDS
            .iter()
            .map(|k| (k, self.cells.iter().map(|c| c.field(k)).sum::<u64>()))
            .filter(|(_, n)| *n > 0)
            .map(|(k, n)| format!("{k} {n}"))
            .collect::<Vec<_>>()
            .join("; ")
    }

    pub fn requested(&self) -> u64 {
        self.cells.iter().map(|c| c.requested).sum()
    }
    pub fn admitted(&self) -> u64 {
        self.cells.iter().map(|c| c.admitted).sum()
    }
}

pub fn groups(ev: &Ev, cells: &[Cell]) -> Vec<Group> {
    let mut out = Vec::new();
    for p in ev.profile_names() {
        for t in ev.measured() {
            let mut mine: Vec<Cell> = cells
                .iter()
                .filter(|c| c.profile == p && c.target == t)
                .cloned()
                .collect();
            mine.sort_by_key(|c| c.rep);
            let acc = mine.iter().filter_map(|c| c.accepted_per_second).collect();
            let ver = mine.iter().filter_map(|c| c.verified_per_second).collect();
            out.push(Group {
                exact: mine.iter().filter(|c| c.exact).count(),
                accepted: spread(acc),
                verified: spread(ver),
                profile: p.clone(),
                target: t,
                cells: mine,
            });
        }
    }
    out
}

/// Every rank, keyed by (profile, target, metric).
pub type Ranks = BTreeMap<(String, String, String), usize>;

/// Within one profile and metric, a rank is one more than the number of
/// eligible groups with a strictly greater unrounded median; equal medians
/// share a rank. A group that is not eligible has none and is never
/// counted against another.
pub fn ranks(groups: &[Group], reps: usize) -> Ranks {
    let mut out = Ranks::new();
    for g in groups {
        for m in METRICS {
            if !g.eligible(m, reps) {
                continue;
            }
            let v = g.spread(m).unwrap().med;
            let better = groups
                .iter()
                .filter(|o| o.profile == g.profile && o.eligible(m, reps))
                .filter(|o| o.spread(m).unwrap().med > v)
                .count();
            out.insert((g.profile.clone(), g.target.clone(), m.into()), 1 + better);
        }
    }
    out
}

/// Every rank belongs to an eligible group and is the rule's, and every
/// eligible group has one: the check a page's ranks must pass.
pub fn check_ranks(groups: &[Group], given: &Ranks, reps: usize) -> Result<(), String> {
    let want = ranks(groups, reps);
    for (k, v) in given {
        let g = groups
            .iter()
            .find(|g| g.profile == k.0 && g.target == k.1)
            .ok_or_else(|| format!("{k:?}: no such group"))?;
        if !g.eligible(&k.2, reps) {
            return Err(format!("{k:?}: a rank on a group that is not exact"));
        }
        if want.get(k) != Some(v) {
            return Err(format!("{k:?}: not the rule's rank"));
        }
    }
    if want.len() != given.len() {
        return Err("an eligible group without its rank".into());
    }
    Ok(())
}

pub fn group_text(g: &Group, metric: &str, reps: usize) -> String {
    show(g.spread(metric), reps)
}

/// A ranked figure on which Swarmail is not first.
#[derive(Clone, Debug, PartialEq)]
pub struct Loss {
    pub profile: String,
    pub metric: &'static str,
    pub rank: usize,
    pub of: usize,
    pub swarmail: String,
    pub first: String,
    pub first_targets: Vec<String>,
}

pub fn losses(groups: &[Group], ranks: &Ranks, reps: usize) -> Vec<Loss> {
    let key = |g: &Group, m: &str| (g.profile.clone(), g.target.clone(), m.to_owned());
    let mut out = Vec::new();
    for g in groups.iter().filter(|g| g.target == SWARMAIL) {
        for m in METRICS {
            let Some(&k) = ranks.get(&key(g, m)) else {
                continue;
            };
            if k == 1 {
                continue;
            }
            let ranked: Vec<&Group> = groups
                .iter()
                .filter(|o| o.profile == g.profile && ranks.contains_key(&key(o, m)))
                .collect();
            let firsts: Vec<&Group> = ranked
                .iter()
                .copied()
                .filter(|o| ranks[&key(o, m)] == 1)
                .collect();
            out.push(Loss {
                profile: g.profile.clone(),
                metric: m,
                rank: k,
                of: ranked.len(),
                swarmail: group_text(g, m, reps),
                first: group_text(firsts[0], m, reps),
                first_targets: firsts.iter().map(|o| o.target.clone()).collect(),
            });
        }
    }
    out
}

// ---------------------------------------------------------------- waits

pub const KINDS: [&str; 3] = ["present", "future", "empty"];

/// The outcome a wait of each kind is meant to end in.
pub fn expected(kind: &str) -> &'static str {
    match kind {
        "present" | "future" => "observed",
        "empty" => "timeout",
        other => panic!("{other}"),
    }
}

/// One target's wait aggregate: the report gives one per target, pooled
/// over all repetitions.
#[derive(Clone, Debug)]
pub struct Wait {
    pub target: String,
    pub profile: String,
    pub repetitions: u64,
    pub present: Dist,
    pub future: Dist,
    pub offset: Dist,
    pub outcomes: BTreeMap<String, BTreeMap<String, u64>>,
    pub requests: u64,
    /// The manifest's planned rows of each kind, summed over repetitions.
    pub planned: BTreeMap<String, u64>,
}

pub fn waits(ev: &Ev) -> Vec<Wait> {
    arr(&ev.report["waits"])
        .iter()
        .map(|w| {
            let target = s(&w["target"]).to_owned();
            let outcomes = KINDS
                .iter()
                .map(|k| {
                    let m = w["outcomes"][*k]
                        .as_object()
                        .map(|o| o.iter().map(|(a, b)| (a.clone(), u(b))).collect())
                        .unwrap_or_default();
                    (k.to_string(), m)
                })
                .collect();
            let planned = KINDS
                .iter()
                .map(|k| {
                    let n = arr(&ev.manifest["planned"])
                        .iter()
                        .filter(|p| s(&p["target"]) == target && s(&p["phase"]) == *k)
                        .map(|p| u(&p["rows"]))
                        .sum();
                    (k.to_string(), n)
                })
                .collect();
            Wait {
                profile: s(&w["profile"]).into(),
                repetitions: u(&w["repetitions"]),
                present: dist(&w["present_latency"]),
                future: dist(&w["future_latency"]),
                offset: dist(&w["future_offset_from_ack"]),
                outcomes,
                requests: u(&w["requests"]),
                planned,
                target,
            }
        })
        .collect()
}

impl Wait {
    /// `error 6, observed 594 of 600`, in the report's outcome names.
    pub fn outcome_text(&self, kind: &str) -> String {
        let parts: Vec<String> = self.outcomes[kind]
            .iter()
            .map(|(o, n)| format!("{o} {n}"))
            .collect();
        format!("{} of {}", parts.join(", "), self.planned[kind])
    }

    pub fn short(&self, kind: &str) -> u64 {
        self.planned[kind]
            - self.outcomes[kind]
                .get(expected(kind))
                .copied()
                .unwrap_or(0)
    }

    /// Every outcome other than the expected one, by kind, against the
    /// planned count.
    pub fn shortfalls(&self) -> Vec<String> {
        let mut out = Vec::new();
        for k in KINDS {
            if self.short(k) == 0 {
                continue;
            }
            let other: Vec<String> = self.outcomes[k]
                .iter()
                .filter(|(o, _)| o.as_str() != expected(k))
                .map(|(o, n)| format!("{o} {n}"))
                .collect();
            out.push(format!("{k} {} of {}", other.join(", "), self.planned[k]));
        }
        out
    }

    pub fn status(&self) -> String {
        let sf = self.shortfalls();
        if sf.is_empty() {
            "every outcome as expected".into()
        } else {
            sf.join("; ")
        }
    }
}

// ---------------------------------------------------------------- launches

#[derive(Clone, Debug)]
pub struct Launch {
    pub ordinal: usize,
    pub target: String,
    pub executable_sha256: String,
    pub ready_ns: u64,
    pub members: usize,
    pub forced_kill: bool,
    pub reaped: bool,
    pub group_gone: bool,
    pub listeners: Vec<(String, bool)>,
    pub listeners_closed: bool,
    pub scratch_removed: bool,
}

pub fn launches(ev: &Ev) -> Vec<Launch> {
    let l = arr(&ev.report["launches"]);
    let c = arr(&ev.report["cleanups"]);
    assert_eq!(l.len(), c.len(), "one cleanup receipt per launch");
    l.iter()
        .zip(c)
        .enumerate()
        .map(|(i, (l, c))| {
            assert_eq!(l["target"], c["target"], "launch {i} and its cleanup");
            Launch {
                ordinal: i,
                target: s(&l["target"]).into(),
                executable_sha256: s(&l["executable_sha256"]).into(),
                ready_ns: u(&l["ready_ns"]),
                members: arr(&l["members"]).len(),
                forced_kill: c["forced_kill"] == true,
                reaped: c["reaped"] == true,
                group_gone: c["group_gone"] == true,
                listeners: arr(&c["listeners"])
                    .iter()
                    .map(|x| (s(&x["role"]).to_owned(), x["closed"] == true))
                    .collect(),
                listeners_closed: c["listeners_closed"] == true,
                scratch_removed: c["scratch_removed"] == true,
            }
        })
        .collect()
}

impl Launch {
    /// Cleanup proved: reaped, its group gone, every listener closed, its
    /// scratch removed, and no forced kill.
    pub fn proved(&self) -> bool {
        !self.forced_kill
            && self.reaped
            && self.group_gone
            && self.listeners_closed
            && self.listeners.iter().all(|(_, c)| *c)
            && self.scratch_removed
    }
}

/// Launches per target block: each target's launches of one repetition
/// run as one block.
pub fn block_len(ev: &Ev) -> usize {
    arr(&ev.report["launches"]).len() / (ev.repetitions() * ev.measured().len())
}

/// The repetition and rotation position the frozen order gives a launch
/// ordinal, when the launch's target is the one that order puts there (the
/// blocked target is skipped, since it never launches).
pub fn rotation_of(ev: &Ev, ordinal: usize, target: &str) -> Option<(usize, usize)> {
    let per_rep = block_len(ev) * ev.measured().len();
    let rep = ordinal / per_rep;
    let pos = (ordinal % per_rep) / block_len(ev);
    let blocked = ev.blocked_targets();
    let order: Vec<&str> = arr(&ev.protocol["statistics"]["orders"][rep])
        .iter()
        .map(s)
        .filter(|t| !blocked.iter().any(|b| b == t))
        .collect();
    (order.get(pos) == Some(&target)).then_some((rep, pos))
}

// ---------------------------------------------------------------- blocked

#[derive(Clone, Debug)]
pub struct Blocked {
    pub target: String,
    pub result: String,
    pub profile: String,
    pub repetitions: u64,
    pub requested: u64,
    pub outcome: String,
}

pub fn blocked(ev: &Ev) -> Vec<Blocked> {
    let mut out = Vec::new();
    for b in arr(&ev.report["blocked"]) {
        for c in arr(&b["cells"]) {
            out.push(Blocked {
                target: s(&b["target"]).into(),
                result: s(&b["result"]).into(),
                profile: s(&c["profile"]).into(),
                repetitions: u(&c["repetitions"]),
                requested: u(&c["requested"]),
                outcome: s(&c["outcome"]).into(),
            });
        }
    }
    out
}

// ---------------------------------------------------------------- all

/// Everything the pages are rendered from.
pub struct Derived {
    pub ev: Ev,
    pub cells: Vec<Cell>,
    pub groups: Vec<Group>,
    pub ranks: Ranks,
    pub waits: Vec<Wait>,
    pub launches: Vec<Launch>,
    pub blocked: Vec<Blocked>,
}

pub fn derive(ev: Ev) -> Derived {
    let cells = cells(&ev);
    let groups = groups(&ev, &cells);
    let ranks = ranks(&groups, ev.repetitions());
    Derived {
        waits: waits(&ev),
        launches: launches(&ev),
        blocked: blocked(&ev),
        cells,
        groups,
        ranks,
        ev,
    }
}

impl Derived {
    pub fn reps(&self) -> usize {
        self.ev.repetitions()
    }
    pub fn losses(&self) -> Vec<Loss> {
        losses(&self.groups, &self.ranks, self.reps())
    }
    pub fn group(&self, profile: &str, target: &str) -> &Group {
        self.groups
            .iter()
            .find(|g| g.profile == profile && g.target == target)
            .unwrap()
    }
    pub fn rank(&self, g: &Group, metric: &str) -> Option<usize> {
        self.ranks
            .get(&(g.profile.clone(), g.target.clone(), metric.to_owned()))
            .copied()
    }
    /// A group's figure with its rank, or marked unranked.
    pub fn ranked(&self, g: &Group, metric: &str) -> String {
        let t = group_text(g, metric, self.reps());
        match self.rank(g, metric) {
            Some(k) => format!("{t} (#{k})"),
            None => format!("{t}, unranked"),
        }
    }
    pub fn wait(&self, target: &str) -> &Wait {
        self.waits.iter().find(|w| w.target == target).unwrap()
    }
    /// Swarmail's send cells that are not exact.
    pub fn swarmail_inexact(&self) -> Vec<&Cell> {
        self.cells
            .iter()
            .filter(|c| c.target == SWARMAIL && !c.exact)
            .collect()
    }
}
