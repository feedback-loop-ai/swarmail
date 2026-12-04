# Driver session-file proof, 2026-12-04 (#426)

The operator asked for #426 to start against brokkr driver 0.17.0. The
dispatcher ran one signed-in session per family through `brokkr driver
<family>` 0.17.0 against a fresh memory-only Swarmail holding one synthetic
mail. Each session was asked for one sentence, three MCP calls
(`swarmail_get_latest_email`, `swarmail_wait_for_code`, and
`swarmail_list_attachments` with an unknown id, which fails) and a closing
sentence. Models: `claude-sonnet-5-5`, `gpt-6-luna`,
`spark-glm/GLM-5.3-Flash-EXL3`.

The files here are shape-only copies of the session file each locator named:
keys, types, discriminators, Swarmail tool names and id linkage are kept;
every other string is `s`, every number `0`, and argument and result objects
are `{"_": "redacted-object"}`. Lists are cut to three entries.

## What driver 0.17.0 sends

The checkpoints have the same fields as 0.15.2's: no `data.event`, no text,
no arguments, no results. Each session sends a `transcript` checkpoint at
the start and repeats it on the `<family>-session-finished` checkpoint
(Claude and Codex; the dsh session was ended by the timeout before one).

| Family | `kind` | `locator` | `home` | File the locator named |
|---|---|---|---|---|
| Claude | `claude-session` | the session id (a UUID) | the Claude projects directory | `<home>/<cwd slug>/<locator>.jsonl` |
| Codex | `codex-thread` | the thread id (a UUID) | the Codex home | `<home>/sessions/<YYYY>/<MM>/<DD>/rollout-<timestamp>-<locator>.jsonl` |
| dsh | `dsh-session` | `sessions/brokkr/seat-<random>` | the dsh home | `<home>/<locator>/<cwd slug>/session-<id>/session.v4.jsonl` |

## What each file holds

- **Claude** (`claude-2.1.336.session.ndjson`). `assistant` and `user`
  records carry `message.content` blocks in the stream's shape: `text`,
  `thinking`, `tool_use` (`id`, `name`, `input`, `caller`) and `tool_result`
  (`tool_use_id`, `content`, `is_error` only when true). Many other record
  types surround them (`session-owner`, `queue-operation`, `attachment`,
  `api-request*`, `cost-state` and others). There is no terminal `result`
  record; the last record was `cost-state`. The CLI on this host had updated
  itself to 2.1.336, so this is **not** the pinned 2.1.329.
- **Codex** (`codex-0.172.0.rollout.ndjson`). This is not the `exec --json`
  stream. Records are `{type, payload}`. An `event_msg` whose payload type is
  `item_completed` carries an `item`: `AgentMessage` (`content[]` of `Text`),
  `McpToolCall` (`server`, `tool`, `arguments`, `status` `completed` or
  `failed`, `result.content[]`, `result.isError`) and `Reasoning`,
  `UserMessage`. `event_msg`/`task_complete` ends the turn. The model reached
  the MCP tools through `custom_tool_call` records named `exec`; those are
  not MCP calls. `session_meta.cli_version` was 0.172.0, the pin.
- **dsh** (`dsh-0.2.2-rc.1.driver-session.v4.ndjson`). The same v4 records
  as the direct route (`assistant/message`, `tool/call`, `tool/result`), one
  directory level deeper. The session did not finish by itself: it kept
  trying to write its result file and the 300-second timeout ended it, so
  this file shows an interrupted session.

## Limits

One session per family. Claude was 2.1.336, not the pin. Nothing was run
through the eval wrapper, so whether each home sits inside the trial's
private HOME under the wrapper is not shown here.
