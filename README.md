<p align="center"><img src="assets/logo.svg" width="132" alt="Swarmail — an open envelope under the feedback-loop pulse: two resting dots and one live one"></p>

# Swarmail

**Most mail mocks are built for a human looking at a web UI. Swarmail is built for a program waiting on mail.**

<!-- v4-lead:begin. Derived from docs/evals/v4-2026-12-06/ by tests/v4_publication.rs (decision 0146); a hand edit fails that test. -->

**How it compares.** Seven mail servers for tests, in nine rows (MailSlurper three times: its official release, a build from source and Alkemio's patched image), measured by one method in one run, `collect-v4-20261206T173114Z-2242409`, collected on 2026-12-06 and published on [the results page](docs/evals/v4-2026-12-06.md). Every figure in the table is derived from that run's committed files by the derivation that writes the page. What may be quoted from it is set by [decision 0146](docs/decisions/0146-v4-readme-claim.md) (status: accepted).

What the columns measure: the cost of taking mail from 8 clients sending at once, as mail seen (accepted, then read back with its subject, text and HTML checked) per second of the server's own CPU time, and the server's peak memory meanwhile (peak is all the memory charged to it, cached files included; anon is the part that is the program's own data); its memory at rest after startup; the memory each 1,000 stored messages added, measured at N stored messages and ranked only against servers measured at the same N; the size of one installation; the time from launch to ready, and the CPU time that took; reading one message by its id (get) and searching, through each server's own interface, with 10,000 other messages stored and 8 clients at once; the time from the server's acknowledgement of a new message to the return of a caller already waiting for it, by the way each server offers to wait (native, the server's own wait call; a poll every 100 ms; or a stream with a 1000 ms backstop); and a suite of 100 tests run three times by 8 workers at once, with its wall time and how many of its 300 tests passed. A test that did not pass is counted by what went wrong: wrong mail (it read mail that was not its own, or the wrong content), timeout, interference (another test's mail or cleanup reached it) or harness (the test's fixture, its connection or its own reading of the server failed, so a pass could not be confirmed).

How to read it: a figure is the median of three repetitions, with three exceptions: the installed size is one measurement of the pinned files; the wait times are percentiles over the three repetitions' waits taken together; and the suite's pass and failure counts are sums over its three runs. A whole number prints as it is; any other figure is rounded once, to three decimals. `(#k)` is the server's rank among the servers that got every result of that measure right, and equal values share a rank. A server that did not is marked unranked, with its shortfall beside it; — means there is no figure, and the reason follows it. p50 is the median and p95 the value 95 in 100 stayed within. MiB is 1,048,576 bytes, µs a microsecond, ms a millisecond.

| Server | [Cost at 8 sessions](docs/evals/v4-2026-12-06.md#cost-c8-reused): mail seen per CPU-second, peak memory | [Idle](docs/evals/v4-2026-12-06.md#idle-memory-and-startup), [per 1,000 kept](docs/evals/v4-2026-12-06.md#mib-per-1000-retained-54), [installed](docs/evals/v4-2026-12-06.md#fixed-facts), [startup](docs/evals/v4-2026-12-06.md#idle-memory-and-startup) | [Reads at 10,000 stored, 8 clients](docs/evals/v4-2026-12-06.md#native-surface-at-fill-10000-and-concurrency-8), µs | [Wait for new mail](docs/evals/v4-2026-12-06.md#wait-best), µs; [test suite at 8 workers](docs/evals/v4-2026-12-06.md#parallelism-8) |
|---|---|---|---|---|
| **Swarmail** | 8903.451 mail per CPU-second (#1)<br>peak 11.637 MiB (#1)<br>anon 9.746 MiB (#1) | idle 2.496 MiB (#2)<br>per 1,000 kept 2.615 MiB (#2) at N = 100,000<br>installed 16.174 MiB (#2)<br>ready 90.915 ms (#1)<br>CPU to ready 4.864 ms (#2) | get p50 186.872 (#2)<br>get p95 319.453 (#1)<br>search p50 105.439 (#1)<br>search p95 154.381 (#1) | wait by native<br>p50 34.466 (#1)<br>p95 44.534 (#1)<br>suite 222.609 ms (#1)<br>300 of 300 passed |
| Mailpit | 2232.925 mail per CPU-second (#4)<br>peak 26.375 MiB (#3)<br>anon 15.633 MiB (#2) | idle 7.746 MiB (#6)<br>per 1,000 kept 1.943 MiB (#1) at N = 100,000<br>installed 26.606 MiB (#6)<br>ready 215.433 ms (#5)<br>CPU to ready 21.603 ms (#6) | get p50 913.245 (#4)<br>get p95 2611.963 (#4)<br>search p50 332483.280 (#7)<br>search p95 578199.930 (#7) | wait by poll 100 ms<br>p50 101906.299 (#4)<br>p95 103116.054 (#4)<br>suite 757.599 ms (#3)<br>300 of 300 passed |
| MailHog | 3258.298 mail per CPU-second (#3)<br>peak 44.891 MiB (#4)<br>anon 41.422 MiB (#4) | idle 2.229 MiB (#1)<br>per 1,000 kept 13.670 MiB (#4) at N = 100,000<br>installed 12.748 MiB (#1)<br>ready 202.042 ms (#4)<br>CPU to ready 4.827 ms (#1) | get p50 239.873 (#3)<br>get p95 392.111 (#3)<br>search p50 19058.363 (#3)<br>search p95 55673.281 (#4) | wait by stream, 1000 ms backstop<br>p50 865.364 (#2)<br>p95 1225.775 (#2)<br>suite 331.989 ms (unranked)<br>299 of 300 passed; harness 1 |
| MailSlurper, official release | —, does not start | —, does not start | —, does not start | —, does not start |
| MailSlurper, built from source | 0 mail per CPU-second (unranked)<br>peak 680.707 MiB (unranked)<br>anon 585.633 MiB (unranked)<br>short: 779 of 9,000 seen, 507 with content mismatches | idle 7.738 MiB (#5)<br>per 1,000 kept —, no positive fill reached with every message retained<br>installed 19.018 MiB (#3)<br>ready 191.335 ms (#2)<br>CPU to ready 18.926 ms (#5) | get —, the fill of 10,000 was not reached<br>search —, the fill of 10,000 was not reached | wait by poll 100 ms<br>p50 11971.036 (unranked)<br>p95 22231.862 (unranked)<br>short: 94 of 600 waits missed<br>suite 3929.556 ms (unranked)<br>117 of 300 passed; wrong mail 171, harness 12 |
| smtp4dev | 137.024 mail per CPU-second (#5)<br>peak 340.812 MiB (#5)<br>anon 171.414 MiB (#5) | idle 255.119 MiB (#7)<br>per 1,000 kept 9.125 MiB (#1) at N = 10,000<br>installed 96.322 MiB (#7)<br>ready 3231.763 ms (#7)<br>CPU to ready 3136.085 ms (#7) | get p50 1148.278 (#5)<br>get p95 4302.024 (#5)<br>search p50 276996.474 (#6)<br>search p95 396869.455 (#6) | wait by poll 100 ms<br>p50 103724.482 (#5)<br>p95 107719.927 (#5)<br>suite 8361.654 ms (#5)<br>300 of 300 passed |
| Inbucket | 8182.614 mail per CPU-second (#2)<br>peak 19.383 MiB (#2)<br>anon 16.379 MiB (#3) | idle 4.996 MiB (#3)<br>per 1,000 kept 3.053 MiB (#3) at N = 100,000<br>installed 23.913 MiB (#5)<br>ready 223.422 ms (#6)<br>CPU to ready 9.753 ms (#3) | get p50 163.268 (#1)<br>get p95 325.575 (#2)<br>search p50 243.479 (#2)<br>search p95 603.169 (#2) | wait by poll 100 ms<br>p50 101674.280 (#3)<br>p95 102618.604 (#3)<br>suite 254.616 ms (#2)<br>300 of 300 passed |
| GreenMail | —, timed out: 0 of 9,000 accepted | idle —, timed out<br>per 1,000 kept —, no zero-fill baseline<br>installed 168.380 MiB (#8)<br>startup —, timed out | get p50 41032.156 (#6)<br>get p95 42045.310 (#6)<br>search p50 41066.231 (#4)<br>search p95 44011.398 (#3) | wait by poll 100 ms<br>—, timed out<br>suite 5193.883 ms (#4)<br>300 of 300 passed |
| MailSlurper, Alkemio's patched image | 0 mail per CPU-second (unranked)<br>peak 54.504 MiB (unranked)<br>anon 50.996 MiB (unranked)<br>short: 0 of 9,000 seen | idle 6.102 MiB (#4)<br>per 1,000 kept 15.423 MiB (#2) at N = 10,000<br>installed 21.224 MiB (#4)<br>ready 194.130 ms (#3)<br>CPU to ready 16.313 ms (#4) | get —, inexact answer, 300 of 300<br>search p50 55253.829 (#5)<br>search p95 142779.030 (#5) | wait by poll 100 ms<br>p50 9813.912 (unranked)<br>p95 12727.905 (unranked)<br>short: 45 of 600 waits missed<br>suite 2466.396 ms (unranked)<br>83 of 300 passed; wrong mail 120, harness 97 |

Where Swarmail is not first in this table: idle memory #2, MailHog first; memory per 1,000 kept #2, Mailpit first; installed size #2, MailHog first; CPU to ready #2, MailHog first; get p50 #2, Inbucket first.

Scope: Swarmail ran as built from main at the run's freeze; each other server ran as the release lock v5 pins (the file of exact release digests), except the two MailSlurper rows named as not official; each kept mail in its own storage (the unmatched storage profile); each ran under an enforced budget of 2 CPUs and 2 GiB of memory. All of it ran on one shared host on one day, and the host was busy: the 1-minute load before a measurement ran from 3.37 to 109.83 (median 13.405), other work could share the measured CPUs' cores, and the clock speed was not fixed. Read a close rank against the spread between repetitions on the page ([limits](docs/evals/v4-2026-12-06.md#limits-of-this-run)).

On 2026-12-08 the operator ruled on both questions this line used to call open, and changed neither the suite nor the measurement: a test whose own reading failed still counts as a harness result, which leaves MailHog's suite time unranked (#439), and parallel tests and mail nobody in the run sent are checked as before (#438).

Agents: the [agent trial of 2026-11-09](docs/evals/agent-comparison-2026-11-09.md) did not separate the four mail servers it ran. An agent session's time measures the model, so nothing here ranks servers by it.

Each figure's spread from lowest to highest repetition, every other measure, and Swarmail's losses listed first are on [the results page](docs/evals/v4-2026-12-06.md) and in [its appendix](docs/evals/v4-2026-12-06-cells.md). To reproduce, run [its one command](docs/evals/v4-2026-12-06.md#reproduce) into an empty directory, with the executables lock v5 pins.

<!-- v4-lead:end -->

[![CI](https://github.com/feedback-loop-ai/swarmail/actions/workflows/ci.yml/badge.svg)](https://github.com/feedback-loop-ai/swarmail/actions/workflows/ci.yml)
[![release](https://img.shields.io/github/v/release/feedback-loop-ai/swarmail?label=release&color=blue)](https://github.com/feedback-loop-ai/swarmail/releases/latest)
[![license: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)
[![coverage · literal 100%](https://img.shields.io/badge/coverage%20%C2%B7%20literal%20100%25-brightgreen)](scripts/coverage-gate.sh)
[![deps · permissive-only](https://img.shields.io/badge/deps%20%C2%B7%20permissive--only-brightgreen)](deny.toml)
[![platforms](https://img.shields.io/badge/linux%20%C2%B7%20macos-blue)](.github/workflows/ci.yml)
[![rust](https://img.shields.io/badge/rust-stable-orange)](Cargo.toml)

**Email infrastructure for tests and agents.** One Rust binary: a lossless
SMTP mock with per-test inboxes, chaos engineering, push-based waiting,
native MCP for AI agents, and a live web UI — swallowing mail faster than
your tests can produce it.

*The swarm never drops a letter.*

> **Accept is the truth.** An SMTP `250` means the mail is queryable — and,
> with a data file, already on disk. There is no async gap where mail can
> vanish, because there is no async gap.

[The landing page](https://feedback-loop-ai.github.io/swarmail/) · machine-readable surfaces:
[`/openapi.json`](http://localhost:8025/openapi.json) ·
[`/llms.txt`](http://localhost:8025/llms.txt) · `/metrics` · `/healthz`

## Contents

- [Why swarmail](#why-swarmail)
- [60-second quickstart](#60-second-quickstart)
- [What's inside](#whats-inside)
- [For AI agents](#for-ai-agents)
- [The guarantees](#the-guarantees)
- [Kubernetes (Helm)](#kubernetes-helm)
- [Contributing and records](#contributing-and-records)
- [License](#license)

Everything below is the short version. The detail lives in
[the guide](docs/guide/README.md), one page per topic.

## Why swarmail

- **Zero-loss capture.** An SMTP `250` means the mail is stored and
  queryable. 5000 mails over 100 concurrent fresh sessions arrive exact
  ([benchmarks](docs/guide/benchmarks.md)).
- **Await, don't poll.** `await` blocks until the mail arrives. It
  subscribes before it checks, and the links and codes are already
  extracted.
- **Agents over MCP.** Agents drive the same store over MCP, on HTTP or
  stdio. The setup, the tests that prove it and the published eval runs are
  under [For AI agents](#for-ai-agents).
- **Drop-in for MailHog, Mailpit and MailSlurper.** Existing clients work
  through the [shims](docs/guide/compat-shims.md): MailHog and Mailpit on the
  HTTP port, MailSlurper's service API on an opt-in listener of its own.

Eighteen MCP tools, one REST API, two wire protocols in (SMTP, POP3), one
compatibility layer (MailHog/Mailpit/MailSlurper), one observability story
(`/metrics`, `/healthz`, `/openapi.json`, `/llms.txt`) — and a web UI with
zero frontend dependencies. More in the [overview](docs/guide/overview.md).

## 60-second quickstart

One binary, three ports, no config:

```
docker run --rm --stop-timeout 30 -p 1025:1025 -p 1110:1110 -p 8025:8025 ghcr.io/feedback-loop-ai/swarmail:0.6.0
```

That is the v0.6.0 release ([notes](docs/releases/v0.6.0.md)). For the
newest change instead, use the continuous build `:main`, which moves with
every change to the main branch ([quickstart](docs/guide/quickstart.md)).
From source: `cargo run -- serve`, or `cargo install --locked --path .` from
a checkout — the crate is not published on crates.io.

**Without Docker or Rust:** ready-to-run binaries start with the next
release; v0.6.0 and earlier have none. From then on, take the archive for
your machine (Linux or macOS, x86_64 or arm64) and `SHA256SUMS` from the
[Releases page](https://github.com/feedback-loop-ai/swarmail/releases) into
one directory. Check it, unpack it and run it, with the release's version
in place of `<version>`:

```
archive=swarmail-<version>-x86_64-unknown-linux-musl.tar.gz
sha256sum -c --ignore-missing SHA256SUMS && tar -xzf "$archive"
"${archive%.tar.gz}/swarmail" serve
```

On macOS the check is `grep "  $archive$" SHA256SUMS | shasum -a 256 -c -`.
The macOS binaries are not signed or notarized, so macOS may block one that
a browser downloaded; the
[quickstart](docs/guide/quickstart.md#a-ready-to-run-binary) says what you
see and what to do.

Point any SMTP client at `localhost:1025`. The AUTH username names the
inbox, so every test gets its own. Then wait for the mail and read the
extracted fields:

```
$ curl "localhost:8025/api/v1/inboxes/quickstart/await?to=ada@x.io&count=1&timeout_ms=5000"
{"matched": 1, "total": 1,
 "emails": [ { "subject": "Reset your password",
               "links": ["https://x.io/reset?token=xyz789"], "codes": ["998877"] } ]}
```

The [full quickstart](docs/guide/quickstart.md) has the real `smtplib`
transcript, persistence in Docker, every environment knob, one connection
per inbox, and how to stop the server gracefully.

## What's inside

| Surface | In one line | Detail |
|---|---|---|
| SMTP `:1025` | AUTH username = inbox, STARTTLS, a 50 MiB cap, exact DATA boundaries | [smtp.md](docs/guide/smtp.md) |
| REST API `:8025` | `await`, exact-count `assert`, threads, SSE feed, seed fixtures | [rest-api.md](docs/guide/rest-api.md) |
| Client fixtures | Playwright and pytest: `waitForCode()`, `wait_for_link()` | [client-fixtures.md](docs/guide/client-fixtures.md) |
| MCP | the tool catalogue over HTTP `POST /mcp` and the stdio bridge | [mcp.md](docs/guide/mcp.md) |
| Focused waits | the newest code, or the one matching link, as a decision | [focused-waits.md](docs/guide/focused-waits.md) |
| Attachments | list them, fetch one, read a calendar invite | [attachments.md](docs/guide/attachments.md) |
| POP3 `:1110` | the same store over RFC 1939 | [pop3.md](docs/guide/pop3.md) |
| MailHog / Mailpit / MailSlurper shims | the routes existing test suites hit, with known differences | [compat-shims.md](docs/guide/compat-shims.md) |
| Threads and live UI | stable conversation keys, a UI that updates itself | [threads-and-ui.md](docs/guide/threads-and-ui.md) |
| Webhooks | every accepted mail POSTed to your sink, with retries | [webhooks.md](docs/guide/webhooks.md) |
| Chaos | per-stage SMTP failures and delays, on purpose | [chaos.md](docs/guide/chaos.md) |
| Persistence | an SQLite restart copy, one server per data file | [persistence.md](docs/guide/persistence.md) |
| Recipient routing | one sending identity, an inbox per agent address | [recipient-routing.md](docs/guide/recipient-routing.md) |
| Deliverability reports | per-mail findings: the bulk-sender checklist, HTML client rules, per-link `link.*` rules, offline DKIM verification (`dkim.*`) and SPF and DMARC (`spf.*`, `dmarc.*`) against declared records | [deliverability.md](docs/guide/deliverability.md) |
| Network posture and limits | loopback by default, Origin checks, `/metrics`, bounded pages | [network-posture.md](docs/guide/network-posture.md) |
| Benchmarks | ingest microbenchmarks and the 5000/5000 proof | [benchmarks.md](docs/guide/benchmarks.md) |

## For AI agents

The [agent setup guide](docs/agents/setup.md) has copy-paste wiring for
Claude Code, Codex, Cursor and dsh; the tools are on the [MCP page](docs/guide/mcp.md).
The wiring snippets in `docs/agents/setup.md` are written into a fresh project
and driven against the real binary by `tests/agent_setup_docs.rs` in CI;
install commands are marked not-executed. The MCP interface itself is driven
over HTTP by [`tests/mcp.rs`](tests/mcp.rs) and over stdio by
[`tests/stdio.rs`](tests/stdio.rs).

The published eval runs measure models doing the suite's tasks against
swarmail. In the [default-tier baseline](docs/evals/baseline-2026-11-01.md)
on main `a4f552d`, claude-opus, claude-sonnet, codex-sol, codex-luna and
glm-spark each ran the 16 default-tier tasks five times, and together they
passed 395 of 400 trials; its [DashScope GLM cell](docs/evals/baseline-2026-11-01-glm-dashscope.md)
added glm-dashscope at 80 of 80, for 475 of 480 across six models. On the
[hard tier](docs/evals/hard-2026-11-03.md) (main `8732445`) the first five
models passed 74 of 75 scored trials, and on the
[hard and expert tiers](docs/evals/expert-2026-11-07.md) (main `c95386e`, no
GLM model) claude-opus, claude-sonnet, codex-sol and codex-luna passed
151/160, with codex-luna at 0/5 on `otp-late`, every time `stale_code`. Five
trials per cell give wide intervals: the
[95% interval for a 5/5 cell](docs/evals/baseline-2026-11-01.md#success-by-task-and-by-model)
is `[0.57, 1.0]`. Tokens per success and transcripts
([#391](https://github.com/feedback-loop-ai/swarmail/issues/391)) and a client
matrix ([#392](https://github.com/feedback-loop-ai/swarmail/issues/392)) are
not measured yet; the [eval index](docs/evals/README.md) has the rest.

## The guarantees

Frozen: review refuses a change that weakens one, no matter how green the
tests are ([details](docs/guide/overview.md#the-guarantees)).

1. **Accept == stored** ([0001](docs/decisions/0001-synchronous-insert-lossless.md)).
2. **`await` subscribes before it checks** ([0002](docs/decisions/0002-awaits-subscribe-before-checking.md)).
3. **Pruning is oldest-only, never mid-delivery** ([0003](docs/decisions/0003-oldest-only-pruning.md)).
4. **The AUTH username is the inbox** ([0004](docs/decisions/0004-per-test-inboxes-via-smtp-auth.md)).
5. **Extraction happens at ingest, not query time** ([0005](docs/decisions/0005-extraction-at-ingest.md)).

## Kubernetes (Helm)

One replica, no configuration language of its own
([decision 0008](docs/decisions/0008-kubernetes-deployment-contract.md),
*accepted*). The published chart `0.6.0` runs the `:0.6.0` image
([kubernetes.md](docs/guide/kubernetes.md)). To run the continuous build
`:main` instead, install from a checkout:

```
git clone https://github.com/feedback-loop-ai/swarmail && cd swarmail
helm install swarmail ./charts/swarmail --set image.tag=main --set image.pullPolicy=Always \
  --namespace swarmail --create-namespace
helm test swarmail -n swarmail        # the /healthz hook, from a curl pod
```

Values, release order and the scaling contract: [kubernetes.md](docs/guide/kubernetes.md).

## Contributing and records

- [CONTRIBUTING](CONTRIBUTING.md), and [`AGENTS.md`](AGENTS.md) for agents.
- The gates: [`docs/house-rules.md` § Gates](docs/house-rules.md#gates--part-of-every-change);
  tests and coverage: [testing.md](docs/guide/testing.md).
- [Decisions](docs/decisions/README.md) — why the code is shaped the way it is
  ([the decision culture](docs/guide/repo-layout.md#the-decision-culture)).
- [Release notes](docs/releases/), [publishing](docs/guide/publishing.md),
  [roadmap](docs/guide/roadmap.md), [repo layout](docs/guide/repo-layout.md).

## License

Dual licensed under either of:

- **Apache License, Version 2.0** — [LICENSE-APACHE](./LICENSE-APACHE)
- **MIT license** — [LICENSE-MIT](./LICENSE-MIT)

at your option (SPDX: `MIT OR Apache-2.0`) — the same convention as the Rust
ecosystem itself. Unless you explicitly state otherwise, any contribution
intentionally submitted for inclusion in the work by you, as defined in the
Apache-2.0 license, shall be dual licensed as above, without any additional
terms or conditions.

The WHATWG HTML entities data and derived table are licensed under CC-BY-4.0; attribution and transformation details are in [NOTICE](./NOTICE).
