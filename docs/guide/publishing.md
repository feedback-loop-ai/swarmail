# Publishing

[← README](../../README.md) · [Guide index](README.md)

The crate is **not published on crates.io** — no version has ever been
uploaded, and nothing in CI uploads one. Three things ship: the container image
(`ghcr.io/feedback-loop-ai/swarmail`, one multi-platform image for
`linux/amd64` and `linux/arm64`, so an Apple-silicon Mac or an arm64 node
runs it natively; the `v0.4.0` and earlier tags are `linux/amd64` only),
the OCI Helm chart and, starting with the next release, ready-to-run
[binaries on the GitHub release](#release-binaries) (v0.6.0 and earlier
have none); from source,
install with `cargo install --locked --path .` from a checkout. The
package is prepared for a first upload should the operator choose to make
one: the packaged file set is curated in `Cargo.toml` (`include`) — the
sources, the embedded static assets, the real-protocol test suites, the
criterion bench, the WHATWG entity snapshot, both license texts and the
README, not the delivery constitution, the brokkr seats or the CI
workflow.

```bash
cargo publish --dry-run --locked   # proves the package builds; uploads nothing
```

An upload would be the operator's act (`cargo login <token>` with a
never-committed token, then `cargo publish --locked`, which publishes
exactly the dependency graph `Cargo.lock` pins); until one happens, no
document may claim the crate is on crates.io.

**Version policy:** a version bump is the operator's release act — bump
`version` in `Cargo.toml`, refresh `Cargo.lock` (`cargo check` keeps it in
lockstep, so `--locked` stays publishable), set `charts/swarmail/Chart.yaml`'s
`version`, `appVersion` and Artifact Hub image to the same version (a joint
image-and-chart tag needs all four equal, decision 0051), keep the client
packages under `clients/` on Cargo's version (a test checks it), append
`docs/releases/vX.Y.Z.md`, and sign the tag (see *Releases* in
[CONTRIBUTING](../../CONTRIBUTING.md)). Shipped release notes are
**append-only, with dated errata**: what a release shipped and measured is
never rewritten; a later correction is added as a dated *Correction* beside
the claim (or in the notes' "Errata and provenance" section) naming its
issue and commit, and work landed after a tag is recorded in dated
"Unreleased" sections until the next cut. `docs/releases/v0.1.0.md` has
been extended this way since its tag; its errata section lists each edit
and the batch that made it.

## Release binaries

A `v*` tag that is exactly `v<Cargo.toml version>` puts five files on the
tag's GitHub release (issue #522, proposed decision
[0159](../decisions/0159-release-binaries.md)): one
`swarmail-<version>-<target>.tar.gz` for each of
`x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl`,
`aarch64-apple-darwin` and `x86_64-apple-darwin`, and one `SHA256SUMS` that
covers all four.

**Checking and running one.** Take the archive for your machine and
`SHA256SUMS` from the
[Releases page](https://github.com/feedback-loop-ai/swarmail/releases) into
one directory, and put the release's version in place of `<version>`. On
Linux:

```
archive=swarmail-<version>-x86_64-unknown-linux-musl.tar.gz
sha256sum -c --ignore-missing SHA256SUMS && tar -xzf "$archive"
"${archive%.tar.gz}/swarmail" serve
```

On macOS:

```
archive=swarmail-<version>-aarch64-apple-darwin.tar.gz
grep "  $archive$" SHA256SUMS | shasum -a 256 -c - && tar -xzf "$archive"
"${archive%.tar.gz}/swarmail" serve
```

Go on only if the check prints the archive's name and `OK`. The
[quickstart](quickstart.md#a-ready-to-run-binary) lists the archive for each
machine and says what to do when macOS blocks a binary that a browser
downloaded.

- **`release-binaries-build`** builds each binary on a native runner of its
  own architecture: `ubuntu-latest`, `ubuntu-24.04-arm`, `macos-latest` and
  `macos-15-intel`. Linux uses the image's `Dockerfile`, so the binary is
  static. The job then unpacks the archive and runs what is inside: one mail
  over SMTP, the same mail back over HTTP, the version, a clean stop.
- **`release-binaries-attach`** uploads them. It waits for every gate the
  image waits for and for the image itself, and it refuses a tag that names
  another commit, a missing, changed or unproved archive, a file name the
  release already has, and any answer from GitHub it cannot read.

Both run [`scripts/release-binaries.py`](../../scripts/release-binaries.py).
A failure in either leaves the image and the chart as they are.

**Cutting a release.** Push the signed tag and wait for the run.

- If the tag has no release yet, the job creates a **draft** with the text
  of `docs/releases/v<version>.md` and the files attached. Check it and
  publish it. Do not also run `gh release create`: that makes a second
  release for the tag.
- If the tag already has a release, the files are added to it. A release
  you publish before the run finishes therefore **lacks its files for a
  while**. `SHA256SUMS` is uploaded last, so a release without it is
  incomplete.
- The draft of a prerelease version, such as `1.0.0-rc.1`, is marked as a
  prerelease. A release you made yourself keeps the setting you gave it.

**When the attach job is not green.** Do not use the release's files, and do
not publish its draft, until the job is green or you have cleaned up. That
holds **even if `SHA256SUMS` is already on the release**: the job checks the
release once more after that upload, and it is that check, or the upload
itself, that may have failed. A cancelled or timed-out job is not green
either. The job never overwrites or deletes anything, so clear the way by
hand:

1. Make sure that **no other run for the tag is still running or already
   green**. The files may be that run's.
2. Delete the files the failed run left on the release, `SHA256SUMS`
   included, or the whole draft if the run created it.
3. In the workflow run, choose **Re-run failed jobs**. Do not choose
   "Re-run all jobs": the image is already published, and its guard refuses
   to publish it twice. The built archives are kept for seven days.

**Two runs for one tag.** Nothing makes them wait for each other. The image
job normally stops the second one, because the version is already published.
If both get past it, GitHub takes each file name once, so on one release the
second run stops at its first file. When the tag had no release yet, each run
may create its own draft, and you can find two partial drafts, a complete
one and an empty one, or two complete ones. Wait until neither run is active.
Keep one draft whose job is green and delete the other. If neither is green,
delete both and re-run the failed jobs of one run.

**What only a tag run proves.** Pull requests test the script's packing,
smoke and upload logic with stand-ins, and its smoke with the real
candidate. The four runners (`macos-15-intel` above all, which nothing else
here uses), the release builds for macOS, the arm64 smoke and the real
upload run for the first time on a tag. So do GitHub's refusal of a file
name that is taken and the delay before a new draft shows in its release
list. If the Intel runner turns out to be unavailable, no binaries are
attached and the image and chart still ship; 0159 names the fallback,
building on Apple silicon and running the result under Rosetta. The macOS
binaries are not signed or notarized.
