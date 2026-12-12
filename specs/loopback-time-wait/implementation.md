# Implementation and evidence: the mail comparison stall (#510, item 4)

Part of #510 (item 4, launch checklist item 11). This file is the review and
pull-request material. It keeps the numbers the dispatcher supplied
separate from the new measurements.

## Summary

The stall is not a TIME_WAIT collision. The kernel's connection-tracking
table (netfilter conntrack) fills up, and while it is full the kernel drops
every new connection's SYN, on loopback as everywhere else. Each closed
loopback connection keeps a conntrack entry for 120 s
(`nf_conntrack_tcp_timeout_time_wait`), whichever side closed first. The
table holds 262,144 entries (`nf_conntrack_max`). The mutation proof's
fixture built a new fake store and a new pool of 32 keep-alive clients for
each of its 16 cases, about 73 connections a run. Eight copies in parallel
opened about 2,900 connections a second, and the table filled in about
70 s.

The fix is a fixture change in `tests/mail_compare/api_section.rs`. A test
now keeps one fake store and one client pool per target for all its cases.
Before each case the store is reset to that case's seed, lie and empty
request log, so the workers' keep-alive connections carry over from case to
case. A run now opens 21 to 24 connections. Nothing under `benches/`, `src/`,
`scripts/`, `.github/` or `.brokkr/` changed, and no dependency or lockfile
did. No deadline or retry changed, and no assertion was weakened or skipped.

## Host and visibility

- Linux 7.0.0-38-generic, 128 CPUs, shared with other sessions. Host load
  during the proofs was 45 to 130 (each window's numbers are below).
- The seat's box shares the host network namespace. `ss` showed the host's
  sockets, including the external interface, and `nstat` and
  `/proc/sys/net/netfilter/nf_conntrack_count` gave host-wide counters.
  `dmesg` and the kernel journal were not readable, so the kernel's
  "table full, dropping packet" message could not be read directly. The
  `conntrack` tool is not installed. No packet trace was taken.
- Sysctls: `ip_local_port_range` 32768–60999, `tcp_tw_reuse` 2,
  `tcp_timestamps` 1, `tcp_max_tw_buckets` 262144, `nf_conntrack_max` 262144,
  `nf_conntrack_tcp_timeout_time_wait` 120. Ambient conntrack entries with
  none of our tests running: about 1,000.

## Revisions and binaries

- Before: the tree at `aa329274` (`5782b4ac` adds only `specs/`). The
  mail_compare test binary sha256 is
  `b95e0ffe295dbf302751f938480cecb661ef342427e69b18f5a666d3a3a76a88`.
- After: this branch's fixture commit, the binary sha256
  `eaf692519d5b4d5639f8c4cdedd47a97091a7dd8fbd74b8ba64b67db1196ec7e`.
- Each binary was built once with `cargo test --locked --test mail_compare
  --no-run --message-format=json`, the executable taken from the
  compiler-artifact record and copied aside before the windows.

## How the proofs ran

All windows ran one at a time.

- **Exact loops.** Each worker repeatedly ran
  `"$BIN" --exact api_section::the_new_mutations_are_exact_only_when_the_store_shows_their_effect --nocapture`.
  A run counted as passed only when it exited 0 and printed `1 passed`.
  Failed runs kept their full output, which includes the row printout
  (`rows_seen`).
- **Full suite.** One loop of `"$BIN" --test-threads=16`, run from the
  package root, beside 8 owned shell busy loops.
- **Watchers.** A sampler recorded, every 5 s:
  `nstat -asz TcpExtTCPSynRetrans TcpExtListenOverflows TcpExtListenDrops`,
  `ss -Htan state time-wait src 127.0.0.1 | wc -l`,
  `/proc/sys/net/netfilter/nf_conntrack_count` and `/proc/loadavg`.
  A second watcher recorded, every 0.2 s, each SYN-SENT socket on the host.
  For a loopback one it also ran `ss` for a TIME_WAIT on either side of the
  same four-tuple (`sport = :P and dport = :X`, and the reverse) and for a
  listener on the target port.
- **Bounds.** A monotonic cutoff stopped new launches. A guard stopped only
  the recorded worker PIDs and their direct children, 60 s after the cutoff
  (240 s for the full suite). It never fired. Workers: 8 loops plus 2
  watchers (exact windows), or 16 test threads plus 8 busy loops plus 2
  watchers (full suite), at most 26 in all. Every window ended, cleanup
  included, within 330 s.

## Attribution (spec criterion 1)

**One run of the mutation proof, at rest.** It left 71–73 new loopback
TIME_WAIT sockets. A temporary trace printed each fixture listener's port
with its target and lie (since removed). Every one of those TIME_WAIT
sockets had the client's ephemeral port as local and the fixture listener as
peer. The client closes first and the fake closes second, so `Connection:
close` plays no part in this test. The 16 listeners took 13, 1, 1, 13, 12,
1, 1, 1, 1, 1, 1, 1, 1, 1, 11 and 13 connections. The five MailHog cases
reconnect the delete cells' workers.

**Before, 150 s window with conntrack sampled** (8 copies, load 77–96):
4,138 runs, 37 failures. The conntrack count rose by about 3,800 a second
and reached 262,144/262,144 at 70 s. From that sample on,
`TcpExtTCPSynRetrans` rose by 16, 66, 55, 58, 45, 25, 19, 75, 55, 36, 82,
59, 49 and 27 per 5 s while the table stayed full. In every sample before
it the rise was 0, though loopback TIME_WAIT had already reached 231,340.
The failures fell only in the full period (t = 72–120 s).
`ListenOverflows` and `ListenDrops` did not move.

**Stuck SYNs carry no TIME_WAIT.** In the 240 s and 150 s baseline windows
the watcher saw 89 and 66 loopback four-tuples stay in SYN-SENT across
consecutive snapshots, with retransmit counts of 2 to 5. A listener existed
on the target port, and none of them had a TIME_WAIT socket on either side
of its four-tuple. Four single snapshots across all windows had a
listener-side TIME_WAIT on the tuple. None of them lasted to a second
snapshot, which fits Linux accepting a timestamped SYN into TIME_WAIT.

**Conclusion.** The colliding TIME_WAIT was not shown, because none was
there. The kernel dropped SYNs while conntrack was full, and the producer
was the mutation proof's per-case store and pool. The 1 s, then 2 s SYN
retransmit timer matches the 3,077 ms rows. The dispatcher's
"retransmits start once TIME_WAIT is high" holds because TIME_WAIT sockets
(60 s) and conntrack entries (120 s) grow together. TIME_WAIT then fell
while conntrack stayed full, because throughput collapsed.

**What stays unproved.** Without `dmesg` the drop counter of conntrack
itself was not read. The cause rests on timing: no retransmit before the
cap, retransmits only at the cap, failures only at the cap. It also rests
on the absence of any other socket on the stuck tuples.

### The fakes the connection-heavy tests reach (spec criterion 2)

| Test | Fixture | Connections a run (baseline) | Side that keeps TIME_WAIT | Role |
|---|---|---|---|---|
| `api_section::the_new_mutations_are_exact_only_when_the_store_shows_their_effect` | `destructive_cells` → `fake_store` (Axum, keep-alive), 32 `clients::Client` | 71–73 | client (fake closes second) | **producer**, fixed |
| `a_batch_of_one_and_of_sixteen_is_answered_with_one_ordered_array` | parent `responder` (`Connection: close`) | 7 | fixture listener (closes first) | victim |
| `a_mailslurper_scan_walks_every_page_of_a_filtered_search_before_it_answers` | parent paging responder (`Connection: close`) | 2 | fixture listener | victim |
| `api_section::a_fill_a_store_is_still_storing_is_confirmed_once_it_shows_every_message` | `fill_smtp` + `catching_up` | 19 | both (SMTP 221 server close, HTTP client close) | victim |
| `api_section::a_fill_that_runs_out_of_time_is_not_reached_and_says_how_far_it_got` | `fill_smtp` + `listing_of` | 8 | client | victim |

The whole suite at 16 threads made about 3,000 connections in a 36 s run
(conntrack +2,700, peak 16,526 across nine runs). That is far too few to fill
the table, so none of these fixtures can stall itself or the suite.

**The victims shown deliberately.** For 150 s, 8 baseline exact loops ran
to fill the table. Beside them, one sequential loop ran the four other
named tests (fixed binary; their fixtures are unchanged). Load was 48–83.
Each of the four failed exactly once, all four within 27 s of each other,
and only while conntrack read 262,140–262,144: 4 failures in 30 runs at a
full table, against 0 in 287 runs otherwise. The failures were transport
failures:
- the scan: `{"error":"transport: deadline"}`
- the batch: `one request per call`, left 0
- `a_fill_that_runs_out_of_time`: left 2 at `api_section.rs:2626`
- `a_fill_a_store_is_still_storing`: `failed: 6` sends

This reproduces the dispatcher's full-suite failure, where these four
failed in one run with the mutation proof. Most likely that run started
while the preceding exact window's 120 s of conntrack entries still filled
the table, but that is an inference: the dispatcher's own timeline was not
available here. The victims' fixtures are unchanged, since a new
connection stalls while the table is full whoever closes first.

## The change (spec criteria 2–4)

- `FakeStore::new` builds the fixture store that `fake_store` built inline.
- `Rig` and `Rigs`: one fake store and one 32-client pool per target for
  each test.
- `Rigs::take` resets the store to the case's seed and lie, which also
  clears the request log, the mutation flag and every override. It reuses
  the rig only when the store answered every request the pool's clients
  counted as sent (`Conn::requests`). The answered count is the request
  logs of earlier cases plus the current one. Otherwise a new store and
  pool replace it, so a request still on its way can never reach the next
  case's store.
- `destructive_cells` takes `&mut Rigs`. The cells, their fixtures and
  ledger (`plan_fixtures`), the seeds, the lies, the concurrency, the
  postchecks and every assertion are as before. The mutation proof keeps
  its case order and stays in the suite process, with its row printout.
- New regression test
  `api_section::a_targets_later_cases_reuse_its_store_and_clients_and_keep_their_own_state`.
  Three MailHog cases (honest, keep-victim, honest) run on one `Rigs`. The
  test asserts:
  - the later cases run on the first case's listener address, client pool
    and store;
  - each case's request log holds exactly the requests its clients sent
    during that case;
  - the lie is the case's own and the lying clear kept a message;
  - the honest case after the lie is exact on every row and empties the
    store.

  On the original lifecycle (forced by making `take` always rebuild), it
  fails: `assertion left == right failed, left: 127.0.0.1:35605,
  right: 127.0.0.1:33585`.

The regression does not assert a connection count. The driver's reqwest
client hands a used connection back to its pool asynchronously, so a worker
that sends its next request first sometimes opens another one. Later MailHog
cases added 0 to 5 connections. A count assertion would flake under load,
and the client is the driver's and out of scope. The counts are kernel
evidence instead (below).

Measured connections a run at the fake's listener, three runs:
24, 22, 21 (before: 71–73). The MailHog first case's 11–12 are its workers'
own.

## Load proofs (spec criterion 5)

| Window | Before | After |
|---|---|---|
| Exact proof, 8 copies, 240 s | dispatcher (supplied): 73 failures in 7,357 runs, load 50–60. Measured here: **84 failures in 7,392 runs**, load 104–112, `TcpExtTCPSynRetrans` +993, conntrack full from about 70 s | **0 failures in 11,999 runs**, load 77–83, conntrack peak 178,397 of 262,144, elapsed 243.8 s |
| Full suite at 16 threads + 8 busy loops, 300 s | dispatcher (supplied): 1 failed suite in 9. Measured here (suite alone, table not pre-filled): 9 of 9 passed (678 tests each), load 63–79, conntrack peak 16,526 | **9 of 9 passed** (679 tests each, including the new regression), load 105–130, conntrack peak 15,289, elapsed 327.6 s |
| 90 s probe, 8 exact copies | dispatcher (supplied): retransmits of 55–105 a window once TIME_WAIT peaked. Measured here (90 s, before conntrack was sampled): 3,491 runs, 0 failures, no rise, TIME_WAIT peak 174,094 | **`TcpExtTCPSynRetrans` 1,324,434 in all 19 samples, a rise of 0**; 4,895 runs, 0 failures, load 70–82, conntrack peak 112,211, no loopback SYN stuck |

**SYN retransmits outside our traffic.** Two windows saw short bursts of
host-wide `TcpExtTCPSynRetrans` with conntrack far from full:
- after, 240 s exact: +95 at about 50–67 s, conntrack 65–83k;
- after, full suite: +96 at about 60–80 s, conntrack about 6.5k.

The baseline full suite saw the same kind of burst: +95, then 5 more. In
the two full-suite windows the watcher showed SYN-SENT sockets of the
host's external interface to 91.189.91.x:80 and 185.125.190.x:80 (Ubuntu's
archive servers), 39 to 52 a snapshot, during exactly those seconds. It saw
no loopback tuple stuck. The 240 s exact window's watcher then looked only
at loopback and saw no stuck tuple. Its burst is unattributed by direct
observation and matches the others in size and shape. The 90 s probe had no
burst. These rises do not touch the criterion, but they are recorded rather
than hidden.

**A harness error, discarded.** The first after full-suite window ran the
suite from `target/proof/` instead of the package root. 17 tests that read
repository files failed with `NotFound` in all 9 runs. The harness was
fixed to run from the package root (cargo's own working directory for
tests), and the window was repeated. The table above shows the repeat.

**Margin.** After the fix, 8 copies of the exact proof peak at about 178k
of 262,144 entries. The table is host-wide. Other sessions adding more than
about 700 connections a second for two minutes could still fill it, and
then any test's new connection stalls. That is outside these fixtures.

## Gates (house rules, § Gates)

| Gate | Result |
|---|---|
| `cargo fmt --all -- --check` | ok |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | ok |
| `cargo test --workspace --locked` | ok (Node v22.23.2 on PATH), every harness 0 failed |
| `cargo build --locked --bin swarmail` | ok |
| `cd evals && cargo fmt --all -- --check` | ok |
| `cd evals && cargo clippy --all-targets --locked -- -D warnings` | ok |
| `cd evals && SWARMAIL_BIN=<candidate target/debug/swarmail> cargo test --locked` | ok, 781 passed, 0 failed |
| `brokkr compile --bundle` over `.brokkr/recipes/*/` | **not run**: the pinned brokkr 0.12.0 is not installed in this seat's box, and nothing may be installed. Nothing under `.brokkr/` changed. The verify seat and CI's `brokkr bundle (pinned)` run it. |
| `bash scripts/coverage-gate.sh` | pass, exact 100/100/100 |
| `bash scripts/coverage-gate.sh selftest` | pass |
| `bash scripts/publish-guard-test.sh` | ok |
| `bash scripts/seal-branch-test.sh` | ok (7 cases, 10 mutants) |
| `cargo deny check licenses` | licenses ok |
| `native-tls` absence (`cargo tree --locked -i native-tls`) | no such package |

Only CI proves the macOS test job, Docker smoke, Helm chart, RustSec audit
and the port-80 bridge exchange.

## Pull-request text

> **Stop the mail comparison tests' loopback stall by reusing the mutation proof's fake store and clients**
>
> Part of #510 (item 4).
>
> The stall was not a TIME_WAIT collision. The kernel's connection-tracking
> table filled up, and while it is full the kernel drops new SYNs. Every
> closed loopback connection holds an entry for 120 s, and the table holds
> 262,144. The mutation proof built a new fake store and 32 new clients for
> each of its 16 cases, about 73 connections a run. Eight parallel copies
> filled the table in about 70 s. SYN retransmits started at exactly that
> moment and stopped when it drained. The stuck SYNs had a listener and no
> TIME_WAIT socket on either side.
>
> The four tests that failed beside it in one full-suite run are victims.
> With the table filled deliberately, each failed once, only while it was
> full (4 in 30 runs, against 0 in 287 runs otherwise). The suite alone
> makes about 3,000 connections a run and peaks at 16.5k entries.
>
> The fix is in the test fixture only. A test keeps one fake store and one
> client pool per target and resets the store for each case, so the
> keep-alive connections carry over: 21–24 connections a run. A new
> regression test checks the reuse and each case's own state. The
> comparison driver, the five-second deadline, retries and every assertion
> are unchanged.
>
> - Exact proof, 8 copies, 240 s: before 84 in 7,392 runs (dispatcher: 73
>   in 7,357); after 0 in 11,999.
> - Full suite, 16 threads, 8 busy loops, 300 s: after 9 of 9 (dispatcher
>   before: 1 failed in 9).
> - 90 s probe: `TcpExtTCPSynRetrans` flat across 19 samples.
>
> Evidence, commands, load and limits: `specs/loopback-time-wait/implementation.md`.
