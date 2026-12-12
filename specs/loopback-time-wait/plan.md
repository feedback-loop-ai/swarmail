# Repair the fixture that produces the colliding connection

## Technical context and research

Run the baseline against the fixture behavior at aa329274. The panel verified how to read an owned loopback connection in this workspace. With listener 38063 sending the first FIN, ss showed local 38063 and peer 46422. With listener 39255 closing second, ss showed local 53922 and peer 39255. Both exchanges delivered a complete length-framed reply. Neither exchange reproduced a stalled handshake.

Use temporary observation only. Record run, fixture, listener lifetime, timestamps and both endpoints for accepts and connection attempts. Include attempts that never reached accept. Sample both directions with the actual listener port P. Record absolute counters and timestamps every five seconds alongside the mutation failure output and load.

```sh
ss -Htan state time-wait "( sport = :$P or dport = :$P )"
ss -Htano state syn-sent "( sport = :$P or dport = :$P )"
nstat -asz TcpExtTCPSynRetrans TcpExtListenOverflows TcpExtListenDrops
cat /proc/loadavg
```

Correlate the older TIME_WAIT four-tuple with the new unanswered SYN, its retransmission and the affected row. Use a short owned-port loopback trace where permitted if snapshots miss the transition. Group observations by listener lifetime and local endpoint. If the host namespace is hidden, reproduce with the same fixture, client behavior and close order under the bounded baseline load in the visible namespace. Report what the reproduction establishes. An absolute counter reading, a first-FIN control or an ambient TIME_WAIT peak alone cannot select the fix.

## Project structure, data and wire contracts

| Test fixture | Connection behavior to examine | Implementation rule |
|---|---|---|
| Parent responder in tests/mail_compare.rs, including counting_upstream and the MailSlurper paging fixture | Sends a length and Connection: close, then drops the stream | For demonstrated forced reconnects, consume successive complete requests and serve complete length-framed replies on one socket. Keep the 16 KiB header bound, consume the declared body, retain buffered bytes for the next request, and call the answer function exactly once per request. Preserve the unanswered branch. |
| destructive_cells and fake_store in tests/mail_compare/api_section.rs | Each case starts an Axum store and creates 32 native clients. Observe both the cell and pool/server teardown. | For server-first teardown, let clients finish and release their sockets before stopping the fixture. For client-owned churn, trial reducing repeated pool/listener creation across compatible subcases while retaining full concurrency. Isolate store contents, ledger and lie mode per case and drain prior calls before reinitialization. Verify the tuple evidence after the change. |
| listing_of, catching_up, holding_responder and fill_smtp in tests/mail_compare/api_section.rs | HTTP already serves successive requests. SMTP sends 221 on QUIT and returns. Held DATA receives no final acknowledgement. | Measure both listeners. For an implicated SMTP active close, deliver the full 221 then await peer close. Preserve session and recipient accounting, every acknowledged send, and the bounded partial-fill failure. Preserve HTTP hold notification on client disconnect. |

Trace other helpers reached by the full suite, including redirects, oversized and deliberately stalled replies. Record the evidence for leaving a victim alone. Use the existing holding_responder framing loop where its bounds and callback semantics fit. Keep changes in the two owning test files unless an existing test helper can serve both.

Adopt robustness's fixture-by-fixture attribution requirement over a blanket removal of the close header. It costs a baseline trace and separate teardown observations, but the standalone mutation failure never enters the one-shot responder. Adopt simplicity's preference for reuse or orderly peer close where those changes remove the demonstrated collision. Reject a general reset policy. Only consider zero linger on an implicated accepted stream if the orderly solution fails and the available Linux and macOS socket APIs suffice. Prove complete delivery with the actual client, including delayed consumption of the final reply, and disposal of the offending socket state. Resetting after a successful local write alone risks truncation. Retaining sockets costs idle descriptors until client teardown. Bound that lifetime to the fixture and observe handler completion.

## Constitution check

The implementation changes fixture transport only. Keep the driver in benches/mail_compare/api.rs and benches/mail_compare/clients/ intact. Keep every semantic assertion, all counts, deadlines and retries. Place the regression at the public wire boundary under tests per [decision 0020](../../docs/decisions/0020-concurrency-tests-and-the-coverage-gate.md). No product, dependency, license or protocol decision is required. Verify the complete [house gate inventory](../../docs/house-rules.md#gates--part-of-every-change) on the delivery candidate and report CI-owned checks separately.

## Quickstart and load evidence

Build once per revision with `cargo test --locked --test mail_compare --no-run --message-format=json`. Select the mail_compare test executable from the emitted compiler-artifact record as BIN. For each exact name in the spec run `"$BIN" --exact "$name" --nocapture` and check that one test ran. Run `"$BIN" --test-threads=16` for the whole suite.

Run the three windows in spec criterion 5 sequentially. In each exact worker repeatedly invoke the exact command above with the mutation name. In the full-suite window use one suite loop and eight owned CPU loops. In the 90 s window collect initial, five-second and final samples, including endpoint-filtered ss. Prebuild outside the windows. Use a monotonic cutoff, record starts and exits, stop launching at cutoff, and record interrupted invocations separately from completed passes and failures. Reap only tracked descendants on normal exit, interruption and timeout. Log actual commands (including the supervisor), worker allocation, elapsed time through cleanup, revision, load series, completed runs per window, failures and row output. Compare throughput with the dispatcher baselines so reduced test activity is visible.

## Risks

- Port reuse across successive listeners can misidentify the closer. Match both endpoint pairs and the listener lifetime around the unanswered SYN.
- Shared-host counters include other sessions. Preserve absolute samples and owned traces. Report a counter rise as an unmet criterion even if other traffic is suspected.
- A persistent connection that waits only for EOF after the first reply strands the client's next request. Read a second complete exchange on the same socket in the regression. For another implicated lifecycle use an explicit read, EOF or teardown signal and a regression that fails before repair. Keep kernel-wide observations in the load proof.
- Sharing a listener across mutations can leak state or mask collateral deletion. Preserve independent seeds, recorded operations, honest and lying outcomes, concurrency and every postcheck. If evidence points outside fixture scope, record the blocker before any driver edit.
