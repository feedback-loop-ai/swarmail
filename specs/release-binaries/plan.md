# Implementation plan — release binaries

Spec: [spec.md](spec.md) · Decision: [0159](../../docs/decisions/0159-release-binaries.md)
(proposed) · Tasks: [tasks.md](tasks.md)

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

## Constitution check

| Rule | Status |
|---|---|
| Frozen 0001–0003, 0005 | untouched (no `src/` diff); the smoke observes 0001 over the wire (one GET after `250`) |
| 0019 §1 (env-only values, no spliced `${{`) | enforced by the Rust validator + mutants |
| 0029 §4 (machine-parseable startup line) | smoke parses the `smtp=`/`pop3=`/`http=` tracing fields, as `tests/binary.rs` does |
| 0045 §8 (code under a proposal) | compatible work; 0159 stays proposed; no accepted ruling contradicted |
| 0050 §1 (pinned gate scripts) | `publish-guard*.sh`, `coverage-gate.sh`, `design-check.sh`, shims untouched |
| 0056 addendum (held paths) | operator approved `.github/workflows` (not `pages.yml`) + `scripts/`; `.brokkr/`, `Cargo.*`, `deny.toml`, `Dockerfile`, toolchain untouched |
| Coverage 100/100/100 exact | denominator unchanged (no production Rust added); new tests live in `tests/` |
| Dependencies | none added; `deny.toml` untouched |
| Regression-test placement (0020) | wire-shaped proof in `tests/*.rs`; no crate-private seam needed; no new `src/` harness |

## Project structure (files touched)

```
scripts/release-binaries.py            NEW  one stdlib script, 5 subcommands
.github/workflows/ci.yml               EDIT +release-binaries-build, +release-binaries-attach, +quality selftest step
tests/delivery_constitution.rs         EDIT CI validator + mutants + offline selftest execution
tests/store_contract_docs.rs           EDIT doc-claim pins
README.md                              EDIT quickstart: download/verify/run
docs/guide/quickstart.md               EDIT binary path
docs/guide/publishing.md               EDIT third channel, recovery, brief-incomplete window
docs/guide/testing.md                  EDIT CI table names both new jobs (forced by existing test)
docs/index.html                        EDIT "both publish jobs" → three-channel truth
docs/house-rules.md                    EDIT line 123 "both publish jobs" → "the publish jobs"
docs/decisions/0159-release-binaries.md NEW proposed (committed with this design)
docs/decisions/README.md               EDIT resolving 0159 index row (committed with this design)
specs/release-binaries/{spec,plan,tasks}.md  NEW this design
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
  after draft creation and before `SHA256SUMS`, concurrency keyed on ref,
  7-day retention (1 day strands a Friday failure), draft body from
  `docs/releases/v<version>.md`, and the documented recovery procedure.
  Immutable-releases behavior noted as unverified/fail-closed in 0159.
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

## Contracts

### Script subcommands

| Command | Contract |
|---|---|
| `check-tag` | string-equality of `GITHUB_REF`/`GITHUB_REF_NAME` against `refs/tags/v<Cargo version>` / `v<Cargo version>`; no semver grammar; refuses branch refs, wrong version, missing `v` |
| `package --binary --target --out-dir [--repo-root]` | validate target/binary/docs; emit the normalized archive |
| `smoke --archive --target [--repo-root]` | unpack+verify (gzip EOF, layout, headers, host arch), live runtime proof, write receipt last |
| `attach --dir --repo [--repo-root]` | check-tag; require 4 archives + 4 receipts; recompute + re-check; build SHA256SUMS; list/create/add; collision/unreadable/timeout refusal; read-back + re-list; archives sorted then SHA256SUMS last; never delete |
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
  `concurrency: {group: release-binaries-${{ github.ref }},
  cancel-in-progress: false}`, `needs` = nine + docker +
  release-binaries-build, whole `if` with all eleven `success` clauses
  (no `!cancelled()`). Steps: checkout (`persist-credentials: false`);
  ver step (byte-identical to docker's); guard step
  (`publish-guard.sh "v$VERSION" feedback-loop-ai/swarmail bare
  require-present`, env `VERSION`/`DOCKER_RESULT`/`GH_TOKEN`/`GH_USER`);
  download-artifact `release-binary-*` (`merge-multiple: true`);
  `attach` via env (`GH_TOKEN`, `GITHUB_REPOSITORY`, dirs). No downloaded
  binary is executed.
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

## Quickstart (offline proof, from a checkout, no network)

```bash
python3 scripts/release-binaries.py selftest                 # logic + refusals, stand-in gh
cargo test --workspace --locked                              # full selftest with the real candidate
bash scripts/publish-guard-test.sh                           # guard + workflow proof unchanged
bash scripts/coverage-gate.sh && bash scripts/coverage-gate.sh selftest
```

The live tag-run path (real runners, macOS builds, arm64 smoke, real
upload) is **not** reproducible offline; see Risks and 0159.

## Risks

| Risk | Mitigation |
|---|---|
| **`macos-15-intel` label unavailable** (unverified offline) | native-first per the task; fail-closed (leg starves, nothing attaches, image/chart unaffected); 0159 names the Rosetta cross-build fallback as a follow-up revision; no untested `--rosetta` code ships |
| **Corruption passes a layout-only check** (R1 reproduced) | gzip decompressed to EOF (CRC+ISIZE) before tar parse; payload-bit-flip and trailer-cut tests |
| **Binaries from a different commit than the image** (R2 counterexample) | `attach` needs `docker` + guard `require-present`; tag→commit binding to checkout HEAD; `target_commitish` on draft |
| **Smoked bytes ≠ attached bytes** (R3) | receipts demanded + recomputed + headers re-checked; swapped-target refusal |
| **Admission bypass** (`|| always()`, dropped clause) (R4) | whole-condition comparison + live needs-superset + exact run bodies + a red mutant per rule |
| **Partial upload looks complete** (R5) | SHA256SUMS strictly last after read-back + re-list; abort before it on any failure; documented recovery; 7-day retention; concurrency |
| **GHCR outage delays binaries** (R2 cost) | "Re-run failed jobs" documented; image/chart independent of binary legs |
| **Smoke false result** (R7: inherited env, proxy, buffered pipe, mail polling) | minimal env, temp cwd, `http.client`, raw-fd reads, one GET after 250, SIGTERM discipline |
| **macOS dylib leaks from Homebrew** | dylib load-command allowlist `/usr/lib/`, `/System/Library/`; clean build (no rust-cache) |
| **Toolchain skew Linux vs macOS** | both builders already in `ci.yml`; Dockerfile digest-pinned; accepted (tags only, ~minutes) |
| **Docs promise a 404 file** | both URL forms refused; "binaries start with the next release"; link to Releases page |
| **Existing pins encode two publishers** | update pins to three-channel truth in the same change; never weaken a sound criterion |
| **Only a tag run proves runners/macOS/upload** | stated plainly in 0159, publishing.md and the delivery notes; offline proofs do not stand in for it |
