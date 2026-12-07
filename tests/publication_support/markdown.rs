//! Markdown tables for the publication suites, and the byte-for-byte
//! comparison of a committed page with its derivation.
#![allow(dead_code)] // compiled per test binary; not every suite uses every helper

use std::fmt::Write;

use crate::inventory::root;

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

/// The committed page against the derivation, byte for byte. On a
/// difference the derived page is written under Cargo's per-test scratch
/// directory (never into the repository) and the first differing line is
/// named.
pub fn same(path: &str, derived: &str) -> Result<(), String> {
    let committed = std::fs::read_to_string(root().join(path)).unwrap_or_default();
    compare(path, &committed, derived).inspect_err(|_| {
        let out = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(path.rsplit('/').next().unwrap());
        std::fs::write(&out, derived).unwrap();
        eprintln!("the derived page is {}", out.display());
    })
}

/// Byte equality, naming the first differing line.
pub fn compare(path: &str, committed: &str, derived: &str) -> Result<(), String> {
    if committed == derived {
        return Ok(());
    }
    let line = committed
        .lines()
        .zip(derived.lines())
        .position(|(a, b)| a != b)
        .unwrap_or_else(|| committed.lines().count().min(derived.lines().count()));
    Err(format!(
        "{path} differs from the derivation at line {}: committed {:?}, derived {:?}",
        line + 1,
        committed.lines().nth(line),
        derived.lines().nth(line),
    ))
}
