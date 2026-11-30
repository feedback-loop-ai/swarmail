# 0141 — `claude-dashscope`: claude-careful with a DashScope Qwen chief

- **Status:** proposed
- **Date:** 2026-11-30 (operator direction given 2026-11-30)
- **Scope:** one additional recipe and one office, under
  [0057](0057-codex-delivery-recipes.md) and accepted
  [0099](0099-claude-careful-recipe.md). No existing recipe, office, adapter,
  charter, decision body or decision status changes; the folder's own
  `.brokkr/bundle.json` still extends `claude-careful`.
- **Source:** operator directions to the operator's assistant, 2026-11-30:
  a Claude recipe that brings DashScope in, with the Spark GLM tests seat
  left where it is (“don't move the spark seat!”), then “chief is qwen
  4.0-max” “on dashscope”. This record accepts no decision.

## Context

`claude-careful` (0099) hires no Codex model and no DashScope model: its
design chief is Claude Fable 5.2. DashScope is already a declared dsh route
(`dashscope`, `uncontracted`, credentialed by `DASHSCOPE_API_KEY`, decision
0013), and `qwen-max` already resolves to `dashscope/qwen4-max` (Qwen 4.0
Max, operator 2026-11-16). A dsh chief is not new to the engine: the base
`chief-architect` office selects dsh `glm-flash` without hands, and the
journal records dsh chiefs on GLM-5.3-Flash.

## Proposed ruling

1. **`.brokkr/recipes/claude-dashscope` extends `claude-careful`** and
   overrides exactly the description and the `design` seat. The engine has
   no agent-only override of a sequence, so the recipe restates
   claude-careful's design seat with one change: the `chief` step's office
   is `dsh-chief-architect`. The positions (Opus 5.5 simplicity, official
   DeepSeek Flash robustness), the offline design check, intake (Haiku 5.5),
   implementation (Sonnet 5.5), all five reviewers — including the Spark
   GLM-5.3-Flash tests member — limits, policy, protected review, security
   hold, verify and ship are claude-careful's, field for field.

   | Seat | Office | Adapter | Model → concrete | Effort | Hands |
   |---|---|---|---|---|---|
   | Design: chief | `dsh-chief-architect` | dsh | `qwen-max` → `dashscope/qwen4-max` (`dashscope`, uncontracted) | provider default (not applicable) | none |

2. **Office.** `dsh-chief-architect` is an overlay of `chief-architect` with
   that office's charter, a single-model chain `["qwen-max"]` and an
   explicit empty effort map: the dsh adapter exposes no reasoning control on
   the DashScope route (0057's 2026-10-23 measurement), so an effort would
   fail before provider I/O. No fallback: a DashScope outage never
   authorizes a substitute chief.
3. **No hands.** dsh declares `mcp` and `tool_permissions` unsupported and
   the pinned engine refuses hands it cannot box (0099 rule 4). The chief
   authors and commits the spec through dsh's own tools in the candidate,
   as the base GLM chief did; that conduct is a charter obligation, not a
   box. The design check that follows is unchanged and model-free, so a
   chief that commits a malformed design is still refused before any code is
   written.
4. **Validator copy.** As in claude-careful, the restated design seat's
   `./scripts/design-check.sh` resolves against the leaf, so
   `.brokkr/recipes/claude-dashscope/` carries byte-identical copies of
   self's validator and its two speckit helpers;
   `tests/delivery_recipes.rs` refuses drift.
5. **Proof.** `tests/codex_review_routing.py` resolves the recipe through
   the pinned engine and asserts the composed manifest equals
   claude-careful's everywhere except the `design:chief` agent, site, hands
   and boundary, pins that row (office, dsh, `qwen-max`,
   `dashscope/qwen4-max`, `dashscope` uncontracted, no effort, no hands) and
   refuses fifteen one-fault mutants. `tests/delivery_recipes.rs` checks the
   recipe and office source with sixteen mutants. Neither calls a provider.

## Consequences

- One DashScope session per design attempt, billed to the operator's token
  plan; nothing else in the lane changes cost.
- Use it explicitly with `brokkr run --recipe claude-dashscope`; a plain
  `brokkr run` stays on `claude-careful`.
- The recipe preserves every accepted ruling, so it may land while this
  record is proposed (house rules, accepted 0045 §8); every shelf directory
  compiles in CI either way.
