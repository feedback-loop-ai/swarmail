//! Every link on the page, the derived blocks' included, resolves to a
//! regular file of the checkout and, when it names a fragment, to exactly
//! one heading of that file; every command block is the cited record's own.

use std::path::{Component, Path, PathBuf};

use crate::page::{CHECK, PAGE, read, root, template_of, unfenced};

/// The directory links on the page are relative to.
const DIR: &str = "docs";

/// One inline link: its label and destination.
#[derive(Debug, PartialEq)]
pub struct Link {
    pub label: String,
    pub dest: String,
}

/// The page's inline links, outside command blocks. Only `[label](dest)`
/// to a repository path is read; every other link form is refused, so a
/// link cannot pass in a form this check does not resolve.
pub fn links(text: &str) -> Result<Vec<Link>, String> {
    let mut out = Vec::new();
    for line in unfenced(text) {
        for refused in ["![", "](<", "<a ", "href=", "<http", "]["] {
            if line.contains(refused) {
                return Err(format!("an unhandled link form {refused:?}: {line}"));
            }
        }
        let mut rest = line;
        while let Some(at) = rest.find("](") {
            let open = rest[..at]
                .rfind('[')
                .ok_or_else(|| format!("a link without its label: {line}"))?;
            let close = rest[at + 2..]
                .find(')')
                .ok_or_else(|| format!("an unclosed link: {line}"))?;
            let dest = &rest[at + 2..at + 2 + close];
            if dest.contains(':') || dest.starts_with('/') || dest.contains(' ') || dest.is_empty()
            {
                return Err(format!("not a repository path: {dest}"));
            }
            out.push(Link {
                label: rest[open + 1..at].to_owned(),
                dest: dest.to_owned(),
            });
            rest = &rest[at + 2 + close + 1..];
        }
    }
    Ok(out)
}

/// A line as a reader sees it: each link replaced by its label.
pub fn visible(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(at) = rest.find("](") {
        let Some(close) = rest[at..].find(')') else {
            break;
        };
        out.push_str(&rest[..at]);
        rest = &rest[at + close + 1..];
    }
    out.push_str(rest);
    out.replace('[', "")
}

/// A destination as a repository path, from the page's directory, and its
/// fragment. Refuses a path that leaves the checkout.
pub fn resolve(dest: &str) -> Result<(String, Option<String>), String> {
    let (path, fragment) = match dest.split_once('#') {
        Some((p, f)) => (p, Some(f.to_owned())),
        None => (dest, None),
    };
    let mut parts: Vec<String> = DIR.split('/').map(String::from).collect();
    for c in Path::new(path).components() {
        match c {
            Component::Normal(x) => parts.push(x.to_string_lossy().into_owned()),
            Component::ParentDir => {
                parts
                    .pop()
                    .ok_or_else(|| format!("{dest}: leaves the checkout"))?;
            }
            Component::CurDir => {}
            _ => return Err(format!("{dest}: not a relative path")),
        }
    }
    if parts.is_empty() {
        return Err(format!("{dest}: the checkout itself"));
    }
    Ok((parts.join("/"), fragment))
}

/// GitHub's heading anchor: lower case, letters, digits, `-` and `_` kept,
/// spaces as `-`, everything else dropped (the v4 lead's own rule).
pub fn slug(heading: &str) -> String {
    heading
        .trim()
        .to_lowercase()
        .chars()
        .filter_map(|ch| match ch {
            ' ' => Some('-'),
            ch if ch.is_alphanumeric() || ch == '-' || ch == '_' => Some(ch),
            _ => None,
        })
        .collect()
}

/// The anchors of a Markdown file's headings outside its fenced blocks.
pub fn anchors(text: &str) -> Vec<String> {
    unfenced(text)
        .into_iter()
        .filter(|l| l.starts_with('#'))
        .map(|l| slug(l.trim_start_matches('#')))
        .collect()
}

/// One destination: a regular file inside the checkout, and one heading
/// with its fragment.
pub fn check_dest(dest: &str) -> Result<String, String> {
    let (path, fragment) = resolve(dest)?;
    let full: PathBuf = root().join(&path);
    let meta = std::fs::symlink_metadata(&full).map_err(|_| format!("{dest}: no {path}"))?;
    if !meta.is_file() {
        return Err(format!("{dest}: {path} is not a regular file"));
    }
    if let Some(f) = fragment {
        let n = anchors(&read(&path)).iter().filter(|a| **a == f).count();
        if n != 1 {
            return Err(format!(
                "{dest}: {n} headings of {path} have the anchor #{f}"
            ));
        }
    }
    Ok(path)
}

pub fn check_links(page: &str) -> Result<usize, String> {
    let all = links(page)?;
    for l in &all {
        check_dest(&l.dest)?;
    }
    Ok(all.len())
}

#[test]
fn every_link_on_the_page_resolves() {
    let page = read(PAGE);
    let n = check_links(&page).unwrap();
    // The comparison table's five linked column headings, twice the
    // derived limits link, and the citations at each section's end.
    // The page is byte-pinned by its reviewed template, so the count is exact.
    assert_eq!(n, 27, "{n} links");
    let heads = links(page.lines().find(|l| l.starts_with("| Server |")).unwrap()).unwrap();
    assert_eq!(heads.len(), 8, "every linked column heading is checked");
    // The paid run's instructions under their real heading.
    assert!(page.contains(
        "](../evals/README.md#the-authenticated-finished-path-session-per-family-operator-owned)"
    ));
}

#[test]
fn a_broken_link_is_refused() {
    let page = read(PAGE);
    assert!(
        check_links(&page.replacen(
            "(evals/v4-2026-12-06-cells.md)",
            "(evals/v4-2026-12-07-cells.md)",
            1
        ))
        .is_err()
    );
    // A damaged column anchor in the derived table, and in a citation.
    assert!(check_links(&page.replacen("#cost-c8-reused)", "#cost-c8-fresh)", 1)).is_err());
    assert!(check_links(&page.replacen("#limits-and-disclosures)", "#limits)", 1)).is_err());
    // A directory, a path out of the checkout, a web address, an image.
    assert!(check_links(&page.replacen("(evals/v4-2026-12-06.md)", "(evals/)", 1)).is_err());
    assert!(check_links(&page.replacen("(../README.md)", "(../../README.md)", 1)).is_err());
    assert!(check_links(&page.replacen("(../README.md)", "(https://example.com/)", 1)).is_err());
    assert!(check_links(&format!("{page}\n![x](evals/README.md)\n")).is_err());
    assert!(check_links(&format!("{page}\n[x][y]\n")).is_err());
    assert_eq!(
        resolve("../evals/README.md#a").unwrap(),
        ("evals/README.md".into(), Some("a".into()))
    );
    assert_eq!(
        slug(" The authenticated finished-path session, per family (operator-owned)"),
        "the-authenticated-finished-path-session-per-family-operator-owned"
    );
}

/// Where each command block of the page comes from, in page order: the
/// records and their sections that publish its lines.
const FENCES: [&[(&str, &str)]; 3] = [
    &[
        ("docs/evals/v4-2026-12-06.md", "## Files"),
        ("docs/evals/tokens-2026-12-01.md", "## Reproduce"),
    ],
    &[("docs/evals/tokens-2026-12-01.md", "## Reproduce")],
    &[("docs/evals/v4-2026-12-06.md", "## Reproduce")],
];

/// A Markdown file's section under `head`, to the next heading of its level.
pub fn section<'a>(text: &'a str, head: &str) -> Option<&'a str> {
    let start = text.find(&format!("\n{head}\n"))? + 1;
    let rest = &text[start + head.len()..];
    let end = rest.find("\n## ").map_or(rest.len(), |i| i + 1);
    Some(&text[start..start + head.len() + end])
}

/// The lines inside fenced blocks.
fn fenced(text: &str) -> Vec<&str> {
    let mut inside = false;
    let mut out = Vec::new();
    for l in text.lines() {
        if l.starts_with("```") {
            inside = !inside;
        } else if inside {
            out.push(l);
        }
    }
    out
}

/// The page's command blocks, each line the cited record's own: a line of
/// one of its fenced blocks, or `cargo test --locked --test <suite>` for a
/// suite the record names as `tests/<suite>.rs` that exists.
pub fn check_commands(page: &str) -> Result<(), String> {
    let text = template_of(page)?;
    let mut blocks: Vec<Vec<&str>> = Vec::new();
    let mut inside = false;
    for l in text.lines() {
        if l.starts_with("```") {
            inside = !inside;
            if inside {
                blocks.push(Vec::new());
            }
        } else if inside {
            blocks.last_mut().unwrap().push(l);
        }
    }
    if blocks.len() != FENCES.len() {
        return Err(format!(
            "{} command blocks, not {}",
            blocks.len(),
            FENCES.len()
        ));
    }
    let checked = &text[text.find(CHECK).ok_or("no reproduction section")?..];
    if fenced(checked).len() != blocks.iter().map(Vec::len).sum::<usize>() {
        return Err("a command block outside the reproduction section".into());
    }
    for (lines, sources) in blocks.iter().zip(FENCES) {
        for line in lines {
            let ok = sources.iter().any(|(path, head)| {
                let record = read(path);
                let Some(s) = section(&record, head) else {
                    return false;
                };
                if fenced(s).contains(line) {
                    return true;
                }
                line.strip_prefix("cargo test --locked --test ")
                    .filter(|suite| !suite.contains(' '))
                    .is_some_and(|suite| {
                        let file = format!("tests/{suite}.rs");
                        s.contains(&format!("`{file}`")) && root().join(&file).is_file()
                    })
            });
            if !ok {
                return Err(format!("not a published command: {line}"));
            }
        }
    }
    Ok(())
}

#[test]
fn every_command_block_is_its_records_own() {
    let page = read(PAGE);
    check_commands(&page).unwrap();
    for (from, to) in [
        (
            "--test tokens_publication\n",
            "--test tokens_publications\n",
        ),
        (
            "--usage-from docs/evals/reference-2026-12-01/paid ",
            "--usage-from docs/evals/reference-2026-12-01/paid.jsonl ",
        ),
        ("--test report token_reference", "--test report token"),
        ("--runtime greenmail=", "--runtime mailpit="),
        ("collect-v4 --output", "collect-v4 --resume --output"),
    ] {
        let damaged = page.replacen(from, to, 1);
        assert!(damaged != page, "{from}");
        assert!(check_commands(&damaged).is_err(), "{from} → {to}");
    }
    let extra = page.replacen(CHECK, &format!("```sh\nrm -rf target\n```\n\n{CHECK}"), 1);
    assert!(check_commands(&extra).is_err(), "a command block elsewhere");
    let v4 = read("docs/evals/v4-2026-12-06.md");
    assert!(
        section(&v4, "## Reproduce")
            .unwrap()
            .contains("```bash\nscripts/compare-mail.sh collect-v4 ")
    );
}

/// The two pointers to the page, each resolved from its own directory: the
/// eval index's line directly under its title, and the testing guide's row.
#[test]
fn the_eval_index_and_the_testing_guide_point_to_the_page() {
    let index = read("docs/evals/README.md");
    let mut lines = index.lines();
    assert_eq!(lines.next(), Some("# Evals and the fair mail comparison"));
    assert_eq!(lines.next(), Some(""));
    let pointer = lines.next().unwrap();
    let dests: Vec<String> = links(pointer)
        .unwrap()
        .into_iter()
        .map(|l| l.dest)
        .collect();
    assert_eq!(dests, ["../results.md"]);
    assert!(root().join("docs/evals").join(&dests[0]).is_file());
    assert_eq!(index.matches("](../results.md)").count(), 1, "one pointer");
    let guide = read("docs/guide/testing.md");
    let row = guide
        .lines()
        .find(|l| l.starts_with("| `tests/results_publication.rs` |"))
        .expect("the suite's row");
    assert!(
        row.contains("`docs/results.md`") && row.contains(&format!("`{}`", crate::page::TEMPLATE))
    );
    assert!(root().join("tests/results_publication.rs").is_file());
}
