# Prepare the v0.6.0 release and pin the quickstart to it

Part of #513

Since v0.5.1 (`44bbe56`, 2026-12-08), `main` has gained the console's live
stream across every inbox, the inbox wall and mail search (#509), with two
additions to the HTTP API under accepted decision 0148: `GET /api/v1/feed`
and `newest` on each item of `GET /api/v1/inboxes`. New features make this
a minor release. The operator asked for it on 2026-12-12: "prepare v0.6.0".
This is launch checklist item 6: a newcomer's first command should start a
released, versioned image, not the rolling `:main` build.

The release is cut from `main` at `a835e06` (#512): `v0.1.0` through
`v0.5.1` are all on main's first-parent history, and main is the only line
CI proves. No release branch was created. #510 (test-only) had not reached
`origin/main` when this branch was prepared; if it lands before this
merges, main is merged in (never rebased) and the notes' test-only
paragraph is updated to name it.

## What changes

- **Version 0.5.1 -> 0.6.0** in `Cargo.toml`, the `swarmail` entry of
  `Cargo.lock` (the only line that moves there), `charts/swarmail/Chart.yaml`
  (`version`, `appVersion` and the Artifact Hub image), both client packages
  (`clients/playwright`, `clients/pytest`), both version labels on the
  landing page and the MCP `initialize` example. The served
  `src/static/llms.txt` is unchanged: it names no release (the v0.5.1 review
  removed the release line it would otherwise need). No dependency,
  `evals/`, allowlist, script or workflow file changes. Receipts that
  recorded `0.5.0`, and `openapi.json`'s own `0.1.0`, stay as they are.
- **The quickstart is pinned to the release.** Every first `docker run`
  that named `ghcr.io/feedback-loop-ai/swarmail:main` now names `:0.6.0`:
  `README.md`, `docs/guide/quickstart.md` (both the first command and the
  persistent-volume one), `docs/guide/overview.md`,
  `docs/guide/compat-shims.md`, `docs/agents/setup.md`, and both the
  visible command and the copy button in `docs/index.html`, which stay
  character-for-character equal. Ports, bind addresses, `--rm`,
  `--stop-timeout 30` and volume options are unchanged. The Kubernetes
  guide's first install is chart `0.6.0`.
  - `:main` stays documented as the continuous build: the quickstart guide
    has its own paragraph and command for it, the README points to it
    beside the first command, and the README's and the Kubernetes guide's
    checkout installs still set `image.tag=main` with
    `image.pullPolicy=Always`. `scripts/chart-verify.sh` reads those flags
    from the README's Helm line, so its check still holds.
  - No accepted decision fixes the quickstart on `:main` (searched in
    `docs/decisions/`; 0051 governs the joint tag, not which image the
    quickstart names), so no addendum is proposed.
- **`docs/releases/v0.6.0.md`** leads with the new console: the stream at
  `/`, the wall at `/ui/wall`, mail search in both, and the two API
  additions, each with its guarantees and costs as 0148 records them.
  Then: what a v0.5.1 user notices on upgrading (the landing page is the
  stream, the old directory is behind a disclosure on it, the old deep
  links work), the Node.js 18 requirement for contributors, and, kept
  apart from product changes, the token publication (#503), the rulings on
  #438 and #439 (#504), the results page (#508, 0147) and the test fix
  (#512). Known limits name #511 for the open console follow-ups. It
  states the four unchanged guarantees (0001, 0002, 0003, 0005), the two
  decisions accepted since v0.5.1 (0147, 0148), the dated additions to
  0110, 0132, 0134, 0136 and 0146, and the three still proposed (0131,
  0138, 0142), each checked against its record and the index.
- **`docs/releases/v0.5.1.md`** stays append-only: its earlier bytes are an
  exact prefix of the new file. It gains a dated "Release cut — v0.6.0"
  pointer.
- **Two guides corrected:** `docs/guide/rest-api.md` and
  `docs/guide/threads-and-ui.md` called 0148 proposed; it was accepted on
  2026-12-10.

## Checks

Run locally on this branch's tree (preparation commit `1c9e83f`, on
`a835e06`), on 2026-12-12, on a shared host at load 40–57:

- passed: `cargo fmt --check` (root and `evals/`), `cargo clippy
  --workspace --all-targets --locked -D warnings`, the `--locked` binary
  build, and the eval workspace's clippy and tests (780 passed) against that
  binary through `SWARMAIL_BIN`;
- passed: `cargo test --workspace --locked`, with Node.js 22 on PATH, so
  the four `tests/ui_js/` console scenarios ran (`tests/ui.rs`, 74 passed).
  The first full run failed two loopback tests in
  `tests/link_reachability.rs` (a redirect probe read as unreachable at host
  load 57). That suite then passed three times alone, and a second full run
  passed every binary. Nothing in this branch touches that code;
- passed: the exact coverage gate (100/100/100 lines, branches and
  functions) and its selftest, the publish-guard and seal-branch proofs,
  `cargo deny check licenses`, and the absence of `native-tls`;
- passed: `chart-verify.sh selftest`, `chart-verify.sh history` against
  `a835e06` (chart 0.5.1 -> 0.6.0), `positioning` (description, bump and
  coherence) and the chart metadata read (`version=0.6.0`, `app=0.6.0`);
- passed: `cargo package --locked --offline` packaged and built 0.6.0.

**Not run here:** this sandbox has no network, no `helm` and no `brokkr`.
That leaves three checks: `cargo publish --dry-run --locked` (it needs the
crates.io index), the Helm render of `chart-verify.sh` (including the
README's `:main` line), and every recipe compile with the pinned `brokkr`
0.12.0. No gate or CI job runs the publish dry run, so as for v0.5.1 it
needs to run on the operator's host on the final tree. The platform tests,
port-80 test, Docker smoke and RustSec audit are CI's. Every required check
must be green before merge.

## After merge: the operator's release act

The tag is not part of this PR, and the v0.5.1 delegation does not extend
to it. **The operator signs the `v0.6.0` tag at this PR's merge commit on
`main` and pushes it.**

Merging creates a gap: from the merge until the tag run publishes, the
README, the landing page and the guides tell newcomers to run
`ghcr.io/feedback-loop-ai/swarmail:0.6.0` and chart `0.6.0`, and neither
exists yet, so the first command fails with a missing image. The tag should
therefore follow the merge directly. During the gap, `:main` and a checkout
still work and are documented as the continuous build.

The tag's release run first passes its own guards, including the tag-only
5,000-message rate proof and the check that the tag equals the Cargo and
chart versions; it then publishes the image
`ghcr.io/feedback-loop-ai/swarmail` as `:0.6.0` and `:v0.6.0` for
`linux/amd64` and `linux/arm64`, and only after that image job succeeds and
the image is confirmed published, the chart
`oci://ghcr.io/feedback-loop-ai/charts/swarmail` version `0.6.0`. If the
image publishes and the chart push fails, recovery is the operator's under
decision 0051.
