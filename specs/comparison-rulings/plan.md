# Publish the two rulings from the existing records

## Technical context and research

The local intake result under `.brokkr/state/results/` supplies the framing normally found under `.brokkr/state/tasks/`, which was absent. The task supplies the dispatcher and operator quotations and the texts of the selected options. Full issue threads were unavailable to this seat. Identify the declined options by number and attribute the dispatcher's earlier reading of per-test failures as the publication already does.

Adopt the simplicity position on ownership. The existing Rust publication tests own the prose, derive their tables from committed files and save mismatches. Reuse their renderers and shared inventory, Markdown and number formatting. Reject a ruling registry or repository-wide word ban. Two local descriptions will need checking on future edits, but historical quotations and connection-state labels remain readable.

Adopt the robustness position on proof. A renderer and a committed page can both acquire the same wrong number. In addition to byte equality, compare the publication diff with the pre-change tree. Retain the section-local ordering proof and protect the complete 0132 prefix. This costs a digest and a second comparison. Reject a lead that generalizes sealing failure to any listing anomaly. Use the spec's short factual sentence and leave the detailed conditions in the reports. Readers seeking those conditions follow the existing page links.

## Constitution and data contracts

[Decision 0091 §§6–7](../../docs/decisions/0091-fair-mail-comparison.md) preserves the incomplete prefix, single cleanup owner, admission after cleanup and publication of actual losses and denominators. The data model is the existing manifest and report for each run. Each publication uses its own run and protocol. This change consumes the same bytes through the same file-only tests. The SMTP/store, await, pruning and ingest guarantees, dependency tree and coverage denominator are outside the edit. The record and publication checks supplement the [house gates](../../docs/house-rules.md#gates--part-of-every-change).

## Project structure and implementation

1. Append to `docs/decisions/0132-mail-comparison-protocol-v4.md`. In `tests/mail_compare/v4.rs`, end the #491 slice at the new heading and rename its last-section test to reflect its historical role. Preserve its sentence checks and the digest chain through #437 and #487. At the new boundary check the 81,111-byte prefix and SHA-256 `97480a059f2db35b83d8d77f8bbfbf02d98afdc0af32835138108376001e3abd`. Follow the existing separator convention so the prefix includes the old final newline. Count the new heading once, verify the quoted choices and rejected option numbers in its body, and check through EOF for a later heading.
2. In `tests/v4_publication/page.rs` revise the status in HARNESS_HEAD. In `page_sections.rs` and `cells.rs` revise the operator table qualification and appendix. In `proofs.rs` test the actual test-execution section, its item 1 and both measured MailSlurper rows before the first parallelism table. Check the general limits and appendix independently. Update the source-needle comment to describe the actual ruling. Option 1 moved no measured source line, so every source assertion still applies.
3. In `tests/v3_publication/limits.rs` revise the limits list and Listings discussion. Update the umbrella qualification in `cells.rs` and status assertions in `proofs.rs`. Preserve the distinction between the artifact bound and what the listing and wait observations establish. Keep the tests for zero unexpected visible and duplicates across the 336 send cells.
4. Append to `docs/decisions/0146-v4-readme-claim.md` and replace the single shared outro sentence in `tests/v4_publication/lead.rs`. In `lead_proofs.rs` check the same sentence in the dated note and both rendered copies, the real status word, block placement, links and existing damage cases. Keep the lead derivation's status lookup.
5. Use the mismatch files to refresh `docs/evals/v4-2026-12-06.md`, `v4-2026-12-06-cells.md`, `v3-2026-12-07.md` and `v3-2026-12-07-cells.md` in that directory. Use the derived Markdown and HTML blocks inside their existing markers in `README.md` and `docs/index.html`. Review word diffs against the design commit for all six surfaces, including numbers embedded in prose.
6. Search tracked files for both issues, their URLs and nearby language about pending listings or suite scoring. Annotate `docs/evals/README.md` beside the dated #487, #490 and #491 statuses and artifact-bound explanation. Correct the current 0146 summary in `docs/decisions/README.md` and the comment in `tests/mail_compare/artifact_bound.rs`. Inspect the spec, plan and task references under `specs/artifact-bound/`, `artifact-bound-proofs/`, `v3-publication/`, `v4-publication/` and `v4-readme-claim/`. Add dated pointers where passages still present a choice as pending. Preserve historical constraints on those deliveries.

## Quickstart

Run `cargo test --locked --test mail_compare` for the decision record. Run `cargo test --locked --test v3_publication --test v4_publication --no-fail-fast` to derive pages and leads. Inspect the files the mismatch failures name under `target/tmp/`, install those outputs and rerun both suites and `cargo test --locked --test readme_eval_citations`. Review the baseline diff and run the complete house gate inventory against the final tree.

## Risks

- The previous acceptance and the later instruction share a date. Preserve the acceptance entry verbatim and name the separate dispatcher item in the new notes.
- A global match for the harness explanation could succeed on general limit 6 even if the suite section lost item 1. Restrict the ordering assertion to the rendered test-execution section and retain the independent checks beside the operator table and cells.
- Old source and historical needles contain “open”. Rule for the explicit scope boundary where it conflicts with total text cleanup. Leave `benches/mail_compare/records.rs` untouched and give its “issue #438, open” comment a dated correction by reference in the eval index. The cost is one stale source comment for readers of that excluded file. Record the exception in the delivery summary.
