# Tasks — release binaries

Ordered. Each task names the test that proves it. "selftest" =
`python3 scripts/release-binaries.py selftest` (offline, from a checkout).
The decision record `docs/decisions/0159-release-binaries.md` and its
index row are already committed with the design (proposed; AC14).

- [x] **T1 — Script core: constants, version reader, `check-tag`,
  `package`, strict verifier.** Add `scripts/release-binaries.py`
  (stdlib only) with `TARGETS`/`DOC_FILES`, a `Cargo.toml` version reader
  (no `tomllib`), `check-tag` (string equality, no semver grammar),
  `package` (normalized members, gzip `mtime=0`), and the archive
  verifier (gzip to EOF with CRC+ISIZE, exact 1-dir/5-file layout, no
  symlinks/traversal, doc byte equality).
  *Proves:* selftest `check-tag` happy + refusals (wrong version, missing
  `v`, branch ref); package/layout arms; missing/extra-file, missing
  NOTICE, symlink, `..`, wrong-top-dir refusals; corruption arms (payload
  bit-flip, trailer cut, tail truncation); double-package byte equality
  (AC1, AC2, AC3, AC8).

- [x] **T2 — Binary-header proof.** ELF64 parser (`e_machine`, zero
  `PT_INTERP`, zero `DT_NEEDED` incl. static-PIE) and Mach-O64 parser
  (`cputype`, dylib load-command allowlist `/usr/lib/`,
  `/System/Library/`), with synthetic fixtures.
  *Proves:* selftest synthetic static-ELF pass, static-PIE pass, dynamic
  refusal, wrong-arch refusal, Mach-O pass/refusal, disallowed-dylib
  refusal (AC4).

- [x] **T3 — `smoke` subcommand.** Unpack+verify, host-arch==target-arch,
  minimal child env (only three listeners + `RUST_LOG`; no inherited
  `SWARMAIL_*`/`GH_TOKEN`/proxy), temp cwd, raw-fd startup parse
  (`smtp=`/`pop3=`/`http=`), deadline-polled readiness (healthz 200 + SMTP
  NOOP 250, never slept), `--version` match, one mail `DATA 250` then
  exactly one GET (`emails[].subject`), SIGTERM after SMTP close → exit 0
  beyond the 10 s drain, receipt `<archive>.sha256` written last.
  *Proves:* selftest live path with the real candidate
  (`CARGO_BIN_EXE_swarmail` via T9); `--version` mismatch refusal;
  glibc-candidate non-static refusal under `cfg!(target_env = "gnu")`;
  unsmoked candidate writes no receipt (AC5, AC6).

- [x] **T4 — `attach` subcommand.** check-tag; require exactly 4 archives
  + 4 receipts (no extras); recompute digests + re-check headers (refuse
  missing/mismatch/swapped); build SHA256SUMS from verified digests;
  tag→commit binding (`repos/{repo}/commits/{tag}` == checkout HEAD);
  list releases incl. drafts (0→draft with `target_commitish` + body from
  `docs/releases/v<version>.md`, 1→add, >1→refuse); asset-collision /
  unreadable / non-zero / timeout refusal with zero writes; upload four
  archives sorted then SHA256SUMS strictly last after read-back (size +
  digest) and re-list; never delete.
  *Proves:* selftest stand-in-`gh` arms with recorded argv (no-release
  draft, existing published, existing draft, two releases, release
  appearing after draft, each of five names colliding, error/empty/
  truncated JSON, non-zero, hung, wrong-commit tag, upload fail at 1 and
  3, short read-back; zero writes on pre-check refusal; SHA256SUMS never
  after a failure) (AC6, AC8, AC9).

- [x] **T5 — `selftest` wiring.** Assemble every offline arm; optional
  `--binary` adds the live path; host-OS checksum verify command proven
  (Linux `sha256sum -c --ignore-missing`, macOS `grep … | shasum -a 256
  -c -`); gnu-only refusal assertion; no network.
  *Proves:* `python3 scripts/release-binaries.py selftest` exits 0
  offline; with `--binary` runs the live proof (AC11).

- [x] **T6 — CI `release-binaries-build`.** Add the tag-only job:
  `contents: read`, `timeout-minutes: 45`, needs = docker-build's nine,
  whole `if` (push + `refs/tags/v` + nine explicit `success`, no
  `!cancelled()`), `fail-fast` matrix of four native legs; Linux
  Dockerfile extract, macOS cargo (no rust-cache); `check-tag`,
  `package`, `smoke`; upload-artifact archive+receipt,
  `if-no-files-found: error`, `retention-days: 7`; env-only values,
  commit-pinned actions.
  *Proves:* T9 validator (matrix targets/runners, needs, whole `if`,
  permissions, env-only, pins) + `bash scripts/publish-guard-test.sh`
  stays green (AC7, AC10).

- [x] **T7 — CI `release-binaries-attach`.** Add the tag-only job:
  `contents: write` + `packages: read`, `timeout-minutes: 15`,
  concurrency keyed on ref (`cancel-in-progress: false`), needs = nine +
  docker + release-binaries-build (live superset), whole `if` with eleven
  explicit `success` (no `!cancelled()`); checkout
  `persist-credentials: false`; ver step byte-identical to docker's;
  guard step `publish-guard.sh "v$VERSION" feedback-loop-ai/swarmail bare
  require-present` (env `VERSION`/`DOCKER_RESULT`/`GH_TOKEN`/`GH_USER`)
  before download+attach; attach via env; no downloaded binary executed.
  *Proves:* T9 validator (needs-superset, whole `if`, ver/guard/attach run
  bodies exact, one `contents: write`, no `${{` in run, no
  continue-on-error/defaults/shell/step-if) + mutants;
  `publish-guard-test.sh` green (AC7, AC8, AC10).

- [x] **T8 — CI `quality` selftest step.** Add
  `- run: python3 scripts/release-binaries.py selftest` to the existing
  required `quality` job; no new required status context.
  *Proves:* T9 pin of the quality step; existing required-job set
  unchanged (AC11).

- [x] **T9 — `tests/delivery_constitution.rs` validator + execution.**
  Pure-Rust text-slicing validator for both new jobs (whole normalized
  `if`, live needs-superset over docker-build, exact run bodies,
  permissions, env-only, commit pins, matrix, retention, concurrency,
  persist-credentials, no-exec-of-download) with a red mutant per rule;
  plus an offline test executing `selftest --binary
  $CARGO_BIN_EXE_swarmail`; plus a scope assertion that no forbidden path
  changed.
  *Proves:* `cargo test --workspace --locked` (both OSes + verify seat);
  every mutant goes red (AC7, AC8, AC10, AC11, AC13).

- [x] **T10 — `tests/store_contract_docs.rs` doc pins.** Pin the
  download/verify/run claims and per-OS verify command across README,
  quickstart.md, publishing.md, index.html; "binaries start with the next
  release / v0.6.0 has none"; refuse both 404 URL forms; macOS
  unsigned/unnotarized + conditional Gatekeeper + checksum-before-
  unquarantine; brief-incomplete window + recovery; corrected
  "all that ships"/"both publish jobs"; testing.md names both new jobs;
  limits stated. Update any existing two-publisher pin to the
  three-channel truth (never weaken a sound criterion).
  *Proves:* `cargo test --workspace --locked` (AC12, AC15).

- [x] **T11 — Docs.** Edit README quickstart, docs/guide/quickstart.md,
  docs/guide/publishing.md (third channel, recovery, "Re-run failed
  jobs", brief-incomplete window, limits), docs/index.html and
  docs/house-rules.md ("both publish jobs" → "the publish jobs"),
  docs/guide/testing.md CI table (both new jobs).
  *Proves:* T10 pins (AC12, AC15).

- [x] **T12 — Gates and scope.** Run the full inventory: `cargo fmt
  --check`, `cargo clippy --workspace --all-targets --locked -D warnings`,
  `cargo test --workspace --locked`, `cargo build --locked --bin
  swarmail`, the evals fmt/clippy/test against the candidate, every
  recipe compile, `coverage-gate.sh` + selftest, `publish-guard-test.sh`,
  `seal-branch-test.sh`, `cargo deny check licenses`. Confirm zero
  `src/`/`.brokkr/`/`Cargo.*`/`deny.toml`/`Dockerfile`/toolchain/
  `pages.yml`/`publish-guard*.sh` diff and 100/100/100 exact.
  *Proves:* all gates green; T9 scope assertion; coverage gate (AC13).

- [x] **T13 — Commit early, state limits.** Commit the tested
  implementation unsigned on `release-binaries` (never push/tag/publish/
  call GitHub); final notes state plainly that the real runners
  (incl. `macos-15-intel`), macOS builds, arm64 smoke and live upload are
  proved only by a tag run, and name the Rosetta fallback.
  *Proves:* git history (design commit preserved, implementation on top);
  notes + 0159 + publishing.md limits text (AC15).

## Notes from the implementation

- **T9/T12, scope.** The check that no forbidden path changed was made on the
  branch with `git diff --name-only`, not as a committed test: CI's `test`
  checkout is shallow and has no base to compare with, and such a test would
  go red on the first later change to `src/`. The committed test instead pins
  what must stay true: the script imports the standard library only and holds
  no version grammar.
- **T3, the static smoke.** On a glibc host the committed tests show the real
  candidate refused as not static, and the receipt earned by a stand-in. The
  complete path (package, header check, live smoke, receipt) was also run once
  by hand on a static glibc build of this tree, and passed.

- **T7/T9, the group.** The `concurrency:` group these two tasks name was
  removed by T19: accepted 0019 had refused it.
- **T9/T12, the scope assertion.** They name a Rust scope assertion that was
  not written, for the reason above. AC13 now says so (T21).

## Review-revision tasks (closing the first review of `a6095abe`)

Ordered. Each task names the test that proves it and the finding it
answers (see the disposition table below). "selftest" =
`python3 scripts/release-binaries.py selftest` (offline). The first
implementation (T1–T13) is preserved in history; these are the corrections
the review's fifteen findings require. The plan's RV1–RV7 rulings govern.
Mutant checks are run by hand on a temporary copy and must end as a
reported **FAIL**, never a hang.

- [x] **T14 — Refuse dot-only `--repo` segments (security).** Answers
  `release-binaries.repo-dot-segment-traversal` (low, security). In
  `GitHub.__init__` (`scripts/release-binaries.py`), beside the existing
  regex, refuse any owner/name segment that is only dots:
  `any(not part.strip(".") for part in repo.split("/"))` → the same
  "not an owner/name repository" Refusal. Make `FAKE_GH` record **every**
  invocation before dispatch (a raw record line; the per-kind `calls`
  file and `nth` faults unchanged). In `case_command_line`, drive
  `attach --dir <smoked> --repo <bad>` (stand-in first on `PATH`) for
  `../r`, `o/..`, `./.`, `../..`: assert exit 1, "not an owner/name", and
  an empty raw record; add a positive control (a direct unknown-endpoint
  `gh` call is recorded); assert `GitHub("o.1/r.2", gh)` and
  `GitHub("o/.github", gh)` pass.
  *Proves:* selftest `case_command_line` + `case_attach_refuses_unreadable_answers`
  new arms; the old-regex mutant goes red (attach proceeds, the raw record
  is non-empty and the needle is wrong) (AC8, RV1).

- [x] **T15 — Prove the readiness poll.** Answers
  `smoke-readiness-poll-unproved` (low). No production change to
  `connect_when_ready`. In `FAKE_SERVER`, add `healthz`/`noops` counters
  and three defects: `healthz503` (always 503 on `/healthz`), `noop451`
  (always `451` on `NOOP`), `slow` (first `/healthz` 503, then 200 with
  first `NOOP` 451, then ready). In `case_live_smoke`:
  `live_smoke(server("slow"), "9.8.7")` on the default deadline (exercises
  retry + `smtp.close()` before retry + both conditions);
  `refused("/healthz answered 503", live_smoke, server("healthz503"),
  "9.8.7", start_deadline=10)` and `refused("NOOP was not answered 250",
  live_smoke, server("noop451"), "9.8.7", start_deadline=10)`, each wrapped
  in `signal.setitimer` (~40 s) with a SIGALRM handler raising
  `AssertionError` (not `TimeoutError`), cleared in `finally`.
  *Proves:* selftest `case_live_smoke`; the four mutants — accept any
  `healthz`, accept any `NOOP`, no retry, no deadline — each go red as a
  reported FAIL (the no-deadline mutant via the alarm, never a hang)
  (AC5, RV2/RV3).

- [x] **T16 — Prove the `SHA256SUMS` upload answer and read-back; state
  the red-job contract.** Answers `sums-upload-checks-unproved` (low) and
  `sums-upload-failure-can-leave-name` (info). In `FAKE_GH`, add
  answer-corrupting faults `answer-short`/`answer-starter`/`answer-digest`
  (mutate the printed `answer`, not the stored copy). In
  `case_attach_failure_leaves_no_checksums`, add upload-5 arms:
  `answer-short`/`answer-starter`/`answer-digest` (caught by `same_asset`
  in `upload`), `truncated`/`exit` (unreadable answer), listing
  `short`/`starter`/`digest`/`vanish` nth 5 and `assets` `exit`/`truncated`
  nth 2 (caught only by the final `read_back`). For every arm after
  upload 5 assert `SHA256SUMS` **is** in the stand-in's stored assets
  (except `exit` on upload 5, which skips the state write). Update the
  `attach` refusal text: "may now be incomplete — even if SHA256SUMS is
  already on the release, its files must not be used until the attach job
  is green or you have cleaned up", plus the sibling clause "check that no
  other run for this tag is still running or already green: the files may
  be that run's"; assert both clauses in the selftest. Correct the
  `attach` comment, 0159 §5 ("Any failure aborts before SHA256SUMS" →
  before the last upload) and §8, the spec/plan lines, and
  `docs/guide/publishing.md` ("When an upload fails": the red-job-with-
  SHA256SUMS contract, green-not-red, check-before-deleting); pin the
  publishing phrases.
  *Proves:* selftest `case_attach_failure_leaves_no_checksums` new arms +
  refusal-text assertions; the no-final-`read_back` and no-`same_asset`
  mutants each go red; `store_contract_docs.rs` publishing pin (AC9,
  AC12, RV4).

- [x] **T17 — Mark a prerelease version's draft `prerelease`.** Answers
  `prerelease-draft-not-flagged` (info). `create_draft(self, tag, commit,
  body, prerelease)` sends `"prerelease": prerelease` and validates
  `field(answer, "prerelease", bool) is not prerelease` beside `tag_name`
  and `draft`; the call site passes `"-" in version` (no second semver
  grammar). In `FAKE_GH`, echo `"prerelease": body["prerelease"]` in the
  create answer, match the commit endpoint against the state's tag, and
  add a `create` fault that flips `prerelease` in the answer. Extract a
  `make_fixture(version)` helper reused by `__init__("9.8.7")` and a
  prerelease arm (`9.8.7-rc.1`) in `case_attach_creates_a_draft`; assert
  `"prerelease": False` in the plain request and `True` in the prerelease
  request, and that the create-flip fault refuses with zero uploads.
  Update the existing `made["request"]` assertion to include
  `"prerelease": False`. State in 0159 that an existing release keeps its
  author's flag.
  *Proves:* selftest `case_attach_creates_a_draft` both cases + the
  create-flip red arm; the omitted-prerelease and unchecked-prerelease
  mutants go red; `the_release_binaries_script_stands_on_the_standard_library`
  stays green (no `(0|[1-9]` grammar) (AC9, RV7).

- [x] **T18 — `publishing.md` commands, per-system pins, honest doc-test
  comments.** Answers `publishing-md-no-verify-steps` (low) and
  `doc-test-comments-overclaim` (info). Add the Linux and macOS
  check/unpack/run blocks to `docs/guide/publishing.md` (the same commands
  as `quickstart.md`), keeping the quickstart pointer for the target table
  and quarantine walkthrough. In `tests/store_contract_docs.rs`: remove
  the `publishing.md` exemption (uniform `everywhere` + `own`); pin each
  system's block as one whitespace-folded phrase on the two guides
  (quickstart, publishing), keeping the loose command pins on README and
  index.html; add `publishing.md` to the raw two-space
  `grep "  $archive$" SHA256SUMS` check; extract
  `release_binary_required_phrases(path)` shared by the checker and the
  drop-red loop, and loop over **every** phrase asserting the checker
  emits `"{path} must state: {phrase:?}"`. Correct line 1753's comment to
  "the checksum, unpack and run commands each page prints; the selftest
  executes the two checksum lines"; the drop-red comment claims only that
  the checker reads the shared list, not that the list is complete.
  *Proves:* `cargo test --workspace --locked`
  (`the_release_binaries_are_documented_as_they_ship`); a macOS block cut
  after `shasum` goes red; the full drop-red loop (AC12, RV5).

- [x] **T19 — Remove the `concurrency:` group; honor accepted 0019.**
  Answers `0159-silent-on-0019-refused-concurrency` (low). Delete the
  3-line `concurrency:` block from `release-binaries-attach` in
  `.github/workflows/ci.yml`. In `tests/delivery_constitution.rs`: remove
  `concurrency` from `ATTACH_KEYS` (`[(&str,&str);6]` → `[(&str,&str);5]`);
  add `check(!ci.contains("\nconcurrency:"), …)` beside the `defaults:`
  check; replace the `cancel-in-progress: false → true` mutant with one
  inserting a `concurrency:` block into the attach job (expects "job
  keys") and add a workflow-level insertion mutant (expects the top-level
  refusal); keep the mutant count > 90. Correct 0159 §5 (drop the group,
  cite 0019's Refused item, note the read-back is a new-channel check not
  a reopening of 0019's refused post-push digest verification), §8 and
  Costs (the overlap limit + recovery), the spec, the plan and
  `publishing.md`: state the protections (image guard first, taken-name
  refusal with the sorted first name as lock, one-release re-list,
  read-back), the three draft outcomes and the unsafe-cleanup limit with
  its check-before-deleting recovery.
  *Proves:* `cargo test --workspace --locked`
  (`ci_attaches_release_binaries_only_behind_every_gate`) job-key and
  workflow-level concurrency mutants red; `bash scripts/publish-guard-test.sh`
  stays green (AC7, AC9, RV6).

- [x] **T20 — Align the decision index's merge condition with 0159.**
  Answers `0159-merge-condition-contradicts-index` (low). In
  `docs/decisions/README.md`'s 0159 row, change "holds nothing: compatible
  work under 0045 §8" to "the delivery PR merges only after the operator
  accepts 0159", matching 0159's Proof section. The plan's Constitution
  row already carries the same condition.
  *Proves:* the decision-inventory tests + `design-check.sh` (0159 stays
  proposed, one Status header, index row resolves); no spec/record/index
  contradiction (AC14).

- [x] **T21 — Correct AC13 to name the proof that shipped.** Answers
  `ac13-names-absent-scope-test`, `ac13-scope-proof-shipped-as-branch-diff`,
  `ac13-scope-assertion-absent` (info ×3). In spec.md, plan.md and
  tasks.md, AC13 names the per-change branch diff (`git diff --name-only
  <base>..HEAD`, zero forbidden paths), the committed Rust invariant
  `the_release_binaries_script_stands_on_the_standard_library`, and
  `coverage-gate.sh` + selftest; and says why no committed Rust `git diff`
  scope assertion exists (shallow CI checkout, no base; false-red on the
  next legitimate `src/` change). The criterion (zero forbidden paths) is
  unchanged and met — only the named proof mechanism is corrected.
  *Proves:* the AC13 text matches the committed tests and the branch diff;
  `design-check.sh`; the criterion is not weakened (AC13).

- [x] **T22 — Widen the stand-in server's environment check.** Answers
  `smoke-env-detector-is-denylist` (info). In `FAKE_SERVER`, replace the
  denylist with a prefix check: refuse any inherited `SWARMAIL_*` beyond
  the three listeners (`SWARMAIL_SMTP_LISTEN`, `SWARMAIL_POP3_LISTEN`,
  `SWARMAIL_HTTP_LISTEN`), still refusing `GH_TOKEN`, `http_proxy`,
  `PATH`, `HOME`. In `case_live_smoke`: set `SWARMAIL_LEAK_PROBE=1` in the
  parent `os.environ` inside `try/finally` around
  `live_smoke(server(), "9.8.7")` (an `os.environ`-merge regression leaks
  it and fails); run the stand-in directly with
  `env={…, "SWARMAIL_LEAK_PROBE": "1"}` and a `timeout=`, asserting
  non-zero exit with "SWARMAIL_LEAK_PROBE" in the output and treating
  expiry as a failure.
  *Proves:* selftest `case_live_smoke` env arms; the old-denylist mutant
  goes red as a reported FAIL via the timeout, never a hang (AC5, RV2).

- [x] **T23 — Correct the one `docs/house-rules.md` word.** Answers
  `house-rules-0051-still-proposed` (info). At `docs/house-rules.md:125`,
  change "(proposed 0051)" to "(accepted 0051)" in the sentence this
  branch extended. Leave every other occurrence (e.g. pre-existing
  `ci.yml` comments) untouched.
  *Proves:* the doc pin / a targeted grep shows that one word corrected
  and no other place changed (AC12).

- [x] **T24 — Rosetta fallback stays a documented follow-up (no change).**
  Answers `rosetta-fallback-named-not-shipped` (info). No code change:
  `macos-15-intel` remains native-first and fail-closed; 0159 and
  `publishing.md` keep naming the Rosetta cross-build fallback as a
  follow-up revision. Record the disposition here.
  *Proves:* 0159 / `publishing.md` text unchanged on this point; no
  `--rosetta` code ships (AC15).

- [x] **T25 — Gates, scope and commit (revision).** Run the full
  inventory: `cargo fmt --check`, `cargo clippy --workspace --all-targets
  --locked -D warnings`, `cargo test --workspace --locked`, `cargo build
  --locked --bin swarmail`, the evals fmt/clippy/test against the
  candidate, every recipe compile, `coverage-gate.sh` + selftest,
  `publish-guard-test.sh`, `seal-branch-test.sh`, `cargo deny check
  licenses`; plus `python3 scripts/release-binaries.py selftest --binary
  <candidate>` and the hand-run mutant checks (T14–T22). Confirm zero
  `src/`/`.brokkr/`/`Cargo.*`/`deny.toml`/`Dockerfile`/toolchain/
  `pages.yml`/`publish-guard*.sh` diff and 100/100/100 exact. Commit the
  tested revision unsigned on `release-binaries` (never push/tag/publish/
  call GitHub); the final notes state plainly that the real runners
  (incl. `macos-15-intel`), macOS builds, arm64 smoke, live upload, and
  GitHub's duplicate-name refusal and release-list lag are proved only by
  a tag run.
  *Proves:* all gates green; the branch diff (zero forbidden paths);
  coverage gate + selftest; git history (the first design and
  implementation commits preserved, the revision on top) (AC13, AC15).

## Notes from the revision

- **Mutants (T14-T18, T22).** Sixteen one-line mutants of the script were run
  on copies, without `--binary`. Each ended as a reported `FAIL`, none by
  hanging: any `healthz` status accepted; any `NOOP` reply accepted; no retry;
  no deadline; no final `read_back`; no `same_asset` in `upload`; the old
  `--repo` check; only `..` refused; every dotted name refused; `prerelease`
  omitted, always false, always true, or not checked in the answer; the
  parent's `SWARMAIL_*` names passed on; the old environment list; the
  sibling-run warning dropped. The workflow and document mutants are
  committed tests.
- **T14.** The dotted names go through the command line too: each reaches
  the stand-in once, with its own `repos/<owner>/<name>`, and is recorded
  although the stand-in does not know it. That is the positive control.
- **T15.** The readiness arms are a case of their own, `case_live_smoke_readiness`,
  and the alarm stands at 60 s, not 40, to leave a loaded host more room. The
  environment arms (T22) are `case_live_smoke_environment`.
- **T16.** The new arms are `case_attach_checks_the_checksum_file`. The file
  missing from the read-back is a fault that loses the stored file (`lost`),
  so that the refusal names `SHA256SUMS`; with an empty listing it would name
  the first archive.
- **T17.** The prerelease arm is a second `Selftest` built for `9.8.7-rc.1`,
  not a `make_fixture` helper: the constructor already made the fixture, and
  now takes its version. The arms are `case_attach_marks_a_prerelease`.
- **T25, the evals suite.** The host was loaded far past its cores by other
  work. Two whole runs each lost one process-inspection test, a different one
  each time, and a third hit a 28-minute limit with nothing red. Every evals
  test binary then passed on this tree: up to `recipe` in that third run,
  from `report` on in a fourth. This change touches nothing under `evals/`.
- **Not proved here.** The runners (`macos-15-intel` above all), the macOS
  builds, the arm64 smoke, the live upload, GitHub's refusal of a taken name
  and the delay of its release list. Only a tag run proves them.

## Review disposition (a6095abe)

Every finding of `.brokkr/state/review-a6095abe/review.json` (the first
review, issue #522; result `security-hold`, an inventory not an approval)
has a disposition. Severity and security flag are as the panel reported.

| # | Finding ID | Severity | Security | Disposition | Task |
|---|---|---|---|---|---|
| 1 | `release-binaries.repo-dot-segment-traversal` | low | yes | Fix: dot-only segment refused in `GitHub.__init__`; command-line refusals with zero recorded `gh` calls + positive control; dotted names pass | T14 |
| 2 | `smoke-readiness-poll-unproved` | low | no | Fix: `healthz503`/`noop451`/`slow` stand-ins; retry, deadline refusal and both conditions proved; four mutants red as FAIL | T15 |
| 3 | `sums-upload-checks-unproved` | low | no | Fix: upload-5 answer faults (`answer-short`/`starter`/`digest`, `truncated`/`empty`/`error`/`exit`) + stored-file faults (`short`/`starter`/`digest`/`lost`) + unreadable read-back; no-final-`read_back` and no-`same_asset` mutants red | T16 |
| 4 | `sums-upload-failure-can-leave-name` | info | no | Fix: red-job-with-`SHA256SUMS` contract (green-not-red, one-way rule, check-before-deleting) in the refusal text, `publishing.md`, 0159 §5/§8, spec/plan; pinned | T16 |
| 5 | `prerelease-draft-not-flagged` | info | no | Fix: `prerelease: "-" in version` in `create_draft`, both cases proved + a create-flip red arm; existing releases keep their flag | T17 |
| 6 | `publishing-md-no-verify-steps` | low | no | Fix: Linux/macOS command blocks on `publishing.md`; exemption dropped; per-system block pins + raw two-space check | T18 |
| 7 | `0159-silent-on-0019-refused-concurrency` | low | no | Fix: `concurrency:` deleted from the attach job; validator refuses job-level and workflow-level; 0159/spec/plan/publishing corrected; protections + limit + recovery stated | T19 |
| 8 | `0159-merge-condition-contradicts-index` | low | no | Fix: `docs/decisions/README.md` 0159 row aligned to "merges only after the operator accepts 0159"; plan Constitution row agrees | T20 |
| 9 | `ac13-names-absent-scope-test` | info | no | Fix: AC13 names the branch diff + stdlib/no-grammar pin + coverage gate, and why no committed scope test; criterion not weakened | T21 |
| 10 | `ac13-scope-proof-shipped-as-branch-diff` | info | no | Fix: duplicate of #9; closed by the same AC13 correction | T21 |
| 11 | `ac13-scope-assertion-absent` | info | no | Fix: duplicate of #9; closed by the same AC13 correction | T21 |
| 12 | `doc-test-comments-overclaim` | info | no | Fix: line 1753 comment corrected; drop-red loop over every required phrase via a shared list; comment claims only what is proved | T18 |
| 13 | `smoke-env-detector-is-denylist` | info | no | Fix: prefix check for any `SWARMAIL_*` beyond the listeners; parent-env probe + direct run with timeout; old-denylist mutant red as FAIL | T22 |
| 14 | `house-rules-0051-still-proposed` | info | no | Fix: `docs/house-rules.md:125` "(proposed 0051)" → "(accepted 0051)", that one word only | T23 |
| 15 | `rosetta-fallback-named-not-shipped` | info | no | No change: stays a documented follow-up; `macos-15-intel` native-first, fail-closed | T24 |
