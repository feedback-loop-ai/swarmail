# Nested placement — implementation record (#426)

2026-12-07. Implements the revised [spec](spec.md), [plan](plan.md) and
[tasks](tasks.md) after the review return. The only executable change is the
three rows of `transcript::nested::NESTED_LIVE_PROVED`; no reader, parser,
bound, budget, traversal rule, wrapper grammar or result schema changes.

## Judgment on the receipt

Decision 0145's acceptance names three proofs per family: the pinned on-disk
file proof, the observed finish, and the session file's placement inside the
trial's private HOME under the eval wrapper. The first two were recorded on
2026-12-04 and 2026-12-05. The [2026-12-06 receipt](../trial-transcripts/placement-proof-2026-12-06/README.md)
records the third for all three families: in each of 30 paid trials one
session file lay inside the trial's private HOME at the reader's layout, with
the family's pinned 0.17.0 driver live in that trial's work directory, and the
same release named each family's home there offline under the wrapper's
environment. The receipt did not capture the paid driver's `transcript`
checkpoint; that is its stated limit, and it is no condition 0145 states. The
earlier draft on this branch (2b3ab0e8) held every pair for that
descriptor-to-file match; review returned it, and the revised spec lists all
three. Which file a trial reads is still decided only by that attempt's own
validated locator.

## What changed

| Proof | Where |
|---|---|
| The shipped table equals a literal enumeration of the three pairs; runner (`proved`) and wrapper (`launch_admitted`) lookups admit exactly them; superseded and retired via-brokkr profiles, direct profiles and other driver versions (0.15.2, 0.17.1, 0.18.0) refuse; each pair alone in a synthetic table admits exactly itself | `evals/src/transcript/nested_tests.rs`, `the_three_proved_nested_pairs_ship_and_nothing_else_admits` |
| Each listed pair's direct selection keeps its switch under the shipped lookup; superseded selections refuse | `evals/src/wrappers.rs`, `an_admitted_nested_pair_keeps_the_switch_of_its_direct_selection` |
| Direct and listed nested rows are admitted; superseded via-brokkr rows are not, and keep `source_unsupported` | `evals/src/transcript/capture_tests.rs`, `the_direct_routes_and_the_listed_nested_pairs_are_admitted` |
| Per family, a retained offline trial through the real wrapper and a stand-in driver: the issued switch hands over the locator, the named shape-only file (dsh's beside `session.lock`) projects the three calls and replies, usage stays the checkpoint's | `evals/tests/wrappers_launch/transcripts.rs`, `each_listed_nested_pair_reads_its_named_session_file_and_keeps_its_usage` |
| No locator, a locator whose file was never written: `coverage_unknown`; checkpoint events plus a conflicting locator: `format_unknown`; no event either way | `a_listed_nested_pair_with_no_or_a_conflicting_locator_records_no_event` |
| A caller-set switch on a nested launch of a listed family refuses before the driver (`unissued`, `sink_invalid`) | `a_caller_set_transcript_switch_is_refused_and_forwards_nothing` |
| A listed pair whose exchange names no locator under a checkpoint flood: no event, usage unchanged | `a_flood_of_checkpoint_events_never_reaches_the_transcript_or_costs_usage` |
| A dsh `session.lock` beside `session.v4.jsonl` is neither refused nor read; a lock alone is absence; a second session directory is ambiguous | `a_dsh_session_lock_beside_its_session_file_is_neither_refused_nor_read` (unchanged) |
| A 2026-12-06-kind row, its profile admitted today, still reads and reports with four `source_unsupported` reasons, bytes unchanged | `evals/tests/wrappers_launch/retained.rs`, `an_unadmitted_0_17_0_row_keeps_its_unsupported_transcript_and_reports` |
| With the pairs listed, each contract identity equals the pre-listing recipe; the product id equals its frozen pre-listing value | `listing_a_pair_changes_no_contract_identity`; `evals/tests/baseline.rs`, `listing_a_nested_pair_changes_no_product_id` |

Records: `evals/wrappers.md` (switch, sources, route table, "Nested session
files", activation, identities, retained evidence, "What remains, per
family", "What is not yet shown"), `evals/README.md`, and a dated addendum to
decision 0145 that supersedes the draft's hold.

## Pull request text

> List the three proved nested transcript routes (#426, part of #391).
>
> Decision 0145 admits a nested pair once its family's on-disk file proof,
> observed finish and placement inside the trial's private HOME under the eval
> wrapper are recorded. The first two were recorded on 2026-12-04/05; the
> 2026-12-06 placement receipt records the third for all three families. This
> lists `(Claude2_1_329ViaBrokkr, "0.17.0")`, `(Codex0_172_0ViaBrokkr, "0.17.0")`
> and `(Dsh0_2_2Rc1ViaBrokkr, "0.17.0")` in `NESTED_LIVE_PROVED`, and nothing
> else: no reader, parser, bound, budget, traversal rule, wrapper grammar or
> result schema changes.
>
> The receipt's limit: it was observed from outside the run and did not
> capture the paid driver's `transcript` checkpoint, so which file a trial
> reads is decided by that attempt's own validated locator, never by the
> receipt.
>
> Retained evidence stays as written: rows of the 2026-12-06 kind keep their
> `source_unsupported` leaves, and listing changes no paid product id and no
> contract identity.
>
> **Not yet shown:** no paid session has run with a nested pair admitted. The
> first retained nested transcript will come from the next approved paid run
> with a listed pair, and that run is the live acceptance of this change.
>
> **The operator decides whether and when this merges.** The 0145 addendum
> rules nothing.
