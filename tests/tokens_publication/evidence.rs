//! The committed root of the 2026-12-01 token reference run: its recursive
//! `SHA256SUMS` listing, pinned by digest before anything in it is trusted,
//! and the reconciliation of the manifest, the scored rows, the paid
//! attempts and every retained trial leaf. Everything here reads an
//! in-memory map of the tree, so the proofs can change one file of a copy.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::inventory::{root, sha256_hex};

/// The committed run root, relative to the repository.
pub const ROOT: &str = "docs/evals/reference-2026-12-01";
/// The run's own listing, staged with it and not listing itself.
pub const SUMS: &str = "SHA256SUMS";
/// The listing's digest, pinned here and printed on the page.
pub const SUMS_SHA256: &str = "e161ec3cf13f96a149a4cf52d3ebdacd7cba7be142ff112853b88a82182aaddc";
/// The product accepted 0136's 2026-12-02 addendum designates.
pub const PRODUCT: &str =
    "baseline-v1-ebc4e3be4afbd375f3d50f9edaf821b5f9f4285fe8bbde6112fc57a30bc7c992";
/// The cohort fixed before launch (0136, 2026-11-23 addendum), in the
/// manifest's order.
pub const MODELS: [&str; 6] = [
    "claude-opus",
    "claude-sonnet",
    "codex-sol",
    "codex-luna",
    "glm-dashscope",
    "glm-spark",
];
pub const TASKS: usize = 16;
pub const TRIALS: u64 = 5;
/// The harness's exact count ceiling (`swarmail_evals::usage::COUNT_LIMIT`).
pub const LIMIT: u64 = 9_007_199_254_740_991;
/// The six facts of a session, in record order.
pub const FIELDS: [&str; 6] = [
    "input_tokens",
    "output_tokens",
    "cache_read_tokens",
    "cache_write_tokens",
    "num_turns",
    "total_cost_usd",
];

/// A tree by relative path: a regular file's bytes, or `None` for anything
/// that is neither a file nor a directory (a link).
pub type Files = BTreeMap<String, Option<Vec<u8>>>;

/// The committed root, read recursively without following links.
pub fn read_tree() -> Files {
    let mut out = Files::new();
    let base = root().join(ROOT);
    let mut stack = vec![String::new()];
    while let Some(rel) = stack.pop() {
        for item in std::fs::read_dir(base.join(&rel)).unwrap() {
            let item = item.unwrap();
            let name = item.file_name().into_string().unwrap();
            let path = if rel.is_empty() {
                name
            } else {
                format!("{rel}/{name}")
            };
            let kind = std::fs::symlink_metadata(item.path()).unwrap().file_type();
            if kind.is_dir() {
                stack.push(path);
            } else {
                out.insert(
                    path,
                    kind.is_file().then(|| std::fs::read(item.path()).unwrap()),
                );
            }
        }
    }
    out
}

/// One line of the listing.
#[derive(Debug, Clone, PartialEq)]
pub struct Listed {
    pub sha: String,
    pub path: String,
}

/// `sha256sum` output over `./`-relative paths: one line per file, no
/// duplicate, no empty, `.` or `..` component, newline-terminated.
pub fn parse_sums(text: &str) -> Result<Vec<Listed>, String> {
    if !text.ends_with('\n') {
        return Err("the listing does not end with a newline".into());
    }
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for line in text.lines() {
        let (sha, path) = line
            .split_once("  ./")
            .ok_or_else(|| format!("not a digest and a ./ path: {line:?}"))?;
        if sha.len() != 64
            || !sha
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err(format!("not a sha256: {line:?}"));
        }
        if path
            .split('/')
            .any(|c| c.is_empty() || c == "." || c == "..")
            || path.contains('\\')
        {
            return Err(format!("not a plain relative path: {path:?}"));
        }
        if !seen.insert(path.to_string()) {
            return Err(format!("listed twice: {path}"));
        }
        out.push(Listed {
            sha: sha.into(),
            path: path.into(),
        });
    }
    Ok(out)
}

/// The tree against its listing, both ways: every regular file but the
/// listing itself is listed, every listed path is a regular file with the
/// listed digest, and nothing is a link. Returns the payload's file count
/// and bytes.
pub fn check_tree(listed: &[Listed], files: &Files) -> Result<(usize, u64), String> {
    let names: BTreeSet<&str> = listed.iter().map(|l| l.path.as_str()).collect();
    for (path, bytes) in files {
        if bytes.is_none() {
            return Err(format!("{path}: not a regular file"));
        }
        if path != SUMS && !names.contains(path.as_str()) {
            return Err(format!("{path}: in the tree, not in the listing"));
        }
    }
    let mut total = 0u64;
    for l in listed {
        let Some(Some(bytes)) = files.get(&l.path) else {
            return Err(format!("{}: listed, not in the tree", l.path));
        };
        if sha256_hex(bytes) != l.sha {
            return Err(format!("{}: its digest is not the listed one", l.path));
        }
        total += bytes.len() as u64;
    }
    Ok((listed.len(), total))
}

/// The listing pinned by its digest, then the tree against it.
pub fn verify(files: &Files) -> Result<(usize, u64), String> {
    let Some(Some(sums)) = files.get(SUMS) else {
        return Err(format!("{SUMS}: missing"));
    };
    if sha256_hex(sums) != SUMS_SHA256 {
        return Err(format!("{SUMS}: its digest is not the pinned one"));
    }
    let text = std::str::from_utf8(sums).map_err(|_| format!("{SUMS}: not UTF-8"))?;
    check_tree(&parse_sums(text)?, files)
}

/// One of a session's six facts, as the usage companion records it.
#[derive(Debug, Clone, PartialEq)]
pub enum Fact {
    Count(u64),
    Usd(f64),
    Gap(String),
}

/// One agent session of a trial, in assignment order.
#[derive(Debug, Clone, PartialEq)]
pub struct Session {
    pub attempt_id: String,
    pub disposition: String,
    pub facts: Vec<Fact>,
}

/// A scored paid trial: one slot of the 16 × 6 × 5 grid.
#[derive(Debug, Clone, PartialEq)]
pub struct Trial {
    pub task: String,
    pub model: String,
    pub rep: u64,
    pub trial_id: String,
    pub attempt: String,
    pub pass: bool,
    pub sessions: Vec<Session>,
}

/// A retained paid leaf that is not in the scored population: a harness
/// error whose slot a later attempt scored.
#[derive(Debug, Clone, PartialEq)]
pub struct Unscored {
    pub task: String,
    pub model: String,
    pub rep: u64,
    pub trial_id: String,
    pub attempt: String,
    /// `None` when the leaf carries no usage companion.
    pub sessions: Option<Vec<Session>>,
    /// The scored trial that filled the same slot.
    pub replaced_by: String,
}

/// The reconciled run.
#[derive(Debug, Clone)]
pub struct Run {
    pub manifest: Value,
    pub tasks: Vec<String>,
    /// Scored trials in `paid.jsonl` order.
    pub scored: Vec<Trial>,
    /// Unscored leaves, by model order, task order, slot and trial id.
    pub unscored: Vec<Unscored>,
    /// The scored rows, parsed.
    pub rows: Vec<Value>,
    /// Paid attempt directories and their closing causes.
    pub attempts: BTreeMap<String, String>,
    /// Retained paid trial leaves.
    pub leaves: usize,
    /// Free control rows (never in any figure).
    pub controls: Vec<Value>,
    pub control_leaves: usize,
}

pub fn json(files: &Files, path: &str) -> Result<Value, String> {
    let Some(Some(bytes)) = files.get(path) else {
        return Err(format!("{path}: missing"));
    };
    serde_json::from_slice(bytes).map_err(|e| format!("{path}: {e}"))
}

pub fn jsonl(files: &Files, path: &str) -> Result<Vec<Value>, String> {
    let Some(Some(bytes)) = files.get(path) else {
        return Err(format!("{path}: missing"));
    };
    let text = std::str::from_utf8(bytes).map_err(|_| format!("{path}: not UTF-8"))?;
    if !text.ends_with('\n') {
        return Err(format!("{path}: unterminated"));
    }
    text.lines()
        .map(|l| serde_json::from_str(l).map_err(|e| format!("{path}: {e}")))
        .collect()
}

fn text<'a>(v: &'a Value, what: &str) -> Result<&'a str, String> {
    v.as_str().ok_or_else(|| format!("{what}: not a string"))
}

fn uint(v: &Value, what: &str) -> Result<u64, String> {
    v.as_u64().ok_or_else(|| format!("{what}: not an integer"))
}

/// A file bound by a metadata entry relative to `dir`: path, length, digest.
fn bound(files: &Files, dir: &str, entry: &Value) -> Result<(), String> {
    let name = text(&entry["path"], &format!("{dir}: bound path"))?;
    let Some(Some(bytes)) = files.get(&format!("{dir}/{name}")) else {
        return Err(format!("{dir}/{name}: bound, missing"));
    };
    if entry["length"].as_u64() != Some(bytes.len() as u64)
        || entry["sha256"].as_str() != Some(sha256_hex(bytes).as_str())
    {
        return Err(format!("{dir}/{name}: not the bytes its metadata binds"));
    }
    Ok(())
}

fn facts(v: &Value, what: &str) -> Result<Vec<Fact>, String> {
    let obj = v
        .as_object()
        .ok_or_else(|| format!("{what}: facts not an object"))?;
    if obj.len() != FIELDS.len() {
        return Err(format!("{what}: not the six facts"));
    }
    FIELDS
        .iter()
        .map(|field| {
            let f = &v[*field];
            match f["status"].as_str() {
                Some("present") if *field == "total_cost_usd" => match f["value"].as_f64() {
                    Some(x) if f["value"].is_number() && x.is_finite() && x >= 0.0 => {
                        Ok(Fact::Usd(x))
                    }
                    _ => Err(format!("{what}: {field} malformed")),
                },
                Some("present") => match f["value"].as_u64() {
                    Some(n) if n <= LIMIT => Ok(Fact::Count(n)),
                    _ => Err(format!("{what}: {field} malformed")),
                },
                Some("unavailable") => Ok(Fact::Gap(text(&f["reason"], field)?.to_string())),
                _ => Err(format!("{what}: {field} has no status")),
            }
        })
        .collect()
}

/// A leaf's usage companion against the row it claims: version, source,
/// trial, slot, profile, and one session per agent in assignment order.
fn sessions(usage: &Value, row: &Value, what: &str) -> Result<Vec<Session>, String> {
    if usage["version"] != 1 || usage["source"] != "via_brokkr_driver" {
        return Err(format!(
            "{what}: not a version-1 via_brokkr_driver companion"
        ));
    }
    if usage["trial_id"] != row["trial_id"] || usage["slot"] != row["provenance"]["matrix"] {
        return Err(format!("{what}: bound to another trial or slot"));
    }
    if usage["profile"] != row["provenance"]["agent"]["tool_surface"]["profile"] {
        return Err(format!("{what}: another profile"));
    }
    let agents = row["agent_exits"].as_array().map_or(0, Vec::len);
    let list = usage["sessions"]
        .as_array()
        .ok_or_else(|| format!("{what}: no sessions"))?;
    if list.len() != agents || agents == 0 {
        return Err(format!(
            "{what}: {} sessions for {agents} agents",
            list.len()
        ));
    }
    list.iter()
        .enumerate()
        .map(|(i, s)| {
            if s["agent"].as_u64() != Some(i as u64) {
                return Err(format!("{what}: sessions out of assignment order"));
            }
            Ok(Session {
                attempt_id: text(&s["attempt_id"], "attempt_id")?.to_string(),
                disposition: text(&s["disposition"], "disposition")?.to_string(),
                facts: facts(&s["facts"], what)?,
            })
        })
        .collect()
}

type Slot = (u64, u64, u64);

fn slot(row: &Value) -> Result<Slot, String> {
    let m = &row["provenance"]["matrix"];
    Ok((
        uint(&m["task_index"], "task_index")?,
        uint(&m["agent_index"], "agent_index")?,
        uint(&m["repetition_index"], "repetition_index")?,
    ))
}

/// Each driver attempt is owned by one session of one leaf.
fn own(owners: &mut BTreeSet<String>, sessions: &[Session]) -> Result<(), String> {
    for s in sessions {
        if !s.attempt_id.is_empty() && !owners.insert(s.attempt_id.clone()) {
            return Err(format!("driver attempt {} owned twice", s.attempt_id));
        }
    }
    Ok(())
}

/// The manifest's product and the cohort fixed before launch.
fn cohort(manifest: &Value) -> Result<Vec<String>, String> {
    if manifest["product_id"] != PRODUCT {
        return Err("manifest: not the designated product".into());
    }
    let tasks: Vec<String> = manifest["tasks"]
        .as_array()
        .ok_or("manifest: no tasks")?
        .iter()
        .map(|t| text(t, "task").map(String::from))
        .collect::<Result<_, _>>()?;
    let models: Vec<&str> = manifest["agents"]
        .as_array()
        .ok_or("manifest: no agents")?
        .iter()
        .map(|a| text(a, "agent"))
        .collect::<Result<_, _>>()?;
    if tasks.len() != TASKS || models != MODELS {
        return Err("manifest: not the cohort fixed before launch".into());
    }
    Ok(tasks)
}

/// Every retained paid leaf by trial id, and every paid attempt directory.
fn paid_tree(files: &Files) -> Result<(BTreeMap<String, String>, BTreeSet<String>), String> {
    let mut leaves: BTreeMap<String, String> = BTreeMap::new();
    let mut dirs: BTreeSet<String> = BTreeSet::new();
    for path in files.keys() {
        let parts: Vec<&str> = path.split('/').collect();
        if parts.first() == Some(&"paid") && parts.len() >= 3 {
            dirs.insert(parts[1].to_string());
        }
        if let ["paid", attempt, "trials", trial, _] = parts.as_slice() {
            let dir = format!("paid/{attempt}/trials/{trial}");
            if let Some(other) = leaves.insert(trial.to_string(), dir.clone())
                && other != dir
            {
                return Err(format!("trial {trial}: retained twice"));
            }
        }
    }
    Ok((leaves, dirs))
}

/// One scored row against its unique slot and its committed leaf.
fn scored_trial(
    files: &Files,
    tasks: &[String],
    leaves: &BTreeMap<String, String>,
    row: &Value,
) -> Result<(Slot, Trial), String> {
    let id = text(&row["trial_id"], "trial_id")?.to_string();
    let pass = match row["outcome"].as_str() {
        Some("pass") => true,
        Some("fail") => false,
        _ => return Err(format!("row {id}: not a scored outcome")),
    };
    let (t, a, r) = slot(row)?;
    if t as usize >= tasks.len() || a as usize >= MODELS.len() || r >= TRIALS {
        return Err(format!("row {id}: outside the grid"));
    }
    if row["task"] != tasks[t as usize] || row["agent"] != MODELS[a as usize] {
        return Err(format!("row {id}: its slot names another task or model"));
    }
    let attempt = text(&row["provenance"]["matrix"]["matrix_id"], "matrix_id")?.to_string();
    let leaf = format!("paid/{attempt}/trials/{id}");
    if leaves.get(&id) != Some(&leaf) {
        return Err(format!("row {id}: no committed leaf at {leaf}"));
    }
    if json(files, &format!("{leaf}/result.json"))? != *row {
        return Err(format!("row {id}: its leaf holds another row"));
    }
    let meta = json(files, &format!("{leaf}/metadata.json"))?;
    if meta["trial_id"] != id.as_str() {
        return Err(format!("{leaf}: metadata of another trial"));
    }
    for part in ["result", "diagnostics", "usage"] {
        bound(files, &leaf, &meta[part])?;
    }
    bound(files, &leaf, &meta["state"]["file"])?;
    let sessions = sessions(&json(files, &format!("{leaf}/usage.json"))?, row, &leaf)?;
    if let Some(s) = sessions.iter().find(|s| s.disposition != "completed") {
        return Err(format!("row {id}: a scored session is {}", s.disposition));
    }
    let trial = Trial {
        task: tasks[t as usize].clone(),
        model: MODELS[a as usize].to_string(),
        rep: r,
        trial_id: id,
        attempt,
        pass,
        sessions,
    };
    Ok(((t, a, r), trial))
}

/// A retained leaf outside the scored rows: a harness error whose slot a
/// scored row filled.
fn unscored_leaf(
    files: &Files,
    tasks: &[String],
    slots: &BTreeMap<Slot, String>,
    id: &str,
    leaf: &str,
) -> Result<Unscored, String> {
    let row = json(files, &format!("{leaf}/result.json"))?;
    if row["outcome"] != "harness_error" || row["trial_id"] != id {
        return Err(format!("{leaf}: unscored, and not a harness error"));
    }
    let (t, a, r) = slot(&row)?;
    if t as usize >= tasks.len()
        || a as usize >= MODELS.len()
        || row["task"] != tasks[t as usize]
        || row["agent"] != MODELS[a as usize]
    {
        return Err(format!("{leaf}: outside the grid"));
    }
    let replaced_by = slots
        .get(&(t, a, r))
        .ok_or_else(|| format!("{leaf}: its slot was never scored"))?
        .clone();
    let meta = json(files, &format!("{leaf}/metadata.json"))?;
    bound(files, leaf, &meta["result"])?;
    bound(files, leaf, &meta["diagnostics"])?;
    let sessions = if meta.get("usage").is_some() {
        bound(files, leaf, &meta["usage"])?;
        Some(sessions(
            &json(files, &format!("{leaf}/usage.json"))?,
            &row,
            leaf,
        )?)
    } else if files.contains_key(&format!("{leaf}/usage.json")) {
        return Err(format!("{leaf}: a usage file its metadata does not bind"));
    } else {
        None
    };
    Ok(Unscored {
        task: tasks[t as usize].clone(),
        model: MODELS[a as usize].to_string(),
        rep: r,
        trial_id: id.to_string(),
        attempt: leaf.split('/').nth(1).unwrap_or_default().to_string(),
        sessions,
        replaced_by,
    })
}

/// Every attempt directory against its record and closing, and every leaf
/// in it against the attempt's task, model and repetitions, as the
/// attempt's matrix commit binds it. Returns each attempt's closing cause.
fn attempts(
    files: &Files,
    leaves: &BTreeMap<String, String>,
    dirs: &BTreeSet<String>,
) -> Result<BTreeMap<String, String>, String> {
    let records: BTreeSet<String> = files
        .keys()
        .filter_map(|p| p.strip_prefix("attempts/"))
        .filter_map(|p| p.strip_suffix(".json"))
        .map(String::from)
        .collect();
    if &records != dirs {
        return Err("attempt records and paid directories differ".into());
    }
    let mut out = BTreeMap::new();
    for id in dirs {
        let record = json(files, &format!("attempts/{id}.json"))?;
        let closed = json(files, &format!("attempts/{id}.closed"))?;
        if record["attempt_id"] != id.as_str()
            || record["product_id"] != PRODUCT
            || closed["attempt_id"] != id.as_str()
        {
            return Err(format!("attempt {id}: record not bound to it"));
        }
        let dir = format!("paid/{id}");
        let matrix = json(files, &format!("{dir}/matrix.json"))?;
        bound(files, &dir, &matrix["plan"])?;
        let committed = matrix["metadata"].as_array().cloned().unwrap_or_default();
        for entry in &committed {
            bound(files, &dir, entry)?;
        }
        let mine: Vec<&String> = leaves
            .values()
            .filter(|d| d.split('/').nth(1) == Some(id.as_str()))
            .collect();
        if mine.len() != committed.len() {
            return Err(format!("attempt {id}: its matrix binds another leaf set"));
        }
        for leaf in mine {
            let row = json(files, &format!("{leaf}/result.json"))?;
            let (_, _, r) = slot(&row)?;
            let reps = record["repetitions"].as_array();
            if row["task"] != record["task"]
                || row["agent"] != record["agent"]
                || !reps.is_some_and(|reps| reps.contains(&Value::from(r)))
            {
                return Err(format!(
                    "{leaf}: not of its attempt's task, model and slots"
                ));
            }
        }
        out.insert(id.clone(), text(&closed["cause"], "cause")?.to_string());
    }
    Ok(out)
}

/// Reconcile the whole root: the manifest's product and cohort; every
/// scored row to one unique slot of the full grid and its committed leaf,
/// result and usage companion; every other paid leaf to a harness error
/// whose slot a scored row filled; each driver attempt to one session;
/// every attempt directory to its record and closing; and the free
/// controls, kept apart.
pub fn reconcile(files: &Files) -> Result<Run, String> {
    let manifest = json(files, "manifest.json")?;
    let tasks = cohort(&manifest)?;
    let (leaves, dirs) = paid_tree(files)?;
    let rows = jsonl(files, "paid.jsonl")?;
    let mut slots: BTreeMap<Slot, String> = BTreeMap::new();
    let mut owners = BTreeSet::new();
    let mut scored = Vec::new();
    for row in &rows {
        let (key, trial) = scored_trial(files, &tasks, &leaves, row)?;
        if let Some(other) = slots.insert(key, trial.trial_id.clone()) {
            return Err(format!(
                "row {}: slot {key:?} already scored by {other}",
                trial.trial_id
            ));
        }
        own(&mut owners, &trial.sessions)?;
        scored.push(trial);
    }
    let grid = tasks.len() * MODELS.len() * TRIALS as usize;
    if slots.len() != grid {
        return Err(format!("{} scored slots, not {grid}", slots.len()));
    }
    let ids: BTreeSet<&str> = scored.iter().map(|t| t.trial_id.as_str()).collect();
    let mut unscored = Vec::new();
    for (id, leaf) in &leaves {
        if !ids.contains(id.as_str()) {
            let u = unscored_leaf(files, &tasks, &slots, id, leaf)?;
            own(&mut owners, u.sessions.as_deref().unwrap_or_default())?;
            unscored.push(u);
        }
    }
    unscored.sort_by_key(|u| {
        (
            MODELS.iter().position(|m| *m == u.model),
            tasks.iter().position(|t| *t == u.task),
            u.rep,
            u.trial_id.clone(),
        )
    });
    let attempts = attempts(files, &leaves, &dirs)?;
    let controls = jsonl(files, "controls.jsonl")?;
    let control_leaves = files
        .keys()
        .filter(|p| p.starts_with("controls/") && p.ends_with("/result.json"))
        .count();
    Ok(Run {
        manifest,
        tasks,
        scored,
        unscored,
        rows,
        attempts,
        leaves: leaves.len(),
        controls,
        control_leaves,
    })
}
