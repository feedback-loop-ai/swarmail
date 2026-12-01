# Implement the Codex pin change

## Technical context and research

The standalone Rust workspace under `evals/` owns both launch and evidence validation. In `src/provenance.rs` the same approval predicate currently governs paid CLI identity validation and nested surface reconstruction. In `src/usage.rs` it also selects nested rows for companion handling. Removing a name from approval alone can reject a valid row or silently omit its tokens.

## Data model and contracts

Adopt simplicity's single live Codex entry in `WrapperProfile::APPROVED` and existing direct/via mapping and probe. Keep the two 0.166.0 variants as distinct serializable identities. Use a narrowly scoped historical eligibility predicate for CLI binding, driver surface construction/admission and nested companion selection. Preserve the journal route and existing restrictions for older profiles. Reuse schema-2 rows, digest-bound metadata and the existing companion format.

Adopt robustness's explicit public admission check and fixed pre-change fixtures. Private selection and via-route approval alone leave a public direct declaration with plain argv admissible. Refuse the retired pair at fresh request admission while preserving the behavior of unrelated unprofiled and older callers. Keep launch approval out of historical validation. Fixed fixture bytes cost maintenance but catch a changed descriptor that a reader and fixture generator might otherwise agree on. Reject a second live pin, version aliases and evidence migration because each would obscure which executable a new or retained row identifies. The server failure scenarios in the robustness position exercise independent mail guarantees and require no server changes here.

## Project structure and implementation

- Extend the finite profile mappings in `evals/src/provenance.rs`. Update `evals/src/wrappers.rs`, the runner admission path in `evals/src/main.rs` and `evals/src/runner.rs`, and `evals/agents-baseline.json`. Use existing identity, banner, driver and per-trial Git checks.
- Apply historical eligibility at `CliIdentity::validate`, `ToolSurface::declared_class`, `ToolSurface::admitted` and `usage::nested_profile`. Exercise results, artifacts, paid resume and reporting through their existing entry points. Update active fixtures in `evals/tests/common/paid.rs`, `evals/tests/wrappers_launch/` and `evals/src/usage/tests.rs`.
- Update living launch instructions in `evals/README.md`, `evals/wrappers.md` and the launch requirement in `specs/nested-driver-usage/spec.md`. Classify remaining old-pin matches individually. Preserve the dated work-directory reproduction.
- During implementation append the 2026-12-01 addendum to `docs/decisions/0137-paid-baseline.md`. Quote “I'd use the 0.172.0, no point to go 6 versions back”. Record that on 2026-12-01 a nested gpt-6.1-sol session through the brokkr v0.15.2 Codex driver with codex-cli 0.172.0 in an empty Git work directory with `codex-code-mode-host` beside the executable succeeded and reported input and output tokens. State that new launches use only 0.172.0 and historical rows retain their original identities, surfaces and usage checks.

## Constitution check and quickstart

Use existing dependencies and inert wrapper equipment. The design requires no production mail, scoring, sandbox or lockfile changes. Build the candidate with `cargo build --locked --bin swarmail`, resolve its executable from Cargo's artifact record, then run the locked eval tests from `evals/` with SWARMAIL_BIN set to that path. Verification runs the complete [house gate inventory](../../docs/house-rules.md#gates--part-of-every-change).

## Risks

A blanket rename breaks old JSON and hash-bound metadata. Read fixed pre-change rows and leaves with the actual readers and compare totals. An overly broad historical predicate could accept new claims for 0.164.0 or reopen launch for 0.166.0. Test those boundaries independently. A passing banner alone cannot identify executable bytes. Retain the native binary digest refusal on both routes. The observed session covers one installation and model. Keep the evidence dated and exercise other contract paths offline.
