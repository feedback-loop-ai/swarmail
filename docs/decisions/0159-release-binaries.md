# 0159 — Ready-to-run release binaries as a third publication channel

- **Status:** accepted (operator, 2026-12-23 — "yes, accept 0159 for the release binaries", given in chat in answer to the dispatcher's summary of this decision)
- **Date:** 2026-12-22
- **Scope:** Issue #522, launch-checklist item 7. Adds a GitHub-release
  binary channel beside the container image (0018) and the OCI Helm chart
  (0051). The operator approved the `.github/workflows` and `scripts/`
  changes this needs on 2026-12-22 ("yes, start both release binaries and
  the landing page"); the landing page's hosting is a separate change.
- **Specification:** [Release binaries](../../specs/release-binaries/spec.md),
  [plan](../../specs/release-binaries/plan.md),
  [tasks](../../specs/release-binaries/tasks.md).
- **Authority and hold:** 0001–0005 (untouched — no `src/` diff), 0018,
  0019 §1, 0029 §4, 0051, 0056's 2026-11-01 addendum, and the operator
  approval of 2026-12-22. Compatible work proceeds under 0045 §8; this
  record stays `proposed` until the operator accepts it. It amends no
  accepted ruling: it adds a channel and corrects the docs' "image and
  chart are all that ships" / "both publish jobs" sentences to the
  three-channel truth.

## Context

Swarmail runs through Docker or from a checkout with a Rust toolchain;
someone with neither cannot try it. GitHub releases are written by hand
after the tag and carry no binaries. The image already proves a static
musl build on both Linux architectures through the digest-pinned
`Dockerfile`; the chart already preflights the published image with
`publish-guard.sh … bare require-present`. This record reuses both rather
than inventing a second builder or a second version checker.

## Proposed ruling

1. **Artifacts.** On a `v*` tag exactly equal to `v<Cargo.toml version>`,
   four archives `swarmail-<version>-<target>.tar.gz` for
   `x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl`,
   `aarch64-apple-darwin`, `x86_64-apple-darwin`, each one directory with
   `swarmail` (0755), `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`,
   `README.md` (0644), plus one `SHA256SUMS` covering all four. Linux
   binaries are static, built by the pinned `Dockerfile` (two builds from
   one recipe, each smoked on its own — not "the exact bytes the image
   ships"). macOS builds use the `stable` toolchain `ci.yml` already
   pins; no new toolchain floats.
2. **One script.** `scripts/release-binaries.py`, Python 3 stdlib only,
   subcommands `check-tag`, `package`, `smoke`, `attach`, `selftest`. It
   holds **no semver grammar**: `check-tag` is string equality of the ref
   against `v<Cargo version>`. Archive integrity decompresses gzip to EOF
   (CRC + ISIZE) before parsing tar, so a flipped payload bit or a cut
   trailer is refused; identical inputs package to identical bytes
   (normalized members, gzip `mtime=0`).
3. **Smoke before attach, on its own architecture.** Host arch must equal
   target arch. Static/arch proof by binary-header parsing (ELF64
   `PT_INTERP`/`DT_NEEDED`/`e_machine`; Mach-O64 `cputype` and a dylib
   path allowlist of `/usr/lib/` and `/System/Library/`). The live smoke
   runs in a minimal environment (only the three listeners and
   `RUST_LOG`), temp cwd, loopback via `http.client`, raw-fd startup-line
   reads (the 0029 §4 `smtp=`/`pop3=`/`http=` fields), deadline-polled
   readiness, one mail accepted `DATA 250` then **exactly one** HTTP GET
   that must already return it (0001), and `SIGTERM` → exit 0 beyond the
   10 s drain. `smoke` writes a receipt `<archive>.sha256` only after
   every check passes; `attach` demands four archives + four receipts,
   recomputes digests, re-checks headers, and builds `SHA256SUMS` from
   verified digests. This binds smoked bytes to attached bytes against
   mix-ups and weakened wiring, not a compromised job (signing is out of
   scope).
4. **Admission.** `release-binaries-build` needs docker-build's nine
   jobs; `release-binaries-attach` needs those nine + `docker` +
   `release-binaries-build`, a live superset of docker-build's needs,
   each explicitly `success`, tag-only, **no `!cancelled()`**. Nothing
   the image or chart needs depends on the binary jobs. Before any `gh`
   write, `attach` runs the unmodified `publish-guard.sh "v$VERSION"
   feedback-loop-ai/swarmail bare require-present` with
   `DOCKER_RESULT=needs.docker.result` (the chart's preflight call), so
   the binaries are coupled to the published image of the same version
   and the existing exact-ref/semver/leading-zero/`+` refusals are reused
   without a second checker. `attach` refuses unless the tag resolves
   (`repos/{repo}/commits/{tag}`) to the checkout `HEAD` and passes
   `target_commitish` when creating a draft. `--repo` refuses an owner or
   a name that is dots alone, so no authenticated call can leave
   `repos/{owner}/{repo}`. `publish-guard.sh`, its shim and its pinned
   proof are untouched.
5. **Publication.** List releases including drafts (never
   `/releases/tags/{tag}`): 0 → create a DRAFT (body from
   `docs/releases/v<version>.md` when present); 1 → add files; >1 →
   refuse. The draft of a version with a prerelease part is marked
   `prerelease`, so publishing it does not make it the latest release; the
   guard has already judged the version, so a hyphen in it is enough to
   tell. An existing release keeps the flag its author gave it. An existing
   asset name, an unreadable/malformed/non-zero answer, or a timeout is a
   refusal, never an overwrite; every `gh` call has a subprocess timeout. The four archives upload sorted,
   `SHA256SUMS` strictly last, after a read-back by id (one asset each,
   `state == "uploaded"`, `size` equal to local, equal `digest` when
   returned) and a re-list (exactly one release for the tag). Any failure
   before the last upload leaves no `SHA256SUMS`. The answer to that last
   upload is checked and the release is read back once more after it; a
   failure there can leave `SHA256SUMS` on the release while the job is not
   green. So the rule runs one way: a release without `SHA256SUMS` is
   incomplete, and one that has it is complete only when the job is green.
   The script never deletes. A published release may briefly lack files; the
   docs say so. These read-backs belong to this new channel; they do not
   reopen the registry digest verification that accepted 0019 refused.

   **No `concurrency` group.** Accepted 0019 refused "a `concurrency:` group
   serializing releases" by name, and this record does not reopen that: the
   attach job has none, and the workflow test refuses one on the job and
   over the whole workflow. Four things stand between two overlapping
   attach runs for one tag:
   - the image comes first: each run needs its own `docker` job, whose guard
     refuses a version that is already published, so both runs get this far
     only if both guards looked before either image was pushed (the race
     0019 names);
   - the taken-name refusal: a name already on the release refuses before
     anything is written, and GitHub itself refuses a second file of the same
     name. The upload order is fixed, so both runs begin with the same name
     and the one that comes second stops there with nothing stored;
   - the one-release re-list, after creating a draft and again before
     `SHA256SUMS`;
   - the read-back, which refuses a set that is not wholly this run's.

   What is left is under Costs.
6. **Least privilege.** Only `attach` holds `contents: write` (plus
   `packages: read` for the guard probe); build/smoke keep
   `contents: read`. Values reach `run:` through `env:`, never spliced
   `${{ }}` (0019 §1). Actions are commit-pinned and already used; the
   preinstalled `gh` over a new action. `attach`'s checkout sets
   `persist-credentials: false` and never executes a downloaded binary.
7. **PR proof, no new required check.** The required `quality` job runs
   the offline `selftest`; `cargo test --workspace --locked` runs the full
   selftest with the real candidate through
   `tests/delivery_constitution.rs` on both OSes and the verify seat.
   `tests/store_contract_docs.rs` pins the doc claims. No new required
   status context.
8. **Recovery (operator procedure).** Until the attach job is green, or the
   operator has cleaned up, the release's files are not to be used, whether
   or not `SHA256SUMS` is among them; a cancelled or timed-out job is not
   green. First make sure that no other run for the tag is still running or
   already green, because the files may be that run's. Then delete the
   partial assets, `SHA256SUMS` included, or the partial draft by hand, and
   choose **"Re-run failed jobs"** (not "all jobs", which `docker` would
   refuse as a republish). Publish the draft the job made; do not also
   `gh release create`. Artifact retention is 7 days so a Friday failure can
   be re-run on Monday.

## Costs

- **GHCR coupling.** A GHCR outage delays the binaries until a re-run
  ("Re-run failed jobs"); the image and chart are unaffected by a failed
  binary leg. This is the price of reusing the guard and refusing to
  attach binaries from a different commit than the image of the same
  version.
- **No atomic publication.** Several files cannot be added to a
  published release at once; `SHA256SUMS`-last is the contract and the
  docs state the brief-incomplete window.
- **Overlapping runs are not serialized (known limit).** Two attach runs
  that both find no release can each create a draft. Then either both see
  the other's and stop, leaving two drafts without `SHA256SUMS`; or one
  finishes green before the other's draft appears, and the other stops and
  leaves an empty draft; or the release list lags and shows neither run the
  other's draft, and two complete drafts result. All of these are drafts: nothing is
  published until the operator does it. The unsafe step is the cleanup: an
  operator who follows the losing run's message while the other run is
  uploading, or after it went green, deletes good files, perhaps from a
  published release. Recovery: wait until no run for the tag is active, keep
  one draft whose job is green and delete any other; if no job is green,
  delete the drafts, or the partial files, and re-run the failed jobs of one
  run.
- **A good set may have to be removed.** If only the last read-back fails,
  all five files may be sound, yet a re-run refuses their names. The operator
  then deletes them first. This is the price of never overwriting.
- **Integrity, not origin.** Checksums on the same page prove integrity,
  not who built the file; signing/notarization are out of scope. The
  macOS binaries are unsigned and unnotarized, and the docs give the
  conditional Gatekeeper/quarantine text.

## Unverified until a tag run (no network at design time)

- The `macos-15-intel` runner label (native Intel macOS). If it is
  unavailable, that leg never gets a runner and no binaries attach while
  the image and chart are unaffected. The named fallback — cross-build
  `x86_64-apple-darwin` on `macos-latest` arm64 and smoke under Rosetta —
  is a follow-up revision, not code shipped now (an unused `--rosetta`
  flag is untested surface).
- Whether the guard's GHCR probe needs `packages: read` on a public
  image; it is granted defensively.
- `target_commitish` behavior when a tag is deleted before the operator
  publishes; it is set defensively.
- If the repository enables immutable releases, adding files to a
  published release should be refused by GitHub; that fails closed.

The real runners, the macOS builds, the arm64 smoke and the live upload
can be proved **only by a tag run**. So can GitHub's refusal of a second
file of the same name and the delay of its release list, on which the
argument about overlapping runs rests. The offline proofs cover the
script's logic, the refusals and the CI wiring; they do not stand in for
a tag run.

## Proof

The linked tasks pair every ruling with its test: the script's offline
`selftest` (corruption, receipts, stand-in-`gh` publication refusals with
recorded argv), the `tests/delivery_constitution.rs` whole-condition and
needs-superset validator with a red mutant per admission rule, the
`tests/store_contract_docs.rs` doc pins, and the unchanged
`publish-guard-test.sh` and coverage gates. The delivery PR merges only
after the operator accepts this record.
