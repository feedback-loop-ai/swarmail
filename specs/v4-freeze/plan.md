# Implementation plan for #436

## Technical context and constitution check

The Rust benchmark driver already verifies document hashes, collection readiness and launch specifications. The shell wrapper already supplies the active paths. Promote the data and exercise those entry points. Accepted 0132 defines the contract and the operator has decided the two cells. Append a record to that decision during implementation. No further proposed ruling is necessary. Store-before-250, subscribe-before-check, oldest-only pruning and ingest-time extraction (0001–0003, 0005) remain outside the change.

## Research and panel rulings

- Adopt simplicity's in-place promotion. Robustness calls for an archive move, but both requested history files already match their active counterparts byte for byte. Reuse them and bind tests there. Rewriting history adds the risk of losing a byte-level pin without adding evidence.
- Adopt robustness's two entry-point proofs and row-by-row ledger. Accept the cost of maintaining a historical preflight test and 22 named outcomes. A digest alone cannot detect resolving source documents relative to the wrong directory. Use simplicity's existing driver refusal as the safe boundary for that test. The wrapper's dry-run establishes v4 command generation separately.
- Keep the receipt at its staged location. Reconcile it once to the README and logs. A permanent receipt generator or golden test over loads, process IDs and timings would assign reproducibility to observations of a shared host. Historical attributions in the lock carry evidence of staging and survive the path migration.
- Keep the existing driver CLI. Its check takes explicit document paths. The flag-free selection requirement belongs to the wrapper. An alias for the draft, a new default in the driver or changes to product behavior would expand the interface without proving the requested routes.

## Evidence and data model

Use receipt commit `57e09d7e` as the fixed anchor even after new design and implementation commits. Its parent tree matches the receipt and its diff consists exclusively of additions under the receipt directory. Compare the README's eight native cases (the strengthened MailHog read is among them), four MCP, one 100k fill, five testexec and four mutation cases to the rows and individual logs. Check each test name, outcome, exit, pass count and first load-average value on both sides. The source-build native and bridged logs explicitly record the fill shortfall. No rerun or main commit identity is needed.

Under `docs/evals/sources/`, use the evidence in each product's directory:

| Product | Evidence for the operator's answer |
|---|---|
| mailslurper-source-build | Match observe-a1 in `mailslurper-observe-06-list-before.txt` to `mailslurper-observe-04-smtp-deliveries.txt` and `mailslurper-observe-09-get-messageraw.txt`. The 269-octet delivery has its own header block. The 37-byte HTTP 200 text/html payload has two body lines, each CRLF rewritten as CR plus literal `<br />`. HTTP response headers are separate. Cite observe-09 in the cell. |
| mailslurper | `mailslurper-official-failure.txt` records the CGO-disabled SQLite startup failure. In the release sources, `mailslurper-setup-services-listener.go` registers GET, `mailslurper-service-controller.go` passes the database result to context.HTML, and `mailslurper-pkg-s-q-lite-storage.go` scans several fields and returns body. Cite the storage file in the release cell. HTTP behavior of the release was unobserved. |
| mailhog | `mailhog-apiv1.md` documents the complete-message download. `mailhog-server-api-v1.go` emits headers, a blank line and body as message/rfc822. Reconstructed headers support the whole-message finding without an octet-identity claim. |
| alkemio-mailslurper | #432's observe-07 JSON has a decoded body and null Message, observe-08 returns rendered HTML body and observe-09 gives 404 for the known id. This precedent concerns absence of a whole-message representation. The HTTP outcome differs from the source build's 200. |

## Project structure and contracts

1. In `docs/evals/`, verify `history/2026-11-07-protocol.v3.json` against active v3 (SHA-256 `229babaac849ae832ecb1a9f8ec742c970d0f36edc9d26d4ff9bb9c3c0d7224e`) and `history/2026-11-07-sources.lock.v4.json` against active v4 lock (`ed201599dd57441cbcf0c7e66e7c82a56dd217ef683b7bf4e72ae7ce9d3a04b1`). Promote `draft/protocol.v4.json` with the five permitted field edits in the spec. Describe the enforced budget, cost, API, waits and test execution in change_reason. Promote `draft/sources.lock.v5.json` intact (SHA-256 `814495a76aafdea4f4f54fd3d7b8747273661bc6f27651c2fe34b01365f4e950`). Compute the protocol pin after the last edit.
2. Audit both draft-path readers and current active-path readers. Start at `tests/mail_compare.rs`, its `v4`, `eight_targets`, `api_section`, `suite_section` and `waits` modules, and `evals/tests/{apibench_repairs,testexec,comparison,competitor}.rs`. Bind version-specific fixtures to history and current checks to active bytes. Preserve validation of budget, sections, lock documents, client digests, wait methods, capabilities, plan and mixed-pair refusals. Use an authored unresolved entry for the refusal and the smoke fixture for genuine draft behavior. For missing-document refusal, put a lock in an isolated directory. The active readiness assertion consumes the exact checked-in pair without preparing a synthetic ready state.
3. Exercise v3 through the driver with the history pair and explicit documents root, first with check, then through `run --mode collect` preflight using valid run id, all required bin/runtime mappings, scratch path and an already-existing output directory. In `benches/mail_compare.rs::prepare_for` that precise output refusal follows load, readiness and launch-spec validation. Assert the exact refusal and untouched scratch. Use the real preparation path in a regression test. Do not run onward or change the seal bound.
4. In `scripts/compare-mail.sh` remove only the obsolete suffix advising draft overrides from the version diagnostic at baseline line 505. Preserve the refusal and test it with explicit v3. In `docs/evals/README.md` update live commands, link the receipt, record the 22 rows and both hashes, and show both history paths with the v3 documents override. Preserve dated accounts. Review `docs/guide/benchmarks.md` for current pointers. Append a single dated addendum with separately attributed ruling and freeze record to 0132. Extend the existing prefix checks in `tests/mail_compare/v4.rs` to include all 67,626 pre-#436 bytes (SHA-256 `c353f210f9cd480f7b134702343c2a8b2d1723b96fade719846aa9f0be8a556f`).

## Quickstart

Build the driver with `cargo bench --locked --no-run --bench mail_compare --message-format=json` and select its executable from Cargo's artifact record. Run its `check --protocol docs/evals/protocol.json --sources docs/evals/sources.lock.json`. Check historical v3 with the two dated history files and `--documents docs/evals`. For wrapper verification, add `--dry-run` to the following command. The README must also give the command exactly as a future collection invocation on clean committed main:

```sh
scripts/compare-mail.sh collect-v4 --output /path/to/new-output \
  --bin mailpit=/path/to/mailpit --bin mailhog=/path/to/mailhog \
  --bin mailslurper-source-build=/path/to/source-built-mailslurper \
  --bin smtp4dev=/path/to/smtp4dev --bin inbucket=/path/to/inbucket \
  --bin greenmail=/path/to/greenmail --runtime greenmail=/path/to/jre \
  --bin alkemio-mailslurper=/path/to/alkemio-mailslurper --runtime alkemio-mailslurper=/path/to/musl
```

## Risks

- A historical filename in provenance can look like a stale reader. Trace how each reference is used, preserve lock bytes, and run default and historical document verification against their actual roots.
- A green test can hide a readiness or coordinate regression if it edits the fixture before checking it. Pin raw bytes, assert the unmodified active pair is admitted and compare the wrapper's full ordered dry-run plan.
- A short fill can be mistaken for successful API timing. Keep both qualified passes visibly distinct in the README and give the separate mutation proof its own row. Preserve publication restrictions verbatim.
- Stop on evidence failure or a required change to client code, measured behavior, capability statuses or the plan. Use the offline house gates under the issue limits. Report a blocked gate precisely. The full collection, host reruns and CI-owned proofs cannot be substituted for local verification.
