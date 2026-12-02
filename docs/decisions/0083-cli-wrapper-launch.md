# 0083 — Evidence-based CLI launches and declared tool surfaces

- **Status:** accepted (operator, 2026-11-02 — "accept all as recommended",
  given in chat to the dispatcher).
- **Date:** 2026-10-26
- **Issue:** #151 part 1 continuation, epic #164
- **Specification:** [CLI wrapper launch](../../specs/cli-wrapper-launch/spec.md)
- **Supplements:** accepted [0055](0055-agent-eval-harness.md) §§7–10 and its current integration, compatibly with accepted [0071](0071-eval-trap-scoring.md).
- **Preserves:** 0001–0005, current v2 scoring, provenance, sequential admission, privacy, cleanup and all gate/dependency/routing policies. Existing proposed 0063/0073/0075/0076 remain proposed.
- **Number:** The checksum-verified operator ledger of 2026-10-26 allocates 0083 to #151. Decisions 0079/0080 belong to #152, 0081 to GLM routing and 0082 to #153; next free is 0084. Reserved historical numbers are not reused.

## Authority and purpose

The checksum-verified 2026-10-26 operator direction requires launching wrappers
using selected existing logins, measured restrictions and honest per-family
tool-surface disclosure. The linked spec records the exact packet digests and
reconciles both panel positions. This proposal records the new private-input
and public metadata contracts; it does not re-litigate the direction or accept
itself. It changes no frozen guarantee or mail behavior.

## Proposed ruling

1. Three fixed recipes in the existing eval executable launch the six approved
   models without retries, substitution, effort overrides or goal rewriting.
   Configuration admits only fixed closed versioned selections and measured
   exclusion mechanisms. Unexcludable managed sources cause prelaunch refusal;
   tool asymmetry does not. No provider call belongs to delivery proof.
2. One explicitly selected owner-only file per family supplies its existing
   login. Claude projects a minimal inference-scope OAuth record; Codex projects
   ChatGPT id/access/account tokens with an inert refresh placeholder; dsh
   exports only the selected route key. Bound descriptor-validated reads and
   private-before-payload files under trial HOME replace ambient inheritance.
   Never copy login directories, rotate source credentials or publish secrets.
3. Current schema-2 rows require a closed canonical descriptor at
   provenance.agent.tool_surface. It names declared configuration, evidence
   revision, restrictions and conservative residual access. Builtin, unknown
   external and invalid-request descriptors are explicit. Include setup failures
   and never-started rows without claiming execution. Assigned contexts,
   retention/replay and baseline accounting validate the same descriptor.
4. Reject older rows lacking that descriptor, malformed profiles and conflicting
   declarations. Keep catalogue/snapshot/result versions 2 and existing envelope
   versions, score precedence and report formulas. Historical evidence needs
   its historical binary. Reports retain profile differences and explicitly
   state tool asymmetry; no opaque profile-only or inferred two-tools claim.
5. Null raw CLI stdout/stderr at launch. Give the fixture helper a separately
   cleared environment through an exec boundary inside the existing executable.
   Keep CLI/helper descendants in the runner's registered group. Only the
   existing owner controls deadline, termination, reaping, private-state disposal
   and admission release. Actual cessation, not leader exit, precedes scoring.
6. Versioned help/config and nearby-version live measurements justify assembly
   only. Authenticated six-model smoke, exact-version interoperability and live
   dsh HTTP MCP are operator-owned outstanding proof. All rows stay unconfined;
   same-uid hostility, escaped sessions and crash-proof cleanup are not promised.

## Alternatives and costs

Adopt simplicity's fixed builders, closed JSON and exec; reject a platform,
dotenv grammar, refresh subsystem and second supervisor. Cost: reviewed recipe
updates, operator credential preparation/renewal and dependency on the existing
cleanup owner. Adopt robustness's explicit Claude tool names and effective
helper environment boundary. Cost: catalogue parity maintenance and another
small dispatch/proof path. Choose simplicity's strict new reader over the
optional old-row fallback robustness allowed. Cost: historical-binary access
for older rows. Adopt both panels' typed disclosure and residual honesty; native
Codex/dsh tools remain a confounder that reports must show.

## Delivery boundary

Earlier continuation scope; superseded by the dated integration scope below.

Compatible implementation under these scoped operator directions may proceed
while proposed; any actual contradiction of an accepted ruling waits for its
operator amendment. No acceptance is granted here. The chief commits exactly
this proposal and the three linked design artifacts. The sequence forbids an
index edit in that commit; implementation scope also excludes unrelated root
document edits. Decision-index integration remains operator/documentation-owner
work before any inventory requirement can be called green, not permission to
widen this delivery or accept the proposal.

All local gates and independent eval proofs remain required. The known #243
absent issue199 authority packet is not fabricated or waived. Design drafting
and structural validation are not implementation success, live smoke, baseline
publication or whole-feature verification. Only the engine chooses the next
phase. Commit unsigned; never push.

## Dated integration scope — 2026-10-26

The [wrapper integration task](../../specs/wrapper-integration/spec.md)
supersedes the earlier index-owner restriction above. This delivery explicitly
merges locally available main, retains #243's tracked authority/link repair,
renumbers this proposal to the operator-allocated 0083 and adds its proposed
index row. It changes no wrapper behavior or runtime provision in this proposal.
The earlier missing-index and absent-link failures remain historical evidence;
all required local gates must be reproved on the combined committed candidate.
This proposal remains proposed; only the operator accepts decisions.

## Dated addendum — 2026-11-02 (at acceptance)

The operator accepted this record on 2026-11-02. The text above is unchanged
and remains the record of what was proposed. This addendum states what has
moved since it was written, checked against `main` at `c336c95`; it rules
nothing beyond the acceptance.

- **The Preserves line is stale.** It says 0063/0073/0075/0076 "remain
  proposed". The operator accepted all four on 2026-10-26 (`ebc7848`, #250):
  [0063](0063-eval-provenance.md), [0073](0073-matrix-cancellation.md),
  [0075](0075-eval-privacy.md) and [0076](0076-sequential-eval-trials.md).
- **Proof still owed.** The authenticated six-model smoke, exact-version
  interoperability and live dsh HTTP MCP remain operator-owned. The
  [2026-11-01 baseline](../evals/baseline-2026-11-01.md) records that
  `dashscope/glm-5.3` failed its authenticated smoke (HTTP 429
  `insufficient_quota`) and that five models ran.

## Dated pointer — 2026-12-02 (0143, accepted)

The operator accepted [0143](0143-trial-transcripts.md) on 2026-12-02
("1. accept"). It amends §5 of this record: on a retained trial the runner issues the
wrapper a transcript capability (a nonce and a runner-owned stream), and a
recognized direct Claude or Codex CLI's stdout reaches the runner's bounded
in-memory reader instead of the null sink; a nested wrapper returns only its
closed projection. Unretained trials, dsh's own stdout, the driver's stdout
and every non-wrapper agent keep the null sink, and stderr is still
discarded. No paid or authenticated session has proved a route live yet, so every
started wrapper session that ran to an observed exit records
`unavailable: live_contract_unproved` (a session that never started records
`not_started`, one cut before its exit `interrupted`) until the
operator's live proof for its route is recorded in `evals/wrappers.md`. The
text above is unchanged.
