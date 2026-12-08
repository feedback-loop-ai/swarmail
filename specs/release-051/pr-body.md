# Prepare the v0.5.1 security release

Part of #499
Part of #496

v0.5.0 and every earlier release lock `serde_json` 1.0.151. A JSON body nested
through that parser's private raw-value key, under the 2 MiB body limit,
overflows a thread's stack and aborts the whole process when sent to the MCP
endpoint (`POST /mcp`) or written to the stdio bridge (RUSTSEC-2026-0650). The
HTTP port is loopback-only by default; the image and the chart bind `0.0.0.0`.
#497 put `serde_json` 1.0.157 on `main` with a regression test in
`tests/mcp.rs`. This branch turns that into a versioned release, approved by
the operator on 2026-12-08.

The release is cut from `main` at `a175b05` (#489): `v0.1.0` through `v0.5.0`
are all on main's first-parent history, and main is the only line CI proves.
No release branch was created.

## What changes

- **Version 0.5.0 -> 0.5.1** in `Cargo.toml`, the `swarmail` entry of
  `Cargo.lock` (the only line that moves there), `charts/swarmail/Chart.yaml`
  (`version`, `appVersion` and the Artifact Hub image), both client packages,
  the landing page, the MCP `initialize` example and the Kubernetes and
  quickstart guides. Those guides no longer suggest an older chart while
  0.5.1 is unpublished, because every older release is affected.
  The served `src/static/llms.txt` is unchanged (it names no release). No
  dependency, `evals/`, allowlist or workflow file changes. Receipts that recorded `0.5.0`, and
  `openapi.json`'s own `0.1.0`, stay as they are.
- **`docs/releases/v0.5.1.md`** leads with the fix: what goes wrong, where
  Swarmail is exposed, who can reach it, the test that proves it, and why
  RUSTSEC-2026-0649, fixed by the same version, is not reachable. It then
  lists the 55 merges since v0.5.0 in three groups: product changes (the
  console's tab icon #373, the preview images under decision 0135 #378 with
  their privacy cost, url 2.5.9 for RUSTSEC-2026-0592 #398); test-only
  changes; and the eval harness, comparison driver, published measurements,
  CI and delivery work, none of which changes Swarmail's wire protocol,
  command line, image or chart. It states that the guarantees are unchanged
  (0001, 0002, 0003, 0005), lists the decisions accepted since v0.5.0 (0135,
  0136, 0137, 0140, 0141, 0143, 0144, 0145, 0146), the dated additions to
  older records, and the three still proposed (0131, 0138, 0142).
- **`docs/releases/v0.5.0.md`** stays append-only: its earlier bytes are an
  exact prefix of the new file. It gains a dated "Release cut — v0.5.1"
  pointer that says v0.5.0 is affected and links the fix.

## Checks

Run locally on this branch's tree: `cargo fmt`, `clippy --locked`, the full
`cargo test --workspace --locked` (including the #497 regression test), the
`--locked` binary build, the eval workspace's fmt, clippy and tests against
that binary, the exact coverage gate (100/100/100) and its selftest, the
publish-guard and seal-branch proofs, `cargo deny check licenses`, the absence
of `native-tls`, `chart-verify.sh selftest`, `chart-verify.sh history` against
`a175b05` (chart 0.5.0 -> 0.5.1) and the chart metadata read
(`version=0.5.1`, `app=0.5.1`). `cargo package --locked --offline` packaged
and built the crate. No gate and no CI job runs `cargo publish --dry-run
--locked` or the pinned `brokkr` recipe compile, and the delivery sandbox has
no network, `brokkr` or `helm`. The dispatcher therefore ran those on the
operator's host on this branch's final tree: `cargo publish --dry-run
--locked`, every recipe compile with the pinned `brokkr`, and
`chart-verify.sh`'s Helm check. Their outcomes are in this PR's description.
The platform tests, port-80 test, Docker smoke and RustSec
audit are CI's, and every required check must be green before merge.

## After merge

The operator signs the `v0.5.1` tag at this PR's merge commit on `main` and
pushes it. The tag's release run first passes its own guards, including the
tag-only 5,000-message rate proof and the check that the tag equals the Cargo
and chart versions; it then publishes the image
`ghcr.io/feedback-loop-ai/swarmail` as `:0.5.1` and `:v0.5.1` for
`linux/amd64` and `linux/arm64`, and only after that image job succeeds and
the image is confirmed published, the chart
`oci://ghcr.io/feedback-loop-ai/charts/swarmail` version `0.5.1`.
