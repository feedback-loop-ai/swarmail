# MCP client receipts

One receipt per client and date, named `YYYY-MM-DD-<client>.json`, where
`<client>` is `claude-code`, `codex`, `mcp-inspector`, `claude-desktop` or
`antigravity`.
The checklist, the capture procedure and the field table are in
[`docs/agents/client-matrix.md`](../../agents/client-matrix.md). Part of
issue #392.

`cargo test --locked --test agent_setup_docs client_matrix` checks every
file here except this README. It checks the shape of each file only, and it
prints `no receipts yet` while there is none. A receipt is recorded by the
operator, or by a dispatcher on the operator's behalf, from an observation
through the named client. Synthetic receipts live only inside the tests'
temporary directories, never here.

The MCP Inspector's headless CLI route writes its draft with
`swarmail-evals client-matrix run`, outside this directory. The operator
reviews the draft before copying it here. `swarmail-evals client-matrix
validate <file or directory>` applies the same checker. A red draft is
recorded as red.

**Status, 2026-11-22: no receipts yet.** None of the four clients has a
recorded result, so the compatibility exit criterion of epic #164 is not met.
On 2026-11-24 the Inspector runner landed, proven only with an offline
stand-in; there are still no receipts.

**Update, 2026-11-30:** the first receipt is recorded. A real MCP Inspector
2.13.0, driven headless through its CLI by the runner (accepted 0140), passed
all six steps at revision `2025-11-25`:
[`2026-11-30-mcp-inspector.json`](2026-11-30-mcp-inspector.json), recorded by
the dispatcher on the operator's approval. Claude Code, Codex and Claude
Desktop have no receipt yet, so the criterion is still not met.

**Update, 2026-12-03:** Claude Code 2.1.335 and Codex CLI 0.172.0 are
recorded, each headless from one session and read from a loopback capture.
Both passed all six steps, Claude Code at revision `2025-11-25` and Codex at
`2025-06-18`: [`2026-12-03-claude-code.json`](2026-12-03-claude-code.json) and
[`2026-12-03-codex.json`](2026-12-03-codex.json), recorded by the dispatcher
on the operator's approval. Claude Desktop has no receipt yet, so the
criterion is still not met.

**Update, 2026-12-03 (0144):** the operator ruled that the Antigravity CLI
counts as the fourth client in Claude Desktop's place (accepted
[0144](../../decisions/0144-antigravity-fourth-client.md)). Antigravity CLI
1.5.22, headless over stdio in one session, passed all six steps at revision
`2025-11-25`: [`2026-12-03-antigravity.json`](2026-12-03-antigravity.json),
recorded by the dispatcher on the operator's approval. All four clients of
the criterion now have a green receipt. The compatibility verdict is the
operator's to read from them.

**Verdict, 2026-12-03:** the operator read the four receipts and accepted
them as the four-client compatibility result, for these clients at the
recorded versions. The compatibility exit criterion of epic #164 is met.
