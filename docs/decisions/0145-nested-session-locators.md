# 0145 — Read a nested trial's session through its validated driver locator

- **Status:** accepted (operator, 2026-12-05 — "approve 0145", given in chat in answer to the dispatcher's summary of this decision)
- **Date:** 2026-12-04
- **Scope:** Issue #426, part of #391. [Specification](../../specs/nested-session-locators/spec.md)

[0143 and its December 3 ruling](0143-trial-transcripts.md) authorize direct transcript capture and prescribe `source_unsupported` for current nested launches. The [December 4 file proof](../../specs/trial-transcripts/driver-proof-2026-12-04/README.md) shows where three producers write content. Their checkpoints identify files. They contain no transcript events. Only the operator can accept the following extension. While proposed, exercise the readers offline and keep the nested launch and retention refusals.

## Proposed read authority

On a recognized retained launch with an independently proved exact nested CLI and driver binding, permit the runner to open one file for that agent. Use only a transcript locator from that wrapper's stage-, effect- and attempt-validated driver exchange. Accept matching repeated descriptors. Conflicts, malformed fields, unexpected kind, id, home or path yield `format_unknown`. Never derive a locator from event content or an invalid exchange: a protocol or identity failure supplies no evidence. A valid exchange whose session the driver reports failed, a timeout for one, keeps its locator unfinished, so the file's proved prefix stays `interrupted`.

| Family and kind | Locator and expected home beneath the agent's private HOME | Sole eligible file relative to that home |
| --- | --- | --- |
| Claude, `claude-session` | UUID, `.claude/projects` | `<cwd slug>/<UUID>.jsonl` |
| Codex, `codex-thread` | UUID, `.codex` | `sessions/YYYY/MM/DD/rollout-<timestamp>-<same UUID>.jsonl` |
| dsh, `dsh-session` | literal relative `sessions/brokkr/seat-<token>`, `.dsh` | `<locator>/<cwd slug>/session-<id>/session.v4.jsonl` |

Anchor lookup at the runner's private HOME descriptor. Compare the claimed home component by component with the expected root. Reject traversal and alternate layouts. Enumerate relative to held parents, requiring one entry at each level that needs discovery, including the Codex rollout selection. Stop on a second entry. Open each component relative to its parent without following links. Open the leaf nonblocking, verify the opened descriptor names a regular file, and reject multiply linked leaves. An unsafe or ambiguous selection yields `format_unknown`. A genuinely absent file supplies no evidence. Read after group cleanup and before scratch disposal. Apply direct dsh's 4 MiB input cap plus one overflow witness and the existing frame, depth, event, in-flight and trial budgets. Retain only the existing closed, roster-filtered projection.

## Proposed launch identity and limits of proof

Move the nested driver launch pin from 0.15.2 to 0.17.0 in a subsequent reviewed change following operator acceptance. Apply [0142's retained-evidence pattern](0142-codex-pin-172.md) to all nested profiles. Keep paid 0.15.2 rows readable with their original product identity, bindings and required usage proof. Resume requires the original identity. Historical evidence grants neither new launch eligibility nor retroactive transcript capture.

On driver 0.17.0, Codex 0.172.0 has a matching on-disk proof and observed finish. Claude's proof used 2.1.336 and still requires the pinned 2.1.329. dsh 0.2.2-rc.1 timed out at 300 seconds and still requires an observed exit. No file proof used the eval wrapper. Establish the wrapper's private HOME placement for each eligible family. Enable only proved pairs. This costs a separate driver generation for retained reads and can forfeit diagnostic evidence whenever attribution is ambiguous.

## Acceptance, 2026-12-05

The operator accepted this decision on 2026-12-05 (status line above). The
text above is as proposed and reads in the proposal's voice. Acceptance
admits no nested pair by itself: the admission table still ships empty, and
the via-brokkr routes keep recording `source_unsupported`. The driver pin
move to 0.17.0 is now permitted as its own reviewed change. Each pair is
admitted only after its proof is recorded in `evals/wrappers.md`: Claude on
the pinned 2.1.329, dsh with an observed exit, and every family's private
HOME placement under the eval wrapper.
