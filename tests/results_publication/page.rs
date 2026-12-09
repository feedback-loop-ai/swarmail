//! The page against its reviewed text: exactly two derived blocks, each at
//! its slot in its section, the four sections in order, and a prose budget.

use std::path::Path;

pub const PAGE: &str = "docs/results.md";
pub const TEMPLATE: &str = "tests/results_publication/page.md";

pub fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

pub fn read(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// A derived block: its slot in the template, the start of its begin
/// marker (the owning suite checks the whole marker), its end marker and
/// the section it stands in.
pub struct Slot {
    pub name: &'static str,
    pub begin: &'static str,
    pub end: &'static str,
    pub section: &'static str,
}

pub const COMPARISON: &str = "## How Swarmail compares with other mail servers for tests";
pub const TOKENS: &str = "## Tokens per success";
pub const NOT_MEASURED: &str = "## What has not been measured";
pub const CHECK: &str = "## How to check it and rerun it";
/// The four sections, in the order a reader meets them.
pub const SECTIONS: [&str; 4] = [COMPARISON, TOKENS, NOT_MEASURED, CHECK];

pub const SLOTS: [Slot; 2] = [
    Slot {
        name: "{{comparison}}",
        begin: "<!-- results-comparison:begin.",
        end: "<!-- results-comparison:end -->",
        section: COMPARISON,
    },
    Slot {
        name: "{{tokens}}",
        begin: "<!-- results-tokens:begin.",
        end: "<!-- results-tokens:end -->",
        section: TOKENS,
    },
];

/// At most this many words of prose: everything but the tables, the
/// command blocks, the markers and link destinations.
pub const BUDGET: usize = 1_500;

/// The page with each derived block cut back to its slot. Refuses a
/// missing, repeated or unpaired marker, and any other comment.
pub fn template_of(page: &str) -> Result<String, String> {
    let mut out = page.to_owned();
    for s in &SLOTS {
        let (b, e) = (out.matches(s.begin).count(), out.matches(s.end).count());
        if b != 1 || e != 1 {
            return Err(format!("{}: {b} begin and {e} end markers", s.name));
        }
        let start = out.find(s.begin).unwrap();
        let end = out.find(s.end).unwrap() + s.end.len();
        if end < start || (start > 0 && !out[..start].ends_with('\n')) {
            return Err(format!("{}: the block is not whole lines", s.name));
        }
        if !out[end..].starts_with('\n') {
            return Err(format!("{}: the end marker does not end its line", s.name));
        }
        out.replace_range(start..end, s.name);
    }
    if out.contains("<!--") {
        return Err("a comment outside the derived blocks".into());
    }
    Ok(out)
}

/// The template's own shape: its four sections once each and in order, each
/// slot once on its own line inside its section.
pub fn check_shape(template: &str) -> Result<(), String> {
    let heads: Vec<&str> = template.lines().filter(|l| l.starts_with("## ")).collect();
    if heads != SECTIONS {
        return Err(format!("the sections are {heads:?}"));
    }
    if template.lines().filter(|l| l.starts_with("# ")).count() != 1 || !template.starts_with("# ")
    {
        return Err("not one title, first".into());
    }
    for s in &SLOTS {
        if template.lines().filter(|l| *l == s.name).count() != 1
            || template.matches(s.name).count() != 1
        {
            return Err(format!("{} is not once on its own line", s.name));
        }
        let at = template.find(s.name).unwrap();
        let section = template[..at].lines().rev().find(|l| l.starts_with("## "));
        if section != Some(s.section) {
            return Err(format!("{} stands in {section:?}", s.name));
        }
    }
    Ok(())
}

/// The committed page against the reviewed text: the same bytes once the
/// derived blocks are cut back to their slots.
pub fn check_page(page: &str, template: &str) -> Result<(), String> {
    check_shape(template)?;
    let got = template_of(page)?;
    if got == template {
        return Ok(());
    }
    let line = got
        .lines()
        .zip(template.lines())
        .position(|(a, b)| a != b)
        .unwrap_or_else(|| got.lines().count().min(template.lines().count()));
    Err(format!(
        "{PAGE} differs from {TEMPLATE} at line {} of the cut page: {:?}, reviewed {:?}",
        line + 1,
        got.lines().nth(line),
        template.lines().nth(line)
    ))
}

/// Text outside fenced blocks, line by line.
pub fn unfenced(text: &str) -> Vec<&str> {
    let mut inside = false;
    let mut out = Vec::new();
    for l in text.lines() {
        if l.starts_with("```") {
            inside = !inside;
            continue;
        }
        if !inside {
            out.push(l);
        }
    }
    out
}

/// The words of the page's prose, derived paragraphs included: tables,
/// command blocks and markers out, link destinations out.
pub fn prose_words(page: &str) -> usize {
    unfenced(page)
        .into_iter()
        .filter(|l| !l.starts_with('|') && !l.starts_with("<!--"))
        .map(|l| crate::links::visible(l).split_whitespace().count())
        .sum()
}

#[test]
fn the_page_is_the_reviewed_text_around_its_two_derived_blocks() {
    check_page(&read(PAGE), &read(TEMPLATE)).unwrap();
}

#[test]
fn the_prose_stays_within_its_budget() {
    let n = prose_words(&read(PAGE));
    assert!(n <= BUDGET, "{n} words of prose, over {BUDGET}");
    // The count leaves the tables and commands out and keeps link labels.
    assert_eq!(prose_words("a [b c](d.md)\n| x | y |\n```\nz z\n```\n"), 3);
    let longer = format!("{}\n{}\n", read(PAGE), "word ".repeat(BUDGET));
    assert!(prose_words(&longer) > BUDGET);
}

/// `edit` must change the page, and the changed page must be refused.
fn refused(name: &str, page: &str, template: &str, edit: impl Fn(&str) -> String) {
    let damaged = edit(page);
    assert!(damaged != page, "{name}: the damage changed nothing");
    assert!(
        check_page(&damaged, template).is_err(),
        "{name}: the damaged page passed"
    );
}

fn block<'a>(page: &'a str, s: &Slot) -> &'a str {
    let start = page.find(s.begin).unwrap();
    let end = page.find(s.end).unwrap() + s.end.len();
    &page[start..end]
}

#[test]
fn a_hand_edit_of_the_page_is_refused() {
    let (page, template) = (read(PAGE), read(TEMPLATE));
    let comparison = block(&page, &SLOTS[0]).to_owned();
    let tokens = block(&page, &SLOTS[1]).to_owned();
    refused("a second table", &page, &template, |p| {
        p.replacen(NOT_MEASURED, &format!("{tokens}\n\n{NOT_MEASURED}"), 1)
    });
    refused("a moved section", &page, &template, |p| {
        let a = p.find(NOT_MEASURED).unwrap();
        let b = p.find(CHECK).unwrap();
        format!("{}{}{}", &p[..a], &p[b..], &p[a..b])
    });
    refused("a moved block", &page, &template, |p| {
        p.replacen(&format!("{comparison}\n"), "", 1).replacen(
            &format!("{TOKENS}\n"),
            &format!("{TOKENS}\n\n{comparison}\n"),
            1,
        )
    });
    refused("an edited disclosure", &page, &template, |p| {
        p.replacen(
            "not checked against any invoice",
            "checked against the invoice",
            1,
        )
    });
    refused("an added trailing paragraph", &page, &template, |p| {
        format!("{p}\nSwarmail is the fastest mail server.\n")
    });
    refused("a lost final newline", &page, &template, |p| {
        p.trim_end().to_owned()
    });
    refused("an unmarked block", &page, &template, |p| {
        p.replacen(SLOTS[1].end, "", 1)
    });
    refused("a comment outside the blocks", &page, &template, |p| {
        p.replacen(CHECK, &format!("<!-- note -->\n{CHECK}"), 1)
    });
    // The reviewed text itself, out of shape.
    let swapped = template
        .replacen("{{comparison}}", "{{x}}", 1)
        .replacen("{{tokens}}", "{{comparison}}", 1)
        .replacen("{{x}}", "{{tokens}}", 1);
    assert!(check_shape(&swapped).is_err());
    assert!(check_shape(&template.replacen(CHECK, "## Rerun", 1)).is_err());
    assert!(check_shape(&format!("{template}{{{{tokens}}}}\n")).is_err());
}
