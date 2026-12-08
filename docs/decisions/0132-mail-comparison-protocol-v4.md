# 0132 — Mail comparison protocol v4: cost to operate, API level, best wait and test execution

- **Status:** accepted (operator, 2026-11-16: "Accept all as proposed"; see
  the dated acceptance note at the end)
- **Date:** 2026-11-16
- **Scope:** issues #349 (cost to operate, the README headline) and #351 (API
  level, each tool's best wait, test execution), both part of #163 (epic
  #164). Drafted from `main` `f05f2ee`.
- **Authority:** the operator's ruling of 2026-11-16, as the dispatcher's
  brief relays it: #349 and #351 go into one combined v4 decision. That is
  the brief's paraphrase, not a quotation. The same brief carries two
  framing rules from the operator, applied throughout: agent-session wall
  time is model time to first token, turns and context, and never ranks a
  mail server; and any load proof stays within 32 workers and 10 minutes.
- **Builds on:** accepted [0091](0091-fair-mail-comparison.md) §1–§7,
  [0092](0092-official-mail-comparison.md) §1–§6,
  [0093](0093-source-mail-comparison.md) §1–§7,
  [0129](0129-agent-suite-comparison.md) (adapters, bridge, product record,
  fresh-instance isolation) and [0130](0130-eight-target-mail-comparison.md)
  (nine fixed targets, source lock v4, protocol v3, conditions (f) and (g));
  accepted [0002](0002-awaits-subscribe-before-checking.md),
  [0004](0004-per-test-inboxes-via-smtp-auth.md),
  [0005](0005-extraction-at-ingest.md), [0055](0055-agent-eval-harness.md),
  [0076](0076-sequential-eval-trials.md), [0112](0112-recipient-inbox-routing.md),
  [0115](0115-trial-isolation.md) and [0117](0117-hard-eval-tier.md).
- **Amends upon acceptance, by addition and for protocol v4 only:** accepted
  0093 §4 ("Best-wait stays blocked … No new stream client is selected") and
  accepted 0130 §4 ("No stream client is added"). Protocol v4 adds a
  `wait-best` profile whose stream rows follow §7's evidence rule. Protocol
  v3's waits stay as frozen.
- **Holds:** §7's stream wake-up clients wait for the operator's acceptance of
  this record. Everything else is compatible work under accepted 0045 §8: it
  adds a protocol version and a lock version beside the frozen ones and
  changes no accepted ruling. A PR that changes `scripts/` is held for the
  operator in any case (house rules, *Commits and history*).
- **Preserves:** 0001–0005 (no file under `src/` changes), 0020, 0045 §8,
  0055 (`evals/` stays standalone and outside the coverage denominator),
  0056, 0063, 0071, 0075, 0076, 0115, 0129 §5's adapter contract (no delete,
  clear or admin tool is added to any adapter), the dependency policy (no
  package is added to `Cargo.lock` or `evals/Cargo.lock`, and `deny.toml` is
  unchanged), and the frozen bytes of protocols v2 and v3, locks v3 and v4,
  and every collection made under them.
- **Number:** 0132, the next free number on `origin/main` `f05f2ee`, where
  0131 is the highest. No open PR or remote branch carried a higher one on
  2026-11-16. The number is provisional until the dispatcher integrates it.
  Only the operator accepts.

## Context

Protocols v2 and v3 measure SMTP accept → visible throughput and a wait
profile. Neither measures what a user of a mail mock pays for.

- **Cost to operate is not measured.** The `resources` block declares 2 CPUs
  and 2048 MiB with `"enforced": false` (profile `unenforced_local`). The
  driver records no CPU time and no memory for any target. The only
  resource-shaped figure is startup time, `launches[].ready_ns`. Protocol v3
  is frozen (`229babaa…`), so cost needs a new protocol version (#349).
- **Every wait is the same poll.** `waits[0].observation` gives every
  target, Swarmail included, the common 100 ms search poll (0093 §4).
  Swarmail's native wait, which subscribes before it checks (0002), has never
  been measured. This is why the future-mail wait in the unpublished
  2026-11-07 v2 collection was about 100 ms on every tool, as #349 records.
  `wait-best` is declared blocked in `docs/evals/README.md`.
- **Per-operation API latency is not measured at all**: list, search, get,
  extract, delete and clear (#351).
- **Test execution is not measured.** The free oracle controls
  (`agent-controls-2026-11-08-main/`) solve every hard-tier task on four
  targets with no model, but they keep only pass/fail and whole-matrix time.
- **The agent suite cannot rank servers on speed.** The 2026-11-09 paid run
  (#350) passed 236 of 240 sessions with no significant gap. Its session wall
  time is model time, and #349's first comment rules it out as a server speed
  result. The README headline therefore rests on throughput, waits, test
  execution and cost to operate.

Two premises of #351 are corrected by the repository's own records. First,
#351 says GreenMail's REST API "cannot read messages"; accepted 0130's
review-return addendum records, as a correction of record, that the pinned
jar's OpenAPI lists a message read route. Second, #351 asks for client
concurrency 1, 10 and 100; the operator's bound of 32 workers rules out 100,
and §6 uses 1, 8 and 32.

## Proposed ruling

### 1. Protocol v4, lock v5, and what stays frozen

1. **Protocol v4** has the id `fair-mail-comparison-v4`, `protocol_version`
   4, and supersedes v3 with a change reason that cites this record. It is a
   separate run with a separate denominator. No table, statistic or claim
   merges a v4 cell with a v2 or v3 cell. v4 cells are collected under an
   enforced budget (§3), v2 and v3 cells under the unenforced local profile,
   and no figure is carried from one to the other.
2. **Source lock v5** is lock v4 plus two additions that only version 5 may
   carry; version 4 refuses each, and no v4 field changes meaning:
   - a launch placeholder, `{max_messages}`, in the launch argv or launch
     environment of a target that has a retention cap flag. The validator
     requires the placeholder wherever lock v4 holds a literal cap, and
     substitutes the protocol's per-target cap. This replaces v3's literal
     10,000 for Mailpit (`--max`), smtp4dev (`--messagestokeep`) and Inbucket
     (`INBUCKET_STORAGE_MAILBOXMSGCAP`).
   - the captured documents that §6 and §7 cite: each tool's operation routes
     and its wait or push channel. The rules of 0093 §1 and 0130 §2 apply to
     each document unchanged (path, size, sha256, attribution, recheck at
     use).
3. **Pairing.** Protocol v4 pairs only with lock v5. Protocol v3 still pairs
   only with lock v4, and v2 only with lock v3.
4. **History.** When v4 and lock v5 land, the v3 and lock v4 bytes move to
   `docs/evals/history/2026-11-07-protocol.v3.json` and
   `docs/evals/history/2026-11-07-sources.lock.v4.json`, sha256 unchanged.
   The tests `FROZEN_PROTOCOL_V3_SHA` and `FROZEN_LOCK_V4_SHA` follow the
   files. #349's v3 collection does not wait for v4: whichever lands first,
   v3 is collected from its own frozen bytes, by the `--documents docs/evals`
   route the README already shows for v2.

### 2. Targets and products

1. **v3's nine targets, unchanged:** `swarmail`, `mailpit`, `mailhog`,
   `mailslurper`, `mailslurper-source-build`, `smtp4dev`, `inbucket`,
   `greenmail` and `alkemio-mailslurper`, with v3's products, executable
   digests, runtimes, labels and nine cyclic rotations. Every v3 label stays
   on its row (source strength, unpinned runtimes, registry integrity, the
   third-party image).
2. **The official MailSlurper row stays `does_not_start`.** Every v4 cell of
   that row is published as blocked, with no number, citing the same failure
   document as v3.
3. **The candidate** is `cargo build --release --locked --bin swarmail` of a
   committed, clean `main`. A dirty candidate refuses v4 collection by name.
   The 2026-10-30 v2 collection was admitted as raw measurement only because
   its tree was dirty; v4 makes that a refusal. Swarmail's launch flags
   (`--max-sessions`, `--max-per-inbox`) are part of the frozen protocol and
   appear in every launch receipt, as in v2.
4. **Caps.** Every target that has a cap flag is launched with the same cap,
   150,000 messages (Swarmail `--max-per-inbox 150000`). That is at least the
   largest fill (§6, 100,000) plus every measured message. A target with no
   cap flag stays `no_cap_observed`. The storage profile stays **unmatched**:
   each target keeps its own backend, and v4 says so in every report.

### 3. Resource enforcement: cgroup v2 under a delegated user scope

Every target in every v4 section runs under one enforced budget: **2 CPUs,
2048 MiB of memory, no swap, 4096 tasks**. The mechanism is a cgroup v2 leaf
per launch, owned by the driver.

1. **Setup.** The wrapper starts each chunk's driver (§11) as
   `systemd-run --user --scope -p Delegate=yes --unit=mail-compare-<run>-<chunk> -- <driver …>`.
   The driver checks at start that it runs in a cgroup v2 hierarchy
   (`cgroup2fs`) whose delegated controllers include `cpu`, `memory` and
   `pids`. It moves itself into a leaf `<scope>/driver`, enables
   `+cpu +memory +pids` in the scope's `cgroup.subtree_control`, and creates
   one leaf `<scope>/target-<launch-id>` per launch.
2. **Limits on the target leaf:** `memory.max` 2147483648, `memory.swap.max`
   0, `memory.oom.group` 1, `cpu.max` `200000 100000`, `pids.max` 4096. The
   driver reads each value back after writing it, and records it in the
   launch receipt.
3. **Joining.** In the child's `pre_exec`, before `exec`, the child writes
   `0` to the leaf's `cgroup.procs` with `libc::open`/`libc::write`
   (async-signal-safe), then sets its CPU affinity with
   `libc::sched_setaffinity` to the chunk's two target CPUs, then applies the
   existing `setrlimit(RLIMIT_NOFILE)`. Every thread and every descendant is
   born inside the leaf and inherits the affinity.
4. **CPU placement.** cpuset is not delegated to user managers on the
   dispatcher host. It was read on 2026-11-16: `cgroup2fs`, kernel 7.0,
   systemd 259, and `user@.service` has `Delegate=pids memory cpu`. Two CPUs
   are therefore enforced twice. Affinity confines the target to two CPUs,
   which is also what Go's `GOMAXPROCS`, the JVM and .NET read as the
   processor count. `cpu.max` is the backstop if a process widens its own
   affinity, and `cpu.stat`'s `nr_throttled` records it if that happens. The
   two target CPUs are two distinct physical cores of the chunk's CPU set
   (`topology/thread_siblings_list`), and their SMT siblings stay idle. The
   clients and the driver get the rest of the set. The layout is recorded in
   `host.json` (§12).
5. **Cleanup gains a proof.** Teardown keeps the 0092 §6 / 0093 §7 sequence
   (SIGTERM to the group, grace, SIGKILL, reap, listener and scratch proofs),
   then writes `1` to the leaf's `cgroup.kill`, requires `cgroup.procs` to be
   empty, and removes the leaf. An empty leaf proves that no process escaped
   the process group, which a process-group kill alone cannot show (a child
   that calls `setsid`). `cgroup_removed` joins the cleanup receipt. If the
   leaf cannot be emptied, cleanup is unknown, and admission stops.
6. **Why this mechanism, for every target.** All nine targets run as native
   children of the driver (0130 §5): Go executables, GreenMail on the pinned
   JRE, smtp4dev's self-contained .NET bundle, Alkemio's binary on the pinned
   musl loader, and the Rust candidate. A cgroup sees processes and threads,
   not runtimes, so one mechanism enforces and accounts all of them alike,
   including the JVM's and .NET's helper threads. The driver stays the one
   owner, parent and reaper. systemd creates the driver's scope once and
   supervises nothing of the target, so this adds no second supervisor and is
   not the hostile confinement that 0093 §7 rejects. The code is `std::fs` on
   cgroupfs plus `libc`, which the bench already uses, so no package is
   added.
7. **Refusal.** Off Linux, or without a delegated cgroup v2 hierarchy with
   `cpu`, `memory` and `pids`, v4 collection refuses by name
   (`resources: no delegated cgroup v2 (cpu memory pids)`). It never falls
   back to an unenforced run. The `Resources` record of v4 states
   `enforced: true`, `profile: enforced`, `mechanism: cgroup_v2_user_scope`,
   the limits, and `cpu_placement: affinity_plus_quota`.
8. **Scratch on disk.** Each launch's owned scratch must sit on a disk-backed
   filesystem. A tmpfs scratch refuses (`statfs`), because tmpfs pages are
   charged to the leaf as `shmem` and would distort the memory figures.

### 4. What is sampled, and at which loads

1. **Per launch, continuously.** A sampler task in the driver, on the client
   CPUs, reads the target leaf every 100 ms: `memory.current`, `anon`, `file`
   and `kernel` from `memory.stat`, and `pids.current`. At the start and end
   of every measurement window it reads `cpu.stat` (`usage_usec`,
   `user_usec`, `system_usec`, `nr_throttled`, `throttled_usec`) and
   `memory.events` (`max`, `oom`, `oom_kill`). At teardown it reads the
   leaf's lifetime `memory.peak`. The sampler's own CPU is charged to the
   driver, not to the target. Samples are rows in `samples.jsonl`.
2. **Per window.** Every measured window carries its target CPU time (user,
   system, total), the sampled peak and mean of `memory.current` and `anon`,
   and the OOM and throttle counts over the window. A window is a throughput
   cell's send-and-verify window (§5), an API cell (§6), a wait profile
   instance (§7) or a test-execution suite (§8). An `oom_kill` or a
   target-side crash during a window is a measured outcome of that cell,
   `oom_killed` or `target_exited`. It is published as a row and never
   retried.
3. **Idle points.** After readiness, the driver waits 5 s with no traffic and
   records the mean `memory.current` and `anon` over the last 2 s
   (`idle_ready`). The API section records the same point after each fill
   level is reached (`idle_fill_0`, `idle_fill_1000`, `idle_fill_10000`,
   `idle_fill_100000`). Each idle point also records the scratch tree's
   allocated bytes (`st_blocks × 512`): the store's disk footprint.
4. **Startup.** `ready_ns` as today, plus the target CPU time consumed up to
   readiness.
5. **Fixed facts per target**, computed once per collection from the pinned
   bytes by a `footprint` mode, with no measurement window:
   - *download bytes*: the archive, jar or executable a user fetches. For the
     image row, the sum of the compressed layer sizes in the captured
     manifest. For the candidate, the release binary itself.
   - *installed bytes*: the executable plus every pinned runtime tree it
     needs (the extracted JRE for GreenMail, the loader for Alkemio).
   - *runtime*: what the tool needs that is not pinned (host glibc for the
     MailSlurper source build, host libraries for smtp4dev's bundle). It is
     listed as "unpinned, not counted", never counted as zero.
6. **Loads.** The `cost` section reuses v3's throughput method (closed-loop
   sessions, one delivery outstanding each, exactly one row per message)
   under the enforced budget, at four profiles. Each profile has 100 warmup
   messages and 3,000 measured messages, 3 repetitions, a fresh instance per
   profile, v3's corpus and the same send and verify deadlines:
   `cost-c1-reused`, `cost-c8-reused`, `cost-c32-reused` and
   `cost-c32-fresh`. v3's 100- and 1,000-session profiles are not repeated in
   v4: they stay v3's, and 32 is the operator's bound.

### 5. The headline metric: resources per visible mail, at equal results

1. **Visible mail.** As in v2: an accepted message whose id is observed on the
   server after the send window, with subject, text and HTML checked.
2. **Equal results.** A cell is *at equal results* when every requested
   message was accepted, every accepted message is visible, and every visible
   message passed the fidelity check: requested = accepted = visible, with no
   refusal, loss or fidelity mismatch. Only cells at equal results are ranked.
   A cell that is not at equal results still publishes its resource figures,
   with the shortfall named beside them (refused, lost, fidelity, OOM,
   timeout). Its figure is never ranked against an exact cell. On v3's
   observations, the MailSlurper family's cells will not be at equal results,
   because of body fidelity, and that will be shown.
3. **Per target and cost profile**, the median over repetitions, with the
   minimum and maximum beside it:
   - `visible_per_cpu_second`: visible mail ÷ target CPU-seconds (user plus
     system) over the window. Its inverse, `cpu_ms_per_1k_visible`, is
     published beside it.
   - `peak_memory_mib`: the sampled peak of `memory.current` over the window,
     with peak `anon` beside it.
4. **Per target, from the idle points:** `idle_memory_mib` (`idle_ready`) and
   `mib_per_1k_retained` = (`idle_fill_N` − `idle_fill_0`) ÷ N × 1000 at the
   largest fill N the target reached, labelled with that N. Each is given for
   `memory.current` and for `anon`, with the disk footprint per 1,000
   retained messages beside them.
5. **Per target, fixed:** download bytes, installed bytes, unpinned runtime,
   and startup (ready ms, and CPU-ms to ready).
6. **The proposed headline row** is `cost-c8-reused`: visible mail per
   CPU-second and peak memory under the enforced 2 CPU / 2 GiB budget, then
   idle memory, MiB per 1,000 retained messages, installed size and startup.
   Every figure cites its run id, cell and denominator (0091 §7). Which
   profile leads is the operator's ruling (see the open questions).

### 6. API level, no model

1. **Operations.** Each operation has an exact-result check. A wrong or
   partial answer is a failure row (`wrong_result`), never a fast row.
   - `list`: all mail of the measured recipient. That recipient holds K = 10
     messages. The check is that the returned id set equals the expected ten
     after the client's documented filter and paging to completion.
   - `search`: recipient AND subject token. The check is exactly the one
     expected id.
   - `get`: one message by id. Subject, from, to, text and HTML must equal
     what was sent, under v3's fidelity rules. A mismatch the v3 records
     already document is `inexact_fidelity`: its latency is kept, and the
     cell is not at equal results.
   - `extract_code` and `extract_link`: the six-digit code, and the URL under
     a fixed label, of one message. Swarmail answers from fields extracted at
     ingest (0005). For a competitor, the client reads the message and runs
     the frozen extractor (the eval oracle's `six_digit_code` and
     `labelled_url`), and that time is counted.
   - `delete`: one message by id. After the window, an untimed check confirms
     that it is gone and that the other measured mail is not.
   - `clear`: the narrowest documented clear, labelled with its `scope`:
     `recipient` (or Swarmail's inbox) where the tool offers one, else `all`.
     After the window, an untimed check confirms the scope's mail is gone and
     nothing outside a `recipient` scope is.
2. **Surfaces.**
   - `native`: each tool's documented HTTP API, with every route cited in a
     lock v5 document. Swarmail uses its REST API. GreenMail uses the REST
     read route of its pinned OpenAPI (0130's correction of record), not v3's
     POP3 path, which stays v3's.
   - `mcp`: the surface the agent suite uses. Swarmail is served natively at
     `POST /mcp`. Mailpit, MailHog and the MailSlurper source build are
     served through their 0129 adapters behind the eval runner's bridge, so
     the bridge hop is in the time and is stated. Every target speaks
     revision 2025-03-26, the adapters' only revision. smtp4dev, Inbucket,
     GreenMail and the Alkemio image have no adapter. Their `mcp` rows are
     published as `no MCP surface`.
3. **Unsupported is a row.** Each (target, surface, operation) is
   `supported` with a citation, or `not_supported` with a citation. The
   adapters' missing `delete` and `clear` are `not_supported (adapter, 0092 §3,
   0129 §5)`. A missing per-recipient listing, search or clear is
   `not_supported`, and the client does what the tool's documents allow (a
   complete scan filtered on the client, or a global clear), labelled. Per-test
   inboxes, server-side extraction and server-side waits are capability rows
   of their own. Protocol v4 freezes only when no cell is `not_inspected`.
4. **Store fill levels:** 0; 1,000; 10,000; 100,000. Fill mail is v3's corpus
   from the frozen seed, sent over SMTP at 8 reused sessions, outside every
   measured window. It goes round-robin to 100 background recipients that are
   never the measured recipient. With Swarmail's per-test inboxes (0004), and
   Inbucket's per-mailbox store, the fill therefore lands outside the
   measured inbox, while a shared-mailbox tool lists or scans it. That is the
   product difference being measured, and the report says so. A target that
   cannot reach a fill level within 300 s publishes `fill_not_reached` with
   the count reached, and its cells at that level are blocked.
5. **Client concurrency:** 1, 8 and 32 closed-loop clients, each on its own
   keep-alive connection. A cell is 20 warmup operations (discarded), then
   100 measured operations or 5 s, whichever comes first. Operations cut off
   by the 5 s bound are `unstarted` and counted. `clear` with `scope: all` is
   measured once per fill level and repetition, as the last step. Its samples
   are published individually, not as quantiles. The measured messages carry
   a code and a link: v4's corpus adds one kind, `code_link`, a multipart
   message built from the eval fixture's templates.
6. **Reported per cell:** p50, p95 and p99 latency (nearest rank, successful
   operations only), the success, failure and unstarted counts by class,
   achieved operations per second, and target CPU-µs per operation from the
   cell's `cpu.stat` delta.

### 7. Waits: `wait-best`, beside `wait-common` and `wait-tight`

1. **Three wait profiles**, each with present, future and empty instances as
   in v2 (100, 100 and 20 per repetition; a 30 s deadline; 1 s for empty), 3
   repetitions, each profile on a fresh instance under the enforced budget:
   - `wait-common`: v3's common 100 ms poll for every target, Swarmail
     included. Kept so that the poll-versus-push difference is explicit.
   - `wait-best`: each target's best documented wait (2 below).
   - `wait-tight`: the same poll at 10 ms for every target, labelled as no
     tool's documented method. It shows what a faster poll buys, and its CPU
     cost on the target, so a push-versus-poll gap is not merely the choice
     of 100 ms.
2. **Selection for `wait-best`**, in this order:
   1. `native`: a blocking server wait route that is cited. Swarmail's REST
      await (0002) is the only one known today.
   2. `stream`: a documented push channel (websocket, server-sent events or
      similar) whose route, producer call site and client registration are
      cited in lock v5 documents, and which a real-binary proof against the
      pinned bytes shows firing after a delivery. The client discipline does
      not depend on the channel being lossless. It subscribes and awaits the
      channel's cited readiness signal, then performs one complete scan, then
      rescans after every event, after every reconnect, and on a 1,000 ms
      backstop timer. The scan is authoritative, and an event only wakes it.
      Each observation records how it was seen (`initial_scan`, `event`,
      `reconnect` or `backstop`), so a dropped notification shows as a
      backstop observation. This meets 0092 §5 ("subscribe before initial
      scan, prove readiness and rescan after gaps") and removes the reason
      0093 §4 kept best-wait blocked: the reviewed Mailpit and MailHog hubs
      drop slow clients and replay nothing, so losslessness can never be
      shown, but under this discipline it does not need to be.
   3. `poll`: otherwise, the common 100 ms poll, labelled "no documented
      wait", with the citation that shows the absence (a `not_supported`
      `native_wait`) or the gap.
   The repository's records name candidates without deciding them. They are
   the Mailpit and MailHog channels already reviewed
   (`docs/evals/README.md`, *What closes the remaining rows* §2), and the
   `native_wait` rows protocol v3 leaves `not_inspected` (smtp4dev, Inbucket,
   the Alkemio image). Every row is decided from pinned bytes before freeze,
   and no upstream fact is written from memory (0130's rerun addendum).
3. **Measures.** The primary figure is SMTP `250` → the waiting client's
   return (`ack_to_return`) for future mail. v2's present and future
   latencies and its signed ack offsets are kept as defined. Each wait also
   records three outcomes: `missed` (no return by the deadline: censored, as
   v2's timeout), `duplicate` (the expected message returned more than once
   in one answer) and `unrelated` (another message returned). The target's
   CPU during each profile is in its window (§4), so the cost of tight
   polling is visible.
4. **Swarmail over MCP.** `swarmail_wait_for_email` is measured in the API
   section's `mcp` surface as a `wait` operation (future mode only, at
   concurrency 1, 8 and 32). The competitors' adapter waits are measured
   beside it: each is the labelled poll of 0129 §3.

### 8. Test execution

1. **The reference suite** is five flows of the eval fixture, solved by the
   oracle's existing scripted solutions: `otp-backlog`, `recipient-crowd` and
   `digest-lookalike` (the hard tier, 0117), and `reset-login` and
   `magic-login`. No new scenario code is written. A test is: the fixture app
   sends (the trigger), the client waits with the target's `wait-best`
   method, reads, the oracle's logic asserts and acts, the fixture's
   app-state scorer judges (0055), and the client cleans up.
2. **The run.** 100 tests per run, 20 per flow, in an order drawn from a
   frozen seed. Parallelism 1, 8 and 32: that many workers draw from one
   queue. Each worker has its own fixture app instance, started before the
   suite clock. Each run gets a fresh target instance under the enforced
   budget. There are 3 repetitions. The per-test deadline is 30 s, and the
   suite deadline is 540 s.
3. **Isolation, as each tool offers it.** Swarmail gives each test its own
   inbox through the fixture's SMTP AUTH username (0004). A shared-mailbox
   tool gives each test its own recipient, `test-<n>@suite.invalid` with `n`
   unpadded. The client uses the tool's documented filter where one is cited,
   then an exact recipient match. The recipient scheme is frozen and published
   with the protocol.
4. **Cleanup** uses the narrowest documented scope: Swarmail clears its own
   inbox; a tool with delete by id deletes the test's own messages. A tool
   with only a global clear runs it after each test at parallelism 1. At 8
   and 32 it runs no per-test cleanup and one global clear after the suite,
   because a parallel suite on one shared mailbox cannot do otherwise. That
   policy is a label on the row.
5. **Counted.** The outcome classes are `pass`, `timeout`, `wrong_message`
   (the assertion ran on mail that is not the test's own, or on the wrong
   content), `interference` (the test failed because another test's mail or
   cleanup reached it: foreign mail passed the client's filters, or its own
   accepted mail was removed by a foreign scope) and `harness` (fixture,
   transport or launcher). `foreign_seen` is reported per test: other tests'
   messages that the tool's own filter returned and the exact match dropped.
   It is an observation, not a failure.
6. **Measured:** suite wall time (first test start to last test end), per-test
   wall time, per-test wait time (wait call → return) and `ack_to_return`,
   failures by class, the target's CPU-seconds and peak memory over the suite
   window (§4), and the client process's CPU-seconds (from `rusage`) as a
   secondary column, which is where a polling client's own cost shows.

### 9. Fairness rules

These rules add to 0091's.

1. Same host, same chunk shape, same CPU layout and the same enforced budget
   for every target. Target order follows v3's cyclic rotations by
   repetition.
2. **One client per tool.** It is written to that tool's pinned documents,
   with every route cited. It is used in the API section, `wait-best` and
   test execution alike, reviewed in the protected review, and frozen by
   digest (`clients_sha256`, one per client module) before collection.
3. The generic client techniques are allowed to every tool alike: HTTP
   keep-alive, the largest documented page size, and a server-side filter
   where one is cited. No tool's client gets a cache, prefetch, index, hint or
   extraction that another tool's client is denied. Server-side extraction
   and per-test inboxes are product features, measured as such and labelled.
4. Every answer is checked exactly. Warmup is discarded. Every started
   operation keeps its row (0091 §1).
5. No tuning after data is seen. A changed method, fact or client is a new
   protocol version (0130's stop trigger S12).
6. **Losses are published with wins.** Every cell is published, including
   blocked, `not_supported`, `no MCP surface`, `fill_not_reached`,
   `oom_killed` and inexact cells. The write-up lists, before the wins, every
   metric on which Swarmail is not best.
7. Agent-session wall time is never used as a server measure, in v4 or in the
   headline.

### 10. Frozen before collection

`status: frozen` and `unresolved: []` require all of the following. Each is
held by a content hash in the tests (`FROZEN_PROTOCOL_V4_SHA`,
`FROZEN_LOCK_V5_SHA`) and recorded in the write-up.

- the protocol: sections, profiles, counts, fill levels, concurrency and
  parallelism levels, deadlines, operation definitions and their checks, the
  `code_link` corpus kind, the seed, and the test recipient scheme;
- the capability table, with no `not_inspected` cell;
- each target's `wait-best` method, with its justification and citations;
- `clients_sha256`;
- the budget, the mechanism, the CPU-layout rule and the sampling interval;
- statistics, the headline definition and the headline profile;
- the chunk plan and the per-chunk deadline;
- lock v5, including every capped target's 150,000 cap;
- the candidate commit, at collection time, in the manifest.

### 11. Collection: one command, bounded chunks

1. `scripts/compare-mail.sh collect-v4 --output DIR --bin NAME=PATH…
   --runtime NAME=DIR…` reproduces the whole v4 run. It runs a fixed,
   protocol-derived chunk plan. A chunk is one driver or eval process, for
   one of: (section `cost`, target, repetition), (`api`, surface, target,
   repetition, fill level), (`waits`, target, repetition) or (`testexec`,
   target, parallelism, repetition). Each chunk runs inside the systemd scope
   of §3, under `timeout 600` and `taskset` on at most `nproc/4` CPUs, never
   more than 32. `/proc/loadavg` is read before and after each chunk. No
   process the command starts runs longer than 10 minutes or uses more than
   32 CPUs.
2. **Size**, for 8 launchable targets and 3 repetitions: 24 `cost`, 96
   `api`/`native`, 48 `api`/`mcp`, 24 `waits` and 72 `testexec` chunks, 264
   in all. Most finish well inside their bound. The expected total is about
   one working day on the dispatcher host, and the ceiling is the bound
   times the count. The wrapper prints the plan, and `--dry-run` launches
   nothing.
3. **Exit codes.** A target's own failure in a chunk (OOM, crash, a timeout,
   a fill not reached) is a measured row, and the chunk exits 1. An
   infrastructure, cleanup or interrupt failure exits 2 and stops the run as
   incomplete. An incomplete run is never resumed, overwritten or given an
   invented suffix (0091 §6). A new run starts empty.
4. **Admission.** `mail_compare admit-v4 DIR PROTOCOL` recomputes the plan,
   requires one sealed chunk per planned coordinate and a cleanup receipt
   (with `cgroup_removed`) per launch, rechecks every executable digest, and
   recomputes every derived figure of §5 from the rows. A report that differs
   is refused, naming its first differing path.

### 12. Evidence and receipts under `docs/evals/`

- `protocol.json` (v4, frozen) and `sources.lock.json` (v5). The v3 and
  lock v4 bytes move to `history/` (§1.4).
- `sources/<target>/`: the added lock v5 documents (§1.2).
- `v4-<YYYY-MM-DD>.md`: the dated write-up. It holds the method as run,
  losses first, every table with run id and denominator, the claim scope
  (official artifacts as pinned, unmatched storage, the enforced 2 CPU /
  2 GiB budget), and the one reproduce command.
- `v4-<YYYY-MM-DD>/`, with these files:
  - `manifest.json`, `index.json` and `report.json`, plus one
    `report-<section>.json` per section;
  - `chunks.json`: every chunk's coordinate, command, exit, wall time and load
    before and after;
  - `launches.json`: every launch's argv, limits read back, CPU layout and
    cleanup receipt;
  - `footprint.json`: the fixed facts of §4.5;
  - `host.json`: kernel, systemd version, CPU model, `nproc`, the SMT layout,
    the CPU ids per role and the frequency governor;
  - `samples.sha256`: the sha256 and byte count of `samples.jsonl`, and where
    it is kept. Raw samples above 50 MiB stay out of git, as #349 does for
    the 284 MB v2 file. Smaller ones are committed.
  - `reproduce.txt`: the exact command.
- `docs/guide/benchmarks.md` and `docs/evals/README.md` point at the
  write-up. Their "no comparison figure may be quoted" lines change only by
  the operator's ruling (§13).

### 13. Publication and the README headline

1. v4 results feed #349's headline. The README claim, and lifting the "no
   figure may be quoted" lines, remain the operator's ruling. This record
   proposes only the shape and the rules.
2. **Shape.** Directly under the tagline, one table. It leads with cost to
   operate (§5.6's row), followed by:
   - the API `get` and `search` p50 and p95 at fill 10,000 and concurrency 8,
     native surface;
   - the `wait-best` future-mail `ack_to_return` p50 and p95, with each
     tool's method named;
   - test-execution suite wall time and failures at parallelism 8.
   Each figure links its run id and cell. Swarmail's losses are in the same
   table as its wins. One line says that agent success is level across
   servers (the 2026-11-09 run), and nothing ranks servers by session time.
3. Every quoted number names its denominator, configuration and claim scope
   (0091 §7), and anyone can reproduce it with the one command of §11. v2 or
   v3 throughput may be cited beside v4 only as a separately labelled
   unenforced run, never merged into a v4 figure.

## Non-goals

- No agent session, paid run or model in any v4 section. The cost of the
  agent surface (18 Swarmail tools against the adapters' 3–4) needs usage
  capture (0129 §10) and is not measured here.
- No change under `src/`, to a frozen guarantee or to any server behaviour.
  No package is added to either lock, and `deny.toml` is unchanged.
- No MCP adapter for smtp4dev, Inbucket, GreenMail or the Alkemio image, and
  no new tool in an existing adapter.
- No matched storage profile, no durability or accept==stored claim for any
  competitor (0130 §7), and no equivalence claim.
- No Docker or other container runtime, no hostile confinement, and no second
  supervisor.
- No TLS, webhook, chaos or hostile-body campaign across targets.
- No profile above 32 sessions, clients or workers. v3 keeps its 100- and
  1,000-session profiles.
- No collection on macOS or without delegated cgroup v2.
- No edit of any v2 or v3 byte, and no merge of v2, v3 and v4 cells.

## Rejected, with the cost

- **Docker or OCI limits (`--cpus`, `--memory`).** A container is the
  daemon's child, which needs the second supervisor 0092's synthesis rejects.
  Only the Alkemio row has an image: the others would need images built,
  which are artifacts no lock pins. 0130 §5 already chose native runs. Cost:
  the cgroup code is ours to write and test.
- **`setrlimit` for memory and CPU.** `RLIMIT_AS` bounds virtual address
  space, which the JVM, Go and .NET reserve far beyond what they touch, so it
  would fail them spuriously. `RLIMIT_CPU` is cumulative, not a rate.
- **`rusage` of the reaped group as the source.** It exists only after exit,
  its `ru_maxrss` is the largest single process and not the group, it gives
  no samples over time, and it enforces nothing. It stays only as the client
  process's secondary CPU column.
- **One `systemd-run --scope` per target launch.** It would create hundreds
  of transient units, and their accounting would have to be found and read
  across units. Leaves under the driver's one delegated scope keep creation,
  limits, sampling and removal in one owner.
- **Asking for cpuset delegation (`Delegate=cpuset` on `user@.service`).** It
  would be a host change the realm does not own. Affinity plus `cpu.max` is
  available today. The operator may still add it (see the open questions).
- **An unenforced, accounting-only pass beside the enforced one.** Its
  figures depend on the host's core count (128 here), so they cannot support
  "under the same budget". Cost: v4 shows no scaling beyond 2 CPUs.
- **A tight poll as the competitors' `wait-best`.** No tool's documents name
  it. It is published as its own labelled profile instead.
- **Concurrency 10 and 100 (#351).** 100 exceeds the operator's bound, and
  1, 8 and 32 match the test-execution parallelism.

## Implementation, sized as delivery stories

Story A is compatible work under 0045 §8, and so are stories B and D. Story C
waits for acceptance (*Holds*). Each story runs every house gate `--locked`.
Every real proof is `#[ignore]`d, fails rather than skips without its bytes,
and runs one at a time under `timeout 600 taskset -c 0-31` with the load
recorded. A PR that changes `scripts/` is held for the operator.

1. **A — protocol v4, lock v5, enforcement and cost.**
   - `benches/mail_compare/protocol.rs`: `PROTOCOL_VERSION_4` and its
     sections, the v4 `Resources` fields, the capability table, the headline
     definition, `clients_sha256`, lock v5's placeholder, pairing, and the
     validators and refusals.
   - new `benches/mail_compare/resources.rs`: cgroup v2 detection, leaf
     creation, limits and read-back, the `pre_exec` join and affinity, the
     sampler, the `cpu.stat`, `memory.stat` and `memory.events` parsers,
     `cgroup.kill` cleanup, and footprint facts.
   - `targets.rs`: the launcher joins the leaf, and the cleanup receipt gains
     `cgroup_removed`.
   - `runner.rs`, `records.rs`, `report.rs`, `stats.rs`: resource rows, the
     derived §5 figures, and v4 admission.
   - `benches/mail_compare.rs`: the `hold` mode (launch one target under the
     budget, print its endpoints as one JSON line, sample, and tear down with
     a receipt on stdin EOF), the `footprint` mode and `admit-v4`.
   - `scripts/compare-mail.sh`: `collect-v4` with its chunk plan, scope,
     bounds and ledger.
   - `tests/mail_compare.rs`: validator refusals and parser fixtures, plus
     real proofs that a memory hog is `oom_killed` at 2 GiB, that a spinner
     stays within 2 CPUs, and that a `setsid` escapee is removed by
     `cgroup.kill`.
   - The v4 section of `docs/evals/README.md`.
2. **B — API level.**
   - `benches/mail_compare/clients/`: one module per API family, holding the
     native operations with typed exact results, every route cited.
   - `benches/mail_compare/api.rs`: fill, cells and checks for the `native`
     surface.
   - The eval crate compiles the same client modules by `#[path]`, using only
     packages both locks already hold, so each tool has one client. Its
     `api-mcp` subcommand (`evals/src/apibench.rs`, `evals/src/main.rs`)
     measures the `mcp` surface through `McpClient` and the bridge, against a
     target held by `mail_compare hold` or by an adapter.
3. **C — `wait-best` (waits for acceptance).**
   - The lock v5 wait documents.
   - Closing every `not_inspected` `native_wait` row.
   - `clients/stream.rs`: a minimal RFC 6455 client and a server-sent-events
     reader on the tokio already in the tree, with the accept key checked
     through `ring`, which is already locked.
   - `Observation::Stream` and the backstop.
   - The `wait-tight` profile.
   - A real-binary proof per stream row.
4. **D — test execution.**
   - `evals/src/testexec.rs` and a `MailSource` over the shared clients
     (`evals/src/native_source.rs`), reusing the fixture, the oracle
     solutions and the scorer unchanged.
   - The parallel queue, the isolation and cleanup policies, and outcome and
     `foreign_seen` accounting.
   - The `testexec` subcommand.
   - A real Swarmail run and one real competitor run, each bounded.
5. **E — freeze and collection (operator-run, after A–D merge).**
   - Freeze v4 and lock v5.
   - Run `collect-v4` on committed, clean `main`, admit, and publish under
     §12.
   - The README headline follows as the operator's separate ruling (§13).

## Proof and delivery

Each story adds this record's index row if it is missing, and validates the
decision inventory (`tests/store_contract_docs.rs`). No accepted decision's
body is edited. Pointer addenda on 0093 and 0130 are added only when this
record is accepted. No paid work, collection, push, merge, publication, tag,
issue closure or acceptance is authorized by this record.

## Open questions for the operator, at acceptance

1. **Concurrency 1, 8 and 32** for the API section, in place of #351's 1, 10
   and 100. Proposed because of the 32-worker bound.
2. **One enforced profile only.** Should v4 also run an unenforced,
   accounting-only pass?
3. **The headline profile.** `cost-c8-reused` is proposed. Should a cell that
   is not at equal results (for example the MailSlurper family's fidelity)
   appear unranked, or not appear?
4. **`wait-tight` at 10 ms.** Keep it, or drop it.
5. **The stream backstop interval** of 1,000 ms.
6. **The 150,000 cap.** It changes Mailpit's, smtp4dev's and Inbucket's
   launches from v3's 10,000 through lock v5's placeholder.
7. **Enforcement.** Confirm that a driver-owned cgroup leaf is the "requested
   enforced profile" 0092 §2 anticipates, and not the "machinery to
   manufacture resource/storage parity" its synthesis rejects. Storage stays
   unmatched. Alternatively, add `Delegate=cpuset` to `user@.service` on the
   collection host, so that CPUs are pinned by the cgroup itself.
8. **GreenMail's v4 read path:** REST, per 0130's correction of record. v3
   keeps POP3.
9. **Test cleanup** for a tool with only a global clear: per test at
   parallelism 1, once after the suite at 8 and 32.
10. **Time.** About one working day of host time for 264 bounded chunks at 3
    repetitions. Fewer repetitions shorten it.
11. **Raw samples:** commit them below 50 MiB, keep them out of git above.
12. **MCP adapters** for smtp4dev, Inbucket, GreenMail and the Alkemio image
    stay a non-goal. Their `mcp` rows read `no MCP surface`.

## Acceptance — 2026-11-16 (operator)

The operator accepted this record as proposed ("Accept all as proposed"),
answering every open question above with the record's own proposal:

1. API concurrency is 1, 8 and 32.
2. One enforced profile only; no unenforced accounting pass.
3. The headline profile is `cost-c8-reused`. A cell not at equal results is
   published unranked, with its shortfall named.
4. `wait-tight` at 10 ms is kept.
5. The stream backstop interval is 1,000 ms.
6. The 150,000 cap holds, through lock v5's placeholder.
7. A driver-owned cgroup v2 leaf is the requested enforced profile of 0092
   §2. Storage stays unmatched, and the collection host keeps its current
   delegation (no `Delegate=cpuset`); CPUs are pinned by affinity.
8. GreenMail is read over REST in v4; v3 keeps POP3.
9. A tool with only a global clear cleans per test at parallelism 1, and once
   after the suite at 8 and 32.
10. About one working day of host time at 3 repetitions is accepted.
11. Raw samples are committed below 50 MiB and kept out of git above.
12. MCP adapters for smtp4dev, Inbucket, GreenMail and the Alkemio image stay
    a non-goal.

Story C no longer waits: with acceptance, stories A to D are all admissible
work, and the pointer addenda on 0093 and 0130 are added with this note.
Story E (freeze and collection) stays operator-run after A to D merge, and
the README headline stays a separate operator ruling (§13).

## Addendum 2026-11-18 (operator ruling): host findings of story B

The first delegated-host runs of story B's real proofs raised two questions
the accepted text did not answer. The operator ruled on both on 2026-11-18;
the text above is unchanged.

- **MailSlurper's rewritten single body is `inexact_fidelity`.** Under v3's
  record that MailSlurper "keeps one decoded body" and that its "body
  fidelity is reported per message, not exact": for the MailSlurper family,
  a multipart message answered with one body (the HTML part, possibly with
  attributes such as `rel="nofollow"` added) and the other part absent is
  `inexact_fidelity`. Its latency is kept, and the cell is not at equal
  results. The ruling is family-specific and otherwise exact: a wrong
  subject, sender or recipient, or a body that is not the sent HTML apart
  from the documented attribute rewrite, stays `wrong_result`. The frozen
  extractors read the kept HTML, as text.
- **An idle gap before each MCP cell.** Swarmail's MCP tool rate is a fixed
  window of 1,024 calls a second, and on the host a fast chunk filled one
  window within a second and every later cell's warmup was refused in it.
  Before each MCP cell the surface now idles at least one second, outside
  the warmup and every measured or resource window, and within the chunk's
  deadline (a cell the deadline reaches during the gap is cut, never
  started). Every cell therefore starts in a fresh window, and a refusal it
  shows is its own load's. The native surface has no such limit and no gap.

## Addendum 2026-11-19 (operator ruling): story B's open host rows and MCP cleanup

Story B's final host run (PR #383, 13 proofs at 050b522) left two questions
the accepted text did not settle. The operator ruled on both on 2026-11-19;
the text above is unchanged.

- **The source-built MailSlurper's API routes report `fill_not_reached`.**
  At §6.4's 1,000-message fill, the source-built MailSlurper never shows
  every message it accepted within 300 s, natively or through its bridge.
  That is §6.4's documented outcome, and it is these two routes' result at
  the protocol fill. The fill is not lowered for one tool. A lower level
  would no longer measure what every other target is measured on. The
  routes' operation matrix, exactness and waits are therefore unmeasured,
  and the report says so. The native and bridged host proofs pass exactly
  on that outcome, and on nothing weaker. A run that reaches the fill is
  still measured and judged like any other.
- **An MCP chunk's bridge and adapter cleanup is proved, not excepted.**
  collect-v4 keeps the holder as the only process of its chunk's delegated
  scope. `api-mcp`, the bridge and the adapters run outside it, and their
  cleanup today rests on `timeout`'s process-group signal. Before story E's
  collection, a bounded check after every MCP chunk proves that no process
  the chunk started survives it. A survivor is an infrastructure failure
  (exit 2, unsealed). The work is #385. Until it lands, no MCP chunk is
  collected.

## Addendum 2026-12-06 (record): story E's capability evidence (#431)

This addendum records facts under the accepted ruling. It rules nothing new,
and the text above is unchanged. Issue #431, part of #351 and #349, prepares
story E's freeze. The operator handed the dispatcher story E on 2026-12-06.
The dispatcher captured upstream files that day, and each cell below is
decided from bytes now in the repository, under its consuming pin's
`docs/evals/sources/<target>/`, with a lock v5 entry. That entry names the
file's size, sha256 and origin: a git blob of the tagged commit, or a member
of the release-1.15.0 source archive that lock v5 already cites.

| Cell | Decision | Citation |
|---|---|---|
| swarmail `raw_source` | supported | `repo:docs/guide/rest-api.md` (`GET /api/v1/messages/{id}/raw`, RFC 5322) |
| mailhog `retention_cap` | not supported | `mailhog-config.md` (the complete option table, no cap) and `mailhog-storage-memory.go` (the memory store removes mail only on request) |
| mailhog `raw_source` | supported (a whole message, no octet-fidelity claim) | `mailhog-apiv1.md` (`GET /api/v1/messages/{ message_id }/download`) and `mailhog-server-api-v1.go` (`download`) |
| inbucket `server_search` | not supported | `inbucket-rest-routes.go` (every REST route; none filters by recipient and subject) |
| greenmail `server_search` | not supported | `greenmail-openapi.yml` (every path; the folder read takes no search parameter) |
| alkemio-mailslurper `raw_source` | not supported | `alkemio-setup-services-listener.go`, `alkemio-setup-admin-listener.go` (every route) and `alkemio-service-controller.go` (the message route answers the HTML body) |
| alkemio-mailslurper `retention_cap` | not inspected | the image carries no source of its options |
| mailhog native `delete` | supported, by id | `mailhog-apiv1.md` (bodyless `DELETE /api/v1/messages/{ message_id }`, 200) and `mailhog-server-api-v1.go` (`delete_one`) |
| mailhog native `clear` | supported, scope `all` | `mailhog-apiv1.md` (bodyless `DELETE /api/v1/messages`, "Deletes all messages", 200) and `mailhog-server-api-v1.go` (`delete_all`) |
| mailslurper and mailslurper-source-build native `clear` | supported, scope `all`, `{"pruneCode":"all"}` | the listener (`DELETE /mail`), the controller (binds the request, answers 200 with the deleted count), `mailslurper-pkg-delete-mail-request.go`, `mailslurper-pkg-prune-options.go` (`all`, "All emails"), `mailslurper-pkg-prune-code.go` (the empty cutoff) and `mailslurper-pkg-s-q-lite-storage.go` (no date bound) |
| alkemio-mailslurper native `clear` | not inspected | the image registers `DELETE /mail`, but its `pkg/mailslurper` is not in the image |

The two cells left `not_inspected` keep the draft from freezing, as §6.3
and §10 require. Each names what the dispatcher must supply in the draft's
`unresolved` list and in `docs/evals/README.md`. The release's clear is
recorded beside its `does_not_start` result, and only the source build is
scheduled.

GreenMail's read paths are a recorded fact of the method, from acceptance
answer 8, and not an open item. The API and test-execution sections read
GreenMail over its REST API. The cost section's visibility check reads it
over POP3, as protocol v3 does.

The same change adds the 72 test-execution chunks to the collected plan
(264 in all, §11.2), records `clients_sha256` (one digest per client module)
and empties the driver's owed sections. It does not freeze. The draft keeps
its status, and the active protocol and lock stay v3's.

One cell v3 decided is noted for the operator, not changed. The release and
source build's `raw_source` is `not_supported`, citing the listener, but the
same listener registers `GET /mail/:id/messageraw`.

## Follow-up 2026-12-06 (record): #431's review corrections

This follow-up records factual corrections from #431's review. It rules
nothing new, and every byte above it, the addendum included, is unchanged.

**MailHog's native read.** The same captured `mailhog-apiv1.md` documents
`GET /api/v1/messages/{ message_id }`, "Returns an individual message
including message content", and `mailhog-server-api-v1.go` registers
`GET /api/v1/messages/{id}` to `message`, whose handler loads the requested
id (`apiv1.config.Storage.Load(id)`) and marshals what it loaded. So the
method is settled under §§6.1–6.3 and 9.2 before collection. Native `get` is
that one bounded, bodyless request (`by_id`). `extract_code` and
`extract_link` time the same read plus the frozen extractor
(`client_extract`). The client checks the decoded `ID` against the requested
id before the shared dispatch names the result. A reply naming another
message, identical content included, is a `wrong_result` with no successful
latency. A failed read ends its sample, with no listing sent in its place.
The earlier store scan could spend a sample window at 100,000 messages
paging unrelated mail. The MCP surface keeps 0129's published adapter
inventory, which has no read tool. Its `get` stays the labelled scan of
`mailhog_list`, and its extractions pay for that scan. The adapter's
evidence gap dates from lock v3, which captured no API v1 document.

**MailSlurper's inherited `raw_source`.** The draft's `unresolved` list now
holds this as its own entry, so the freeze check sees it. Both the official
release and the source build record `raw_source` as `not_supported`, citing
`mailslurper-setup-services-listener.go`. That listener registers
`GET /mail/:id/messageraw`, and `mailslurper-service-controller.go`'s
`GetMailMessageRaw` answers it, as HTML, with the body column that
`mailslurper-pkg-s-q-lite-storage.go`'s `GetMailMessageRawByID` reads. Both
cells stay as recorded until the operator rules from that evidence whether
the returned representation meets the `raw_source` definition. Both then
follow that one ruling. The draft's open items are now five: the two
Alkemio cells, this ruling, the freeze and the collection.

**Alkemio's `raw_source`, narrowed.** `alkemio-setup-services-listener.go`
and `alkemio-setup-admin-listener.go` inventory the documented HTTP routes,
and they document no source-returning route (no `messageraw`, download or
source path). In `alkemio-service-controller.go`,
`GET /mail/{id}/message` answers the HTML body. `GET /mail/:id` answers a
JSON `MailItem` of the fork's own `pkg/mailslurper`, and the image carries
no definition of it. The negative covers the documented HTTP surface only.
That record's fields, and whether any of them holds the delivered octets,
are not established. Settling them would need the fork's `MailItem`
definition or the pinned binary's response.

**The release's clear, qualified.** `mailslurper-pkg-prune-options.go` names
`all` "All emails". `mailslurper-pkg-prune-code.go` converts `all` to an
empty cutoff, and `mailslurper-pkg-s-q-lite-storage.go` binds no date
parameter for an empty cutoff. The SQL predicate itself (`getDeleteMailQuery`)
is in no capture. So the evidence for "all mail" is the option list's
statement and the absent date bound. The whole-store postcheck, not the
reply, decides every measured clear.

**GreenMail, as the draft states it.** The draft's claim now reads that
GreenMail is read over its REST API in the API and test-execution sections
and over POP3 in the cost section's visibility check (§6.2, acceptance
answer 8). An earlier draft sentence said only POP3.

## Addendum 2026-12-06 (record): the Alkemio cells from the pinned binary (#432)

This record adds facts from bytes in the repository. It rules nothing new,
and every byte above it is unchanged. It does not freeze: the draft keeps
its status, and the active protocol and lock stay v3's.

**What was supplied.** The dispatcher observed two pinned executables on
its host on 2026-12-06, each on a fresh SQLite store with the config lock v5
declares for it. They were the Alkemio executable (sha256
`1c7556f3…f46db6379`, lock v5's `executable_sha256`) on its musl loader
(sha256 `0273b534…0e2e91a3`, lock v5's checked runtime member), named in
`alkemio-observe-binaries.sha256`, and the source build (sha256
`eb6cd97d…f2a458ff`, lock v5's), named in
`mailslurper-observe-binaries.sha256`. It also read the Alkemio
executable's own DWARF data and symbol table, and supplied three source
files the image carries beside the executable. Every file was checked
against its manifest (size and sha256). Each file a cell or this record
cites moved under its consuming pin's `sources/<target>/`, with a lock v5
document entry that says what it is: an image member, a host inspection of
the executable's bytes, a launch input, or a reply observed from the pinned
executable. The replies carry server-chosen message ids and `Date` headers,
so they record that one run and are not reproducible bytes. No check
pretends otherwise. Files nothing cites were removed with the staging
directory: the version, count and exit steps, the source build's other
steps and config, both server logs, the procedure and the extraction
filter.

| Product and cell | Decision | Evidence |
|---|---|---|
| alkemio-mailslurper native `clear` | supported, scope `all`, `{"pruneCode":"all"}` | `alkemio-setup-services-listener.go` (`DELETE /mail`) and `alkemio-service-controller.go` (binds the request, answers 200 with the deleted count). The observation names the executable and loader (`alkemio-observe-binaries.sha256`) and the fresh store (`alkemio-observe-config.json`). `GET /pruneoptions` answered all four options, `all` "All emails" among them (`alkemio-observe-02-pruneoptions.txt`). The store was empty before delivery (`alkemio-observe-03-list-fresh.txt`). Three messages were delivered, two to Alice and one to Bob (`alkemio-observe-04-smtp-deliveries.txt`), and one complete page listed all three (`alkemio-observe-06-list-before.txt`). `DELETE /mail` with `{"pruneCode":"all"}` answered 200 with `3` (`alkemio-observe-10-delete-all.txt`), and the complete listing after it was empty (`alkemio-observe-12-list-after.txt`) |
| alkemio-mailslurper `raw_source` | not supported, on the documented HTTP surface; the cell now cites `alkemio-observe-07-get-by-id.txt` | For observe-a1, whose id the listing gives, `GET /mail/{id}` answered the JSON record: its `body` is the decoded text with `<br/>` added, `Message` is `null`, and no field holds the delivered header block (`alkemio-observe-07-get-by-id.txt`). `GET /mail/{id}/message` answered that HTML body (`alkemio-observe-08-get-message.txt`). `GET /mail/{id}/messageraw` answered 404 for the same known id (`alkemio-observe-09-get-messageraw.txt`). The delivered octets carry `Message-ID`, `Date`, `X-Observe` and `MIME-Version` lines that none of the three shows. The listener inventories stay cited in the README |
| alkemio-mailslurper `retention_cap` | **not inspected** | see below |

**Alkemio's `retention_cap`, narrowed but open.** `alkemio-binary-types.txt`
gives the executable's `Configuration` structure whole: 25 members, none a
count or age limit on stored mail. In `alkemio-binary-functions.txt`, the
only functions of the program's own packages named for deleting mail are the
three storages' `DeleteMailsAfterDate`. The image's entry point
(`alkemio-mailslurper.go`) registers two flags, `logformat` (default
`simple`) and `loglevel` (default `info`). It loads `config.json` from the
working directory (`alkemio-setup-config.go`), validates it, and opens the
configured storage (`alkemio-setup-database.go`). Those three files are
image members beside the executable, and nothing attests that it was built
from them. A function list shows no callers, and a structure layout shows no
decoder. Still missing, bound to the pinned executable, are three things.
The first is its complete flag registration. The second is how its loader
decodes `config.json`: every option it recognizes, and the default of each
one left out. The third is whether startup, ingest, storage or background
work deletes mail with no request. The cell stays `not_inspected` and keeps
the draft from freezing.

**The source build's messageraw, for the operator's ruling.** The source
build's complete listing (`mailslurper-observe-06-list-before.txt`) binds
observe-a1 to the id the observation requested.
`GET /mail/{id}/messageraw` answered 200 `text/html` with the decoded body
alone, `first for alice` and `line two`, each CRLF after them rewritten as
a CR and `<br />` (`mailslurper-observe-09-get-messageraw.txt`). None of the
delivered header lines is in it, `X-Observe` included, though the octets as
sent carry them (`mailslurper-observe-04-smtp-deliveries.txt`). This is
evidence, not a ruling. Both inherited `not_supported` cells stay as
recorded, and the draft's one `unresolved` entry for the release and the
source build stays until the operator rules. The release was not observed,
because it does not start.

**Built.** The Alkemio client sends the clear through the shared
`Client::clear`, with the source build's request, reply check and scope.
One `DELETE /mail` carries content type `application/json` and the exact
body `{"pruneCode":"all"}`. Only a 200 whose body is a nonempty ASCII decimal
that fits in a u64 acknowledges it. The API section plans it as the source
build's one global clear, last at each fill and repetition. The untimed
complete listing of the whole store decides every measured clear. Remaining
mail, even only another recipient's, is a `wrong_result` with no successful
latency, and a listing that cannot be read completely leaves the run
unverified. The test-execution suite takes Alkemio's cleanup from the same
capability as the source build's: a global clear after each test at 1
worker, and one clear after every worker settled at 8 and 32.
`clients_sha256` holds the changed modules' digests. The real-binary proof,
`api_section::mutation_real_alkemio_mailslurper_clear`, has not run. The
dispatcher runs it alone at the final head.

**What is open.** The draft's `unresolved` list now holds four items:
Alkemio's `retention_cap`, the operator's ruling on the inherited
`raw_source`, the freeze after the host proofs at the final head, and the
collection.

## Addendum 2026-12-06 (record): Alkemio's retention from its executable's bytes (#433)

This record adds facts from bytes in the repository. It rules nothing new,
and every byte above it is unchanged. It does not freeze: the draft keeps
its status, and the active protocol and lock stay v3's.

**What was supplied.** On 2026-12-06 the dispatcher inspected the pinned
Alkemio executable (sha256 `1c7556f3…f46db6379`, lock v5's
`executable_sha256`) on its host without running it, by the procedure
`alkemio-inspect-binary.py` (Python 3.14.4, over the executable, its GNU
objdump 2.46 disassembly and its GNU readelf 2.46 symbol table). It also
observed a restart of that executable on its musl loader (sha256
`0273b534…0e2e91a3`, lock v5's checked runtime member) on one SQLite file.
Each cited file moved under `sources/alkemio-mailslurper/` with a lock v5
document entry that says what it is: a host inspection of the executable's
bytes, reproducible from it; the procedure; a launch input; or output of one
observed run, not reproducible bytes. Files nothing cites were removed with
the staging directory.

**The cell.** alkemio-mailslurper `retention_cap` is **not supported** for
the lock v5 executable on its SQLite launch, citing
`alkemio-inspect-config-struct-runtime-type.txt`. The three things #432's
record named as missing are bound to the executable:

- Its complete flag registration: `main.init` calls `flag.String` twice,
  `logformat` (default `simple`) and `loglevel` (default `info`), and
  `main.main` calls `Parse`; no other command-line package is linked and no
  own function reads the environment (`alkemio-inspect-flag-registrations.txt`,
  `alkemio-inspect-packages.txt`, `alkemio-inspect-environment-reads.txt`).
- How its loader decodes `config.json`: `main.setupConfig` passes that name
  to `LoadConfigurationFromFile`, which opens it and calls
  `LoadConfiguration`; that allocates a new `mailslurper.Configuration`,
  reads the whole file and calls `encoding/json.Unmarshal` with a pointer to
  it, storing nothing else into it. Its 24 keyed fields are the options it
  recognizes, and `StorageType` is `json:"-"`. A key left out keeps Go's zero
  value: an empty string, `0`, `false`, or a nil map for `credentials`. None
  is a count or age limit (`alkemio-inspect-config-loader-calls.txt`,
  `alkemio-inspect-config-loader-disassembly.txt`,
  `alkemio-inspect-config-struct-runtime-type.txt`).
- Whether anything deletes mail with no request: the removal
  (`DeleteMailsAfterDate`, slot `0x28` of each `IStorage` table) has no
  direct caller, and of the seven own sites calling a slot `0x28` only the
  `DeleteMail` handler takes an `IStorage`, its `Database`, after
  translating the requested prune code; the route registration alone
  references that handler. The prune's two statements are the application's
  only removal SQL. The listener's receivers run in the one goroutine with
  no fixed function, and the only receiver stores mail (slot `0x58`). Two
  timers wait for a worker and open the browser
  (`alkemio-inspect-own-interface-tables.txt`,
  `alkemio-inspect-delete-callers.txt`, `alkemio-inspect-struct-layouts.txt`,
  `alkemio-inspect-own-sql-strings.txt`, `alkemio-inspect-removal-text.txt`,
  `alkemio-inspect-sqlite-delete-disassembly.txt`,
  `alkemio-inspect-background-work.txt`,
  `alkemio-inspect-receiver-disassembly.txt`).

The launch sets no cap, which the table's consistency check requires of a
`not_supported` cell. Not traced: calls through reflection, and what the
linked SQLite C library does with its own journal and temporary files
(`alkemio-inspect-c-library-imports.txt`).

**A fact of the storage.** With SQLite the executable removes an existing
store file at startup: `(*SQLiteStorage).Create` calls `os.Stat` and then
`os.Remove` before it creates its tables
(`alkemio-inspect-storage-startup-disassembly.txt`,
`alkemio-inspect-file-removal-calls.txt`). The restart agrees. On the config
in `alkemio-restart-config.json`, the executable and loader in
`alkemio-restart-binaries.sha256`, and the two deliveries in
`alkemio-restart-02-smtp-deliveries.txt`, the first start held 2 messages
(`alkemio-restart-03-first-mailcount-after-delivery.txt`) and exited 0
(`alkemio-restart-05-first-exit.txt`). The file stayed at its path
(`alkemio-restart-06-store-file-between-runs.txt`), the second start held 0
(`alkemio-restart-07-second-mailcount.txt`), and the file's digest changed
(`alkemio-restart-10-store-file-after-second-run.txt`). It is a removal at
startup, not a cap; every measured chunk starts the target on a fresh
scratch. The draft's storage record and the README say so. The source build
and the official release were not inspected for it.

**Built.** At `e986486d` the dispatcher ran
`api_section::mutation_real_alkemio_mailslurper_clear` alone five times:
one pass, and four failures in the wait for the seeded mail, an incomplete
listing read while the store caught up. The four mutation proofs now wait
for their seed by the measured settle rule within one 60 s bound and read
strictly after the mutation; the other ignored real-binary proofs that read
a listing while a store may still be storing or evicting use the same
classification. `Client::get` no longer renames a read's answer: every
family whose documented read reply states the message's id must state the
requested one, or the read is `OpError::WrongId`, a `wrong_result` row with
no successful latency. smtp4dev's and Inbucket's raw-source reads state no
id, as their modules say. `clients_sha256` holds the changed modules'
digests. Every host proof is owed again at the final head.

**What is open.** The draft's `unresolved` list now holds three items: the
operator's ruling on the inherited `raw_source`, unchanged; the freeze after
the host proofs at the final head; and the collection.

## Addendum 2026-12-06 (operator ruling, and record of the freeze): MailSlurper's inherited `raw_source` (#436)

This addendum has two parts. The first records a ruling the operator made
on 2026-12-06; the record itself rules nothing. The second records the
freeze that followed, and rules nothing either. Every byte above it is
unchanged.

### The operator's ruling (2026-12-06)

**What was asked.** Since #431's review the draft's `unresolved` list held
one entry on this question (one of three by the time of #433): whether the
representation that `GET /mail/{id}/messageraw` returns meets the
`raw_source` definition, for the MailSlurper release (`mailslurper`) and
the source build (`mailslurper-source-build`). Both
inherited v3 cells said `not_supported`, citing the listener that registers
that very route, and both follow one ruling. The dispatcher put the
question to the operator with the evidence below. Each statement was
checked against the cited files for this record.

- **The source build, observed.** Its complete listing
  (`mailslurper-observe-06-list-before.txt`) binds observe-a1 to the id
  the observation requested. `GET /mail/{id}/messageraw` answered `200`,
  `text/html; charset=UTF-8`, `Content-Length: 37`, with the decoded body
  alone: `first for alice` and `line two`, each CRLF after them rewritten
  as a CR followed by `<br />`
  (`mailslurper-observe-09-get-messageraw.txt`). The 269 octets delivered
  for observe-a1 carry eight header lines, `From`, `To`, `Subject`,
  `Message-ID`, `Date`, `X-Observe`, `MIME-Version` and `Content-Type`
  (`mailslurper-observe-04-smtp-deliveries.txt`). None of them is in the
  reply.
- **The release, from its own sources.** It does not start
  (`mailslurper-official-failure.txt`: built with `CGO_ENABLED=0`, its
  SQLite driver is a stub and the start is fatal at table creation), so it
  was not observed. Its captured listener
  (`mailslurper-setup-services-listener.go`) registers
  `GET /mail/:id/messageraw` to `GetMailMessageRaw`. Its controller
  (`mailslurper-service-controller.go`) answers with `context.HTML` of the
  string `GetMailMessageRawByID` returns. Its storage
  (`mailslurper-pkg-s-q-lite-storage.go`) scans the row's fields and
  returns the `body` column alone. The release's and the source build's
  three captures are byte-identical.
- **MailHog.** Its cell is `supported` because its route returns a whole
  message. `mailhog-apiv1.md` documents
  `GET /api/v1/messages/{ message_id }/download`, "Download the complete
  message", and `mailhog-server-api-v1.go`'s `download` writes each stored
  header, a blank line and the body as `message/rfc822`. The headers are
  rebuilt from a map, so that cell makes no octet-fidelity claim. The
  MailSlurper route returns no header at all.
- **The Alkemio image.** #432 decided its cell `not_supported` from the
  pinned executable's own replies. `GET /mail/{id}` answered a JSON record
  whose `body` is the decoded text with `<br/>` added and whose `Message`
  is `null`
  (`alkemio-observe-07-get-by-id.txt`, the cell's citation), and
  `GET /mail/{id}/message` answered the HTML body
  (`alkemio-observe-08-get-message.txt`).

**Where the files differ from the dispatcher's account.** In one place.
The account calls the Alkemio decision the same kind of observation. It
is an observation of the same kind, the pinned executable's own replies,
but the route differs: the Alkemio image's
`GET /mail/{id}/messageraw` answered `404` for the known id
(`alkemio-observe-09-get-messageraw.txt`), not a body. Its cell rests on
the record and message routes and that `404`. Everything else in the
account matches the files. The phrase "each line break rewritten" means,
precisely, that the CR was kept and the LF was replaced by `<br />`.

**The ruling.** Both inherited `raw_source` cells stay `not_supported`,
under the one ruling. Each cell now cites the file that carries its own
product's evidence. The source build's cell cites its observed reply,
`mailslurper-observe-09-get-messageraw.txt` under
`sources/mailslurper-source-build/`. The release's cell cites its own
storage source, `mailslurper-pkg-s-q-lite-storage.go` under
`sources/mailslurper/`, and no observation of a different executable. The
statuses are unchanged.

**What it does not rule.** It decides these two cells only. It makes no
octet-fidelity claim for any `supported` cell; MailHog's stays a
whole-message read without one. It says nothing of how the release would
behave as a running server, since it was never observed. It changes no
other capability cell, no client module, no measured path and not the
chunk plan. It lifts nothing of §13: publication, and the lines that keep
comparison figures unquoted, remain the operator's ruling after
publication.

### The freeze (record, 2026-12-06)

**The host proofs.** The dispatcher's receipt
(`specs/v4-freeze/host-proofs-2026-12-06/RECEIPT.md`) lists the 22 proofs
that `docs/evals/README.md` owed: eight native API proofs, four MCP proofs,
the 100,000-message fill, five test-execution proofs and four mutation
proofs. Each ran alone on CPUs 0-31 on 2026-12-06 at tree
`bb0f40d6843c6616d4fe5af2116b18830497a68e`, the tree #433 delivers. That
is this branch's tree before the commit that staged the receipt, and that
commit adds only the receipt's directory. Every proof exited 0 with one
test passed. Two of them, `api_native_real_mailslurper_source_build` and
`api_mcp_bridge_real_mailslurper_source_build`, passed on
`fill_not_reached` (§6.4). Such a pass proves the shortfall, held exactly,
and nothing of that route's operations. The receipt is output observed
from one run, not reproducible bytes. The README's story E ledger lists
each proof with its result and the load before and after.

**What is frozen.** `docs/evals/protocol.json` is protocol v4, with
`status` `frozen` and `unresolved` empty, sha256
`c52d5d544eecffa96a8aa9bf286ba0de47a762938f095bd6b49979053f69f504`
(`FROZEN_PROTOCOL_V4_SHA`). `docs/evals/sources.lock.json` is lock v5, the
draft lock byte for byte, sha256
`814495a76aafdea4f4f54fd3d7b8747273661bc6f27651c2fe34b01365f4e950`
(`FROZEN_LOCK_V5_SHA`). Relative to the draft, the protocol differs only
in its status, its `unresolved` list, its `change_reason` and the two
citations above. `clients_sha256`, every capability status, every measured
path and the 264-chunk plan are the draft's. `docs/evals/draft/` is gone.

**§1.4.** The v3 and lock v4 bytes are
`docs/evals/history/2026-11-07-protocol.v3.json` (sha256
`229babaac849ae832ecb1a9f8ec742c970d0f36edc9d26d4ff9bb9c3c0d7224e`) and
`docs/evals/history/2026-11-07-sources.lock.v4.json` (sha256
`ed201599dd57441cbcf0c7e66e7c82a56dd217ef683b7bf4e72ae7ce9d3a04b1`). #370
added both copies, and the active files no longer hold them.
`FROZEN_PROTOCOL_V3_SHA` and `FROZEN_LOCK_V4_SHA` follow the files. v3 is
still collected from those bytes by the `--documents docs/evals` route.

**What is left.** Only the collection: `collect-v4`'s 264 chunks on
committed, clean `main` (§11), then admission and publication (§12, §13).

## Addendum 2026-12-06 (record): protocol v3's first full collection and the artifact bound (#437)

This record adds dated facts. It rules nothing, every byte above it is
unchanged, and it changes no protocol, lock or measured path.

**What happened.** §1.4 and the freeze record above say protocol v3 is
collected from its history bytes by the `--documents docs/evals` route. The
route stands, but the driver as it was on 2026-12-06 could not seal that
collection. Its one attempt (run `collect-20261206T001512Z-3911849`,
candidate `dd8092fe4b5a691fc485401a8e1ca3bbc5bd554a`, protocol sha256
`229babaac849ae832ecb1a9f8ec742c970d0f36edc9d26d4ff9bb9c3c0d7224e`, lock
sha256 `ed201599dd57441cbcf0c7e66e7c82a56dd217ef683b7bf4e72ae7ce9d3a04b1`)
ended with exit 2 at the seal, after about 11 h 17 min, 720 launches and
720 proved cleanups: `samples.jsonl`, 673,805,342 bytes in 1,766,969 rows,
was larger than the driver's 512 MiB artifact bound. The run is incomplete
and unpublished (0091 §6), and no figure from it is a comparison result.
Its receipt is `specs/artifact-bound/failed-run-2026-12-06/RECEIPT.md`.

**What changed.** The driver's one fixed artifact bound is now 1,536 MiB,
sized for conforming runs only: runs in which every visible row is a mail
the run sent. A whole-run collection refuses a plan whose conforming size
cannot fit before anything launches, and stops between launches once
`samples.jsonl` is over the bound. Protocol v4's chunks are prepared,
measured and sealed as before; they share the bound's value and the wording
of the size refusal, nothing else. `docs/evals/README.md`, *Protocol v3's
full collection and the artifact bound*, gives the arithmetic and the
proofs.

**What is open.** How a target that lists mail the run did not send is to
be measured is issue #438, for the operator. Until it is ruled, such a run
is refused at the seal or between launches, and nothing it wrote is cut.
Protocol v3's collection is still owed to #349; it has not been rerun.

## Addendum 2026-12-07 (record): protocol v4's collection, admitted and published (#487)

This record adds dated facts. It rules nothing, every byte above it is
unchanged, and it changes no protocol, lock or measured path. It is made
under the operator's story E authorization of 2026-12-06, which handed the
dispatcher the freeze, the collection and the publication.

**The collection.** On 2026-12-06 the dispatcher ran `collect-v4` from the
freeze commit, candidate main `321f0445a2e3dcc3db62bedb3250be44da599396`
with a clean tree, protocol v4 and lock v5 as frozen (§10): run
`collect-v4-20261206T173114Z-2242409`, 264 chunks planned, run and sealed,
every scope clean. The wrapper exited 1, its code for a sealed run with
targets' own failures (§11.3); no chunk exited 2, and none ran twice.

**The admission.** The wrapper ran `admit-v4 --seal`, then `admit-v4`:
"sealed with 264 chunks", "admitted with 264 chunks". On 2026-12-07 the
dispatcher ran `admit-v4` again on the sealed directory, outside the
wrapper, with the same frozen driver and executables: exit 0, "admitted with
264 chunks". The staging receipt is
`specs/v4-publication/collection-2026-12-06/RECEIPT.md`.

**The publication.** The run is published as raw measurement at
[`docs/evals/v4-2026-12-06.md`](../evals/v4-2026-12-06.md), with every
chunk, repetition and cell in
[`docs/evals/v4-2026-12-06-cells.md`](../evals/v4-2026-12-06-cells.md) and
the evidence §12 names under `docs/evals/v4-2026-12-06/`. Its report says
`"evidence": false`, the unmatched storage profile and the enforced 2 CPU /
2 GiB budget. The page lists Swarmail's losses before any other result and
derives every figure from the committed files, proved by
`tests/v4_publication.rs`.

**What stays open.** The README headline, and lifting the lines that say no
comparison figure may be quoted, are still the operator's to rule (§13.1).
So are #438, how a target that lists mail the run did not send is measured,
and #439, the test-execution suite and its `harness` class.

## Addendum 2026-12-07 (record): protocol v3's collection, rerun, admitted and published (#491)

This record adds dated facts. It rules nothing, every byte above it is
unchanged, and it changes no protocol, lock or measured path. It is made
under the operator's authorization of 2026-12-06 for #351 and #349, which
handed the dispatcher the collection and the publication.

**The rerun.** #437's record above says protocol v3's collection "is still
owed to #349; it has not been rerun". It has since been rerun, by the route
§1.4 and the freeze record give: protocol v3 and lock v4 from their history
bytes (protocol sha256
`229babaac849ae832ecb1a9f8ec742c970d0f36edc9d26d4ff9bb9c3c0d7224e`, lock
sha256 `ed201599dd57441cbcf0c7e66e7c82a56dd217ef683b7bf4e72ae7ce9d3a04b1`)
with `--documents docs/evals`, from candidate main
`7cb9fdd9210e373b64815e1b3511688e27142d23` with a clean tree and #437's
artifact bound. The run, `collect-20261206T233031Z-1907890`, started on
2026-12-07 and made 720 launches with 720 proved cleanups, and it was
sealed. The wrapper exited 1, its code for a sealed and admitted run with
targets' own failures. It is a new run; the failed attempt in #437's record
stays as recorded.

**The admission.** The wrapper's `admit` printed "admitted with 1772571
rows". On 2026-12-07 the dispatcher ran `mail_compare admit` again on the
sealed directory against the protocol v3 history bytes, outside the
wrapper: exit 0, "admitted with 1772571 rows". The staging receipt is
`specs/v3-publication/collection-2026-12-07/RECEIPT.md`.

**The publication.** The run is published as raw measurement at
[`docs/evals/v3-2026-12-07.md`](../evals/v3-2026-12-07.md), with every send
cell, wait coordinate, launch and blocked cell in
[`docs/evals/v3-2026-12-07-cells.md`](../evals/v3-2026-12-07-cells.md) and
its evidence under `docs/evals/v3-2026-12-07/`. Its report says
`"evidence": false`, the unmatched storage profile and the unenforced local
resource profile. None of its figures is merged with, averaged with or
ranked against a protocol v4 figure (§13.3). The page lists Swarmail's
losses before any other result and derives every figure from the committed
files, proved by `tests/v3_publication.rs`.

**What stays open.** #438, how a target that lists mail the run did not
send is measured, is still the operator's to rule, and so is what the
README may quote (#490).

## Addendum 2026-12-08 (operator ruling): unexpected listed mail (#438) and the suite's `harness` class (#439)

This addendum records two rulings the operator made on 2026-12-08; the
record itself rules nothing more. Every byte above it is unchanged,
including the earlier records that call #438 and #439 open: they say what
was true on the day each was written.

**How the rulings were given.** On 2026-12-08 the dispatcher sent the
operator a list of open decisions. Item 4 of that list read "#438 and #439.
I recommended option 1 on each." The operator answered "go with recommended
everywhere". That answer takes option 1 on #438 and option 1 on #439. It is
a separate instruction from the operator's acceptance of decision 0146 the
same day, which ruled nothing on either issue.

**#438: a target that lists mail the run did not send.** The operator chose
option 1: "Leave it: such a run fails at sealing, as now." The driver keeps
the artifact bound #437's record above describes. That bound is sized for
conforming runs only, runs in which every visible row is a mail the run
sent. A whole-run collection whose `samples.jsonl` grows past it, for
example because a target lists mail the run did not send, stops between
launches once it is over the bound, or is refused at the seal. Either way
the run is incomplete and unpublished (0091 §6): the bytes it wrote stay as
they were written, nothing is cut, dropped or rewritten, and nothing from
it is a comparison result. Options 2 and 3 of #438 were not taken.

**#439: the test-execution suite and its `harness` class.** The operator
chose option 1: "Keep the suite as frozen and say this on the published
page, first among the limits of the MailSlurper rows." The suite, its tests
and the way it classes an outcome as `harness` stay as frozen in protocol
v4 (§8, §10). The published page of run
`collect-v4-20261206T173114Z-2242409` says, first among the limits of its
MailSlurper rows in the test-execution section, what a `harness` count
holds and what the report cannot say about it. Option 2 of #439 was not
taken.

**What the rulings leave unchanged.** Neither ruling changes the driver,
the suite, protocol v3 or v4, lock v4 or v5, the history files, the
committed evidence or any published figure. The published pages change
only where they called a ruling open; each still equals, byte for byte, the
output of the suite that derives it. No new collection or measurement
follows from either ruling.
