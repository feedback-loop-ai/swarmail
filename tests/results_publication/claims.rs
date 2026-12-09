//! Every number in the page's prose, outside the derived blocks and the
//! command blocks, is bound to the passage of the record it comes from, and
//! that record is cited at the end of its section. A number is a run of
//! text holding a digit, `#` and an issue number included, or a spelled-out
//! quantity; headings, inline code and link labels are read as well. An
//! occurrence no binding covers is refused, even when the same digits stand
//! elsewhere on the page or in the record.

use std::collections::BTreeSet;

use crate::links::{check_dest, links, visible};
use crate::page::{
    CHECK, COMPARISON, NOT_MEASURED, PAGE, TEMPLATE, TOKENS, read, template_of, unfenced,
};

const README: &str = "README.md";
const V4: &str = "docs/evals/v4-2026-12-06.md";
const TOKENS_PAGE: &str = "docs/evals/tokens-2026-12-01.md";
const AGENT: &str = "docs/evals/agent-comparison-2026-11-09.md";
const V3: &str = "docs/evals/v3-2026-12-07.md";
const PERMISSION: &str = "docs/decisions/0146-v4-readme-claim.md";
const HARNESS: &str = "evals/README.md";

/// What the protocol v3 record may lend the page: its description and its
/// identifiers, never a figure (the permission to quote covers protocol
/// v4 alone).
const V3_ONLY: [&str; 3] = ["v3", "2026-12-07", "#491"];

/// A quantity spelled out counts as a number.
const WORDS: [&str; 26] = [
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
    "eleven", "twelve", "hundred", "thousand", "million", "once", "twice", "single", "dozen",
    "half", "first", "second", "third", "fourth", "fifth",
];

/// One numerical expression of the page: the section it stands in, its
/// words as printed, the record that publishes it and the passage there.
#[derive(Clone, Copy, Debug)]
pub struct Claim {
    pub section: &'static str,
    pub expr: &'static str,
    pub source: &'static str,
    pub passage: &'static str,
}

const fn c(
    section: &'static str,
    expr: &'static str,
    source: &'static str,
    passage: &'static str,
) -> Claim {
    Claim {
        section,
        expr,
        source,
        passage,
    }
}

pub const CLAIMS: [Claim; 16] = [
    c(
        COMPARISON,
        "Seven mail servers for tests, in nine rows (MailSlurper three times: its official release, a build from source and Alkemio's patched image), measured by one method in one run, `collect-v4-20261206T173114Z-2242409`, collected on 2026-12-06",
        README,
        "Seven mail servers for tests, in nine rows (MailSlurper three times: its official release, a build from source and Alkemio's patched image), measured by one method in one run, `collect-v4-20261206T173114Z-2242409`, collected on 2026-12-06",
    ),
    c(
        COMPARISON,
        "protocol v4, the fourth version",
        PERMISSION,
        "Protocol v4 is the fourth version of the measurement rules.",
    ),
    c(
        TOKENS,
        "On 1 December 2026 six AI models each tried the same 16 small tasks five times, 480 scored attempts in all",
        TOKENS_PAGE,
        "On 1 December 2026 six AI models each tried the same 16 small tasks five times, 480 scored attempts in all.",
    ),
    c(
        TOKENS,
        "one step of a test web application",
        TOKENS_PAGE,
        "Each task asks an agent to finish one step of a test web application",
    ),
    c(
        TOKENS,
        "480 passes, 0 failures",
        TOKENS_PAGE,
        "Every one of the 96 task-and-model groups passed every scored trial (480 passes, 0 failures).",
    ),
    c(
        TOKENS,
        "Each task-and-model cell has five scored trials and each model 80, from one run on one day",
        TOKENS_PAGE,
        "Each task-and-model cell has five scored trials and each model 80, from one run on one day.",
    ),
    c(
        TOKENS,
        "Eight sessions were rerun, and their tokens are in no figure",
        TOKENS_PAGE,
        "**Eight sessions were rerun, and their tokens are in no figure.**",
    ),
    c(
        NOT_MEASURED,
        "#163",
        AGENT,
        "This is the paid comparison asked for by #163",
    ),
    c(
        NOT_MEASURED,
        "agent trial of 2026-11-09",
        AGENT,
        "# Agent-suite comparison, 2026-11-09: Swarmail, Mailpit, MailHog and MailSlurper",
    ),
    c(
        NOT_MEASURED,
        "did not separate the four mail servers",
        AGENT,
        "**Headline: the suite does not separate the four mail servers.**",
    ),
    c(
        NOT_MEASURED,
        "protocol v3 run of 2026-12-07",
        V3,
        "# Protocol v3 collection, 2026-12-07: throughput, stress and the common wait",
    ),
    c(
        NOT_MEASURED,
        "(#491)",
        V3,
        "the admitted protocol v3 collection of 2026-12-07 (#491, part of #349)",
    ),
    c(
        NOT_MEASURED,
        "protocol v4 run",
        PERMISSION,
        "Protocol v4 is the fourth version of the measurement rules.",
    ),
    c(
        CHECK,
        "Linux host with cgroup v2",
        V4,
        "the cgroup v2 profile of 2 CPUs and 2048 MiB per target",
    ),
    c(
        COMPARISON,
        "Alkemio's third-party image",
        V4,
        "`alkemio-mailslurper` is a third-party image's extracted binary",
    ),
    c(
        TOKENS,
        "instead of printing a zero",
        TOKENS_PAGE,
        "a cost or cache-write gap is the client's, not a zero",
    ),
];

/// The numbers of a text, with their byte spans: maximal runs of letters,
/// digits and `#_-.,:/`, trimmed of trailing punctuation, that hold a digit
/// or a spelled-out quantity. Compared in lower case.
pub fn numbers(text: &str) -> Vec<(usize, usize, String)> {
    let part = |ch: char| ch.is_alphanumeric() || "#_-.,:/".contains(ch);
    let mut out = Vec::new();
    let mut start = None;
    for (i, ch) in text
        .char_indices()
        .chain(std::iter::once((text.len(), ' ')))
    {
        match (start, part(ch)) {
            (None, true) => start = Some(i),
            (Some(s), false) => {
                let raw = text[s..i].trim_end_matches(|c: char| ".,:-/".contains(c));
                let token = raw.to_lowercase();
                let spelled = token
                    .split(|c: char| !c.is_alphabetic())
                    .any(|w| WORDS.contains(&w));
                if token.chars().any(|c| c.is_ascii_digit()) || spelled {
                    out.push((s, s + raw.len(), token));
                }
                start = None;
            }
            _ => {}
        }
    }
    out
}

fn set(text: &str) -> BTreeSet<String> {
    numbers(text).into_iter().map(|n| n.2).collect()
}

fn flat(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The page's sections, reviewed text only: each `## ` heading with its
/// lines up to the next, command blocks out, links as their labels. The
/// title and opening stand under `""`.
pub fn sections(text: &str) -> Vec<(String, String)> {
    let mut out = vec![(String::new(), String::new())];
    for line in unfenced(text) {
        if line.starts_with("## ") {
            out.push((line.to_owned(), String::new()));
        }
        let body = &mut out.last_mut().unwrap().1;
        body.push_str(&visible(line));
        body.push('\n');
    }
    out
}

/// The records a section cites at its end: its last paragraph starts with
/// `Records: `, and every destination resolves.
pub fn records(text: &str, head: &str) -> Result<Vec<String>, String> {
    let start = text
        .find(&format!("{head}\n"))
        .ok_or(format!("no {head}"))?;
    let rest = &text[start + head.len()..];
    let body = &rest[..rest.find("\n## ").unwrap_or(rest.len())];
    let last = body.trim_end().rsplit("\n\n").next().unwrap_or("");
    if !last.starts_with("Records: ") || last.contains('\n') {
        return Err(format!("{head}: the section does not end with its records"));
    }
    links(last)?
        .iter()
        .map(|l| check_dest(&l.dest))
        .collect::<Result<_, _>>()
}

/// Every claim against its record and the page, and every number of the
/// page's reviewed prose against the claims of its section.
pub fn check_claims(page: &str, claims: &[Claim]) -> Result<(), String> {
    let text = template_of(page)?;
    let sections = sections(&text);
    for k in claims {
        let found = set(k.expr);
        if found.is_empty() {
            return Err(format!("{:?} binds no number", k.expr));
        }
        let lent = set(k.passage);
        if let Some(n) = found.iter().find(|n| !lent.contains(*n)) {
            return Err(format!("{n} of {:?} is not in its passage", k.expr));
        }
        if k.source == V3 && !found.iter().all(|n| V3_ONLY.contains(&n.as_str())) {
            return Err(format!(
                "{:?}: a figure from the protocol v3 record",
                k.expr
            ));
        }
        if !flat(&read(k.source)).contains(&flat(k.passage)) {
            return Err(format!(
                "{}: the passage {:?} is not there",
                k.source, k.passage
            ));
        }
        if !records(&text, k.section)?.iter().any(|r| r == k.source) {
            return Err(format!(
                "{}: {} is not among its records",
                k.section, k.source
            ));
        }
        let body = &sections.iter().find(|s| s.0 == k.section).unwrap().1;
        if !body.contains(k.expr) {
            return Err(format!("{}: {:?} is not in the section", k.section, k.expr));
        }
    }
    for (head, body) in &sections {
        let mut covered: Vec<(usize, usize)> = Vec::new();
        for k in claims.iter().filter(|k| k.section == head) {
            covered.extend(body.match_indices(k.expr).map(|(at, e)| (at, at + e.len())));
        }
        for (s, e, n) in numbers(body) {
            if !covered.iter().any(|(a, b)| *a <= s && e <= *b) {
                return Err(format!("{head:?}: {n} is bound to no record's passage"));
            }
        }
    }
    Ok(())
}

/// Every inline code span of the reviewed prose stands in a record its
/// section cites, or names this repository's own suite.
pub fn check_code(page: &str) -> Result<(), String> {
    let text = template_of(page)?;
    for (head, body) in sections(&text) {
        let cited: Vec<String> = if head.is_empty() {
            Vec::new()
        } else {
            records(&text, &head)?
        };
        for (i, span) in body.split('`').enumerate() {
            if i % 2 == 0 {
                continue;
            }
            let own = span
                .strip_prefix("cargo test --locked --test ")
                .is_some_and(|s| crate::page::root().join(format!("tests/{s}.rs")).is_file());
            if !own && !cited.iter().any(|c| read(c).contains(span)) {
                return Err(format!("{head:?}: `{span}` is in none of its records"));
            }
        }
    }
    Ok(())
}

#[test]
fn every_number_of_the_prose_is_bound_to_its_record() {
    check_claims(&read(PAGE), &CLAIMS).unwrap();
    check_code(&read(PAGE)).unwrap();
    // The reviewed text and the page give the same verdict.
    let template = read(TEMPLATE);
    assert_eq!(template_of(&read(PAGE)).unwrap(), template);
    // The paid run's flags are read in the harness's guide, cited there.
    assert!(
        records(&template, CHECK)
            .unwrap()
            .contains(&HARNESS.to_owned())
    );
}

#[test]
fn the_number_reader_finds_every_form() {
    let got: Vec<String> = numbers(
        "On 1 December, #163 and 2026-12-06: (480 passes, 0 failures), one-time, `2048`, v3, 3.37.",
    )
    .into_iter()
    .map(|n| n.2)
    .collect();
    assert_eq!(
        got,
        [
            "1",
            "#163",
            "2026-12-06",
            "480",
            "0",
            "one-time",
            "2048",
            "v3",
            "3.37"
        ]
    );
    assert!(numbers("Swarmail, Mailpit and someone's money").is_empty());
}

/// `edit` must change the page, and the changed page must be refused.
fn refused(name: &str, page: &str, edit: impl Fn(&str) -> String) {
    let damaged = edit(page);
    assert!(damaged != page, "{name}: the damage changed nothing");
    assert!(
        check_claims(&damaged, &CLAIMS).is_err() || check_code(&damaged).is_err(),
        "{name}: the damaged page passed"
    );
}

#[test]
fn an_unbound_or_misbound_number_is_refused() {
    let page = read(PAGE);
    // A denominator that the token record does print, in another passage.
    refused("denominator", &page, |p| {
        p.replacen("each model 80", "each model 96", 1)
    });
    // The right figure under another unit.
    refused("unit", &page, |p| {
        p.replacen("(480 passes, 0 failures)", "(480 trials, 0 failures)", 1)
    });
    // A number in inline code, in a heading, and in a citation's label.
    refused("code", &page, |p| {
        p.replacen("not cores reserved", "not `2048` cores reserved", 1)
    });
    refused("heading", &page, |p| {
        p.replacen(
            "### Run the comparison again",
            "### Run the comparison again in 6 hours",
            1,
        )
    });
    refused("label", &page, |p| {
        p.replacen("[agent trial]", "[agent trial, 236 of 240]", 1)
    });
    // A changed spelled-out count.
    refused("spelled", &page, |p| {
        p.replacen("five scored trials", "six scored trials", 1)
    });
    refused("spelled", &page, |p| {
        p.replacen("Seven mail servers", "Eight mail servers", 1)
    });
    // A protocol v3 figure beside its one sentence; its record prints it.
    refused("v3 figure", &page, |p| {
        p.replacen("(#491) measured", "(#491, 1,772,571 rows) measured", 1)
    });
    // A citation removed from the section's end.
    refused("citation", &page, |p| {
        p.replacen(
            "[agent trial](evals/agent-comparison-2026-11-09.md), ",
            "",
            1,
        )
    });
    // An invented code span.
    refused("span", &page, |p| {
        p.replacen(
            "with `--dry-run` launches",
            "with `--dry-run --free` launches",
            1,
        )
    });
    // A claim bound to the wrong record, to a passage that lacks its
    // number, or lending a figure from protocol v3.
    let mut wrong = CLAIMS;
    wrong[5].source = AGENT;
    assert!(check_claims(&page, &wrong).is_err(), "wrong record");
    let mut wrong = CLAIMS;
    wrong[4].passage = "Every one of the 96 task-and-model groups passed every scored trial";
    assert!(
        check_claims(&page, &wrong).is_err(),
        "passage without the number"
    );
    // A figure the protocol v3 record does print, bound to it: refused by
    // the rule, before the page is even read for it.
    let mut wrong = CLAIMS;
    wrong[11] = c(
        NOT_MEASURED,
        "1,772,571 rows",
        V3,
        "admitted twice, 1,772,571 rows each time",
    );
    let err = check_claims(&page, &wrong).unwrap_err();
    assert!(err.contains("protocol v3 record"), "{err}");
}
