# Release binaries — ready-to-run Swarmail archives on every GitHub release

Issue #522, launch-checklist item 7. Branch `release-binaries` from
`f1b4cba8` (the unmerged Brokkr 0.20.0 move; nothing it did is changed).

Decision: 0159 — [0159-release-binaries.md](../../docs/decisions/0159-release-binaries.md)
(**proposed**; only the operator accepts). This spec is the WHAT/WHY; the
[plan](plan.md) carries the HOW and the position rulings; the
[tasks](tasks.md) pair every change with its proving test.

## Review revision — closing the first review of `a6095abe`

The first delivery run (`attach-ready-to-run-swarmail-bin-2d951d54`) passed
VERIFY on `a6095abe` and its five-member review ended in a **security hold**
on one low security finding, beside five low and nine info findings
(`.brokkr/state/review-a6095abe/review.json`, issue #522). The review is an
issue inventory, not an approval. This revision closes **every one of its
fifteen findings**; it is a correction, not a redesign. The contrarian panel
(`simplicity.md`, `robustness.md`) argued the corrections; the
[plan](plan.md) records the adopt/reject/reconcile rulings and the
[tasks](tasks.md) give each finding a disposition and its own task and
proving test.

What changes, in one paragraph: refuse dot-only `--repo` segments (the
security finding); prove the readiness poll, the `SHA256SUMS` upload's own
answer and its read-back, and the prerelease draft flag with stand-in
defects whose mutants go red; mark a prerelease version's draft
`prerelease`; put the Linux/macOS check-and-run commands on
`docs/guide/publishing.md` and pin them per system; **remove the
`concurrency:` group** from the attach job (accepted
[0019](../../docs/decisions/0019-release-tag-integrity.md) refused "a `concurrency:`
group serializing releases" by name, and proposed 0159 may not reopen it),
correcting 0159, this spec, the plan and the workflow validator with it and
stating what then protects two overlapping attach runs and the known limit
that remains; align the decision index's merge condition with 0159; correct
AC13 to name the proof that actually shipped; make the doc-test comments
honest and loop the drop-red proof over every required phrase; widen the
stand-in server's environment check to any inherited `SWARMAIL_*`; correct
the one `docs/house-rules.md` word that still calls accepted 0051
"proposed"; and keep the Rosetta fallback a documented follow-up. The
[tasks](tasks.md) carry the full disposition table.

**KEEP (every rule of the first brief still applies):** the four archives,
the smoke before attach, the image's gates, least privilege, docs that
promise nothing for v0.6.0, no new required check, and **no change to
`src/`, `.brokkr/`, Cargo files, `deny.toml`, `Dockerfile`, `pages.yml` or
`publish-guard.sh` and its proof**. The operator's approval of 2026-12-22
covers `.github/workflows/ci.yml` and `scripts/` for this feature only.
0159 stayed **proposed** through delivery; the operator accepted it on
2026-12-23. No signing, package managers, Windows, version
bump or dependency change. Any load is limited to 16 workers and 10
minutes.

## Why

Today Swarmail runs through Docker, or from a checkout with a Rust
toolchain. Someone with neither cannot try it. Attaching ready-to-run
binaries to each GitHub release removes both prerequisites: download one
archive, check its sum, run the binary. This adds a **third publication
channel** beside the container image (0018) and the OCI Helm chart
(0051); it does not replace or weaken either. The operator approved the
`.github/workflows` and `scripts/` changes this needs on 2026-12-22
("yes, start both release binaries and the landing page"), and nothing
else on the held list. The landing page's hosting is a separate change:
`pages.yml` and the page's hosting are untouched.

## What ships

On a `v*` tag that is exactly `v<Cargo.toml version>`, CI builds four
archives named `swarmail-<version>-<target>.tar.gz` (`<version>` is the
bare Cargo version, e.g. `0.7.0`):

| Target | Runner (native) | Build |
|---|---|---|
| `x86_64-unknown-linux-musl` | `ubuntu-latest` (x86_64) | the pinned `Dockerfile`, binary extracted with `docker build`/`create`/`cp` |
| `aarch64-unknown-linux-musl` | `ubuntu-24.04-arm` (arm64) | the pinned `Dockerfile`, same extraction |
| `aarch64-apple-darwin` | `macos-latest` (arm64) | `cargo build --release --locked --target aarch64-apple-darwin`, `dtolnay/rust-toolchain` `stable` |
| `x86_64-apple-darwin` | `macos-15-intel` (x86_64) | `cargo build --release --locked --target x86_64-apple-darwin`, same toolchain |

Linux binaries are **static**, built by the same digest-pinned
`Dockerfile` the image uses (two builds from one pinned recipe — not "the
exact bytes the image ships"; each archive is smoked on its own). No new
toolchain is floated beyond what `ci.yml` already uses. The
`macos-15-intel` label is **unverified offline**: 0159 records it as
unproved until a tag run and names the fallback (cross-build on
`macos-latest` arm64, smoke under Rosetta) as a follow-up revision if the
label proves unavailable. No `--rosetta` code ships now — an unused,
untestable flag is surface, not safety.

Each archive holds exactly one top-level directory
`swarmail-<version>-<target>/` with exactly five regular files:
`swarmail` (mode `0755`), `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`,
`README.md` (mode `0644`, bytes equal to the checkout's). No symlinks, no
`..`/absolute paths, no AppleDouble `._*` entries. One `SHA256SUMS` file
covers all four archives (`<64-hex>  <filename>`, two spaces, sorted
filename order). Packaging is one stdlib-only Python 3 script,
`scripts/release-binaries.py`, testable offline by the verify seat with a
stand-in binary.

## Smoke before attach

Before anything is attached, each archive is unpacked and its binary run
**on a runner of its own architecture** (host arch must equal the target
arch). The smoke:

- refuses a non-static Linux binary (ELF64, `e_machine` matching the
  target, zero `PT_INTERP`, zero `DT_NEEDED`) and a wrong-architecture or
  wrong-format binary; on macOS it walks the Mach-O dylib load commands
  and refuses any path outside `/usr/lib/` and `/System/Library/`;
- asserts `swarmail --version` prints `swarmail <version>`;
- starts `serve` on ephemeral loopback ports in a **minimal environment**
  (only the three `SWARMAIL_*_LISTEN` knobs and `RUST_LOG`; no inherited
  `SWARMAIL_*` of any name beyond the three listeners, no `GH_TOKEN`, no
  proxy variables), working directory a fresh temp dir;
- parses the bound ports from the startup line's tracing fields
  (`smtp=`, `pop3=`, `http=` — the 0029 §4 contract, not the prose);
- polls readiness (`GET /healthz` 200 **and** SMTP `NOOP` 250) against a
  monotonic deadline, **never sleeps**; the retry, the deadline refusal
  and both readiness conditions are each proved by a stand-in defect
  (a first poll that fails then passes, a persistent `healthz` 503, a
  persistent `NOOP` 451);
- accepts one mail over real SMTP asserting `DATA` returns `250`, then
  issues **exactly one** HTTP GET that must already return that mail
  (decision 0001: accept == stored; polling the mail would hide the
  regression the guarantee exists to prevent). The readiness polling
  stays in front of the mail exchange; the exchange itself is never
  retried as a whole;
- closes SMTP, sends `SIGTERM`, and requires exit `0` within a deadline
  beyond the server's 10 s drain. A kill in cleanup is never a pass.

As its last act, only after every check passes, `smoke` writes a receipt
`<archive>.sha256`. The artifact carries the archive **and** its receipt;
`attach` demands both, recomputes every digest, re-checks every header,
and refuses a missing/mismatched receipt or a swapped target. This binds
the smoked bytes to the attached bytes against mix-ups and weakened
wiring — not against a compromised job (that needs signing, out of
scope).

## Admission and tag integrity

Two tag-only jobs mirror `docker-build` + `docker`:

- `release-binaries-build` needs the same nine jobs `docker-build` needs,
  each required `success` on a tag.
- `release-binaries-attach` needs those nine **plus `docker` plus
  `release-binaries-build`** (a live superset of `docker-build`'s needs),
  each required `success`. Nothing the image or chart needs depends on
  the binary jobs: a failed macOS leg never blocks the image or chart.

Neither job uses `!cancelled()` (tag-only; nothing is legitimately
skipped, so the implicit `success()` and the explicit clauses are two
independent refusals). Before any `gh` write, `attach` runs the
**unmodified** `scripts/publish-guard.sh "v$VERSION"
feedback-loop-ai/swarmail bare require-present` with
`DOCKER_RESULT=${{ needs.docker.result }}` — exactly the chart's
preflight call. This reuses the existing exact-ref, strict-semver,
leading-zero and `+` refusals and couples the binaries to the published
image of the same version (no second semver grammar; the script's
`check-tag` is string equality of the ref against `v<Cargo version>`).
`attach` also refuses unless the tag resolves
(`repos/{repo}/commits/{tag}`) to the checkout's `HEAD`, and passes
`target_commitish` set to that commit when it creates a draft.
`publish-guard.sh`, its shim and its pinned proof are untouched.

`--repo` is a validated path-escape boundary: `GitHub.__init__` refuses
any `owner/name` whose owner or name segment is **only dots** (`.`, `..`,
`...`), so an authenticated `gh api` call can never leave
`repos/{owner}/{repo}`. An ordinary name holding a dot (`o.1/r.2`,
`o/.github`) still passes. The refusal is proved through the command line
with **zero `gh` invocations recorded**, and the stand-in records every
invocation (including an unknown endpoint) so that "zero calls" is a
detectable claim, not an empty one.

## Publication

GitHub releases are written by hand after the tag today. The job:

- lists releases (including drafts — never `/releases/tags/{tag}`, which
  404s for drafts); **0** matches → create a **DRAFT** (body from
  `docs/releases/v<version>.md` when it exists) for the operator to
  publish; **1** match → add the files; **>1** → refuse. A draft created
  for a **prerelease** version (a `-` in the version, which the guard has
  already admitted) is marked `prerelease: true`; a plain version's draft
  is `prerelease: false`. The script writes no second semver grammar —
  the guard refused `+` build metadata and invalid semver before this
  point, so a hyphen is present iff the version is a prerelease. An
  **existing** release (draft or published) is never patched: it keeps
  the flag its author gave it.
- An asset name that already exists is a **refusal, never an overwrite**;
  an unreadable/malformed/non-zero API answer is a refusal; every `gh`
  call has a subprocess timeout.
- Uploads the four archives (sorted) first and `SHA256SUMS` **strictly
  last**. Before `SHA256SUMS`, it reads the release back by id (each
  archive exactly one asset, `state == "uploaded"`, `size` equal to the
  local file, equal `digest` when returned) and re-lists (exactly one
  release for the tag). The `SHA256SUMS` upload's **own answer** is
  checked the same way (`name`, `state`, `size`, `digest`), and the
  release is read back **again** after it. Any failure **before the last
  upload** aborts before `SHA256SUMS`. The script never deletes and never
  overwrites.

**A failure of the `SHA256SUMS` upload itself, or of the read-back after
it, can leave `SHA256SUMS` on the release while the attach job is not
green.** The four archives were already read back before it, so only the
checksum file can be bad, and a reader's `sha256sum -c` / `shasum -c`
fails closed on it. The rule is one-way: **no `SHA256SUMS` means
incomplete; its presence does not mean complete.** The files are **not to
be used until the attach job is green or the operator has cleaned up** —
and "not green" includes a cancelled or timed-out job, which prints none
of the script's text. The script's refusal text and
`docs/guide/publishing.md` say this plainly, and warn that before deleting
anything the operator must check no other run for the tag is still running
or already green, because the files may be that run's.

**No `concurrency:` group.** Accepted
[0019](../../docs/decisions/0019-release-tag-integrity.md) refused "a
`concurrency:` group serializing releases" by name; the attach job carries
no `concurrency:` key, and the workflow validator refuses one on the job
**and at workflow level**. What protects two overlapping attach runs
instead:

1. **The image guard first.** A second run for the same version must pass
   its own `docker` job, whose guard refuses an already-published version;
   two runs reach `attach` together only if both image jobs probed before
   either pushed (the race `ci.yml` already lists as not enforced).
2. **Taken-name refusal.** `attach` checks existing asset names before any
   upload (zero writes), and GitHub refuses a duplicate asset name (HTTP
   422 `already_exists`), never overwriting. Uploads are **sorted**, so
   both runs start with the same first name; the first uploader takes it
   and the loser stops at its first upload having stored nothing — the
   sorted first name acts as the lock.
3. **One-release re-list.** `only_release` after draft creation and again
   immediately before `SHA256SUMS` refuses if more than one release exists
   for the tag.
4. **Asset read-back.** `read_back` after the four archives and again
   after `SHA256SUMS` checks exact count, `state == "uploaded"`, `size`,
   and `digest` when returned.

**Known limit without a group (stated, not hidden):** nothing serializes
the runs. Two overlapping runs that both see zero releases can both create
a draft; depending on release-list lag the outcomes are (a) both see the
rival and abort before `SHA256SUMS` (two partial drafts), (b) one finishes
green and complete while the other refuses and leaves an **empty** draft,
or (c) list lag hides the rival throughout and two complete drafts result
(all still drafts, neither auto-published). And an operator who follows a
red run's "delete the partial files" notice while a sibling run is still
uploading or already green could delete that sibling's good files.
**Recovery:** inspect the Releases page; before deleting anything confirm
no other run for the tag is running or green; delete the extra/partial
draft(s) or the partial files (including `SHA256SUMS`), then "Re-run failed
jobs" (not "all jobs", which `docker` would refuse); publish only the one
verified draft whose job is green. This limit and its recovery are recorded
in 0159, the plan and `docs/guide/publishing.md`. The asset read-back is a
new-channel check, **not** a reopening of 0019's refused registry post-push
digest verification.

A published release may therefore **briefly lack files**; the docs say
so, and give the recovery above.

## Least privilege

Only `release-binaries-attach` holds `contents: write` (plus
`packages: read` for the guard's GHCR probe). Build and smoke keep
`contents: read`. Values reach `run:` blocks through `env:`, never by
splicing `${{ }}` (0019 §1). Third-party actions are pinned by commit SHA
and are ones `ci.yml` already uses; the preinstalled `gh` is preferred
over a new action. `attach`'s checkout sets `persist-credentials: false`
and never executes a downloaded binary.

## Pull-request proof (no new required check)

The existing required `quality` job runs `python3
scripts/release-binaries.py selftest` (offline: stand-in `gh`, synthetic
binaries, loopback only). `cargo test --workspace --locked` — the two
required `test` jobs and the verify seat — runs the full offline selftest
against the real candidate binary through `tests/delivery_constitution.rs`.
No new required status context is added.

## Docs

`README.md` quickstart, `docs/guide/quickstart.md`,
`docs/guide/publishing.md` and `docs/index.html` explain how to download,
verify and run a binary: Linux `sha256sum -c --ignore-missing SHA256SUMS`;
macOS `grep "  <archive>$" SHA256SUMS | shasum -a 256 -c -` (macOS `shasum`
has no `--ignore-missing`). **`docs/guide/publishing.md` carries the Linux
and macOS check/unpack/run command blocks itself** (the same commands as
the quickstart), beside its pointer to the quickstart for the four-row
target table and the quarantine/Gatekeeper walkthrough; the doc test pins
each system's block as one phrase on the two guide pages, so a macOS block
cut after `shasum` is caught. No page promises a file that does not exist:
**v0.6.0 has none — binaries start with the next release**, and no
download URL that is a 404 today is printed (both
`releases/download/v0.6.0/swarmail-…` and
`releases/latest/download/swarmail-…` are refused); pages link to the
Releases page. The macOS binaries are **not signed or notarized**; the
Gatekeeper text is conditional (the block follows the browser's
quarantine mark; a `curl` fetch usually has none) and tells the reader to
verify the checksum before removing the mark. Every sentence that says
the image and chart are all that ships, or "both publish jobs", is
corrected to the three-channel truth. `docs/guide/publishing.md` states
the red-job-with-`SHA256SUMS` contract, the check-before-deleting recovery
and the overlap limit; `docs/house-rules.md`'s extended sentence calls
0051 **accepted** (it was accepted 2026-10-24).

## Out of scope

crates.io, Homebrew or any package manager, Windows, signing,
notarization, an install script, a version bump, dependency changes.

## Limits stated plainly

The real runners (including the `macos-15-intel` label), the macOS
builds, the arm64 smoke and the live upload can be proved **only by a tag
run**. So are GitHub's duplicate-name refusal and release-list lag, on
which the overlap argument rests. The offline proofs cover the script's
logic, the refusals and the CI wiring; they do not stand in for a tag
run. This is recorded in 0159, `docs/guide/publishing.md` and the delivery
notes. The Rosetta fallback stays a named follow-up, not shipped code.

## Acceptance Criteria

Each criterion is testable; the proving test is named. "selftest" means
`scripts/release-binaries.py selftest`, run offline from a checkout.

- **AC1 — Archive set and layout.** For each of the four targets,
  `package` produces `swarmail-<version>-<target>.tar.gz` holding exactly
  one top-level directory with exactly the five files (binary `0755`,
  docs `0644`, doc bytes equal to the checkout), no symlinks/traversal.
  *Proof:* selftest package + layout arms; missing/extra-file, symlink,
  `..`, wrong-top-dir refusals.
- **AC2 — Corruption is detected.** An archive with a flipped bit inside
  the binary payload, a damaged CRC trailer, or a truncated tail is
  refused; gzip is decompressed to EOF (CRC + ISIZE) before tar parsing.
  *Proof:* selftest corruption arms (payload bit-flip, trailer cut, tail
  truncation) — a header-only damage test is insufficient.
- **AC3 — Reproducible bytes.** Identical inputs packaged twice produce
  byte-identical archives (normalized member metadata, gzip `mtime=0`).
  *Proof:* selftest double-package byte-equality arm.
- **AC4 — Static and architecture proof.** Linux binaries are ELF64 with
  matching `e_machine`, zero `PT_INTERP` and zero `DT_NEEDED`; macOS
  binaries are Mach-O64 with matching `cputype` and every dylib path under
  `/usr/lib/` or `/System/Library/`. A dynamic glibc binary is refused for
  a musl target (asserted under `cfg!(target_env = "gnu")`); wrong-arch
  and wrong-format are refused everywhere via synthetic fixtures.
  *Proof:* selftest synthetic ELF/Mach-O arms + real-candidate refusal.
- **AC5 — Live smoke on its own architecture.** Host arch equals target
  arch; `--version` matches; ephemeral loopback ports; deadline-polled
  readiness (never slept) whose **retry, deadline refusal and both
  readiness conditions are each proved** (a first-poll-fails-then-passes
  stand-in, a persistent `healthz` 503, a persistent `NOOP` 451; the four
  mutants — accept any `healthz`, accept any `NOOP`, no retry, no deadline
  — each go red as a reported FAIL, never a hang); one mail accepted
  `DATA 250`; exactly one HTTP GET returns it; `SIGTERM` → exit `0` beyond
  the 10 s drain; minimal child env (**any** inherited `SWARMAIL_*` beyond
  the three listeners refused, proved by a parent-env probe and a direct
  stand-in run with a timeout), temp cwd, `http.client` loopback, raw-fd
  log reads. *Proof:* selftest live path with the real candidate
  (`CARGO_BIN_EXE_swarmail`) + the readiness/env defect arms; tag-run build
  legs.
- **AC6 — Receipts bind smoke to attach.** `smoke` writes
  `<archive>.sha256` only after every check passes; `attach` requires
  exactly four archives + four receipts, recomputes digests, re-checks
  headers, refuses missing/mismatched/extra/swapped, and builds
  `SHA256SUMS` from verified digests; the unsmoked candidate never
  produces a receipt. *Proof:* selftest receipt arms.
- **AC7 — Admission.** `build` needs docker-build's nine jobs; `attach`
  needs those nine + `docker` + `release-binaries-build` (live superset);
  every need explicitly `success` in the whole `if`; no `!cancelled()`,
  `continue-on-error`, `defaults`, `shell`, or step-level `if` on critical
  steps; tag-only. *Proof:* `tests/delivery_constitution.rs`
  whole-condition + needs-superset validator with a red mutant per rule.
- **AC8 — Guard reuse and tag integrity.** `attach` runs the unmodified
  guard `bare require-present` with `DOCKER_RESULT` before any `gh` write;
  its version step is byte-identical to `docker`'s; the script holds no
  semver grammar; `attach` refuses unless the tag resolves to checkout
  `HEAD` and passes `target_commitish`; `--repo` refuses any dot-only
  owner/name segment with zero `gh` calls recorded (an ordinary dotted
  name passes); `publish-guard.sh`/shim/proof untouched. *Proof:* Rust
  pins + selftest `check-tag` and `--repo` refusals (command-line, raw
  invocation record empty, positive control recorded) +
  `publish-guard-test.sh` green.
- **AC9 — Publication semantics.** Draft created when absent (body from
  release notes; `prerelease: true` iff the version carries a `-`, proved
  for both a plain and a prerelease version, with a red arm for a flipped
  or omitted flag), files added when one release exists, refused when >1;
  existing asset name, unreadable answer, or timeout → refusal with zero
  writes; archives uploaded sorted, `SHA256SUMS` strictly last after a
  read-back and re-list; the `SHA256SUMS` upload's own answer and the
  read-back after it are each proved (short, unfinished, wrong-digest and
  unreadable answers on that upload, and an unreadable/vanished read-back;
  deleting the final read-back or the upload's answer check each goes
  red); any failure before the last upload aborts before `SHA256SUMS`; a
  failure of the last upload or its read-back can leave `SHA256SUMS` on
  the release with the job not green, and the refusal text + docs say the
  files must not be used until the job is green or the operator cleaned
  up, checking no sibling run first; never deletes or overwrites; **no
  `concurrency:` group on the attach job or at workflow level** (0019).
  *Proof:* selftest stand-in-`gh` arms with recorded argv (zero writes on
  pre-check refusal; `SHA256SUMS` never uploaded after a pre-last-upload
  failure; stored-asset state asserted on the post-upload arms) +
  `tests/delivery_constitution.rs` job-key and workflow-level concurrency
  refusals with red mutants.
- **AC10 — Least privilege and injection.** Only `attach` has
  `contents: write` (+`packages: read`); build/smoke `contents: read`; no
  `write-all`; no `${{` in any new-job `run:` body; actions commit-pinned
  and already used; preinstalled `gh`; `persist-credentials: false`;
  attach never executes a download. *Proof:* Rust validator + mutants.
- **AC11 — PR proof, no new required check.** `quality` runs the offline
  selftest; `cargo test` runs the full selftest with the real candidate on
  both OSes and the verify seat; no new required status context; every
  shell/Python proof runs offline. *Proof:* Rust offline-execution test +
  `quality` step pin.
- **AC12 — Docs truth.** The four pages explain download/verify/run with
  the correct per-OS verify command; **`publishing.md` carries the Linux
  and macOS check/unpack/run blocks, pinned per system as one phrase on
  the two guides** (a macOS block cut after `shasum` goes red); state
  binaries start with the next release (v0.6.0 has none); print no 404
  download URL (both forms refused); state macOS unsigned/unnotarized with
  conditional Gatekeeper text and checksum-before-unquarantine; state the
  brief-incomplete window, the red-job-with-`SHA256SUMS` contract and the
  check-before-deleting recovery; correct "all that ships"/"both publish
  jobs"; `testing.md` names both new jobs; the doc-test comments claim
  only what the tests do and the drop-red loop runs over every required
  phrase. *Proof:* `tests/store_contract_docs.rs` extensions.
- **AC13 — Frozen guarantees and scope.** No `src/`, `.brokkr/`,
  `Cargo.toml`, `Cargo.lock`, `evals/Cargo.lock`, `deny.toml`,
  `Dockerfile`, toolchain, `pages.yml` or `publish-guard*.sh` diff; the
  coverage denominator is unchanged (100/100/100 exact); the smoke
  observes 0001 over the wire. *Proof:* the per-change branch diff
  (`git diff --name-only <base>..HEAD` shows zero forbidden paths) **plus**
  the committed Rust invariant
  `the_release_binaries_script_stands_on_the_standard_library` (stdlib-only
  imports, no second semver grammar) **plus** `coverage-gate.sh` and its
  selftest. A committed Rust `git diff` scope assertion is **deliberately
  not written**: CI's `test` checkout is shallow with no base to compare
  against, and such a test would false-red on the next legitimate `src/`
  change. The criterion (zero forbidden paths) is met and proved by the
  branch diff; only the proof mechanism named in the first spec was wrong,
  and is corrected here — the criterion itself is not weakened.
- **AC14 — Decision record.** `docs/decisions/0159-release-binaries.md`
  is committed, `proposed`, one Status header, linked from this spec, with
  its resolving index row whose merge condition agrees with the record
  (the delivery PR merges only after the operator accepts 0159); nothing
  is accepted. *Proof:* `design-check.sh` + the decision-inventory tests.
- **AC15 — Limits stated.** 0159, `publishing.md` and the delivery notes
  state plainly that runners, macOS builds, arm64 smoke and the live
  upload (and GitHub's duplicate-name refusal and release-list lag) are
  proved only by a tag run; name the Rosetta fallback without implementing
  it; and state the overlapping-run limit and its check-before-deleting
  recovery. *Proof:* `store_contract_docs.rs` pins + 0159 text.
