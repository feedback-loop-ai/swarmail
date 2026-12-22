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
