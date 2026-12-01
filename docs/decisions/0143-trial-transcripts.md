# 0143 — Retain and explicitly export fixture-proven trial transcripts

- **Status:** proposed
- **Date:** 2026-12-01
- **Scope:** Issue 391, transcript acceptance criterion. [Specification](../../specs/trial-transcripts/spec.md)

## Proposed ruling

A published grade cannot explain a wrong tool argument or a misread reply. Amend accepted 0075 §4, 0083 §5 and the direct trial null-sink provision of 0137 to permit a runner-owned, bounded in-memory stdout reader on recognized Claude and Codex launches for retained trials. Allow the wrapper to project recognized events from the current dsh private session or the identity-checked nested driver exchange and return only the closed projection on a runner-owned private pipe. A validated session-file reference is usable only inside this attempt's existing private scratch. Preserve stderr disposal, closed environments, the launch receipt and usage transport. No general stdout forwarding, raw persistence, new ambient authority or provider-side retention is authorized. The narrow argument capture permissions of 0075 and 0119 continue to apply to their existing channel.

Permit one private companion bound in the metadata-last commit. Record the observed session sequence with harness ordinals and a closed fixture-backed vocabulary. Missing evidence and truncation carry finite reasons. Export only the bytes independently proved at read time, on a separate operator command. This costs bounded storage, verification work and loss of prose fidelity. Old evidence has no recoverable conversation.

Under 0045 §8, only the operator can accept this exception. Compatible offline schema, verifier and inert proof work may proceed. Launch changes or retention/publication of newly admitted session content that conflict with an accepted ruling wait for acceptance. This proposal grants no authority to spend or to change product identity, cleanup or grading.

## Implementation status (2026-12-01)

The parts compatible with today's rulings have landed in `evals/`:

- the closed version-1 schema and the bounded projector, with offline
  Claude and Codex pinned-shape parsers (`src/transcript.rs`);
- the independent byte verifier;
- the metadata-version-2 companion, committed before the marker for every
  retained leaf;
- the `evidence_generation` marker on new matrix plans, plus the legacy and
  downgrade reads;
- the explicit `publish-transcript` and `select-transcripts` commands;
- the free proof in `tests/proof.rs`.

Nothing in the launch contract changed. Every wrapper-profile session on
both routes is recorded as `unavailable: launch_exception_pending`. Wiring
the direct stdout reader, the dsh session reader and the nested driver
handoff waits for the operator's acceptance of this proposal.

