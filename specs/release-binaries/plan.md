# Implementation plan — release binaries

Spec: [spec.md](spec.md) · Decision: [0159](../../docs/decisions/0159-release-binaries.md)
(proposed) · Tasks: [tasks.md](tasks.md)

This plan carries the first design's rulings (kept, because history keeps
the spec the code was first built to) **and** the review-revision rulings
that close the first review of `a6095abe` (issue #522). The revision is a
correction, not a redesign: two small production edits, one YAML deletion,
and the missing proofs and doc/record alignment. Every revision change
names the finding it answers; the
[tasks](tasks.md#review-disposition-a6095abe) give all fifteen findings a
disposition.

## Technical context

- **Language/surface:** one Python 3 stdlib script (`scripts/release-binaries.py`,
  3.9+ — no `PyYAML`, no `tomllib`), two tag-only jobs in
  `.github/workflows/ci.yml`, extensions to two existing Rust test suites,
  doc edits, one proposed decision record. **Zero `src/` diff.**
- **Build:** Linux legs reuse the digest-pinned `Dockerfile`
  (`rust:1-alpine@sha256:0cce0a5e…`, `apk add musl-dev`,
  `cargo build --release --locked`, `strip`), extracting `/swarmail` with
  `docker build` → `docker create` → `docker cp` (the pattern
  `docker-smoke` already uses). macOS legs use
  `dtolnay/rust-toolchain@686976e1…` `stable` (already in `ci.yml`) with
  `cargo build --release --locked --target <target>`. No new toolchain.
- **Runners (native, stated):** `ubuntu-latest` (x86_64 musl),
  `ubuntu-24.04-arm` (arm64 musl), `macos-latest` (arm64 darwin),
  `macos-15-intel` (x86_64 darwin). The Intel label is unverified offline;
  see Risks and 0159 for the named Rosetta fallback.
- **Publication:** preinstalled `gh api` (list/create/upload/read-back),
  no new action. Actions reused at their existing commit pins:
  `actions/checkout@fbc6f399…`, `actions/upload-artifact@ea165f8d…`,
  `actions/download-artifact@d3f86a10…`, `dtolnay/rust-toolchain@686976e1…`.
- **Guard:** `scripts/publish-guard.sh` (a digest-pinned dispatch shim to
  `.brokkr/recipes/self/scripts/publish-guard.sh`) is called **unmodified**
  in `bare require-present` mode, exactly as `chart-publish` does.
- **Revision footprint:** zero new committed files, zero new Python
  imports (`signal` is already imported), zero new dependencies, zero
  `src/` / `.brokkr/` / `Cargo.*` / `deny.toml` / `Dockerfile` /
  `pages.yml` / `publish-guard*.sh` changes, zero coverage-denominator
  change. Every edit lands inside files already modified in
  `f1b4cba8..a6095abe`: `scripts/release-binaries.py`,
  `.github/workflows/ci.yml`, `tests/delivery_constitution.rs`,
  `tests/store_contract_docs.rs`, `docs/guide/publishing.md`,
  `docs/house-rules.md`, `docs/decisions/0159-release-binaries.md`,
  `docs/decisions/README.md`, and these three spec files.

## Constitution check

| Rule | Status |
|---|---|
| Frozen 0001–0003, 0005 | untouched (no `src/` diff); the smoke observes 0001 over the wire (one GET after `250`); readiness polling stays in front of the mail exchange, which is never retried as a whole |
| 0019 §1 (env-only values, no spliced `${{`) | enforced by the Rust validator + mutants |
| 0019 Refused list ("a `concurrency:` group serializing releases") | **honored by the revision**: the attach job's `concurrency:` group is deleted; the validator refuses one on the job and at workflow level; 0159 cites the refusal and does not reopen it |
| 0029 §4 (machine-parseable startup line) | smoke parses the `smtp=`/`pop3=`/`http=` tracing fields, as `tests/binary.rs` does |
| 0045 §8 (code under a proposal) | compatible work; 0159 stays proposed; no accepted ruling contradicted. **Merge condition (corrected to agree with 0159 and the index): the delivery PR merges only after the operator accepts 0159** — the record's own hold, not "holds nothing" |
| 0050 §1 (pinned gate scripts) | `publish-guard*.sh`, `coverage-gate.sh`, `design-check.sh`, shims untouched |
| 0056 addendum (held paths) | operator approved `.github/workflows/ci.yml` (not `pages.yml`) + `scripts/` for this feature; `.brokkr/`, `Cargo.*`, `deny.toml`, `Dockerfile`, toolchain untouched |
| Coverage 100/100/100 exact | denominator unchanged (no production Rust added); new tests live in `tests/` |
| Dependencies | none added; `deny.toml` untouched |
| Regression-test placement (0020) | wire-shaped proof in `tests/*.rs`; no crate-private seam needed; no new `src/` harness |

## Project structure (files touched)

```
scripts/release-binaries.py            NEW  one stdlib script, 5 subcommands (revision: GitHub.__init__, create_draft, FAKE_GH, FAKE_SERVER, selftest arms, refusal text)
.github/workflows/ci.yml               EDIT +release-binaries-build, +release-binaries-attach, +quality selftest step (revision: delete attach concurrency:)
tests/delivery_constitution.rs         EDIT CI validator + mutants + offline selftest execution (revision: ATTACH_KEYS 6->5, workflow-level concurrency check, mutants)
tests/store_contract_docs.rs           EDIT doc-claim pins (revision: publishing.md commands, per-system block pins, shared phrase list + full drop-red loop, honest comments)
README.md                              EDIT quickstart: download/verify/run
docs/guide/quickstart.md               EDIT binary path
docs/guide/publishing.md               EDIT third channel, recovery, brief-incomplete window (revision: Linux/macOS command blocks, red-job-with-SHA256SUMS contract, overlap limit + check-before-deleting recovery)
docs/guide/testing.md                  EDIT CI table names both new jobs (forced by existing test)
docs/index.html                        EDIT "both publish jobs" → three-channel truth
docs/house-rules.md                    EDIT line 123 "both publish jobs" → "the publish jobs" (revision: line 125 "(proposed 0051)" → "(accepted 0051)", that one word only)
docs/decisions/0159-release-binaries.md NEW proposed (revision: §5 concurrency removed + last-upload semantics corrected, §8 recovery + overlap limit, prerelease ruling, 0019 citation)
docs/decisions/README.md               EDIT resolving 0159 index row (revision: merge condition agrees with 0159)
specs/release-binaries/{spec,plan,tasks}.md  THIS design + revision
```

**Not touched:** `src/`, `.brokkr/`, `Cargo.toml`, `Cargo.lock`,
`evals/Cargo.lock`, `deny.toml`, `Dockerfile`, toolchain config,
`.github/workflows/pages.yml`, `scripts/publish-guard*.sh`,
`.brokkr/recipes/self/scripts/*`.
## Research — position rulings (adopt / reject / reconcile)

The panel wrote `simplicity.md` and `robustness.md`. The common shape is
**adopted**: one stdlib script, two tag-only jobs, the Dockerfile musl
builder, `gh` and no new action, header parsing instead of `ldd`, listing
releases instead of `/releases/tags/{tag}`, `SHA256SUMS` last, no
`src/`/`.brokkr/`/`Cargo.*` diff, tests in the two existing suites. The
seven robustness challenges are ruled on below; where the positions
genuinely conflict, the ruling and the losing side's cost are stated.

- **R1 — corruption check: ADOPT robustness, REJECT simplicity's "valid
  gzip+tar".** Robustness reproduced that `tarfile` layout + full member
  reads accept a flipped payload bit, a damaged CRC trailer and a cut
  tail. The verifier decompresses gzip **to EOF** (CRC + ISIZE) with the
  `gzip` module, then parses tar from those bytes. Tests flip a bit
  *inside the payload* and separately cut the trailer. **Reconcile the
  determinism claim:** simplicity claimed deterministic archives from
  `mtime=0` members; robustness correctly noted `w:gz` stamps the gzip
  header with the current time. Rather than drop the claim, make it true:
  write the gzip container with `mtime=0` (`gzip.GzipFile`) over
  normalized members, and prove byte-identical repackaging in selftest
  (AC3). *Losing side's cost:* simplicity's check would hash damaged
  bytes into `SHA256SUMS` and every user's `sha256sum -c` would confirm
  them.
- **R2 — guard reuse + `needs docker`: ADOPT robustness, REJECT simplicity
  §3 (a second semver grammar, decoupled from `docker`).** The task asks
  to reuse the existing checks if it does not weaken the guard. The
  pinned proof's workflow checker constrains only `docker-build`,
  `docker`, `chart-publish` and who builds/tags images — another
  `require-present` call site is allowed (verified by reading
  `publish-guard-test.sh`). `attach` needs `docker` and runs the guard
  unmodified, coupling binaries to the published image of the same
  version. The script holds **no semver grammar** (`check-tag` is string
  equality); the guard supplies the semver/ref/leading-zero/`+` refusals.
  The version step is copied **verbatim** from `docker`'s `ver` step and
  pinned byte-equal by the Rust validator so it cannot drift.
  **Correction to robustness:** the tag→commit endpoint is
  `repos/{repo}/commits/{tag}` (GitHub peels annotated tags), not
  `repos/{repo}/commits/tags/{tag}`. *Losing side's cost:* simplicity's
  decoupling lets a re-pointed tag attach binaries from a different
  commit than the image of the same version; a second grammar is a second
  thing to keep correct. *Cost accepted:* a GHCR outage delays binaries
  (re-run failed jobs), and `attach` carries `packages: read`.
- **R3 — receipts: ADOPT robustness.** YAML step order alone does not bind
  smoked bytes to attached bytes. `smoke` writes `<archive>.sha256` last;
  `attach` demands four archives + four receipts, recomputes, re-checks
  headers, refuses swapped targets. The glibc-candidate refusal is
  asserted only under `cfg!(target_env = "gnu")` (on a musl host the
  candidate *is* static); synthetic ELF/Mach-O fixtures carry the proof
  everywhere; the unsmoked candidate never produces a receipt. Stated
  limit: this guards mix-ups/wiring, not a compromised job.
- **R4 — admission: ADOPT robustness, REJECT simplicity's copied
  `!cancelled()` and clause-by-clause test.** Tag-only jobs have nothing
  legitimately skipped; `chart-publish` (the closer precedent) omits
  `!cancelled()`. A clause-presence test accepts `(ten clauses) ||
  always()`. The Rust validator compares the **whole normalized `if`**,
  reads `docker-build`'s needs live and requires `attach`'s to be a
  superset, refuses `continue-on-error`/`defaults`/`shell`/step-`if`,
  compares critical run bodies exactly (so `|| true` fails), allows
  `contents: write` on exactly one job, and forbids `${{` in any new-job
  run body. Each rule has a red mutant.
- **R5 — publication: ADOPT robustness.** Read-back before `SHA256SUMS`
  (size + digest, not just `name`/`state`), subprocess timeouts, re-list
  after draft creation and before `SHA256SUMS`, 7-day retention (1 day strands a Friday failure), draft body from
  `docs/releases/v<version>.md`, and the documented recovery procedure.
  Immutable-releases behavior noted as unverified/fail-closed in 0159.
  **Superseded in part by the review revision:** the first design's
  ref-keyed `concurrency:` group is removed — accepted 0019 refused "a
  `concurrency:` group serializing releases" by name. See revision ruling
  RV6 below; the read-back/re-list/retention/recovery rulings stand.
- **R6 — Intel macOS: ADOPT robustness's native-first, with a ruling.**
  The task prefers native and allows Rosetta only when no x86_64 runner
  is available; simplicity chose Rosetta without establishing
  unavailability. **Ruling: commit to native `macos-15-intel`.** Do **not**
  ship a `--rosetta` flag now (robustness's own unused-surface principle;
  it cannot be exercised in PR CI on either OS). 0159 records the label as
  unproved until a tag run and names the Rosetta cross-build fallback as a
  follow-up revision. `smoke` requires host arch == target arch on every
  leg; macOS legs walk dylib load commands (allowlist `/usr/lib/`,
  `/System/Library/`); no `rust-cache` on macOS build legs (published
  bytes come from a clean build). *Losing side's cost:* if the label is
  wrong, that leg starves and the tag run attaches nothing (image/chart
  unaffected) until a revision — fail-closed, not a wrong-arch binary.
- **R7 — smoke environment: ADOPT robustness, all of it.** Minimal child
  env (no inherited `SWARMAIL_*`, no `GH_TOKEN`, no proxy), temp cwd (an
  instrumented coverage binary writes its profile there, not the
  checkout), `http.client` for loopback (no `http_proxy`), `os.read` on
  raw fds + drain both pipes (a selector over a buffered pipe can miss a
  line), **one** GET after `250` (polling the mail would hide a 0001
  regression), SIGTERM after SMTP close with a deadline beyond the 10 s
  drain, kill-in-`finally` is cleanup never a pass.

**Chief reconciliations beyond the seven:**

- Fold simplicity's separate `checksums` subcommand into `attach`/`smoke`
  (five subcommands, one verifier) — less surface, same proof.
- **macOS verify command corrected:** simplicity claimed
  `shasum -a 256 -c --ignore-missing`; macOS `shasum` has no
  `--ignore-missing`. Documented macOS form is
  `grep "  <archive>$" SHA256SUMS | shasum -a 256 -c -`; Linux is
  `sha256sum -c --ignore-missing SHA256SUMS`. selftest proves the
  host-OS form.
- REST readback mirrors `docker-smoke.sh`'s client exactly:
  `/api/v1/inboxes/smoke/messages?limit=250`, subjects from `emails[]`.
- Startup parsing uses the tracing fields (0029 §4), matching
  `tests/binary.rs::parse_addrs`, not the prose body.
- Docs: also correct `docs/house-rules.md:123` and `docs/index.html:457`
  ("both publish jobs"); `docs/guide/testing.md`'s CI table must name both
  new jobs (forced by `the_readme_names_every_ci_job_and_every_root_suite`).
  Where an existing pin encodes the two-publisher world, update the pin
  to the three-channel truth in the same change — never weaken a sound
  criterion. Refuse **both** 404 URL forms
  (`releases/download/v0.6.0/swarmail-` and
  `releases/latest/download/swarmail-`).
- The 0159 record **and its resolving index row** are committed with this
  design so the decision-inventory tests stay green; the record is
  `proposed`, nothing accepted.


## Research — review-revision rulings (first review of `a6095abe`)

The revision panel wrote a new `simplicity.md` and `robustness.md` against
the fifteen findings of `.brokkr/state/review-a6095abe/review.json`.
**Simplicity's frame is adopted**: two small production edits
(`GitHub.__init__`, `create_draft`), one YAML deletion (`concurrency:`),
everything else missing proof in the existing suites and doc/record
alignment; zero new committed files, imports, dependencies or `src/`
diff. Robustness accepts that scope and corrects seven of simplicity's
proofs. Those corrections are ruled on below (RV1–RV7); where the
positions genuinely conflict the ruling and the losing side's cost are
stated. Each ruling names the finding it answers; the
[tasks](tasks.md) map all fifteen.

- **RV1 — the "zero gh calls" proof is empty: ADOPT robustness, REJECT
  simplicity's constructor-only assertion.** Answers
  `release-binaries.repo-dot-segment-traversal` (low, **security**).
  Verified by reading: `GitHub.__init__` never calls `gh` (fixed or not),
  and `FAKE_GH` exits at `gh: Not Found` *before* it appends to `calls`,
  so an endpoint outside `repos/o/r` is never recorded — simplicity's
  `assert not self.calls(gh)` is vacuous twice over. **Ruling:** keep
  simplicity's production predicate (refuse a segment that is only dots:
  `any(not part.strip(".") for part in repo.split("/"))` beside the
  existing regex — accepts `o.1/r.2`, `o/.github`, refuses `.`, `..`,
  `...`). Make the proof non-vacuous: `FAKE_GH` records **every**
  invocation before it dispatches (a raw record line written before the
  endpoint dispatch; the existing per-kind `calls` file and its `nth`
  fault semantics stay byte-for-byte, so an unknown endpoint is recorded
  without shifting known-kind counts). Drive the four refusals through
  the command line (`case_command_line`'s `run`, stand-in first on
  `PATH`): `attach --dir <smoked> --repo <bad>` for `../r`, `o/..`,
  `./.`, `../..` — assert exit 1, "not an owner/name", and an **empty raw
  record**. One positive control: a direct unknown-endpoint `gh` call
  *is* recorded (so "empty" is detectable). Dotted names pass through the
  constructor. *Losing side's cost:* simplicity's constructor-only proof
  would stay green if a regression let `attach` call `gh` with a
  traversing endpoint — the security claim "zero calls" would be empty.
- **RV2 — two proofs hang instead of going red: ADOPT robustness.**
  Answers `smoke-readiness-poll-unproved` (low) and
  `smoke-env-detector-is-denylist` (info). Verified by reading:
  `release_binaries()` in `tests/delivery_constitution.rs` is a bare
  `.output()` with no timeout, and the poll catches `OSError` — so the
  no-deadline mutant loops forever and a regressed env detector simply
  serves. **Ruling:** wrap the two readiness refusal arms in
  `signal.setitimer(signal.ITIMER_REAL, …)` with a SIGALRM handler that
  raises `AssertionError("the deadline did not hold")` (never
  `TimeoutError`, an `OSError` the poll would catch and retry), cleared
  in `finally`; the alarm sits well above the deadline. Give the direct
  env-probe stand-in run a `timeout=` and treat expiry as a failure. A
  mutant is red only when the case reports **FAIL**, never a hang.
  *Losing side's cost:* simplicity's "hang past timeout → red" has no
  timeout to reach; the mutant hangs the suite instead of failing it.
- **RV3 — `start_deadline=2` flakes: ADOPT robustness's correction,
  REJECT simplicity's 2 s.** Answers `smoke-readiness-poll-unproved`.
  Robustness measured 30 stand-in starts at host load ~130: median
  0.05 s, **max 2.06 s** — simplicity's 2 s would refuse with "no startup
  line" (the wrong needle) and fail a correct tree, in the required
  `quality` job, both `test` jobs and the verify seat. **Ruling:**
  `start_deadline=10` for both refusal arms, driven through `live_smoke`
  (option A — full wiring on both arms, one code path, no new test
  machinery); the RV2 alarm at ~40 s. Keep the `slow` stand-in (503, then
  451, then ready) on the default deadline. **Cost accepted:** ~20 s more
  selftest. Robustness's option B (call `connect_when_ready` directly
  with a 1 s readiness deadline after `ports()` had the normal 60 s, one
  arm through `live_smoke` for wiring) is the documented fallback if
  runtime becomes a concern; A is chosen for wiring fidelity. Assert no
  elapsed times. *Losing side's cost:* simplicity's 2 s flakes under load
  and fails a correct tree.
- **RV4 — "answers on that upload" are not proved, only listings: ADOPT
  robustness.** Answers `sums-upload-checks-unproved` (low) and
  `sums-upload-failure-can-leave-name` (info). Verified by reading:
  `FAKE_GH`'s `short`/`starter`/`digest` faults mutate
  `owner["assets"][-1]` (the stored copy), leaving the printed `upload()`
  answer clean — so they prove only the final `read_back`, and deleting
  `same_asset` from `GitHub.upload` stays green under simplicity's arms.
  The task asks for short, unfinished, wrong-digest and unreadable
  **answers on that upload** *and* the read-back: two checks. **Ruling:**
  add answer-corrupting faults (`answer-short`, `answer-starter`,
  `answer-digest`) at `nth=5` beside the listing ones; add an unreadable
  read-back (`assets` `exit` and `truncated`, `nth=2` — the common real
  case, a 502 after everything was stored); keep simplicity's
  `truncated`/`exit` on upload 5 and the listing `short`/`starter`/
  `digest`/`vanish`. For every arm after upload 5 assert `SHA256SUMS`
  **is** in the stand-in's stored assets — the state the new docs
  describe. Verified exception: `exit` on upload 5 stores nothing,
  because `FAKE_GH` writes `state.json` *after* the fault section and
  `sys.exit` skips it (robustness's parenthetical is correct). Two
  mutants must go red: no final `read_back`, and no `same_asset` in
  `upload`. *Losing side's cost:* simplicity's listing-only arms leave
  the upload's own answer check unproved — deleting it stays green.
- **RV5 — the doc pin cannot tell Linux from macOS: ADOPT robustness,
  reconcile with simplicity's uniformity.** Answers
  `publishing-md-no-verify-steps` (low) and `doc-test-comments-overclaim`
  (info). Verified by reading: `release_binary_doc_problems` asks whether
  the page contains `&& tar -xzf "$archive"` and
  `"${archive%.tar.gz}/swarmail" serve` *at all* — each stands once per
  system, so a macOS block cut after `shasum` passes, and simplicity's
  `replace`-all drop loop removes both copies at once and cannot see it.
  **Ruling:** pin each system's block as one whitespace-folded phrase on
  the two guides (`quickstart.md`, `publishing.md`):
  `sha256sum -c --ignore-missing SHA256SUMS && tar -xzf "$archive"
  "${archive%.tar.gz}/swarmail" serve` and `grep "  $archive$" SHA256SUMS
  | shasum -a 256 -c - && tar -xzf "$archive"
  "${archive%.tar.gz}/swarmail" serve`. `README.md` prints the Linux block
  but gives macOS only the `shasum` line in prose, and `index.html` puts
  prompt markup between the lines, so those two pages keep today's loose
  command pins. Remove simplicity's `publishing.md` exemption (uniform
  `everywhere` + `own` on all four pages); add `publishing.md` to the raw
  two-space `grep "  $archive$" SHA256SUMS` check. Share one
  `release_binary_required_phrases(path)` list between the checker and
  the drop-red loop, and loop over **every** phrase. The comment claims
  only that the checker reads the shared list — not that the list is
  complete (robustness's caveat). Correct line 1753's comment to "the
  checksum, unpack and run commands each page prints; the selftest
  executes the two checksum lines." *Losing side's cost:* simplicity's
  loose-only pins let a truncated macOS block pass undetected.
- **RV6 — `concurrency:` absence pinned in one place only: ADOPT
  robustness, reconcile with simplicity's job-key removal.** Answers
  `0159-silent-on-0019-refused-concurrency` (low). Verified by reading:
  exact job keys refuse a group on the attach job (and `BUILD_KEYS` on
  the build job), but a **workflow-level** `concurrency:` passes — the
  validator checks the top level only for `defaults:`. That is the
  broadest form of what accepted 0019 refused. **Ruling:** do both —
  remove `concurrency` from `ATTACH_KEYS` (`[(&str,&str);6]` →
  `[(&str,&str);5]`, so any job-level group is refused by exact key
  equality) **and** add one line beside the `defaults:` check,
  `!ci.contains("\nconcurrency:")`, with a mutant. Replace the old
  `cancel-in-progress: false → true` mutant with one that **inserts** a
  `concurrency:` block into the attach job (expects "job keys"); add a
  workflow-level insertion mutant (expects the new top-level refusal).
  Total mutant count stays > 90. Do not extend the check to other jobs'
  internals — that is 0019's subject. Correct 0159 §5 (drop the group,
  cite 0019's Refused item, note the read-back is a new-channel check not
  a reopening of 0019's refused post-push digest verification), the spec,
  this plan and `publishing.md`. *Losing side's cost:* simplicity's
  job-key-only pin lets a workflow-level group — serializing or
  cancelling whole release runs — pass.
- **RV7 — the prerelease answer check has no red arm: ADOPT robustness.**
  Answers `prerelease-draft-not-flagged` (info). Simplicity adds a check
  that GitHub answered with the same `prerelease`, but no stand-in fault
  breaks it, so deleting it stays green. **Ruling:** keep the check (a
  prerelease published as Latest is exactly the finding) and add a
  `create` fault that flips the field in the answer; expect a refusal
  with **zero uploads**. `create_draft(tag, commit, body, prerelease)`
  sends `"prerelease": prerelease` and validates it beside `tag_name` and
  `draft`; the call site passes `"-" in version` (no second semver
  grammar — the guard already refused `+`). `FAKE_GH` echoes
  `"prerelease": body["prerelease"]` in the create answer and matches the
  commit endpoint against the state's tag so a `v9.8.7-rc.1` fixture
  passes; a small `make_fixture(version)` helper is reused by the plain
  and prerelease arms. Both cases proved (`prerelease: false` for
  `v9.8.7`, `true` for `v9.8.7-rc.1`). State in 0159 that an **existing**
  release keeps the flag its author gave it (never patched). *Losing
  side's cost:* simplicity's unproved check is dead — deleting it stays
  green.

**Overlapping attach runs without the group (robustness's correction
adopted; simplicity's "aborts both runs" rejected as not always true).**
Answers `0159-silent-on-0019-refused-concurrency`. Verified by reading:
(a) before attach, a second run must pass its own `docker` job whose
guard refuses a published version, so two runs reach attach together only
if both image jobs probed before either pushed; (b) on one existing
release, uploads are **sorted**, so both runs start with the same first
name and GitHub's duplicate-name refusal stops the loser at its first
upload having stored nothing — the sorted first name acts as the lock
(state that sorted order is load-bearing); (c) on two new drafts,
simplicity's claim that `only_release` aborts *both* runs is wrong — if B
creates its draft after A's last re-list, A finishes green and complete
while B refuses and leaves an **empty** draft. Three outcomes, all still
drafts: both see the rival (two partial drafts, no `SHA256SUMS`); A
finished first (A complete/green, B empty/red); the list hid the rival
throughout (two complete drafts). **The real unsafe outcome is the
recovery text:** the losing run's log says "delete the partial files … by
hand", and on an existing release those files are the *winner's*, perhaps
already public. **Ruling:** add one clause to the refusal error itself —
first check that no other run for this tag is running or green, because
the files may be that run's — and assert the clause in the selftest. No
file tracking, no lock. Record the known limit (nothing serializes the
runs; cleanup during a sibling's upload can break a good release) and its
recovery (wait until no run for the tag is active, remove the files,
re-run the failed job of one run) in 0159 §5/§8/Costs, the spec, this plan
and `publishing.md`.

**What a job that is not green means (robustness, adopted).** Answers
`sums-upload-failure-can-leave-name`. Write "until the attach job is
**green**", not only "if it is red": the job has `timeout-minutes: 15`,
and a cancelled or timed-out job is not red and prints none of the
script's text. 0159 §5's "Any failure aborts before `SHA256SUMS`" is
**false for the last upload and its read-back** — correct that sentence,
§8, the matching spec/plan lines and the comment in `attach`, not just by
adding a note. The rule stays one-way (no `SHA256SUMS` means incomplete;
its presence does not mean complete). Accepted cost: if only the final
read-back fails, all five files may be good yet a re-run refuses taken
names, so the operator removes good files — the price of never
overwriting; a bad `SHA256SUMS` fails closed for a reader and the archives
were read back before it.

**Agreed with simplicity, no conflict (adopted as stated).** Fix 7
(`0159-merge-condition-contradicts-index`, low): correct
`docs/decisions/README.md`'s 0159 row from "holds nothing: compatible work
under 0045 §8" to "the delivery PR merges only after the operator accepts
0159", matching 0159's Proof section, and the plan's Constitution row
(done above). Fix 8 (`ac13-names-absent-scope-test`,
`ac13-scope-proof-shipped-as-branch-diff`, `ac13-scope-assertion-absent`,
info ×3): AC13 in spec/plan/tasks names the per-change branch diff, the
committed stdlib/no-grammar invariant and the coverage gate, and says why
no committed Rust scope assertion exists (shallow CI checkout, no base;
false-red on the next legitimate `src/` change). The criterion (zero
forbidden paths) is sound and met — only the named proof mechanism was
wrong; this is a correction, not a weakening. Fix 9
(`doc-test-comments-overclaim`, info): loop over every phrase with RV5's
caveat; correct line 1753. Fix 10 (`smoke-env-detector-is-denylist`,
info): the prefix check for any `SWARMAIL_*` beyond the three listeners,
the parent-env probe and the direct run with a timeout (RV2). Fix 11
(`house-rules-0051-still-proposed`, info): that one word at
`docs/house-rules.md:125`, other places left alone. Fix 12
(`rosetta-fallback-named-not-shipped`, info): no change; stays a
documented follow-up. One disposition row for each of the fifteen
findings. The cuts both positions agree on are kept: no GitHub name
grammar, no fake clock, no rollback/delete, no `PATCH` of existing
releases, no lock file, no committed Rust scope test, no `--rosetta` code.

### Finding → edit map (which finding each change answers)

| Finding (severity) | Edit | Task |
|---|---|---|
| `release-binaries.repo-dot-segment-traversal` (low, security) | `GitHub.__init__` dot-only predicate; `FAKE_GH` raw record; command-line refusals + positive control + dotted passes | T14 |
| `smoke-readiness-poll-unproved` (low) | `FAKE_SERVER` healthz503/noop451/slow + counters; `case_live_smoke` arms, `start_deadline=10`, SIGALRM | T15 |
| `sums-upload-checks-unproved` (low) | `FAKE_GH` answer-* + listing + unreadable-read-back faults; stored-asset assertions; two mutants | T16 |
| `sums-upload-failure-can-leave-name` (info) | refusal text (green-not-red, sibling clause); `publishing.md`/0159 §5/§8/spec/plan red-job contract + pin | T16 |
| `prerelease-draft-not-flagged` (info) | `create_draft` prerelease + `"-" in version`; `FAKE_GH` echo + create-flip fault + tag-matched commit; `make_fixture` | T17 |
| `publishing-md-no-verify-steps` (low) | `publishing.md` Linux/macOS blocks; drop exemption; per-system block pins; raw two-space + publishing | T18 |
| `doc-test-comments-overclaim` (info) | shared phrase list + full drop-red loop; honest comments (1753, 1820) | T18 |
| `0159-silent-on-0019-refused-concurrency` (low) | delete `ci.yml` concurrency; `ATTACH_KEYS` 6→5 + workflow-level check + mutants; 0159/spec/plan/publishing corrections; protections + limit + recovery | T19 |
| `0159-merge-condition-contradicts-index` (low) | `docs/decisions/README.md` row + plan Constitution row | T20 |
| `ac13-names-absent-scope-test` / `ac13-scope-proof-shipped-as-branch-diff` / `ac13-scope-assertion-absent` (info ×3) | AC13 text in spec/plan/tasks | T21 |
| `smoke-env-detector-is-denylist` (info) | `FAKE_SERVER` prefix check; parent-env probe + direct run with timeout | T22 |
| `house-rules-0051-still-proposed` (info) | `docs/house-rules.md:125` one word | T23 |
| `rosetta-fallback-named-not-shipped` (info) | no change; disposition recorded | T24 |

## Data model

- **Archive:** `swarmail-<version>-<target>.tar.gz`, one top dir
  `swarmail-<version>-<target>/`, five regular files
  (`swarmail` 0755; `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`,
  `README.md` 0644). Normalized `TarInfo` (`uid=gid=0`, `uname=gname=""`,
  `mtime=0`), deterministic order, gzip container `mtime=0`.
- **Receipt:** `<archive>.sha256`, the 64-hex SHA-256 of the archive
  bytes, written only after every smoke check passes.
- **SHA256SUMS:** four lines `<64-hex>  <filename>\n` (two spaces), sorted
  filename order, built from verified digests; never covers itself.
- **Constants (single source):** `TARGETS` (the four), `DOC_FILES`
  (the four docs), archive name template.
- **Draft payload (revision):** `create_draft` sends `tag_name`,
  `target_commitish`, `name`, `body`, `draft: true` and
  `prerelease: ("-" in version)`; the answer's `prerelease` is validated
  beside `tag_name` and `draft`. An existing release is never patched.

## Contracts

### Script subcommands

| Command | Contract |
|---|---|
| `check-tag` | string-equality of `GITHUB_REF`/`GITHUB_REF_NAME` against `refs/tags/v<Cargo version>` / `v<Cargo version>`; no semver grammar; refuses branch refs, wrong version, missing `v` |
| `package --binary --target --out-dir [--repo-root]` | validate target/binary/docs; emit the normalized archive |
| `smoke --archive --target [--repo-root]` | unpack+verify (gzip EOF, layout, headers, host arch), live runtime proof (deadline-polled readiness, one GET after 250), write receipt last |
| `attach --dir --repo [--repo-root]` | `--repo` refuses a dot-only owner/name segment (zero `gh` calls); check-tag; require 4 archives + 4 receipts; recompute + re-check; build SHA256SUMS; list/create/add (draft `prerelease` iff `-` in version); collision/unreadable/timeout refusal; read-back + re-list; archives sorted then SHA256SUMS last, its own answer checked and read back again; never delete or overwrite |
| `selftest [--binary] [--repo-root]` | every offline arm; with `--binary`, the live path against the real candidate |

The guard step (not the script) runs `publish-guard.sh … bare
require-present` before `attach`; `attach` itself does the tag→commit
binding and the `gh` publication.

### CI jobs

- `release-binaries-build`: `permissions: contents: read`,
  `timeout-minutes: 45`, `needs` = docker-build's nine, whole `if` =
  `github.event_name == 'push' && startsWith(github.ref,'refs/tags/v') &&
  needs.<each>.result == 'success'` (nine clauses, no `!cancelled()`),
  `strategy.fail-fast: true`, four matrix legs (runner per target).
  Steps: checkout; `check-tag`; build (Dockerfile extract on Linux,
  cargo on macOS, no rust-cache on macOS); `package`; `smoke`;
  upload-artifact `release-binary-<target>` (archive + receipt,
  `if-no-files-found: error`, `retention-days: 7`).
- `release-binaries-attach`: `runs-on: ubuntu-latest`,
  `timeout-minutes: 15`, `permissions: {contents: write, packages: read}`,
  **no `concurrency:` key** (accepted 0019; the validator refuses one on
  the job and at workflow level), `needs` = nine + docker +
  release-binaries-build, whole `if` with all eleven `success` clauses
  (no `!cancelled()`). Steps: checkout (`persist-credentials: false`);
  ver step (byte-identical to docker's); guard step
  (`publish-guard.sh "v$VERSION" feedback-loop-ai/swarmail bare
  require-present`, env `VERSION`/`DOCKER_RESULT`/`GH_TOKEN`/`GH_USER`);
  download-artifact `release-binary-*` (`merge-multiple: true`);
  `attach` via env (`GH_TOKEN`, `GITHUB_REPOSITORY`, dirs). No downloaded
  binary is executed. Overlapping runs are bounded by the image guard,
  the taken-name refusal (sorted first name acts as the lock), the
  one-release re-list and the read-back — not by a concurrency group;
  the residual limit and recovery are documented (spec, 0159,
  `publishing.md`).
- `quality`: one added step `python3 scripts/release-binaries.py selftest`.

### Refusal table (each has a selftest or mutant arm)

wrong tag / branch ref · missing archive (3 of 4) · fifth archive ·
corrupted gzip (payload bit-flip, trailer cut, tail truncation) · extra
file · missing NOTICE · symlink · `..` traversal · wrong top dir ·
dynamic ELF for musl · wrong-arch ELF/Mach-O · disallowed dylib path ·
missing receipt · receipt mismatch · swapped targets · two matching
releases · release appearing after draft creation · each of the five
asset names colliding · error object / empty / truncated JSON · non-zero
`gh` · hung `gh` (timeout) · tag naming another commit · upload failure
at 1 and at 3 · upload exits 0 but reads back short · dropped need /
dropped success clause / `|| always()` / `continue-on-error` / spliced
`${{` / unpinned action / `contents: write` outside attach.

**Revision additions (each a new selftest arm or mutant):** dot-only
`--repo` segment (`../r`, `o/..`, `./.`, `../..`) refused with an empty
raw invocation record, a dotted name passing, and a positive control
recorded · readiness `healthz` 503 / `NOOP` 451 / first-poll-fails-then-
passes (`slow`), with the four readiness mutants red as FAIL ·
`SHA256SUMS` upload-5 short / unfinished / wrong-digest **answer**
(`answer-short`/`answer-starter`/`answer-digest`) and unreadable answer
(`truncated`/`exit`), plus listing `short`/`starter`/`digest`/`vanish` and
unreadable read-back (`assets` `exit`/`truncated` nth 2), with the
no-final-`read_back` and no-`same_asset` mutants red · prerelease draft
flag both cases + a flipped/omitted-flag red arm · `concurrency:` on the
attach job and at workflow level refused · a macOS command block cut
after `shasum` refused · any inherited `SWARMAIL_*` beyond the listeners
refused (parent-env probe + direct run with timeout).

## Quickstart (offline proof, from a checkout, no network)

```bash
python3 scripts/release-binaries.py selftest                 # logic + refusals, stand-in gh
python3 scripts/release-binaries.py selftest --binary target/debug/swarmail   # + real candidate live
cargo test --workspace --locked                              # full selftest with the real candidate
bash scripts/publish-guard-test.sh                           # guard + workflow proof unchanged
bash scripts/coverage-gate.sh && bash scripts/coverage-gate.sh selftest
```

The revision's mutant checks are run by hand on a temporary copy and each
must end as a reported **FAIL**, never a hang: accept any `healthz`
status; accept any `NOOP` reply; no retry; no deadline; no final
`read_back`; no `same_asset` in `upload`; the old `--repo` regex; the old
environment denylist; `prerelease` omitted or not checked; `concurrency:`
on the job and at workflow level; the macOS block cut after `shasum`.
Then the whole gate inventory.

The live tag-run path (real runners, macOS builds, arm64 smoke, real
upload, GitHub's duplicate-name refusal and release-list lag) is **not**
reproducible offline; see Risks and 0159.

## Risks

| Risk | Mitigation |
|---|---|
| **`macos-15-intel` label unavailable** (unverified offline) | native-first per the task; fail-closed (leg starves, nothing attaches, image/chart unaffected); 0159 names the Rosetta cross-build fallback as a follow-up revision; no untested `--rosetta` code ships |
| **Corruption passes a layout-only check** (R1 reproduced) | gzip decompressed to EOF (CRC+ISIZE) before tar parse; payload-bit-flip and trailer-cut tests |
| **Binaries from a different commit than the image** (R2 counterexample) | `attach` needs `docker` + guard `require-present`; tag→commit binding to checkout HEAD; `target_commitish` on draft |
| **Smoked bytes ≠ attached bytes** (R3) | receipts demanded + recomputed + headers re-checked; swapped-target refusal |
| **Admission bypass** (`|| always()`, dropped clause) (R4) | whole-condition comparison + live needs-superset + exact run bodies + a red mutant per rule |
| **Partial upload looks complete** (R5; revised) | SHA256SUMS strictly last after read-back + re-list; any failure **before the last upload** aborts before it; the last upload's own answer and the read-back after it are each proved (RV4); a failure of them can leave SHA256SUMS with the job not green — the one-way rule, the green-not-red contract and the check-before-deleting recovery are documented; 7-day retention; **no concurrency group** (0019) |
| **Dot-only `--repo` segment escapes `repos/{owner}/{repo}`** (security finding) | `GitHub.__init__` refuses any dot-only segment; command-line refusals with an empty raw invocation record + positive control (RV1); dotted names still pass |
| **Overlapping attach runs without a group** (0019; revised) | image guard first; sorted first name acts as the lock (taken-name refusal); one-release re-list; read-back; the three draft outcomes and the unsafe-cleanup limit are stated with recovery; the refusal text warns to check no sibling run is running/green before deleting (RV6 + overlap ruling) |
| **A readiness/env mutant hangs instead of failing** (RV2/RV3) | SIGALRM (`AssertionError`, not `TimeoutError`) above a `start_deadline=10`; direct env-probe run with `timeout=`; a mutant is red only as a reported FAIL |
| **A truncated macOS command block passes the doc pin** (RV5) | per-system joined block phrases on the two guides; full drop-red loop over the shared list; honest comments |
| **A prerelease draft published as Latest** (RV7) | `prerelease: "-" in version` validated in the answer; a create-flip fault gives the check a red arm; existing releases keep their author's flag |
| **GHCR outage delays binaries** (R2 cost) | "Re-run failed jobs" documented; image/chart independent of binary legs |
| **Smoke false result** (R7: inherited env, proxy, buffered pipe, mail polling) | minimal env (any `SWARMAIL_*` beyond listeners refused), temp cwd, `http.client`, raw-fd reads, one GET after 250, SIGTERM discipline |
| **macOS dylib leaks from Homebrew** | dylib load-command allowlist `/usr/lib/`, `/System/Library/`; clean build (no rust-cache) |
| **Toolchain skew Linux vs macOS** | both builders already in `ci.yml`; Dockerfile digest-pinned; accepted (tags only, ~minutes) |
| **Docs promise a 404 file** | both URL forms refused; "binaries start with the next release"; link to Releases page |
| **Existing pins encode two publishers** | update pins to three-channel truth in the same change; never weaken a sound criterion |
| **Only a tag run proves runners/macOS/upload** | stated plainly in 0159, publishing.md and the delivery notes; offline proofs do not stand in for it |
