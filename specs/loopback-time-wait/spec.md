# Prevent loopback stalls in mail comparison tests

Part of #510, item 4 (launch checklist item 11). The comparison tests must be able to run together on a busy host and still distinguish a store that performed a mutation from one that merely acknowledged it. A loopback connection that spends the cell budget waiting for a handshake makes that distinction unreliable.

On 2026-12-12 the dispatcher reported 73 failures in 7,357 isolated mutation runs at load 50–60 and one failed full-suite run in nine. Delete and clear rows took 3,077, 4,102 or about 5,007 ms. Failures coincided with increases of 55–105 SYN retransmissions per five-second sample. In one probe the loopback TIME_WAIT population reached 215,660. The branch at aa329274 already restores the in-process mutation proof and retains its row diagnostics. The dispatcher's measurements establish the reproduction conditions. They leave the owner of the colliding socket open.

## Acceptance Criteria

1. Before changing fixture behavior, identify the endpoint holding the colliding TIME_WAIT socket. Record fixture identity and listener lifetime, local and peer endpoints, timestamped port-filtered kernel observations, SYN retransmission deltas, load and row timings. If host visibility is restricted, document the restriction and deliberately reproduce the stall with owned endpoints and row evidence. Record any attribution that remains unproved.
2. Remove the demonstrated cause in test fixtures. Account for all fakes reached under connection-heavy load, including the following five tests. Show which produce colliding connections and which experience another producer's stall.
   - `api_section::the_new_mutations_are_exact_only_when_the_store_shows_their_effect`
   - `a_batch_of_one_and_of_sixteen_is_answered_with_one_ordered_array`
   - `a_mailslurper_scan_walks_every_page_of_a_filtered_search_before_it_answers`
   - `api_section::a_fill_a_store_is_still_storing_is_confirmed_once_it_shows_every_message`
   - `api_section::a_fill_that_runs_out_of_time_is_not_reached_and_says_how_far_it_got`
3. A deterministic real-loopback regression fails on the original fixture and passes on the repaired lifecycle. Each named test runs individually and the full suite passes at 16 threads. Preserve every existing check, in-process execution, row diagnostics, request counts and ordering, complete replies, and intentional hangs and refusals.
4. Confine the implementation diff to tests and test fixtures. Preserve protocol v4 clients, dependencies, lockfiles, all deadlines (including the five-second cell deadline), retry behavior and test selection. If a driver change proves necessary, stop and document the requirement in the PR material. The existing public contract and frozen guarantees apply. [Protocol v4](../../docs/decisions/0132-mail-comparison-protocol-v4.md)
5. On the fixed candidate, record zero failures in eight parallel exact mutation loops for 240 s and zero failed full suites at 16 threads alongside eight owned CPU loops for 300 s. During a separate 90 s run of eight exact loops, absolute TcpExtTCPSynRetrans stays flat across five-second samples. Missing counters or a positive delta leave that proof outstanding. Each proof uses at most 32 workers total and ends within ten minutes including cleanup. Only its own processes may be stopped.
6. Supply before and after counts, commands, revisions, host load, endpoint evidence and limitations, and house gate results in the review/PR material. Distinguish supplied baselines from new measurements. Use “Part of #510” without a closing keyword. Commit unsigned and leave integration of main and publication to the dispatcher.
