# Nested transcript placement for issue #426

**Disposition, 2026-12-07. Hold all three listings.** Decision 0145's acceptance calls for each family's private HOME placement under the eval wrapper. The wrapper guide specifies the object of that proof as “the file its driver names.” [Accepted decision 0145](../../docs/decisions/0145-nested-session-locators.md) · [Wrapper guide](../../evals/wrappers.md)

## Judgment on the receipt

The December 6 dispatcher observed one session file in each of 30 private trial homes, ten per family. At first sighting the pinned family driver was live in the corresponding work directory. Every dsh session also had a lock. The observer recorded paths, sizes and times. The offline replay observed each descriptor home using the same release and the wrapper environment. The paid driver's checkpoint was never captured. [Receipt](../trial-transcripts/placement-proof-2026-12-06/README.md) · [Live observations](../trial-transcripts/placement-proof-2026-12-06/placement-observations.tsv) · [Offline release output](../trial-transcripts/placement-proof-2026-12-06/offline-home-proof.txt)

| Candidate on driver 0.17.0 | On-disk proof and observed finish | Placement recorded Dec 6 | Missing match from the same live wrapper trial |
|---|---|---|---|
| Claude Code 2.1.329 | Both Dec 5, exit 0. The Dec 4 file used 2.1.336. | One UUID leaf under the Claude projects root | The paid claude-session descriptor's home and UUID identify that projects file. |
| codex-cli 0.172.0 | Both Dec 4, completed rollout | One dated rollout under the Codex sessions tree | The paid codex-thread descriptor's home and thread UUID identify that rollout. |
| dsh 0.2.2-rc.1 | File Dec 4 and 5, exit 0 and succeeded Dec 5 | One v4 leaf in the trial's seat directory | The paid dsh-session descriptor's home and relative seat locator identify the tree containing that v4 file. |

The file and finish records are per pin. [December 4 proof](../trial-transcripts/driver-proof-2026-12-04/README.md) · [December 5 proof](../trial-transcripts/driver-proof-2026-12-05/README.md)

Adopt robustness's finding that physical placement is established for every family. Reject its conclusion that this suffices to list a pair. A driver could have emitted a different UUID or seat while every observation in the receipt stayed identical. Adopt simplicity's hold and its single-table implementation boundary. This costs nested diagnostics until the missing correlation is recorded or the operator clarifies the requirement. The receipt and existing inert tests can still settle the lock-file and historical-read questions offline.

## Acceptance Criteria

1. The shipped membership of `transcript::nested::NESTED_LIVE_PROVED` is empty on this evidence. Each of the three retained routes runs without a transcript switch and records `source_unsupported` on all four components after an observed exit. Caller-supplied switches refuse. Tests distinguish exact synthetic admission from a direct or superseded profile, an unlisted pair and another driver version.
2. Refused and ambiguous locators yield zero projected events. Reads require a nonce-authorized locator from the validated exchange, after group cleanup and before scratch disposal. The private HOME walk, singleton discovery, no-follow opens, singly linked regular leaf, 4 MiB cap plus one overflow witness, and frame, depth, event, in-flight and trial budgets apply.
3. Given distinct synthetic bytes in adjacent dsh `session.lock` and `session.v4.jsonl`, the confined read yields exactly the v4 bytes. With only the lock it yields absence. A second candidate session directory still refuses.
4. A shape-only pre-admission 0.17.0 paid via-brokkr row of the December 6 kind verifies and reports under its original binding. Its completed `via_brokkr_driver` usage contributes the recorded counts. Its metadata-bound transcript leaf retains zero events and four `source_unsupported` reasons. Readback and reporting preserve the stored bytes. The historical 0.15.2 proof continues to pass.
5. Listing a pair changes neither the paid product ID nor the nested contract identity. Fixed product inputs and family selections reproduce their pre-listing identifiers. Historical rows receive no retroactive transcript or new launch entitlement.
6. Both eval guides record physical placement on December 6 and the missing match per family. The wrappers table and “What remains, per family” cite the receipt and state its checkpoint limit in one sentence. A dated factual addendum to 0145 records zero listings and the evidence above, preserving its acceptance and earlier text. The wrapper guide and PR state that no paid session has run with a pair admitted. The first retained nested transcript awaits the next approved paid run **with a listed pair**. That run is live acceptance. The PR states that the operator decides whether and when to merge.

Any later listing requires its own reviewed exact pair and the existing validated read path. If activation requires changing a reader, parser, bound, budget, traversal rule, wrapper grammar or result schema, stop and identify that requirement. This specification applies the existing ruling. [0143](../../docs/decisions/0143-trial-transcripts.md) · [0145](../../docs/decisions/0145-nested-session-locators.md)
