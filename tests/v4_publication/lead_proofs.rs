//! The README lead and the landing page's comparison block against the
//! derivation (accepted decision 0146, #490): each committed block is the
//! derived one, whole, at its place, and a damaged copy is refused.

use crate::derive::*;
use crate::evidence::root;
use crate::lead::*;
use crate::page::Ctx;
use crate::proofs::{compare, derive_pages};
use crate::render::PAGE;
use crate::sections::*;

fn read(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The derived blocks, with the decision's own status.
pub fn derived() -> (String, String) {
    let d = derive_pages();
    let c = Ctx {
        ev: &d.ev,
        chunks: &d.chunks,
        rows: &d.rows,
        ranks: &d.ranks,
    };
    let status = status_word(&read(DECISION));
    (readme_block(&c, &status), landing_block(&c, &status))
}

/// The one block between the markers, the markers included.
pub fn block<'a>(path: &str, text: &'a str) -> Result<&'a str, String> {
    let (b, e) = (text.matches(BEGIN).count(), text.matches(END).count());
    if b != 1 || e != 1 {
        return Err(format!(
            "{path}: {b} begin and {e} end markers, not one each"
        ));
    }
    let start = text.find(BEGIN).unwrap();
    let end = text.find(END).unwrap();
    if end < start {
        return Err(format!("{path}: the end marker precedes the begin marker"));
    }
    Ok(&text[start..end + END.len()])
}

/// The README: the block is the derivation's and stands directly under the
/// tagline, with the badges directly after it.
pub fn check_readme(readme: &str, want: &str) -> Result<(), String> {
    let got = block(README, readme)?;
    compare(README, got, want)?;
    let at = readme.find(BEGIN).unwrap();
    let before = readme[..at].trim_end().lines().last().unwrap_or("");
    if !before.starts_with("**Most mail mocks are built for a human") {
        return Err(format!(
            "{README}: the lead does not follow the tagline: {before:?}"
        ));
    }
    let after = readme[at + got.len()..]
        .trim_start()
        .lines()
        .next()
        .unwrap_or("");
    if !after.starts_with("[![CI]") {
        return Err(format!(
            "{README}: the badges do not follow the lead: {after:?}"
        ));
    }
    Ok(())
}

/// The landing page: the block is the derivation's, inside the comparison
/// section, and loads nothing.
pub fn check_landing(html: &str, want: &str) -> Result<(), String> {
    let got = block(LANDING, html)?;
    compare(LANDING, got, want)?;
    let at = html.find(BEGIN).unwrap();
    let section = html[..at]
        .rfind("<section")
        .map(|s| &html[s..at])
        .unwrap_or("");
    if !section.starts_with("<section id=\"compare\">") || section.contains("</section>") {
        return Err(format!(
            "{LANDING}: the block is not inside <section id=\"compare\">"
        ));
    }
    for refused in [
        "<script", "<link", "<img", "<iframe", "src=", "url(", "@import",
    ] {
        if got.contains(refused) {
            return Err(format!("{LANDING}: the block loads something: {refused}"));
        }
    }
    Ok(())
}

/// On a difference the derived block is written under Cargo's per-test
/// scratch directory, never into the repository.
fn keep(name: &str, derived: &str) {
    let out = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::write(&out, derived).unwrap();
    eprintln!("the derived block is {}", out.display());
}

#[test]
fn the_readme_lead_is_the_derivation_under_the_tagline() {
    let (want, _) = derived();
    check_readme(&read(README), &want)
        .inspect_err(|_| keep("readme-lead.md", &want))
        .unwrap();
}

#[test]
fn the_landing_block_is_the_derivation_in_the_comparison_section() {
    let (_, want) = derived();
    check_landing(&read(LANDING), &want)
        .inspect_err(|_| keep("landing-lead.html", &want))
        .unwrap();
}

/// `edit` applied to an in-memory copy must change it, and the changed
/// copy must be refused.
fn refused(
    name: &str,
    text: &str,
    check: impl Fn(&str) -> Result<(), String>,
    edit: impl Fn(&str) -> String,
) {
    let damaged = edit(text);
    assert_ne!(damaged, text, "{name}: the damage changed nothing");
    assert!(check(&damaged).is_err(), "{name}: the damaged copy passed");
}

/// The same five kinds of damage on each surface: a changed figure, two
/// unequal columns transposed under their labels, a dropped row, a rank on
/// a row that is not at equal results, and a changed wait method.
fn damage(text: &str, check: impl Fn(&str) -> Result<(), String>, row_start: &str, sep: &str) {
    assert_eq!(check(text), Ok(()), "the undamaged copy passes");
    refused("figure", text, &check, |s| {
        s.replacen("8903.451", "8903.452", 1)
    });
    refused("columns", text, &check, |s| {
        let line = s
            .lines()
            .find(|l| l.contains(row_start) && l.contains("Swarmail"))
            .unwrap();
        let mut cols: Vec<&str> = line.split(sep).collect();
        let (a, b) = (cols.len() - 2, cols.len() - 3);
        assert_ne!(cols[a], cols[b]);
        cols.swap(a, b);
        s.replacen(line, &cols.join(sep), 1)
    });
    refused("row", text, &check, |s| {
        let line = s
            .lines()
            .find(|l| l.contains(row_start) && l.contains("MailHog"))
            .unwrap();
        s.replacen(&format!("{line}\n"), "", 1)
    });
    refused("rank", text, &check, |s| {
        s.replacen("suite 331.989 ms (unranked)", "suite 331.989 ms (#2)", 1)
    });
    refused("method", text, &check, |s| {
        s.replacen("wait by stream, 1000 ms backstop", "wait by poll 100 ms", 1)
    });
}

#[test]
fn a_damaged_readme_lead_is_refused() {
    let (want, _) = derived();
    let readme = read(README);
    damage(&readme, |s| check_readme(s, &want), "| ", " | ");
    // Out of place: under the badges instead of above them.
    let moved = readme.replacen(&format!("{want}\n\n"), "", 1).replacen(
        "\n## Contents",
        &format!("\n{want}\n\n## Contents"),
        1,
    );
    assert!(check_readme(&moved, &want).is_err());
    // A second copy, or a missing marker.
    assert!(check_readme(&format!("{readme}\n{want}\n"), &want).is_err());
    assert!(check_readme(&readme.replacen(END, "", 1), &want).is_err());
}

#[test]
fn a_damaged_landing_block_is_refused() {
    let (_, want) = derived();
    let html = read(LANDING);
    damage(&html, |s| check_landing(s, &want), "<tr><td", "</td><td");
    // A script or an external resource inside the block, even when the
    // derivation is changed to match it.
    let with_script = want.replacen("<table>", "<table><script src=\"x.js\"></script>", 1);
    let html2 = html.replacen(&want, &with_script, 1);
    assert!(check_landing(&html2, &with_script).is_err());
    // Outside the comparison section.
    let moved = html.replacen(&want, "", 1).replacen(
        "<section id=\"loop\">",
        &format!("{want}\n<section id=\"loop\">"),
        1,
    );
    assert!(check_landing(&moved, &want).is_err());
}

#[test]
fn the_lead_has_every_target_in_the_pages_order_and_its_losses() {
    let d = derive_pages();
    let c = Ctx {
        ev: &d.ev,
        chunks: &d.chunks,
        rows: &d.rows,
        ranks: &d.ranks,
    };
    let order = targets(&d.ev);
    assert_eq!(order.len(), 9, "the intro says nine rows");
    assert_eq!(
        order.iter().filter(|t| t.contains("mailslurper")).count(),
        3
    );
    let (readme, html) = derived();
    let mut at = (0, 0);
    for t in &order {
        let name = display(t);
        let md = readme[at.0..]
            .find(&format!("| {name} |"))
            .or_else(|| readme[at.0..].find(&format!("| **{name}** |")));
        at.0 += md.unwrap_or_else(|| panic!("{name} out of order in the README lead"));
        at.1 += html[at.1..]
            .find(&format!(">{}</td>", esc_html(name)))
            .unwrap_or_else(|| panic!("{name} out of order on the landing page"));
    }
    // Every figure on which Swarmail is not first is named under the table,
    // and every figure the lead ranks is the section's own rank.
    let p = crate::page_sections::pick(&c, SWARMAIL);
    let mut behind = 0;
    for (label, row, metric) in measures(&p) {
        let r = row.unwrap();
        assert!(r.eligible, "Swarmail's {label} is at equal results");
        let k = rank_of(&c, r, metric).unwrap();
        if k > 1 {
            behind += 1;
            assert!(readme.contains(&format!("{label} #{k},")), "{label}");
        }
    }
    assert_eq!(behind, swarmail_losses(&c).len());
    assert!(behind > 0, "the run has losses and the lead names them");
    // An unranked row never shows a rank in any lead figure.
    for t in &order {
        let p = crate::page_sections::pick(&c, t);
        for (label, row, metric) in measures(&p) {
            if let Some(r) = row.filter(|r| !r.eligible)
                && let Some((_, tail)) = figure(&c, Some(r), metric, |x| x)
            {
                assert_eq!(tail, " (unranked)", "{t} {label}");
            }
        }
    }
}

#[test]
fn every_lead_link_resolves_to_one_heading_or_file() {
    let page = read(PAGE);
    let slugs: Vec<String> = page
        .lines()
        .filter(|l| l.starts_with('#'))
        .map(|l| slug(l.trim_start_matches('#')))
        .collect();
    for a in ANCHORS {
        assert_eq!(
            slugs.iter().filter(|s| *s == a).count(),
            1,
            "#{a} on {PAGE}"
        );
    }
    for f in [PAGE, DECISION, AGENT_PAGE, CELLS_PAGE] {
        assert!(root().join(f).is_file(), "{f}");
    }
    assert!(
        read(AGENT_PAGE)
            .contains("**Headline: the suite does not separate the four mail servers.**"),
        "the agent line restates the trial's own headline"
    );
    assert_eq!(
        slug(" MiB per 1,000 retained (§5.4)"),
        "mib-per-1000-retained-54"
    );
    assert_eq!(
        slug(" The operator's table (0132 §13.2)"),
        "the-operators-table-0132-132"
    );
}

/// GitHub's heading anchor: lower case, letters, digits, `-` and `_` kept,
/// spaces as `-`, everything else dropped.
fn slug(heading: &str) -> String {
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

#[test]
fn the_lead_states_the_decisions_own_status() {
    let status = status_word(&read(DECISION));
    let (readme, html) = derived();
    assert!(readme.contains(&format!("(status: {status})")));
    assert!(html.contains(&format!("(status: {status})")));
    assert_eq!(
        status_word("- **Status:** **accepted** (operator)"),
        "accepted"
    );
    assert_eq!(status_word("- **Status:** proposed"), "proposed");
    // The rulings of 2026-12-08 on #438 and #439 leave the status as
    // accepted; the lead's one sentence on them is 0146's dated addendum's.
    assert_eq!(status, "accepted");
}

/// The lead's sentence on #438 and #439, as 0146's addendum of 2026-12-08
/// records it.
const RULINGS: &str = "On 2026-12-08 the operator ruled on both questions this line used to call open, and changed neither the suite nor the measurement: a test whose own reading failed still counts as a harness result, which leaves MailHog's suite time unranked (#439), and parallel tests and mail nobody in the run sent are checked as before (#438).";

#[test]
fn the_lead_states_the_rulings_of_2026_12_08_as_the_decision_records_them() {
    let record = read(DECISION);
    let addendum = &record[record
        .find("\n## Addendum 2026-12-08 (record): the lead's sentence on #438 and #439\n")
        .expect("0146's addendum")..];
    assert_eq!(addendum.matches("\n## ").count(), 1, "the addendum is last");
    let flat = addendum.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(flat.contains(&format!("\"{RULINGS}\"")));
    let (readme, html) = derived();
    for copy in [&readme, &html, &read(README), &read(LANDING)] {
        assert_eq!(copy.matches(RULINGS).count(), 1);
        assert!(!copy.contains("Open, and able to change the suite column"));
    }
}

// ---------------------------------------------------------------- results page

/// The results page's derived block (#506): a third copy of the lead's
/// table, held for the operator's word beside decision 0146's two pages.
pub fn derived_results() -> String {
    let d = derive_pages();
    let c = Ctx {
        ev: &d.ev,
        chunks: &d.chunks,
        rows: &d.rows,
        ranks: &d.ranks,
    };
    results_block(&c)
}

/// The section of the results page that holds the comparison.
const RESULTS_SECTION: &str = "## How Swarmail compares with other mail servers for tests";

/// The one block between the results page's own markers.
fn results_block_of(text: &str) -> Result<&str, String> {
    let (b, e) = (
        text.matches(RESULTS_BEGIN).count(),
        text.matches(RESULTS_END).count(),
    );
    if b != 1 || e != 1 {
        return Err(format!(
            "{RESULTS}: {b} begin and {e} end markers, not one each"
        ));
    }
    let start = text.find(RESULTS_BEGIN).unwrap();
    let end = text.find(RESULTS_END).unwrap();
    if end < start {
        return Err(format!(
            "{RESULTS}: the end marker precedes the begin marker"
        ));
    }
    Ok(&text[start..end + RESULTS_END.len()])
}

/// The results page: the block is the derivation's, it stands in the
/// comparison section, and no table of the page comes before it, so the
/// losses it opens with come before any figure.
pub fn check_results(page: &str, want: &str) -> Result<(), String> {
    let got = results_block_of(page)?;
    compare(RESULTS, got, want)?;
    let at = page.find(RESULTS_BEGIN).unwrap();
    let before = &page[..at];
    let section = before.lines().rev().find(|l| l.starts_with("## "));
    if section != Some(RESULTS_SECTION) {
        return Err(format!(
            "{RESULTS}: the comparison is not in its section: {section:?}"
        ));
    }
    if before.lines().any(|l| l.starts_with('|')) {
        return Err(format!("{RESULTS}: a table precedes the losses"));
    }
    if page[at + got.len()..].contains(LOSSES_HEAD) {
        return Err(format!("{RESULTS}: a second losses heading"));
    }
    Ok(())
}

#[test]
fn the_results_page_carries_the_derivation_in_its_comparison_section() {
    let want = derived_results();
    check_results(&read(RESULTS), &want)
        .inspect_err(|_| keep("results-comparison.md", &want))
        .unwrap();
}

#[test]
fn the_results_table_is_the_readme_table_with_only_its_links_moved() {
    let d = derive_pages();
    let c = Ctx {
        ev: &d.ev,
        chunks: &d.chunks,
        rows: &d.rows,
        ranks: &d.ranks,
    };
    let (readme, _) = derived();
    let lead = table_md(&c, "");
    let here = table_md(&c, RESULTS_DIR);
    assert!(
        readme.contains(&lead),
        "the README lead carries the table whole"
    );
    assert!(derived_results().contains(&here));
    // Only the header's link destinations differ, and each by `docs/` alone.
    let (l, h): (Vec<&str>, Vec<&str>) = (lead.lines().collect(), here.lines().collect());
    assert_eq!(l.len(), h.len());
    assert_eq!(l[0].replace("](docs/", "]("), h[0]);
    assert_ne!(l[0], h[0]);
    assert_eq!(
        l[1..],
        h[1..],
        "every row and the separator are the same bytes"
    );
    assert_eq!(rel(PAGE, RESULTS_DIR), "evals/v4-2026-12-06.md");
    assert_eq!(rel(README, RESULTS_DIR), "../README.md");
    assert_eq!(rel(PAGE, ""), PAGE);
}

#[test]
fn the_results_block_opens_with_every_loss_and_states_the_rulings() {
    let d = derive_pages();
    let c = Ctx {
        ev: &d.ev,
        chunks: &d.chunks,
        rows: &d.rows,
        ranks: &d.ranks,
    };
    let block = derived_results();
    let losses = swarmail_losses(&c);
    assert_eq!(
        losses,
        [
            "idle memory #2, MailHog first",
            "memory per 1,000 kept #2, Mailpit first",
            "installed size #2, MailHog first",
            "CPU to ready #2, MailHog first",
            "get p50 #2, Inbucket first",
        ],
        "the losses the issue names"
    );
    let table = block.find("\n| Server |").unwrap();
    let head = block.find(LOSSES_HEAD).unwrap();
    assert!(head < table);
    for l in &losses {
        let at = block.find(l.as_str()).unwrap();
        assert!(head < at && at < table, "{l} before the table");
    }
    assert_eq!(rulings(&c), RULINGS);
    assert_eq!(block.matches(RULINGS).count(), 1);
    assert!(
        !block.contains("decision 0146"),
        "no decision number in the copy"
    );
}

#[test]
fn a_damaged_results_block_is_refused() {
    let want = derived_results();
    let page = read(RESULTS);
    damage(&page, |s| check_results(s, &want), "| ", " | ");
    // The losses moved after the table, inside the block.
    let losses_at = page.find(LOSSES_HEAD).unwrap();
    let table_at = page[losses_at..].find("### The table").unwrap() + losses_at;
    let losses = page[losses_at..table_at].to_owned();
    let moved = page.replacen(&losses, "", 1).replacen(
        "### Scope and limits",
        &format!("{losses}### Scope and limits"),
        1,
    );
    assert!(check_results(&moved, &want).is_err());
    // The block moved into another section, duplicated, or unmarked.
    let elsewhere = page.replacen(&format!("{want}\n"), "", 1).replacen(
        "\n## What has not been measured",
        &format!("\n{want}\n\n## What has not been measured"),
        1,
    );
    assert!(elsewhere != page);
    assert!(check_results(&elsewhere, &want).is_err());
    assert!(check_results(&format!("{page}\n{want}\n"), &want).is_err());
    assert!(check_results(&page.replacen(RESULTS_END, "", 1), &want).is_err());
    // A table before the block.
    let early = page.replacen(
        RESULTS_SECTION,
        &format!("| x |\n|---|\n\n{RESULTS_SECTION}"),
        1,
    );
    assert!(check_results(&early, &want).is_err());
}
