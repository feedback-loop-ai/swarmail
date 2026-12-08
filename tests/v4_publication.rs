//! The publication of protocol v4's admitted collection of 2026-12-06
//! (#487; story E of accepted decision 0132, §12 and §13): the write-up
//! `docs/evals/v4-2026-12-06.md` and its cell appendix
//! `docs/evals/v4-2026-12-06-cells.md` are one deterministic derivation from
//! the committed evidence under `docs/evals/v4-2026-12-06/`, and the
//! evidence is the staged bytes. The README lead and the landing page's
//! comparison block (accepted decision 0146, #490) are the same derivation's
//! cells, compared whole. File-only: no server, no child process, no
//! network, no raw samples.

#[path = "v4_publication/cells.rs"]
mod cells;
#[path = "v4_publication/derive.rs"]
mod derive;
#[path = "v4_publication/evidence.rs"]
mod evidence;
#[path = "publication_support/inventory.rs"]
mod inventory;
#[path = "v4_publication/lead.rs"]
mod lead;
#[path = "v4_publication/lead_proofs.rs"]
mod lead_proofs;
#[path = "publication_support/markdown.rs"]
mod markdown;
#[path = "publication_support/numbers.rs"]
mod numbers;
#[path = "v4_publication/page.rs"]
mod page;
#[path = "v4_publication/page_sections.rs"]
mod page_sections;
#[path = "v4_publication/proofs.rs"]
mod proofs;
#[path = "v4_publication/render.rs"]
mod render;
#[path = "v4_publication/sections.rs"]
mod sections;
