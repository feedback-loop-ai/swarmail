//! The publication of protocol v3's admitted collection of 2026-12-07
//! (#491, part of #349): the write-up `docs/evals/v3-2026-12-07.md` and its
//! cell appendix `docs/evals/v3-2026-12-07-cells.md` are one deterministic
//! derivation from the committed evidence under `docs/evals/v3-2026-12-07/`
//! and the frozen protocol v3, and the evidence is the staged bytes.
//! File-only: no server, no child process, no network, no raw samples.

#[path = "v3_publication/cells.rs"]
mod cells;
#[path = "v3_publication/derive.rs"]
mod derive;
#[path = "v3_publication/evidence.rs"]
mod evidence;
#[path = "publication_support/inventory.rs"]
mod inventory;
#[path = "v3_publication/limits.rs"]
mod limits;
#[path = "publication_support/markdown.rs"]
mod markdown;
#[path = "publication_support/numbers.rs"]
mod numbers;
#[path = "v3_publication/page.rs"]
mod page;
#[path = "v3_publication/proofs.rs"]
mod proofs;
#[path = "v3_publication/sections.rs"]
mod sections;
