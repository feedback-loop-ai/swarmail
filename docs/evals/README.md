# Evals and the fair mail comparison

**New here?** [What Swarmail's measurements show](../results.md) is the one page for newcomers: the comparison with Swarmail's losses first, the token figures, what has not been measured, and how to check and rerun it.

Issue [#163](https://github.com/feedback-loop-ai/swarmail/issues/163) (epic #164).
Specification: [fair mail comparison](../../specs/fair-mail-comparison/spec.md).
Decisions: accepted [0091](../decisions/0091-fair-mail-comparison.md),
accepted [0092](../decisions/0092-official-mail-comparison.md)
([continuation spec](../../specs/official-mail-comparison/spec.md)) and
accepted [0093](../decisions/0093-source-mail-comparison.md)
([source-attributed continuation](../../specs/source-mail-comparison/spec.md)),
all by the operator on 2026-11-02. The operator's 2026-11-07 widening of #163
("compare with all that we have shims for") is recorded as dated addenda on
0091 and 0092; its contracts are in
[0129](../decisions/0129-agent-suite-comparison.md) (accepted by the operator
on 2026-11-08)
([spec](../../specs/agent-suite-comparison/spec.md)).

**Status, 2026-12-08 (#501, part of #349): the operator has ruled on #438 and #439, option 1 on each.** The dispatcher's list of open decisions read, at item 4, "#438 and #439. I recommended option 1 on each."; the operator answered "go with recommended everywhere". On #438 that is "Leave it: such a run fails at sealing, as now.": a run whose `samples.jsonl` outgrows the artifact bound, for example because a target lists mail the run did not send, still stops between launches or is refused at the seal, as *Protocol v3's full collection and the artifact bound* below describes. On #439 it is "Keep the suite as frozen and say this on the published page, first among the limits of the MailSlurper rows.": the suite is unchanged, and the protocol v4 page says so in its test-execution limit 1. Options 2 and 3 of #438 and option 2 of #439 were not taken. Neither ruling changes the driver, the suite, a protocol, a lock, the committed evidence or any published figure. [0132](../decisions/0132-mail-comparison-protocol-v4.md)'s addendum of 2026-12-08 records both. The protocol v4 and v3 pages and their appendices now say each ruling is made where they called it open, and the README's lead names the rulings in place of the line that called them open ([0146](../decisions/0146-v4-readme-claim.md)'s addendum of 2026-12-08). Where a status below or an earlier record calls #438 or #439 open, it says what was true on its own date. The statuses below are kept as they were.

**Status, 2026-12-07 (#490, part of #349): the README's lead quotes protocol v4's run of 2026-12-06, under decision [0146](../decisions/0146-v4-readme-claim.md).** Directly under its tagline, the top-level README carries one table from run `collect-v4-20261206T173114Z-2242409`, published in [`v4-2026-12-06.md`](v4-2026-12-06.md), and the landing page ([`docs/index.html`](../index.html)) carries the same table: cost to operate at `cost-c8-reused`, idle memory, memory per 1,000 retained with its N, installed size, startup, native `get` and `search` p50 and p95 at fill 10,000 and concurrency 8, the `wait-best` wait with each tool's method, and the suite at parallelism 8, for all nine targets in the page's order. Swarmail's losses, the rows not at equal results with their shortfalls, and the official MailSlurper that does not start stand in the same table as the wins. The scope is 0146's: official artifacts as pinned by lock v5, the unmatched storage profile and the enforced 2 CPU / 2 GiB budget, on one shared host on one day, whose load stands beside the table. `tests/v4_publication.rs` derives both copies from the committed evidence and fails when either differs. The lead also links the [agent trial of 2026-11-09](agent-comparison-2026-11-09.md) for its headline, that the suite did not separate the servers, and quotes no figure from it. No v2 or v3 throughput is quoted. 0146 rules nothing on #438 or #439. This status, the lead and the lines that replaced the "no comparison figure" lines here and in [`docs/guide/benchmarks.md`](../guide/benchmarks.md) land together, only once the operator has accepted 0146. *Dated note, 2026-12-08:* the operator accepted 0146 on 2026-12-08, and the lead says so. The statuses below are kept as they were.

**Status, 2026-12-08 (#500, part of #391 and #163): the token reference run of 2026-12-01 is published.** [`tokens-2026-12-01.md`](tokens-2026-12-01.md) gives tokens per success under accepted [0136](../decisions/0136-paid-token-reference.md) for each of the six models and each of the 96 task-and-model cells of the run 0136's 2026-12-02 addendum designates: the checked sum of input plus output tokens over every scored trial, divided by the passes, from the nested driver's fields (`via_brokkr_driver`), with input, output, cache reads, cache writes, turns and cost beside it, each on its own availability and each gap a typed reason. Its limits stand beside its figures: eight harness-error sessions were rerun and are in no figure, so codex-luna's passes are not a compliance rate; every group passed every trial, so tokens per success equals tokens per attempt and the pass rate separates nothing; five trials per cell; prospective only; cost is present for the Claude rows and typed unavailable for Codex and dsh; the counts are the driver's, not an invoice; and session time ranks no mail server. The run's retained root is committed whole under [`reference-2026-12-01/`](reference-2026-12-01/) with its own `SHA256SUMS`, `tests/tokens_publication.rs` derives the page from it byte for byte, and `evals/tests/report.rs` checks every figure and gap against the harness's own `report --usage-from` replay. The page compares the reference with nothing: #164's "30% below the baseline" is not evaluated, and the README and the landing page quote nothing from it. The statuses below are kept as they were.

**Status, 2026-12-07 (#491): protocol v3's collection of 2026-12-07 is published as raw measurement.** [`v3-2026-12-07.md`](v3-2026-12-07.md) publishes run `collect-20261206T233031Z-1907890` (part of #349): protocol v3 and lock v4 from [`history/`](history/), candidate main `7cb9fdd9` with a clean tree, 720 launches and 720 proved cleanups, sealed and admitted twice with 1,772,571 rows, wrapper exit 1 (sealed and admitted, with targets' own failures). It covers the seven throughput and stress profiles and the common wait for the eight launched targets and the blocked official MailSlurper, lists every place Swarmail is not first and every Swarmail cell that is not exact before any other result, and states the run's limits beside its figures: no enforced resource budget, a shared host whose load was recorded only when the wrapper started and ended, the common poll, and the listings ruling that is open (#438; *dated note, 2026-12-08:* ruled, option 1, in the #501 status above). It is raw measurement (`"evidence": false`, the unmatched storage profile, the unenforced local resource profile), and none of its figures is merged with, averaged with or ranked against a protocol v2 or v4 figure. Its appendix, [`v3-2026-12-07-cells.md`](v3-2026-12-07-cells.md), lists every send cell, wait coordinate, launch and blocked cell, and `tests/v3_publication.rs` derives both pages from the committed evidence under [`v3-2026-12-07/`](v3-2026-12-07/). The README and [`docs/guide/benchmarks.md`](../guide/benchmarks.md) quote no figure from it; what the README may quote is a separate proposal (#490). The statuses below are kept as they were.

**Status, 2026-12-07 (#487): protocol v4's collection of 2026-12-06 is published as raw measurement.** [`v4-2026-12-06.md`](v4-2026-12-06.md) publishes run `collect-v4-20261206T173114Z-2242409` (story E of accepted [0132](../decisions/0132-mail-comparison-protocol-v4.md), part of #351 and #349): protocol v4 and lock v5 as frozen, candidate main `321f0445` with a clean tree, 264 chunks, all sealed, admitted twice. It covers cost to operate, the API level on both surfaces, waits and test execution, lists every place Swarmail is not first and every Swarmail cell not at equal results before any other result, and states the run's limits beside its figures: a shared host, the CPU layout, the bridge and adapters on the MCP surface, and the suite's `harness` class, whose ruling is open (#439; *dated note, 2026-12-08:* ruled, option 1, in the #501 status above). It is raw measurement (`"evidence": false`, the unmatched storage profile, the enforced 2 CPU / 2 GiB budget). Its appendix, [`v4-2026-12-06-cells.md`](v4-2026-12-06-cells.md), lists every chunk, repetition and cell, and `tests/v4_publication.rs` derives both pages from the committed evidence under [`v4-2026-12-06/`](v4-2026-12-06/). *Dated note, 2026-12-07 (#490):* what the top-level README may say from it is proposed in [0146](../decisions/0146-v4-readme-claim.md), and the README's lead quotes it under that decision (the #490 status above); the statuses below are kept as they were.

**Status, 2026-11-22 (part of #393): a full paid suite is one operator command, proven only with stand-ins.** `swarmail-evals baseline` now does what the operator-side driver of the paid runs did. It runs the controls first, and they gate every paid slot. Then come task-major chunks of one task × model × five trials. A chunk starts only while its family's login has at least 70 minutes left (`--freshness-minutes`), and other families run meanwhile. `--resume` continues at slot granularity and never reruns or loses a committed score. Everything lands in one private output directory with a manifest (proposed [0137](../decisions/0137-paid-baseline.md); [`evals/README.md`](../../evals/README.md), "Paid baseline: one operator command"). Spending needs `--authorized-product` naming the plan's product id. It also needs a version-2 private selection that pins each family's CLI path, version, sha256 and auth shape ([`evals/wrappers.md`](../../evals/wrappers.md)). Each paid row records the verified CLI version and sha256, so later pages can say which binary ran. The pages below that say "the binary that ran was not recorded" describe runs made before this. The proof ran the deliverability tier end to end with fake direct CLIs and the real controls: a kill mid-chunk, a stop between chunks, a login inside the margin and its renewal, and the exact slot counts. No paid session ran, and the authenticated per-family smoke is still the operator's. Tokens per success stay unmeasured (#391, proposed 0136). The statuses below are kept as they were. Update 2026-11-23: the report counts every unscored attempt (refused, interrupted, killed) under `attempts` and `harness_errors`, and only the profiles' exact CLI versions qualify (Claude 2.1.310, codex-cli 0.164.0, dsh 0.1.5-rc.1), so the newer Claude and dsh binaries the pages below record refuse until a reviewed profile for them lands. A pin must be the CLI's own native binary; the harness cannot detect a native launcher that execs another one.

**Status, 2026-12-03 (part of #392): the four client receipts are green and the operator accepted them.** MCP Inspector 2.13.0, Claude Code 2.1.335, Codex CLI 0.172.0 and the Antigravity CLI 1.5.22 (the fourth client in Claude Desktop's place, accepted [0144](../decisions/0144-antigravity-fourth-client.md)) each passed the six steps of [`docs/agents/client-matrix.md`](../agents/client-matrix.md). The operator read the four receipts in [`clients/`](clients/README.md) on 2026-12-03 and accepted them as the four-client compatibility result, for these clients at the recorded versions.

**Status, 2026-11-22 (part of #392): the MCP client matrix has a checklist and a receipt format, and no receipts yet.** [`docs/agents/client-matrix.md`](../agents/client-matrix.md) fixes the six steps each of Claude Code, Codex, the MCP Inspector and Claude Desktop must show through the client itself, and the receipt each run leaves in [`clients/`](clients/README.md). `tests/agent_setup_docs.rs` checks the receipts' shape and claims no compatibility. The four runs are the operator's. Update 2026-11-24: the MCP Inspector's headless CLI route has a runner, `swarmail-evals client-matrix run` (proposed [0138](../decisions/0138-inspector-cli-evidence.md); [`evals/README.md`](../../evals/README.md), "MCP client matrix"), which writes a receipt draft that the same checker validates. It has been proven only with an offline stand-in, so there are still no receipts. The statuses below are kept as they were.

**Status, 2026-12-02 (part of #391): the token reference is designated.** On 2026-12-01 the full paid main matrix ran through the via-brokkr driver channel: the 16 default-tier tasks × six models × five trials, 480 slots, each scored with input and output tokens recorded. The operator ruled on 2026-12-02 that this run is the reference for #164's "30% below the baseline" ([0136](../decisions/0136-paid-token-reference.md), 2026-12-02 addendum). Its figures are not published here; they follow through the report page (#163). The statuses below are kept as they were.

**Status, 2026-11-23: the operator accepted [0136](../decisions/0136-paid-token-reference.md).** Paid tokens will be counted through 0119 §§5–6's journal channel once the per-family via-brokkr smoke observes it; the direct-launch reader of a CLI's usage summary stays deferred and unimplemented. The reference for #164's "30% below the baseline" is the first paid main matrix with complete checked accounting, its cohort fixed before launch, and it is prospective only. No paid tokens are measured yet. The statuses below are kept as they were.

**Status, 2026-11-20 (part of #391): redacted tool-call values and transcripts are built; paid tokens are still unmeasured.** `matrix --capture-tool-values` keeps the redacted argument values of Swarmail's MCP tools and `eval_http` per trial, and `report --tool-values-from` binds them to the journal's structural record and selects up to three transcripts per dominant failure class (accepted 0119 §4; [`evals/README.md`](../../evals/README.md), "Value-bearing evidence"). A transcript is the tool-call sequence with redacted arguments, the outcome class and the row. Model text and reasoning are not retained (0075 §1), so a transcript cannot say why an agent chose a call. `report --page` names every paid group's tokens-per-success figure or the reason it is null. All of it was proven offline with the oracle, the null control and a scripted agent. No paid trial has tool values, tokens or transcripts yet: `--via-brokkr` still refuses `driver_contract_unknown` until the operator's first authenticated smoke per family (the procedure is in `evals/README.md`) is recorded in 0119 §§5–6, and the earlier paid runs ran `matrix` directly with raw CLI output discarded. Which source counts paid tokens and which run is the reference for #164's "30% below the baseline" are proposed in [0136](../decisions/0136-paid-token-reference.md), for the operator. The statuses below are kept as they were.

**Status, 2026-11-20 (issue #394): the top-level README cites these pages.** Its [For AI agents](../../README.md#for-ai-agents) section quotes the default baseline ([`baseline-2026-11-01.md`](baseline-2026-11-01.md)), its DashScope GLM cell ([`baseline-2026-11-01-glm-dashscope.md`](baseline-2026-11-01-glm-dashscope.md)), the hard tier ([`hard-2026-11-03.md`](hard-2026-11-03.md)) and the hard and expert tiers ([`expert-2026-11-07.md`](expert-2026-11-07.md)), each figure quoted in a sentence that links its page and checked against that page verbatim by `tests/readme_eval_citations.rs`. It also names what they do not measure: five-trial intervals, tokens per success and transcripts (#391), and the client matrix (#392). It quotes nothing from the throughput run or the agent-suite comparison. The statuses below are kept as they were.

**Status, 2026-11-17: the #151 baseline's DashScope GLM cell is published, and the baseline matrix is complete.** [`baseline-2026-11-01-glm-dashscope.md`](baseline-2026-11-01-glm-dashscope.md): `dashscope/glm-5.3`, 80 trials (16 tasks × five trials) run on 2026-11-16 with the 2026-11-01 baseline's executables (main `a4f552d`, harness `87d9728e…`, target `ad538afa…`, on every row), with its rows and report in [`baseline-2026-11-01-glm-dashscope/`](baseline-2026-11-01-glm-dashscope/). All 80 passed, with no failure of any class. The baseline is now six models × 16 tasks × five trials: 475 of 480 passed, and the only failures are still codex-luna's five `gave_up`. The status below calls the DashScope GLM cell "a separate run, started 2026-11-16": that is this run. It ran the 2026-11-01 suite, not the hard and expert tiers, which still have no GLM model. Tokens per success and transcripts are not measured. The statuses below are kept as they were.

**Status, 2026-11-16: the hard and expert tiers' paid run is published.** [`expert-2026-11-07.md`](expert-2026-11-07.md): 160 trials on main `c95386e` (2026-11-07), eight tasks (three hard, five expert) × four models × five trials, with its rows, report, post-hoc controls and failure evidence in [`expert-2026-11-07/`](expert-2026-11-07/). 151 passed: hard 57/60, expert 94/100. By model, claude-opus 40/40, claude-sonnet 39/40, codex-sol 40/40 and codex-luna 32/40. The failures are 5 `stale_code` (codex-luna × `otp-late`, 0/5) and 4 `gave_up`. One model fails at least 10%, not #325's two. No GLM ran; the DashScope GLM cell is a separate run, started 2026-11-16. Tokens per success and transcripts are not measured. That file proposes the #164 re-prioritization for the operator. The statuses below are kept as they were.

**Status, 2026-11-16: the 2026-11-07 throughput collection is published as raw measurement.** [`throughput-2026-11-07.md`](throughput-2026-11-07.md) publishes run `collect-20261107T112319Z-3344019`, protocol v2 (`fair-mail-comparison-v2`), on committed main `c95386e` with a clean tree: Swarmail, Mailpit and MailHog, 759,944 rows. `mail_compare admit` against [`history/2026-10-30-protocol.v2.json`](history/2026-10-30-protocol.v2.json) admits it, with the driver of main and with the driver of `c95386e`. The page gives each profile's medians with their spread and denominators, and Mailpit's 142 refusals at 1,000 fresh sessions (0 of 6 repetitions exact). It is raw measurement (`"evidence": false`, an unmatched storage profile, an unenforced local resource profile). Its waits are the common 100 ms poll for every target, so Swarmail's push wait is not measured (#351). It records no CPU time or memory, so it says nothing about cost to operate (protocol v4, #349). The report, manifest and index are committed beside the page. The 284 MB `samples.jsonl` is not committed; the page records where it is kept and its digest. What the top-level README may claim from this run waits for the proposed decision #349 calls for, which only the operator accepts. Until then the README and [`docs/guide/benchmarks.md`](../guide/benchmarks.md) quote no figure from it, and the statuses below are kept as they were.

**Status, 2026-11-09: the paid agent-suite comparison ran.** [`agent-comparison-2026-11-09.md`](agent-comparison-2026-11-09.md): 240 sessions on main `2e5c289`, four targets × three hard-tier tasks × four models × five trials. 236 passed: Swarmail 60/60, MailHog 60/60, Mailpit 59/60 and MailSlurper 57/60, which no test separates. Session wall time is reported there but measures the model and its context, not the server. Cost is unavailable. The throughput comparison is tracked in #349, and the status below is kept as it was.

**Status, 2026-11-02: one baseline, no comparison result.** The #151 paid
baseline exists: [`baseline-2026-11-01.md`](baseline-2026-11-01.md), 395 of
400 trials on main `a4f552d`, with its raw rows and report beside it. The
#309 hard tier has its paid run too: [`hard-2026-11-03.md`](hard-2026-11-03.md),
74 of 75 scored trials on main `8732445`. Its
claims are the eval suite's and are scoped in that file. This directory still
holds no final comparison run, comparison cost or loss record, because none of
those exists yet. One frozen collection is sealed and admitted as raw
measurement (*Collection (2026-10-30)* below); no figure from it is quoted or
read as a result. Nothing about the comparison, here or in the top-level
README, may be read as a measured claim about Swarmail, Mailpit or MailHog.
(Until 2026-11-01 this paragraph read "no results": no baseline existed.) The official competitor
artifacts are pinned, and each tag's source chain is now bound to captured
bytes. Every local proof below ran against the real executables. These are
untimed checks and labelled smoke runs, not collection.

**Status, 2026-11-07 (issue #339): the agent-suite comparison is built and
its free half has run. No paid session has, and nothing below is a comparison
result.** The operator widened #163 ("compare with all that we have shims
for"): Swarmail, Mailpit, MailHog and MailSlurper, on claude-opus,
claude-sonnet, codex-sol and codex-luna, no GLM. Decision 0129 (accepted) holds
the contracts. The runner serves all four targets; `scripts/compare-mail.sh
controls` ran the builtin oracle and null agents on the hard tier against each
of them; and one `measure --dry-run` verified every prerequisite and printed
the 240-slot plan. The planned paid run (the hard tier × 4 targets × 4 agents
× 5 trials) is the operator's to confirm and is #163's to run.

**Update, 2026-11-08: integrated with accepted 0130.** `main` took #340's
nine-target wire driver (accepted
[0130](../decisions/0130-eight-target-mail-comparison.md): source lock v4,
protocol v3) while this story was in review. The lock, the protocol, `history/`
and `sources/` here are `main`'s bytes, and the agent suite reads them: it adds
no lock version, entry or schema of its own. The agent suite's MailSlurper is
0130's `mailslurper-source-build` row, "built from source". The controls below
were rerun on the merged head. What 0129 owns of the lock work is superseded by
0130's lock v4, as 0129's 2026-11-08 addendum records.

**The MailSlurper that is measured is "built from source".** The operator
ruled on 2026-11-07 (0129's second addendum) that the published linux
executable's failure is a result, and that the comparison's MailSlurper is a
cgo build of the pinned release source. Accepted
[0130](../decisions/0130-eight-target-mail-comparison.md) (2026-11-08) pinned
that same executable in [`sources.lock.json`](sources.lock.json) as its own row,
`mailslurper-source-build`, and kept the official release as the separate
`mailslurper` row, which protocol v3 records as not starting. The agent suite's
target `mailslurper` names the service API its adapter drives; its executable is
the `mailslurper-source-build` row, and a product record bound to the official
row is refused by name. The lock is main's, byte for byte; this section only
reads it.

- *The published executable does not start.* `mailslurper-1.15.0-linux.zip`
  (`48f2f9ba…55f6`, member `0cd9416b…2627`) was built with `CGO_ENABLED=0`; on
  its default SQLite storage it exits with status 1 ("go-sqlite3 requires cgo
  to work. This is a stub"). The lock keeps it as the official `mailslurper` row,
  with its stderr
  ([`sources/mailslurper/mailslurper-official-failure.txt`](sources/mailslurper/mailslurper-official-failure.txt)),
  never launched by either driver.
- *The build.* `mailslurper` (`eb6cd97d…58ff`, 19942072 bytes) was built from
  the pinned source archive (`83f66f25…359f`) in
  `golang:1.18.1-bullseye@sha256:3b1a72af…` with `CGO_ENABLED=1`, verified
  modules and `go build -trimpath`
  ([`sources/mailslurper-source-build/mailslurper-cgo-provenance.md`](sources/mailslurper-source-build/mailslurper-cgo-provenance.md)).
  It links glibc 2.31 or newer. It is one build and not a reproducible one: a
  rebuild that differs is a new pin. It reports **v1.14.1 under tag
  `release-1.15.0`**, because the tagged source hard-codes that string and the
  published executable logs the same; the lock, the product record and this file
  say so. "Built from source" claims that these bytes were built from the
  pinned, tag-named source as recorded. It does not claim to reproduce
  upstream's release.
- *The tree is observed.* The lock binds the release commit `068acffd…1bd2` and
  its root tree listing (`5f29f08a…0729`). The verified source tarball,
  extracted into a new directory and added to a fresh git index, writes the same
  tree
  ([`transcripts/tarball-tree.txt`](agent-controls-2026-11-08/transcripts/tarball-tree.txt)).
- *The sources 0130 does not bind.* The lock binds the service controller, the
  route registration, the licence, the README and the config. The other files
  the adapter cites (SMTP and storage code, the query builder, `go.mod` and
  `go.sum`) are committed under
  [`agent-sources/mailslurper/`](agent-sources/mailslurper/), outside the
  0130-governed `sources/` tree. A digest table in `tests/mail_compare.rs` binds
  each file to its member of the source archive.

What the first real runs of that build showed, and the oracle and adapter now
read as they are (the captured corpus, [`wire-corpus/mailslurper/`](wire-corpus/mailslurper/),
is decoded in CI):

- **The AUTH asymmetry.** MailSlurper 1.15.0 has no SMTP AUTH command; the
  fixture omits the AUTH step for it; every other target receives AUTH PLAIN.
  The reviewed source says so, and the probe against the built executable
  (three runs, identical) confirms it: EHLO advertises no AUTH, and the `AUTH
  PLAIN` line draws `221 Bye`, twice (the source sends one goodbye per worker
  error, and the command goroutine's `break` only leaves its `select`), then a
  close, with no `235` and no `334`
  ([`transcripts/mailslurper-auth-probe.txt`](agent-controls-2026-11-08/transcripts/mailslurper-auth-probe.txt)).
  The published executable was not probed. The first run of the probe asserted
  exactly one `221 Bye`, and it failed on the second; the assertion now accepts
  one or two and nothing else.
- **Declared delivery semantics.** MailSlurper sends its `250` before it stores
  the mail, so `accept_implies_queryable` is `not-promised`; the labelled poll
  waits until the count is met. Its `to`, `from` and `message` filters are
  unescaped SQL `LIKE` substring matches (`ann@` also returns `joann@`), so the
  oracle uses the filter as a pre-filter and then keeps an exact `toAddresses`
  match.
- **What it stores.** One `body` string per mail; `boundary` and
  `transferEncoding` come back empty whatever the mail said. A plain-text line
  break is stored as `\n<br/>` and the text is HTML-escaped (`&` is `&amp;`). A
  multipart mail keeps **one part, its HTML part**: the plain-text alternative is
  not stored, and the listing still carries the part's base64 that `GET /mail/{id}`
  decodes. An unknown id is an empty item at HTTP 200, not an error. This is the
  backend variable being measured, stated and not hidden: an agent on MailSlurper
  has no text alternative for `recipient-crowd`'s mail (the confirmation link is in
  its HTML anchor), and the control reads that anchor only when a backend exposes
  no text at all.
- **The unused shelf upstreams.** smtp4dev, Inbucket and GreenMail (and the JRE)
  are on the shelf; they are outside the four named targets and Swarmail has no
  shim for them, so none is a target here.

**What was built and proved** (tests named in the commits): the adapters' generic
half behind a small backend interface, JSON-RPC batches in every adapter under
Swarmail's own bound, MailHog and MailSlurper adapters (source-verified general
operations only, nothing Swarmail-only emulated, hostile arguments refused before
any request), the wire corpus for all three competitors (MailSlurper's recaptured under
0130's pin and config file), the loopback bridge (16 in flight, one-line forwarding,
and a later `initialize` answered from the first because several clients reach one
stdio session), `matrix --target` (inputs bound before anything is spawned, the
adapter and its cleanup receipt, schema-3 rows only), the product and cost records
([`agent-comparison.json`](agent-comparison.json),
[`agent-comparison-cost.json`](agent-comparison-cost.json): cost `unavailable`,
never 0), and `swarmail-evals comparison-check`, which reads each prerequisite's
contents in the fixed order and names the first that does not hold.
`scripts/compare-mail.sh` no longer stops at `comparison-integration`.

**The free controls** ([`agent-controls-2026-11-08/`](agent-controls-2026-11-08/)):
`compare-mail.sh controls` ran once, for real, on the final head (the
receipts name it; it is after the merge of `main`'s accepted 0130) against the candidate's
`swarmail` and the three pinned executables, each target as its own command under
`timeout 600` inside one `taskset -c 0-31` wrapper (32 CPUs, nproc/4 of this
host), with one worker and `uptime` before and after
(`timing/`: each matrix took 39 to 51 s, and the host's one-minute load average
was 1.2 to 1.9 around them, on a shared 128-CPU host). 120 rows: on every target
15 oracle passes and 15 null failures with the task's idle class (`gave_up`); one
(task, agent, attempt) is the same fixture on all four targets; each target's
contract lists one outcome for every announced tool (Swarmail's seven
state-changing tools are listed `skipped_mutating`, and the others are called
read-only); the locked evals suite passed at the receipts' head. The MailSlurper
controls read `mailslurper-source-build`, the row 0130 pinned. The same run
re-proved the AUTH probe, every announced tool of each adapter and the digest
table of the adapter-cited sources against the verified pins and the source
archive
([`transcripts/`](agent-controls-2026-11-08/transcripts/)). `compare-mail.sh
measure --dry-run` with every prerequisite genuine exits 0, prints the 240-slot
plan and names two pending items, the CI run and the operator's authorization
([`dry-run.txt`](agent-controls-2026-11-08/dry-run.txt)). The 2026-11-07 controls
this replaces bound the old head's `swarmail`, adapter and harness digests, which
the merge changed, so they were rerun and removed, not patched.

**The order of the paid run.** `measure` runs one matrix per target, in the
record's target order, and each matrix runs its tasks, then agents, then
attempts: the record's `order` is "target, then task, then agent, then attempt",
and the dry run prints that plan. A task and attempt still see the same fixture
on every target, because each cell's seed derives from (master seed, task index,
task, agent, attempt) and every target's matrix is the whole hard tier. The cost
of this order is that a target's slots are consecutive in time, so a slow drift
of the host or of a vendor's service lands on one target rather than on every
target alike; the report must say so with any difference it claims.

**The MailHog adapter has no read-by-id tool.** When 0129 built it against lock
v3, MailHog's only route to one message, `GET /api/v1/messages/{id}`, was in no
document that lock bound and no reviewed source stated it, so it was not
source-verified and the adapter did not offer it. The list and search tools
already return each message's headers, body and raw MIME. Lock v5
captures the tagged `docs/APIv1.md`, which documents the route, and protocol
v4's native client reads by id through it (#431). The adapter's published
inventory stays as 0129 proved it. The wire driver's own fidelity read of that
route is unchanged and stays listed as unresolved in protocol v3, which stays
as frozen.

**What only CI or the operator proves:** the brokkr bundle-compile gate (this
sandbox has no brokkr binary; it runs in verify), CI's required contexts, the
receipts' `ci` item (pending), acceptance of 0129, the operator's confirmation of
the 240 paid sessions (#163), and the model CLIs' own negotiation with the bridge,
which the bridge logs in the first paid session and the free controls do not
claim. The PR is held for the operator, because `scripts/compare-mail.sh`
changes. #340's lock is integrated, not contended: this branch changes no frozen
byte of it.

## What exists, and what does not

| Deliverable (spec) | State |
|---|---|
| Source pins: [`sources.lock.json`](sources.lock.json) is lock v5 since protocol v4's freeze on 2026-12-06 (story E, #436, below); lock v4, active from 2026-11-07 (see *Eight targets* below), is [`history/2026-11-07-sources.lock.v4.json`](history/2026-11-07-sources.lock.v4.json), byte-identical; the lock v3 the 2026-10-30 collection ran under is [`history/2026-10-30-sources.lock.v3.json`](history/2026-10-30-sources.lock.v3.json), byte-identical, and its Mailpit and MailHog rows below are unchanged | **Artifacts pinned and tagged sources bound; build provenance unknown.** Mailpit v1.32.0 and MailHog v1.0.1 are pinned by asset and executable digest. Each tag's captured ref → annotated tag → commit chain and the commit's untruncated tree listing are committed under [`sources/`](sources/). Every repository document (licence, API, setup README, reviewed source) is bound by size, SHA-256 and git blob id to its path in that tree, and rechecked whenever the lock is used. Nothing ties either executable to its tagged commit, so `binary_build_provenance` stays unresolved and the lock makes no built-from claim. |
| Method: [`protocol.json`](protocol.json) is protocol v4, **frozen** on 2026-12-06 and not yet collected (story E, #436, below; *dated note, 2026-12-07 (#487):* collected on 2026-12-06 and published as raw measurement in [`v4-2026-12-06.md`](v4-2026-12-06.md)); protocol v3, **frozen** on 2026-11-07 and not yet collected (*Eight targets* below; its one attempt, on 2026-12-06, could not be sealed and is unpublished, #437 below; *dated note, 2026-12-07 (#491):* collected again on 2026-12-07 from main `7cb9fdd9`, admitted and published as raw measurement in [`v3-2026-12-07.md`](v3-2026-12-07.md)), is [`history/2026-11-07-protocol.v3.json`](history/2026-11-07-protocol.v3.json), byte-identical; protocol v2 is [`history/2026-10-30-protocol.v2.json`](history/2026-10-30-protocol.v2.json), byte-identical | **Frozen as protocol v2** (`fair-mail-comparison-v2`, superseding draft-3; the draft-2 and draft-3 bytes are kept under [`history/`](history/) and still read as version 1). It declares the limited official-artifact claim (no built-from claim), per-target backend, cap, prune and compression facts under the explicitly **unmatched** storage profile, the **unenforced local** resource profile, the common 100 ms poll, the driver's 40 s wait operation bound and the adapter's derived bounds and schema digest. `wait-best` is not a declared profile: it stays blocked. Two frozen collections are admitted as raw measurement, and neither is evidence: the 2026-10-30 run on an uncommitted tree (*Collection (2026-10-30)* below), and the 2026-11-07 run on committed `c95386e`, published in [`throughput-2026-11-07.md`](throughput-2026-11-07.md). The #151 baseline now exists ([`baseline-2026-11-01.md`](baseline-2026-11-01.md)); no comparison control or final contract does. |
| Wire driver: `benches/mail_compare.rs` | Built. Its polls now use the adapter's tested wait rule, and its scans refuse short nonfinal pages. A three-target smoke run against real Swarmail, Mailpit and MailHog seals and admits (`tests/mail_compare.rs`, ignored tests below). This is a smoke run, not evidence. Owned-bind corroboration and a cleanup worker that survives cancellation (T3), including the failed-drain-join arm, are **built and proved locally on Linux** (see *Method, as built*). Admission now recomputes the plan from the protocol, requires a proved cleanup receipt per launch and refuses a report that is not the arithmetic of its rows. The launch-level refusal of a foreign bind is proved through the kernel reading it rests on, not by forcing the reservation race, which needs no seam and has none. |
| Mailpit MCP adapter: `mail_compare mailpit-mcp` | **Built and proved locally.** It speaks MCP 2025-03-26 over stdio. Its tools are list, search, read and a labelled client-side poll, each a translation of the captured Mailpit API. It was tested against real Mailpit over real SMTP. Each call's time frame starts at admission (see below). Final client negotiation (#151/#152/#153) is not proved by these tests. JSON-RPC batches are now answered under Swarmail's bound (#339). |
| One command: `scripts/compare-mail.sh` | Built. `local` runs the driver as a labelled smoke run; `collect` runs the frozen protocol after the driver's own readiness check and admits it against that protocol. `controls` needs only the product record and the executables and runs the free oracle and null rows; `evidence` and `measure` stat the prerequisites in their fixed order (baseline, final contracts, controls, coordination receipts, cost basis, identity, full product), build the eval crate (`eval-build`) and run the verifier, which names the first prerequisite whose contents do not hold. A paid `measure` also needs `--authorized-product` equal to the product id. The `comparison-integration` refusal is gone. Only an authorized `measure` starts paid agents; it ran once, on 2026-11-09 ([`agent-comparison-2026-11-09.md`](agent-comparison-2026-11-09.md)). |
| Eval integration: comparison target, envelope and controls (T7–T9) | **Built; the free controls ran on all four targets.** `matrix --target` serves Swarmail natively and each competitor through its adapter behind the runner's bridge; the oracle solves each hard-tier task with that backend's own tools, and the null agent fails with the idle class. See the 2026-11-07 status above and [`agent-controls-2026-11-08/`](agent-controls-2026-11-08/). The paid run followed on 2026-11-09 ([`agent-comparison-2026-11-09.md`](agent-comparison-2026-11-09.md)), with the controls rerun on its head in [`agent-controls-2026-11-08-main/`](agent-controls-2026-11-08-main/). Cross-checkout #148/#201 shared-admission and CI receipts are unproved. |
| Evidence admission (T10) and the dossier (T11–T12) | **Reporting arithmetic built; one paid run cited, no dossier.** `report::cite_comparison` cites protocol, attempts and the whole denominator for every cell and refuses mixed protocols and repeated coordinates; `report::dossier` refuses, naming the first of baseline, final contracts and cost basis that is missing. Both are proved on synthetic rows only, so they are arithmetic proofs and not data. The prerequisites are now verified by content (`comparison-check`), in the fixed order, on real bytes in the eval crate's tests and on the committed controls. The #151 baseline now exists ([`baseline-2026-11-01.md`](baseline-2026-11-01.md)), but nothing admits it as a comparison input; there is no reconciled final MCP contract, and no comparison cost record (the basis is `unavailable`). The operator-confirmed paid comparison ran on 2026-11-09: its 240 rows are cited by `comparison-cite` in [`agent-comparison-2026-11-09/cite.json`](agent-comparison-2026-11-09/cite.json), and no dossier is built from them. |

These rows are open, not waived. The story is incomplete until genuine
evidence is admitted (spec AC12–AC14). Passing local tests does not count
as comparison evidence. The historical locks stay unchanged:
[v1](history/2026-10-28-sources.lock.v1.json), the stopped candidate's
unverified draft, and [v2](history/2026-10-28-sources.lock.v2.json), whose
`source_revision` meant built-from. Each is read only by its own reader,
and nothing launches from either.

### Acceptance ledger (2026-10-29)

*Since this dated ledger (2026-11-02):* the #151 baseline landed
([`baseline-2026-11-01.md`](baseline-2026-11-01.md)), #152 and #153 merged
(#288, #282), #201's eval CI gating landed (#300) and #219 closed (#267).
On 2026-11-16 a v2 collection of committed bytes (`c95386e`, clean tree)
was published as raw measurement
([`throughput-2026-11-07.md`](throughput-2026-11-07.md)). It supplies the
"collection of committed bytes" that AC5–AC7 lists as missing. The row's
other missing items stay open.
The rows below are kept as recorded; no comparison criterion has closed.

Every criterion is open. "Proof so far" names local tests in
`tests/mail_compare.rs` or `evals/`; none is a collection or a CI receipt.

| AC | Proof so far | Missing | Owner |
|---|---|---|---|
| AC1 method | protocol v2 frozen; one refusal test each for a changed method, schema, product, false parity and cumulative cap overflow; draft-2 and draft-3 archived byte-identical | the admitted 2026-10-30 collection exists as raw measurement only (the method is not yet used for any claim) | implementer / operator |
| AC2 competitors | `the_tag_chain_and_every_blob_are_rechecked_against_the_captures`, real-binary tests | build provenance (upstream); finalization-time executable recheck | upstream / implementer |
| AC3 adapter | wait-frame and poll proofs on a paused clock; real SMTP → Mailpit → MCP | final client contracts (#151/#152/#153), batches | #151 / implementer |
| AC4 controls | the runner serves every target through the bridge; oracle and null controls ran on all four ([`agent-controls-2026-11-08/`](agent-controls-2026-11-08/)) | none: the paid run is [`agent-comparison-2026-11-09.md`](agent-comparison-2026-11-09.md) | operator |
| AC5–AC7 throughput, waits, limits | smoke runs; scan and censoring tests; accounting recomputed from raw rows; storage facts probed against the real binaries; one frozen collection interrupted on 2026-10-29, then one completed, sealed and admitted on 2026-10-30 as raw measurement with Mailpit's own 421 refusals recorded (*Collection (2026-10-30)*) | best wait; a collection of committed bytes (the admitted run is `candidate_dirty` true); a collection under a matched storage and enforced resource profile; any claim beyond raw measurement | operator |
| AC8–AC9 lifecycle, privacy | launch/cleanup/privacy tests; T3 worker, hold, cancellation, forced-death, TERM-resistant, output-pressure and bind-ownership tests; real-competitor launches corroborated | CI (Linux and macOS) receipts; a forced reservation race | CI / implementer |
| AC10 schema/replay | eval suites pass on the repaired sources; comparison variant validated and refused by native readers | retained replay of comparison rows | implementer |
| AC11 one command | delivery modes refuse with their phase; one negative test per prerequisite; a real `controls` run and a real `measure --dry-run`; the paid delegation proved only with a stand-in verifier and no agent | a paid `measure` (operator authorization) | operator |
| AC12 eval readiness | standalone fmt, clippy and full default-threaded suite | #148/#201 cross-checkout coordination; CI receipts | #148/#201, CI |
| AC13 dossier | none | genuine #151 baseline, finals and costs | operator (T11) |
| AC14 honest claims | report censoring/denominator tests; citation arithmetic and dossier refusal on synthetic rows | admitted data | implementer after T11 |
| AC15 gates | local house gates on the candidate | CI-owned jobs, engine verification | verify seat, CI |
| AC16 delivery integrity | none | inherited HIGH review-integrity residual with its original references, #219, five protected reviews, operator acceptance of 0090–0093 | operator, panel |

### Roster, engine and residual rows (2026-10-29)

| Row | Examined | Not examined | State |
|---|---|---|---|
| Roster and engine (clarification Q1) | Accepted decision 0099 (claude-careful, operator, 2026-10-29, recorded with 0098 on `repair/claude-careful-recipe`) governs this delivery: Haiku 5.5 intake, Sonnet 5.5 implementation, five protected reviews (Fable correctness, Flash security, Flash guarantees, local Spark GLM-5.3-Flash tests, Opus independent), no Codex seat; the T14 Terra/Astra roster is historical. The run executes on host engine brokkr a9893b4 (brokkr decision 0096). The candidate keeps its pin to 731189f-p3: `bundles/self/tooling.json` binary SHA-256 `ab93555806ee4ac402457e40c18250f0eead8e6a0588eb8c508682fe0c6a885f`, equal to `.forge/bin/brokkr` as hashed in this checkout. | The a9893b4 engine itself, brokkr decision 0096 and the 0098/0099 texts: no a9893b4 bytes, build receipt or decision text exist in this worktree, and neither 0098 nor 0099 exists on this branch or is imported here. | Not re-pinned. `brokkr compile` proves the pinned engine; every record names which engine it means. **Superseded 2026-10-30:** main's #279/#280 re-pinned the candidate to `swarmail-engine-a9893b4-p4` (`.brokkr/recipes/self/tooling.json`, binary SHA-256 `29dc3309…`); the `.brokkr/state/bin/brokkr` the earlier implement seat hashed was `ab935558…`, which was *not* that pin, so that seat's `brokkr compile` ran on an unpinned binary and is not the pinned proof. **Corrected 2026-10-30:** in this checkout `.brokkr/state/bin/brokkr` now hashes to `29dc3309…`, equal to `tooling.json`, and the verify seat's compile for head `25c0854` ran that pinned binary. Likewise 0098 and 0099 now exist on this branch as accepted decisions, the folder layout is `.brokkr/` (0100), and the `bundles/self` and `.forge` paths in this row are historical. |
| Inherited HIGH review-integrity residual and #219 | The stop event mentions the residual without original finding IDs; #219 is a separate open item; the pinned engine's identity and digest as above. | The a9893b4 engine and decision 0096 against the residual; the original HIGH finding references, which are absent here. | **Open**: no panel verdict and no closure by this delivery, and no upstream-merge repair. The committed, proposed 0081 note records closure for the pinned binary by a re-run on those bytes (the record's claim, not this change's). It goes to the five-member protected review. Pointer, 2026-10-30: the dated notes in *proposed* 0081 (0081 is not accepted) record the routing proof on the three-patch pin and then on the four-patch pin the candidate carries; see *Still open after this record*. |

## Competitor sources and observed behavior

Checked on 2026-10-29 inside the delivery sandbox, against read-only GitHub
API captures the host supplied on 2026-10-28. There was no network, so
nothing was fetched or authenticated here. The hashes and git blob ids show
local consistency only. Both tags are unsigned, and a tag's commit is the
source's identity, not proof of what either executable was built from.

| Fact | Mailpit | MailHog |
|---|---|---|
| Release | [v1.32.0](https://github.com/axllent/mailpit/releases/tag/v1.32.0), published 2026-10-22; `target_commitish` is the branch `develop` | [v1.0.1](https://github.com/mailhog/MailHog/releases/tag/v1.0.1), published 2020-08-11; `target_commitish` is the branch `master` |
| Asset | `mailpit-linux-amd64.tar.gz`, sha256 `4b5993c978e8604c70d43927e2ad103b311bba3b1822fa0cf1d4ee4ec890a93c`, **equal to the digest in the release metadata** | `MailHog_linux_amd64`, sha256 `e2ed634ded49929f089b20045581955ed217672078fd86082dd7a6c67c5d09c7`, **locally computed**, because the release metadata publishes no digest |
| Executable | archive member `mailpit`, sha256 `262cfa28fae4554be198d1fea5ef83c0f8299317876d658623711c629a8edec8`; `version` prints `mailpit v1.32.0 compiled with go1.27.3 on linux/amd64` | the asset itself; `-version` prints `MailHog version: 1.0.1` |
| Tagged source | annotated tag `c00f93d0a78967e9f84c291eb34ab73386fdbe0c` → commit `ce798cfd781ef07b321427fc5082b3eebdcae460` ([ref](sources/mailpit/mailpit-ref.json), [tag](sources/mailpit/mailpit-tag.json), [tree](sources/mailpit/mailpit-tree.json)) | annotated tag `056259cd4133e22624340741776709bb46eb9ae9` → commit `0441dd494b03c9255a9b8e90e3458ebb115eacff` ([ref](sources/mailhog/mailhog-ref.json), [tag](sources/mailhog/mailhog-tag.json), [tree](sources/mailhog/mailhog-tree.json)) |
| Build provenance | unknown: no attestation, reproducible build or build record | unknown: no attestation, reproducible build or build record |
| Setup document | [README.md](sources/mailpit/mailpit-readme.md) at the tagged commit | [README.md](sources/mailhog/mailhog-readme.md) at the tagged commit |
| Licence | MIT, Ralph Slooten ([text](sources/mailpit/mailpit-license.txt), byte-identical to the archive's `LICENSE`) | MIT, Ian Kent ([text](sources/mailhog/mailhog-license.txt)) |
| API document | OpenAPI 2.0 "Mailpit API" v1 ([captured](sources/mailpit/mailpit-swagger.json)) | Swagger 2.0 "MailHog API" 2.0.0 ([captured](sources/mailhog/mailhog-swagger.json)) |
| Storage as launched | `--database` in the owned scratch (a SQLite file, **not memory**) and `--max 10000`. Without the flag Mailpit keeps 500, which cannot hold a 3,000-message exact count. | `-storage memory`; `-h` lists no retention cap |
| Wait or stream facility | A websocket notification hub (`server/websockets/hub.go`, [retained](sources/mailpit/mailpit-websockets-hub.go); `client.go` reviewed and bound by digest). See below. No best wait is selected. | A websocket hub in the vendored MailHog-Server package (`hub.go`, `connection.go`, reviewed and bound by digest); the README also advertises EventSource. See below. No best wait is selected. |

What the reviewed source shows, and what it does not (the lock's `wait.finding`
states each in full):

- **Mailpit.** Notifications go to registered websocket clients only. With
  no client counted the broadcast is skipped. Each broadcast is handed to
  the hub from a new goroutine, so separate broadcasts have no fixed order.
  A client whose 256-message queue is full is dropped. The upgrade response
  is written before the client is registered, and nothing acknowledges
  registration.
- **MailHog.** The hub drops a connection whose 256-entry queue is full, and
  `Broadcast` blocks until the hub takes the message. Here too, the upgrade
  response is written before registration, which nothing acknowledges.
- **Neither** reviewed subset shows which route serves the hub, which
  producer broadcasts new mail or when relative to storage, or any replay
  after a gap. MailHog's EventSource body was not captured. So these
  sources establish no lossless subscribe-before-scan wait, and they do not
  exclude other mechanisms. A dropped notification is a lost notification,
  not lost stored mail. `client.go` (Gorilla WebSocket header, BSD-style
  licence text not captured) and the vendored MailHog-Server files (licence
  file not captured) are not committed here. Each is bound in the lock by
  size, SHA-256 and git blob id, cross-checked against the retained tree.

Where the documents and the pinned executables disagree, the decoders follow
the executables and the disagreement stays recorded. These differences were
observed against the real binaries:

- **Mailpit.** `total` is always the mailbox size, and the match count of a
  search is `messages_count`; scans end on `messages_count`. Every list or
  search page also carries an undocumented `count`. `/api/v1/message/{ID}`
  marks the message read: an `is:unread` search drops by one per read. For
  an HTML-only message the served `Text` is derived from the HTML. The
  driver's storage-fidelity check therefore parses the documented
  `/api/v1/message/{ID}/raw` with the crate's own MIME parser, while the
  adapter passes the served Text through unchanged. An unknown ID gives
  `404`. A bad `start` or `limit` is silently coerced (`limit=-1` returns
  everything), so both clients bound and validate their own inputs. Without
  `--smtp-auth-accept-any` Mailpit does not advertise AUTH. With it, the
  AUTH user is recorded as `Username`, but there is one shared mailbox.
- **MailHog.** The v2 Swagger documents `messages` and lowercase `id`, and
  calls the search `total` the number of stored messages. The executable
  answers with `items` and uppercase `ID`, and its search `total` is the
  match count. `/api/v1/messages/{id}`, the stored raw message that
  fidelity is checked against, is described by no captured document, and
  its primary attribution remains open. An unknown ID gives `200 null`.
  AUTH PLAIN is accepted for any user.

## The Mailpit MCP adapter

`mail_compare mailpit-mcp --endpoint http://127.0.0.1:PORT --sources
docs/evals/sources.lock.json` serves MCP 2025-03-26 on stdin and stdout.
The caller (later, the eval owner) starts and owns Mailpit. The adapter
refuses any endpoint that is not a literal loopback socket, and it refuses
a lock that fails validation or document recheck, or that pins no Mailpit.
Results are Mailpit's own JSON in one text content block.

| Tool | Translation | Closed arguments |
|---|---|---|
| `mailpit_list` | one page of `GET /api/v1/messages` | `start` 0..100000 (0), `limit` 1..250 (50) |
| `mailpit_search` | one page of `GET /api/v1/search` | `query` 1..4096 bytes, `start`, `limit` |
| `mailpit_read` | `GET /api/v1/message/{ID}`, which **marks the message read** | `id` 1..512 bytes, path-encoded |
| `mailpit_wait` | a **client-side poll**, not a Mailpit facility: a complete paged search at once, then one 100 ms after each completed scan, until `timeout_ms` from admission; `found` (a scan that ended in time matched), `late` (first matched by a scan that ended after the cutoff; censored) or `timeout` (answered at or after the cutoff: no scan saw a match, not proof of continuous absence) | `query`, `timeout_ms` 1..20000 (the 30 s operation ceiling less one 10 s request bound) |

The adapter has no admin, send, delete, release, tag, chaos, screenshot or
link-check tool. It adds no task hints, extraction, cache, index or
prefetch, and it emulates no inboxes. Its bounds are engineering ceilings,
not upstream limits:

- 64 KiB per input line;
- eight admitted tool calls, one running at a time, with the input still
  read while it runs;
- 1 MiB per reply;
- 10 s and 16 MiB per HTTP request, and 16 MiB for a whole operation;
- 100 pages per scan and 1,000 requests per operation;
- a 30 s operation ceiling counted from admission, queue time included, and
  never extended: a wait's last scan may finish one full request bound after
  its cutoff, so the admitted `timeout_ms` maximum is derived as the ceiling
  less that bound (20 s) and a longer wait is refused, never clamped; a
  client that wants more observation makes a second call; a call whose
  ceiling passed in the queue sends nothing;
- a 10 s output and cleanup bound.

A repeated ID, a moving count, a short or empty page before the count, or a
wrong `start` echo is an error, never a shorter success. The next page
starts where the received ones end, never at a fixed stride. A complete
walk is still not a snapshot: churn that keeps the count can pass these
checks, so exact-count verification runs only on quiescent storage. A
scan still running at the allowance, a budget, a transport failure and
cancellation are errors, never an empty success. Cancellation and
EOF abort the running call, and unanswered queued calls are dropped. Errors
are fixed strings that echo no input.

## Method, as built

The protocol fixes the targets, the authored corpus (seed and kinds), every
profile's counts, sessions, connection reuse, deadlines and repetitions, the
counterbalanced target orders (one permutation per repetition), retention,
resources and the statistics. The validator refuses all of the following:
unknown, duplicate or missing fields; out-of-range counts; a workload that
would overflow a declared retention cap; an order that is not a permutation;
a poll with no frozen interval; a native wait claimed for a target that has
none implemented; and a superseding protocol that gives no change reason.
Collection also needs a `frozen` status, an empty `unresolved` list, a budget
that is actually enforced, retention equal to each competitor's launched cap,
and a complete pin for every competitor, and the best wait for `wait-best`.
Lock v3 validates each pin: the official repository, tag page and
release-asset URL; a tagged source with a full tag object and commit (a tag
name refuses), proved by the captured ref, tag and tree; a build provenance
that is unresolved or cites a captured build-evidence document (a tag or
source capture refuses); repository documents attributed to their path at
the tagged commit and API captures to the official API; a digest basis that agrees with the release metadata (an
upstream basis needs the published digest, while a locally computed one may
carry none); archive versus executable digests; a version report naming the
tag; a permissive licence; captured documents confined to `sources/<target>/`
and rechecked by digest; and a launch template whose cap flag equals the
stated retention. Any missing fact is a named gap, never a placeholder.

Protocol v2 adds the sections version 1 never carried, and the validator
holds each to what the code is built with: the claim scope (official
artifact, or built-from, which refuses while binary build provenance is
unresolved), a storage profile (`matched_memory` refuses unless every target
uses the memory backend and one cap), per-target backend, cap, prune
behavior and compression, a resource profile (an unenforced budget collects
only as `unenforced_local`), the common poll every poll observation uses,
the driver's wait operation bound (the longest wait plus one request bound),
the adapter's bounds, wait method and `tools/list` digest, and one product
per target that must equal the lock's release tag and executable digest. A
wait instance's present and future sends count against every declared cap,
beside each throughput instance's warmup and measured mail. Version 1 drafts
carry none of these and can never collect.

Facts the protocol states that a probe of the pinned executables supports,
and what it does not: Mailpit's `--max` flag sets its cap, and with a cap of
5 and 8 messages sent it did not evict within 20 s, so eviction is not
synchronous with acceptance, its order and timing are not established
(`prune: unestablished`), and the workload never reaches the 10,000 cap.
MailHog's help lists no cap flag, and 1,200 messages all stayed listed; that
bounds what was observed (`no_cap_observed`), not unlimited storage. Mailpit's
compression is its default level 1, read from its help and not set by the
launch.

Every profile runs on a fresh instance the driver owns. The child gets its own
process group and a closed environment: `PATH`, `LANG`, a private `HOME`,
`TMPDIR` and `XDG_*`, and nothing inherited. stdin and stderr are `/dev/null`,
the open-file ceiling is enforced through `setrlimit`, and scratch
directories are 0700. Readiness means the SMTP banner `220` and a `200` from
the HTTP listing before the startup deadline, and then both binds
corroborated: on Linux every listening socket that accepts at each address
(wildcard and v4-mapped ones included) must be held by a member of the
owned process group, read from `/proc`. A foreign, ambiguous (shared with
a non-member), absent or unreadable bind refuses the launch after
cleaning it up. Elsewhere ownership is unknown, so every launch refuses,
and the driver's launching tests are ignored off Linux.

One cleanup worker per launch owns the child from spawn to disposal. The
owner tells it to stop, or is dropped (a cancelled launch, an interrupted
run), and either way the worker performs the whole cleanup within one
composed budget: half of it is the leader's grace after SIGTERM, and the
forced group kill, the group's disappearance, the output drain and the
listener probes share the rest. Teardown reaps the child and checks that
the group and both listeners are gone and the scratch is removed. A drain
the budget cuts off is aborted and awaited, and a failed one proves
nothing. The driver settles every worker before it exits, an interrupted
run included, and reports whether cleanup was proved. An interrupted run is
never sealed either way. A worker that fails proves nothing, and its group
guard still kills the group. So does a worker dropped with the runtime
(forced death), and that leaves the scratch for the operator. If cleanup
cannot be proved, all later work stops. Before `index.json` is written,
each launched executable is hashed again, and bytes that changed since
launch refuse the seal.

Measurements use the controller's monotonic clock in nanoseconds:

- **Throughput.** Closed-loop workers each keep one delivery outstanding.
  Every message gets exactly one row: `accepted`, `rejected`,
  `failed_before_terminator`, `ambiguous` (anything after the final dot
  left the client) or `unstarted` (cut off by the send deadline). Nothing
  is retried. A competitor's own refusal of a session (a reply code before the
  terminator, such as Mailpit's `421 4.3.2 Too many connections`) is a
  measured `failed_before_terminator` row that keeps its code and reads
  `connect: refused`. It is counted in `refused`, makes the cell inexact and
  is never retried, throttled or tuned away. No documented Mailpit flag or
  `MP_*` variable governs that limit in the pinned release (binary
  observation only: the SMTP server source is not in the source capture, so
  the cap's value and semantics are unsourced), so no equivalent setting was
  applied: that would be an undocumented fairness change. The launches are
  therefore asymmetric, and the argv in each launch receipt shows it: the
  candidate is started off its default, `--max-sessions 1000` (its compiled
  cap of 256 would refuse the 1,000-session profile), while Mailpit and
  MailHog run as shipped with no session setting. The comparison does not
  claim the refusals' cause. *Accepted per second* = accepts divided by the send window
  (first start to the last worker's end). *Verified per second* = accepted
  ids observed on the server divided by the window from the first start to
  verification completion. After both windows close, every visible id is
  checked for its subject, text and HTML. This check is untimed.
- **Waits.** *Present*: the mail is acknowledged, then the wait is invoked,
  and latency = observed − invoked. *Future*: the wait is issued first, and
  latency = observed − send start. Issuing a request is not the server
  subscribing. *Empty*: a token that is never sent. Its expected outcome is
  a timeout, which is censored. A match first seen by a poll scan that
  ended after the cutoff is `late`: kept, but censored like a timeout. The
  signed offset observed − ack is kept as is and is never clamped. A
  timely answer carrying any other message is `unrelated`; a late one stays
  `late` whatever it carried. *Native* (Swarmail's await) and *poll* (the common client
  path at a frozen interval) are separate profiles.
- **Statistics.** Nearest-rank p50/p95/p99 over the successful samples,
  with sample and censored counts beside them. An empty set gives `null`.
  No latency threshold is a correctness assertion.

A run directory is created new (0700) and every file in it is created once
(0600). The manifest is written before launch, the rows stream into
`samples.jsonl`, and `report.json` is derived purely from those rows.
`index.json` (SHA-256 and length per artifact) is written only after cleanup
is proved and every row has passed validation against the manifest's plan.
Admission refuses any of the following: a directory with no index, an
altered, extra or missing artifact, a truncated, foreign, duplicate or
unplanned row, and a row count that differs from the plan. A run counts
only through `mail_compare admit DIR PROTOCOL`, which also recomputes the
plan from the protocol (a strict prefix declared by the manifest never
admits), needs a proved cleanup receipt for every launch and checks the
report's cells against the rows, refusing a report of another version by
name and a differing cell by its first differing path. Each throughput cell reports requested
(`attempted + unstarted`), unstarted, the scheduled sessions, the retention
cap, admitted (accepts) and refused (rejected plus failed before the
terminator), and every report states its claim scope and storage and
resource profiles. Hashes show that
the files agree with each other. They do not authenticate the files against
a hostile user on the same uid.

Smoke runs (`--mode smoke`, the `local` command) are labelled as such and
carry `"evidence": false`. Smoke numbers measured while building this are
not published here. They come from one machine, one target and a draft
method.

## Reproduce

Prerequisites: Linux with `/proc`, the pinned Rust toolchain, a vendored or
pre-fetched cargo registry (builds run with `--locked --offline`), and this
checkout. For competitor runs you also need the pinned Mailpit and MailHog
executables, with the digests in `sources.lock.json`. Use disk-backed output
and scratch paths, not a RAM tmpfs.

```bash
bash scripts/compare-mail.sh                       # usage; launches nothing
# three real targets against the smoke fixture (smoke, never evidence); the
# protocol-2 era lock lives under history/, so name where its documents are:
bash scripts/compare-mail.sh local --output target/mail-compare/smoke-3 \
  --protocol tests/mail_compare/three-target-smoke.json \
  --sources docs/evals/history/2026-10-30-sources.lock.v3.json --documents docs/evals \
  --mailpit /path/to/pinned/mailpit --mailhog /path/to/pinned/MailHog
# the real-binary proofs (ignored by default; they fail, not skip, without the variables):
MAIL_COMPARE_MAILPIT=/path/to/pinned/mailpit MAIL_COMPARE_MAILHOG=/path/to/pinned/MailHog \
  cargo test --locked --test mail_compare -- --ignored
```

Pointing `local` at a full protocol launches its whole workload as a smoke
run, which is still not evidence (the committed protocol is now the frozen v4,
collected only by `collect-v4`; protocol v3 and lock v4, and protocol v2 and
lock v3, under `history/` still can, each with its own lock and
`--documents docs/evals`, and v3's smoke over
`tests/mail_compare/eight-target-smoke.json` launches every declared row).
The driver's `check` reports whether the protocol and lock admit collection.
`collect --output DIR --mailpit BIN --mailhog BIN` with a v2 or v3 history
pair runs that frozen protocol once (never
resumed or overwritten) and then admits it against that protocol; it takes
about 14 minutes on the box this was developed on, so run it somewhere that
is not bounded to 10 minutes. `collect` exits 1 when the run is sealed and
admitted but a workload failed somewhere (for example a competitor's refusal);
only exit 2 means the run did not complete.
*Correction, 2026-12-06 (#437):* the 14 minutes are not a v3 figure. The
one full v3 collection so far ran for about 11 h 17 min and ended with exit 2
at the seal, because its `samples.jsonl` outgrew the 512 MiB artifact bound
the driver then had: the driver as it was could not collect and seal v3. It
is incomplete and unpublished (*Protocol v3's full collection and the
artifact bound* below, which also gives the bound that replaced it).
*Dated note, 2026-12-07 (#491):* a second full v3 collection ran from main `7cb9fdd9`
with that bound for about 10 h 57 min, was sealed and admitted, and is
published in [`v3-2026-12-07.md`](v3-2026-12-07.md).
`controls`, `evidence` and `measure` exit 2 naming the first missing
prerequisite. The `comparison-integration` refusal is gone (accepted 0129 §9).
`measure --dry-run` verifies the prerequisites, prints the plan, opens no
wrapper configuration and launches nothing.

### Collection attempt (2026-10-29)

One `collect` run was started on candidate 5971ae2 (clean tree) with the two
digest-checked executables, and was interrupted by SIGINT at the seat's
10-minute command bound: 501,941 rows written of about 760,000 (382,086
fixed-count send, wait and verification rows plus one visible row per id),
through repetition 3 of 6, with all 179 launches' cleanup proved. It stayed
incomplete and unsealed, has no index and was never admitted, so none of its
rows is data and none is quoted. Two earlier attempts were killed when
their command ended and were deleted unread. The ledger row for the frozen
collection therefore reads **not completed**; nothing was relabelled.

### Collection (2026-10-30)

One `collect` ran the frozen protocol (`fair-mail-comparison-v2`) to
completion in the implement seat, on the implement seat's *uncommitted* tree
(the manifest records `candidate_commit` `62c6a47` and `candidate_dirty`
true, so the run is not bound to committed bytes and the verify seat did not
re-collect; it is not the committed-tree collection proposed 0091 §1 calls
for), with `swarmail --max-sessions 1000` and the
4096-connection backlog.

- Run `collect-20261029T232943Z-5` (the driver's own clock-stamped id; it
  was started 2026-10-29 23:29 UTC by the box's clock), 126 throughput
  cells, 760,077 rows, report version 2, every launch's cleanup proved.
- `scripts/compare-mail.sh collect` exited **1** (`WorkloadFailures`: Mailpit
  `stress-c1000-fresh` reps 1, 2 and 5 are not exact counts). Exit 2 did not
  occur. The script's own admission passed, and an explicit
  `mail_compare admit <dir> docs/evals/protocol.json` exited **0**.
- `index.json` SHA-256 `eb8db6b129ff86ea6861f476bd384a2e121e8a738b42a1c4000c5219f6a928ba`
  (manifest `b0ac6f41…`, report `230e5e6d…`, samples `24fb2508…`). The run
  directory (about 270 MiB) stays under `target/mail-compare/` and is not
  committed.
- Mailpit `stress-c1000-fresh`, 3,000 requested per repetition: rep 0, 3 and 4
  admitted 3,000 with 0 refused; rep 1 admitted 2,996 and refused 4; rep 2
  admitted 2,999 and refused 1; rep 5 admitted 2,996 and refused 4. All 9
  refusals are rows with `failed_before_terminator`, code 421 and reason
  `connect: refused`; none is ambiguous or unstarted. They were not retried.
  Swarmail and MailHog were exact in all six repetitions of that profile. No
  other cell of the 126 is inexact.
- Executables, checked before launch: Mailpit
  `262cfa28fae4554be198d1fea5ef83c0f8299317876d658623711c629a8edec8` (equal
  to `sources.lock.json`) and MailHog
  `e2ed634ded49929f089b20045581955ed217672078fd86082dd7a6c67c5d09c7`
  (**locally observed only**; its digest is the lock's executable pin, but no
  upstream receipt ties that file to the tag).
- The earlier refusal, "the report disagrees with the rows it was derived
  from", was not caused by workload failures. `admit` compared an in-memory
  report with one parsed from disk, and serde_json's default float parser
  does not round-trip every f64 rate; the dependency's `float_roundtrip`
  feature (no new crate, `Cargo.lock` unchanged) makes the comparison exact
  again. The refusal now names its first differing path.

This is raw measurement: `evidence` is false, the storage profile is
explicitly unmatched, the resource profile is unenforced local, and the
claim scope is the official artifacts as shipped. It establishes no
equivalence between the products, no best wait and no result worth quoting.
The Mailpit 421 refusals are the artifact's observed behavior under 1,000
fresh sessions on this box, recorded as measured data; their cause (a
connection limit, a backlog) is not established here.

### Still open after this record

#148 cross-checkout coordination (unproved; #201's eval CI gating has since
landed, #300); the final MCP contracts
(the #151 paid baseline has since landed, 2026-11-01:
[`baseline-2026-11-01.md`](baseline-2026-11-01.md)); operator acceptance of 0091–0093; the operator's ruling
on whether `--max-sessions` stands as 0027 §9's follow-up (0027's 2026-10-30
pointer records the story and claims no acceptance); a collection of
committed bytes, since the admitted run's manifest says `candidate_dirty`
true; CI; the five-member
protected review; the T7–T12 controls and dossier (no oracle or null control
has run, no paid comparison trial is authorized); a best-available wait; binary build
provenance for both executables; source review establishes no equivalence.
The inherited HIGH cross-attempt review-integrity residual stays on the
board for the protected review to rule. The dated notes in *proposed* 0081
(0081 is not accepted) record the full routing proof exiting 0 with every
cross-attempt case parked `awaiting_operator`: first (2026-10-29) on the
a9893b4 + three patches pin, then (2026-10-30) on the pinned a9893b4 + four
patches binary `29dc3309…` at main `9785f81`, which closes the residual for
this pin by a re-run on these bytes. The verify seat's compile for `25c0854`
used that same pinned binary. This change neither re-ran the proof nor claims
a merge repairs the engine; it cites the committed record, and the other
rows above stay open (#219 has since closed, #267).

### Collection (2026-11-07)

One `collect` ran protocol v2 on committed main `c95386e` with a clean tree
(`candidate_dirty` false): run `collect-20261107T112319Z-3344019`, 126
throughput cells, 759,944 rows, all 270 launches' cleanup proved. Its record
is [`throughput-2026-11-07.md`](throughput-2026-11-07.md), with the report,
manifest and index under [`throughput-2026-11-07/`](throughput-2026-11-07/).
It is raw measurement, under the same limits as the 2026-10-30 collection
above. It is a separate run, and no figure merges the two.

## Eight targets: protocol v3 and source lock v4 (2026-11-07, #340)

This section makes no comparison claim. It records what was built for the
widening the issue states as "#163 approved and widened" (the issue's
paraphrase of the operator's 2026-11-07 direction), under **proposed**
decision [0130](../decisions/0130-eight-target-mail-comparison.md), which only
the operator accepts. Nothing was collected, no agent session started and
nothing paid ran.

**Records.** [`protocol.json`](protocol.json) is now protocol v3
(`fair-mail-comparison-v3`, superseding v2) and [`sources.lock.json`](sources.lock.json)
is lock v4. They are a separate run with a separate denominator: protocol v2,
lock v3 and the 2026-10-30 collection above stay as recorded (their bytes are
under [`history/`](history/), sha256 unchanged), and no table or statistic merges
a v2 cell with a v3 cell. Protocol v2 pairs only with lock v3, and protocol v3
only with lock v4. Protocol v3 copies v2's corpus, throughput and wait
profiles, budgets, resources and statistics unchanged; it adds the targets
(eight competitors beside the candidate, the MailSlurper source build among
them), per-target facts, a `capabilities` record, a product `scope` and the one
`does_not_start` result.

Read `protocol.json` and `sources.lock.json` in the 2026-10-30 record above
as the two `history/` files; for instance
`mail_compare admit <dir> docs/evals/history/2026-10-30-protocol.v2.json`.

**State: frozen, ready to collect, not collected.** Under the operator's
2026-11-07 rulings (recorded in decision 0130's second 2026-11-07 addendum)
every competitor row is pinned from the supplied bytes, every tagged source is
an observation, and protocol v3 is frozen: `status: frozen`, `unresolved: []`,
nine targets, nine cyclic rotations, nine capability and product records and
one `does_not_start` entry. `mail_compare check` exits 0 with "ready for
collection". The two files are identified by content hash (a test holds both):
`protocol.json` sha256
`229babaac849ae832ecb1a9f8ec742c970d0f36edc9d26d4ff9bb9c3c0d7224e`,
`sources.lock.json` sha256
`ed201599dd57441cbcf0c7e66e7c82a56dd217ef683b7bf4e72ae7ce9d3a04b1`. After the
freeze neither changes: a wrong frozen fact is a new protocol version or the
operator's ruling. Collection itself was not run; that is a separate story.
*Dated note, 2026-12-07 (#491):* that story ran on 2026-12-07: run
`collect-20261206T233031Z-1907890`, admitted and published as raw
measurement in [`v3-2026-12-07.md`](v3-2026-12-07.md).

| Row | Source strength | Read path | Search | Storage | Runtime | Result |
|---|---|---|---|---|---|---|
| swarmail | the candidate checkout | HTTP JSON | server | memory | — | — |
| mailpit v1.32.0 | official, annotated tag | HTTP JSON | server | scratch file | — | pinned (bytes unchanged) |
| mailhog v1.0.1 | official, annotated tag | HTTP JSON | server | memory | — | pinned (bytes unchanged) |
| mailslurper release-1.15.0 | official, **lightweight** tag (root tree rebuilt to its id) | — | — | SQLite (scratch file) | — | **does not start**: the release executable is a `CGO_ENABLED=0` stub (a published result; the row keeps its pin and a blocked cell per profile, no number) |
| mailslurper-source-build | **built from source** (cgo), lightweight tag, build record supplied | HTTP JSON | client-side filter | SQLite (scratch file) | host glibc, **unpinned** | pinned; reports v1.14.1 under tag release-1.15.0 |
| smtp4dev 3.16.1 | official, **lightweight** tag | HTTP JSON (paged by `page`) | client-side filter | scratch file, cap raised to 10000 | self-contained .NET on host libraries (unpinned; the report's row label) | pinned |
| inbucket v3.2.0 | official, **lightweight** tag | HTTP JSON (per mailbox, unpaged) | client-side filter | memory, per-mailbox cap raised to 10000 | — | pinned |
| greenmail release-2.1.15 | official jar, annotated tag; **integrity against the Maven Central registry's own checksum, authenticity not verified** | **POP3** (fresh session per scan: login, `STAT`, `UIDL`, `TOP` per message; no `DELE`) | client-side filter | memory | Temurin 21.0.13+9 JRE, pinned | pinned |
| alkemio-mailslurper | **third-party image**, extracted binary, never an official row | HTTP JSON | client-side filter | SQLite (scratch file) | musl loader, pinned from the image's own layer | pinned |

Every row keeps its own storage, cap and wait method as launched: an
explicitly **unmatched** storage profile and the **unenforced local** resource
profile, stated in every report. A tool without a verified search is scanned
completely and filtered by token on the client; the method is a label on the
row, in `report.json`'s `labels` (source, runtime, version, integrity and
does-not-start labels included). Waits are the common 100 ms poll for every new
row; none has a source-verified server wait. A lightweight tag has no tag
object and no signature to record (it is absent, not "unsigned"), so a
lightweight pin carries weaker source evidence than an annotated one. The
claim stays throughput and observed visibility within a deadline: no
durability, no accept==stored and no equivalence.

**What was proved against real bytes.** Each launched row (smtp4dev, Inbucket,
GreenMail, the cgo build and Alkemio's binary) passed, in unmeasured and
bounded `#[ignore]`d tests that fail without their bytes, a round trip through
its native read path, a hostile set (dot-leading lines, a lone `.` line, an RFC
2047 subject, a 998-octet line, a boundary string in the body), and a
600-message cap test under the exact-listening-set and cleanup proofs; the
official MailSlurper executable was shown not to start;
`real_member_and_output_documents_match` re-extracted every archive member and
re-ran every captured program output. Decision 0130's addendum lists each
correction these runs made (MailSlurper's `totalRecords`, smtp4dev's `page`, an
unescaped `-` in a path segment) and each observation about a tool. Two bear on
how to read a table later: **MailSlurper keeps one decoded body, no raw message,
and does not undo SMTP dot-stuffing** (its body fidelity is reported per
message, not exact), and **it acknowledges a mail before it stores it and lost
some under SQLite lock contention in a burst probe** (a collection will show
accepted-but-missing mail in the cell). A collection therefore exits 1 (a sealed
run whose workload failed somewhere): the MailSlurper-family cells are never
"exact" because of the fidelity mismatches, and the report says where. A message whose part holds its own
boundary string mid-line is refused rather than returned cut short; the
measured corpus never contains one.

**Bounded runs.** Every real run is unmeasured and bounded under `timeout 600`
and `taskset` on at most `nproc/4` CPUs, one test at a time, with the load
recorded before and after:

```bash
cap=$(( $(nproc) / 4 )); cpus="0-$(( cap - 1 ))"
cat /proc/loadavg
timeout 600 taskset -c "$cpus" env MAIL_COMPARE_INBUCKET=… cargo test --locked \
  --test mail_compare -- --ignored --exact eight_targets::real_inbucket_smtp_to_native_api_round_trip --test-threads=1
timeout 600 taskset -c "$cpus" env MAIL_COMPARE_ALKEMIO_MAILSLURPER=… MAIL_COMPARE_MUSL=… cargo test --locked \
  --test mail_compare -- --ignored --exact eight_targets::real_alkemio_mailslurper_smtp_to_native_api_round_trip --test-threads=1
cat /proc/loadavg
```

The local smoke over `tests/mail_compare/eight-target-smoke.json` launches
every declared row (each has a pin) and is never evidence:

```bash
timeout 600 taskset -c "$cpus" scripts/compare-mail.sh local --output "$PWD/target/smoke-v3" \
  --protocol tests/mail_compare/eight-target-smoke.json \
  --sources docs/evals/history/2026-11-07-sources.lock.v4.json --documents docs/evals \
  --bin mailpit=… --bin mailhog=… --bin mailslurper-source-build=… --bin smtp4dev=… --bin inbucket=… \
  --bin greenmail=… --runtime greenmail=… --bin alkemio-mailslurper=… --runtime alkemio-mailslurper=…
```

The official MailSlurper row takes no `--bin`: the protocol publishes that it
does not start, so the driver never launches it. Download each artifact into
its own new directory, verify its sha256 before use, and read it only with
`python3 -I` from a script kept elsewhere.

**Still open after this record.** Collection and the v3 matrix; the final MCP
contracts, the comparison controls, cost, identity and the full product (the
`controls`, `evidence` and `measure` prerequisites above); #148/#201; a best
wait for any row; build provenance for every executable but the cgo build's;
GreenMail's license text (its pin carries the jar's own Apache 2.0 declaration,
not the license text, which was not supplied) and its REST API, which the
pinned OpenAPI shows can read messages although the issue says it cannot (the
driver reads over POP3 as ordered); and the operator's ruling on decision 0130,
which includes the three conditions that readiness rests on beyond the four
rulings (named below). Nothing here is a comparison claim.
*Dated note, 2026-12-07 (#491):* the collection has since run and is published in
[`v3-2026-12-07.md`](v3-2026-12-07.md); the other items stand as listed.

**Alkemio's cap basis, observed.** Unbatched, Alkemio's fork listed all 600 of
600 mails in a burst, seven bounded runs out of seven (2026-11-07, one at a
time), so its cap proof sends one burst like every other row and its lock
basis ("no cap is set; 600 sent, 600 listed") holds as written. The cgo
MailSlurper build does lose mail in a burst, so its cap proof still sends in
batches of five. The cgo build also sometimes closes a fresh SMTP session
before its banner (2 of 9 runs of its cap proof): a collection will count that
as a send failure in its cell.

**Alkemio's store at startup (#433).** With SQLite, the pinned Alkemio
executable removes an existing store file at startup, before it creates its
tables: `(*SQLiteStorage).Create` calls `os.Stat` on the configured file and,
when it exists, `os.Remove`, then runs the two `CREATE TABLE` statements;
`ConnectToStorage` calls `Connect` and then `Create`, and `main.setupDatabase`
calls it once (`alkemio-inspect-storage-startup-disassembly.txt`,
`alkemio-inspect-file-removal-calls.txt`). The dispatcher's restart
observation agrees: two messages delivered, a count of 2, a clean stop, the
file still at the same path, a count of 0 after the second start on the same
config and file, and a different file digest
(`alkemio-restart-03-first-mailcount-after-delivery.txt`,
`alkemio-restart-06-store-file-between-runs.txt`,
`alkemio-restart-07-second-mailcount.txt`,
`alkemio-restart-10-store-file-after-second-run.txt`). That is
a removal at startup, not a cap: nothing bounds the store while the process
runs, and every measured chunk starts the target on a fresh scratch, so no
collection depends on it. It is established for this executable and its
SQLite backend only; the source build and the official release were not
inspected for it.

**Three conditions readiness rests on, named.** Beyond the operator's four
rulings, `mail_compare check` passes the frozen pair only because of three
conditions entailed by the issue and the rulings, each with the refusal it
keeps (decision 0130's review-return addendum derives them): an image pin's
tagged-source gap is not counted (the issue orders an image-digest lock and a
labelled Alkemio row, and an image has no tag), the source build skips only the
release asset-list check (a supplied build is no release asset; tag, page,
commitish and date are still checked and the download must be the tagged
commit's tree), and a config file may run in its own directory (`cwd`, the
Alkemio fork reads `./config.json`). The operator may strike any of them when
ruling on 0130; nothing was collected that a strike could invalidate.

## Protocol v4: cost to operate under an enforced budget (story A, #359)

This section makes no comparison claim. It records what story A of accepted
decision [0132](../decisions/0132-mail-comparison-protocol-v4.md) built.
Nothing was collected, no agent session started and nothing paid ran.

**Records.** Since the freeze of 2026-12-06 (#436, story E below), protocol v4
and lock v5 are the active [`protocol.json`](protocol.json) and
[`sources.lock.json`](sources.lock.json), frozen, and `collect-v4` reads them
by default. Protocol v3 and lock v4, active when this story landed, are under
[`history/`](history/) (`2026-11-07-protocol.v3.json`,
`2026-11-07-sources.lock.v4.json`) byte for byte, and the tests that mean
"v3" read those copies. v3 is frozen but not yet collected, and it collects
from those bytes with `--documents docs/evals` (story E, below). *Dated note,
2026-12-06 (#437):* the driver as it then was could not seal that collection;
its one attempt is incomplete and unpublished (*Protocol v3's full collection
and the artifact bound*, below). *Dated note, 2026-12-07 (#491):* a second v3 collection,
on 2026-12-07, was sealed, admitted and published ([`v3-2026-12-07.md`](v3-2026-12-07.md)). Until the
freeze, protocol v4 and lock v5 were a draft under `draft/`, which is gone.
What refuses a *frozen* protocol 4 is the freeze rule itself: anything left
in `unresolved`, any `not_inspected` capability cell and any `not_inspected`
API cell the client tables return. The frozen v4 has none of them, and
`collect-v4` refuses a draft at `check`. `admit-v4` admits a directory against the protocol it
is given, a draft included, and the sealed run manifest carries the protocol's
`protocol_status` (`draft` or `frozen`), so a draft run is labelled a draft in
its own bytes and is never a v4 result. Protocol v4 pairs only with lock v5. No
v4 cell merges with a v2 or v3 cell.

**What it measures.** Under one enforced budget, per target and cost profile
(`cost-c1-reused`, `cost-c8-reused`, `cost-c32-reused`, `cost-c32-fresh`; 3
repetitions of 3,000 messages after 100 warmup): visible mail per
target-CPU-second (and CPU-ms per 1,000 visible mail), the sampled peak of
`memory.current` with the peak `anon` beside it, idle memory after readiness
(the mean of the last two seconds of five without traffic) with the scratch
tree's allocated bytes, and startup (ready ms and CPU-ms to ready). Each is
the nearest-rank median over repetitions with the minimum and maximum beside
it. A cell is ranked only *at equal results*: requested = accepted = visible,
seen once, fidelity intact, and every measured window `measured`. Any other
cell keeps its figures, is not ranked, and names its shortfall (`refused`,
`lost`, `fidelity`, `oom`, `timeout`, `target_exited`, `duplicate`,
`unexpected`, `ambiguous`). `mib_per_1k_retained` needs the API section's fill
levels (story B) and is published as owed, never as a number. The official
MailSlurper row is blocked in every cell. `mail_compare footprint` computes the
fixed facts (download bytes, installed bytes including every pinned runtime
tree, and a label, never a zero, for a runtime nothing pins) from the pinned
bytes with no measurement window. Every row has an installed size, and the run
headline carries each launched target's, copied from the run's
`footprint.json`; where a size cannot be established `footprint` refuses and
prints no document, and never publishes a `null`.

**Installed size, and how to extract an archive.** The candidate's installed
size is its release binary alone. For a row whose artifact is the executable
(MailHog, the MailSlurper source build, GreenMail's jar, the Alkemio binary) it
is the executable, its checked members and the whole runtime tree given with
`--runtime`. For the three archive rows (Mailpit, smtp4dev, Inbucket) it is
every regular file of the extracted archive: the *extraction root* is
`--bin`'s path with the pin's `member` path removed from its end (a `--bin`
that does not end with the member refuses by name), so extract each pinned
archive into a new, empty directory of its own, one per archive, and pass the
extracted member as `--bin`. Two targets that share a tree (one target's tree
holding another's executable or tree, the candidate included, after the paths
are resolved) refuse by name. A symbolic link and a directory count for
nothing. Every tree `footprint` walked is listed beside its row in
`installed_trees` with its `kind` (`runtime` or `archive`), `files`, `bytes` and
`sha256`, the digest of the tree's listing, which is what

```
(cd ROOT && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum | sha256sum)
```

prints, so it can be checked by hand; a file name that is not UTF-8, or holds
a newline or a backslash, refuses because `sha256sum` would escape it. What
this does not prove, in plain words: the lock digests the archive and the
executable, not every file of an extracted tree, so the installed tree is
identified by its digest and not pinned. A second extraction of the same
pinned archive can be compared with the one that was measured, and nothing
more is claimed.

**A figure that was not observed is `null`, never zero.** A window that was never
opened (the chunk deadline came first, or the target was killed for memory or
had exited before it was ready) has no counters: its CPU, memory, affinity and
scratch fields are `null` in the rows, and so is every figure derived from it,
in the per-repetition lists and in the cells. A median, minimum and maximum
are taken over the repetitions that have a value and carry `n`, their count; a
cell with none has `null` and no number. CPU, memory and the OOM and throttle
counts come from a `measure` window that was opened, whatever ended it (an
unranked cell keeps them); idle memory and the scratch footprint come from an
`idle_ready` window that was `measured`, and startup from a `ready` window that
was. The idle and startup cells carry `ranked` and `shortfalls` as the cost
cells do.

**The chunk deadline.** One instant per chunk, taken from the run clock, ends
the chunk's work on the target: after it nothing new starts, and a connect, a
send, a listing, a fidelity read or the idle wait still in flight is cancelled,
not awaited. Only a launch already begun and the teardown are never cut, and
`chunk_deadline_ms` is bounded so that those and a margin fit inside the
wrapper's `timeout`, which sends SIGTERM at 560 s. A slow target is therefore a
measured `timeout` row and exit 1, not a killed driver. A target that exits or is OOM-killed before it is
ready is a measured outcome too (`target_exited`, `oom`) and the chunk goes on
to its next profile; one that is alive but not ready at the startup deadline
cannot be told from a broken launch, and stops the run with exit 2, so hold each
target once under the budget (`mail_compare hold`) before a long run.

**The budget and how it is enforced.** Every launch runs in its own cgroup v2
leaf, owned by the driver, under the scope `systemd-run --user --scope -p
Delegate=yes` makes for it: 2 CPUs (`cpu.max` `200000 100000`, and affinity to
two distinct physical cores; their SMT siblings are left idle where they are
inside the chunk's CPU set, and are recorded as `siblings_outside_set`
otherwise, because the driver cannot keep a CPU outside its own set idle),
2048 MiB
(`memory.max`, no swap, `memory.oom.group` 1) and 4096 tasks. The driver
writes each limit, reads it back and records it in the launch receipt; the
child joins the leaf and sets its affinity between fork and exec, and the
driver reads `/proc/<pid>/cgroup` and `Cpus_allowed_list` back after the spawn
and refuses a mismatch. A sampler reads the leaf every 100 ms from its
creation. Teardown runs the group sequence of 0092 §6 and 0093 §7 first, then
writes `cgroup.kill`, requires `cgroup.procs` to be empty and removes the leaf;
`cgroup_removed` joins the cleanup receipt, and a leaf launch is proved only
with it true. Off Linux, or without a delegated cgroup v2 hierarchy with `cpu`,
`memory` and `pids`, every v4 mode that launches refuses with exactly
`resources: no delegated cgroup v2 (cpu memory pids)` and there is no
unenforced fallback. A scratch directory on tmpfs is refused, because tmpfs
pages are charged to the leaf as `shmem`.

**What the figures do and do not say.**

- The CPU budget is a ceiling, not a reservation: a target that wants less
  uses less, and a busy neighbour on the host can still change a cell. The
  host's load is recorded beside every chunk and gates nothing.
- `memory.current` includes reclaimable page cache, so a target can sit at
  its limit without an OOM. The peak `anon` is published beside it, and only a
  rise of `oom_kill` over a window is an OOM; a rise of `max` alone is
  pressure.
- `nr_throttled` counts quota throttling, which also happens with the
  affinity intact. It is not evidence of the affinity, which is read back
  from `/proc` at launch and at the end of every window that was opened
  (`ready`, `idle_ready` and `measure`); a window in which a task held more
  than the two target CPUs is labelled `affinity_widened`, and ranking stays
  what it was. A window whose leaf held no task at that instant has `null`, no
  observation.
- An empty leaf proves that no process remains in the leaf. It does not prove
  that a same-uid process never moved itself to another cgroup the user owns.
  The pinned targets are not adversarial and this is not hostile confinement.
- A sealed run proves the directory's state at the seal: the index lists every
  file with its digest. It does not prove that a host power loss cannot lose
  the tail of `samples.jsonl` before the seal was written.
- Storage stays unmatched: each target keeps its own backend, and every
  capped target is launched with the same 150,000 cap through lock v5's
  `{max_messages}` placeholder.

**Reproduce.** A plan of the frozen protocol v4, read from the active pair
with no `--protocol` or `--sources`, launching nothing, then the proofs that
need a delegated host:

```bash
scripts/compare-mail.sh collect-v4 --dry-run --output /var/tmp/v4-dry \
  --bin mailpit=… --bin mailhog=… --bin mailslurper-source-build=… \
  --bin smtp4dev=… --bin inbucket=… --bin greenmail=… --runtime greenmail=… \
  --bin alkemio-mailslurper=… --runtime alkemio-mailslurper=…

# one real proof, as the only process of a delegated scope (cargo must not
# be inside the scope):
bin=$(cargo test --locked --test mail_compare --no-run --message-format=json \
  | grep -o '"executable":"[^"]*mail_compare-[^"]*"' | tail -n1 | cut -d'"' -f4)
cat /proc/loadavg
timeout 600 taskset -c 0-31 systemd-run --user --scope --quiet -p Delegate=yes -- \
  "$bin" --ignored --exact v4::v4_real_oom_at_two_gib --test-threads=1
cat /proc/loadavg
```

`collect-v4` refuses by name before building: not Linux, a missing
`systemd-run`, `systemctl`, `taskset` or `timeout`, an existing `--output`, a
protocol that is not version 4, fewer than
3 CPUs in `min(nproc/4, 32)`, a shell whose `nproc` differs from `nproc --all`
(the chunks are pinned to CPUs `0-<n-1>`), and, for a real run, a candidate
that is uncommitted, dirty or not on `main`. On `main` means that `HEAD` is an
ancestor of, or equal to, `refs/heads/main`, and of `refs/remotes/origin/main`
where that ref exists (`git merge-base --is-ancestor`), so a pull-request
branch is refused whether or not it has `main` merged in, an earlier commit of
`main` is accepted (a published run must stay repeatable after `main` moves
on), neither ref is a refusal, a ref that exists and is not a readable commit
is a refusal, a `git status` that fails is a refusal, and nothing is fetched. Every process it starts
after that (the two `cargo` builds, `targets`, `check`, `footprint`, each chunk
and both admissions) runs under `timeout --kill-after=30 560 taskset -c
0-<n-1>`: 560 s is the driver's `CHUNK_KILL_MS`, SIGTERM at 560 s and SIGKILL
30 s later. Every `systemctl` call has its own `timeout` (1 s to ask, 3 s to
kill with SIGKILL, 3 s to stop), so the ten minutes of 0132 §11.1 hold as three sums: a
build, `targets`, `check`, `footprint` or an admission takes at most 560 + 30 =
590 s; a chunk that failed, and the targets it left in its scope, at most 560 +
30 + 1 + 3 + 3 = 597 s; a chunk that sealed at most 560 + 20 × (1 + 0.5) + 3 +
3 = 596 s. An MCP chunk adds its client scope's judgment (4 s); a client
scope not proved clean is killed and stopped in the same two `systemctl`
calls as the holder's scope, so a failed MCP chunk sums 560 + 30 + 4 + 1 + 3 +
3 = 601 s. Every step after a chunk's command is therefore clipped to one
monotonic 600 s from the chunk's start, and every query, poll and the client
judgment also leave the last 6 s to the kill and the stop (#385): at the clip
what yields is the asking, never either scope's containment (a scope not
asked is not known gone, so it is killed). Each chunk is one driver in its own scope: `timeout --kill-after=30
560 taskset -c 0-<n-1> systemd-run --user --scope -p Delegate=yes --unit=… --
<driver> run …`. On an MCP chunk the driver is the holder, `api-mcp`'s
child: `api-mcp` runs under the same bound in a sibling client scope of
its own (not delegated; below), and its
`--driver` is a shim beside the chunk's scratch that execs `<driver> hold …`
as that `systemd-run --user --scope -p Delegate=yes --unit=…` and any other
mode (an adapter) in place, so the holder is its scope's only process and
the scope is judged as every other. That judgement covers the holder's scope
only; `api-mcp`, the in-process bridge and every adapter are proved by a
second, sibling scope (issue #385, the 0132 addendum of 2026-11-19, below
under "MCP chunk cleanup"). An MCP chunk's ledger line shows the client
scope's `systemd-run` and the `api-mcp` command, the holder's scope being
in the shim. A scope is judged from the word `systemctl --user is-active`
prints, and it is clean only when that word is `inactive` or `failed`; no
output, a failed or slow query or any other word is not known to be gone. After
a chunk that sealed it asks up to twenty times, half a second apart, and the
scope is clean at the first of the two words; after a chunk that failed it asks
once and does not wait. A scope that is not gone is killed and stopped and the
chunk counts as 2. A SIGINT, SIGTERM or SIGHUP goes at once to the step that
is running, a build, `check`, `footprint` or an admission included, and ends
the mode with exit 2; a chunk is judged as a failed one and written to the
ledger with exit 2, even when the signal came during its scope's judgement or
the write of its entry, and no later chunk starts. `reproduce.txt` is written only after the last chunk. Exit 1 is a measured
outcome of a target; exit 2 stops the run as incomplete, and nothing is resumed
or overwritten. `mail_compare hold` launches one target
under the budget for the story that follows; `mail_compare admit-v4 [--seal]`
recomputes the plan and every figure from the rows and names the first path
that differs.

**The host run gates the merge.** The fixture tests prove the driver's logic on
plain files. They do not prove the join through `cgroup.procs`, `cgroup.kill`,
the removal of a leaf, the OOM or the quota, and no reading of the code does.
The five real proofs (`v4_real_oom_at_two_gib`, `v4_real_cpu_held_within_two`,
`v4_real_setsid_escapee_removed`, `v4_real_hold_swarmail_under_budget`,
`v4_real_cost_chunk_seals_and_admits`) therefore run on a host with a delegated
cgroup v2 scope, one at a time, and their passing output with the load before
and after is attached to the pull request. Each fails, never skips, without
that scope, with the exact refusal above. The host needs `python3` on its
`PATH` as well: `v4_real_oom_at_two_gib` allocates its memory with it, and
without it that proof fails at the spawn, not with the refusal above. Until that output exists the story is
not complete and the change is not merged. Stories B (API level), C
(`wait-best`), D (test execution) and E (freeze and collection) are separate
runs.

## Protocol v4: API latency, native and MCP (story B, #360)

Story B of accepted [0132](../decisions/0132-mail-comparison-protocol-v4.md)
§6 builds the API section on story A's enforced lifecycle. It measures the
cost of an *exact* requested answer: a wrong, partial or inexact answer is a
failure row, never a fast one, and every unsupported operation is a published
row. Nothing here is a comparison figure; collection is story E's.

**One client per tool.** `benches/mail_compare/clients/` holds one module per
API family (Swarmail, Mailpit, MailHog, MailSlurper, smtp4dev, Inbucket,
GreenMail) over one bounded keep-alive transport and one strict pager: an
answer is complete only when paging reached the server's own count with every
id distinct, every page before the last full and the count unchanged; a
repeated id, a moving count, a short page, an overshoot, a redirect, a body
over 16 MiB or an operation over 1 GiB is an error. The byte bounds are
checked before a chunk is appended, a declared length over them refuses
before any byte is read, and one operation's pages share one budget. An id
the target supplies becomes one path segment with every byte outside
`A-Z a-z 0-9 - _ ~` percent-encoded, dots included; an id of dots alone is
refused, and so is any path the URL parser would rewrite, before dispatch
(wire tests assert the request target the server received). The eval
crate's MCP client holds the same bounds on every reply, initialization and
JSON-RPC errors included, and refuses redirects. The three MailSlurper
products share one family and keep their own citations. The eval crate
compiles the same modules by `#[path]` (`evals/src/lib.rs`), with only the
packages it already names directly (`reqwest`, `serde`, `serde_json`, `tokio`,
`base64`), so each tool has exactly one client; its MIME reader
(`clients/mime.rs`) and SMTP sender (`clients/smtp.rs`) exist because the eval
crate holds neither. The frozen oracle extractors `six_digit_code` and
`labelled_url` moved, unchanged, to `clients/extract.rs`; `evals/src/oracle.rs`
re-exports them, so the oracle and the API clients run one function. The
client digests are recorded once, in the protocol's `clients_sha256`
(one sha256 per Rust module under `benches/mail_compare/clients/`, the shared
transport, stream, SMTP, observation, MIME and extraction modules and
`mod.rs` included; story E, #431). A test inventories the directory on its
own and compares the whole map, so a changed, added or removed module
without its record fails (`api_section::the_frozen_protocol_records_every_client_modules_digest`).

**Every route is cited and rechecked.** Each (target, surface, operation) is
`supported` with its routes and citations, `not_supported` with a citation,
`not_inspected` with the evidence that is missing, `no_mcp_surface` or
`does_not_start`. A citation names a lock v5 document of that target's pin
and a literal the document must contain; before an API chunk launches, the
driver rechecks every citation of its target on both surfaces against the
documents `verify_files` has just rechecked (path, size, digest), and a
candidate citation (`repo:`) against the tree. Missing evidence refuses; it is
never published as `not_supported`. What the captured documents establish:

- **Swarmail** reads its own inboxes (`GET /api/v1/inboxes/{inbox}/messages`,
  with `subject` for search), one message by id, codes and links from the
  fields ingest extracted (0005), delete by id and the narrowest clear, its
  inbox. Its fixtures are delivered per inbox through SMTP AUTH (0004), and the
  fill goes unauthenticated to `default`: per-test inboxes are the product
  feature measured, and the report says so.
- **Mailpit** (Swagger): no recipient filter is cited (the query syntax is
  behind a link the lock does not capture), so `list` is a complete scan
  filtered on the client; `search` sends the subject token to the documented
  search; delete by id and clear-everything are the documented
  `DELETE /api/v1/messages`.
- **MailHog** (Swagger v2, and API v1 since #431): `search kind=to` lists and
  searches; `get` is the tagged `docs/APIv1.md`'s bodyless
  `GET /api/v1/messages/{id}` (`by_id`), whose registered handler loads the
  requested id, and the client refuses a reply whose decoded `ID` is another
  message's (`wrong_result`, even with identical content) before the result is
  named by the requested id; the extractions time that read (`client_extract`);
  a failed read is kept and ends its sample, with no listing in its place;
  delete is the same document's bodyless
  `DELETE /api/v1/messages/{id}` and clear its bodyless
  `DELETE /api/v1/messages`, each documented to return 200 and each
  registered in the vendored `v1.go`. MailHog documents no per-recipient
  clear, so its clear's scope is `all`.
- **MailSlurper** (route registrations and service controller): the `to`
  filter and `pageNumber`; read by id; no delete by id (`not_supported`: the
  only delete route prunes by date). Since #431 the release-1.15.0 archive
  members state that route whole, so the official release and the source
  build carry a `supported` clear of scope `all`: `DELETE /mail` binds
  `{"pruneCode": "all"}` (`DeleteMailRequest.go`), `all` is "All emails" in
  `PruneOptions.go`, `PruneCode.go` converts it to the empty cutoff, and
  `SQLiteStorage.go` then binds no date; the reply is 200 with the decimal
  count of deleted rows. Only the source build is scheduled (the release
  does not start). Alkemio's image registers the same route but carries no
  `pkg/mailslurper` source; since #432 its clear is `supported`, scope `all`,
  from its pinned executable's observation on a fresh store (story E,
  below), and the same shared request is sent. Its one decoded body is v3's documented
  fidelity discrepancy, so exactly one absent body part, with everything
  else exact, is `inexact_fidelity`; under the operator's 2026-11-18 ruling
  (0132's addendum) that includes the one kept HTML body with
  `rel="nofollow"` added to its anchors and the text part absent (`html
  rewritten, text absent`), and the extractors then read that kept HTML as
  text, their right answers `inexact_fidelity` too. A part it returns but
  gets otherwise wrong, a rewritten HTML beside a text part, both parts
  absent, or an absent part beside any other mismatch is a `wrong_result`.
- **smtp4dev** (`Rnwood.Smtp4dev.xml`): the file documents controller members,
  not route templates. Each citation binds the member (`GetSummaries` with
  `searchTerms`, `GetMessageSourceRaw`, `Delete`, `DeleteAll`); the templates
  under `/api/messages` are those the wire driver checked against the pinned
  executable, and the real host proof exercises them. Its narrowest clear is
  everything.
- **Inbucket** (REST example client): a mailbox per recipient, listed whole,
  source by id, delete by id and purge of one mailbox, so its clear is a
  recipient clear.
- **GreenMail** is read over REST, not POP3 (acceptance answer 8): the user's
  folder carries each message's MIME source, so `get` reads the folder and
  picks the uid; there is no delete of one message (`not_supported`), and its
  only clear is the purge of every mail.
- **MCP**: Swarmail's own tools at `POST /mcp`; the 0129 adapters of Mailpit,
  MailHog and the MailSlurper source build behind the bridge (no delete or
  clear: `not_supported`, 0092 §3, 0129 §5; MailHog's adapter has no read
  tool, so its `get` pages `mailhog_list`); `no_mcp_surface` for smtp4dev,
  Inbucket, GreenMail and the Alkemio image. Nothing on this surface falls
  back to native HTTP; untimed setup and postchecks read the native API.

**Exact answers, authored first.** Every fixture is a `code_link` message
authored before the server sees it (`api.rs`, `author`): subject, from, to,
text and HTML, one six-digit code and one link under `Confirm your account:`,
the eval fixture's templates, and a token whose five digits cannot be read as
the code. Setup resolves each fixture's server id by listing its own scope and
matching the token; nothing about its content is learned from the server.
`list` must equal the measured recipient's ten ids after full paging and an
exact recipient match (a substring filter's look-alike is dropped), `search`
(recipient AND subject) exactly one id, `get` every field as authored, and
the extractions the authored values.

**Fill and fixtures.** Each chunk is one fresh instance at one fill level (0,
1,000, 10,000, 100,000): the v3 corpus, byte for byte (a test compares it with
`wire::authored`), over eight reused SMTP sessions, round robin to 100
background recipients that are never measured. Accepted and retained counts
are confirmed within 300 s, or the level is `fill_not_reached` with the count
reached and every cell blocked; nothing is retried or reduced. Then
`idle_fill_N`: five quiet seconds, the last two sampled, and the scratch's
allocated bytes. Fixtures follow, outside every window: the read set (10),
each delete cell's 120 victims and 10 survivors in its own scope, each
recipient-clear cell's 120 ten-message scopes and one sentinel scope, and on
the MCP surface one fresh message per wait attempt. For Swarmail that is 4,010
messages (4,370 on MCP), computed before launch so fill plus fixtures stays
below the 150,000 cap; the record carries both counts separately.

**Cells.** Reads first (list, search, get, extract_code, extract_link at 1, 8
and 32 closed-loop workers, each worker on its own connection), then the MCP
future wait, then deletes, then recipient clears, then the single global
clear where that is the narrowest documented clear (one invocation, no warmup,
no quantiles). Each cell is 20 warmup operations under their own 5 s bound
(a failed warmup blocks the cell), then one queue of 100 measured operations
or an absolute 5 s deadline. A worker never starts an index at or after the
deadline; every started operation ends in exactly one row (`exact`,
`inexact_fidelity`, `wrong_result`, `failed` with its class, or `timeout`);
untaken slots are `unstarted`. What happens at the deadline depends on the
operation's effect (0132 §6.5). A read still in flight is dropped there — its
connection discarded with it — and ends as a `timeout` row; later cells
still run, because a slow shared-store scan must not censor them. A client
cannot prove the server stopped that read, so a remote resource tail is
possible and is disclosed, not drained. A delete, clear or future wait
(whose SMTP delivery is part of it) that timed out, lost its transport after
dispatch or whose delivery was ambiguous leaves its effect unknown: every
later cell is blocked, the launch is abandoned and torn down, and no ledger
and no global clear run. A completed refusal is a known non-effect and
abandons nothing. A failed read warmup blocks only its own cell. Every start
is recorded before it runs, so a worker that does not return within five
seconds of the deadline still leaves a `timeout` row and abandons the launch
as unproved cancellation, and the chunk is then incomplete — exit 2 and
unsealed on both surfaces, never a measured failure; no phase runs past the
chunk deadline, and a
warmup it cuts (or that ends on it) makes its cell a `chunk_deadline` row,
never a measured cell that started nothing. After each destructive cell an
untimed batch postcheck checks its scope, within its own 120 s and never
past its stop's verification end; a postcheck cut there turns that cell's
exact rows into `postcheck_chunk_deadline` failures — unverified, not
uncertain — instead of tearing the chunk down. Both surfaces divide the
chunk's end the same way (on MCP, the chunk end less a 10 s record margin):
a plan with a global clear keeps the last 30 s for that clear and its
postcheck, the batch ledger the 30 s before that, and fixtures and the head
cells stop where the ledger's reserve begins, so a ledger that uses its
whole reserve never leaves the clear a deadline already past. Fixture
preparation stops at the head cells' end, and a preparation cut there makes
every cell a `chunk_deadline` row. At batch end,
before the global clear, both surfaces run the same complete ledger, read
untimed through the native API: the store must hold, id for id, the
background the fill confirmed, the read set, every survivor, every victim
whose delete was refused or never started, every clear scope whose clear
was refused or never started, the sentinel, and each acknowledged wait
delivery exactly once — and none of the ids an exact delete or clear
removed, and nothing unaccounted for. Equal counts with substituted ids
fail. A mismatch turns every destructive and wait success into a
`wrong_result` and fails the chunk. Those rewrites reach a measured cell's
warmup rows too, and the record still seals: admission takes a warmup row
rewritten to `wrong_result` or `postcheck_chunk_deadline` only on a cell
whose postcheck names the problem, and a cell whose postcheck names one is
the target's failure even when every measured row stayed exact.

**A future wait at its cutoff.** A wait owns its deadline: both its sides
end 10 ms before the cell's cutoff, so the attempt in flight there is a
`timeout` row that keeps its send and any `250` already observed, and the
scheduler never drops it. A wait whose delivery was acknowledged is a known
effect however its wait side ended — the ledger expects that message — and
only a send not yet answered (or answered ambiguously) leaves the effect
unknown and abandons the launch. An attempt with under 250 ms left sends
nothing: a `wait_no_time` failure that holds its slot to the cutoff. An
adapter's 0129 poll answers a wait started before its send at its next
100 ms tick, so an adapter's `wait.c1` normally fits about fifty of its
hundred measured attempts in five seconds: it publishes those, one cut
`timeout` (and possibly one `wait_no_time`) row, the rest unstarted, and the
chunk exits 1 while `wait.c8`, `wait.c32` and the destructive cells after it
still measure. The bridged host proofs expect exactly that shape.

**Figures.** Per cell: planned = started + unstarted, started = exact +
failures, nearest-rank p50/p95/p99 over exact successes only (null when there
are none), inexact latencies kept apart, exact successes per second of the
client window, and target CPU-µs per *started* operation from the cell's
`cpu.stat` window (null when nothing started). A cell is
`at_equal_results` only when every planned operation started and was exact
*and* its resource window closed clean with its counters. The global clear
is one raw `sample_ns` with null quantiles. The raw rows, both intervals
(the client's and the owner's resource window) and the window's counters stay
in the chunk, and `admit-v4` recomputes the `api` figures from `api.json` and
the window rows, after checking that `api.json` is the plan's cells in order
and that every count adds up. At run level, `admit-v4 --seal` also writes
`report-api.json`: every API chunk's admitted figures in plan order, and a
row for every (surface, target, repetition, fill) that launches nothing (the
official MailSlurper's `does_not_start` and the MCP surface's
`no_mcp_surface`), with its status, null figures and no invented receipt;
the official MailSlurper's rows cite the captured failure its pin records
(`sources/mailslurper/mailslurper-official-failure.txt`).

**One verdict for both surfaces.** A chunk exits 1 — sealed, the target's own
failure — when any measured row is `wrong_result`, `failed` or `timeout`,
when a readiness, idle, idle-fill or cell window closed on an OOM kill or
the target's exit, when the target is found dead or OOM-killed after its last
reply, when the ledger fails, or when a target crashed before readiness; the
MCP holder seals that last case exactly as the native chunk does. A cell
blocked by the chunk deadline is the harness's stopping reason, not the
target's failure: on both surfaces it is published blocked and alone does
not fail the chunk. A future wait's answer is read from the tool's own
envelope — Swarmail's `{emails}` or `{timed_out}`, an adapter's `{status,
messages_count, messages}` with the family's native items — and a `late` or
timed-out answer is a `wait_late` or `wait_timeout` failure. A
capability row is not an execution, and documented inexact fidelity is
unranked evidence, not a failure. Infrastructure, interruption or an
unproved cleanup exits 2 unsealed.

**The MCP surface's owner.** `swarmail-evals api-mcp --driver PATH` takes
`run`'s chunk flags and drives `mail_compare hold --control api-v1`, which
launches the target under the budget, takes `ready` and `idle_ready`, prints
its endpoints, and then obeys JSON lines on stdin: `window_start` and
`window_end` (one cell at a time, each window on the holder's clock),
`idle_fill` (once, before any cell) and `record` (last; checked against the
plan and the windows). An unknown, duplicate, unmatched, out-of-order or
oversized line ends the hold with teardown and no seal; a hold without
`--control` keeps its silent-stdin meaning. The holder ends its control
input itself at the chunk deadline, so a caller that hangs cannot keep the
target. The caller stops first: it reads the protocol's required
`resources.chunk_deadline_ms` from an instant taken before it spawns the
holder, stops its cells 40 s before that end (a cut or unstarted cell is a
`chunk_deadline` row, as on the native surface), bounds the batch ledger to
end 10 s before it, and so sends its record while the holder still reads.
The control round trip is inside each resource window. The eval
side's send and receive instants of every command, with the holder's reply
instant, are kept in `api.json`; admission requires one idle-fill bracket
once the fill is reached and one start/end pair per measured cell, in order
on the runner's clock, each holder instant equal to its window's own, and
never subtracts one clock from the other. Every path after the holder starts
— a refusal, a failed adapter or bridge start, a rejected record, an
interruption — closes the control input and awaits the holder's receipt and
exit within a bound; the receipt must name the chunk's target and leaf and
prove the leaf removed, the process reaped, its group gone, its listeners
closed and its scratch removed, or the chunk is incomplete (exit 2). The
adapter receives the chunk's `--documents`, which the holder verified, and
rechecks the same bytes. Benchmark clients each draw JSON-RPC ids from a
disjoint range, initialization included, so 32 of them share one bridge;
the bridge's and the adapters' admission limits stay as they are, and a
refusal is a failure row by source, never retried: `busy_bridge` (the
bridge's 16 slots), `busy_adapter` (an adapter's queue), `rate_limited`
(Swarmail's own MCP tool rate, a fixed window of 1,024 calls a second, a
product limit the frozen launch does not raise). The MCP surface idles one
second before each cell, before its warmup and outside every resource
window, within the chunk's deadline (`api::MCP_CELL_GAP`, operator ruling of
2026-11-18 in 0132's addendum), so every cell starts in a fresh window and
any `rate_limited` row is the cell's own load, never an earlier cell's.

**Commands.** The wrapper's `collect-v4` runs the 96 native chunks
(`api.native.<target>.r<n>.f<fill>`) as `mail_compare run` and the 48 MCP
chunks (`api.mcp.<target>.r<n>.f<fill>`) as `swarmail-evals api-mcp`, each in
its own scope under the same bound, after the 24 cost and 24 waits chunks,
and the 72 test-execution chunks after them (story E, below). Since the
freeze (#436) the full v4 collection is ready: the driver's `check` admits the
active pair. No API cell is `not_inspected` since #432. An adapter serves the
lock from its documents root exactly as the chunk passes it:

```bash
mail_compare mailpit-mcp --sources docs/evals/sources.lock.json \
  --documents docs/evals --endpoint http://127.0.0.1:PORT
```

(likewise `mailhog-mcp` and `mailslurper-mcp`; without `--documents` the
documents are read beside the lock, and a missing, resized, altered or
escaping document refuses before anything is served —
`every_adapter_serves_a_lock_from_its_documents_root`).

**Proof.** `cargo test --locked --test mail_compare` runs the deterministic
tests (citations against the bytes, decoders against the real wire corpus,
the pager against a bounded responder, the scheduler under a paused clock,
exactness, postchecks, plan, admission, the control lines) and the whole
native cell sequence against the real candidate; `cd evals && cargo test
--locked --test apibench` runs 32 id-disjoint clients through a real bridge
and every MCP cell, the coordinated future wait included, against the real
candidate; `--test apibench_repairs` and `--test mcp_bounds` drive the
producers against scripted loopback MCP, SMTP and holder processes (cutoffs,
wait ordering, busy sources, receipts, a fill not reached) and the transport
bounds. The host proofs are ignored and run one at a time under `timeout 600
taskset -c 0-31` with the load recorded: `api_fill_100k_real` (100,000
retained ids, held to a complete scan; it needs no delegation); one native
proof per launchable target, `api_native_real_<target>` for `swarmail`,
`mailpit`, `mailhog`, `mailslurper_source_build`, `smtp4dev`, `inbucket`,
`greenmail` and `alkemio_mailslurper`; and `api_mcp_real_swarmail` with
`api_mcp_bridge_real_{mailpit,mailhog,mailslurper_source_build}`, which
launch the real adapters behind the bridge. They need `MAIL_COMPARE_BIN`
(the built driver), `SWARMAIL_EVALS_BIN` for MCP, `MAIL_COMPARE_<TARGET>`
for a competitor's pinned bytes (`MAIL_COMPARE_JRE`, `MAIL_COMPARE_MUSL` for
GreenMail's and the Alkemio image's roots) and cgroup v2 delegation, and fail,
never skip, without them. The driver must be the only process of its scope,
and on the MCP surface it is `api-mcp`'s child, not the test's; so the test
binary runs outside any scope and places the driver's `run` or `hold` alone
in a delegated scope of its own (`systemd-run --user --scope -p
Delegate=yes`, which execs it in place), with the adapters left as ordinary
children of `api-mcp`. Wrapping the test binary in the scope instead puts it
beside the driver, which refuses (`the driver must be its only process`):

```bash
bin=$(cargo test --locked --test mail_compare --no-run --message-format=json \
  | grep -o '"executable":"[^"]*mail_compare-[^"]*"' | tail -n1 | cut -d'"' -f4)
cat /proc/loadavg
timeout 600 taskset -c 0-31 env MAIL_COMPARE_BIN=… SWARMAIL_EVALS_BIN=… \
  MAIL_COMPARE_MAILPIT=… "$bin" --ignored --exact \
  api_section::api_mcp_bridge_real_mailpit --test-threads=1 --nocapture
cat /proc/loadavg
```

Each passes only exactly: the planned
matrix and capability rows, every row exact or a documented outcome (busy
or rate refusals on MCP, MailSlurper's absent part, or a row its cell's
five-second bound cut — at most one per worker, the last it started, in a
cell that still has an exact row), exit 0 exactly when
nothing failed, an intact ledger, clean windows with counters, samples,
proved cgroup removal and the recomputed report; exit 0-or-1 or a few
measured cells is not a pass. One other pass is accepted, and only for the
source-built MailSlurper, whose README records that it acknowledges mail
before storing it: 0132 §6.4's `fill_not_reached`, held exactly (every send
counted, the retained count short and read to the fill's 300 s bound, every
cell blocked with nothing started, exit 1). Such a pass proves the shortfall
and nothing of the route's operations or waits; the proof prints `host proof
passed on fill_not_reached` (shown under `--nocapture`), so the receipt
says which kind of pass it was.

**The host run gates the merge, again.** The deterministic tests and the
real-candidate runs above prove the clients, the scheduler, the checks and
the bridge; they do not prove an API chunk under its leaf, the `api-v1`
control loop between `api-mcp` and `hold`, or any competitor's routes against
its pinned bytes (smtp4dev's route templates, GreenMail's REST folder,
Inbucket's and MailSlurper's field names are the captured documents' and the
v3 driver's, not yet exercised by this section). `api_native_real` and
`api_mcp_bridge_real` therefore run on the delegated host, for the candidate
and for each launched competitor's chunk, one at a time, and their passing
output with the load before and after is attached to the pull request. The
seat that built this story had no delegated scope: both proofs reached the
refusal `resources: no delegated cgroup v2 (cpu memory pids)`, and
`api_fill_100k_real` passed there (39.8 s; load 3.85 before, 4.49 after).
That evidence is of the earlier tree. On 2026-11-17 the review's repairs
(R1–R18 in `specs/api-latency/tasks.md`) replaced those two proofs with the
per-route proofs above; none of them has yet run on the delegated host, so
every API host log is still owed before merge.

### MCP chunk cleanup: the client scope (#385)

Until #385 the holder's `scope_clean` was the only cleanup an MCP chunk
proved; `api-mcp`, its bridge and the adapters rested on `timeout`'s
process-group signal and on `api-mcp`'s own kill paths, and nothing would
have noticed an adapter, or an adapter's `setsid` child, that survived both.
The operator ruled on 2026-11-19 that this is proved, not excepted. Now:

- **A sibling scope.** `collect-v4` starts every MCP chunk's `api-mcp` in a
  fresh, non-delegated scope of its own, `mail-compare-<token>-<coordinate>-client.scope`
  (`systemd-run --user --scope --quiet --unit=…-client --`). Its first
  process is the driver's `client-enter`, which reads `/proc/self/cgroup`,
  refuses unless that unified path ends in its own unit and its own pid is
  listed in that cgroup's `cgroup.procs` under `/sys/fs/cgroup` (the mount
  the observer reads, so a cgroup namespace or a bind-mounted subtree that
  hides the scope refuses here), writes the path to a new, owner-only
  handshake file, and only then execs `api-mcp` in place. The bridge runs inside `api-mcp`; every adapter and every
  descendant inherits the scope across fork, exec, `setsid` and
  reparenting, which a process-tree walk would lose. The holder's shim
  moves `hold` out into the chunk's delegated scope, so it is still that
  scope's only process (`only_the_holder_enters_the_delegated_scope`). A
  sibling scope was chosen over a check from the chunk's own process tree
  because cgroup membership is the kernel's and survives reparenting, and a
  second signal to a process group proves nothing about who was in it.
- **One bounded judgment, first.** The moment the chunk's command ends
  (exit, failure, timeout, kill or a handled interrupt), before the
  holder's scope is asked or anything killed, the driver's `client-judge`
  reads the handshake, checks the mount is cgroup v2 (`statfs`), and reads
  the client cgroup's `cgroup.events`: `populated 0` is clean, and so is the
  cgroup removed, but only while its parent cgroup is still under the
  mount (otherwise the observer cannot see the scope, and that is unknown); `populated 1` at that first look is a survivor, however soon it
  empties; anything else (no handshake, another unit, a malformed or
  unreadable file) is unknown, with its reason. A survivor's members are
  then named, breadth first, with their `comm` and their child cgroup's
  name escaped (the receipt's one-line summary escapes every control
  character too) (at most 64 members,
  64 cgroups, depth 8, 64 KiB a file; a pid gone before it was named is
  noted as an identity race). The whole judgment has one deadline: the
  collector gives it 3.5 s inside a `timeout` of 4 s (the mode's default is
  3 s, its cap 5 s), never past what is left of the chunk's 600 s. A survivor is reported at that deadline, never
  waited out.
- **A survivor is an infrastructure failure.** Clean is `client-judge`'s
  exit 0 with a receipt that says clean. A survivor, or no evidence, is exit
  2: the ledger entry is written with the receipt as its `client` field (the
  unit, the cgroup, the verdict, the observation, the members, whether the
  list is complete, and notes), the client scope is killed and stopped after
  the receipt exists so nothing can erase it, the holder's scope is judged
  as a failed chunk's, no later coordinate runs, nothing is retried, sealed
  or published, and the refusal names the coordinate, `client scope:
  survivor` (or `unknown`) and the ledger file. Admission (`admit-v4`)
  requires on every MCP entry a `client` receipt for exactly the unit its
  run id and coordinate name, with a cgroup ending in that unit, verdict
  clean, no members and complete; every other coordinate carries none.
- **Published only when proved.** An MCP chunk's `--output` is a private
  directory beside the scratch (`<output>.scratch/<coordinate>.pending`).
  Only once its holder and client scopes are judged clean and its ledger
  entry is written is it published as `chunks/<coordinate>`, by one
  `rename(2)` onto a name that must not exist (GNU `mv -T -n`; an `mv`
  without `-T`, such as the BSD one macOS CI's fake-uname rig runs, gets
  `-n` alone); a name already taken, a failed rename, a chunk that landed
  inside a name taken during the rename, or an interrupt before it is exit 2
  with the entry rewritten. A failed chunk's rows and receipts stay unpublished where they
  were written, and the refusal names that directory (in the one case of a
  name taken during the rename, the rows landed inside the taken directory as
  `chunks/<coordinate>/<coordinate>.pending`, with no index of the chunk's
  own at its top, and admission refuses the run). The private index the
  plan described was not needed: the holder, `api-mcp` and the eval crate
  are unchanged, and publishing the directory whole gives the same
  all-or-nothing view of `chunks/`.
- **The sums.** Every step after a chunk's command, the client judgment
  included, is clipped to one monotonic 600 s from the chunk's start
  (`/proc/uptime`), so a chunk cut at 590 s still ends within ten minutes.
  The judgment, the holder's query and its polls leave the last 6 s to the
  containment: a client scope not proved clean is killed and stopped in the
  same one kill and one stop as the holder's, each at its full 3 s, so a
  chunk cut at 590 s whose client scope holds a survivor has both scopes
  killed (the holder's query is what the clip skips, and an unasked scope is
  not clean).
- **A receipt too large to read.** A receipt past 64 KiB is not read: the
  ledger's `client` is unknown, its observation says the receipt was
  truncated and names the file where the whole one stays.

Proofs under `cargo test --locked --test mail_compare` (Linux; the ones that
launch a fake adapter, read /proc or build a fake cgroup tree carry the
Linux `cfg_attr` ignore on macOS, where only the portable refusal and the
`mv` tests run): `client_section::*` drives the production judgment against a real fake
adapter whose TERM-ignoring child outlives the stop signal (named by pid
while it still lives) and its reaped control (clean), against file trees
standing for the mount (nested members, the caps, a vanished pid, missing,
mismatched, malformed and unreadable evidence, a mount that is not cgroup
v2, a child cgroup removed during the walk as a noted identity race), and on
a paused clock (a stalled read is cut at its deadline, at most
five seconds, in no real time). In `v4::*`,
`collect_v4_names_an_adapter_child_that_outlives_its_mcp_chunk_and_stops`
and `collect_v4_seals_an_mcp_chunk_whose_adapter_child_was_reaped` run the
pair through the collector with an event-ordered fake adapter,
`collect_v4_counts_a_client_judgment_without_evidence_as_two` the unknowns,
`collect_v4_fits_a_worst_case_mcp_chunk_and_both_judgments_in_ten_minutes`
the sums on a controlled clock (both scopes killed and stopped at their full
bounds), `collect_v4_records_a_client_receipt_past_64_kib_as_truncated` the
oversized receipt, `collect_v4_refuses_an_mcp_chunk_that_lands_inside_a_name_taken_during_its_rename`
the rename race (the racer's own `index.json` in place, so only the
landed-inside check refuses), and
`admission_binds_an_mcp_chunks_client_receipt_to_its_run_coordinate_and_verdict`
with `admit_v4_reads_every_entrys_client_evidence` the admission. On any platform but Linux the client modes refuse before a
workload is spawned (`every_other_platform_refuses_before_a_workload_is_spawned`),
as `collect-v4` itself does.

**The host proofs, open.** `api_mcp_real_swarmail` and
`api_mcp_bridge_real_{mailpit,mailhog,mailslurper_source_build}` now run
`api-mcp` in a client scope made exactly so, judge it with the driver's
`client-judge` the moment it ends (under `timeout 4`, as the collector
does; the chunk's and the judgment's output go to files, so a survivor
holding an inherited pipe cannot delay the judgment), and require its exit 0
and a receipt clean and placed before the chunk is admitted or any record
read, the MailSlurper `fill_not_reached` pass included; a passing run prints `host proof client scope clean: mcp <target>`.
`the_mcp_host_proofs_are_discovered_and_refuse_without_their_bytes` proves
locally that all four are discovered and that each, with any one of its
variables unset, fails naming it. None has run on the delegated host: the
seat that built #385 had no user manager to delegate. The dispatcher runs
each alone, on verified bytes, and attaches its complete output, exit and
load before and after to the pull request before merge; story E's
collection waits for them. Every proof needs `MAIL_COMPARE_BIN` (the built
driver) and `SWARMAIL_EVALS_BIN` (the built eval binary); the bridged ones
also `MAIL_COMPARE_MAILPIT`, `MAIL_COMPARE_MAILHOG` or
`MAIL_COMPARE_MAILSLURPER_SOURCE_BUILD`; the candidate is Cargo's own
`swarmail`. The driver is built as `collect-v4` builds it, with `cargo bench
--no-run` (optimized): the adapters run inside the driver, and a debug build
is slow enough that Mailpit's bridged `list.c1` warmup (twenty lists of the
1,000-message store, about 270 ms each unoptimized) runs past the five-second
cell deadline and blocks the cell, which the proof rightly refuses:

```bash
cargo build --locked --bin swarmail
drv=$(cargo bench --locked --no-run --bench mail_compare --message-format=json \
  | grep -o '"executable":"[^"]*mail_compare-[^"]*"' | tail -n1 | cut -d'"' -f4)
(cd evals && cargo build --locked --bin swarmail-evals)
bin=$(cargo test --locked --test mail_compare --no-run --message-format=json \
  | grep -o '"executable":"[^"]*mail_compare-[^"]*"' | tail -n1 | cut -d'"' -f4)
export MAIL_COMPARE_BIN="$drv" SWARMAIL_EVALS_BIN="$PWD/evals/target/debug/swarmail-evals"
sha256sum target/debug/swarmail "$drv" "$SWARMAIL_EVALS_BIN"
# each pinned competitor must match lock v5 before its proof runs
pinned() {
  test "$(sha256sum "$2" | cut -d' ' -f1)" = \
    "$(jq -r --arg t "$1" '.entries[] | select(.target==$t) | .pin.artifact.executable_sha256' \
       docs/evals/sources.lock.json)" || exit 2
}
run_one_mcp() (
  cat /proc/loadavg || exit 2
  rc=0
  timeout 600 taskset -c 0-31 "$bin" --ignored --exact "$1" --test-threads=1 --nocapture || rc=$?
  cat /proc/loadavg || exit 2
  echo "exit $rc"
  exit "$rc"
)
run_one_mcp api_section::api_mcp_real_swarmail
# a separate dispatcher invocation each:
export MAIL_COMPARE_MAILPIT=/path/to/the/pinned/mailpit; pinned mailpit "$MAIL_COMPARE_MAILPIT"
run_one_mcp api_section::api_mcp_bridge_real_mailpit
export MAIL_COMPARE_MAILHOG=/path/to/the/pinned/mailhog; pinned mailhog "$MAIL_COMPARE_MAILHOG"
run_one_mcp api_section::api_mcp_bridge_real_mailhog
export MAIL_COMPARE_MAILSLURPER_SOURCE_BUILD=/path/to/the/pinned/mailslurper
pinned mailslurper-source-build "$MAIL_COMPARE_MAILSLURPER_SOURCE_BUILD"
run_one_mcp api_section::api_mcp_bridge_real_mailslurper_source_build
```

## Protocol v4 waits: `wait-best` beside `wait-common` and `wait-tight` (story C, #361)

This section makes no comparison claim, collects nothing and selects no
stream. It records what story C of accepted decision
[0132](../decisions/0132-mail-comparison-protocol-v4.md) built: the wait
evidence captured into the draft lock v5 on 2026-11-17, the three wait
profiles of the draft protocol v4, the stream observer and the one real-binary
proof that is still to run.

**Evidence.** Every body was fetched from the upstream repository at the
pinned commit (or, for the Alkemio image, from a layer of its pinned
manifest), checked against its git blob id and size in the tagged tree (or the
layer digest), and committed under `sources/<target>/` with its path, size,
sha256 and attribution. `verify_files` rechecks every one each time the lock
is used. Smtp4dev's and Inbucket's lock v5 pins replace their root tree
listing with the recursive listing of the same tree id
(`*-tree-recursive.json`, asked for with `?recursive=1`); it is rebuilt
directory by directory to the commit's tree id, so a nested body is bound to
the tagged commit. These documents are lock v5's alone: a lock that says
version 4 refuses each by name (`lock_version 4 refuses the v5-only wait
document …`), whether a lock v5 is downgraded or one document is spliced into
a valid lock v4, independently of the `{max_messages}` placeholder.

A blocking wait and a push channel are separate facts. No draft v4
`native_wait` cell is `not_inspected`, and only Swarmail has a blocking wait.
A push channel qualifies for `wait-best` only when captured bytes show
readiness ordered after registration (0132 §7.2.2); a channel without that is
a cited poll that names its gap, which is not proof that no channel exists.

| Target | `native_wait` (cite) | Push channel in the pinned source | Readiness ordered after registration | `wait-best` today |
|---|---|---|---|---|
| swarmail | supported (0002) | n/a | n/a | native REST await |
| mailpit | not_supported (`mailpit-server.go`) | WebSocket `api/events`; producer `Broadcast("new")` after the insert commits | not evidenced: the first hub frame is the optional `stats` frame, and the pong comes from gorilla/websocket v1.5.3, outside the tagged tree | poll, no documented wait (readiness gap) |
| mailhog | not_supported (`mailhog-server-api-v1.go`) | WebSocket `api/v2/websocket`; SSE `api/v1/events` | WebSocket: a pong to this connection's ping, answered by the vendored gorilla `conn.go` from the read loop that starts after the register handoff; SSE: none shown | WebSocket, **selected**: its real-binary proof passed on 2026-11-18 (T10b); SSE does not qualify |
| mailslurper | not_supported (`mailslurper-setup-services-listener.go`) | none | n/a | poll, no documented wait; row blocked (`does_not_start`) |
| mailslurper-source-build | not_supported (`mailslurper-setup-services-listener.go`) | none | n/a | poll, no documented wait |
| smtp4dev | not_supported (`smtp4dev-messages-controller.cs`) | SignalR hub `/hubs/notifications`; producer `OnMessagesChanged` after save | not evidenced: negotiation, handshake, hub-protocol framing and when a connection joins `Clients.All` are the ASP.NET Core SignalR framework's, shipped as assemblies; the singleton hub sends only while the framework has set its `Clients` | poll, no documented wait (envelope and registration gap) |
| inbucket | not_supported (`inbucket-rest-routes.go`) | WebSocket `/api/v2/monitor/messages`; producer `AfterMessageStored`, then hub `Dispatch` | not evidenced: history playback only when the ring is non-empty, and the pong comes from gorilla/websocket v1.5.3, outside the tagged tree | poll, no documented wait (readiness gap) |
| greenmail | not_supported (`greenmail-openapi.yml`) | none | n/a | poll, no documented wait |
| alkemio-mailslurper | not_supported (`alkemio-setup-services-listener.go`) | none | n/a | poll, no documented wait |

Each row's finding in the draft lock states the route, producer,
registration, readiness evidence and what the channel loses; each `wait-best`
row of the draft protocol cites the pin's documents its method rests on, and
`waits_match` refuses a citation that is not one of them or a mode that is not
the pin's best wait. No SignalR client was written: the envelope it would need
is not in any captured byte.

**The three profiles.** The draft protocol v4 carries `wait-common` (the
common 100 ms complete-scan poll for every target, Swarmail included),
`wait-best` (each target's method above) and `wait-tight` (the same poll at
10 ms for every target, labelled as no tool's documented method), each with
100 present, 100 future and 20 empty waits per repetition, 3 repetitions, a
30 s deadline (1 s empty) and a fresh instance per profile under the enforced
budget. `budgets.wait_operation_ms` is back to the longest wait plus one
request bound (40,000 ms). A frozen protocol 4 needs exactly the three, in
order, with those counts; an earlier protocol refuses a stream and the
`backstop_ms` and `evidence` fields by name.

**The stream observer** (`benches/mail_compare/clients/observe.rs`) treats a
notification only as a wake-up. It awaits the channel's cited readiness (for
MailHog a pong that echoes a fresh random ping payload), then runs one
complete scan, and rescans after every delivery event, after every
re-established readiness and on a 1,000 ms backstop anchored at the first
readiness. The scan alone answers, through the target's complete
`find`; an event never supplies mail or an id. Each answer records the cause
of the scan that produced it (`initial_scan`, `event`, `reconnect` or
`backstop`), so a dropped notification shows as a backstop answer. One owner
drives the cutoff, the response bound of a scan in flight, the backstop, the
channel and at most one reconnect attempt (100 ms apart, each within one
request bound and the cutoff); causes arriving during a scan are kept and
discharged by the next one, in that precedence. A readiness failure before the
first scan, a malformed frame and a failed scan are errors, never an empty
answer or a silent fallback to a poll.

**Rows and the report.** Every protocol 4 wait row keeps how many messages of
its answer were the expected one and how many were other mail, before any
deduplication (`expected`, `unrelated`), and a stream answer its `cause`; no
older row carries these keys, and an older run that does is refused. The
`wait_profiles` section of a v4 report (and `report-waits.json` of a sealed
run) recomputes from the rows and the `measure` window, per repetition and per
cell: accepted sends, timely returns, `missed` (no timely return: timeout,
late whatever else the answer carried, error, or an answer without the
expected mail; censored), `duplicate`
and `unrelated` answers counted independently (and both), correct empty waits,
the stream causes, the signed future `ack_to_return` (client return minus the
SMTP 250, never clamped; a row without either timestamp is absent), present
latency, and the target's CPU and peak memory over the profile's window.
`admit-v4` refuses a wait row whose counts, return time or cause disagree with
its outcome, and any figure that differs from that arithmetic, by path. A send
keeps the server's reply as soon as it has one: a send cut by the chunk instant
in its `QUIT` after the 250 is a sent message (its wait an `error`, or a future
wait's finished answer), and only a send cut before its reply is `send_failed`.

**Chunks.** The plan adds one `waits.<target>.r<repetition>` chunk per launched
target and repetition after that repetition's cost chunks (24 + 24 for the
draft); story B's API chunks follow all of them. A waits chunk runs each profile on a fresh instance with its `ready`,
`idle_ready` and `measure` windows. The chunk instant covers the wait path
too: at or after it nothing starts and the remaining instances are
`unstarted`; a send (QUIT included) or an observation still in flight is
cancelled and its row says so; nothing is resent. `collect-v4` reads the plan
from the driver, so the wrapper is unchanged.

**The real-binary proof (T10).** A stream row is selected only after its own
proof passes against the pinned bytes, and only MailHog's is implemented. The
proof is ignored by default, Linux-only, and fails rather than skips without
its executable; the launch checks the executable against lock v5's digest
before it spawns. It proves readiness by the matched pong, a real SMTP
delivery, the delivery's event, and an event-caused complete scan that finds
the mail, with the backstop set beyond the wait so that neither the initial
scan nor the backstop can answer; then a proved cleanup. Run it alone on the
dispatcher host, with the load before and after:

```bash
cat /proc/loadavg
MAIL_COMPARE_MAILHOG=/path/to/the/pinned/MailHog_linux_amd64 \
  timeout 600 taskset -c 0-31 cargo test --locked --test mail_compare -- \
  --ignored --exact waits::real::waits_real_mailhog_stream_event_wakes_an_authoritative_match \
  --test-threads=1 --nocapture; echo "exit $?"
cat /proc/loadavg
```

Its output names the cause, the scans, the events and the cleanup receipt.
**It passed on 2026-11-18** on the dispatcher host (128 CPUs), against the
pinned executable (sha256 `e2ed634d…c5d09c7`, matching lock v5), three runs
alone: each was answered by the delivery's `Event` after an empty initial scan
(6.5 ms, 1.9 ms, 1.9 ms; one event, one connect), and each cleanup reaped the
process group, closed both listeners and removed the scratch directory. The
output is attached to the story's pull request. MailHog's `best_wait` in the
lock is therefore `stream: …` and its `wait-best` row `stream` with
`backstop_ms` 1000 (the validators require both, together), and the draft's
`unresolved` list no longer names it. Default tests do not discharge the
proof; rerun it after any change to the stream client or the pin.

## Protocol v4: test execution at parallelism 1, 8 and 32 (story D, #362)

This section makes no comparison claim and collects nothing. It records
what story D of accepted decision
[0132](../decisions/0132-mail-comparison-protocol-v4.md) §8 built: the
reference suite, the `testexec` subcommand, story D's two real runs (passed
on the dispatcher, PR #384), and issue #388's three, which the dispatcher
still owes.

**The suite.** One `testexec.<target>.p<parallelism>.r<repetition>` chunk is
one freshly launched target, held under its enforced leaf by `mail_compare
hold --control testexec-v1`, and 100 tests drawn by 1, 8 or 32 workers from
one queue. The tests are the existing fixture flows, twenty each:
`otp-backlog`, `recipient-crowd`, `digest-lookalike`, `reset-login` and
`magic-login`. In each, the fixture app sends through its existing
`prepare` trigger, the oracle's existing scripted solution
(`oracle::solve_suite`, the same bodies Swarmail's MCP oracle runs) waits,
reads, asserts and acts on the app's public plane, the fixture's app-state
scorer judges the real snapshot, and the test cleans up. No scenario code
is new. The plan (`benches/mail_compare/suite.rs`, compiled into the driver
and, by `#[path]`, into the eval crate) is a function of the protocol's
corpus seed alone. Trial `i` of `0..100` has id `100 + i` and flow
`FLOWS[i % 5]`. Trials are claimed in ascending SHA-256 order over the
ASCII `testexec/<seed>/<id>`, ties by id, and the digest's first eight
bytes, big-endian, are the trial's public seed. The whole digest is its
fixture seed, and `2026-11-16T00:00:00Z` its fixture time. So the queue,
the trial numbers and every scenario input are equal across targets,
parallelisms and repetitions, and scheduling cannot change them. The
fixture's tokens stay private. The draft protocol carries the section
value for value (`testexec`); the validator refuses any other value, a
protocol before 4 that carries it, and a frozen protocol 4 without it.

**Isolation.** Swarmail gets each test's own inbox through the fixture's
SMTP AUTH username `test-<n>` (0004). The shared stores get the frozen
recipients `test-100@suite.invalid` to `test-199@suite.invalid`, with `n`
unpadded. A `recipient-crowd` test owns its primary and its four aliases
(`.team`, `-old`, a trailing `2`, `old.`), and the whole address plan is
checked pairwise disjoint (address, mailbox local part, inbox) before
anything is sent. Numbering from 100 is what keeps the `…2` alias clear: at
id 1 it would be trial 12's primary, and that plan refuses. Each worker
owns one fixture station, its listener pair bound before the suite clock.
Each claim installs fresh private state on it. Every connection is pinned
to the generation installed when it was accepted, a connection between
generations is closed unanswered, and a generation is retired by closing
its admission and draining its handlers within 5 s. A station that cannot
drain cuts the suite: the next trial is never installed beside a live
handler. The app client is confined to the station's origin and follows no
redirect.

**Waits and reads.** Each test waits with its target's `wait-best` row of
the protocol (story C): Swarmail's REST await in its inbox; MailHog's
WebSocket, through the shared stream observer (readiness, an authoritative
complete scan, rescans on event and reconnect, the 1,000 ms backstop); every
other target the 100 ms complete-scan poll. Each scan is the shared client's
own (`benches/mail_compare/clients/`). The one change there is
`Client::candidates`, the family's documented listing or search before the
exact recipient match, which `list` and `search` now apply on top of it.
That boundary is where the source (`evals/src/native_source.rs`) splits
what the target's filter returned into the test's own mail and other
tests'. The others are `foreign_seen`, counted once per distinct message
however often they are seen. A per-mailbox store (Inbucket, GreenMail)
keys a message by its mailbox and id together. Every fetch reads from the
message's own mailbox and is rechecked against the recipients its listing
showed. The source answers only the subject, scope and count the oracle
asks for, and keeps no cache, prefetch, index or hint. A partial page, a
malformed fetch or a contradictory identity is an operation failure with
its own cause, never an answer.

**Cleanup**, the narrowest documented policy, fixed from the capability
table before the first claim and recorded:

| Target | Policy |
|---|---|
| swarmail | `inbox_clear`: the test's own inbox |
| mailpit, smtp4dev, inbucket, mailhog | `delete_by_id`: every message the test owns, recovered from a fresh complete listing (decoys and a failed flow's leftovers included), deleted from its own mailbox, then verified gone; Mailpit's store-wide listing is read again while other workers move it (below); MailHog's delete is API v1's since #431 |
| greenmail, mailslurper-source-build, alkemio-mailslurper | only a global clear (GreenMail's purge; since #431 the source build's, and since #432 the Alkemio image's, `DELETE /mail` with `pruneCode` `all`): `global_clear_per_test` at 1; at 8 and 32 `global_clear_after_suite`, once, after every worker settled and after the suite window |

No launchable target is `unavailable` since #432. That policy, under which
nothing is removed and every row says so, belongs only to a target whose
capability table documents neither a delete nor a clear: today only the
official MailSlurper release, which does not start.

A failed narrow mutation stops there and never authorizes a broader one.

Mailpit's recovery and its check read the whole store, because no
recipient filter is cited (its query syntax is behind a link the lock does
not capture). At 8 and 32 workers the other tests deliver and delete while
that listing is read, so its stated total can move between pages or within
one answer. The shared pager then refuses the listing as incomplete, and
that refusal stands: a moving listing is not an answer. Instead, the cleanup
reads the listing again, 10 ms apart (`RESCAN_PAUSE`), until one listing is
complete. It stops at the test's own cleanup deadline. If the listing is
still moving then, the cleanup fails with
`scan: incomplete (<n> listing(s) moved while read, then <cause>)`. Only
reading repeats, and nothing is deleted on a refused listing. At one worker
nothing else can move the store, so a moving listing fails at once. The
other targets read only the test's own scopes, so their cleanup never
re-reads. Inbucket keeps a mailbox per recipient, smtp4dev searches by the
recipient, and GreenMail purges per test only at one worker. Before this, a Mailpit
row at 8 workers whose flow had passed could become `harness` with
`recover: operation: scan: incomplete` (four of four host runs).
The suite's global clear does not run while a worker is unsettled.

**Rows and outcomes.** Every claim reserves its row when it is made, and
ends in exactly one outcome. `pass` is a scored pass with its cleanup proved
under the policy. `timeout` is the test's deadline. `wrong_message` is an
oracle assertion, a contradictory identity or a scorer failure.
`interference` needs causal evidence: own mail a scan returned and a later
scan did not, while another test's mutation that could reach it ran.
Under the suite's own policies no such mutation exists: deletes and inbox
clears touch only the deleting test's addresses, which the disjoint plan
keeps apart, a per-test global clear runs only at 1 worker, and the
after-suite clear follows every row. So the class is 0 by construction in
a real suite, and the published count is that 0, stated rather than
omitted. A timed-out wait is classified by its typed failure before any
scoring step that then ran out of time. Missing mail alone is a `timeout`. `harness` is a fixture, transport or
operation fault, or a scored pass whose cleanup failed; the cleanup's own
disposition is kept beside it. Each row keeps its worker, claim and end,
`foreign_seen`, its wait's call and return, and its signed `ack_to_return`.
That is the return minus the final DATA `250` that completed the required
set: the 12th acceptance for `otp-backlog`, the 5th for `recipient-crowd`,
read by the fixture's SMTP client before its `QUIT`. A missing observation
is absent with its reason. Budgets are absolute: no claim at or after 540 s
from the suite's start (just before the first claim), or at the chunk's own
end (`resources.chunk_deadline_ms` less a 10 s record margin and a 30 s
reserve for the global clear), and none with less than `CLAIM_FLOOR` (6 s)
left before that cutoff. Every test, cleanup included, ends by the earlier of
that cutoff and 30 s from its claim: a trial still running 1 s before that
bound is cancelled (`CANCEL_MARGIN`, a `timeout` row), its cleanup must end
0.5 s before the cancellation, and its work (delivery, wait, solution,
scoring) stops 3 s before that (`CLEANUP_RESERVE`), so a test that timed out
still recovers and removes its leftovers. Every `wait-best` method ends its
wait one 2 s request bound before the work deadline, the poll included. A
row ends when its trial does; the fixture's drain follows it. The holder
refuses a row longer than 30 s, a claim at or after 540 s from the first
claim and an end past it. Every planned id unclaimed when claims stop is `unstarted` with
its reason: `suite_deadline`, `chunk_deadline` or `suite_cut: …`. A suite
that can claim nothing never opens its window: its record is every id
unstarted, sealed as the target's loss (exit 1). The protocol's 540 s suite
deadline cannot bind inside a real chunk: the draft's 480 s
`chunk_deadline_ms` ends claims first, at about 440 s less launch and
`idle_ready`, with the reason `chunk_deadline`. The client's
CPU (`RUSAGE_SELF`, fixtures included) is read at the suite's bookends, and
the eval process is pinned to the holder's client CPUs before any worker
starts. Story D has no fill, so 0132 §6.4's `fill_not_reached` never
arises here. A target that acknowledges mail it does not keep (the
source-built MailSlurper's README) shows as `timeout` rows, never as a
documented blocked setup.

**The holder and the record.** `swarmail-evals testexec --driver PATH` takes
`api-mcp`'s chunk flags. It refuses before it spawns anything: a malformed
or unplanned coordinate, a parallelism other than 1, 8 or 32, a repetition
outside 0–2, a `--bin` that names another target or no file, a protocol
whose `testexec` section is not 0132's, an existing `--output`, or an
address plan that is not disjoint. The holder takes `ready` and
`idle_ready`, then prints its endpoints and `client_cpus`. It opens the
`suite` window before the first claim and closes it after the last trial's
end; both control round trips are kept apart from the suite's wall time.
The `record` line comes last. The holder checks the record against the
plan, the protocol's seed and `wait-best` row, its own window instants and
the policy. It writes `testexec.json`, recomputes the report's `testexec`
key (the class counts and their denominators, `foreign_seen`, the suite,
trial, wait and `ack_to_return` figures, client CPU, and the target's CPU,
throttling, OOM counts and sampled peak and mean memory over the window),
and seals. `admit_chunk` rechecks that record and recomputes the same key.
Exit 0 is a hundred scored passes with cleanup proved. Every other trial
outcome, an unproved cleanup, an unstarted trial, a failed suite clear, or
an OOM or exit in the window is the target's measured loss: sealed, exit 1.
Infrastructure, a refused control line, interruption or an unproved
teardown receipt (`cgroup_removed` included) exits 2 unsealed.
Since story E (#431) `runner::plan_v4`, the plan `collect-v4` runs, ends
with `runner::plan_testexec`'s 72 chunks, and the wrapper dispatches each
(below). `OWED_SECTIONS` is empty.

**Local proof.** `cd evals && SWARMAIL_BIN=… cargo test --locked --test
testexec` (about 5 s) runs ten trials of all five flows against the real
candidate at 8 workers, and the whole subcommand twice. The subcommand runs
behind a scripted holder: 100 trials at 8 workers with the record checked,
and a holder's exit 1 kept. The other tests use scripted loopback stores
speaking real SMTP and the documented Mailpit, Inbucket and GreenMail
shapes. They cover foreign mail counted once across pages and rescans,
delayed mail, mailbox-local ids, a partial page, a contradictory identity,
delete-by-id that removes only owned mail, a refused delete that never
escalates, the per-test purge and the single after-suite purge, the
chunk and suite cutoffs with every id unstarted, and an undrainable
fixture that cuts the suite with no purge. A held handler finishes against
its own trial, never the next. The subcommand's refusals spawn nothing.
A subject search a neighbour moved between its pages (issue #388) is
scripted by request ordinal: the delivery lands inside the search's first
page handler, after the page is taken. Beside neighbours the poll reads it
again from page one on its cadence and answers with exactly this test's
mail (one move, page offsets `0, 250, 0, 250`). Alone, the same move is
`operation: scan: incomplete` at once (offsets `0, 250`). A search that
never settles ends on the wait's cutoff as a timeout saying the subject
listing kept moving, with no fetch and no mutation. An expired wait sends
no request, and a 500 after a move keeps its status failure. The cutoff
proofs are ordered by request ordinal too: a first page that never answers
holds the wait to its cutoff, so the outcome never depends on how many
scans fit in the budget. A re-read stalled at the cutoff is the moving
timeout with no late answer. A short complete answer, a move, a short
complete answer again and a stalled scan keep the ordinary count timeout
(`saw 5`), and a first scan stalled at the cutoff says there was no time
left to poll. Only those stalls wait out a budget (2 s each).
`cargo test --locked --test mail_compare suite_section` checks the golden
plan, the 1/12 refusal, the coordinate and its owner, the section, the
control lines, every record field corrupted one at a time, the verdict and
the recomputed figures.
`api_section::the_testexec_host_proofs_are_discovered_and_refuse_without_their_bytes`
lists all five host proofs and runs each alone with its variables removed, so
each fails naming them. `api_section::only_the_holder_enters_the_delegated_scope`
runs the real `scoped_driver` against a recording `systemd-run`: only
`hold` is wrapped (`--user --scope --quiet -p Delegate=yes --`), and an
adapter mode runs in place.

**Story D's two real runs passed; issue #388's three are open.**
`api_section::testexec_real_swarmail` (the candidate, parallelism 1) and
`api_section::testexec_real_mailpit` (the lock-pinned Mailpit, parallelism
8) run one full, bounded coordinate each on the delegated dispatcher host.
The dispatcher ran both alone at `eb9e34c`, and both passed 100 of 100. Its
output is in PR #384's comments. Issue #388 adds
`api_section::testexec_real_mailpit_p32` (Mailpit at parallelism 32, the
protocol's ceiling), `api_section::testexec_real_smtp4dev_p8` and
`api_section::testexec_real_smtp4dev_p32` (smtp4dev 3.16.1 as pinned in
lock v5, at 8 and 32 workers). Both targets' subject searches are
store-wide, and twenty trials share each subject. Before #388, a search
that moved between its pages ended the wait as a harness loss. The poll
now reads it again inside the wait's cutoff, only beside neighbours. All
three passed on the dispatcher host at `57a54ec`; they stay open until the
dispatcher's run at the final head, whose receipts it attaches to the pull
request. The poll's cutoff is the work deadline less `REQUEST_BOUND`, and
since #388 it also bounds every page of every poll scan. The native
await's HTTP call and the stream's scans are still bounded by the full
work deadline. So a poll answer still in flight at the cutoff is refused,
where an await's arriving then would be taken: one window, one scan wide.
The moving-search design's acceptance criterion 3 requires it, so it is
stated here and not changed. Each proof passes only exactly, or the
dispatcher reports the documented outcome it saw verbatim: its
denominator, reason, exit and teardown evidence. Exactly means exit 0,
100 of 100 scored passes with cleanup proved, the chunk sealed and admitted
by `admit_chunk` (the executable rechecked by digest, the report recomputed),
the suite window measured with its counters, and every cleanup receipt
proving `cgroup_removed`. They need `MAIL_COMPARE_BIN` (the built driver),
`SWARMAIL_EVALS_BIN` (the built eval binary) and, for a competitor,
`MAIL_COMPARE_MAILPIT` or `MAIL_COMPARE_SMTP4DEV` (the pinned executable:
Mailpit's `mailpit`, smtp4dev's `Rnwood.Smtp4dev` member of the lock's
archive). The candidate is Cargo's own
`swarmail`, which `pinned_args` supplies. Without them each fails naming
them. A proof reads only its own competitor's variable, but the block
below exports and checks both, so as written it needs both pinned
executables; a dispatcher running only one competitor's proofs drops the
other's `export` and `pinned` lines. Only `scoped_driver` puts the
driver's `hold` in a delegated scope; Cargo, the test binary and the eval
client stay outside it. The seat that built story D had no delegated
scope: the Swarmail proof failed naming the missing user bus, and the
holder alone refused with `resources: no delegated cgroup v2 (cpu memory
pids)`. The driver is built as `collect-v4` builds it (`cargo bench
--no-run`, optimized). The dispatcher runs each alone,
with at most 32 workers and 600 s, and attaches its output, exit and load
before and after to the pull request before merge:

```bash
cargo build --locked --bin swarmail
drv=$(cargo bench --locked --no-run --bench mail_compare --message-format=json \
  | grep -o '"executable":"[^"]*mail_compare-[^"]*"' | tail -n1 | cut -d'"' -f4)
(cd evals && cargo build --locked --bin swarmail-evals)
bin=$(cargo test --locked --test mail_compare --no-run --message-format=json \
  | grep -o '"executable":"[^"]*mail_compare-[^"]*"' | tail -n1 | cut -d'"' -f4)
export MAIL_COMPARE_BIN="$drv" SWARMAIL_EVALS_BIN="$PWD/evals/target/debug/swarmail-evals"
export MAIL_COMPARE_MAILPIT=/path/to/the/pinned/mailpit
export MAIL_COMPARE_SMTP4DEV=/path/to/the/pinned/Rnwood.Smtp4dev
# record the candidate's digest; each pinned competitor must match lock v5
sha256sum target/debug/swarmail
pinned() {
  test "$(sha256sum "$2" | cut -d' ' -f1)" = \
    "$(jq -r --arg t "$1" '.entries[] | select(.target==$t) | .pin.artifact.executable_sha256' \
       docs/evals/sources.lock.json)"
}
pinned mailpit "$MAIL_COMPARE_MAILPIT" || exit 2
pinned smtp4dev "$MAIL_COMPARE_SMTP4DEV" || exit 2
run_one() (
  cat /proc/loadavg || exit 2
  rc=0
  timeout 600 taskset -c 0-31 "$bin" --ignored --exact "$1" --test-threads=1 --nocapture || rc=$?
  cat /proc/loadavg || exit 2
  exit "$rc"
)
run_one api_section::testexec_real_swarmail
# a separate dispatcher invocation
run_one api_section::testexec_real_mailpit
# issue #388: each in a separate dispatcher invocation, each open
run_one api_section::testexec_real_mailpit_p32
run_one api_section::testexec_real_smtp4dev_p8
run_one api_section::testexec_real_smtp4dev_p32
```

A passing run prints `host proof passed: testexec.<target>.p<n>.r0: 100 of
100 pass, …` with its `foreign_seen`, suite wall time, target CPU, peak
memory and client CPU.

## Protocol v4: story E's preparation for the freeze (#431, 2026-12-06)

Story E of accepted decision
[0132](../decisions/0132-mail-comparison-protocol-v4.md) freezes protocol v4
and lock v5 and then collects. This section records the preparation, issue
#431 (part of #351 and #349). It freezes nothing and collects nothing:
`draft/protocol.v4.json` keeps `"status": "draft"`, `protocol.json` and
`sources.lock.json` stay the active v3 pair, and no `FROZEN_PROTOCOL_V4_SHA`
or `FROZEN_LOCK_V5_SHA` exists. 0132's addendum of 2026-12-06 records the
same cell decisions with their citations, and its follow-up of the same day
records the review's corrections (MailHog's read by id, the open MailSlurper
`raw_source` ruling, Alkemio's narrowed negative, the release clear's
evidence and GreenMail's per-section read paths).

**Every cell decided from bytes in the repository.** The dispatcher's
captures of 2026-12-06 were checked against their manifest (size, sha256,
git blob or archive member). Each capture a cell cites moved under its
consuming pin's `sources/<target>/` with a lock v5 document entry of its
neighbours' shape. The uncited captures (`APIv2.md`, `IStorage.go`,
`MailItem.go`, `MailSearch.go`, `PruneOption.go`) were removed with the
staging directory.

| Product and cell | Decision | Evidence |
|---|---|---|
| swarmail `raw_source` | supported | `repo:docs/guide/rest-api.md`: `GET /api/v1/messages/{id}/raw`, the RFC 5322 source |
| mailhog `retention_cap` | not supported | `mailhog-config.md` (tagged `docs/CONFIG.md`) is the complete option table and names no cap; `mailhog-storage-memory.go` appends every message and removes one only by `DeleteOne` or `DeleteAll` |
| mailhog `raw_source` | supported | `mailhog-apiv1.md`: `GET /api/v1/messages/{ message_id }/download`, "Download the complete message"; `mailhog-server-api-v1.go`'s `download` writes the stored headers and body. A whole-message read, with no claim of original-octet fidelity |
| inbucket `server_search` | not supported | `inbucket-rest-routes.go` registers every REST route; the mailbox routes take a name and an id, never a recipient-and-subject filter. The client lists the mailbox and filters exactly |
| greenmail `server_search` | not supported | `greenmail-openapi.yml` lists every path; the message read takes a user and a folder, no search parameter. The client reads the folder and filters exactly |
| alkemio-mailslurper `raw_source` | not supported, on the documented HTTP surface | `alkemio-setup-services-listener.go` and `alkemio-setup-admin-listener.go` inventory the routes and document no source-returning route; `alkemio-service-controller.go`'s `/mail/{id}/message` answers the HTML body, and the rest are records, lists, counts and attachments. `GET /mail/:id` answers a JSON `MailItem` whose fork-specific definition the image does not carry. #432 settles that record from the pinned executable's own response, and the cell now cites it (below) |
| alkemio-mailslurper `retention_cap` | **not inspected** | the image carries no source of its options; #432 narrows it and it stays open (below) |
| mailhog native `get`, `extract_code`, `extract_link` | supported, by id (`by_id`; the extractions `client_extract`) | `mailhog-apiv1.md`: `GET /api/v1/messages/{ message_id }`, "Returns an individual message including message content"; `mailhog-server-api-v1.go` registers it to `message`, which loads the requested id and marshals it. The MCP surface keeps 0129's inventory (a labelled scan of `mailhog_list`) |
| mailhog native `delete` | supported, by id | `mailhog-apiv1.md`: bodyless `DELETE /api/v1/messages/{ message_id }`, 200 on success; registered in `mailhog-server-api-v1.go` |
| mailhog native `clear` | supported, scope `all` | `mailhog-apiv1.md`: bodyless `DELETE /api/v1/messages`, "Deletes all messages", 200; registered in `mailhog-server-api-v1.go` |
| mailslurper (release) and mailslurper-source-build native `clear` | supported, scope `all` | the listener registers `DELETE /mail`; the controller binds a `DeleteMailRequest`, refuses a code outside `PruneOptions` and answers 200 with `strconv.Itoa` of the deleted rows; `mailslurper-pkg-delete-mail-request.go` (`pruneCode`), `mailslurper-pkg-prune-options.go` (`all`, "All emails"), `mailslurper-pkg-prune-code.go` (`all` converts to the empty cutoff) and `mailslurper-pkg-s-q-lite-storage.go` (an empty cutoff binds no date parameter). The SQL predicate itself (`getDeleteMailQuery`) is in a file no capture holds: "All emails" is the option list's statement, beside the absent date bound, and the untimed whole-store postcheck, not the reply, proves the store empty. The release keeps its published `does_not_start`; only the source build is scheduled |
| alkemio-mailslurper native `clear` | not inspected in #431; **supported**, scope `all`, since #432 (below) | the image registers `DELETE /mail`, and its controller hands the prune code to a `pkg/mailslurper` the image carries no source of; #432 decides it from the pinned executable's observation |

#431 left the two Alkemio cells open on purpose. A launch that retained 600
deliveries, a working `DELETE` on another product, or the release archive
cannot stand in for the fork's own options. #432 decides the clear from the
pinned executable's own observation and leaves `retention_cap` open (below). GreenMail's read paths are a
recorded fact, not an open item: the API and test-execution sections read it
over REST and the cost section's visibility check over POP3, as v3 does
(acceptance answer 8, and 0132's 2026-12-06 addendum).

One inherited ruling is open, and the draft lists it as its own
`unresolved` entry, so the freeze check sees it. v3's record, which v4
keeps, has the release and source build's `raw_source` as `not_supported`,
citing the listener. That same listener registers `GET /mail/:id/messageraw`,
and the controller's `GetMailMessageRaw` answers it, as HTML, with the body
column `GetMailMessageRawByID` reads (`mailslurper-pkg-s-q-lite-storage.go`).
#431 decides only the `not_inspected` cells. Both inherited cells stay as
recorded until the operator rules, from that evidence, whether the returned
representation meets the `raw_source` definition. #432 adds the source
build's own observed answer to that evidence (below).

**Built.** The shared clients send the three new operations
(`clients/mailhog.rs`, `clients/mailslurper.rs`, dispatched by
`Client::delete` and `Client::clear`), each id one percent-encoded path
segment and only the documented 200 a success. MailHog's native `get` is
API v1's read by id, one bounded bodyless request with the decoded `ID`
bound to the requested one (`OpError::WrongId`, a `wrong_result`), and its
extractions time that read. A failed read is kept and ends its sample; no
listing is sent in its place
(`api_section::mailhogs_get_is_one_documented_read_by_id_bound_to_its_id`,
`api_section::mailhogs_read_cells_send_one_by_id_request_per_operation_and_bind_the_id`,
and the suite's
`testexec::mailhogs_suite_reads_each_message_by_its_documented_id_route`). MailSlurper's reply must be
its decimal count. The 0129 adapters still offer no delete or clear
(`not_supported` on MCP). #432 adds the Alkemio image's clear (below). The API
section plans, measures and postchecks them like every other destructive
cell: MailHog's three delete cells and one global clear, and the source
build's one global clear. A completed delete must leave its scope holding
exactly the survivors, the global clear must leave a complete store listing
empty, and the batch ledger reads every other id. A 200 that kept its victim
or took a neighbour is a `wrong_result` with no successful latency. A listing
that cannot be read completely stops the run unverified, never with a
success. The suite's cleanup follows the capability table (0132 §8.4):
MailHog is `delete_by_id`, and the source build clears per test at 1 worker
and once after the suite at 8 and 32. Since #432 the Alkemio image's cleanup
is the source build's (below).

**The collected plan is 264 chunks.** `runner::plan_v4` is unchanged for
its first 192 coordinates: 24 cost, 24 waits, 96 native API and 48 MCP API.
After them come the 72 `testexec.<target>.p<parallelism>.r<repetition>`
chunks (eight launchable targets, parallelism 1, 8 and 32, three rotated
repetitions). The wrapper runs each one as `swarmail-evals testexec`, in the
API MCP chunks' discipline (issue #385). The eval client and its fixture
workers run in a fresh client scope, entered through the driver's
`client-enter`. The holder (`hold --control testexec-v1`, through the
chunk's shim) is the only process of the chunk's delegated scope. Each chunk
runs under the same bound (`timeout --kill-after=30 560`, `taskset` on at
most nproc/4 CPUs and never more than 32), with the same load readings,
client judgment, ledger entry and publication after both scopes are judged.
Inside a chunk, the suite's own bounds are unchanged: 30 s per test, 540 s
per suite, and the chunk deadline. A sealed measured loss exits 1. An
interrupt, an infrastructure failure, a surviving client process or an
unproved teardown exits 2 and leaves the run incomplete. `collect-v4
--dry-run` prints all 264 commands once each, in plan order, and launches
nothing (`v4::collect_v4_dry_run_prints_all_264_coordinates_with_their_owners`).

**Admission covers every suite coordinate.** `admit-v4` recomputes the plan
and requires exactly one sealed chunk and one ledger entry for each of the
264 coordinates. A suite chunk is admitted like any other: its
`testexec.json` is checked against its coordinate, the corpus seed and its
target's `wait-best` row, and its `testexec` key is recomputed from the record
and its suite window. Its launch and cleanup receipts and its executable
digest are rechecked, and its ledger entry must carry the client scope
receipt that proves its own unit clean. `admit-v4 --seal` also writes
`report-testexec.json`: every suite chunk's recomputed section, in plan
order, under the run's identity. The seal refuses an existing file, and
verification names the first differing path. A missing, extra, duplicated,
swapped, unsealed or tampered suite coordinate, or one with a missing or
foreign receipt, refuses
(`v4::admit_v4_refuses_each_missing_extra_swapped_unsealed_or_tampered_suite_coordinate`).

**Records.** `clients_sha256` holds one digest per client module (above),
and `OWED_SECTIONS` is empty. #431 left five items in the draft's
`unresolved` list; #432 leaves four (below).

## Protocol v4: story E's Alkemio cells from the pinned binary (#432, 2026-12-06)

Issue #432 (part of #351 and #349) decides what the pinned Alkemio
executable's own bytes and behaviour settle. It freezes nothing and collects
nothing: `draft/protocol.v4.json` keeps `"status": "draft"`, `protocol.json`
and `sources.lock.json` stay the active v3 pair, and no
`FROZEN_PROTOCOL_V4_SHA` or `FROZEN_LOCK_V5_SHA` exists. 0132's record
addendum of 2026-12-06 (#432) states the same facts.

**The evidence, and what it is.** On 2026-12-06 the dispatcher observed two
pinned executables on its host, each on a fresh SQLite store with the
`config.json` lock v5 declares for it. The first was the Alkemio executable
(lock v5's `executable_sha256`) on its musl loader (lock v5's checked
runtime member), as `alkemio-observe-binaries.sha256` records. The second
was the source build at lock v5's digest, as
`mailslurper-observe-binaries.sha256` records. The dispatcher also read
the Alkemio executable's own DWARF data and symbol table, and supplied three
source files the image carries beside it. Every file was checked against its
manifest (size and sha256). Each file a cell or the record cites now lives
under its consuming pin's `sources/<target>/`, with a lock v5 document entry
whose attribution says what it is. The entry point and the configuration and
storage setup are image members (`image`). The two inventories are a host
inspection of the executable's bytes (`supplied`, `build_evidence`). The
rendered config and the SMTP deliveries are launch inputs (`supplied`,
`setup`). The `curl` transcripts are replies observed from the pinned
executable (`supplied`, `api`). Every supplied record names its staging
path, its sha256 and the executable's full digest. The replies carry
server-chosen message ids and `Date` headers, so they record that one run.
They are not reproducible bytes, and no check pretends otherwise: the tests
hash the archived bytes and compare ids and subjects within the run. Files
nothing cites were removed with the staging directory.

| Product and cell | Decision | Evidence |
|---|---|---|
| alkemio-mailslurper native `clear` | **supported**, scope `all`, `{"pruneCode":"all"}` | the image's `alkemio-setup-services-listener.go` (`DELETE /mail`) and `alkemio-service-controller.go` (binds the request, answers 200 with `strconv.Itoa` of the rows deleted); `alkemio-observe-binaries.sha256` (the executable and loader started, both lock v5's); `alkemio-observe-config.json` (a fresh SQLite store); `alkemio-observe-02-pruneoptions.txt` (all four options: `60plus`, `30plus`, `2wksplus`, `all` "All emails"); `alkemio-observe-03-list-fresh.txt` (empty before delivery); `alkemio-observe-04-smtp-deliveries.txt` (two messages to Alice, one to Bob, octets as sent); `alkemio-observe-06-list-before.txt` (one complete page of the three); `alkemio-observe-10-delete-all.txt` (the request, and 200 with `3`); `alkemio-observe-12-list-after.txt` (the complete listing after it, empty) |
| alkemio-mailslurper `raw_source` | not supported, on the documented HTTP surface; the cell cites `alkemio-observe-07-get-by-id.txt` | `alkemio-setup-services-listener.go` and `alkemio-setup-admin-listener.go` inventory the routes, and none returns a source. For observe-a1, whose id the listing gives, `GET /mail/{id}` answered the JSON record: its `body` is the decoded text with `<br/>` added, `Message` is `null`, and no field holds the delivered header block (`alkemio-observe-07-get-by-id.txt`). `GET /mail/{id}/message` answered that HTML body (`alkemio-observe-08-get-message.txt`). `GET /mail/{id}/messageraw` answered 404 for the same known id (`alkemio-observe-09-get-messageraw.txt`). None of the three shows the delivered `Message-ID`, `Date`, `X-Observe` or `MIME-Version` lines |
| alkemio-mailslurper `retention_cap` | **not inspected** at #432 | narrowed, open at #432: see below; #433 decides it **not supported** from the executable's own bytes (next section) |

**Alkemio's `retention_cap`, narrowed but open at #432.** `alkemio-binary-types.txt`
gives the executable's `Configuration` structure whole: 25 members, none a
count or age limit on stored mail. They are the addresses and ports, the
database settings, `MaxWorkers`, `AutoStartBrowser`, the certificate and key
files, `Theme`, the authentication settings, `Credentials` and
`StorageType`. In `alkemio-binary-functions.txt`, the only functions of the
program's own packages named for deleting mail are the three storages'
`DeleteMailsAfterDate`. The image's `alkemio-mailslurper.go` registers two
flags, `logformat` (default `simple`) and `loglevel` (default `info`).
`alkemio-setup-config.go` loads `config.json` from the working directory,
the entry point validates it, and `alkemio-setup-database.go` opens the
configured storage. Those are image members, and nothing attests that the
executable was built from them. A function list shows no callers, and a
structure layout shows no decoder. So the cell stays `not_inspected`, and
the first ledger item below names what is missing.

**The source build's `messageraw`, as evidence for the operator.** The
source build's complete listing (`mailslurper-observe-06-list-before.txt`)
binds observe-a1 to the id the observation then requested.
`GET /mail/{id}/messageraw` answered 200 `text/html` with the decoded body
alone, `first for alice` and `line two`, each CRLF after them rewritten as
a CR and `<br />` (`mailslurper-observe-09-get-messageraw.txt`). None of the delivered header lines is in
it, `X-Observe` included, though the octets as sent carry them
(`mailslurper-observe-04-smtp-deliveries.txt`). The release was not
observed, because it does not start. This is evidence for the operator's
ruling, not a ruling. The release and source build keep their recorded
`not_supported` `raw_source`, citing their listener, and the draft keeps the
ruling as one `unresolved` entry.

**Built.** The Alkemio client sends its clear through the shared
`Client::clear`, as the source build does: one `DELETE /mail`, content type
`application/json`, the exact body `{"pruneCode":"all"}` and no query,
whatever scope it is handed. Only a 200 whose body is a nonempty ASCII
decimal that fits in a u64 acknowledges it. A 204, an empty, signed or padded
body, or an overflowing count is a failure
(`api_section::mailslurpers_clear_sends_prune_code_all_and_reads_the_deleted_count`).
Its capability cites only its own pin: the image's listener and controller,
and the observation (`clients/mailslurper.rs`, `alkemio_clear`). The API
section plans it as the source build's one global clear, last at each fill
and repetition, with one sample. The untimed complete listing of the whole
store on the same instance decides every measured clear. A store that
answers 200 with a plausible count and keeps any mail, even only another
recipient's, is a `wrong_result` with no successful latency. A listing that
is incomplete, or whose page fails after the clear, stops the run unverified
(`api_section::the_new_mutations_are_exact_only_when_the_store_shows_their_effect`).
The test-execution suite takes Alkemio's cleanup from that capability, as
the source build's: `global_clear_per_test` at 1 worker, and at 8 and 32
`global_clear_after_suite`, one clear after every worker settled. A worker
that cannot settle keeps that clear from running
(`testexec::alkemios_suite_clears_after_each_test_alone_and_once_after_parallel_workers`,
`testexec::a_fixture_that_cannot_drain_cuts_the_suite_and_no_global_clear_runs_beside_it`).
No launchable target is `unavailable` any more. `clients_sha256` holds the
changed modules' digests. The freeze check now finds no `not_inspected` API
cell in the client tables, and the refusal is still proved against a table
that keeps one open
(`v4::a_frozen_v4_reads_its_api_cells_from_the_client_tables`).

**Records.** #432 left four items in the draft's `unresolved` list:
Alkemio's `retention_cap`, the operator's ruling on the release and source
build's inherited `raw_source`, the freeze after the host proofs at the final
head, and the collection. #433 decides the first (next section).

## Protocol v4: Alkemio's retention from its executable's bytes, and one read-id rule (#433, 2026-12-06)

Issue #433 (part of #351 and #349) closes the Alkemio retention entry from
the pinned executable's own bytes, makes the mutation proofs' wait for their
seeded mail follow the measured path's settle rule, and gives every native
read one rule for the id it returns. It freezes nothing and collects nothing:
`draft/protocol.v4.json` keeps `"status": "draft"`, `protocol.json` and
`sources.lock.json` stay the active v3 pair, and no `FROZEN_PROTOCOL_V4_SHA`
or `FROZEN_LOCK_V5_SHA` exists. 0132's record addendum of 2026-12-06 (#433)
states the same facts.

**The evidence, and what it is.** The dispatcher inspected the pinned Alkemio
executable (lock v5's `executable_sha256`, `1c7556f3…f46db6379`) on its host
on 2026-12-06 without running it: `inspect-binary.py`, archived as
`alkemio-inspect-binary.py` and locked as the procedure, read the ELF
sections, the symbol table (GNU readelf 2.46), a disassembly of `.text` (GNU
objdump 2.46) and the Go runtime's own type data with Python 3.14.4. Its
seventeen cited outputs are `alkemio-inspect-*.txt`, each locked as a host
inspection of the executable's bytes that the same executable and tool
versions reproduce. It also observed a restart of that executable on its
musl loader (lock v5's checked runtime member) on one SQLite file
(`alkemio-restart-*`): the rendered config and the deliveries are launch
inputs, `alkemio-restart-binaries.sha256` is the `sha256sum` of what it
started, and the replies, exit statuses and file listings are one run's
record, not reproducible bytes. The tests hash every archived file and check
its meaning offline; none replays an observation. The usage observation, the
restart's other steps, both procedures of the observations and the staging
manifest are cited by nothing and were removed with the staging directory.

| Question #432 left | What the executable's bytes show | Evidence |
|---|---|---|
| its complete flag registration | three calls enter package `flag` from outside it: `main.init` calls `flag.String` twice (`logformat`, default `simple`; `loglevel`, default `info`) and `main.main` calls `Parse`. No other command-line package is linked, and no own function reads the environment | `alkemio-inspect-flag-registrations.txt`, `alkemio-inspect-packages.txt`, `alkemio-inspect-environment-reads.txt` |
| how its loader decodes `config.json`, every option and the default of each one left out | `main.setupConfig` hands `config.json` to `LoadConfigurationFromFile`, its only caller; that opens the file and calls `LoadConfiguration`, which allocates a new `mailslurper.Configuration`, reads the whole file and calls `encoding/json.Unmarshal` with a `*mailslurper.Configuration` pointing to it, storing nothing into it before or after. The structure has 25 fields; 24 carry a JSON key and `StorageType` is tagged `json:"-"`. A key left out keeps its zero value: `""` for `wwwAddress`, `serviceAddress`, `smtpAddress`, `dbEngine`, `dbHost`, `dbDatabase`, `dbUserName`, `dbPassword`, `certFile`, `keyFile`, `adminCertFile`, `adminKeyFile`, `theme`, `authSecret`, `authSalt` and `authenticationScheme`; `0` for `wwwPort`, `servicePort`, `smtpPort`, `dbPort`, `maxWorkers` and `authTimeoutInMinutes`; `false` for `autoStartBrowser`; a nil map for `credentials`. None is a count or age limit on stored mail. Later validation and backend selection may reject or derive values; they add no field | `alkemio-inspect-config-loader-calls.txt`, `alkemio-inspect-config-loader-disassembly.txt`, `alkemio-inspect-config-struct-runtime-type.txt` |
| whether startup, ingest, storage or background work deletes mail with no request | the mail removal, `DeleteMailsAfterDate`, is slot `0x28` of each storage's `IStorage` table, and nothing calls it directly. Of the seven own sites that call a slot `0x28`, only `(*ServiceController).DeleteMail` takes the table from its `Database IStorage` field, after `PruneCode.ConvertToDate`; the others are connection, error, session and JWT interfaces. Only the route registration in `main.setupServicesListener` references that handler. The application's only removal statements are the prune's two; every other `DELETE FROM`, `DROP TABLE` or `TRUNCATE` is the SQLite library's own. The one goroutine with no fixed function runs the listener's receivers, and the only receiver (`DatabaseReceiver`) calls slot `0x58`, `StoreMail`. Two timers wait for a free worker and open the browser; there is no ticker. Startup removes the SQLite file and is described with the storage (above, "Alkemio's store at startup") | `alkemio-inspect-own-interface-tables.txt`, `alkemio-inspect-delete-callers.txt`, `alkemio-inspect-struct-layouts.txt`, `alkemio-inspect-own-sql-strings.txt`, `alkemio-inspect-removal-text.txt`, `alkemio-inspect-sqlite-delete-disassembly.txt`, `alkemio-inspect-background-work.txt`, `alkemio-inspect-receiver-disassembly.txt`, `alkemio-inspect-storage-startup-disassembly.txt`, `alkemio-inspect-file-removal-calls.txt`; the restart in `alkemio-restart-config.json`, `alkemio-restart-binaries.sha256`, `alkemio-restart-02-smtp-deliveries.txt`, `alkemio-restart-03-first-mailcount-after-delivery.txt`, `alkemio-restart-05-first-exit.txt`, `alkemio-restart-06-store-file-between-runs.txt`, `alkemio-restart-07-second-mailcount.txt`, `alkemio-restart-10-store-file-after-second-run.txt` |

So alkemio-mailslurper's `retention_cap` is **not supported** for the lock
v5 executable on its SQLite launch, citing
`alkemio-inspect-config-struct-runtime-type.txt`: no option sets a count or
age cap and no background work removes mail while it runs. The launch sets
no cap, as the capability table's consistency check requires of a
`not_supported` cell. The limits of this evidence: the slot scan sees
indirect calls through a loaded table slot in the 378 own functions, not a
call made through reflection (no method-value or method-expression wrapper
of `DeleteMailsAfterDate` exists); what the linked SQLite C library does with
its own journal and temporary files is not traced, though the executable
imports `unlink`, `rmdir`, `ftruncate` and `getenv`
(`alkemio-inspect-c-library-imports.txt`); the MySQL and MSSQL storages are
read only as far as their tables and statements. The source build and the
official release were not inspected.

**The mutation proofs' wait.** At `e986486d` the dispatcher ran
`api_section::mutation_real_alkemio_mailslurper_clear` alone five times
against the pinned executable and loader. One passed ("10 messages of two
recipients, none left"); four failed within a second, each at
`api_section.rs:7293` with "a complete listing: Incomplete". The clear
worked: MailSlurper answers `250` before it stores, so a listing read while it
catches up can have a count and a page that disagree, and the wait panicked
on it before any mutation. Now the four mutation proofs wait for their ten
seeded messages by the measured path's rule (`api::settled`): fewer than ten,
or a listing that moved under the scan, is read again every 100 ms until one
60 s deadline that also bounds each read; any other answer is final. Only
exactly ten distinct ids, six for one recipient and four for the other,
pass; more, no store-wide listing, a refusal or a malformed page fails at
once, and the bound fails naming the count seen or that the listing stayed
incomplete. The listing after the mutation is read once and strictly: an
incomplete one there fails the proof
(`api_section::a_host_proofs_seed_wait_reads_a_store_still_storing_again_until_it_shows_the_seed`,
`api_section::a_host_proofs_seed_wait_fails_at_its_bound_on_a_listing_that_never_completes`,
`api_section::a_host_proofs_seed_wait_keeps_the_settle_rule_and_its_one_bound`).
The other ignored real-binary proofs that read a listing while a store may
still be storing or evicting now use the same classification within their
own original bounds: `eight_targets::listed_all` (the round-trip, hostile
input and cap proofs), the 262-message scan and MailHog's 1,200-message
check, Mailpit's cap probe (a scan that moves while it evicts is read again
inside its 20 s window; its range and oldest-only checks are unchanged), and
the MailSlurper wire-corpus capture and MCP adapter test, which now need one
complete page whose items are its `totalRecords` and use that very reply
(`a_real_proofs_wire_wait_reads_a_moving_or_short_store_again_and_stops_on_anything_final`,
`a_raw_mailslurper_listing_is_complete_only_when_its_own_page_matches_its_count`).
Mailpit's and MailHog's MCP adapter tests read their own complete page after
the count and are unchanged; so are event visibility, the measured reads,
the confirmed fill and every post-mutation check.

**One rule for the id a read returns.** `Client::get` no longer renames a
read's answer to the requested id. Every family whose documented read reply
states the message's id must state the requested one, compared as the id's
text, or the read is `wrong_id` (`OpError::WrongId`), a `wrong_result` row
with no successful latency for `get`, `extract_code` and `extract_link`
alike: Swarmail (`repo:src/api.rs`, `repo:src/model.rs`), Mailpit
(`mailpit-swagger.json`'s `Message.ID`), MailHog (unchanged: one read by id)
and the MailSlurper family, for the release, the source build and the Alkemio
image (`GetMailByID`'s `MailItem`, and Alkemio's observed record). GreenMail's
folder entries state their `uid`: the one entry of the requested uid is the
answer, a nonempty folder of other uids is `wrong_id`, an empty folder is a
404 and two of that uid are incomplete. smtp4dev's `GetMessageSourceRaw` and
Inbucket's `source` route answer the message source alone and state no id,
each module says so citing its document, and each names its result by the
key it addressed, never by a sender's `Message-ID`
(`api_section::every_read_that_states_an_id_must_state_the_requested_one`,
`api_section::greenmails_read_takes_the_one_entry_stating_the_requested_uid`,
`api_section::a_raw_source_read_states_no_id_and_is_named_by_the_key_it_addressed`).
The evals crate's native source reads through the same `Client::get`, so its
fetch fails on a wrong id before its recipient and subject checks
(`native_source::tests::a_fetch_of_another_id_with_the_same_content_fails`).
`clients_sha256` holds every changed module's digest.

**Records.** The draft's `unresolved` list holds three items: the operator's
ruling on the release and source build's inherited `raw_source` (unchanged,
byte for byte), the freeze after the host proofs at the final head, and the
collection. No capability cell is `not_inspected`.

### What the freeze still needed at #433 (the dispatcher's ledger)

This is the ledger as #433 left it. #436 closed its first three items: the
ruling, the host proofs and the freeze (next section). The collection, item
4, is the one step left.

*Dated note, 2026-12-07 (#487):* item 4 is done. The collection ran on
2026-12-06 (run `collect-v4-20261206T173114Z-2242409`), was admitted and is
published in [`v4-2026-12-06.md`](v4-2026-12-06.md).

1. **The MailSlurper release and source build's inherited `raw_source`.**
   The operator's ruling, from the cited messageraw evidence above (the
   listener, the controller, the storage, and since #432 the source build's
   observed answer), on whether that route's returned representation meets
   the `raw_source` definition. Both cells follow the one ruling.
2. **The host proofs, at the final head, one at a time.** Story B's
   `api_native_real_<target>` for the eight launchable targets and its four
   MCP proofs (commands above). Story D's two testexec proofs passed 100 of
   100 at `eb9e34c` (PR #384). Issue #388's three passed at `57a54ec`. Those
   results are dated evidence of earlier trees, and every one is owed again
   at the final head. #431 strengthens `api_section::api_native_real_mailhog`
   for the read by id: it checks the executable against lock v5, needs the
   fill reached, every `get`, `extract_code` and `extract_link` cell measured
   with every started row exact on `GET /api/v1/messages/{id}`, and every
   teardown receipt true; a `fill_not_reached`, blocked or unstarted row fails
   it. #431 also adds three mutation proofs, and #432 a fourth for the
   Alkemio image's clear. #431's three and the strengthened read proof have
   not run. #432's ran at `e986486d`: the dispatcher ran
   `api_section::mutation_real_alkemio_mailslurper_clear` alone, five times,
   against the pinned executable and loader, by the procedure below. One
   passed ("10 messages of two recipients, none left"); four failed within a
   second in the wait for the seeded mail, each "panicked at
   tests/mail_compare/api_section.rs:7293:10: a complete listing:
   Incomplete", before any mutation. #433 makes that wait settle (above).
   Every proof, these four included, is owed again at the final head, each
   in its own dispatcher invocation.
   Each mutation proof holds its pinned executable with the driver's `hold`, alone in a
   delegated scope. Before launch it checks the executable against lock v5,
   and the Alkemio proof also checks its loader against lock v5's checked
   runtime member (`lib/ld-musl-x86_64.so.1` under `MAIL_COMPARE_MUSL`).
   It then seeds ten messages for two recipients over SMTP, mutates through
   the shared client and reads the whole store before and after. A pass
   needs the hold's exit 0 and a receipt that proves the leaf removed. The
   proofs need `MAIL_COMPARE_BIN` (the built driver) and
   `MAIL_COMPARE_MAILHOG`, `MAIL_COMPARE_MAILSLURPER_SOURCE_BUILD` or
   `MAIL_COMPARE_ALKEMIO_MAILSLURPER` (the pinned executable); the Alkemio
   proof also needs `MAIL_COMPARE_MUSL` (the runtime root holding the musl
   loader). Without them they fail, naming the missing variables, the loader
   alone included
   (`api_section::the_mutation_host_proofs_are_discovered_and_refuse_without_their_bytes`).
   The test binary stays outside any scope. Each proof runs in its own
   dispatcher invocation:

```bash
drv=$(cargo bench --locked --no-run --bench mail_compare --message-format=json \
  | grep -o '"executable":"[^"]*mail_compare-[^"]*"' | tail -n1 | cut -d'"' -f4)
bin=$(cargo test --locked --test mail_compare --no-run --message-format=json \
  | grep -o '"executable":"[^"]*mail_compare-[^"]*"' | tail -n1 | cut -d'"' -f4)
export MAIL_COMPARE_BIN="$drv"
export MAIL_COMPARE_MAILHOG=/path/to/the/pinned/MailHog_linux_amd64
export MAIL_COMPARE_MAILSLURPER_SOURCE_BUILD=/path/to/the/source-built/mailslurper
export MAIL_COMPARE_ALKEMIO_MAILSLURPER=/path/to/the/alkemio/root/mailslurper
export MAIL_COMPARE_MUSL=/path/to/the/musl/runtime/root
run_one() (
  cat /proc/loadavg || exit 2
  rc=0
  timeout 600 taskset -c 0-31 "$bin" --ignored --exact "$1" --test-threads=1 --nocapture || rc=$?
  cat /proc/loadavg || exit 2
  exit "$rc"
)
# issue #431: each in a separate dispatcher invocation
run_one api_section::mutation_real_mailhog_delete
run_one api_section::mutation_real_mailhog_clear
run_one api_section::mutation_real_mailslurper_source_build_clear
# issue #431's review: the read by id, in its own dispatcher invocation
run_one api_section::api_native_real_mailhog
# issue #432: the Alkemio image's clear, in its own dispatcher invocation
# (ran five times at e986486d: 1 pass, 4 seed-wait failures; owed again)
run_one api_section::mutation_real_alkemio_mailslurper_clear
```

   A pass prints `host proof passed: mutation <target> <operation>: …` with
   the leaf it removed, and the read proof `host proof passed: native mailhog
   read by id at fill 1000: …` with each cell's exact count. The source build acknowledges mail before it stores
   it (its README), and so does the Alkemio image. For each mutation proof,
   all ten seeded messages, six for one recipient and four for another, must
   be listed completely within one 60 s bound on a fresh instance, by the
   settle rule (#433): a short or moving listing is read again, and the bound
   fails naming the count or the incomplete listing. A pass then needs one
   strict complete listing after the mutation: the seven survivors exactly
   after a delete, the whole store empty after a clear.
3. **The freeze.** Status `frozen`, `unresolved` empty, `FROZEN_PROTOCOL_V4_SHA`
   and `FROZEN_LOCK_V5_SHA` in the tests, and the v3 pair moved under
   `history/`.
4. **The collection.** `collect-v4` with its 264 chunks on committed, clean
   `main`, then admission and publication (0132 §11, §12).

## Protocol v4 frozen: the operator's `raw_source` ruling, the host proofs and the freeze (#436, 2026-12-06)

Issue #436 (story E of accepted decision
[0132](../decisions/0132-mail-comparison-protocol-v4.md), part 4; part of
#351 and #349) records the operator's ruling on MailSlurper's inherited
`raw_source`, records the dispatcher's host proofs and freezes protocol v4
with source lock v5. It collects nothing. 0132's addendum of 2026-12-06
(#436) records the same facts in two parts: the ruling, as the operator's,
and the freeze, as a record.

**The operator's ruling.** On 2026-12-06 the operator ruled that both
inherited `raw_source` cells, the MailSlurper release's and the source
build's, stay `not_supported`, both following that one ruling. This change
records a ruling the operator made; it makes none. Each cell now cites the
file that carries its own product's evidence:

| Product and cell | Decision | Evidence the cell cites |
|---|---|---|
| mailslurper (the official release) `raw_source` | not supported (the operator, 2026-12-06) | `mailslurper-pkg-s-q-lite-storage.go`: `GetMailMessageRawByID` scans the row and returns the `body` column alone. The listener registers `GET /mail/:id/messageraw` and the controller answers that string as HTML. The release does not start (`mailslurper-official-failure.txt`) and was not observed, so the cell cites no observation, and none of another executable |
| mailslurper-source-build `raw_source` | not supported (the operator, 2026-12-06) | `mailslurper-observe-09-get-messageraw.txt`: for observe-a1, whose id the complete listing binds (`mailslurper-observe-06-list-before.txt`), `200`, `text/html`, 37 bytes: the decoded body alone, each CRLF after a line rewritten as a CR and `<br />`, and none of the eight header lines delivered (`mailslurper-observe-04-smtp-deliveries.txt`) |

The evidence put to the operator was checked against these files and
matches them, with one difference. The dispatcher's account calls the
Alkemio decision (#432) the same kind of observation. It is an observation
of the pinned executable's own replies, but there `GET /mail/{id}/messageraw`
answered `404` for the known id, not a body. That cell rests on the JSON
record and the HTML body route. MailHog's cell stays `supported` because its
download route returns a whole message, the headers and then the body. The
ruling decides these two cells only. It makes no octet-fidelity claim for
any cell and says nothing of the release as a running server. It changes no
other cell, client module, measured path or the chunk plan.

**The host proofs, 2026-12-06.** The dispatcher's
[receipt](../../specs/v4-freeze/host-proofs-2026-12-06/RECEIPT.md) holds the
22 proofs this README owed: eight native API proofs, four MCP proofs, the
100,000-message fill, five test-execution proofs and four mutation proofs.
Each ran alone, as one process, on CPUs 0-31 of the shared dispatcher host
(`timeout 600 taskset -c 0-31 "$bin" --ignored --exact <proof>
--test-threads=1 --nocapture`). They ran at tree
`bb0f40d6843c6616d4fe5af2116b18830497a68e`, the tree #433 delivers. That is
this branch's tree before the commit that staged the receipt, and that
commit adds only the receipt's directory. The receipt names a tree, not a
commit on `main`. Each proof's complete output, its exit and the
`/proc/loadavg` reading before and after are in `logs/<proof>.log` beside
the receipt. The loads below are the 1-minute averages. The receipt is
output observed from one run: a new run prints new process ids, timings and
loads, so it is not reproducible bytes, and nothing here checks it as if it
were.

| Proof | Exit | Result | Load before | Load after | Seconds |
|---|---|---|---|---|---|
| `api_section::api_native_real_swarmail` | exit 0, 1 passed | passed | 22.09 | 20.53 | 15.37 |
| `api_section::api_native_real_mailpit` | exit 0, 1 passed | passed | 20.53 | 24.08 | 19.56 |
| `api_section::api_native_real_mailhog` | exit 0, 1 passed | passed | 24.08 | 22.87 | 11.37 |
| `api_section::api_native_real_mailslurper_source_build` | exit 0, 1 passed | passed on `fill_not_reached` (no cell measured) | 22.87 | 26.14 | 305.62 |
| `api_section::api_native_real_smtp4dev` | exit 0, 1 passed | passed | 26.14 | 19.49 | 33.84 |
| `api_section::api_native_real_inbucket` | exit 0, 1 passed | passed | 19.49 | 17.56 | 11.80 |
| `api_section::api_native_real_greenmail` | exit 0, 1 passed | passed | 17.56 | 12.21 | 54.56 |
| `api_section::api_native_real_alkemio_mailslurper` | exit 0, 1 passed | passed | 12.21 | 12.44 | 17.25 |
| `api_section::api_fill_100k_real` | exit 0, 1 passed | passed | 12.44 | 10.95 | 40.39 |
| `api_section::api_mcp_real_swarmail` | exit 0, 1 passed | passed | 10.95 | 9.48 | 41.40 |
| `api_section::api_mcp_bridge_real_mailpit` | exit 0, 1 passed | passed | 9.48 | 7.78 | 67.95 |
| `api_section::api_mcp_bridge_real_mailhog` | exit 0, 1 passed | passed | 7.78 | 7.91 | 70.44 |
| `api_section::api_mcp_bridge_real_mailslurper_source_build` | exit 0, 1 passed | passed on `fill_not_reached` (no cell measured) | 7.91 | 15.06 | 305.80 |
| `api_section::testexec_real_swarmail` | exit 0, 1 passed | passed | 15.06 | 16.96 | 8.09 |
| `api_section::testexec_real_mailpit` | exit 0, 1 passed | passed | 16.96 | 17.37 | 6.62 |
| `api_section::testexec_real_mailpit_p32` | exit 0, 1 passed | passed | 17.37 | 17.01 | 7.75 |
| `api_section::testexec_real_smtp4dev_p8` | exit 0, 1 passed | passed | 17.01 | 21.84 | 17.83 |
| `api_section::testexec_real_smtp4dev_p32` | exit 0, 1 passed | passed | 21.84 | 25.57 | 17.75 |
| `api_section::mutation_real_mailhog_delete` | exit 0, 1 passed | passed | 25.57 | 25.57 | 0.42 |
| `api_section::mutation_real_mailhog_clear` | exit 0, 1 passed | passed | 25.57 | 25.57 | 0.44 |
| `api_section::mutation_real_mailslurper_source_build_clear` | exit 0, 1 passed | passed | 25.57 | 25.57 | 0.79 |
| `api_section::mutation_real_alkemio_mailslurper_clear` | exit 0, 1 passed | passed | 25.57 | 26.73 | 0.76 |

`api_native_real_mailslurper_source_build` and
`api_mcp_bridge_real_mailslurper_source_build` passed on `fill_not_reached`
(0132 §6.4), the one other pass this README accepts for the source-built
MailSlurper. Such a pass proves the shortfall, held exactly, and nothing of
that route's operations: no cell was measured. The source build's clear has
its own proof, `mutation_real_mailslurper_source_build_clear`, which passed.

**What is frozen.**

- [`protocol.json`](protocol.json) is protocol v4
  (`fair-mail-comparison-v4`), `status` `frozen`, `unresolved` empty,
  sha256 `c52d5d544eecffa96a8aa9bf286ba0de47a762938f095bd6b49979053f69f504`,
  held as `FROZEN_PROTOCOL_V4_SHA`
  (`v4::the_active_records_are_the_frozen_v4_pair`).
- [`sources.lock.json`](sources.lock.json) is lock v5, the draft lock byte
  for byte, sha256
  `814495a76aafdea4f4f54fd3d7b8747273661bc6f27651c2fe34b01365f4e950`, held
  as `FROZEN_LOCK_V5_SHA`. Its attributions that name where bytes were once
  staged (`docs/evals/draft/captures-…`) are provenance and stay as written.
- Relative to the draft, the protocol differs only in its status, its
  `unresolved` list, its `change_reason` and the two citations above.
  `clients_sha256`, every capability status, every measured path and the
  264-chunk plan are the draft's. `mail_compare check` reports `protocol
  fair-mail-comparison-v4 is ready for collection` from the active paths
  with no other argument
  (`v4::the_frozen_v4_validates_and_is_ready_for_collection`). The draft
  directory is gone.
- Protocol v3 and lock v4 are
  [`history/2026-11-07-protocol.v3.json`](history/2026-11-07-protocol.v3.json)
  (sha256 `229babaac849ae832ecb1a9f8ec742c970d0f36edc9d26d4ff9bb9c3c0d7224e`)
  and
  [`history/2026-11-07-sources.lock.v4.json`](history/2026-11-07-sources.lock.v4.json)
  (sha256 `ed201599dd57441cbcf0c7e66e7c82a56dd217ef683b7bf4e72ae7ce9d3a04b1`),
  the bytes that were active, unchanged. `FROZEN_PROTOCOL_V3_SHA` and
  `FROZEN_LOCK_V4_SHA` follow the files. v3 is still collected from them,
  by the `--documents docs/evals` route v2 uses. Its documents are rechecked
  under `docs/evals`, not beside the lock
  (`v4::protocol_v3_collects_from_its_history_bytes_by_the_documents_route_up_to_launch`):

```bash
drv=$(cargo bench --locked --no-run --bench mail_compare --message-format=json \
  | grep -o '"executable":"[^"]*mail_compare-[^"]*"' | tail -n1 | cut -d'"' -f4)
"$drv" check --protocol docs/evals/history/2026-11-07-protocol.v3.json \
  --sources docs/evals/history/2026-11-07-sources.lock.v4.json --documents docs/evals
scripts/compare-mail.sh collect --output /path/to/new-v3-output \
  --protocol docs/evals/history/2026-11-07-protocol.v3.json \
  --sources docs/evals/history/2026-11-07-sources.lock.v4.json --documents docs/evals \
  --bin mailpit=… --bin mailhog=… --bin mailslurper-source-build=… --bin smtp4dev=… \
  --bin inbucket=… --bin greenmail=… --runtime greenmail=… \
  --bin alkemio-mailslurper=… --runtime alkemio-mailslurper=…
```

*Correction, 2026-12-06 (#437):* with the driver as it was at this freeze,
that command could not collect and seal v3. The one run of it ended with
exit 2 at the seal, its `samples.jsonl` over the 512 MiB artifact bound, and
is incomplete and unpublished. The bound is now sized for conforming runs
(*Protocol v3's full collection and the artifact bound*, below).
*Dated note, 2026-12-07 (#491):* the same command, run from main `7cb9fdd9` with
that bound, collected and sealed v3 as run `collect-20261206T233031Z-1907890`;
it was admitted twice and is published in [`v3-2026-12-07.md`](v3-2026-12-07.md).

### Story E's ledger: the collection is the one step left

Protocol v4 and lock v5 are frozen, by the two hashes above. What story E
still needs is the collection: `collect-v4`'s 264 chunks (24 cost, 96
native API, 48 MCP API, 24 waits and 72 test execution) on committed, clean
`main`, then admission and publication (0132 §11, §12, §13). It reads the
active pair and takes no `--protocol` or `--sources`. Every binary and
runtime root below is a placeholder for the pinned bytes lock v5 names. The
driver refuses to launch an executable whose digest differs from the lock's:

```bash
scripts/compare-mail.sh collect-v4 --output /path/to/new-output \
  --bin mailpit=/path/to/mailpit --bin mailhog=/path/to/mailhog \
  --bin mailslurper-source-build=/path/to/source-built-mailslurper \
  --bin smtp4dev=/path/to/smtp4dev --bin inbucket=/path/to/inbucket \
  --bin greenmail=/path/to/greenmail --runtime greenmail=/path/to/jre \
  --bin alkemio-mailslurper=/path/to/alkemio-mailslurper --runtime alkemio-mailslurper=/path/to/musl
```

The same command with `--dry-run` prints the 264 coordinates in plan order
and launches nothing
(`v4::collect_v4_dry_run_prints_all_264_coordinates_with_their_owners`).

*Dated note, 2026-12-07 (#487):* this step ran on 2026-12-06 from the freeze
commit, as run `collect-v4-20261206T173114Z-2242409`: 264 chunks, all
sealed, admitted twice. It is published as raw measurement in
[`v4-2026-12-06.md`](v4-2026-12-06.md), and the README headline is still the operator's
ruling (0132 §13).

## Protocol v3's full collection and the artifact bound (#437, 2026-12-06)

Issue #437 (part of #349) records one failed collection and changes how
large a whole-run collection's artifacts may be. It collects nothing, and
nothing in it is a comparison result.

**The failed run, as a dated fact.** On 2026-12-06 the dispatcher ran
`scripts/compare-mail.sh collect` with protocol v3 and lock v4 from
`history/` and `--documents docs/evals`. The run's
[receipt](../../specs/artifact-bound/failed-run-2026-12-06/RECEIPT.md)
records it:

| Fact | Value |
|---|---|
| Run id | `collect-20261206T001512Z-3911849` |
| Candidate | `dd8092fe4b5a691fc485401a8e1ca3bbc5bd554a`, `candidate_dirty` false |
| Protocol | `fair-mail-comparison-v3`, sha256 `229babaac849ae832ecb1a9f8ec742c970d0f36edc9d26d4ff9bb9c3c0d7224e` |
| Source lock | sha256 `ed201599dd57441cbcf0c7e66e7c82a56dd217ef683b7bf4e72ae7ce9d3a04b1` |
| Elapsed | about 11 h 17 min after the wrapper started |
| Launches and proved cleanups | 720 and 720 |
| `samples.jsonl` | 1,766,969 rows, 673,805,342 bytes (1,018,896 stated rows planned, 1,008,000 planned sends, 748,073 visible rows written) |
| Exit | 2: the seal refused `samples.jsonl` as larger than the 512 MiB artifact bound the driver then had; no index was written |
| Disposition | incomplete and unpublished: never resumed, sealed by another build, admitted or published (0091 §6) |

Its files stay on the dispatcher host as evidence of the failure only. The
rows and bytes in the table are facts about the failure. No comparison
figure is taken or quoted from the run.
*Dated note, 2026-12-07 (#491):* protocol v3 was collected again on 2026-12-07,
from main `7cb9fdd9` with the bound below, as a new run that reuses nothing
from this one; it was sealed, admitted twice and is published in
[`v3-2026-12-07.md`](v3-2026-12-07.md).

**What changed.** The driver's `MAX_ARTIFACT_BYTES`
(`benches/mail_compare/records.rs`) was 512 MiB. It is now one fixed
constant of 1,536 MiB (1,610,612,736 bytes), sized for conforming runs
only. A conforming run is one in which every visible row is a mail the run
sent: each visible entry writes at most as many rows as its launch's
planned sends. The size of a conforming run is its planned rows plus one
visible row per planned send, times 768 bytes a row. The largest whole-run
plan the committed protocols give is v3's: (1,018,896 + 1,008,000) × 768 =
1,556,656,128 bytes, rounded up to the next 128 MiB with 53,956,608 bytes
of headroom. Protocol v2 (382,086 stated rows and 378,000 sends) and every
smoke fixture are smaller
(`artifact_bound::every_other_committed_whole_run_plan_is_smaller_than_v3s`).
The 768 bytes a row come from the producers' fields, not from the failed
run's longest row (426 bytes, with a null `reason`): two 64-byte names,
the longest target, phase and outcome, full-width numbers, a 64-byte token
and a 64-byte reason from the driver's own vocabulary (a composed SMTP stage
and wire error included), with the JSON punctuation and the newline, come
to under 700 bytes
(`artifact_bound::rows_at_the_producers_widest_fields_fit_the_row_allowance`).
That test copies no producer's string (#441): each writer of a whole-run
row's reason or outcome selects it from its own constant list (the runner's
outcomes and reasons, `Cause`, `WireError`, a disposition's phases and
`unreached`, and `ToolError`'s fixed reasons and budgets), and the test takes
the widest reason and the widest outcome from those lists and from the
production functions that compose them (a connect failure, a send's
disposition, a wait's failed send), so a longer string added to a producer
turns it red against the 768-byte allowance.
The bound is the size of a conforming run, not a proof for every run. No
flag or environment variable changes it.

Sealing and admission read each artifact whole to hash it, and read
`samples.jsonl` whole again to validate its rows. At the bound that is
1.5 GiB for the raw bytes of one read alone, with the decoded rows and their
accounting on top; this is stated, not measured.

Two refusals come earlier for a whole-run collection (no `--chunk`):

- **Before anything launches.** `mail_compare run --mode collect` refuses a
  plan whose conforming size cannot fit the bound, after the existing-output
  refusal and before scratch is created, naming `samples.jsonl`, the
  estimate and the bound. Protocol v3's history bytes pass it. The order
  lives in one function, `prepare::output_and_scratch`
  (`benches/mail_compare/prepare.rs`), which the driver calls and the test
  crate includes by path; ordinary tests drive it with real paths in the
  test gate (#441): an enlarged v3 plan is refused by size with neither
  directory made, an existing output still refuses first and keeps its
  bytes, v3 itself reaches the scratch refusal, and a protocol 4 chunk
  whose plan is past the bound reaches its host preparation instead
  (`artifact_bound::the_shared_preparation_*`,
  `artifact_bound::a_chunk_is_never_held_to_the_whole_run_refusal_and_reaches_its_host_first`).
  The ignored proof `artifact_bound::the_driver_refuses_v3_collection_only_where_it_must_before_any_launch`
  drives the built driver with the v3 history pair and `--documents
  docs/evals` up to the existing-output refusal, then to the scratch
  refusal, and refuses an enlarged v3 plan by size, with scratch untouched
  and nothing launched.
- **Between launches.** After each launch's cleanup is proved, outside
  every measured window, the collect loop compares the length of
  `samples.jsonl` with the bound. A run already over it stops there with
  exit 2, incomplete and unsealed, every launched target's cleanup proved
  and the rows written left as they are
  (`artifact_bound::a_collection_over_the_bound_stops_after_the_crossing_launch_with_cleanup_proved`).
  The row writer and the measured operations are unchanged.

A run that is not conforming may still outgrow the bound. Issue #438, open,
asks how a target that lists mail the run did not send is to be measured;
until it is ruled, such a run is refused at the seal or between launches as
above, and nothing it wrote is cut, dropped, clipped or rewritten. No row,
token, listing or reason is bounded or changed by #437.
*Dated note, 2026-12-08 (#501):* the operator has ruled #438, option 1,
"Leave it: such a run fails at sealing, as now." Such a run is refused as
above; the driver is unchanged. The comment on `MAX_ARTIFACT_BYTES` in
`benches/mail_compare/records.rs` still says "issue #438, open"; it was
written before the ruling and is left as it is, because the bench source is
outside the change that recorded the ruling.

Protocol v4's chunks are prepared, measured and sealed one by one as
before, and neither earlier refusal reaches a chunk. Two things are shared
with the chunk path: the bound's value, and the wording of the size refusal
at the seal and at admission, which now names the artifact's length and the
bound (`<name>: N bytes, larger than the artifact bound of M bytes`; it was
`<name>: larger than the artifact bound`). The condition is the same, and a
larger bound refuses nothing that sealed before. Story E's collection of protocol v4 (`collect-v4`, its 264 chunks)
is still the one step left in its ledger above; this record is not it.
*Dated note, 2026-12-07 (#487):* that collection has since run, been
admitted and been published, in [`v4-2026-12-06.md`](v4-2026-12-06.md).

```bash
# the driver proof, by exact name, with the driver from Cargo's artifact record
cargo bench --locked --no-run --bench mail_compare --message-format=json
MAIL_COMPARE_BIN=/path/to/target/release/deps/mail_compare-… \
  cargo test --locked --test mail_compare \
  artifact_bound::the_driver_refuses_v3_collection_only_where_it_must_before_any_launch \
  -- --ignored --exact --nocapture
```

No gate or CI job runs that proof; the gate-run tests above prove the
order, and this one the built executable. The dispatcher ran it on 2026-12-06 at
this change's head, against the driver built from it; the test passed and
the driver answered, in order (the output of one run, not reproducible
bytes):

```text
exit Some(2): mail_compare run: refused before launch: --output already exists; runs are never overwritten or resumed
exit Some(2): mail_compare run: refused before launch: --scratch must be a new directory: File exists (os error 17)
exit Some(2): mail_compare run: refused before launch: blocked prerequisite: samples.jsonl of this plan is estimated at 1777876992 bytes for a conforming run only (every visible row a mail the run sent), above the artifact bound of 1610612736 bytes; the run could never be sealed
exit Some(2): mail_compare run: refused before launch: --output already exists; runs are never overwritten or resumed
```

## What closes the remaining rows

1. Build provenance for each executable needs genuine build evidence (an
   attestation, a reproducible build or a published build record). Until
   then a measurement needs protocol v2's declared official-artifact claim
   scope, and it makes no built-from or equivalence claim. Protocol v3's
   MailHog `/api/v1/messages/{id}` read still lists its primary source as
   open; lock v5 captures the tagged `docs/APIv1.md` for v4.
2. A best-available wait needs route, producer, registration and gap
   evidence, plus real-binary observation, before `wait-best` can run.
   MailHog's EventSource body is not captured. The reviewed websocket
   sources show notification hubs only: Mailpit's `Broadcast` returns at
   once with no client registered and otherwise hands the message to the hub
   from a new goroutine, and each client's 256-slot queue drops a client
   that falls behind; MailHog's hub blocks its caller until its loop takes a
   broadcast and unregisters a connection whose queue is full. A dropped
   notification is a lost notification, not lost stored mail, and no replay
   after a gap is shown. Source review does not establish equivalence or a
   lossless wait. A runtime that enforces the 2 CPU / 2 GiB budget would
   replace the declared `unenforced_local` profile.
3. The comparison target, envelope and same-suite
   controls (T8–T9) and evidence admission (T10) are built in the eval
   owners. #148 receives its cross-checkout shared-admission receipt
   (#201's CI gating landed with #300). The final MCP contracts, batch handling included, land (the
   #151 baseline landed on 2026-11-01).
4. Genuine, separately authorized runs are admitted with their actual cost
   records. Losses and unsupported cells are published beside the wins, and
   README numbers cite their run, task, model, configuration and denominator.

## Cost

No paid comparison trial was run and none is authorized. Cost accounting is
*unavailable*, which is not the same as zero. The #151 baseline's paid trials
were a separate run, approved by the operator on 2026-11-01; they record no
token or cost field ([`baseline-2026-11-01.md`](baseline-2026-11-01.md)).
