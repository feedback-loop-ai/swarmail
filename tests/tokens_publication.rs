//! The publication of the token reference run of 2026-12-01 (#500, part of
//! #391 and #163; accepted decision 0136, 2026-12-02 addendum): the page
//! `docs/evals/tokens-2026-12-01.md` is one deterministic derivation from
//! the committed run root under `docs/evals/reference-2026-12-01/`, and the
//! root is the staged bytes its own `SHA256SUMS` lists. The harness's own
//! accounting over the same root is checked against the page in
//! `evals/tests/report.rs` (`token_reference_*`). File-only: no server, no
//! child process, no network.

#[path = "tokens_publication/accounting.rs"]
mod accounting;
#[path = "tokens_publication/evidence.rs"]
mod evidence;
#[path = "publication_support/inventory.rs"]
mod inventory;
#[path = "publication_support/markdown.rs"]
mod markdown;
#[path = "publication_support/numbers.rs"]
mod numbers;
#[path = "tokens_publication/page.rs"]
mod page;
#[path = "tokens_publication/proofs.rs"]
mod proofs;
