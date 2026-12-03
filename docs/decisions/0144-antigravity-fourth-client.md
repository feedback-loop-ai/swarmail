# 0144 — Count the Antigravity CLI as the fourth matrix client

- **Status:** accepted (operator, 2026-12-03 — "I'd rather have agy", then
  "1. ruled 2. approved" to "A ruling that agy is the fourth client" and
  "Approval for the run itself", given in chat).
- **Date:** 2026-12-03
- **Scope:** Part of #392, epic #164. The fourth client of the compatibility criterion. [Client matrix checklist](../agents/client-matrix.md)

The epic's compatibility criterion asks for green recorded results from Claude Code, Codex, the MCP Inspector and one more MCP client. [0079](0079-mcp-version-negotiation.md) and [0080](0080-mcp-source-reconciliation.md) named Claude Desktop as that fourth client. Claude Desktop needs a person at the app and does not run on the Linux host where the other three receipts were recorded. Its place in the matrix was to show a real client driving the `swarmail mcp` stdio bridge, since the other three routes are HTTP.

Count the Antigravity CLI (`agy`, slug `antigravity`) as the fourth client. It is recorded over stdio through the same pass-through capture wrapper the Claude Desktop route uses, headless through its print mode, in one session against one fresh server and one delivery. The six steps, the receipt fields and the evidence rule are unchanged: a step passes only on the client's own request and the server's reply with the same `id`. The receipt checker accepts `antigravity` as a client slug.

Claude Desktop stays a named, recordable client with its own route, but its receipt is no longer required for the criterion. Where 0079 and 0080 say the Claude Desktop receipt is owed before compatibility is claimed, read the Antigravity receipt in its place. Nothing else in either decision changes.

The cost is that the matrix no longer covers a desktop app with a person at it. A reader who needs that evidence records the Claude Desktop route. Only the operator reads the four receipts as a compatibility verdict.
