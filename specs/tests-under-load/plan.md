# Investigate the six failures independently

## Technical context and design ruling

Use the existing Rust test binaries and private loopback or Unix sockets. The comparison suite also launches shell fixtures. The eval library shares a process with tests that launch many children. The skip and pairing experiments in #421 did not isolate a cause.

Adopt robustness's requirement to capture the first divergent event before changing a fixture. Adopt simplicity's local repair once that evidence identifies an owner. Where robustness suggests tracing every accept, permit and close, start with the client's iteration, reply and upstream count. Escalate to a temporary server-side trace only when those observations cannot distinguish causes. This may cost another rare reproduction, but keeps timing-sensitive instrumentation out of ordinary runs. Reject suite-wide serialization and speculative retries because they remove concurrency or replay work the checks depend on. Retain the cost of running the entire suite for each repaired case.

## Project structure, research and test contracts

The four evals investigations belong in the test module of `evals/src/capture.rs`. Keep diagnostic state private to each fixture. If another test demonstrably interferes, repair that test's resource ownership and keep the original reproducer.

- **Connection slots.** Record the first divergent exchange, write result, response status and bytes, close or reset, and upstream hits. If an extra request succeeds, trace whether an earlier server stream released its permit. If the test reader caused the failure, read one framed HTTP response and validate its status and body. Its current suffix search can obscure an unexpected reply on a persistent connection. Preserve every held client.
- **Request observations.** Trace the ordinal and refusal state on the same connection. Check the first unexpected reply against upstream hits before attributing the timeout to scheduling. Exercise every caller if a common reader changes. Keep the extra request's successful response.
- **Helper sockets.** Compare connect completion with actual admission. If backlog ordering explains the failure, exchange valid start and end frames for an allowed fixture tool and await their existing acknowledgment bytes on each admitted connection. Verify clean capture before the extra connect and join the accept task afterward.
- **Body limit.** The current upstream counts requests and answers without consuming the body. On a failing upload distinguish send failure, reply-read failure and upstream bytes consumed. If early reply explains the 502, have this fixture read and verify the full at-limit body before counting and replying. Retain the separate incomplete upload. A deliberately broken upstream can produce a 502 without explaining the macOS observation.
- **SIGTERM in tests/mail_compare/v4.rs.** Start on the available main baseline (origin/main at design is 2db6878c). Record marker presence, wrapper status, wrapper.stderr and rig log. Null stdin from #494 addresses a stall. Distinguish an early exit from a live wrapper at its deadline. If it exits early, identify the exact failed invocation. Remove any demonstrated overlap with a fixture writer. Only a directly observed external busy launch may justify a bounded retry for ExecutableFileBusy at that launch, as illustrated in only_the_holder_enters_the_delegated_scope. An inner sed launch happens after the outer spawn has succeeded.
- **Mutation proof in tests/mail_compare/api_section.rs.** For mailhog Collateral delete.c1 match the first failed assertion to the recorded requests, seeded IDs, warmup and measured victims, neighbours removed under the lock, started/unstarted counts, outcomes and postcheck differences. A blocked warmup can prevent measurement. If the fake consumes another planned victim and loses the evidence its postcheck needs, choose an identifiable same-recipient survivor whose loss the real check can see. Preserve the missing-victim refusal case. If the fixture stalls instead, remove the demonstrated bottleneck while exercising the same scheduler, HTTP client and postcheck.

## Data model and quickstart

Use one PR evidence row per test, revision and run condition. Record OS, instrumentation, measured host load, load method, exact command/filter, workers including nested concurrency, deadline, elapsed time, completions, passes, failures and interruptions. Include the observed event and why the change addresses it, or record the unresolved question. There is no new stored format or public interface.

Prebuild with locked dependencies. Resolve the candidate swarmail executable from the matching Cargo compiler-artifact record for `cargo build --locked --bin swarmail --message-format=json` and export its absolute path as SWARMAIL_BIN. Use the exact names from tasks.md for FILTER. Run one binary invocation at a time. With an explicit libtest slot budget N, the four command forms are:

```bash
(cd evals && cargo test --locked --lib "$FILTER" -- --exact --test-threads="$N")
(cd evals && cargo test --locked --lib -- --test-threads="$N")
cargo test --locked --test mail_compare "$FILTER" -- --exact --test-threads="$N"
cargo test --locked --test mail_compare -- --test-threads="$N"
```

Check each exact filter ran one test. Run the unfiltered suite in its usual shared process. Size N accounting for nested fixture workers before adding any owned load workers. Use measured ambient load when the suite needs the available slots. Put the entire repetition loop and its owned workers under one deadline, reserving cleanup time within ten minutes. Keep a quiet baseline, a busy baseline and the corresponding repaired runs. Distinguish Linux evidence from macOS and ordinary builds from coverage.

## Constitution check

Preserve synchronous storage before SMTP acceptance, subscribe-before-check, oldest-only pruning and extraction at ingest. Existing capture refusals and limits remain the authority for the tests. This work needs no semantic ruling. Follow the real-protocol and test placement rules, with test-only synchronization at the fixture that owns the event. Run the full gate inventory on the implementation candidate, including the separately built eval workspace. [House rules](../../docs/house-rules.md#gates--part-of-every-change) · [Test placement](../../docs/decisions/0020-concurrency-tests-and-the-coverage-gate.md) · [Eval workspace](../../docs/decisions/0055-agent-eval-harness.md) · [Capture evidence](../../docs/decisions/0119-eval-brokkr-recipe.md)

## Risks

- A diagnostic can change timing. Retain the original failing observation and confirm the same event with the smallest local probe that distinguishes the competing explanations.
- A busy machine or a platform gap can exhaust the budget. Count interrupted runs separately and leave an unexplained case open. Never signal other sessions' processes.
- A looser deadline, arbitrary sleep or broad retry could hide a dropped connection or a second deletion. Synchronize on the actual acknowledgment, marker or store effect. Document the external event and upper bound for any exceptional wait.
