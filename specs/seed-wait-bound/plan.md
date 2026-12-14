# Implement the seed-wait wire proof

## Technical context and project structure

Edit the named test in `tests/mail_compare/api_section.rs`. Its existing `seeding_store` calls `responder` and `slurper_page` on an ephemeral loopback port. The data model is a single page with nine distinct IDs, one page total and ten advertised records. The test-local observations are requests served, typed client results and elapsed Tokio time. The shared contracts are `Client::all_ids(d)` in `benches/mail_compare/clients/mod.rs` and the 100 ms poll and last-answer rule in `benches/mail_compare/api.rs`. Those files are read-only inputs. The adjacent tests cover the ordinary `seeded_ids` composition, scripted diagnoses and strict post-mutation `listed_once`.

## Panel ruling and clock ownership

Adopt simplicity's local use of the existing read callback. Run the test on current-thread Tokio with time paused. Call `seeded(&c.target, 10, d, read)`, the same composition as `seeded_ids`, and have each invocation await the real `c.all_ids(d)`. Use the existing locked Tokio test utilities. Adopt robustness's explicit guard through client decode. Before arming the client timer, start a blocking worker, await its entry acknowledgement and keep it active on a private channel through the entire read. Tokio inhibits paused-clock auto-advance while that blocking work is pending. Release by dropping the sender and join the worker before returning the original answer. Between callbacks the real settle loop's sleep advances the clock. Never advance the clock manually through an outstanding exchange in the fixed proof.

Choose robustness's three completed reads for this fixture over simplicity's lower bound of two. At virtual times 0, 100 and 200 ms, each decode must yield Incomplete. At the third answer another poll would reach the deadline. Two reads would miss a lost polling opportunity. The stronger check couples the fixture to the current cadence, so an intentional cadence change requires revisiting this expectation. Assert the typed result on every invocation, count completions, and retain the original independent wire-count, diagnostic and elapsed assertions.

A larger real bound charges every successful run and finite load samples cannot establish a scheduler ceiling. Reject it. A warm-up or a prefetched result leaves the timed read exposed or bypasses it. A paused runtime alone may jump to the client deadline while its reactor waits on the kernel. The local blocking guard costs one worker during a read and gives a specific point at which the clock can safely resume advancing.

## Reproduction and quickstart

Use a temporary version of the exact case with `holding_responder(..., Some(1))`, a real client and the original `seeded_ids`. Withhold the first response until disconnect. Observe the reported request number and the exact first-timeout string. If scheduling can outrun request entry during setup, acknowledge receipt on a channel with paused time held stationary, then release the clock to expire the unanswered request. Bound the control externally and remove its edits before measuring the baseline.

Build with `cargo test --locked --test mail_compare --no-run --message-format=json` and take the executable from the test artifact. Run it as follows, with the path in TEST_BIN.

```sh
"$TEST_BIN" --exact api_section::a_host_proofs_seed_wait_fails_at_its_bound_on_a_listing_that_never_completes --test-threads=1
```

Prebuild outside each load batch. Fix the sample at 128 invocations with four concurrent copies and no extra load generator. Budget the harness, runtime and blocking workers inside the 32-worker limit. Require exactly one selected test per invocation. Give the batch its own process group, reserve cleanup time by ending launches and terminating outstanding children by minute nine, and reap only owned children before minute ten. Record start and finish load, attempts, passes, matching diagnosis failures, other failures, timeouts and unfinished or unstarted copies. Where practical measure the first read from client entry through return in a separately identified observation. Repeat a green plain baseline with the gate's pinned coverage build settings and separate profile output per process outside gate inputs. Repeat every baseline configuration after the fix with the same command, concurrency and sample. Report a green baseline as observed.

## Constitution check and sibling audit

The only changed behavior is test orchestration. The store, measured comparison, 60 s seed deadline, strict post-mutation check and public interfaces retain their accepted contracts. The wire test stays in its integration suite per decision 0020. Run the gates from [the house inventory](../../docs/house-rules.md#gates--part-of-every-change), including the exact coverage gate, its selftest and the publish-guard proof. Distinguish locally executed proofs from CI-owned checks in the PR.

Search all of `tests/` for real deadlines, duration constructors, protocol timeout fields and helper-derived budgets. Trace each candidate to its actual I/O and assertion. Begin with mute SMTP preparation, expired operation budgets, unanswered hub pings, fill progress, POP3 stalls, the stdio bridge and TLS handshake deadlines. Record which cases depend on completing an exchange to select a diagnosis, including the reason for excluding paused or already-expired controls. Reproduce in a sibling before extending the edit to it.

## Risks

- A worker left waiting can hang runtime shutdown. Use sender ownership for cancellation and a bounded blocking receive (the existing 60 s SEED_WAIT is suitable). An expired watchdog must fail explicitly even if the eventual client diagnosis happens to match. It bounds broken fixture cleanup and adds no fixed delay on success.
- A later timeout can be hidden by the settle rule. Check the original typed result before returning it on every poll. As negative controls, briefly supply a matching count and briefly make the test callback return success after the first incomplete page. Verify the unchanged assertions reject both controls and remove the temporary changes.
- Load differs across sessions. Record load next to each count and preserve the deterministic control as causal evidence even if all baseline copies pass. Isolate profile output and child ownership so neither concurrent sessions nor later coverage reports inherit proof artifacts.
