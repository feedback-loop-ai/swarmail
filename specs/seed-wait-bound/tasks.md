# Implementation and proof

- [ ] Before the fix, run the held-first-response control from the plan. Capture the exact timeout diagnostic and request-one disconnect, then inspect the diff to confirm the temporary changes are gone.
- [ ] Build and run the original exact test in the bounded plain batch and, on a green plain baseline, the instrumented batch. Verify one selected test per copy and reconcile the outcome counts with the sample. Record commands, load and first-read timing if obtainable.
- [ ] Protect each real read through decode on a paused current-thread runtime in the existing test. Run the exact case and prove three decoded incomplete pages, the responder count, exact final message and deadline-minus-poll lower bound. Run all three seed-wait tests together to check convergence, strict post-mutation reads and the shared settle rule.
- [ ] Exercise the two negative controls from the plan. Check each causes the fixed test to fail, restore the nine-of-ten fixture and rerun the exact case.
- [ ] Repeat each baseline load batch against the fixed executable. Check all invocations pass and own children are reaped. Report counts with load, command, instrumentation and elapsed batch time.
- [ ] Trace short real-time loopback cases across the integration suite and list their bounds and asserted diagnoses. For any proposed sibling change, demonstrate its original failure, preserve its assertions and run its exact test after the fix.
- [ ] Run every local house gate against the final implementation, including locked root and eval runs against the candidate binary, recipe compilation, coverage and its selftest, license and guard proofs. Check the diff for tests-only scope. Record gate outcomes and identify CI-owned proofs.
- [ ] Prepare the PR body with “Part of #510”. Check it contains the causal reproduction, paired commands and counts with host load, sibling inventory, clock choice and evidence limits. Use no issue-closing keyword.
