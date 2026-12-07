//! The staged evidence of run `collect-v4-20261206T173114Z-2242409`: its
//! inventory, its relation to the completion index, the frozen pair the
//! manifest names and the ordered sample listing (#487, deliverable 5).
//! File-only: every check reads committed bytes.

use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

pub const DIR: &str = "docs/evals/v4-2026-12-06";

/// sha256 of `published.sha256` as staged: a listing cannot carry its own
/// digest, so it is pinned here.
pub const INVENTORY_SHA: &str = "4a8e5e35a36ac191184b7bbfac6f3b2721dee30c78019d4870dafe34431fd0f7";

/// The frozen pair (0132 §10; the freeze record of #436).
pub const FROZEN_PROTOCOL_V4_SHA: &str =
    "c52d5d544eecffa96a8aa9bf286ba0de47a762938f095bd6b49979053f69f504";
pub const FROZEN_LOCK_V5_SHA: &str =
    "814495a76aafdea4f4f54fd3d7b8747273661bc6f27651c2fe34b01365f4e950";
pub const FREEZE_COMMIT: &str = "321f0445a2e3dcc3db62bedb3250be44da599396";

/// The eleven artifacts the completion index names.
pub const SEALED: [&str; 11] = [
    "chunks.json",
    "footprint.json",
    "host.json",
    "launches.json",
    "manifest.json",
    "report-api.json",
    "report-cost.json",
    "report-testexec.json",
    "report-waits.json",
    "report.json",
    "reproduce.txt",
];

/// The three sealed files whose committed copy writes the host's landing
/// directory as `{landing}`, with the number of places the receipt states.
pub const REDACTED: [(&str, usize); 3] = [
    ("chunks.json", 1734),
    ("launches.json", 114),
    ("reproduce.txt", 10),
];

pub fn sha256_hex(bytes: &[u8]) -> String {
    ring::digest::digest(&ring::digest::SHA256, bytes)
        .as_ref()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

pub fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// One line of `published.sha256`: digest, length, name and its relation.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub sha: String,
    pub len: u64,
    pub name: String,
    pub relation: String,
}

pub fn parse_inventory(text: &str) -> Result<Vec<Entry>, String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let (head, relation) = line
            .split_once("  # ")
            .ok_or_else(|| format!("no relation: {line}"))?;
        let mut f = head.split_whitespace();
        let (Some(sha), Some(len), Some(name), None) = (f.next(), f.next(), f.next(), f.next())
        else {
            return Err(format!("not digest, length and name: {line}"));
        };
        if sha.len() != 64 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!("not a sha256: {line}"));
        }
        if name.contains('/') || name.starts_with('.') {
            return Err(format!("not a simple name: {name}"));
        }
        if out.iter().any(|e: &Entry| e.name == name) {
            return Err(format!("listed twice: {name}"));
        }
        out.push(Entry {
            sha: sha.into(),
            len: len.parse().map_err(|_| format!("length: {line}"))?,
            name: name.into(),
            relation: relation.into(),
        });
    }
    if !text.ends_with('\n') {
        return Err("the inventory does not end with a newline".into());
    }
    Ok(out)
}

/// The directory's regular files against the inventory, both ways, by
/// length and digest. `files` maps a name to its bytes, or to `None` for an
/// entry that is not a regular file (a symlink or a directory).
pub fn check_inventory(
    entries: &[Entry],
    files: &BTreeMap<String, Option<Vec<u8>>>,
) -> Result<(), String> {
    for (name, bytes) in files {
        if bytes.is_none() {
            return Err(format!("{name}: not a regular file"));
        }
        if name != "published.sha256" && !entries.iter().any(|e| &e.name == name) {
            return Err(format!("{name}: in the directory, not in the inventory"));
        }
    }
    for e in entries {
        let Some(Some(bytes)) = files.get(&e.name) else {
            return Err(format!("{}: listed, not in the directory", e.name));
        };
        if bytes.len() as u64 != e.len {
            return Err(format!(
                "{}: {} bytes, listed as {}",
                e.name,
                bytes.len(),
                e.len
            ));
        }
        if sha256_hex(bytes) != e.sha {
            return Err(format!("{}: its digest is not the listed one", e.name));
        }
    }
    Ok(())
}

pub fn read_dir() -> BTreeMap<String, Option<Vec<u8>>> {
    let mut out = BTreeMap::new();
    for item in std::fs::read_dir(root().join(DIR)).unwrap() {
        let item = item.unwrap();
        let kind = std::fs::symlink_metadata(item.path()).unwrap().file_type();
        let name = item.file_name().into_string().unwrap();
        out.insert(
            name,
            kind.is_file().then(|| std::fs::read(item.path()).unwrap()),
        );
    }
    out
}

/// Each sealed entry against `index.json`: the eight unchanged files by
/// digest and length; the three redacted ones by the sealed digest their
/// relation names, the count of `{landing}`, and one landing length that
/// accounts for every byte of difference in all three.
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
    let sealed: Vec<&Entry> = entries
        .iter()
        .filter(|e| e.relation.starts_with("sealed"))
        .collect();
    let sealed_names: Vec<&str> = sealed.iter().map(|e| e.name.as_str()).collect();
    if sealed_names != SEALED {
        return Err(format!("the inventory calls {sealed_names:?} sealed"));
    }
    for e in entries.iter().filter(|e| !e.relation.starts_with("sealed")) {
        if e.relation != "not a sealed artifact" && e.relation != "derived, not sealed" {
            return Err(format!("{}: relation {:?}", e.name, e.relation));
        }
    }
    let mut landing = None;
    for e in sealed {
        let pin = &artifacts[&e.name];
        let (sha, len) = (pin[0].as_str().unwrap_or(""), pin[1].as_u64().unwrap_or(0));
        let redacted = REDACTED.iter().find(|(n, _)| *n == e.name);
        match redacted {
            None => {
                if e.relation != "sealed bytes" || e.sha != sha || e.len != len {
                    return Err(format!("{}: not the sealed bytes", e.name));
                }
            }
            Some((_, count)) => {
                let want = format!(
                    "sealed {sha} with {count} occurrences of the host's landing directory written as {{landing}}"
                );
                if e.relation != want {
                    return Err(format!("{}: relation {:?}", e.name, e.relation));
                }
                let text = String::from_utf8(files[&e.name].clone().unwrap()).unwrap();
                if text.matches("{landing}").count() != *count {
                    return Err(format!("{}: not {count} placeholders", e.name));
                }
                let grown = len.checked_sub(e.len).ok_or("shorter sealed copy")?;
                let per = 9 + grown as usize / *count;
                if !(grown as usize).is_multiple_of(*count) || *landing.get_or_insert(per) != per {
                    return Err(format!("{}: no one landing length explains it", e.name));
                }
            }
        }
    }
    landing.ok_or_else(|| "no redacted file".into())
}

/// `samples.sha256` against the manifest's chunks: one line per chunk, in
/// plan order, each `chunks/<coordinate>/samples.jsonl`. Returns the summed
/// byte count.
pub fn check_samples(text: &str, manifest: &Value) -> Result<u64, String> {
    let chunks: Vec<&str> = manifest["chunks"]
        .as_array()
        .ok_or("no chunks")?
        .iter()
        .map(|c| c.as_str().unwrap_or(""))
        .collect();
    let lines: Vec<&str> = text.lines().collect();
    if lines.len() != chunks.len() {
        return Err(format!("{} lines for {} chunks", lines.len(), chunks.len()));
    }
    let mut bytes = 0;
    for (line, chunk) in lines.iter().zip(&chunks) {
        let mut f = line.split_whitespace();
        let (Some(sha), Some(len), Some(path), None) = (f.next(), f.next(), f.next(), f.next())
        else {
            return Err(format!("malformed: {line}"));
        };
        if sha.len() != 64 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!("not a sha256: {line}"));
        }
        if path != format!("chunks/{chunk}/samples.jsonl") {
            return Err(format!("{path} where {chunk} is planned"));
        }
        bytes += len.parse::<u64>().map_err(|_| format!("length: {line}"))?;
    }
    Ok(bytes)
}

fn json(name: &str) -> Value {
    serde_json::from_slice(&std::fs::read(root().join(DIR).join(name)).unwrap()).unwrap()
}

#[test]
fn every_committed_evidence_file_matches_its_inventory_line() {
    let files = read_dir();
    let inventory = files["published.sha256"].clone().unwrap();
    assert_eq!(sha256_hex(&inventory), INVENTORY_SHA);
    let entries = parse_inventory(std::str::from_utf8(&inventory).unwrap()).unwrap();
    assert_eq!(entries.len(), 13);
    check_inventory(&entries, &files).unwrap();
    // The directory holds those thirteen files and the listing, nothing else.
    assert_eq!(files.len(), 14);
}

#[test]
fn every_sealed_entry_matches_the_completion_index() {
    let files = read_dir();
    let entries =
        parse_inventory(std::str::from_utf8(files["published.sha256"].as_ref().unwrap()).unwrap())
            .unwrap();
    let index = json("index.json");
    assert_eq!(index["run_id"], "collect-v4-20261206T173114Z-2242409");
    let landing = check_sealed(&entries, &index, &files).unwrap();
    // One landing directory, the same length in all three files; its path
    // is not committed.
    assert_eq!(landing, 55);
}

#[test]
fn the_manifest_names_the_frozen_pair_the_active_files_have_and_a_clean_candidate() {
    let m = json("manifest.json");
    let protocol = std::fs::read(root().join("docs/evals/protocol.json")).unwrap();
    let lock = std::fs::read(root().join("docs/evals/sources.lock.json")).unwrap();
    assert_eq!(sha256_hex(&protocol), FROZEN_PROTOCOL_V4_SHA);
    assert_eq!(sha256_hex(&lock), FROZEN_LOCK_V5_SHA);
    assert_eq!(m["protocol_sha256"], FROZEN_PROTOCOL_V4_SHA);
    assert_eq!(m["sources_sha256"], FROZEN_LOCK_V5_SHA);
    assert_eq!(m["protocol_id"], "fair-mail-comparison-v4");
    assert_eq!(m["protocol_status"], "frozen");
    assert_eq!(m["candidate_commit"], FREEZE_COMMIT);
    assert_eq!(m["candidate_dirty"], false);
    assert_eq!(m["mode"], "collect");
    assert_eq!(m["run_id"], "collect-v4-20261206T173114Z-2242409");
    let p: Value = serde_json::from_slice(&protocol).unwrap();
    assert_eq!(p["status"], "frozen");
    assert_eq!(p["unresolved"], serde_json::json!([]));
    // Every report envelope names the same run and protocol.
    for name in [
        "report.json",
        "report-api.json",
        "report-cost.json",
        "report-testexec.json",
        "report-waits.json",
    ] {
        let r = json(name);
        assert_eq!(r["run_id"], m["run_id"], "{name}");
        assert_eq!(r["protocol_id"], m["protocol_id"], "{name}");
        assert_eq!(r["protocol_sha256"], m["protocol_sha256"], "{name}");
    }
    assert_eq!(json("footprint.json")["protocol_id"], m["protocol_id"]);
    // chunks.json is the plan, in order, every chunk sealed with a clean scope.
    let chunks = json("chunks.json");
    let coords: Vec<&Value> = chunks
        .as_array()
        .unwrap()
        .iter()
        .map(|c| &c["coordinate"])
        .collect();
    let plan: Vec<&Value> = m["chunks"].as_array().unwrap().iter().collect();
    assert_eq!(coords, plan);
    assert_eq!(plan.len(), 264);
    assert!(
        chunks
            .as_array()
            .unwrap()
            .iter()
            .all(|c| c["scope_clean"] == true)
    );
    assert!(
        chunks
            .as_array()
            .unwrap()
            .iter()
            .all(|c| c["exit"] == 0 || c["exit"] == 1)
    );
}

#[test]
fn samples_sha256_lists_exactly_the_manifest_chunks_in_order() {
    let text = std::fs::read_to_string(root().join(DIR).join("samples.sha256")).unwrap();
    let m = json("manifest.json");
    // The receipt's total: 264 files, 236,183,123 bytes.
    assert_eq!(check_samples(&text, &m).unwrap(), 236_183_123);
}

#[test]
fn a_missing_surplus_changed_or_reordered_file_is_refused() {
    let files = read_dir();
    let text = String::from_utf8(files["published.sha256"].clone().unwrap()).unwrap();
    let entries = parse_inventory(&text).unwrap();
    let index = json("index.json");
    // A missing file.
    let mut f = files.clone();
    f.remove("host.json");
    assert!(
        check_inventory(&entries, &f)
            .unwrap_err()
            .contains("not in the directory")
    );
    // A surplus file, and a symlink or directory in its place.
    let mut f = files.clone();
    f.insert("extra.json".into(), Some(b"{}".to_vec()));
    assert!(
        check_inventory(&entries, &f)
            .unwrap_err()
            .contains("not in the inventory")
    );
    let mut f = files.clone();
    f.insert("host.json".into(), None);
    assert!(
        check_inventory(&entries, &f)
            .unwrap_err()
            .contains("not a regular file")
    );
    // A changed byte, same length.
    let mut f = files.clone();
    let mut b = f["host.json"].clone().unwrap();
    b[3] ^= 1;
    f.insert("host.json".into(), Some(b));
    assert!(
        check_inventory(&entries, &f)
            .unwrap_err()
            .contains("digest")
    );
    // A nested or doubled entry.
    assert!(parse_inventory(&text.replace("  host.json", "  sub/host.json")).is_err());
    let doubled = format!("{text}{}", text.lines().next().unwrap().to_owned() + "\n");
    assert!(parse_inventory(&doubled).unwrap_err().contains("twice"));
    // A sealed entry whose relation drops its sealed digest, or one count wrong.
    let mut e = entries.clone();
    e[0].relation = e[0].relation.replace("1734", "1733");
    assert!(check_sealed(&e, &index, &files).is_err());
    let mut e = entries.clone();
    e[1].relation = "not a sealed artifact".into();
    assert!(check_sealed(&e, &index, &files).is_err());
    // The sample listing reordered, cut or pointing elsewhere.
    let samples = std::fs::read_to_string(root().join(DIR).join("samples.sha256")).unwrap();
    let m = json("manifest.json");
    let mut lines: Vec<&str> = samples.lines().collect();
    lines.swap(0, 1);
    assert!(check_samples(&lines.join("\n"), &m).is_err());
    let cut: Vec<&str> = samples.lines().skip(1).collect();
    assert!(check_samples(&cut.join("\n"), &m).is_err());
    assert!(check_samples(&samples.replacen("chunks/", "chunk/", 1), &m).is_err());
}
