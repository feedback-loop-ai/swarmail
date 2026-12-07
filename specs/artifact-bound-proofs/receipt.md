# Implementation receipt: gate-run proofs of the artifact bound (#441)

Recorded on 2026-12-07 by the implement seat. All runs were offline and
local, with no collection, no paid or networked session, no load proof and
no run of `scripts/compare-mail.sh`. Each mutation below was a temporary
edit to one file. It was built and run with the ordinary locked test
(`cargo test --locked --test mail_compare artifact_bound`), then the
original was copied back. A byte comparison (`cmp`) confirmed the restore,
and the suite was green again. No mutation is in a commit.

## 1. The preparation order

`benches/mail_compare/prepare.rs::output_and_scratch` now holds the
statements that `prepare_for` ran inline. They run in the same order: look
up `--output`, refuse an existing output, look up `--scratch`, refuse an
oversized whole-run collect (no chunk, mode `collect`), prepare a chunk's
host and adopt its scope into every spec, then create the scratch
directory with mode 0700. The driver passes `resources::prepare_host`. The
tests pass a closure that answers a distinctive error. `one` moved with the
function, so the driver keeps a single copy. Flag validation, protocol
preflight, specs and API citations still come first in `prepare_for`. Plan
selection, windows, host facts and the manifest still come after.

Baseline: all 11 `artifact_bound` tests pass (1 ignored). With each
mutation in place:

| Mutation of `prepare.rs` | Red test | Failed assertion / observed |
|---|---|---|
| size refusal's call deleted | `the_shared_preparation_refuses_an_oversized_whole_run_after_output_and_before_scratch` | `an oversized whole-run collection was prepared` (line 587) |
| call moved after `DirBuilder::create` | same | `scratch was made before the size refusal` (line 596): the size diagnostic still came, but scratch was on disk |
| call applied to a chunk (`(_, "collect")`) | `a_chunk_is_never_held_to_the_whole_run_refusal_and_reaches_its_host_first` | left: `blocked prerequisite: samples.jsonl of this plan is estimated at 294924238848 bytes …`, right: `host preparation entered (test witness)` |
| call moved before the existing-output refusal | `the_shared_preparation_refuses_…` | line 604: `blocked prerequisite: samples.jsonl of this plan is estimated at 1777876992 bytes …` where `--output already exists` was required |

After each restore, the suite was green: 11 passed, 1 ignored. The ignored
executable proof is unchanged apart from its comment.

## 2. The row allowance

### Writers traced

`RunDir::append`, which writes the `Row` lines of `samples.jsonl`, has one
caller: `runner::emit`. `append_resource` writes protocol 4's resource and
window rows, which carry no `Row` reason or outcome. Every `row(…, outcome)`
call, every `r.outcome =` and every `r.reason =` in `runner.rs` was read.
They are in `throughput`, `fill`, `waits`, `send_one`, `connect_failure`,
`observe`, `answer` (which copies an observation onto its wait row) and
`write_unstarted`. Each one now takes its string from one of these lists,
owned by its producer:

| Producer | List | Selected by |
|---|---|---|
| runner outcomes | `runner::outcomes::ALL` (16) | named entries (`outcomes::ACCEPTED` …) at every writer |
| runner's own reasons | `runner::reasons::ALL` (6) | named entries |
| `Cause` | `Cause::REASONS` (3) | destructured in `Cause::reason` |
| `WireError` | `WireError::REASONS` (7), `WireError::ALL` | destructured in `WireError::reason`; a const assertion ties the two lengths |
| SMTP dispositions | `Disposition::PHASES` (4), `Disposition::OWN_REASONS` (1) | destructured in `Smtp::send`; other ambiguous reasons are wire errors |
| `ToolError` | `ToolError::FIXED` (5), `ToolError::BUDGETS` (5) | destructured in `reason`; every `Budget` is built through `ToolError::REQUEST_COUNT` … `PAGES_PER_SCAN` |

Composed reasons are produced by the production functions themselves:
`connect_reason` (shared by `connect_failure` and `send_one`), `fill`
(`{phase}: {wire}`), and `send_failed`, which was extracted from
`send_one` (`{outcome}: {reason}`). `ToolError::Transport` is built at two
sites, `mcp::Budget::get` and `runner::FindScan`. Both forward
`WireError::reason`.

Why the list is complete: the only way to a `Row` line is `emit`. Every
assignment to `outcome` or `reason` sits in `runner.rs`, and a `grep` for
quoted lowercase words on those lines now finds none. The only foreign
string sources are `WireError` (from `list_all`, `native_wait` and `find`),
`ToolError` (from `poll_wait`) and `Disposition`, and each has its list
above.

The driver's own poll emits only `ToolError::Transport` (a wire label) and
`OPERATION_DEADLINE`. The other `ToolError` labels are adapter-only. The
test keeps them as a conservative input, together with protocol 4's cause
and chunk-deadline reasons and a `final-data` phase that a
failed-before-terminator disposition never actually carries.

### Free text

- Whole-run reasons and outcomes: none. Every whole-run reason and outcome
  is a `&'static str` from a list above, or a composition of such strings.
  Target bodies and paths reduce to finite wire or tool labels.
- Visible token: this field is taken from a target's subject by
  `targets::token_of`, as the first word after `mail-compare` that starts
  with `mc-`. **Finding:** nothing caps the length of that token. A
  conforming run lists only mail it sent, so the token is the driver's
  authored one, at most 64 bytes, and the test uses that.
- Protocol 4 only, outside the width proof: `stream_observe` and the frozen
  `clients/observe.rs` and `clients/stream.rs` (whose hashes the protocol
  pins). These files were left untouched. Their errors:
  - fixed labels (`operation deadline: …`, `no stream is implemented for
    {target}`);
  - `readiness: {e}`, `reconnect: {e}` and `channel: {e}`, built from
    `StreamError`'s display.
  `Head` and `Handshake` text from the target is bounded by
  `Limits::DEFAULT`: 32 KiB for the head and 8 KiB per header line, before
  formatting and JSON escaping. **Finding:** `StreamError::Io` carries an
  OS error message that has no explicit byte cap. These are reported here
  and were not fixed.

### Proof

Baseline: the widest generated row is 641 bytes, below 700 and below the
768-byte allowance. It comes from 132 reason candidates and 16 outcomes.
The widest reason is `failed_before_terminator: final-data: incomplete`
(50 JSON bytes, a conservative composition). The widest outcome is
`failed_before_terminator`.

Mutation: one entry was added to `runner::reasons::ALL`, and only there:
`"send deadline: " + 200 × "x"`, with the array length raised to 7. Result:
`rows_at_the_producers_widest_fields_fit_the_row_allowance` FAILED with
`the widest generated row is 808 bytes, over the 768-byte row allowance`.
After the restore, it passed.

### Bytes unchanged

Each replaced literal has the identical spelling in its list. The record,
report, wire, poll and wait tests were not edited, and they pass with
their original expectations. The only change to the test crate outside
`artifact_bound.rs` is the `prepare` module's inclusion. The frozen
publication proof
`v4_publication::proofs::the_harness_reading_is_the_frozen_sources_and_leads_the_suite_limits`
passes unchanged. `clients/mod.rs`, `evals/` and the stream clients are
untouched.

## Gates (final candidate)

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: pass.
- `cargo test --workspace --locked`: pass. All 39 binaries passed with 0
  failures, including `mail_compare` (674 passed, 57 ignored).
- `cargo build --locked --bin swarmail`: pass.
- In `evals/`: fmt, clippy and `cargo test --locked` (773 passed) against
  the candidate's own `swarmail` binary. All pass.
- `scripts/coverage-gate.sh`: pass at exact 100/100/100.
- `scripts/coverage-gate.sh selftest`: pass.
- `scripts/publish-guard-test.sh`: pass.
- `scripts/seal-branch-test.sh`: pass.
- `cargo deny check licenses`: pass. `native-tls` is absent from the tree.
- `brokkr compile` over `.brokkr/recipes/*/`: **not run**. The pinned
  brokkr binary is not available in this seat's box. This change does not
  touch `.brokkr/`.
