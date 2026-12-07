//! The staged evidence of run `collect-20261206T233031Z-1907890` (#491,
//! deliverable 5): its inventory, the manifest against the completion
//! index, the frozen protocol v3 and lock v4 the manifest names, the sample
//! listing, and what can be proved of `report.json` without the host's
//! landing directory. File-only: every check reads committed bytes. The
//! sealed report's bytes and the raw samples are not in the repository, so
//! nothing here rehashes them.

use serde_json::Value;
use std::collections::BTreeMap;

pub use crate::inventory::{Entry, check_inventory, parse_inventory, root, sha256_hex};

pub const DIR: &str = "docs/evals/v3-2026-12-07";

/// sha256 of `published.sha256` as staged: a listing cannot carry its own
/// digest, so it is pinned here.
pub const INVENTORY_SHA: &str = "9808bf7e9762d443568ac414a9fe02900c9d387f4b98c695c9e85a53425a5719";

/// The frozen pair protocol v3 collects from (0132 §1.4; the freeze record
/// of 0130): the bytes under `docs/evals/history/`.
pub const PROTOCOL_V3: &str = "docs/evals/history/2026-11-07-protocol.v3.json";
pub const LOCK_V4: &str = "docs/evals/history/2026-11-07-sources.lock.v4.json";
pub const FROZEN_PROTOCOL_V3_SHA: &str =
    "229babaac849ae832ecb1a9f8ec742c970d0f36edc9d26d4ff9bb9c3c0d7224e";
pub const FROZEN_LOCK_V4_SHA: &str =
    "ed201599dd57441cbcf0c7e66e7c82a56dd217ef683b7bf4e72ae7ce9d3a04b1";
/// The candidate the run collected: main at #485 (#437's artifact bound).
pub const CANDIDATE: &str = "7cb9fdd9210e373b64815e1b3511688e27142d23";

/// The three artifacts the completion index names.
pub const SEALED: [&str; 3] = ["manifest.json", "report.json", "samples.jsonl"];

/// The placeholder for the host's landing directory, and the number of
/// places the receipt says `report.json` carries it.
pub const LANDING: &str = "{landing}";
pub const REPORT_PLACEHOLDERS: usize = 270;

pub fn read_dir() -> BTreeMap<String, Option<Vec<u8>>> {
    crate::inventory::read_dir_at(DIR)
}

pub fn json(name: &str) -> Value {
    serde_json::from_slice(&std::fs::read(root().join(DIR).join(name)).unwrap()).unwrap()
}

/// What the committed inventory says against the completion index, and
/// what the committed report can show of its relation to the sealed one.
/// Returns the length of the landing directory every placeholder stands
/// for, the one whole number that accounts for every byte of difference.
pub fn check_sealed(
    entries: &[Entry],
    index: &Value,
    files: &BTreeMap<String, Option<Vec<u8>>>,
) -> Result<usize, String> {
    let artifacts = index["artifacts"]
        .as_object()
        .ok_or("index.json has no artifacts")?;
    let names: Vec<&str> = artifacts.keys().map(String::as_str).collect();
    if names != SEALED {
        return Err(format!("the index names {names:?}"));
    }
    let pin = |name: &str| -> (String, u64) {
        let p = &artifacts[name];
        (
            p[0].as_str().unwrap_or("").to_owned(),
            p[1].as_u64().unwrap_or(0),
        )
    };
    let by_name = |name: &str| entries.iter().find(|e| e.name == name);
    // Every entry carries one of the four relations the staging wrote.
    for e in entries {
        let ok = match e.name.as_str() {
            "manifest.json" => e.relation == "sealed bytes",
            "report.json" => e.relation.starts_with("sealed "),
            _ => e.relation == "not a sealed artifact",
        };
        if !ok {
            return Err(format!("{}: relation {:?}", e.name, e.relation));
        }
    }
    // The manifest is the sealed bytes.
    let m = by_name("manifest.json").ok_or("no manifest.json entry")?;
    let (sha, len) = pin("manifest.json");
    if m.sha != sha || m.len != len {
        return Err("manifest.json: not the sealed bytes".into());
    }
    // The report: the committed bytes are the listed ones (check_inventory),
    // the sealed digest the relation names is the index's, and the
    // difference in length is one whole landing directory per placeholder.
    let r = by_name("report.json").ok_or("no report.json entry")?;
    let (sha, sealed_len) = pin("report.json");
    let want = format!(
        "sealed {sha} with {REPORT_PLACEHOLDERS} occurrences of the host's landing directory written as {LANDING}"
    );
    if r.relation != want {
        return Err(format!("report.json: relation {:?}", r.relation));
    }
    let bytes = files
        .get("report.json")
        .and_then(Option::as_ref)
        .ok_or("report.json is not committed")?;
    if bytes.len() as u64 != r.len {
        return Err("report.json: not the listed length".into());
    }
    let text = std::str::from_utf8(bytes).map_err(|_| "report.json is not UTF-8")?;
    let count = text.matches(LANDING).count();
    if count != REPORT_PLACEHOLDERS {
        return Err(format!("report.json: {count} placeholders"));
    }
    let grown = sealed_len
        .checked_sub(r.len)
        .ok_or("report.json: the sealed copy is not longer")? as usize;
    if !grown.is_multiple_of(REPORT_PLACEHOLDERS) {
        return Err(format!(
            "report.json: {grown} bytes is no whole directory per placeholder"
        ));
    }
    Ok(LANDING.len() + grown / REPORT_PLACEHOLDERS)
}

/// `samples.sha256` against the index: one line, the samples' name, digest
/// and byte count. Returns the byte count.
pub fn check_samples(text: &str, index: &Value) -> Result<u64, String> {
    let pin = &index["artifacts"]["samples.jsonl"];
    let (sha, len) = (pin[0].as_str().unwrap_or(""), pin[1].as_u64().unwrap_or(0));
    let lines: Vec<&str> = text.lines().collect();
    if lines.len() != 1 || !text.ends_with('\n') {
        return Err(format!("{} lines", lines.len()));
    }
    let mut f = lines[0].split_whitespace();
    let (Some(s), Some(l), Some(name), None) = (f.next(), f.next(), f.next(), f.next()) else {
        return Err(format!("malformed: {}", lines[0]));
    };
    if name != "samples.jsonl" {
        return Err(format!("{name} is not samples.jsonl"));
    }
    if s != sha {
        return Err("not the index's samples digest".into());
    }
    let l: u64 = l.parse().map_err(|_| "length")?;
    if l != len {
        return Err(format!("{l} bytes where the index has {len}"));
    }
    Ok(l)
}

#[test]
fn every_committed_evidence_file_matches_its_inventory_line() {
    let files = read_dir();
    let inventory = files["published.sha256"].clone().unwrap();
    assert_eq!(sha256_hex(&inventory), INVENTORY_SHA);
    let entries = parse_inventory(std::str::from_utf8(&inventory).unwrap()).unwrap();
    let names: Vec<&str> = entries.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "index.json",
            "manifest.json",
            "report.json",
            "reproduce.txt",
            "samples.sha256",
        ]
    );
    // Those five and the listing itself, nothing else: the raw samples
    // are not committed.
    check_inventory(&entries, &files).unwrap();
    assert!(!files.contains_key("samples.jsonl"));
    assert_eq!(files.len(), 6);
}

#[test]
fn the_manifest_and_report_match_the_completion_index_as_far_as_the_committed_bytes_allow() {
    let files = read_dir();
    let entries =
        parse_inventory(std::str::from_utf8(files["published.sha256"].as_ref().unwrap()).unwrap())
            .unwrap();
    let index = json("index.json");
    assert_eq!(index["index_version"], 1);
    assert_eq!(index["run_id"], "collect-20261206T233031Z-1907890");
    // The manifest, by its own bytes against the index.
    let manifest = files["manifest.json"].as_ref().unwrap();
    assert_eq!(
        index["artifacts"]["manifest.json"],
        serde_json::json!([sha256_hex(manifest), manifest.len()])
    );
    // The report: committed digest and length as listed, sealed digest as
    // the index's, 270 placeholders, and 12,420 = 270 × 46 bytes more
    // sealed than committed. That is what "270 replacements of one
    // directory and nothing else" requires; it is consistency with the
    // receipt's substitution, not a rebuild of the sealed bytes.
    let report = files["report.json"].as_ref().unwrap();
    let r = entries.iter().find(|e| e.name == "report.json").unwrap();
    assert_eq!(
        (sha256_hex(report), report.len() as u64),
        (r.sha.clone(), r.len)
    );
    assert_eq!(r.len, 1_098_199);
    assert_eq!(index["artifacts"]["report.json"][1], 1_110_619);
    assert_eq!(1_110_619 - 1_098_199, 12_420);
    assert_eq!(12_420, REPORT_PLACEHOLDERS * 46);
    let landing = check_sealed(&entries, &index, &files).unwrap();
    assert_eq!(landing, LANDING.len() + 46);
    // The report and the manifest name the same run and protocol.
    let rep = json("report.json");
    let man = json("manifest.json");
    assert_eq!(rep["run_id"], man["run_id"]);
    assert_eq!(rep["protocol_id"], man["protocol_id"]);
    assert_eq!(rep["protocol_sha256"], man["protocol_sha256"]);
    assert_eq!(rep["mode"], man["mode"]);
}

#[test]
fn the_manifest_names_the_frozen_v3_pair_the_history_files_have_and_a_clean_candidate() {
    let m = json("manifest.json");
    let protocol = std::fs::read(root().join(PROTOCOL_V3)).unwrap();
    let lock = std::fs::read(root().join(LOCK_V4)).unwrap();
    assert_eq!(sha256_hex(&protocol), FROZEN_PROTOCOL_V3_SHA);
    assert_eq!(sha256_hex(&lock), FROZEN_LOCK_V4_SHA);
    assert_eq!(m["protocol_sha256"], FROZEN_PROTOCOL_V3_SHA);
    assert_eq!(m["sources_sha256"], FROZEN_LOCK_V4_SHA);
    assert_eq!(m["protocol_id"], "fair-mail-comparison-v3");
    assert_eq!(m["candidate_commit"], CANDIDATE);
    assert_eq!(m["candidate_dirty"], false);
    assert_eq!(m["mode"], "collect");
    let p: Value = serde_json::from_slice(&protocol).unwrap();
    assert_eq!(p["id"], m["protocol_id"]);
    assert_eq!(p["status"], "frozen");
    assert_eq!(p["unresolved"], serde_json::json!([]));
    let l: Value = serde_json::from_slice(&lock).unwrap();
    assert_eq!(l["lock_version"], 4);
}

#[test]
fn samples_sha256_names_the_index_samples_digest_and_size() {
    let text = std::fs::read_to_string(root().join(DIR).join("samples.sha256")).unwrap();
    let index = json("index.json");
    // The receipt's size: 675,791,667 bytes.
    assert_eq!(check_samples(&text, &index).unwrap(), 675_791_667);
}

#[test]
fn a_missing_surplus_changed_or_mislabelled_file_is_refused() {
    let files = read_dir();
    let text = String::from_utf8(files["published.sha256"].clone().unwrap()).unwrap();
    let entries = parse_inventory(&text).unwrap();
    let committed = entries.clone();
    let index = json("index.json");
    let mut f = files.clone();
    f.remove("reproduce.txt");
    assert!(
        check_inventory(&committed, &f)
            .unwrap_err()
            .contains("not in the directory")
    );
    let mut f = files.clone();
    f.insert("extra.json".into(), Some(b"{}".to_vec()));
    assert!(
        check_inventory(&committed, &f)
            .unwrap_err()
            .contains("not in the inventory")
    );
    let mut f = files.clone();
    f.insert("index.json".into(), None);
    assert!(
        check_inventory(&committed, &f)
            .unwrap_err()
            .contains("not a regular file")
    );
    let mut f = files.clone();
    let mut b = f["manifest.json"].clone().unwrap();
    b[3] ^= 1;
    f.insert("manifest.json".into(), Some(b));
    assert!(
        check_inventory(&committed, &f)
            .unwrap_err()
            .contains("digest")
    );
    // A malformed or doubled line.
    assert!(parse_inventory(&text.replace("  # not a sealed", " not a sealed")).is_err());
    let doubled = format!("{text}{}\n", text.lines().next().unwrap());
    assert!(parse_inventory(&doubled).unwrap_err().contains("twice"));
    assert!(parse_inventory(&text.replace("  index.json", "  sub/index.json")).is_err());
    // The report's relation with another count or digest, a placeholder
    // more or fewer, and a sealed length no whole directory explains.
    let mut e = entries.clone();
    e[2].relation = e[2].relation.replace("270", "269");
    assert!(check_sealed(&e, &index, &files).is_err());
    let mut e = entries.clone();
    e[2].relation = e[2].relation.replace("402046be", "402046bf");
    assert!(check_sealed(&e, &index, &files).is_err());
    let mut e = entries.clone();
    e[1].relation = "not a sealed artifact".into();
    assert!(check_sealed(&e, &index, &files).is_err());
    let mut f = files.clone();
    let r = String::from_utf8(f["report.json"].clone().unwrap()).unwrap();
    f.insert(
        "report.json".into(),
        Some(r.replacen(LANDING, "{landin}", 1).into_bytes()),
    );
    let mut e = entries.clone();
    e[2].len -= 1;
    assert!(check_sealed(&e, &index, &f).unwrap_err().contains("269"));
    let mut i = index.clone();
    i["artifacts"]["report.json"][1] = serde_json::json!(1_110_620);
    assert!(
        check_sealed(&entries, &i, &files)
            .unwrap_err()
            .contains("whole directory")
    );
    let mut i = index.clone();
    i["artifacts"]["manifest.json"][1] = serde_json::json!(1);
    assert!(check_sealed(&entries, &i, &files).is_err());
    // The sample listing with another digest, size or name.
    let samples = std::fs::read_to_string(root().join(DIR).join("samples.sha256")).unwrap();
    assert!(check_samples(&samples.replacen("7b94", "7b95", 1), &index).is_err());
    assert!(check_samples(&samples.replace("675791667", "675791666"), &index).is_err());
    assert!(check_samples(&samples.replace("samples.jsonl", "samples.json"), &index).is_err());
    assert!(check_samples(&format!("{samples}{samples}"), &index).is_err());
}
