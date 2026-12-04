# Transcript live proof, 2026-12-03

Part of #427 and #391 (accepted decision 0143). The operator approved these
sessions on 2026-12-03; the dispatcher ran them.

Each file is a **shape-only** copy of one live capture. Keys, value types,
record and block discriminators (`type`, `subtype`, `role`, `status`,
`stop_reason`), Swarmail tool and server names and the linkage between ids
are kept. Every other string is `"s"`, every number is `0`, ids are renumbered
`id-N`, lists are cut to three entries, and argument, structured-result,
usage-by-model and request-header objects are replaced by
`{"_": "redacted-object"}`. The raw captures were deleted. No file here holds
mail, prompts, model output, account data, paths or tokens.

Each session ran one signed-in CLI against a fresh memory-only Swarmail with
one synthetic mail, and asked for one short sentence, then
`swarmail_get_latest_email`, `swarmail_wait_for_code` and a
`swarmail_list_attachments` call with an unknown id (which fails), then one
closing sentence.

| File | Producer | How it was run |
|---|---|---|
| `claude-2.1.329.ndjson` | Claude Code 2.1.329, `claude-sonnet-5-5` | the wrappers.md recipe flags, stdout |
| `claude-2.1.335.ndjson` | Claude Code 2.1.335, `claude-sonnet-5-5` | the same without `--permission-prompts none` and `--restricted` |
| `codex-0.172.0.ndjson` | Codex CLI 0.172.0, `gpt-6-luna` | `exec --json` with the recipe flags, stdout |
| `dsh-0.2.2-rc.1.session.v4.ndjson` | dsh 0.2.2-rc.1, `spark-glm/GLM-5.3-Flash-EXL3` | `--profile headless --patch` with the direct overlay; the file is `sessions/<cwd slug>/session-<id>/session.v4.jsonl` |

The CLIs were run by hand with the recipe's flags, not through the wrapper.

## Via brokkr (driver 0.15.2)

One session per family through `brokkr driver <family>`. No capture is kept:
the checkpoints hold no content to project. Each `checkpoint.data` held only
these keys: `step`, `model`, `effort`, `harness`, `launch`, `turn`, `profile`,
token counts, `num_turns`, `exit_code`, `total_cost_usd`, `tool`, `target`,
`observation` (`call`, `format`, `tool` with `kind` and `name` or `server`
and `tool`) and `transcript` (`kind`, `locator`, `home`). No checkpoint held a
`data.event`.
