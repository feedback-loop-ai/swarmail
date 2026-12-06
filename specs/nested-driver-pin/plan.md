# Implementation plan for the nested driver pin

## Technical context and research

The standalone Rust eval workspace owns both launch validation and evidence reading. The December 4 README records locator-only checkpoints on 0.17.0 with the same fields as 0.15.2. December 5 adds a clean Claude finish on the pinned CLI and a dsh finish with exit zero and a succeeded driver result. The NDJSON samples are the files the locators named. They contain no handshake. Verify wire framing with exchange tests and the staged-driver proof, and file content with the nested parsers. [December 4 evidence](../trial-transcripts/driver-proof-2026-12-04/README.md) · [December 5 evidence and release identity](../trial-transcripts/driver-proof-2026-12-05/README.md)

## Data model and panel rulings

Adopt simplicity's single launch generation and existing serialized profiles. The CLI version and declared surface in each profile still describe the same client. PaidSelection::identity already binds the driver digest, version, platform, CLI and flags. The product binds route and path, and the manifest separately checks the contracts. Adding historical profile names or a multi-version launch registry would duplicate those checks and risk allowing new spend on 0.15.2. The cost of this ruling is that the upgraded wrapper cannot finish pending paid work requiring the retired release.

Adopt robustness's independently fixed retained inputs, companion substitution and same-path resume tests. A round trip built from today's pin could pass after invalidating all old measurements. Keep the existing reader unless a retained case exposes a specific regression. The cost is maintaining an old-format fixture with its own expected identity. Adopt robustness's demand for an actual driver-reported descriptor in the offline HOME proof. A child echoing HOME demonstrates environment projection alone. Use simplicity's test-only observation approach and keep admission empty at the cost of unavailable production transcript diagnostics.

## Project structure and contracts

- Update DRIVER_VERSION, DRIVER_ARCHIVE_SHA256 and DRIVER_RELEASE_SHA256 in evals/src/wrappers.rs. Preserve validation order, measured bytes, bounded banner probe and debug-only synthetic stand-in policy. Move the read-only release directory to ~/.local/share/brokkr-0.17.0 in evals/src/binds.rs and .brokkr/recipes/eval/bundle.json together. Audit evals/tests/common/paid.rs, baseline.rs and wrappers_launch/ including the stand-in banner, capabilities, path and mount cases. Classify each old occurrence by ownership. Historical journal export versions in evals/tests/recipe.rs and evals/scripts/journal-facts.sh are evidence about the exporter.
- Exercise evals/src/artifacts.rs, usage, report and baseline through their normal read and resume paths. Start with fixed old-generation inputs independent of the current pin, including the old executable digest and literal version. Freeze the resulting expected contract binding, product coordinates and usage. Assemble a valid scored leaf with matching manifest and companion, read without the historical executable or private selection, then vary only the companion or resume binding in the negative cases.
- Compare evals/src/driver.rs and its stand-ins against hello/capabilities (driver, version, supports), start/accepted, matching effect and attempt, transcript checkpoint data (kind, locator, home), repeated descriptor, family finish and one terminal result. The finishes are claude-code-session-finished, codex-session-finished and deepseek-harness-session-finished. Inspect the existing usage final-step and descriptor consumers. No grammar change is indicated. Document the comparison and any demonstrated field change at its owning decoder. Preserve bounded frames, timeouts and identity checks.
- Include both December 5 files directly in evals/src/transcript/nested_tests.rs and feed their bytes and observed finish into nested::session. Retain the December 4 replays and ordinary route tests in wrappers_launch/transcripts.rs. Keep the empty admission test on the current launch version so it catches accidental activation.
- In wrappers_launch/real_driver.rs extend the ignored Linux x86_64 run where feasible. Observe validated checkpoints from the digest-verified driver using the wrapper's actual cleared environment, flags, cwd and start inputs. If a separate exchange is needed, capture those inputs in the test and replay them over inert CLIs with synthetic auth and a fresh result inside the work directory. Compare descriptor home by components with the fresh trial HOME plus .claude/projects, .codex or .dsh respectively. Count only families whose descriptor was observed. If a descriptor cannot be obtained, document the concrete limitation. Require no production tracing switch.
- Update evals/wrappers.md and evals/README.md including launch, mounts, proof table, transcript status and ignored-test instructions. Give the nested Codex example an admitted workspace-write sandbox. Replace the stale combined pin-and-admission instructions. Append a dated implementation record to docs/decisions/0145-nested-session-locators.md preserving the accepted text verbatim.

## Constitution check and quickstart

Use the already staged release only. From evals/ run the ordinary locked suite against the candidate swarmail binary. For the optional offline release proof on Linux x86_64 run:

```sh
EVAL_BROKKR_DRIVER=/abs/brokkr-v0.17.0/brokkr SWARMAIL_BIN=/abs/swarmail cargo test --locked --test wrappers real_driver -- --ignored
```

The design requires no live session, download, network request, new dependency or stress run. Any load proof is bounded to eight workers and ten minutes. The eval recipe bind is the only recipe change. Keep the delivery engine pin, tooling-patches, .github/, scripts/, license policy, and frozen mail contracts intact. Run the house gate inventory on the candidate and distinguish unavailable checks from passes.

## Risks

- An indiscriminate replacement can corrupt historical evidence or leave the read-only recipe mounting the retired release. Audit old literals by owner and compare host and recipe mount tests.
- A path can identify two different executables over time. Exercise a resume with the original path and a changed digest before any grant is spent.
- A clean file or a plausible locator from another trial can overstate completion or attribution. Require the validated finish for parser completion, isolate homes, and exercise the empty production admission table even after offline replay succeeds.
- An absent staged executable can silently turn an ignored test into an apparent proof. Record the invocation and its actual outcome separately from the ordinary suite. A validated home claim from an inert run still leaves actual paid session-file placement open for each family.
