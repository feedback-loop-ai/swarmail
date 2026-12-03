# 0143 — Retain and explicitly export fixture-proven trial transcripts

- **Status:** accepted (operator, 2026-12-02 — "1. accept", given in chat in answer to the dispatcher's summary of this decision)
- **Date:** 2026-12-01
- **Scope:** Issue 391, transcript acceptance criterion. [Specification](../../specs/trial-transcripts/spec.md)

## Proposed ruling

A published grade cannot explain a wrong tool argument or a misread reply. Amend accepted 0075 §4, 0083 §5 and the direct trial null-sink provision of 0137 to permit a runner-owned, bounded in-memory stdout reader on recognized Claude and Codex launches for retained trials. Allow the wrapper to project recognized events from the current dsh private session or the identity-checked nested driver exchange and return only the closed projection on a runner-owned private pipe. A validated session-file reference is usable only inside this attempt's existing private scratch. Preserve stderr disposal, closed environments, the launch receipt and usage transport. No general stdout forwarding, raw persistence, new ambient authority or provider-side retention is authorized. The narrow argument capture permissions of 0075 and 0119 continue to apply to their existing channel.

Amend accepted 0063 §2 solely for the retained trial metadata envelope. Require version 2 with a fixed transcript binding on every new leaf after operator acceptance. Preserve the existing schema versions of result rows, replay, projection and usage. Permit one private companion bound in the metadata-last commit. Record the observed session sequence with harness ordinals and a closed fixture-backed vocabulary. Missing evidence and truncation carry finite reasons. Export only the bytes independently proved at read time, on a separate operator command. This costs bounded storage, verification work and loss of prose fidelity. Old evidence has no recoverable conversation.

Under 0045 §8, only the operator can accept this exception. Compatible offline schema, verifier and inert proof work may proceed. Launch changes or retention/publication of newly admitted session content that conflict with an accepted ruling wait for acceptance. This proposal grants no authority to spend or to change product identity, cleanup or grading.

## Review return, 2026-12-02

At f398958f the runner supplies no observed session to retention. Started wrapper trials receive a pending reason, while a never-started slot should receive `not_started`. Offline parser fixtures exercise the schema. They cannot establish a pinned producer contract or satisfy the live requirement.

That commit also emits metadata v2. Decision 0063 §2 requires v1, so the earlier classification of those writes as compatible was incorrect. Restore the accepted v1 writer and legacy plan defaults while this decision is proposed. Exercise v2 using isolated test evidence. Preserve experimental leaves privately and refuse that generation explicitly while authority is pending. After acceptance, validate any such leaf against the full revised contract before use. An old format or failed proof gives no authority to retry a paid slot.

The exception costs an additional metadata reader and makes the required binding visible even in a standalone v2 marker. A bound matrix generation supplies a second witness against downgrades. The operator owns acceptance. Until then production retention under v2 and the six-route capture criterion remain outstanding.

## Acceptance, 2026-12-02

The operator accepted this decision on 2026-12-02 (status line above). The
review return above is historical: its closing sentence described the state
before acceptance. Production retention now writes metadata v2 with the
transcript binding and the bound evidence generation, and the six routes are
wired offline. Every route's live contract stays unproved until the
operator's paid live proof for it is recorded in `evals/wrappers.md`; until
then a started session that ran to an observed exit records
`unavailable: live_contract_unproved`.

## Dated addendum, 2026-12-03: live proof recorded (#427)

The operator approved the proof sessions on 2026-12-03 and the dispatcher ran
them; the results are in `evals/wrappers.md`. Claude 2.1.329, Codex 0.172.0
and dsh 0.2.2-rc.1 direct are admitted by exact pin, and dsh's reader was
rewritten for the `session.v4.jsonl` shape the session showed. brokkr driver
0.15.2's checkpoints carry no content, so by the operator's ruling of that
date ("record unsupported, file the issue") the three via-brokkr routes
record `source_unsupported` and the nested checkpoint tap is removed; reading
the session the driver's locator names is #426. The decision text above is
unchanged.
