# Nested placement — implementation record (#426)

2026-12-07. Implements the [spec](spec.md) and [tasks](tasks.md). It lists no
pair and changes no reader, parser, bound, budget, traversal rule, wrapper
grammar or result schema; the only production-source edit is the doc comment
on `transcript::nested::NESTED_LIVE_PROVED`.

## Judgment on the receipt

The [2026-12-06 receipt](../trial-transcripts/placement-proof-2026-12-06/README.md)
records physical placement for all three families: one session file per trial
inside the trial's private HOME, at the reader's layout, with the family's
pinned 0.17.0 driver live in that trial's work directory, and the offline
release proof naming each family's home there. `evals/wrappers.md` asks for a
live session showing that the file *its driver names* lies inside the private
HOME. The paid driver's `transcript` checkpoint was not captured, so for each
family the descriptor-to-file match is missing:

- Claude Code 2.1.329: the paid `claude-session` descriptor's home and session UUID naming the observed projects file.
- codex-cli 0.172.0: the paid `codex-thread` descriptor's home and thread UUID naming the observed rollout.
- dsh 0.2.2-rc.1: the paid `dsh-session` descriptor's home and seat locator naming the tree that holds the observed `session.v4.jsonl`.

No family is met on these words, so no pair is listed. Nothing here argues the
gap closed.

## What changed

| Proof | Where |
|---|---|
| Each candidate pair, listed alone in a synthetic table, admits exactly itself under driver 0.17.0; every superseded via-brokkr profile, every other profile and every other driver version refuse; the shipped table is empty | `evals/src/transcript/nested_tests.rs`, `no_nested_pair_ships_and_a_synthetic_one_admits_exactly_itself` |
| A dsh `session.lock` beside `session.v4.jsonl` is neither refused nor read; a lock alone is absence; a second session directory is ambiguous | `a_dsh_session_lock_beside_its_session_file_is_neither_refused_nor_read` |
| A 2026-12-06-kind row (0.17.0 via-brokkr, that run's contract identity, completed companion, four `source_unsupported` reasons) reads and reports, bytes unchanged | `evals/tests/wrappers_launch/retained.rs`, `an_unadmitted_0_17_0_row_keeps_its_unsupported_transcript_and_reports` |
| The contract identity is the pin recipe alone (no table input), frozen under 0.17.0 | `listing_a_pair_changes_no_contract_identity` |
| The deliverability via-brokkr product id at a portable driver path is frozen at its pre-listing value | `evals/tests/baseline.rs`, `listing_a_nested_pair_changes_no_product_id` |

Records: `evals/wrappers.md` (route table, "Nested session files",
activation, "What remains, per family", the offline home proof's result),
`evals/README.md`, and a dated addendum to decision 0145.

## Pull request text

> Record the 2026-12-06 placement observation for the three nested routes and
> list no pair (#426, part of #391).
>
> The receipt shows each family's session file inside the trial's private HOME
> under the eval wrapper, but not the paid driver's descriptor naming it, so
> on `evals/wrappers.md`'s words no family's third proof is met and
> `NESTED_LIVE_PROVED` stays empty. Missing per family: Claude's
> `claude-session` home and UUID, Codex's `codex-thread` home and thread UUID,
> dsh's `dsh-session` home and seat locator, each matched to the observed file
> in the same live trial. A listing waits for that match or for the operator's
> ruling that the placement observation suffices.
>
> Added offline proofs: exact synthetic admission per candidate pair; the dsh
> `session.lock` sibling; a 2026-12-06-kind retained row; product id and
> contract identity unchanged by listing.
>
> **Not yet shown:** no paid session has run with a nested pair admitted. The
> first retained nested transcript will come from the next approved paid run
> with a listed pair, and that run is the live acceptance of a listing change.
>
> **The operator decides whether and when this merges.** The 0145 addendum
> rules nothing.
