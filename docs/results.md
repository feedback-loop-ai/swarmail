# What Swarmail's measurements show

Swarmail is a mail server for automated tests: a test, or an AI agent running a test, sends mail to it and reads it back. This page, for newcomers, says how Swarmail compares with other mail servers for tests, how many tokens AI models spent on tasks with it, what has not been measured, and how to check and rerun it all. Every figure is copied from a published record by the program that writes it, a test fails if they differ, and no figure is combined or ranked with a figure from another run.

## How Swarmail compares with other mail servers for tests

Seven mail servers for tests, in nine rows (MailSlurper three times: its official release, a build from source and Alkemio's patched image), measured by one method in one run, `collect-v4-20261206T173114Z-2242409`, collected on 2026-12-06 under protocol v4, the fourth version of this repository's measurement rules. Swarmail is the candidate, built from this repository; the others are their projects' own releases, checked by digest, except the source build and Alkemio's third-party image. The official MailSlurper release does not start, so its row has no figures.

<!-- results-comparison:begin. Derived from docs/evals/v4-2026-12-06/ by tests/v4_publication.rs; a hand edit fails that test. -->

### Where Swarmail is not first

Each figure of the table below on which Swarmail ranks lower than first, with the server ranked first there: idle memory #2, MailHog first; memory per 1,000 kept #2, Mailpit first; installed size #2, MailHog first; CPU to ready #2, MailHog first; get p50 #2, Inbucket first.

### The table

| Server | [Cost at 8 sessions](evals/v4-2026-12-06.md#cost-c8-reused): mail seen per CPU-second, peak memory | [Idle](evals/v4-2026-12-06.md#idle-memory-and-startup), [per 1,000 kept](evals/v4-2026-12-06.md#mib-per-1000-retained-54), [installed](evals/v4-2026-12-06.md#fixed-facts), [startup](evals/v4-2026-12-06.md#idle-memory-and-startup) | [Reads at 10,000 stored, 8 clients](evals/v4-2026-12-06.md#native-surface-at-fill-10000-and-concurrency-8), µs | [Wait for new mail](evals/v4-2026-12-06.md#wait-best), µs; [test suite at 8 workers](evals/v4-2026-12-06.md#parallelism-8) |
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

What the columns measure: the cost of taking mail from 8 clients sending at once, as mail seen (accepted, then read back with its subject, text and HTML checked) per second of the server's own CPU time, and the server's peak memory meanwhile (peak is all the memory charged to it, cached files included; anon is the part that is the program's own data); its memory at rest after startup; the memory each 1,000 stored messages added, measured at N stored messages and ranked only against servers measured at the same N; the size of one installation; the time from launch to ready, and the CPU time that took; reading one message by its id (get) and searching, through each server's own interface, with 10,000 other messages stored and 8 clients at once; the time from the server's acknowledgement of a new message to the return of a caller already waiting for it, by the way each server offers to wait (native, the server's own wait call; a poll every 100 ms; or a stream with a 1000 ms backstop); and a suite of 100 tests run three times by 8 workers at once, with its wall time and how many of its 300 tests passed. A test that did not pass is counted by what went wrong: wrong mail (it read mail that was not its own, or the wrong content), timeout, interference (another test's mail or cleanup reached it) or harness (the test's fixture, its connection or its own reading of the server failed, so a pass could not be confirmed).

How to read it: a figure is the median of three repetitions, with three exceptions: the installed size is one measurement of the pinned files; the wait times are percentiles over the three repetitions' waits taken together; and the suite's pass and failure counts are sums over its three runs. A whole number prints as it is; any other figure is rounded once, to three decimals. `(#k)` is the server's rank among the servers that got every result of that measure right, and equal values share a rank. A server that did not is marked unranked, with its shortfall beside it; — means there is no figure, and the reason follows it. p50 is the median and p95 the value 95 in 100 stayed within. MiB is 1,048,576 bytes, µs a microsecond, ms a millisecond.

### Scope and limits

Scope: Swarmail ran as built from main at the run's freeze; each other server ran as the release lock v5 pins (the file of exact release digests), except the two MailSlurper rows named as not official; each kept mail in its own storage (the unmatched storage profile); each ran under an enforced budget of 2 CPUs and 2 GiB of memory. All of it ran on one shared host on one day, and the host was busy: the 1-minute load before a measurement ran from 3.37 to 109.83 (median 13.405), other work could share the measured CPUs' cores, and the clock speed was not fixed. Read a close rank against the spread between repetitions on the page ([limits](evals/v4-2026-12-06.md#limits-of-this-run)).

The README's lead records the operator's rulings on the two questions about the test suite in this sentence: "On 2026-12-08 the operator ruled on both questions this line used to call open, and changed neither the suite nor the measurement: a test whose own reading failed still counts as a harness result, which leaves MailHog's suite time unranked (#439), and parallel tests and mail nobody in the run sent are checked as before (#438)."

<!-- results-comparison:end -->

The budget is a ceiling, not cores reserved for a server.

Records: [full results](evals/v4-2026-12-06.md), [limits](evals/v4-2026-12-06.md#limits-of-this-run), [every cell](evals/v4-2026-12-06-cells.md), [the README's table](../README.md), [permission to quote](decisions/0146-v4-readme-claim.md), [permission for this page](decisions/0147-public-results.md).

## Tokens per success

On 1 December 2026 six AI models each tried the same 16 small tasks five times, 480 scored attempts in all. Each task asks an agent to finish one step of a test web application, such as confirming a sign-up, by reading the mail Swarmail received; a program scored each attempt. Models read and write text in tokens, pieces of words that providers count and bill by. **Tokens per success** is the input plus output tokens of every scored attempt, divided by the number of attempts that passed. It describes the models, and compares Swarmail with no other server.

<!-- results-tokens:begin. Derived from docs/evals/reference-2026-12-01/ by tests/tokens_publication.rs; a hand edit fails that test. -->

| model | scored trials | tokens per success | cost (USD) |
|---|---|---|---|
| claude-opus | 80 | 121,384.5125 | 11.469158 |
| claude-sonnet | 80 | 140,935.7625 | 5.566534 |
| codex-sol | 80 | 126,907.4875 | unavailable: `missing_required_count` |
| codex-luna | 80 | 186,369.2750 | unavailable: `missing_required_count` |
| glm-dashscope | 80 | 107,654.7000 | unavailable: `missing_required_count` |
| glm-spark | 80 | 91,381.3750 | unavailable: `missing_required_count` |

<!-- results-tokens:end -->

Read it with these limits:

- **The pass rate separates nothing.** Every scored attempt passed (480 passes, 0 failures), so passing tells no model apart.
- **Few trials, no spread.** Each task-and-model cell has five scored trials and each model 80, from one run on one day. No spread or interval is given.
- **Reruns are left out.** Eight sessions were rerun, and their tokens are in no figure: each ended in a harness error and was run again until it scored.
- **Cost only for the Claude models,** from the Claude client's own figure in US dollars, not checked against any invoice. The other clients reported none, and the table says so instead of printing a zero.
- **The counts are the clients' own,** not an invoice, and each model family counts in its own units.
- **The models did not have the same tools,** so the counts reflect the tools as well as the models.

Records: [full results](evals/tokens-2026-12-01.md), [limits and disclosures](evals/tokens-2026-12-01.md#limits-and-disclosures), [by-model table](evals/tokens-2026-12-01.md#tokens-per-success-by-model), [permission to publish](evals/tokens-2026-12-01.md#authorization).

## What has not been measured

- **The agent comparison separated nothing.** The agent trial of 2026-11-09, the paid comparison #163 asked for, gave AI agents tasks against Swarmail, Mailpit, MailHog and MailSlurper, and did not separate the four mail servers. No result of an agent suite ranks the servers here.
- **Agent session time ranks no server.** It measures the model, not the mail server, so nothing here ranks servers by it.
- **An earlier throughput run is not quoted.** [The protocol v3 run of 2026-12-07](evals/v3-2026-12-07.md) (#491) measured throughput, stress and waiting for new mail, with no enforced resource budget. The permission to quote covers the protocol v4 run alone, so no figure from it is on this page.

Records: [agent trial](evals/agent-comparison-2026-11-09.md), [throughput run](evals/v3-2026-12-07.md), [permission to quote](decisions/0146-v4-readme-claim.md).

## How to check it and rerun it

### Check every figure

These rebuild every figure here from the committed evidence, with no server, network or cost:

```sh
cargo test --locked --test v4_publication
cargo test --locked --test tokens_publication
```

The evaluation harness can also recompute the token figures into a fresh temporary directory; the last command is the harness's own proof of those figures:

```sh
cargo build --locked --manifest-path evals/Cargo.toml --bin swarmail-evals
export PATH="$PWD/evals/target/debug:$PATH"
out=$(mktemp -d)
swarmail-evals report --input docs/evals/reference-2026-12-01/paid.jsonl --usage-from docs/evals/reference-2026-12-01/paid --page "$out/accounting.md" > "$out/report.json"
cargo test --manifest-path evals/Cargo.toml --locked --test report token_reference
```

This page's own words, numbers and links are checked by `cargo test --locked --test results_publication`.

### Run the comparison again

The run recorded this command:

```bash
scripts/compare-mail.sh collect-v4 --output {landing}/collect-v4-2026-12-06 --bin mailpit={landing}/collect-v4-install-2026-12-06/mailpit/mailpit --bin mailhog={landing}/collect-v4-install-2026-12-06/mailhog/MailHog_linux_amd64 --bin mailslurper-source-build={landing}/collect-v4-install-2026-12-06/mailslurper-source-build/mailslurper --bin smtp4dev={landing}/collect-v4-install-2026-12-06/smtp4dev/Rnwood.Smtp4dev --bin inbucket={landing}/collect-v4-install-2026-12-06/inbucket/inbucket_3.2.0_linux_amd64/inbucket --bin greenmail={landing}/collect-v4-install-2026-12-06/greenmail/greenmail-standalone-2.1.15.jar --bin alkemio-mailslurper={landing}/compare-bins/2026-11-07-alkemio-mailslurper/root/mailslurper --runtime greenmail={landing}/collect-v4-install-2026-12-06/jre/jdk-21.0.13+9-jre --runtime alkemio-mailslurper={landing}/v4-361-bins/musl
```

`{landing}` stands for the directory holding the pinned executables. Give it an empty output directory of your own, the exact executables the repository's `sources.lock.json` pins (the file the run used), and the runtimes it names for GreenMail and Alkemio's image. It needs a Linux host with cgroup v2, so each server's budget is enforced. A new run's figures stand on their own and are never merged with these.

### Run the token measurement again

This costs money: it runs real models on paid accounts for each model family. The harness's `baseline` command prints its plan before anything runs, and with `--dry-run` launches nothing; the paid run starts only when the plan's product id is passed to `--authorized-product`, with a fresh output directory. The harness's guide gives the commands and the private file that selects each client.

Records: [comparison command](evals/v4-2026-12-06.md#reproduce), [token replay](evals/tokens-2026-12-01.md#reproduce), [paid run](../evals/README.md#paid-baseline-one-operator-command-393-accepted-0137), [paid run through the agent driver](../evals/README.md#the-authenticated-finished-path-session-per-family-operator-owned).
