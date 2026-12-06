# Implementation plan for #432

## Technical context and constitution check

The Rust benchmark already owns MailSlurper request construction, pagination, mutation verification and suite policy. The standalone eval workspace executes suite flows. Apply 0132 §§6–10 to those existing entry points. This is a factual addition to a draft under an accepted decision. Append a record during implementation. No new ruling or dependency is required. Swarmail's insert, watcher registration, oldest-only pruning and ingest extraction stay outside the implementation.

## Research and panel disposition

Adopt simplicity's one-client implementation and its decision to omit redundant count replies. The complete listings supply both identities and totals. Adopt robustness's source-build step 06 as well as steps 04 and 09. Keeping the extra listing costs one locked document and independently connects the delivered subject to the server-chosen ID. Adopt its bad-reply, incomplete-page, quiescence and loader-refusal tests at the existing owners. Reject a second pager, capture replayer or a broader SMTP/TLS resilience project. Those would add maintenance without proving an additional #432 claim.

Both positions reject the manifest's inference that only the manual handler can remove mail. The binary inventory names three DeleteMailsAfterDate implementations, but does not show callers or inline storage operations. The entry-point source is a sibling image member without build attestation. The complete Configuration layout does not expose loader logic. Keeping one freeze blocker costs a later binary-bound inspection of flag registrations, decoding/defaults and automatic deletion paths. Declaring an uncapped store now could admit an invalid comparison at larger fills.

## Project structure, evidence and data model

Use the existing target, document, citation, capability and unresolved-entry formats. Starting at docs/evals/draft/captures-2026-12-06-alkemio, check the selected files against MANIFEST.md. Preserve the following byte-for-byte under docs/evals/sources/<target>/ and use final target-relative document names wherever cited. Prefix observation basenames by target if needed for unambiguous citation lookup.

| Consuming pin | Captures to retain | Where cited |
|---|---|---|
| alkemio-mailslurper | binary/binary-types.txt, binary/binary-functions.txt, image/alkemio-mailslurper.go, image/alkemio-setup-config.go, image/alkemio-setup-database.go | retention record and open item |
| alkemio-mailslurper | observation/binaries.sha256, config.rendered.json and steps 02, 03, 04, 06, 10, 12 from observation/ | executable/loader, scratch SQLite configuration, all four options, fresh list, inputs, whole prestate, request and whole poststate for clear |
| alkemio-mailslurper | observation/07-get-by-id.txt, 08-get-message.txt, 09-get-messageraw.txt | documented-surface negative, compared against steps 04 and 06 and existing Alkemio route files |
| mailslurper-source-build | observation/binaries.sha256 and steps 04, 06, 09 | inherited operator item and README, alongside existing source citations |

In draft/sources.lock.v5.json use image attribution naming the digest-pinned image and original member for the Go sources. Use supplied records for the two readelf extracts and dispatcher capture files, giving supply path, file SHA-256, full executable SHA-256, date and the actual origin of each file. The checksum list is host output, the config and SMTP inputs describe the run, and the HTTP replies are historical transcripts. Preserve the supplied placeholder substitutions and line endings. Verify archived document integrity and relationships within the run. Remove the capture staging tree once all references resolve to the permanent pins.

## Contracts and implementation owners

- In benches/mail_compare/clients/mailslurper.rs publish fork-specific clear citations (listener/controller plus its own observation) and ClearScope::All. Keep the source-build citations target-specific. Reuse clients/mod.rs dispatch and the existing status/decimal parser, deadlines and spend accounting. Leave by-id deletion and MCP capability as recorded.
- Exercise benches/mail_compare/api.rs and api_chunk.rs through the native measured path. Keep the destructive window limited to the call, with all_ids paging afterward inside the chunk deadline. Preserve the verified empty, retained-mail and unverifiable outcomes. Extend tests/mail_compare/api_section.rs at the wire fixture, destructive-cell fixture and ignored mutation harness.
- Exercise suite::Policy::of in benches/mail_compare/suite.rs and its execution through tests/mail_compare/suite_section.rs and evals/tests/testexec.rs. Reuse the scripted shared-store fixture to observe actual calls at 1, 8 and 32. Correct any stale Alkemio-unavailable expectation.
- Extend mutation_real with Alkemio, reusing pinned_args and hold's checked runtime-member launch. Require MAIL_COMPARE_BIN, MAIL_COMPARE_ALKEMIO_MAILSLURPER and MAIL_COMPARE_MUSL (runtime root containing lib/ld-musl-x86_64.so.1). Check both digests before target execution. Use the existing bounded visibility wait, whole-store checks, hold exit and teardown receipts. Document one run_one invocation for api_section::mutation_real_alkemio_mailslurper_clear in the final-head dispatcher ledger.
- Update docs/evals/draft/protocol.v4.json, docs/evals/README.md and the dated #432 record appended to docs/decisions/0132-mail-comparison-protocol-v4.md together. Replace superseded present-tense claims throughout the README. Preserve the existing hash tests in tests/mail_compare/v4.rs, bound the #431 follow-up assertions to their own section, and hash the full prefix before the new heading against d003f4546d12404f12ac39fe956519a7bd5bdc86a6928ae665600fa396aa2249. Extend citation checks to the new file types and owning target. Keep the freeze refusals independently testable with a remaining unresolved item and with a not_inspected capability.

## Risks

| Failure | Mitigation and observable result |
|---|---|
| A plausible count masks partial deletion or paging truncation | Return 200/3 from a fixture retaining only Bob, then fail a subsequent page in a separate case. Neither produces successful latency. |
| A parallel clear erases another worker's accepted message | Observe call order and count through worker settlement, including the existing undrained-worker failure. |
| Source or runtime bytes from a different product appear authoritative | Resolve each document under the consuming pin and match executable and loader receipts to v5. Keep the inherited ruling open. |
| A test mistakes capture integrity for repeatability | Hash the preserved bytes. Compare subjects, IDs and responses within the archived run. The real proof uses the IDs it receives in its own run. |
| Draft changes affect active v3 or silently permit a freeze | Compare protected paths to the starting tree, exercise active v3 validation and test each draft freeze refusal independently. |

## Offline quickstart

Use the non-ignored mail_compare integration suite, including api_section and v4, and the eval testexec fixtures. Build the locked benchmark without running it. Run the house gate inventory and intake's verification commands within the stated bounds, with offline Cargo, bounded jobs/test threads and the candidate swarmail executable from Cargo's build artifact record for evals. Leave real execution of the ignored proof and all other final-head host proofs to separate dispatcher invocations. These gates assess implementation. The design sequence checks this three-file commit with design-check.sh.
