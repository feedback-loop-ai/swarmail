# Make the seed-wait bound test independent of loopback speed

Part of #510.

This PR changes one test: `api_section::a_host_proofs_seed_wait_fails_at_its_bound_on_a_listing_that_never_completes`
in `tests/mail_compare/api_section.rs`. Nothing in `src/`, `benches/`,
`.github/`, `scripts/`, `.brokkr/` or any lockfile changes.

## The cause, reproduced

The test gave the wait and every HTTP read one deadline: 300 ms of real
time. The shared settle rule (`api::settled`, unchanged) lets a later
read's `Timeout` fall back on the answer before it. The first read has
nothing before it, so if the first round trip (connect, request, reply,
decode) takes longer than 300 ms, the wait ends in `Timeout` instead of
`Incomplete`. That is the reading from #510, and it holds.

**Deterministic reproduction** (throwaway test, not committed): the
existing `holding_responder(..., Some(1))` serving the same nine-of-ten
MailSlurper page and never answering request 1, read by the real client
through the original `seeded_ids` with the original 300 ms bound:

```
REPRO diagnosis: alkemio-mailslurper: the wait for 10 seeded messages failed: Timeout
REPRO held request number: 1
```

That is exactly the message from both failures. A second throwaway made
the slowness itself the cause: the responder blocked its thread for 1 s
before the first reply (a stand-in for a process the scheduler did not
run). The original test design then reported the same `failed: Timeout`
after one request. The fixed design, given the same 1 s stall, passed
with `stayed incomplete within the bound`, three decoded reads and three
requests served (1.0 s of real time).

**Under load, not reproduced.** The batch below ran the exact test 128
times, four copies at a time, with no extra load generator, using the
host's load from other sessions. Each copy is one process: the test
harness thread, two Tokio workers and at most one blocking thread. Four
copies stay well inside 32 workers. The instrumented binary was built
with the coverage gate's settings
(`cargo +nightly llvm-cov show-env --branch`, nightly 2026-10-22, the
`nightly` alias the gate resolves locally, `cargo test --locked --test
mail_compare --no-run`, a separate target directory). Every copy wrote
its profile to its own directory, deleted after the batch.

| build | fix | load at start → end (1/5/15 min) | runs | one test selected | pass | `failed: Timeout` | other failure | killed | unfinished | batch time |
|---|---|---|---|---|---|---|---|---|---|---|
| plain | before | 38.7 40.6 43.0 → 39.6 40.8 43.0 | 128 | 128 | 128 | 0 | 0 | 0 | 0 | 7 s |
| instrumented | before | 39.6 40.8 43.0 → 42.1 41.3 43.2 | 128 | 128 | 128 | 0 | 0 | 0 | 0 | 7 s |
| plain | after | 38.3 39.3 42.0 → 37.6 39.2 41.9 | 128 | 128 | 128 | 0 | 0 | 0 | 0 | 1 s |
| instrumented | after | 37.6 39.2 41.9 → 37.6 39.2 41.9 | 128 | 128 | 128 | 0 | 0 | 0 | 0 | 1 s |

The host has 128 hardware threads. Its load was about 40 during these
batches; both failures happened at 60-100. **First read, measured
separately** (a throwaway probe timing one `all_ids` call from client
entry to return, same batch shape, load 43): plain min 1.03 / median
1.41 / p99 1.66 / max 1.73 ms; instrumented min 1.11 / median 1.45 /
p99 1.81 / max 2.77 ms. A 300 ms first read is two orders of magnitude
above that. It takes a stall, not just a busy host: for example, the
coverage gate's full instrumented suite running hundreds of tests in
one process while other sessions load the host. The exact-test batch
cannot recreate that, so the deterministic reproduction carries the
cause.

Batch script (kept under `target/`, not committed):

```bash
# batch.sh BIN OUTDIR TEST [N=128] [P=4]
seq 1 "$N" | timeout -k 20 520 xargs -P "$P" -I{} bash -c '
  LLVM_PROFILE_FILE="$OUT/prof/{}-%p.profraw" timeout -k 5 60 "$BIN" --exact "$TEST" --test-threads=1 --nocapture >"$OUT/runs/{}.log" 2>&1 </dev/null
  echo $? >"$OUT/runs/{}.rc"'
# then: count rc/log per run (exactly "running 1 test", "1 passed",
# "seeded messages failed: Timeout", other), record /proc/loadavg at start and end
```

Each batch ran under `setsid`, in its own process group. The whole batch
was capped at 520 s and each run at 60 s, so cleanup finishes within ten
minutes. Only the batch's own children were reaped.

## The fix, and why this design

The test now runs on a **paused current-thread Tokio clock**. Each read
the wait makes runs the real `Client::all_ids` against the real HTTP
responder and its MailSlurper-shaped page, but inside a guard
(`unhurried`). The guard is a `spawn_blocking` task. Before the exchange
starts, it is spawned and its entry is acknowledged. Afterwards it is
released (its channel sender dropped) and joined. Tokio does not
auto-advance a paused current-thread clock while a blocking task is
pending (tokio 1.53.2, `runtime/blocking/schedule.rs`). So however long
the round trip takes in real time, it takes no time on the clock the
bound is measured on. Only the settle rule's own `SETTLE_POLL` sleeps
advance it.

- **What the test still proves:** over the real client and a real page,
  a listing whose page never matches its count is read again until the
  bound. The wait then fails with exactly `alkemio-mailslurper: the
  listing of 10 seeded messages stayed incomplete within the bound`,
  after at least one request (`reads >= 1`), ending no earlier than the
  deadline minus `api::SETTLE_POLL`. All of these assertions are
  unchanged. The composition is the same as `seeded_ids`:
  `seeded(&c.target, 10, d, || c.all_ids(d))`, with every read bound by
  the one deadline `d`.
- **Added checks:** every read's own result must be the decoded
  `Incomplete`, so a timeout cannot be hidden behind an earlier answer.
  The wait must read exactly three times (at 0, 100 and 200 ms): at the
  third read, one more poll would reach the bound. This ties the test to
  the current 100 ms cadence on purpose, so a lost poll fails it. The
  guard asserts that the paused clock did not move during an exchange.
  It also gives up after `SEED_WAIT` (60 s) of real time and then fails
  the test by name, so a broken fixture cannot hang the suite. It adds
  no delay when the test passes.
- **Why the guard is needed:** a throwaway variant on a paused clock
  *without* the guard failed at once with `failed: Timeout` and 0
  requests served. While the runtime waits on the kernel, it jumps the
  paused clock to the read's deadline.
- **Negative controls** (temporary edits, reverted, diff checked):
  1. A page whose count matches (`(10, 10)`): the test fails, `read 0`
     with `left: Ok(Some([...10 ids]))`, `right: Err(Incomplete)`.
  2. A callback returning success after the first incomplete page: the
     test fails, `unwrap_err()` on an `Ok` value.
- **Rejected: a longer real bound.** It costs every run, because the wait
  reads until its bound. And no finite load sample can show that a
  scheduler stall stays below it; it only makes the failure rarer.
- **Rejected: a warm-up read, or prefetching the first answer.** Either
  the timed read stays exposed, or the test skips the read it is meant
  to prove.

Running time: the test used to spend 300 ms of real time waiting for its
bound. It now finishes in about 1-3 ms, so the suite gets slightly
faster. The batch of 128 runs went from 7 s to 1 s.

## Siblings: real loopback exchanges under real sub-second bounds that assert a diagnosis

I searched `tests/` for millisecond durations, deadlines and protocol
timeout fields. I then traced each one to its I/O and assertions. These
tests choose their diagnosis based on whether a real loopback exchange
finishes before a real bound. Each ran in the same bounded batch (128
runs, four at a time) on the plain and instrumented builds of this branch:

| test | bound | asserted diagnosis | plain: load at start, pass/128 | instrumented: load at start, pass/128 |
|---|---|---|---|---|
| `api_section::a_fill_that_runs_out_of_time_is_not_reached_and_says_how_far_it_got` | 500 ms fill deadline. All 8 SMTP sessions must reach DATA before it | not reached, 8 ambiguous, 8 recipients seen | 45.8, 128 | 42.1, 128 |
| `api_section::preparation_refuses_when_the_target_does_not_answer` (mute server) | 300 ms chunk end | `chunk_deadline` | 55.8, 128 | 39.3, 128 |
| `starttls::a_stalled_starttls_handshake_is_dropped_within_the_deadline` | 750 ms handshake timeout, 150 ms early probe | still in flight at 150 ms, then clean EOF before 1.5 s | 63.4, 128 | 38.5, 128 |
| `starttls::a_stalled_implicit_handshake_is_dropped_at_the_timeout` | the same | the same | 55.0, 128 | 35.7, 128 |
| `stdio::a_silent_server_answers_as_a_read_timeout` | 150 ms bridge deadline. The request must reach the peer first | `read timeout`, code -32000 | 45.8, 128 | 33.3, 128 |

None failed, so none is changed (#510 asks for a reproduction before a
sibling is edited). They are the next place to look if this class of
flake comes back. A precedent: in `tests/mail_compare/v4.rs`, the
reused-session and fresh-session chunk-end tests already widened their
window from 400 ms to 5 s after an instrumented build missed it.

Excluded after tracing:
- Tests on a paused clock or with scripted operations: the chunk-deadline
  tests, `settled`, the `keeps_the_settle_rule` test,
  `client_section`'s `judge`, and the mailpit MCP queue ceiling.
- Tests whose outcome is the same however slow the exchange: SMTP and
  POP3 idle timeouts (150 ms, a server-side expiry after the greeting),
  `bind_within` on a port nothing listens on (100 ms), the MailHog channel
  whose read loop never starts (200 ms, `Deadline` on every path), and the
  never-ready launch limits (`short_limits`).
- Tests whose bound is at or above 1 s.
- The blocked-worker test: it assumes a 1 s start budget and its operation
  blocks for 5 s.

## Gates (run locally on the final tree)

All passed: `cargo fmt --all -- --check`; `cargo clippy --workspace
--all-targets --locked -- -D warnings`; `cargo test --workspace --locked`
(Node 22.23.2); `cargo build --locked --bin swarmail`; in `evals/`: fmt
check, clippy `--locked -D warnings`, and `SWARMAIL_BIN=target/debug/swarmail
cargo test --locked` (781 passed); `bash scripts/coverage-gate.sh` (exact
100/100/100: 35408 lines, 2302 branches, 3576 functions; host load 50-57
during the run); `bash scripts/coverage-gate.sh selftest`;
`bash scripts/publish-guard-test.sh`; `bash scripts/seal-branch-test.sh`;
`cargo deny check licenses`.

Not run here: `brokkr compile` over `.brokkr/recipes/*`. The pinned
brokkr 0.12.0 binary is not reachable from the implementing seat's
sandbox. This PR changes nothing under `.brokkr/`; the verify seat and
CI's "brokkr bundle (pinned)" check run it. Only CI runs these: the macOS
test job, the Helm chart, Docker smoke and RustSec checks, and the
port-80 bridge exchange.
