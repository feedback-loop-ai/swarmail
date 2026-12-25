# Code-only gateway

An agent asks this program for one login code and gets that code or a fixed refusal, never the mail.
Each read and each delivery needs a signed [Handfest](https://github.com/feedback-loop-ai/handfest)
permission and leaves a record. Behind it runs an unmodified Swarmail. Use synthetic mail alone: see
the [specification](../../specs/business-mail-code-gateway/spec.md) for what this does not show.

Swarmail trusts every caller, so the gateway protects only an agent that cannot reach Swarmail itself.

## Run

`cargo run --release -p code-gateway -- gateway.json`, with a file such as this. Relative paths start
at its directory.

```json
{
  "listen": "127.0.0.1:9180",
  "swarmail": "127.0.0.1:8025",
  "ledger": "ledger.sqlite",
  "policy": "trust-policy.json",
  "callers": {
    "agent": {"key": "ed25519:…", "token_file": "agent.token"}
  },
  "longest_wait_seconds": 120,
  "max_revocation_age_seconds": 10,
  "max_waits": 100,
  "max_waits_per_caller": 4
}
```

- `policy` is a Handfest trust policy. It names who may give permission for which mailbox. For a policy
  with several tenants, add `"tenant"`.
- `key` is the caller's Handfest key ID. `token_file` holds the caller's bearer token, 32 or more
  characters, and only its owner may have access to the file.
- A grant pins the definition `business-mail.code.v1` and allows `mail.code.read` on
  `message "mailbox/<mailbox>/*"`.

## Ask

Every request has `Authorization: Bearer <token>` and `Handfest-Permission: <JSON list of the signed
grants, the root first>`. An MCP client sets both as fixed headers, so the model never sees them.

| | REST | MCP tool at `POST /mcp` |
| --- | --- | --- |
| Read | `GET /v1/mailboxes/{mailbox}/messages/{message}/code` | `read_code` |
| Wait | `POST /v1/mailboxes/{mailbox}/wait?timeout_seconds=60` | `wait_for_code` |

Both give the same JSON: `{"outcome": "code", "message": …, "code": …}`, or an `outcome` of `refused`,
`ended`, `unavailable` or `bad_request` and nothing else.

## Test

`SWARMAIL_BIN=<a built swarmail> cargo test --workspace`. The test of the confined agent needs `bwrap`
and fails where it cannot make a network of its own.
