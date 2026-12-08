# Benchmarks

[← README](../../README.md) · [Guide index](README.md)

| Measurement | Result | How |
|---|---|---|
| Parse + extract | **1.28 µs/mail** (~780k/s/core) | `cargo bench` · criterion median |
| + store insert | **1.58 µs/mail** (~630k/s/core) | `cargo bench` · criterion median |
| + store insert at the default cap, steady state | **~2.1 µs/mail** (~470k/s/core) — memory-only, no `--data-file` | `cargo bench` · criterion median (`ingest/store/insert@cap-steady`) |
| End-to-end SMTP ingest | **5000/5000 exact**, zero loss | `cargo test --release --test rate -- --ignored --nocapture` (100 concurrent fresh sessions; session-latency-bound — scales with cores) |

Reproduce with `cargo bench` (results land in `target/criterion`). The
cap-steady row is the shipped default configuration
(`SWARMAIL_MAX_PER_INBOX` = 100 000): a store prefilled to exactly the cap,
every measured insert evicting exactly one oldest mail — the shape the
accept path runs in production. The uncapped rows above describe an
unbounded store, and before the deque eviction landed, the same cap-steady
bench measured ~13.7 µs/mail at this cap: the front-drain shift, not the
parse, was the cost. The capped query paths publish in the same run
(`ingest/threads/view@cap`, `ingest/store/count@cap`,
`ingest/store/count@cap-filtered`).

These are in-process ingest microbenchmarks. They are not network
throughput, wait latency or agent results, and they compare nothing.
The fair comparison against other mail servers has its own method and
driver: see [docs/evals](../evals/README.md) for what is built, what is
still missing and why. The agent eval
suite's first paid baseline is published with its raw rows in
[`docs/evals/baseline-2026-11-01.md`](../evals/baseline-2026-11-01.md);
the suite is saturated at that difficulty, so the baseline ranks nothing.

*Dated note, 2026-12-07 (#487):* protocol v4's collection of 2026-12-06 is
published as raw measurement, losses first, in
[`docs/evals/v4-2026-12-06.md`](../evals/v4-2026-12-06.md).

*Dated note, 2026-12-07 (#490):* the README's lead quotes that run,
`collect-v4-20261206T173114Z-2242409`, under decision
[0146](../decisions/0146-v4-readme-claim.md): its scope, Swarmail's losses
and the rows not at equal results in one table, derived from the committed
evidence by `tests/v4_publication.rs`. The lead and this note land together,
only once the operator has accepted 0146. This guide adds no comparison
figure of its own.

*Dated note, 2026-12-07 (#491):* protocol v3's collection of 2026-12-07 is
published as raw measurement, losses first, in
[`docs/evals/v3-2026-12-07.md`](../evals/v3-2026-12-07.md). This guide quotes
nothing from it: no resource budget was enforced in that run, and what the
README may quote is a separate proposal (#490).
