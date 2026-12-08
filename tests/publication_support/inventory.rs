//! A committed evidence directory against its `published.sha256`: the
//! listing's grammar, and every regular file both ways by length and
//! digest. What a listed file means relative to its sealed artifact is each
//! suite's own rule.
#![allow(dead_code)] // compiled per test binary; not every suite uses every helper

use std::collections::BTreeMap;
use std::path::Path;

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

/// Every entry of a committed directory, relative to the repository: a
/// regular file by its bytes, anything else (a symlink, a directory) as
/// `None`.
pub fn read_dir_at(dir: &str) -> BTreeMap<String, Option<Vec<u8>>> {
    let mut out = BTreeMap::new();
    for item in std::fs::read_dir(root().join(dir)).unwrap() {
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
