# What Swarmail's measurements show

Swarmail is a mail server for automated tests: a test, or an AI agent running a test, sends mail to it and reads it back. This page, for newcomers, says how Swarmail compares with other mail servers for tests, how many tokens AI models spent on tasks with it, what has not been measured, and how to check and rerun it all. Every figure is copied from a published record by the program that writes it, a test fails if they differ, and no figure is combined or ranked with a figure from another run.

## How Swarmail compares with other mail servers for tests

Seven mail servers for tests, in nine rows (MailSlurper three times: its official release, a build from source and Alkemio's patched image), measured by one method in one run, `collect-v4-20261206T173114Z-2242409`, collected on 2026-12-06 under protocol v4, the fourth version of this repository's measurement rules. Swarmail is the candidate, built from this repository; the others are their projects' own releases, checked by digest, except the source build and Alkemio's third-party image. The official MailSlurper release does not start, so its row has no figures.

{{comparison}}

The budget is a ceiling, not cores reserved for a server.

Records: [full results](evals/v4-2026-12-06.md), [limits](evals/v4-2026-12-06.md#limits-of-this-run), [every cell](evals/v4-2026-12-06-cells.md), [the README's table](../README.md), [permission to quote](decisions/0146-v4-readme-claim.md), [permission for this page](decisions/0147-public-results.md).

## Tokens per success

On 1 December 2026 six AI models each tried the same 16 small tasks five times, 480 scored attempts in all. Each task asks an agent to finish one step of a test web application, such as confirming a sign-up, by reading the mail Swarmail received; a program scored each attempt. Models read and write text in tokens, pieces of words that providers count and bill by. **Tokens per success** is the input plus output tokens of every scored attempt, divided by the number of attempts that passed. It describes the models, and compares Swarmail with no other server.

{{tokens}}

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
