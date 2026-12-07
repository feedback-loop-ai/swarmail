//! The section rows of the derivation: one per target and coordinate, with
//! the section's own rule for "at equal results" (0132 §5.2, §6, §7, §8).

use serde_json::Value;
use std::collections::BTreeMap;

use crate::derive::*;

pub const OPS: [&str; 8] = [
    "list",
    "search",
    "get",
    "extract_code",
    "extract_link",
    "delete",
    "clear",
    "wait",
];

pub fn targets(ev: &Ev) -> Vec<String> {
    arr(&ev.report["labels"])
        .iter()
        .map(|l| s(&l["target"]).to_owned())
        .collect()
}

pub fn label<'a>(ev: &'a Ev, target: &str) -> &'a Value {
    arr(&ev.report["labels"])
        .iter()
        .find(|l| l["target"] == target)
        .unwrap()
}

/// The published failure of a target that does not start, if it is one.
pub fn does_not_start(ev: &Ev, target: &str) -> Option<String> {
    label(ev, target)["does_not_start"]
        .as_str()
        .map(str::to_owned)
}

pub fn load_text(chunks: &BTreeMap<String, Chunk>, keys: &[(String, String)]) -> String {
    let parts: Vec<String> = keys
        .iter()
        .filter_map(|(label, chunk)| chunks.get(chunk).map(|c| format!("{label} {}", c.b1)))
        .collect();
    if parts.is_empty() {
        "—".into()
    } else {
        parts.join(" · ")
    }
}

pub fn blocked_row(
    section: &'static str,
    group: &str,
    target: &str,
    why: String,
    figs: &[&'static str],
    info: usize,
) -> Row {
    Row {
        section,
        group: group.into(),
        target: target.into(),
        eligible: false,
        why,
        info: vec!["—".into(); info],
        figs: figs
            .iter()
            .map(|m| Fig {
                metric: m,
                value: None,
                text: "—".into(),
                higher: None,
            })
            .collect(),
        load: "—".into(),
    }
}

pub fn find<'a>(list: &'a Value, pairs: &[(&str, &str)]) -> Option<&'a Value> {
    arr(list)
        .iter()
        .find(|v| pairs.iter().all(|(k, want)| v[*k] == *want))
}

pub fn find_all<'a>(list: &'a Value, pairs: &[(&str, &str)]) -> Vec<&'a Value> {
    let mut v: Vec<&Value> = arr(list)
        .iter()
        .filter(|v| pairs.iter().all(|(k, want)| v[*k] == *want))
        .collect();
    v.sort_by_key(|v| u(&v["repetition"]));
    v
}

pub fn reps_of(n: usize, f: impl Fn(usize) -> String) -> Vec<(String, String)> {
    (0..n).map(|r| (format!("r{r}"), f(r))).collect()
}

pub fn repetitions(ev: &Ev) -> usize {
    u(&ev.protocol["api"]["repetitions"]) as usize
}

pub fn joined(v: &[String]) -> String {
    v.join("; ")
}

// ---------------------------------------------------------------- cost

pub const COST_FIGS: [&str; 4] = [
    "visible_per_cpu_second",
    "cpu_ms_per_1k_visible",
    "peak_memory_mib",
    "peak_anon_mib",
];
pub const COST_INFO: [&str; 4] = [
    "Requested · accepted · visible · fidelity mismatches (Σ)",
    "Refused · missing · ambiguous · unstarted (Σ)",
    "Exact repetitions",
    "Labels",
];

pub fn profiles(ev: &Ev) -> Vec<String> {
    arr(&ev.protocol["throughput"])
        .iter()
        .map(|p| s(&p["name"]).to_owned())
        .collect()
}

pub fn cost_rows(ev: &Ev, chunks: &BTreeMap<String, Chunk>) -> Vec<Row> {
    let n = repetitions(ev);
    let mut out = Vec::new();
    for p in profiles(ev) {
        for t in targets(ev) {
            if let Some(dns) = does_not_start(ev, &t) {
                out.push(blocked_row(
                    "cost",
                    &p,
                    &t,
                    format!("blocked: {dns}"),
                    &COST_FIGS,
                    COST_INFO.len(),
                ));
                continue;
            }
            let cell = find(
                &ev.report["cost"]["cells"],
                &[("profile", &p), ("target", &t)],
            )
            .unwrap();
            let reps = find_all(
                &ev.report["cost"]["repetitions"],
                &[("profile", &p), ("target", &t)],
            );
            let thr = find_all(&ev.report["throughput"], &[("profile", &p), ("target", &t)]);
            let sum = |f: &dyn Fn(&Value) -> u64| thr.iter().map(|r| f(r)).sum::<u64>();
            let req = sum(&|r| u(&r["requested"]));
            let acc = sum(&|r| u(&r["reconciliation"]["accepted"]));
            let vis = sum(&|r| u(&r["reconciliation"]["visible_unique"]));
            let fid = sum(&|r| u(&r["reconciliation"]["fidelity_mismatches"]));
            let refused = sum(&|r| u(&r["refused"]));
            let missing = sum(&|r| u(&r["reconciliation"]["missing_accepted"]));
            let amb = sum(&|r| u(&r["reconciliation"]["ambiguous"]));
            let unst = sum(&|r| u(&r["unstarted"]));
            let exact = reps.iter().filter(|r| r["exact"] == true).count();
            let thr_exact = thr.iter().filter(|r| r["exact"] == true).count();
            let shortfalls: Vec<String> = arr(&cell["shortfalls"])
                .iter()
                .map(|v| s(v).to_owned())
                .collect();
            let eligible = cell["ranked"] == true
                && shortfalls.is_empty()
                && reps.len() == n
                && exact == n
                && thr_exact == n;
            let mut why = Vec::new();
            if !shortfalls.is_empty() {
                why.push(shortfalls.join(", "));
            }
            for r in &reps {
                let sf: Vec<&str> = arr(&r["shortfalls"]).iter().map(s).collect();
                let mut bits = Vec::new();
                if !sf.is_empty() {
                    bits.push(sf.join(", "));
                }
                if r["window_outcome"] != "measured" {
                    bits.push(format!("window {}", s(&r["window_outcome"])));
                }
                if u(&r["oom_kills"]) > 0 {
                    bits.push(format!("OOM kills {}", u(&r["oom_kills"])));
                }
                if !bits.is_empty() {
                    why.push(format!("r{}: {}", u(&r["repetition"]), bits.join(", ")));
                }
            }
            let labels: Vec<&str> = arr(&cell["labels"]).iter().map(s).collect();
            out.push(Row {
                section: "cost",
                group: p.clone(),
                target: t.clone(),
                eligible,
                why: joined(&why),
                info: vec![
                    format!("{req} · {acc} · {vis} · {fid}"),
                    format!("{refused} · {missing} · {amb} · {unst}"),
                    format!("{exact}/{n}"),
                    if labels.is_empty() {
                        "—".into()
                    } else {
                        labels.join(", ")
                    },
                ],
                figs: vec![
                    fig(
                        COST_FIGS[0],
                        reported(&cell["visible_per_cpu_second"]),
                        n,
                        Some(true),
                    ),
                    fig(
                        COST_FIGS[1],
                        reported(&cell["cpu_ms_per_1k_visible"]),
                        n,
                        Some(false),
                    ),
                    fig(
                        COST_FIGS[2],
                        reported(&cell["peak_memory_mib"]),
                        n,
                        Some(false),
                    ),
                    fig(
                        COST_FIGS[3],
                        reported(&cell["peak_anon_mib"]),
                        n,
                        Some(false),
                    ),
                ],
                load: load_text(chunks, &reps_of(n, |r| format!("cost.{t}.r{r}"))),
            });
        }
    }
    out
}

pub const IDLE_FIGS: [&str; 3] = ["idle_memory_mib", "idle_anon_mib", "idle_scratch_bytes"];
pub const START_FIGS: [&str; 2] = ["ready_ms", "cpu_ms_to_ready"];

/// The idle_ready point and startup of every cost launch (0132 §4.3, §4.4).
pub fn idle_start_rows(ev: &Ev, chunks: &BTreeMap<String, Chunk>) -> Vec<Row> {
    let n = repetitions(ev);
    let mut out = Vec::new();
    let plan: [(&'static str, &[&'static str], &[&str]); 2] = [
        (
            "idle",
            &IDLE_FIGS,
            &["memory_mib", "anon_mib", "scratch_bytes"],
        ),
        ("startup", &START_FIGS, &["ready_ms", "cpu_ms_to_ready"]),
    ];
    for (section, figs, keys) in plan {
        for p in profiles(ev) {
            for t in targets(ev) {
                if let Some(dns) = does_not_start(ev, &t) {
                    out.push(blocked_row(
                        section,
                        &p,
                        &t,
                        format!("blocked: {dns}"),
                        figs,
                        0,
                    ));
                    continue;
                }
                let row = find(&ev.report[section], &[("profile", &p), ("target", &t)]).unwrap();
                let sf: Vec<&str> = arr(&row["shortfalls"]).iter().map(s).collect();
                out.push(Row {
                    section,
                    group: p.clone(),
                    target: t.clone(),
                    eligible: row["ranked"] == true && sf.is_empty(),
                    why: sf.join(", "),
                    info: vec![],
                    figs: figs
                        .iter()
                        .zip(keys)
                        .map(|(m, k)| fig(m, reported(&row[*k]), n, Some(false)))
                        .collect(),
                    load: load_text(chunks, &reps_of(n, |r| format!("cost.{t}.r{r}"))),
                });
            }
        }
    }
    out
}

pub const FOOT_FIGS: [&str; 2] = ["download_bytes", "installed_bytes"];
pub const FOOT_INFO: [&str; 4] = [
    "Installed files",
    "Download basis",
    "Installed basis",
    "Runtime",
];

pub fn footprint_rows(ev: &Ev) -> Vec<Row> {
    let mut out = Vec::new();
    for t in targets(ev) {
        if let Some(dns) = does_not_start(ev, &t) {
            out.push(blocked_row(
                "footprint",
                "fixed facts",
                &t,
                format!("blocked: {dns}"),
                &FOOT_FIGS,
                FOOT_INFO.len(),
            ));
            continue;
        }
        let f = find(&ev.footprint["targets"], &[("target", &t)]).unwrap();
        let runtime = label(ev, &t)["runtime"]
            .as_str()
            .unwrap_or("none needed")
            .to_owned();
        out.push(Row {
            section: "footprint",
            group: "fixed facts".into(),
            target: t.clone(),
            eligible: true,
            why: String::new(),
            info: vec![
                u(&f["installed_files"]).to_string(),
                s(&f["download_basis"]).into(),
                s(&f["installed_basis"]).into(),
                runtime,
            ],
            figs: vec![
                single(FOOT_FIGS[0], f["download_bytes"].as_f64(), Some(false)),
                single(FOOT_FIGS[1], f["installed_bytes"].as_f64(), Some(false)),
            ],
            load: "—".into(),
        });
    }
    out
}

// ---------------------------------------------------------------- API chunks

pub type ApiChunks<'a> = BTreeMap<(String, String, u64), Vec<(usize, String, &'a Value)>>;

/// The API section's chunks by (surface, target, fill), in repetition order.
pub fn api_chunks(ev: &Ev) -> ApiChunks<'_> {
    let mut out: ApiChunks = BTreeMap::new();
    for c in arr(&ev.api["chunks"]) {
        let a = &c["api"];
        let name = s(&c["chunk"]).to_owned();
        let fill = name.rsplit_once(".f").unwrap().1.parse().unwrap();
        out.entry((s(&a["surface"]).into(), s(&a["target"]).into(), fill))
            .or_default()
            .push((u(&a["repetition"]) as usize, name, a));
    }
    for v in out.values_mut() {
        v.sort_by_key(|x| x.0);
    }
    out
}

pub fn fills(ev: &Ev) -> Vec<u64> {
    arr(&ev.protocol["api"]["fills"]).iter().map(u).collect()
}

// ---------------------------------------------------------------- retention

pub const RET_FIGS: [&str; 3] = [
    "mib_per_1k_retained_current",
    "mib_per_1k_retained_anon",
    "mib_per_1k_retained_disk",
];
pub const RET_INFO: [&str; 1] = ["N"];

/// One repetition's §5.4 endpoints: its own zero fill and the largest fill
/// it reached with every message retained, both with their idle points.
#[derive(Clone, Debug)]
pub struct Endpoints {
    pub rep: usize,
    pub n: u64,
    pub base: [f64; 3],
    pub filled: [f64; 3],
    pub chunks: (String, String),
}

impl Endpoints {
    /// (idle_fill_N − idle_fill_0) ÷ N × 1000, in MiB.
    pub fn delta(&self, i: usize) -> f64 {
        (self.filled[i] - self.base[i]) * 1000.0 / (self.n as f64 * 1_048_576.0)
    }
}

fn idle_point(a: &Value) -> Option<[f64; 3]> {
    let i = &a["idle_fill"];
    Some([
        i["memory_current"].as_f64()?,
        i["anon"].as_f64()?,
        i["scratch_bytes"].as_f64()?,
    ])
}

/// Each repetition's endpoints on the native surface, or why it has none.
pub fn endpoints(ev: &Ev, target: &str) -> Vec<Result<Endpoints, String>> {
    let api = api_chunks(ev);
    let fills = fills(ev);
    (0..repetitions(ev))
        .map(|r| {
            let at = |fill: u64| {
                api.get(&("native".into(), target.into(), fill))
                    .and_then(|v| v.iter().find(|x| x.0 == r))
            };
            let reached = |a: &Value, fill: u64| {
                a["fill"]["reached"] == true && a["fill"]["retained"].as_u64() == Some(fill)
            };
            let (_, zero_name, zero) = at(0).ok_or("no zero-fill chunk")?;
            if !reached(zero, 0) {
                return Err(format!(
                    "no zero-fill baseline: {}",
                    s(&zero["fill"]["detail"])
                ));
            }
            let base = idle_point(zero).ok_or("no idle point at zero fill")?;
            for &fill in fills.iter().rev().filter(|&&f| f > 0) {
                if let Some((_, name, a)) = at(fill)
                    && let (true, Some(filled)) = (reached(a, fill), idle_point(a))
                {
                    return Ok(Endpoints {
                        rep: r,
                        n: fill,
                        base,
                        filled,
                        chunks: (zero_name.clone(), name.clone()),
                    });
                }
            }
            Err("no positive fill reached with every message retained".into())
        })
        .collect()
}

pub fn retention_rows(ev: &Ev, chunks: &BTreeMap<String, Chunk>) -> Vec<Row> {
    let n = repetitions(ev);
    let mut out = Vec::new();
    for t in targets(ev) {
        if let Some(dns) = does_not_start(ev, &t) {
            out.push(blocked_row(
                "retention",
                "unavailable",
                &t,
                format!("blocked: {dns}"),
                &RET_FIGS,
                RET_INFO.len(),
            ));
            continue;
        }
        let eps = endpoints(ev, &t);
        let ok: Vec<&Endpoints> = eps.iter().filter_map(|e| e.as_ref().ok()).collect();
        let ns: Vec<u64> = ok.iter().map(|e| e.n).collect();
        let same = ok.len() == n && ns.iter().all(|&x| x == ns[0]);
        let mut why: Vec<String> = eps
            .iter()
            .enumerate()
            .filter_map(|(r, e)| e.as_ref().err().map(|w| format!("r{r}: {w}")))
            .collect();
        if ok.len() == n && !same {
            why.push(format!("N differs between repetitions: {ns:?}"));
        }
        let group = if same {
            format!("native fill 0 → {}", ns[0])
        } else {
            "unavailable".into()
        };
        let figs = (0..3)
            .map(|i| {
                let sp = if same {
                    spread(ok.iter().map(|e| e.delta(i)).collect())
                } else {
                    None
                };
                fig(RET_FIGS[i], sp, n, Some(false))
            })
            .collect();
        let load = if ok.is_empty() {
            "—".into()
        } else {
            ok.iter()
                .map(|e| {
                    format!(
                        "r{} {}/{}",
                        e.rep, chunks[&e.chunks.0].b1, chunks[&e.chunks.1].b1
                    )
                })
                .collect::<Vec<_>>()
                .join(" · ")
        };
        out.push(Row {
            section: "retention",
            group,
            target: t.clone(),
            eligible: same,
            why: joined(&why),
            info: vec![if same {
                ns[0].to_string()
            } else {
                "—".into()
            }],
            figs,
            load,
        });
    }
    out
}

// ---------------------------------------------------------------- API rows

pub const API_FIGS: [&str; 5] = [
    "p50_us",
    "p95_us",
    "p99_us",
    "exact_per_second",
    "cpu_us_per_started",
];
pub const API_INFO: [&str; 4] = [
    "Method",
    "Planned · started · exact (Σ)",
    "Failed · timeout · wrong_result · inexact_fidelity · unstarted (Σ)",
    "Clear samples µs",
];

/// A cell's key without the target: operation, concurrency and scope.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Key {
    pub op: usize,
    pub conc: u64,
    pub scope: String,
}

impl Key {
    pub fn of(cell: &Value) -> Key {
        Key {
            op: OPS
                .iter()
                .position(|o| *o == s(&cell["operation"]))
                .unwrap(),
            conc: cell["concurrency"].as_u64().unwrap_or(u64::MAX),
            scope: cell["scope"].as_str().unwrap_or("").into(),
        }
    }
    pub fn once(&self) -> bool {
        self.conc == u64::MAX
    }
    pub fn text(&self) -> String {
        let op = OPS[self.op];
        let op = if self.scope.is_empty() {
            op.to_owned()
        } else {
            format!("{op} ({})", self.scope)
        };
        if self.once() {
            format!("{op} · once")
        } else {
            format!("{op} · c{}", self.conc)
        }
    }
}

pub fn api_group(surface: &str, fill: u64, key: &Key) -> String {
    format!("{surface} · fill {fill} · {}", key.text())
}

/// A row reached through the eval runner's bridge and a 0129 adapter.
pub fn bridged(surface: &str, target: &str) -> bool {
    surface == "mcp" && target != SWARMAIL
}

pub fn blocked_text(surface: &str, target: &str, reason: &str) -> String {
    if bridged(surface, target) && reason == "warmup_failed" {
        "blocked (warmup_failed: cause not recorded; our bridge and adapters are in the path, so not attributed to the target)"
            .into()
    } else {
        format!("blocked ({reason})")
    }
}

pub fn not_launched<'a>(ev: &'a Ev, surface: &str, target: &str) -> Option<&'a Value> {
    arr(&ev.api["not_launched"])
        .iter()
        .find(|n| n["surface"] == surface && n["target"] == target)
}

pub fn not_launched_text(n: &Value) -> String {
    match s(&n["status"]) {
        "no_mcp_surface" => "no MCP surface".into(),
        "does_not_start" => format!("does not start (published result: {})", s(&n["cite"])),
        other => other.into(),
    }
}

pub fn capability<'a>(ev: &'a Ev, surface: &str, target: &str, op: &str) -> Option<&'a Value> {
    arr(&ev.api["chunks"])
        .iter()
        .filter(|c| c["api"]["surface"] == surface && c["api"]["target"] == target)
        .flat_map(|c| arr(&c["api"]["capabilities"]))
        .find(|c| c["operation"] == op)
}

pub fn api_keys(ev: &Ev, surface: &str) -> Vec<Key> {
    let mut keys: Vec<Key> = arr(&ev.api["chunks"])
        .iter()
        .filter(|c| c["api"]["surface"] == surface)
        .flat_map(|c| arr(&c["api"]["cells"]).iter().map(Key::of))
        .collect();
    keys.sort();
    keys.dedup();
    keys
}

pub fn failures(stats: &Value) -> [u64; 5] {
    [
        u(&stats["failed"]),
        u(&stats["timeout"]),
        u(&stats["wrong_result"]),
        u(&stats["inexact_fidelity"]),
        u(&stats["unstarted"]),
    ]
}

pub const FAIL_NAMES: [&str; 5] = [
    "failed",
    "timeout",
    "wrong_result",
    "inexact_fidelity",
    "unstarted",
];

/// What keeps one repetition's cell from equal results, named.
pub fn cell_shortfall(surface: &str, target: &str, a: &Value, cell: &Value) -> Vec<String> {
    let mut out = Vec::new();
    if cell["status"] == "blocked" {
        let reason = s(&cell["blocked"]);
        let mut t = blocked_text(surface, target, reason);
        if reason == "fill_not_reached" {
            t = format!("{t}: {}", s(&a["fill"]["detail"]));
        }
        out.push(t);
        return out;
    }
    for (name, n) in FAIL_NAMES.iter().zip(failures(&cell["stats"])) {
        if n > 0 {
            out.push(format!("{name} {n}"));
        }
    }
    let pc = arr(&cell["postcheck"]);
    if !pc.is_empty() {
        let mut reasons: BTreeMap<&str, usize> = BTreeMap::new();
        for p in pc {
            *reasons
                .entry(s(p).rsplit(": ").next().unwrap())
                .or_default() += 1;
        }
        let r: Vec<String> = reasons.iter().map(|(k, v)| format!("{v} {k}")).collect();
        out.push(format!("postcheck {}", r.join(", ")));
    }
    if out.is_empty() && cell["at_equal_results"] != true {
        out.push("not at equal results".into());
    }
    out
}

pub fn api_rows(ev: &Ev, chunks: &BTreeMap<String, Chunk>) -> Vec<Row> {
    let n = repetitions(ev);
    let api = api_chunks(ev);
    let mut out = Vec::new();
    for surface in ["native", "mcp"] {
        let keys = api_keys(ev, surface);
        for fill in fills(ev) {
            for key in &keys {
                let group = api_group(surface, fill, key);
                for t in targets(ev) {
                    if let Some(nl) = not_launched(ev, surface, &t) {
                        out.push(blocked_row(
                            "api",
                            &group,
                            &t,
                            not_launched_text(nl),
                            &API_FIGS,
                            API_INFO.len(),
                        ));
                        continue;
                    }
                    let Some(reps) = api.get(&(surface.into(), t.clone(), fill)) else {
                        continue;
                    };
                    let cells: Vec<ApiCell> = reps
                        .iter()
                        .filter_map(|(r, name, a)| {
                            arr(&a["cells"])
                                .iter()
                                .find(|c| Key::of(c) == *key)
                                .map(|c| (*r, name, *a, c))
                        })
                        .collect();
                    if !cells.is_empty() {
                        out.push(api_row(surface, &group, &t, key, &cells, n, chunks));
                    } else if let Some(cap) = capability(ev, surface, &t, OPS[key.op]) {
                        out.push(blocked_row(
                            "api",
                            &group,
                            &t,
                            format!("{}: {}", s(&cap["status"]), s(&cap["detail"])),
                            &API_FIGS,
                            API_INFO.len(),
                        ));
                    }
                }
            }
        }
    }
    out
}

pub type ApiCell<'a> = (usize, &'a String, &'a Value, &'a Value);

fn api_row(
    surface: &str,
    group: &str,
    t: &str,
    key: &Key,
    cells: &[ApiCell],
    n: usize,
    chunks: &BTreeMap<String, Chunk>,
) -> Row {
    let eligible = cells.len() == n
        && cells
            .iter()
            .all(|(_, _, _, c)| c["status"] == "measured" && c["at_equal_results"] == true);
    let mut why = Vec::new();
    for (r, _, a, c) in cells {
        let sf = cell_shortfall(surface, t, a, c);
        if !sf.is_empty() {
            why.push(format!("r{r}: {}", sf.join(", ")));
        }
    }
    if cells.len() != n {
        why.push(format!("{} of {n} repetitions", cells.len()));
    }
    let per = |k: &str, f: &dyn Fn(f64) -> f64| -> Option<Spread> {
        spread(
            cells
                .iter()
                .filter_map(|(_, _, _, c)| c["stats"][k].as_f64().map(f))
                .collect(),
        )
    };
    // A clear of everything runs once per fill and repetition: its samples
    // are published one by one and its row is not ranked (0132 §6.5).
    let lower = if key.once() { None } else { Some(false) };
    let higher = lower.map(|_| true);
    let figs = vec![
        fig(API_FIGS[0], per("p50_ns", &us), n, lower),
        fig(API_FIGS[1], per("p95_ns", &us), n, lower),
        fig(API_FIGS[2], per("p99_ns", &us), n, lower),
        fig(API_FIGS[3], per("exact_per_second", &|x| x), n, higher),
        fig(API_FIGS[4], per("cpu_us_per_started", &|x| x), n, lower),
    ];
    let mut methods: Vec<&str> = cells.iter().map(|(_, _, _, c)| s(&c["method"])).collect();
    methods.dedup();
    let sum = |k: &str| {
        cells
            .iter()
            .map(|(_, _, _, c)| u(&c["stats"][k]))
            .sum::<u64>()
    };
    let fails: Vec<String> = (0..5)
        .map(|i| {
            cells
                .iter()
                .map(|(_, _, _, c)| failures(&c["stats"])[i])
                .sum::<u64>()
                .to_string()
        })
        .collect();
    let samples = if key.once() {
        cells
            .iter()
            .map(|(r, _, _, c)| {
                let v = c["sample_ns"].as_f64().map(|x| num(us(x)));
                format!("r{r} {}", v.unwrap_or_else(|| "—".into()))
            })
            .collect::<Vec<_>>()
            .join(" · ")
    } else {
        "—".into()
    };
    let keys: Vec<(String, String)> = cells
        .iter()
        .map(|(r, name, _, _)| (format!("r{r}"), (*name).clone()))
        .collect();
    Row {
        section: "api",
        group: group.into(),
        target: t.into(),
        eligible,
        why: joined(&why),
        info: vec![
            methods.join(", "),
            format!("{} · {} · {}", sum("planned"), sum("started"), sum("exact")),
            fails.join(" · "),
            samples,
        ],
        figs,
        load: load_text(chunks, &keys),
    }
}

// ---------------------------------------------------------------- waits

pub const WAIT_FIGS: [&str; 11] = [
    "ack_to_return_p50_us",
    "ack_to_return_p95_us",
    "ack_to_return_p99_us",
    "present_p50_us",
    "present_p95_us",
    "present_p99_us",
    "future_p50_us",
    "future_p95_us",
    "future_p99_us",
    "target_cpu_ms",
    "peak_memory_mib",
];
pub const WAIT_INFO: [&str; 4] = [
    "Method",
    "Outcomes: present · future · empty (Σ)",
    "Missed · duplicate · unrelated · censored ack (Σ)",
    "Observed by",
];

pub fn quantile(v: &Value, q: u64) -> Option<f64> {
    arr(&v["values"])
        .iter()
        .find(|p| p[0].as_u64() == Some(q))
        .and_then(|p| p[1].as_f64())
}

pub fn wait_profiles(ev: &Ev) -> Vec<String> {
    arr(&ev.protocol["waits"])
        .iter()
        .map(|w| s(&w["name"]).to_owned())
        .collect()
}

pub fn method_text(ev: &Ev, profile: &str, target: &str) -> String {
    let w = find(&ev.protocol["waits"], &[("name", profile)]).unwrap();
    let o = find(&w["observation"], &[("target", target)]).unwrap();
    match s(&o["mode"]) {
        "poll" => format!("poll {} ms", u(&o["interval_ms"])),
        "stream" => format!("stream, {} ms backstop", u(&o["backstop_ms"])),
        m => m.into(),
    }
}

fn outcomes_text(kind: &str, m: &Value) -> String {
    let parts: Vec<String> = m
        .as_object()
        .unwrap()
        .iter()
        .map(|(k, v)| format!("{k} {}", u(v)))
        .collect();
    format!("{kind}: {}", parts.join(", "))
}

pub fn sum_outcomes(reps: &[&Value], kind: &str) -> Value {
    let mut m: BTreeMap<String, u64> = BTreeMap::new();
    for r in reps {
        if let Some(o) = r["outcomes"][kind].as_object() {
            for (k, v) in o {
                *m.entry(k.clone()).or_default() += u(v);
            }
        }
    }
    serde_json::to_value(m).unwrap()
}

/// The outcome every instance of a kind must have: observed for present and
/// future mail, and the deadline for an empty wait.
pub fn correct(kind: &str) -> &'static str {
    if kind == "empty" {
        "timeout"
    } else {
        "observed"
    }
}

pub const KINDS: [&str; 3] = ["present", "future", "empty"];

pub fn wait_rows(ev: &Ev, chunks: &BTreeMap<String, Chunk>) -> Vec<Row> {
    let n = repetitions(ev);
    let mut out = Vec::new();
    for p in wait_profiles(ev) {
        for t in targets(ev) {
            if let Some(dns) = does_not_start(ev, &t) {
                out.push(blocked_row(
                    "waits",
                    &p,
                    &t,
                    format!("blocked: {dns}"),
                    &WAIT_FIGS,
                    WAIT_INFO.len(),
                ));
                continue;
            }
            let wp = &ev.report["wait_profiles"];
            let cell = find(&wp["cells"], &[("profile", &p), ("target", &t)]).unwrap();
            let reps = find_all(&wp["repetitions"], &[("profile", &p), ("target", &t)]);
            let w = find(&ev.report["waits"], &[("profile", &p), ("target", &t)]).unwrap();
            let sums: Vec<Value> = KINDS.iter().map(|k| sum_outcomes(&reps, k)).collect();
            let all_correct = KINDS.iter().zip(&sums).all(|(k, m)| {
                let total: u64 = m.as_object().unwrap().values().map(u).sum();
                total > 0 && u(&m[correct(k)]) == total
            });
            let bad = u(&cell["missed"]) + u(&cell["duplicate"]) + u(&cell["unrelated"]);
            let censored =
                u(&cell["ack_to_return"]["censored"]) + u(&cell["present_latency"]["censored"]);
            let mut why: Vec<String> = reps
                .iter()
                .filter(|r| r["window_outcome"] != "measured")
                .map(|r| {
                    format!(
                        "r{}: window {}",
                        u(&r["repetition"]),
                        s(&r["window_outcome"])
                    )
                })
                .collect();
            let eligible =
                reps.len() == n && why.is_empty() && all_correct && bad == 0 && censored == 0;
            for (k, m) in KINDS.iter().zip(&sums) {
                let others: Vec<String> = m
                    .as_object()
                    .unwrap()
                    .iter()
                    .filter(|(o, v)| o.as_str() != correct(k) && u(v) > 0)
                    .map(|(o, v)| format!("{o} {}", u(v)))
                    .collect();
                if !others.is_empty() {
                    why.push(format!("{k}: {}", others.join(", ")));
                }
            }
            for f in ["missed", "duplicate", "unrelated"] {
                if u(&cell[f]) > 0 {
                    why.push(format!("{f} {}", u(&cell[f])));
                }
            }
            if censored > 0 {
                why.push(format!("censored {censored} (present and ack)"));
            }
            let q = |v: &Value, k: u64| quantile(v, k).map(us);
            let one = |m: &'static str, v: Option<f64>| single(m, v, Some(false));
            let causes = cell["causes"].as_object().unwrap();
            let observed = if causes.is_empty() {
                "—".into()
            } else {
                causes
                    .iter()
                    .map(|(k, v)| format!("{k} {}", u(v)))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            out.push(Row {
                section: "waits",
                group: p.clone(),
                target: t.clone(),
                eligible,
                why: joined(&why),
                info: vec![
                    method_text(ev, &p, &t),
                    KINDS
                        .iter()
                        .zip(&sums)
                        .map(|(k, m)| outcomes_text(k, m))
                        .collect::<Vec<_>>()
                        .join(" · "),
                    format!(
                        "{} · {} · {} · {}",
                        u(&cell["missed"]),
                        u(&cell["duplicate"]),
                        u(&cell["unrelated"]),
                        u(&cell["ack_to_return"]["censored"])
                    ),
                    observed,
                ],
                figs: vec![
                    one(WAIT_FIGS[0], q(&cell["ack_to_return"], 50)),
                    one(WAIT_FIGS[1], q(&cell["ack_to_return"], 95)),
                    one(WAIT_FIGS[2], q(&cell["ack_to_return"], 99)),
                    one(WAIT_FIGS[3], q(&cell["present_latency"], 50)),
                    one(WAIT_FIGS[4], q(&cell["present_latency"], 95)),
                    one(WAIT_FIGS[5], q(&cell["present_latency"], 99)),
                    one(WAIT_FIGS[6], q(&w["future_latency"], 50)),
                    one(WAIT_FIGS[7], q(&w["future_latency"], 95)),
                    one(WAIT_FIGS[8], q(&w["future_latency"], 99)),
                    fig(
                        WAIT_FIGS[9],
                        scale(reported(&cell["cpu_total_usec"]), |x| x / 1000.0),
                        n,
                        Some(false),
                    ),
                    fig(
                        WAIT_FIGS[10],
                        reported(&cell["peak_memory_mib"]),
                        n,
                        Some(false),
                    ),
                ],
                load: load_text(chunks, &reps_of(n, |r| format!("waits.{t}.r{r}"))),
            });
        }
    }
    out
}

// ---------------------------------------------------------------- test execution

pub const TEST_FIGS: [&str; 10] = [
    "suite_wall_ms",
    "trial_wall_p50_ms",
    "trial_wall_p95_ms",
    "wait_p50_ms",
    "wait_p95_ms",
    "ack_to_return_p50_ms",
    "ack_to_return_p95_ms",
    "target_cpu_ms",
    "peak_memory_mib",
    "client_cpu_ms",
];
pub const TEST_INFO: [&str; 6] = [
    "Cleanup policy · method",
    "Planned · started · unstarted (Σ)",
    "Pass · wrong_message · timeout · interference · harness (Σ)",
    "foreign_seen (Σ; trials)",
    "Cleanup failures (Σ) · final clear",
    "Timing samples (Σ trial · wait · ack)",
];
pub const CLASSES: [&str; 5] = [
    "pass",
    "wrong_message",
    "timeout",
    "interference",
    "harness",
];

pub fn parallelisms(ev: &Ev) -> Vec<u64> {
    arr(&ev.protocol["testexec"]["parallelism"])
        .iter()
        .map(u)
        .collect()
}

pub fn suite_chunk<'a>(ev: &'a Ev, name: &str) -> Option<&'a Value> {
    find(&ev.testexec["chunks"], &[("chunk", name)]).map(|c| &c["testexec"])
}

pub fn suite_method(m: &Value) -> String {
    match s(&m["mode"]) {
        "poll" => format!("poll {} ms", u(&m["interval_ms"])),
        "stream" => format!("stream, {} ms backstop", u(&m["backstop_ms"])),
        x => x.into(),
    }
}

pub fn suite_shortfall(x: &Value) -> Vec<String> {
    let mut bits: Vec<String> = CLASSES[1..]
        .iter()
        .filter(|c| u(&x["by_class"][**c]) > 0)
        .map(|c| format!("{c} {}", u(&x["by_class"][*c])))
        .collect();
    if u(&x["unstarted"]) > 0 {
        bits.push(format!("unstarted {}", u(&x["unstarted"])));
    }
    if u(&x["cleanup_failures"]) > 0 {
        bits.push(format!("cleanup failures {}", u(&x["cleanup_failures"])));
    }
    if x["resources"]["outcome"] != "measured" {
        bits.push(format!("window {}", s(&x["resources"]["outcome"])));
    }
    if !x["blocked"].is_null() {
        bits.push(format!("blocked {}", x["blocked"]));
    }
    if bits.is_empty() && x["at_equal_results"] != true {
        bits.push("not at equal results".into());
    }
    bits
}

pub fn test_rows(ev: &Ev, chunks: &BTreeMap<String, Chunk>) -> Vec<Row> {
    let n = repetitions(ev);
    let mut out = Vec::new();
    for p in parallelisms(ev) {
        let group = format!("parallelism {p}");
        for t in targets(ev) {
            if let Some(dns) = does_not_start(ev, &t) {
                out.push(blocked_row(
                    "testexec",
                    &group,
                    &t,
                    format!("blocked: {dns}"),
                    &TEST_FIGS,
                    TEST_INFO.len(),
                ));
                continue;
            }
            let names: Vec<String> = (0..n).map(|r| format!("testexec.{t}.p{p}.r{r}")).collect();
            let reps: Vec<&Value> = names.iter().filter_map(|c| suite_chunk(ev, c)).collect();
            let eligible = reps.len() == n && reps.iter().all(|r| r["at_equal_results"] == true);
            let why: Vec<String> = reps
                .iter()
                .enumerate()
                .filter_map(|(r, x)| {
                    let b = suite_shortfall(x);
                    (!b.is_empty()).then(|| format!("r{r}: {}", b.join(", ")))
                })
                .collect();
            let sum = |f: &dyn Fn(&Value) -> u64| reps.iter().map(|x| f(x)).sum::<u64>();
            let per = |f: &dyn Fn(&Value) -> Option<f64>| {
                spread(reps.iter().filter_map(|x| f(x)).collect())
            };
            let at = |k: &'static str, q: &'static str| move |x: &Value| x[k][q].as_f64().map(ms);
            let finals: Vec<String> = reps
                .iter()
                .filter(|x| !x["final_cleanup"].is_null())
                .map(|x| {
                    format!(
                        "{} {}",
                        s(&x["final_cleanup"]["status"]),
                        u(&x["final_cleanup"]["removed"])
                    )
                })
                .collect();
            let first = reps.first().copied().unwrap_or(&Value::Null);
            let classes: Vec<String> = CLASSES
                .iter()
                .map(|c| sum(&|x| u(&x["by_class"][*c])).to_string())
                .collect();
            let keys: Vec<(String, String)> = names
                .iter()
                .enumerate()
                .map(|(r, c)| (format!("r{r}"), c.clone()))
                .collect();
            out.push(Row {
                section: "testexec",
                group: group.clone(),
                target: t.clone(),
                eligible,
                why: joined(&why),
                info: vec![
                    format!(
                        "{} · {}",
                        s(&first["policy"]),
                        suite_method(&first["method"])
                    ),
                    format!(
                        "{} · {} · {}",
                        sum(&|x| u(&x["planned"])),
                        sum(&|x| u(&x["started"])),
                        sum(&|x| u(&x["unstarted"]))
                    ),
                    classes.join(" · "),
                    format!(
                        "{}; {}",
                        sum(&|x| u(&x["foreign_seen"])),
                        sum(&|x| u(&x["trials_with_foreign_seen"]))
                    ),
                    format!(
                        "{} · {}",
                        sum(&|x| u(&x["cleanup_failures"])),
                        if finals.is_empty() {
                            "—".into()
                        } else {
                            finals.join(", ")
                        }
                    ),
                    format!(
                        "{} · {} · {}",
                        sum(&|x| u(&x["trial_wall_ns"]["n"])),
                        sum(&|x| u(&x["wait_ns"]["n"])),
                        sum(&|x| u(&x["ack_to_return_ns"]["n"]))
                    ),
                ],
                figs: vec![
                    fig(
                        TEST_FIGS[0],
                        per(&|x| x["suite_wall_ns"].as_f64().map(ms)),
                        n,
                        Some(false),
                    ),
                    fig(
                        TEST_FIGS[1],
                        per(&at("trial_wall_ns", "p50")),
                        n,
                        Some(false),
                    ),
                    fig(
                        TEST_FIGS[2],
                        per(&at("trial_wall_ns", "p95")),
                        n,
                        Some(false),
                    ),
                    fig(TEST_FIGS[3], per(&at("wait_ns", "p50")), n, Some(false)),
                    fig(TEST_FIGS[4], per(&at("wait_ns", "p95")), n, Some(false)),
                    fig(
                        TEST_FIGS[5],
                        per(&at("ack_to_return_ns", "p50")),
                        n,
                        Some(false),
                    ),
                    fig(
                        TEST_FIGS[6],
                        per(&at("ack_to_return_ns", "p95")),
                        n,
                        Some(false),
                    ),
                    fig(
                        TEST_FIGS[7],
                        per(&|x| {
                            x["resources"]["target"]["usage_usec"]
                                .as_f64()
                                .map(|v| v / 1000.0)
                        }),
                        n,
                        Some(false),
                    ),
                    fig(
                        TEST_FIGS[8],
                        per(&|x| x["resources"]["peak_memory_current"].as_f64().map(mib)),
                        n,
                        Some(false),
                    ),
                    fig(
                        TEST_FIGS[9],
                        per(&|x| x["client_cpu_usec"].as_f64().map(|v| v / 1000.0)),
                        n,
                        Some(false),
                    ),
                ],
                load: load_text(chunks, &keys),
            });
        }
    }
    out
}

/// Every row of the run, in page order.
pub fn all_rows(ev: &Ev, chunks: &BTreeMap<String, Chunk>) -> Vec<Row> {
    let mut rows = cost_rows(ev, chunks);
    rows.extend(idle_start_rows(ev, chunks));
    rows.extend(footprint_rows(ev));
    rows.extend(retention_rows(ev, chunks));
    rows.extend(api_rows(ev, chunks));
    rows.extend(wait_rows(ev, chunks));
    rows.extend(test_rows(ev, chunks));
    rows
}
