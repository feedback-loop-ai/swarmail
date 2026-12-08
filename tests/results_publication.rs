//! The public results page `docs/results.md` (#506, part of #163): one page
//! for a reader new to the repository, carrying the protocol v4 comparison
//! and the token reference run's by-model figures.
//!
//! The page is split by owner. Its two tables, with the losses and limits
//! derived beside the comparison, are proved where their records are
//! derived: `tests/v4_publication.rs` and `tests/tokens_publication.rs`
//! compare each marked block with their derivation, byte for byte. This
//! suite owns everything around those blocks: the page is the reviewed text
//! of `tests/results_publication/page.md` with the two blocks at its two
//! slots, every number of its prose is bound to the passage of the record
//! its section cites, every command block is the record's own, and every
//! link resolves to a file and to a heading. File-only: no server, no child
//! process, no network.

#[path = "results_publication/claims.rs"]
mod claims;
#[path = "results_publication/links.rs"]
mod links;
#[path = "results_publication/page.rs"]
mod page;
