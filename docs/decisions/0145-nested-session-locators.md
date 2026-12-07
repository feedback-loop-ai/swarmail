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

## Addendum, 2026-12-05: the driver pin moved to 0.17.0

Recorded at implementation (#426, part of #391; [specification](../../specs/nested-driver-pin/spec.md)).
The accepted text above is unchanged.

- **Launch identity.** The nested driver pin is brokkr 0.17.0, with the
  release identity the [December 5 proof](../../specs/trial-transcripts/driver-proof-2026-12-05/README.md)
  records: archive (`brokkr-linux-x86_64.tar.gz`) sha256
  `77dc57a5f436b3001be82dc6f9401e824fd866f0677735e3df663b20c971ce0e`,
  extracted executable sha256
  `e54ca62ade259152eeed91e0776ed1e65427fe6a21a977733b0724f62e18a8d6`, banner
  `brokkr 0.17.0`. The eval recipe's read-only bind of the release moved to
  `~/.local/share/brokkr-0.17.0` with it. A selection naming 0.15.2 refuses
  `driver_version_unsupported` before any credential, projection or driver.
  The CLI pins (Claude 2.1.329, Codex 0.172.0, dsh 0.2.2-rc.1) and the
  delivery engine's pin are unchanged.
- **Retained evidence.** Following 0142, paid rows and usage companions
  written under 0.15.2 keep their original product identity, profile,
  assignment and contract binding, read back and report as before, and keep
  their historical transcript presence or absence. Resume and launch require
  the original identity, so they refuse under the new pin
  (`contract_drift`, `wrapper_contract_drift`). History grants no new launch
  eligibility and no retroactive transcript.
- **Exchange.** The forge-driver/v1 shapes recorded on December 4 and 5
  (capabilities, accepted, the transcript checkpoint's descriptor repeated on
  the family's session-finished checkpoint, one result) match what the
  wrapper reads, so its grammar did not change.
- **Admission.** `NESTED_LIVE_PROVED` still ships empty and the nested routes
  record `source_unsupported`. Claude's pinned on-disk proof and dsh's
  observed exit were recorded on December 5. Each family's one outstanding
  proof is a live session through the eval wrapper placing its file inside
  the trial's private HOME, which needs a paid baseline product the operator
  has not approved.

## Addendum, 2026-12-07: placement observed, no pair listed

Recorded at implementation (#426, part of #391; [specification](../../specs/nested-placement/spec.md)).
It rules nothing; the accepted text above is unchanged, and acceptance of
anything remains the operator's.

- **The third proof's observation.** One approved paid baseline product of
  30 trials ran on 2026-12-06 through the eval wrapper and the pinned 0.17.0
  driver ([receipt](../../specs/trial-transcripts/placement-proof-2026-12-06/README.md)).
  In each of the 30 trials, ten per family, one session file lay inside the
  trial's private HOME at the reader's layout, with that family's pinned
  driver live in the trial's work directory; every dsh session directory also
  held `session.lock`. Offline, the same release named each family's home at
  the trial's private HOME plus its root under the wrapper's environment.
- **What it does not show.** The observation was taken from outside the run
  and did not capture the paid driver's `transcript` checkpoint. For each
  family, the match between the driver's descriptor (Claude's home and session
  UUID, Codex's home and thread UUID, dsh's home and seat locator) and the
  observed file is not recorded, and `evals/wrappers.md` asks for the file the
  driver names.
- **Pairs listed: none.** `NESTED_LIVE_PROVED` ships empty. Each candidate
  pair (Claude Code 2.1.329, codex-cli 0.172.0 and dsh 0.2.2-rc.1, each under
  driver 0.17.0) has its on-disk file proof (2026-12-05, 2026-12-04,
  2026-12-04/05), its observed finish (2026-12-05, 2026-12-04, 2026-12-05)
  and its observed placement (2026-12-06); the descriptor match above is the
  one gap. A listing waits for that match, or for the operator's ruling that
  the placement observation suffices.
- **Proved offline with it.** A dsh lock beside the session file neither
  refuses the read nor is read; rows written while unlisted keep
  `source_unsupported` and grant no retroactive transcript; listing a pair
  changes no paid product id and no contract identity.
