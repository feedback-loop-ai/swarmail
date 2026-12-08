# 0146 — Quote the December 6 mail-server comparison with its limits

- **Status:** accepted (operator, 2026-12-08 — "accept 0146", given in chat in answer to the dispatcher's summary of the open decisions)
- **Date:** 2026-12-07
- **Scope:** Issue #490, part of #349. [Specification](../../specs/v4-readme-claim/spec.md)

## Question for the operator

May the README and landing page show the results of one published comparison? Protocol v4 is the fourth version of the measurement rules. Its acceptance authorized the method. Its December 6 freeze and December 7 publication record identify the inputs and the completed run. Section 13.1 reserves permission to quote it for the operator. The branch presents the proposed text for review. The pull request is held for the operator: it merges only after the operator accepts this record. [0132 §§5, 9 and 13 and dated rulings](0132-mail-comparison-protocol-v4.md)

Acceptance would permit the figures below from run `collect-v4-20261206T173114Z-2242409` on these two pages. The scope is **official artifacts as pinned by lock v5, the unmatched storage profile, the enforced 2 CPU / 2 GiB budget**, on one shared host on one day. The lock identifies the particular releases tested. Each server used its own storage system. Identify Swarmail as the candidate, MailSlurper's source build separately from its official executable, and Alkemio as a third-party binary. A quota limits use without reserving a core. Visibility measures what the client could read by the deadline. The permission would settle neither open issue below and would grant no wider comparison. [Provenance](0092-official-mail-comparison.md) · [Publication and denominators](0091-fair-mail-comparison.md) · [Run and targets](../evals/v4-2026-12-06.md#targets)

Keep older throughput out of this lead. Under §13.3 any adjacent v2 or v3 throughput needs a separate run ID, denominator, configuration and explicit *unenforced* label. Never pool it with v4. Protocol v3's first collection was never sealed and provides no admitted throughput. Its rerun of 2026-12-07 is admitted and is published separately (#491); it stays out of this lead. Give the agent comparison its own sentence: “The agent trial of 2026-11-09 did not separate the four mail servers it ran. An agent session's time measures the model, so nothing here ranks servers by it.” This restates that page's headline, describes what the trial could distinguish without implying identical pass counts, and quotes no figure from it. [Agent trial](../evals/agent-comparison-2026-11-09.md)

## Proposed lead

Put the comparison directly below the tagline, above the badges. Readers see the scope before the first figure, in the place §13.2 sets aside for it. Keep the existing tagline and product introduction verbatim. No sentence below Contents needs replacement. The November 9 citation belongs in this lead. The existing agent section cites separate model evaluations.

Use one table with five columns: server, operating cost, retention and installation and startup, reads, and waiting and tests. Within each group put each measure on a separate short labelled line, in the order below. Use linked subheadings for measures with different sources. Include units in labels, use wrapping target names, and place the relevant shortfall in the affected cell. This uses height to keep figures and their ranks readable at ordinary GitHub width. Repeating nine targets across panels would separate a failure from the other results for that server. Give the common run and source once, link the full table for the spread from lowest to highest repetition, and link its reproduce command. Keep the scope and host limits beside the figures on both pages. [Full operator table](../evals/v4-2026-12-06.md#the-operators-table-0132-132) · [Reproduce](../evals/v4-2026-12-06.md#reproduce)

A cell is one server measured with one configuration and operation. Its row name and linked metric label identify it. Define terms and sample sizes by the table. Use the published row order: Swarmail, Mailpit, MailHog, official MailSlurper, source-built MailSlurper, smtp4dev, Inbucket, GreenMail and Alkemio MailSlurper.

| Measure and linked source section | What one figure represents |
|---|---|
| [Visible mail per server CPU-second and peak memory](../evals/v4-2026-12-06.md#cost-c8-reused) | Eight reused delivery sessions, 100 warmup messages then 3,000 measured per repetition, three repetitions. Count accepted mail seen with its subject, plain text and HTML checked. Divide visible messages by seconds the server spent on the CPU in user and system code during sending and checking. Alongside it give sampled peak total memory (including reclaimable cache) and anonymous memory in MiB, units of 1,048,576 bytes. Use the published median of each measure. |
| [Idle memory](../evals/v4-2026-12-06.md#idle-memory-and-startup) | Same launches. Total MiB averaged over the last two seconds of five without traffic after readiness, then the median across repetitions. |
| [Memory per 1,000 retained](../evals/v4-2026-12-06.md#mib-per-1000-retained-54) | Use the publication's paired idle readings at zero and the largest fully retained common fill for that server. Divide their difference in MiB by that message count N, multiply by 1,000 and take the median across contributing repetitions. Print N and compare only peers at that N. The report's field is still owed. |
| [Installed size](../evals/v4-2026-12-06.md#fixed-facts) | Bytes for one installation on the published artifact basis, shown in MiB (bytes ÷ 1,048,576) and ranked on the bytes. The linked section identifies external runtimes outside that count. |
| [Startup](../evals/v4-2026-12-06.md#idle-memory-and-startup) | Same eight-session cost profile. Show median elapsed milliseconds from launch to ready and median server CPU-milliseconds to ready, each with its own rank. |
| [Read by ID and search](../evals/v4-2026-12-06.md#native-surface-at-fill-10000-and-concurrency-8) | Use the server's own interface with 10,000 background messages and eight concurrent clients. After 20 warmups, plan 100 operations per repetition with a five-second bound. For each operation show the median (p50) and the 95th percentile (p95) in microseconds. Take the nearest-rank percentiles among successful samples within each repetition, then the median of those percentiles. Search includes client scanning where required. |
| [Future mail](../evals/v4-2026-12-06.md#wait-best) | From the server's delivery acknowledgement to the waiting caller's return, signed microseconds. Use the pooled nearest-rank p50 and p95 of successful future waits. Each of three fresh repetitions planned 100 future, 100 already-present and 20 empty waits. Include the recorded method with its poll interval or stream backstop. For a row not at equal results, give the missed waits out of the present and future waits planned; the errors and censored samples behind that count are on the page. |
| [Eight-worker suite](../evals/v4-2026-12-06.md#parallelism-8) | Median elapsed milliseconds from first test start to last finish across three fresh runs of 100 tests. Sum outcomes across the 300 planned tests. Show the passes of 300, then each failure class that has a count, in this order: wrong mail, timeout, interference from another test, harness (the test's fixture, its connection or its own reading of the server failed, so a pass could not be confirmed). A class with no failures is not printed. A pass includes the test's cleanup. Counts describe outcomes and carry no ranks. |

The README and the landing page carry the same table: Markdown under the README's tagline and HTML in the landing page's existing comparison section, with its table style and no script. Each figure is printed in the unit its column header names. Every unit is the page's own except installed size, which is converted from bytes to MiB so the column reads at a glance.

Use the publication's unrounded values to rank within each measure and configuration. Rank is one plus the number of eligible better values. Keep whole numbers and otherwise round once to three decimals, nearest with ties to even. Give partial repetition counts where applicable. Apply the section's own equal-results rule independently in each cell. Show every eligible rank as (#k), including Swarmail's second places for idle memory, same-N retention, installed size, startup CPU time and get p50. Keep measured shortfalls visible and explicitly unranked. Use a dash and reason for missing values. The official executable that fails to start gets a row. GreenMail's timed-out columns retain their reasons beside its measured columns. The source build's measured zero stays zero. Suppress Alkemio's inexact read-by-ID percentiles as the publication does. Include Swarmail's wins and losses with identical typography. Use only adjectives the figures support. “Fastest” or “lightest” requires the measure, rank and run scope in the same statement. [Reading the tables](../evals/v4-2026-12-06.md#reading-the-tables) · [Losses first](../evals/v4-2026-12-06.md#losses-first)

Under the table, one line names every figure of the table on which Swarmail is not first, with the server that is first there. One line gives the scope with the shared host's load range and median. One line names the two open suite questions. One line gives the agent result, and one links the full page, its appendix and the reproduce command. The intro defines every measure and term before the table: rank, unranked, the dash, p50 and p95, MiB, µs and ms.

## The proof

`tests/v4_publication.rs` derives both copies from the committed files under `docs/evals/v4-2026-12-06/` with the derivation that writes the published page, using the same rows, the same equal-results rules, the same ranks and the same rounding. The operator table and the lead select their cells through one shared function. Each committed copy sits between the markers `<!-- v4-lead:begin … -->` and `<!-- v4-lead:end -->`, and the test requires it to equal the derived copy, byte for byte. Each copy must also be in its place: in the README directly under the tagline with the badges after it, and on the landing page inside its comparison section, where it may load nothing. The test refuses five kinds of damage on each copy: a changed figure, two columns swapped under their own labels, a dropped row, a rank on a row that is not at equal results, and a changed wait method. It also refuses a moved or duplicated block and a missing marker. Every anchor the lead links must resolve to exactly one heading of the published page. The lead states the decision's status as read from this record's own Status line, so the README cannot keep "proposed" after acceptance or claim acceptance before it. `tests/readme_eval_citations.rs` admits evaluation links outside the agent section only inside the lead, and only to the published page, its appendix, the 2026-11-09 agent page and this record. The proof reads files only. It runs no server or child process, uses no network and adds no dependency. The two published pages keep their bytes, and their byte-equality tests are unchanged.

## Sentences the table touches

On the README, no sentence above `## Contents` or below it contradicts the table, and none is reworded. "Swallowing mail faster than your tests can produce it" compares Swarmail with a test's own sending rate and not with another server, so the table neither supports nor contradicts it. On the landing page, the lead replaces one sentence of the comparison section: "Every existing dev mail server fails agentic and bursty test runs one way or another. This is the record." The table beside it shows Mailpit, smtp4dev, Inbucket and GreenMail passing all 300 suite tests at 8 workers, and Mailpit, MailHog, smtp4dev and Inbucket at equal results in the cost cell. The capability grid below the lead keeps its words and its methodology note. The operator may want to rule on three of its claims, since this run does not measure them: Mailpit's "200–300/s" burst handling, Mailpit's "~10 MB" footprint (the run measured a 10,583,464-byte download and a 26.606 MiB installation) and the MailCrab and MailDev columns (neither was in the run).

The issue framing says the README's "For AI agents" section cites the 2026-11-09 agent run. It does not: that section cites the model baselines, and `tests/readme_eval_citations.rs` kept the agent-comparison page out of it. The lead therefore links the agent page itself, for its headline only, and quotes no figure from it.

## Questions that remain open

- **Suite failures (#439).** At eight workers MailHog took 331.989 ms with 299 passes and one harness outcome. Its time is unranked. The dispatcher read that outcome as an incomplete listing. The committed report gives class totals without individual causes. It cannot attribute a harness outcome to the server or client. The source-built and Alkemio MailSlurpers had respectively 12 and 97 such outcomes alongside 171 and 120 wrong messages. Changing the test or its scoring could change failure totals and eligibility for the suite-time rank. Relabelling a failure alone establishes no successful cleanup. Both builds also have the wrong-message shortfall. [Suite evidence and limits](../evals/v4-2026-12-06.md#limits-of-this-run)
- **Interference and unexpected mail (#438).** The eight- and 32-worker suites recorded zero failures classified as interference. Filtering another test's mail from a listing differs from observing a worker's mail disappear through another worker's action. A revised check could change the counts and which elapsed times qualify in those two suite columns. A target can also list mail nobody in the run sent. How to measure that listing could affect completeness of visibility checks and admission of a future collection. Preserve today's counts and denominators. [Eight workers](../evals/v4-2026-12-06.md#parallelism-8) · [32 workers](../evals/v4-2026-12-06.md#parallelism-32) · [Record of the incomplete v3 collection](0132-mail-comparison-protocol-v4.md)
- **Shared host.** Before a chunk, or group of measurements, ran, the one-minute system load ranged from 3.37 to 109.83, median 13.405. Other jobs could use the target cores' sibling hardware threads outside the run's owned CPU set. The powersave frequency governor let clock speed vary. The operator can quote this run with those limits and linked spreads, accepting uncertainty in rates, timing, sampled peaks and close ranks. Or the operator can wait for a quiet host, paying for host time, fresh collection, admission, publication and review before quoting the new measurements. Installed bytes come from the pinned files. This proposal leaves that choice open. [Limits](../evals/v4-2026-12-06.md#limits-of-this-run)

The dated status in the eval index and the benchmark guide would permit quoting only on operator acceptance and merge. The pull request must state that condition, including while its checks are green.

## What acceptance would and would not do

Acceptance would let the README lead and the landing page quote the figures above from run `collect-v4-20261206T173114Z-2242409`, under these rules. The dated lines in `docs/evals/README.md` and `docs/guide/benchmarks.md` that replace the old "no comparison figure" lines would then become true when the branch merges. The branch must not merge before acceptance, even with every check green.

Acceptance would not rule on #438 or #439. It would make no claim of durability, of accept == stored for any other server, of equivalence between servers, or of anything beyond the scope above. It would not quote protocol v2 or v3 throughput, and it would not rank servers by agent-session time. On the shared host, accepting this record takes the first of the two choices above: quote this run, with the host's limit beside the table. Returning it, to collect again on a quiet host first, takes the second and leaves the README and the landing page as they are on main, with no figure quoted. This record proposes the text for the first choice and does not make that choice.

## Acceptance, 2026-12-08

The operator accepted this decision on 2026-12-08 (status line above). The
text above is as proposed and reads in the proposal's voice.

The summary the operator answered put the choice on the shared host this
way: accepting quotes the run of 2026-12-06 in the README with its
shared-host limit stated; returning it means collecting again on a quiet
host first. Acceptance therefore takes the first choice named under *What
acceptance would and would not do*: the README lead and the landing page
quote run `collect-v4-20261206T173114Z-2242409`, with the host's limit beside
the table.

Acceptance rules nothing on #438 or #439, which stay the operator's open
rulings. It changes no figure, no rank and no sentence of the lead except
the status the lead prints, which is read from this record's Status header.
The three claims in the landing page's older capability grid that this run
does not measure stay as they were, named above and not reworded. The pull
request that carries this record (#495) merges on this acceptance.

## Addendum 2026-12-08 (record): the lead's sentence on #438 and #439

This record rules nothing and accepts nothing; the status line and every
byte above it are unchanged, and the text above still reads as it did on
the day of acceptance.

After the acceptance above, the same day, the operator ruled on #438 and
#439. The dispatcher's list of open decisions read, at item 4, "#438 and
#439. I recommended option 1 on each." The operator answered "go with
recommended everywhere". Decision 0132's addendum of 2026-12-08 records
both rulings and the options not taken. Those rulings, not this decision's
acceptance, settled the two questions that *Questions that remain open*
and the acceptance record above call open.

The lead's line that named the two questions as open read: "Open, and able
to change the suite column: how the suite classes a test whose own reading
failed (`harness`, #439), which leaves MailHog's suite time unranked, and
how it checks parallel tests for interference and for mail nobody in the
run sent (#438)." In the README and on the landing page it is replaced by
this sentence:

"On 2026-12-08 the operator ruled on both questions this line used to call open, and changed neither the suite nor the measurement: a test whose own reading failed still counts as a harness result, which leaves MailHog's suite time unranked (#439), and parallel tests and mail nobody in the run sent are checked as before (#438)."

The sentence states only that the rulings were made and what was chosen:
in both cases, to leave the suite and the measurement as they were. It
repeats the lead's earlier fact that MailHog's suite time is unranked, and
adds no claim about any server and changes no figure, rank, link or
other sentence of the lead. Neither ruling changed the suite or the
measurements, so the table is the same table: MailHog's eight-worker suite
time stays unranked there, as before. The lead still prints this record's
status word, `accepted`, read from the status line above.
`tests/v4_publication.rs` derives both copies with the sentence and proves
it in each.
