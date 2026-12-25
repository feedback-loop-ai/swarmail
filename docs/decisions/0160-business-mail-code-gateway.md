# 0160 — A code-only gateway in front of Swarmail

- **Status:** accepted (operator, 2026-12-25)
- **Date:** 2026-12-24
- **Scope:** Issues #447 and #448. A separate Cargo workspace under `business-mail/`. No change to
  the `swarmail` crate, its lock file or its release.
- **Specification:** [Business-mail code-only gateway](../../specs/business-mail-code-gateway/spec.md).
- **Authority and hold:** 0001, 0002 and 0005 (untouched, no `src/` diff). The
  operator accepted this record on 2026-12-25.

## Context

The S03 contract on the pilot line proves a signed code fact through a facade inside one test. Its
specification rejects a production facade crate. The operator has since asked for a first Handfest
integration that reads codes only, which needs a program that an agent can call.

## Ruling

1. The gateway is its own program and workspace. It calls Swarmail's published REST and MCP
   interfaces and is not a dependency of Swarmail.
2. Its core depends on interfaces of its own and on no concrete crate of Handfest or Swarmail. One
   adapter for each connects them. Only the authority adapter depends on Handfest crates, pinned to
   one commit until a Handfest release exists.
3. It answers with one code or one fixed refusal. S03 answers `unknown` for missing evidence; here
   that would tell a code-only caller that a message without a code exists.
4. It makes no claim about who issued a code. S03's signed fact stays the contract for that.

## Consequences

- Swarmail stays a test server that trusts its callers. The protection holds only where the gateway
  is the agent's only way in.
- Another authority, or another mail server, needs a new adapter and no change of the core. It has to
  pass the same contract tests, which include that a use happens inside its decision.
- The gateway has its own checks to run and its own lock file to keep current.
