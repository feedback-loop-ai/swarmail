# Driver session-file proof, 2026-12-05 (#426)

The operator approved these sessions on 2026-12-05. They close the two gaps
the 2026-12-04 proof left (`../driver-proof-2026-12-04/README.md`). The
method, fixture, prompt, models and shape-only rules are the same. Both ran
through `brokkr driver <family>` 0.17.0, by hand, not through the eval
wrapper.

## Claude on the pinned 2.1.329

`claude-2.1.329.session.ndjson`. The driver was pointed at the pinned binary
with `BROKKR_CLAUDE_BIN`. Every record's `version` is `2.1.329`. The session
finished (`claude-code-session-finished`, exit code 0). The locator was
`claude-session`, a UUID, home the Claude projects directory, and the file was
`<home>/<cwd slug>/<locator>.jsonl`. The message and tool blocks have the
shape 2.1.336 showed on 2026-12-04: `text`, `thinking`, `tool_use` (`id`,
`name`, `input`, `caller`), `tool_result` (`tool_use_id`, `content`,
`is_error` only when true). The record types around them differ slightly
from 2.1.336 (no `derived-from` or `data-flow-records` record here). There is
no terminal `result` record; the last record is `cost-state`.

## dsh with an observed exit

`dsh-0.2.2-rc.1.driver-session.v4.ndjson`. The 2026-12-04 session hung
because its result path lay outside its working directory; this one was
given a result path inside it. The driver sent
`deepseek-harness-session-finished` with exit code 0 and a `succeeded`
result. The locator was `dsh-session`, `sessions/brokkr/seat-<token>`, and
the file was `<home>/<locator>/<cwd slug>/session-<id>/session.v4.jsonl`. The
file ends with `turn/end`. It holds the three Swarmail calls and one `write`
call, each with its `tool/result`.

## brokkr 0.17.0 release identity

Release asset `brokkr-linux-x86_64.tar.gz` of v0.17.0:

- archive sha256 (its `SHA256SUMS` line): `77dc57a5f436b3001be82dc6f9401e824fd866f0677735e3df663b20c971ce0e`
- extracted `brokkr` executable sha256: `e54ca62ade259152eeed91e0776ed1e65427fe6a21a977733b0724f62e18a8d6`
- `--version` banner: `brokkr 0.17.0`

## Not proved: placement under the eval wrapper

A paid wrapper launch runs only under the baseline coordinator's grant, so a
single wrapper trial refuses (`agent_unstarted`, before any credential is
read; one attempt was made and spent nothing). The smallest baseline product
is 30 paid trials. That was not approved, so no session ran through the
wrapper, and whether each family's session file lands inside the trial's
private HOME under the wrapper is still unproved by a live session.
