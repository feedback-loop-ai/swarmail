# Derive and verify the dated publication

## Technical context and research

Follow the v3 and v4 publication suites for complete-page byte equality. Their inventory helper reads a flat inventory with annotations. December 1 has a recursive sha256sum listing, so reuse the digest and repository-root helpers and parse this listing in the dated test. The report CLI has a task-by-agent view and emits structured accounting on stdout. Its combined token field loses the split between input and output. A second check limited to that field could pass with those columns reversed. [Harness accounting](../../evals/README.md)

## Panel rulings

Adopt robustness's full retention. Simplicity's omission would save 130 files and 151,587 bytes in the checkout, but would require a permanent exception for the control leaves and prevent checking the free controls from the same complete inventory. Accept that storage cost. Keep robustness's reconciliation of failed attempts to rerun slots. Adopt simplicity's single page and narrow renderer. Give validation of metadata, session assignments and unique driver attempt ownership to the existing harness reader. Duplicating its full retained-trial parser in the root suite would create a second contract to maintain. Keep the independent arithmetic check in the eval workspace, where the actual report implementation is available.

## Project structure, data model and contracts

- In `tests/tokens_publication.rs` use `tests/publication_support/inventory.rs` and `markdown.rs`. Pin the inventory digest before trusting its contents. Compare unique relative paths with the regular-file tree in both directions, excluding just SHA256SUMS itself. Reject duplicate names, traversal and links. Verify payload lengths in aggregate and every listed hash. The immutable input root is `docs/evals/reference-2026-12-01/`. Historical report.json stays a receipt.
- Read the manifest and assert the designated product and cohort. Map each paid.jsonl row to a unique (task, model, repetition) and trial ID. Match it to its leaf result, slot, profile and bound usage. Reconcile all 104 paid attempt directories with attempt records and all 488 leaves. Match the eight remaining harness errors to their model, causes and eventual scored slots. Keep 32 free controls outside the accounting. Use the manifest order for the page and stable scored-row order for sums.
- Sum typed usage per field first across sessions (three for inbox-isolation), then across scored trials in the group. Apply the harness's exact count ceiling of 9,007,199,254,740,991, checked input-plus-output, finite USD and pass denominator rules. Render available counts as integers, ratios to four decimal places (exact for the observed denominators), USD to six decimals after accumulation. Keep group reasons such as missing_required_count separate from leaf reasons such as field_absent. Verify the display retains positive measured costs.
- Render the opening, method, adjacent limits, provenance, both tables and reproduction instructions into one string and compare it with the dated file using markdown::same. Write the operator and dispatcher quotations only after reading the issue record. Keep the dated page as the sole editorial output.
- Extend `evals/tests/report.rs` to invoke its built CLI on the committed paths with a fresh temporary page destination. Parse JSON stdout and check the emitted accounting page. Compare all 96 keyed nested_usage groups with the committed table at display precision. Use artifacts::companions and Companion::totals for the split input and output at both levels, and usage::summarize on six model-wide row sets for all remaining model fields. Require exact key sets, denominators, units and typed reasons. Compare by column name. Keep the witness independent of the root calculation.
- Update the three documentation records named in criterion 7. Preserve the previous text and decision status. The publication changes no ruling or public API.

## Quickstart

Run from the checkout root with a built swarmail-evals on PATH. The CLI writes its task-by-model page and prints JSON. The root suite derives the complete dated publication, including the pooled model table.

```sh
out=$(mktemp -d)
evidence=docs/evals/reference-2026-12-01
swarmail-evals report --input "$evidence/paid.jsonl" --usage-from "$evidence/paid" --page "$out/accounting.md"
cargo test --locked --test tokens_publication
cargo test --manifest-path evals/Cargo.toml --locked --test report token_reference
```

## Constitution check

All implementation lives in tests and documentation. No production mail path, accounting contract, dependency, lockfile or coverage exclusion changes. Verify the final delivery with the full house gate inventory, including the separately locked eval workspace against the candidate binary and the CI-owned proofs. [House rules](../../docs/house-rules.md#gates--part-of-every-change)

## Risks

- The issue threads are missing locally. The journal's resolved intake supplies the framing. Obtain the issue texts within the worktree and compare both attributions to #500 before publishing. Keep the publication pending if the words cannot be verified.
- A complete-looking 480-row table can conceal a repeated slot, a missed session or a replacement counted twice. Check the exact grid and use the harness's real companion reader to validate the scored leaves.
- A copied report or shared arithmetic bug could make two pages agree. Exercise the live offline report path and check split columns, gaps and denominators independently. Use disposable fixtures for refusal proofs. Preserve the staged evidence throughout.

## Dated note, 2026-12-08 (review)

The panel ruling above gives validation of metadata, session assignments and unique driver-attempt ownership to the existing harness reader, to avoid a second contract. The root suite as delivered checks those too: it binds every scored row to its leaf, its metadata digests and its usage companion before the page uses the row. Review named the difference. It is kept, for two reasons: the root crate cannot call the harness, so without these checks the page would rest on rows it had not bound to their leaves; and the eval-workspace witness still validates the same leaves with the harness's own reader and shares no arithmetic with the root suite. The cost the ruling named stands: two readers of the leaf format must be kept in step, and a change to that format has to be made in both.
