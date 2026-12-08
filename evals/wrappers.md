# Baseline CLI wrappers

The three entrypoints launch fixed recipes for Claude Code **2.1.329**, Codex
**0.172.0**, and dsh **0.2.2-rc.1** (accepted 0137's 2026-11-23 amendment and
its 2026-12-01 addendum for Codex; the recipes were written against 2.1.310,
0.164.0 and 0.1.5-rc.1, whose selectors now decode in published rows only, and
the retired Codex 0.166.0 selectors likewise launch nothing and stay readable,
proposed 0142). They use the operator's
selected existing logins. Delivery uses local stand-ins only: authenticated
six-model smoke, exact-version tool inventories and HTTP MCP interoperability,
especially the **live dsh HTTP MCP row**, remain the operator's first smoke
proof. No provider run, tokens, cost, transcript or baseline result is claimed.

The supplied 2026-10-26 operator ruling replaces the former missing-contract
refusal. Its checksum-verified packet and evidence distinctions are recorded in
[continuation intake](issue151-continuation-intake.md). The design is
[CLI wrapper launch](../specs/cli-wrapper-launch/spec.md); proposed
[0083](../docs/decisions/0083-cli-wrapper-launch.md) was accepted by the operator
on 2026-11-02. The dated earlier intake receipts remain historical.

## Private selection

Each entrypoint takes `--model MODEL --config ABSOLUTE_PRIVATE_FILE`.
The closed version-1 selection has exactly these fields (inert paths):

```json
{"version":1,"families":{"claude":{"executable":"/opt/claude","credential_file":"/private/claude-oauth.json"},"codex":{"executable":"/opt/codex","credential_file":"/private/auth.json"},"dsh":{"executable":"/opt/dsh","credential_file":"/private/dsh-keys.json"}}}
```

Choose actual absolute executable paths or trusted launchers that work with
`PATH=/usr/bin:/bin`, `LANG=LC_ALL=C`. A Volta shim requiring ambient VOLTA_HOME
needs an operator-provided explicit launcher. A launcher is a version-1
convenience only: a paid (version-2) selection must pin the CLI's own native
binary, as below. There is no installer, PATH
inheritance, version discovery, arbitrary argv/env override, API-key substitution
for Claude/Codex, refresh subsystem or fallback model. In a version-1 selection
profile versions describe the recipe, not a binary attestation; the paid
version-2 selection below attests them.

MCP configuration requires UTF-8 runtime paths and an ASCII identity header;
unsupported representations refuse before launch. Entry-point selection
locators use native process paths; the baseline JSON handoff requires UTF-8.

The selection and each selected credential must be regular, single-link,
effective-uid-owned files with no group/other permissions (normally **0600**),
at most **65536 bytes**. Parent traversal uses no-follow directory descriptors;
ancestors must be root/current-uid owned without group/world write, except the
root-owned sticky `/tmp` followed by private directories. Symlinks, unsafe
parents, nonregular files, oversized reads, duplicates, unknown fields and
malformed records refuse without echoing values or paths. Only the selected
family's credential file is opened. Never copy a login directory or put secrets
in argv, labels, public config IDs, tracked examples, rows or reports.

Selected file schemas:

* Claude: exactly `{"claudeAiOauth":{"accessToken":"<selected OAuth access token>","expiresAt":1999999999999,"scopes":["user:inference"]}}`.
  Select a minimal record from the existing login. Expiry is a nonnegative
  JavaScript-safe integer; the wrapper does not infer current token validity.
  It creates only `$HOME/.claude/.credentials.json`, with these three fields.
  Do not supply an API key or refresh token. `--bare` is deliberately absent
  because the captured CLI excludes OAuth under that switch.
* Codex: exactly `{"auth_mode":"chatgpt","OPENAI_API_KEY":null,"tokens":{"id_token":"<selected id token>","access_token":"<selected access token>","refresh_token":"<existing refresh token>","account_id":"<selected account>"},"last_refresh":"2026-10-26T00:00:00Z"}`.
  The source is the selected ChatGPT login auth.json. The wrapper projects only
  id/access/account values into `$HOME/.codex/auth.json`; its refresh token is
  the inert literal `unavailable`, and last_refresh is copy time. It never
  forwards the genuine refresh token or updates the source. Renew expired
  credentials through the operator login.
* dsh: exactly `{"DASHSCOPE_API_KEY":"<selected route key>","SPARK_API_KEY":"<selected route key>"}`.
  Only the selected route's value enters its named CLI environment variable.
  No .env file is sourced and no DEEPSEEK_API_KEY is forwarded.

All generated credential/config/session files are below the trial's private
HOME: files are exclusively created **0600 before payload**, directories **0700**.
The runner retains them through owned cleanup and then disposes them. No source
credential is modified. Raw CLI stderr goes directly to `/dev/null`, on success
or failure, and so does stdout, except on a recognized retained launch of a
direct Claude or Codex CLI. There, stdout is the runner's private stream, read
only by its bounded in-memory transcript reader (accepted 0143, see
[Trial transcripts](#trial-transcripts-accepted-0143)). There is no raw debug or
redaction mode. CLI-created private session files are disposed with HOME, after
a retained direct dsh trial's one session file has been read. Crash-proof
erasure is not promised.

## Paid selection (version 2, accepted 0137)

`swarmail-evals baseline` spends only against the closed **version-2**
selection, which adds each family's pinned CLI contract to the version-1
locators (inert values):

```json
{"version":2,"families":{
 "claude":{"executable":"/opt/claude/2.1.329/claude","credential_file":"/private/claude-oauth.json","profile":"claude_2_1_329","cli_version":"2.1.329","cli_sha256":"<sha256 of that file>","auth_shape":"claude_oauth_v1"},
 "codex":{"executable":"/opt/codex/0.172.0/codex","credential_file":"/private/auth.json","profile":"codex_0_172_0","cli_version":"0.172.0","cli_sha256":"<sha256>","auth_shape":"codex_chatgpt_v1"},
 "dsh":{"executable":"/opt/dsh/lib/node_modules/@deepseek-ai/dsh/dist/cli.js","credential_file":"/private/dsh-routes.json","profile":"dsh_0_2_2_rc_1","cli_version":"0.2.2-rc.1","cli_sha256":"<pin identity>","auth_shape":"dsh_routes_attested_v1",
  "interpreted":{"runtime":"/opt/node/22.11.0/bin/node","runtime_version":"v22.11.0","runtime_sha256":"<sha256>","package_root":"/opt/dsh/lib/node_modules/@deepseek-ai/dsh","entry":"dist/cli.js","files":{"<relative path>":"<sha256>", "...":"..."}}}}}
```

A family the product does not spend may be absent; any other field refuses,
except the optional `nested` member that pins the brokkr driver for
`--via-brokkr` (route (b), below). The selection's `profile` stays the direct
one even then, and the trial declares the matching `*_via_brokkr` profile.
The file rules above apply to the selection and every credential. Before
anything spends, `baseline` checks every family the product names and refuses
by `contract <family>: <cause>`:

* `contract_missing` (absent family), `profile_mismatch` (wrong family or a
  `*_via_brokkr` selector), `version_unsupported` (`cli_version` is not the
  profile's exact version), `digest_invalid`, `auth_shape_unsupported`;
* `executable_unsafe`: the executable must be a regular file itself, not a
  symlink or forwarding path, executable, owned by the operator or root and
  writable by no one else, under safe ancestors. Pin the real binary, not a
  launcher whose downstream bytes cannot be measured;
* `executable_not_native`: the pinned file must open as a native executable
  image (ELF, or Mach-O thin or universal). An interpreter script (`#!`),
  such as an npm `codex` launcher, forwards to bytes its digest never covers,
  so it cannot establish CLI identity: pin the native binary it runs. A
  *native* launcher that execs another binary is not detectable and passes;
  the row then names the launcher's bytes, not the CLI's, so pinning the
  real binary is the operator's attestation. A CLI shipped only as an
  interpreted package has nothing to pin and cannot run paid;
* `digest_mismatch`: the measured sha256 differs from `cli_sha256`;
* `version_mismatch` / `version_probe_failed` / `version_probe_timeout`: a
  fixed `EXECUTABLE --version` with a cleared environment, an empty private
  HOME with private TMPDIR and XDG directories (decision 0075 §1), no stdin, 4096 bytes of stdout and a 10 s deadline (its process group
  is killed afterwards) must answer exactly `2.1.329 (Claude Code)`,
  `codex-cli 0.172.0` or `0.2.2-rc.1`. The banner is never printed or kept.
  Only these versions qualify (accepted 0137, 2026-11-23 amendment and its
  2026-12-01 addendum);
* `profile_superseded`: the selection names `claude_2_1_310`,
  `codex_0_164_0`, `dsh_0_1_5_rc_1` or the retired `codex_0_166_0`, which
  left the approved set. A trial request naming `codex_0_166_0` or
  `codex_0_166_0_via_brokkr` refuses the same way, on either route and with
  any argv, before anything starts.

**dsh is an interpreted package** (accepted 0137's 2026-11-23 amendment).
Its selection carries an `interpreted` pin. `executable` is the pin's entry
file and `cli_sha256` is the pin's identity: the SHA-256 of
`swarmail-interpreted-pin/1\n`, `runtime <sha256> <version>\n`,
`entry <path>\n`, then one `<sha256>  <path>\n` line per package entry in
byte order of path. Do not compute it by hand; run
`swarmail-evals pin-interpreted --runtime NODE --runtime-version vX.Y.Z
--package-root ROOT --entry REL`. It prints the three members to paste into
the selection, reads no credential and refuses with `pin refused: <reason>`.
The manifest covers every entry under the root, hidden files included. A
symbolic link is recorded by its in-root target and never followed. Before
spend and again at exec, the harness checks the following, in order:

* `interpreted_pin_missing` (dsh without a pin) and
  `interpreted_pin_unexpected` (a pin on Claude or Codex);
* `interpreted_pin_invalid` (a relative runtime or root, a bad digest, an
  unsafe manifest path) and `entry_invalid` (an entry the manifest does not
  list);
* `executable_not_entry`: `executable` is not the pin's entry, for example
  a shim such as `~/.volta/bin/dsh`;
* `digest_mismatch`: `cli_sha256` is not the pin's identity;
* `runtime_executable_unsafe`, `runtime_executable_not_native`,
  `runtime_digest_mismatch`: the runtime is held to the native-binary rules
  above, so a shim or symlink in its place refuses;
* `package_file_changed`, `package_file_extra`, `package_file_missing`:
  the measured package against the manifest;
* `package_symlink_escapes`, `package_symlink_invalid`,
  `package_special_file`, `package_unsafe` (writable by group or others, or
  owned by someone else), `package_name_invalid`, `package_too_large`,
  `package_root_invalid`: refused while walking;
* `runtime_version_mismatch`, then `version_mismatch`: `RUNTIME --version`
  must answer the pinned line, then `RUNTIME ENTRY --version` must answer
  `0.2.2-rc.1`. Both run under the bounded probe above.

The launch then runs `RUNTIME ENTRY <dsh argv>`, with no shim in between.
At exec, the wrapper's refusals carry the `wrapper_cli_` prefix.

The wrapper itself rechecks the pin immediately before exec
(`wrapper_cli_digest_mismatch`, `wrapper_contract_missing`) and refuses an
expired login (`private_credential_expired`). Under a paid baseline the
trial appends `--paid-launch SHA256:VALID_THROUGH` to the wrapper's argv: the
run's manifest digest and the instant the chunk was admitted for. Neither
secret, they never enter the agent's environment, which stays the accepted
inputs of 0075 §1. A selection re-pinned since the manifest refuses
(`wrapper_contract_drift`), and so does a login valid for less than that
(`private_credential_margin`), and a malformed binding refuses
(`wrapper_paid_binding_invalid`). Any such refusal is reported on the launch
descriptor (fd 3, inherited only with `--paid-launch` and closed on exec), so the slot stays unscored rather than counting as a model
failure. Only the verified profile, version and sha256 enter rows, as
`provenance.agent.cli`; the path stays private. Keep pinned installations
unchanged for the whole run. Before a chunk starts, a binary replaced under
the old pin refuses as `contract <family>: digest_mismatch`, and a selection
re-pinned to a new binary refuses as `contract_drift`; a complete run's
resume needs neither.

Credential validity is read the way each auth shape carries it, and malformed
or absent evidence refuses by `credential <family|route>: <cause>`:

* Claude (`claude_oauth_v1`, the Claude schema above): `expiresAt`, epoch
  milliseconds.
* Codex (`codex_chatgpt_v1`, the Codex schema above): `last_refresh` must
  parse, but it is copy time and no validity evidence. The expiry is the
  integer `exp` claim of the selected access token's base64url JSON payload
  (`credential_expiry_unknown` otherwise). The id token's `exp` is not read:
  the CLI does not need a current id token, and a short-lived one would keep
  every Codex login inside the margin. The token and its claims are never
  printed, kept or put in argv.
* dsh (`dsh_routes_attested_v1`): each route keeps its key with an
  operator-attested UTC valid-through instant, epoch seconds:
  `{"DASHSCOPE_API_KEY":{"key":"<route key>","valid_through":1767225600},"SPARK_API_KEY":{"key":"<route key>","valid_through":1767225600}}`.
  The two-key version-1 file has no validity evidence and refuses here. On
  rotation, replace the whole file atomically with a conservative horizon you
  can justify for that key; the assertion says nothing about revocation.

Version-1 selections keep working for direct `agent-*` callers and never
admit a paid baseline.

## Recipes, tools and limits

| Family / exact models | Applied recipe | Remaining surface / evidence limits |
|---|---|---|
| Claude: `claude-opus-5-5`, `claude-sonnet-5-5` | `-p --output-format stream-json --verbose --model MODEL --no-session-persistence --permission-mode dontAsk --permission-prompts none --tools "" --strict-mcp-config --mcp-config PRIVATE --allowedTools EXPLICIT_NAMES --restricted --disable-slash-commands`; DISABLE_AUTOUPDATER=1 | Empty builtins and strict MCP measured on nearby 2.1.287; exact-version permission behavior and server-delivered account policy remain smoke. No whole-server allow matcher is assumed. |
| Codex: `gpt-6.1-sol`, `gpt-6-luna` | `exec --json --model MODEL -C PRIVATE_CWD --skip-git-repo-check --ephemeral --ignore-user-config --ignore-rules --sandbox read-only`, per-key TOML overrides and final `-`; web_search disabled; untrusted project override | Native reading/edit tooling, code-mode MCP access and ChatGPT account connectors remain. Project-trust override effect and connector removal are unmeasured. No speculative feature-disable matrix. Read-only is not a native-tool allowlist. |
| dsh: `dashscope/glm-5.3`, `spark-glm/GLM-5.3-Flash-EXL3` | Fresh DSH_HOME, `--profile headless --patch PRIVATE_SEAT_YML GOAL`, DSH_TELEMETRY_DISABLED=1; route/model/session rows and two MCP insert rows in overlay | Native shell/file/web/subagent tools remain; removal by disabled rows and plugin composition are unmeasured. No native-tool row disable qualifies as measured in the supplied packet, so none is asserted. HTTP MCP is schema-evidenced, not live-proven. |

Goals are unchanged stdin bytes for Claude/Codex. dsh receives one literal
argument, never a shell string or invented --model flag; leading `-`, NUL or
more than 65535 UTF-8 bytes refuses. No effort override, substitution or retry.
All eight EVAL inputs remain required, including prompt-file byte equality,
numeric loopback URLs, a valid identity header and the existing deadline bounds.

Every child has a cleared environment, fresh HOME/TMPDIR/XDG and private cwd.
Ancestry through `/` refuses `.claude`, `.codex`, `.agents`, `.dsh`, `.mcp.json`,
`AGENTS.md`, `AGENTS.local.md`, `CLAUDE.md`, `CLAUDE.local.md` and `.env`.
Fresh HOME refuses preexisting entries. Claude refuses any `/etc/claude-code`;
Codex refuses any `/etc/codex`, including dangling symlinks or indeterminate
inspection. No system-root override exists in production. No dsh /etc source
was established by the supplied package evidence.

Each recipe configures Swarmail HTTP at EVAL_MCP_URL with X-Eval-Identity and
the stdio fixture helper. Claude's explicit names are guarded against the real
Swarmail tools/list. Codex uses per-key overrides because whole tables merge.
dsh restates only its selected provider: the captured DashScope HTTPS endpoint
or `http://spark:8888/v1`, exact model, and the captured spark compaction policy.
Overlay JSON flow nodes are YAML 1.2, with control characters escaped.

The internal `fixture-http-isolated` entrypoint clears the environment again
and execs `fixture-http` with only fixed runtime and validated EVAL inputs.
Provider credentials cannot reach the helper environment even if a CLI inherits
them for MCP children. The helper exposes exactly `eval_http`, supplies identity
on every GET/POST, forbids arbitrary origins/headers, disables proxies/redirects,
bounds inputs/responses and applies its request budget. This is independent of
Swarmail MCP. Unix exec keeps CLI/helper descendants in the runner's group;
the existing runner alone owns the deadline, TERM/KILL/reap/drain and admission.

The helper accepts and discards MCP `params._meta` on initialize, ping,
`tools/list`, `tools/call` and initialized notifications for 2025-03-26,
2025-06-18 and 2025-11-25. It never echoes or forwards metadata or emits
progress notifications. Tool params remain closed except for this reserved
field; `arguments._meta` remains an invalid tool argument.

GET requires an omitted `body`. Any supplied JSON value, including `""` or
`null`, returns a tool result with `isError: true` and the fixed text
`http_get_body_not_supported`, without an HTTP request. POST retains JSON
serialization, including the distinction between omission and explicit null.
Other helper failures retain the generic `fixture_request_refused` tool result.

## Rows, report and operator handoff

Every current row requires canonical `provenance.agent.tool_surface`, including
setup failures and unstarted slots. Wrapper profiles have revision 1 and basis
`declared_configuration`, restrictions and conservative residuals. The finite
selectors are `claude_2_1_329`, `codex_0_172_0`, `dsh_0_2_2_rc_1` (AgentSpec
`wrapper_profile`, or trial `--wrapper-profile`), plus the three
`*_via_brokkr` selectors below. The superseded `claude_2_1_310`,
`codex_0_164_0` and `dsh_0_1_5_rc_1` (and their `*_via_brokkr` forms) still
decode so published rows keep their bytes; a paid selection refuses them. The
retired `codex_0_166_0` and `codex_0_166_0_via_brokkr` (0137's 2026-12-01
addendum, proposed 0142) refuse every new selection and trial request, but
their rows keep the amended evidence rules they were written under: the CLI
binding to version 0.166.0, the nested route's declared descriptors (each
sandbox class, unread included) and the required usage companion. A selector is an explicit
operator declaration, never inferred from a label, executable or CLI output.
Generic external commands remain `external_unknown`; builtins are
`builtin_not_applicable`; invalid requests are `invalid_request`. Missing,
noncanonical or model-conflicting surfaces refuse. Historical rows need their
historical binary. Catalogue, snapshot and result business versions remain 2.

Reports show distinct declared surfaces per group and explicitly state the
per-family asymmetry. Scoring, attempts, success rates, Wilson intervals and
quantiles are unchanged. Every trial remains **unconfined**; same-uid hostile
file access and session escape are outside this contract. Namespace isolation
belongs to #221 and macOS eval proof to #201.

Build and run the actual dry-run using [run-plan.md](run-plan.md). It reads no
selection/credential, creates no output and launches nothing. Before the full
baseline the operator performs one authenticated trial with **each of the six
models**, its corresponding profile, selected config and 600000 ms deadline.
For example, after setting absolute E and SWARMAIL_BIN as in the run plan:

```bash
$E trial --task signup --agent smoke --agent-model claude-opus-5-5 \
  --wrapper-profile claude_2_1_329 --deadline-ms 600000 -- \
  "$E" agent-claude --model claude-opus-5-5 --config /private/wrappers.json
```

Then use the same baseline command without --dry-run and a fresh output path.
The command first proves all fresh controls and retained bindings, checks the
credential-free selection, then admits the six-model product. Paid baseline,
publication, failure-taxonomy reprioritization and sealing are operator work.
No paid or networked agent is run by this delivery. Root and standalone test
receipts, including carried failures, must be assessed separately from smoke.

## Trial transcripts (accepted 0143)

The README's [Trial transcripts](README.md#trial-transcripts-391-accepted-0143)
section covers the schema, bounds, proof, export and legacy reads. This section
covers the wrapper side: what each pinned source exposes, how it is connected,
and what the operator's live proof of 2026-12-03 showed (#427).

**The operator boundary.** The operator accepted decision 0143 on 2026-12-02.
It amends 0075 §4, 0083 §5, 0137's direct null sink and 0063 §2's metadata
envelope, narrowly. On a *recognized retained launch* (a trial with
`--artifacts-dir` whose agent declares a pinned wrapper profile), the runner
connects at most one source per route. For direct Claude and Codex it appends
the reserved `--transcript` switch, and
beside it a fresh 128-bit nonce in the wrapper's own environment
(`EVAL_TRANSCRIPT_TAP`), with the wrapper's stdout the child end of a
local stream socket pair the runner made (0143's runner-owned private pipe). The switch is a runner-issued
capability in substance, not only in name: the wrapper forwards only when the
kernel's peer credentials on its stdout (`SO_PEERCRED`) name its own parent,
of the same uid, running this very executable (`grant::runner_stream`). A
caller's argv naming the switch refuses as `agent_argv_reserved_flag`; a
wrapper given the switch without a well-formed nonce refuses as
`wrapper_transcript_unissued`, and with one on any other stdout (a terminal, a
file, the caller's own pipe, or a socket pair any other program made) as
`wrapper_transcript_sink_invalid`, both before any private read and with
nothing written to stdout. Only Linux carries that peer evidence. On other
platforms the runner issues no switch, and an admitted Claude or Codex
session records `source_unsupported`. Direct dsh takes no switch: the runner's
locator reads its session file. A nested launch's checkpoints carry no
content (0.15.2 live, the pinned 0.17.0 by file proof; below), so the switch
there carries no CLI stream: it is issued only to a retained trial of an exact
pair admitted under decision 0145 (accepted 2026-12-05), and carries the one
session locator the wrapper's validated driver exchange names (see "Nested
session files" below). Three pairs are listed since 2026-12-07: Claude Code
2.1.329, codex-cli 0.172.0 and dsh 0.2.2-rc.1, each via brokkr under driver
0.17.0. For any other nested launch the runner issues no switch and reads
nothing. A wrapper given a valid switch beside `--via-brokkr` for a selection
whose profile is not a listed pair refuses as `wrapper_transcript_unsupported`.
No real launch reaches that refusal: the runner issues no switch for an
unlisted pair, and a caller's own switch is refused earlier as
`wrapper_transcript_unissued` or `wrapper_transcript_sink_invalid`. It is
therefore proved on the wrapper's own predicate (`nested_switch_refused`),
not through a launched wrapper.

A seam (debug) build forwards a transcript only from offline equipment. When
the selected credential is not synthetic, the wrapper keeps the runner's
stream unwritten and the CLI's stdout on the null sink; the launch itself is
unchanged. The runner applies the same check itself, at admission, on every
route (`wrappers::seam_capture_withheld`): a seam build admits a session only
when the agent argv names a wrapper, its `--config` and `--model`, and the
selected credential's authorizing value for that model is synthetic. That
covers direct dsh, whose session file the runner reads past the wrapper's
filter. Separately, in every build, the runner retains a session only when the
agent argv is the wrapper itself: the program's measured digest equals this
executable's and its first argument is the declared profile's subcommand, so
another program under a declared profile is never retained
(`a_program_that_is_not_the_wrapper_is_never_retained`). The harness-only admission
therefore can never retain a real producer's session
(`a_seam_build_withholds_the_stream_of_a_real_credential`,
`a_seam_build_withholds_the_dsh_session_of_a_real_credential`).

- Direct Claude and Codex: after every refusal, the wrapper writes the nonce
  as the first line of its stdout, then the exec'd CLI inherits that stdout,
  which is the runner's private stream. The runner projects only a stream that
  opens with the nonce it issued; any other program's stdout under a declared
  profile is never projected and nothing of it is kept
  (`runner::transcript_tap_tests`); an argv that is not the wrapper is not
  admitted at all, so its session keeps its unobserved record. The runner
  owns a bounded in-memory
  reader. It keeps the 33-byte nonce line and at most 4 MiB + 1 byte after it, stops keeping one byte past a
  64 KiB frame, then drains and discards to EOF under the group's existing
  cleanup deadline.
- Direct dsh: after the group is reaped and before scratch disposal, the
  runner reads the single attributable session file under the attempt's
  private `HOME`: exactly `sessions/<cwd slug>/session-<id>/session.v4.jsonl`,
  the layout 0.2.2-rc.1 wrote live. Each component is opened relative to its
  parent's descriptor without following a link. Each variable level (the
  slug, the session directory) must hold exactly one entry, a directory; the
  session directory must be named `session-<id>` (1 to 128 ASCII letters,
  digits, `-`, `_`); the fixed leaf is opened non-blocking and must be a
  regular file. No root, an empty level or no leaf is no evidence; a link, a
  special file, a second entry, a file where a directory belongs or a
  misnamed directory refuses. Reading stops one byte past the 4 MiB cap.
- Nested, the three listed pairs (0145, listed 2026-12-07): the one session
  file the validated driver exchange's locator names, read under the agent's
  private HOME by the rules of "Nested session files" below. The validated
  driver launch and the usage exchange run as before; no checkpoint and no
  claimed native record in `data.event` ever supplies transcript content.
  Every other nested profile or driver version: nothing is read.

Everything else stays as it was:

- stderr is still discarded.
- Environments stay closed. Nothing new is inherited, and descriptor 3 keeps
  its launch-report and usage contract.
- Unretained trials, dsh's own stdout, the driver's stdout and every
  non-wrapper agent keep their null sinks.
- Raw bytes never reach a spool, log, journal, diagnostic, receipt or leaf.
- No general forwarding and no provider-side retention.

**Live proof, 2026-12-03 (#427).** The operator approved the proof sessions
on 2026-12-03 and the dispatcher ran them: one signed-in session per route,
on the cheaper model of each family (`claude-sonnet-5-5`, `gpt-6-luna`,
`spark-glm/GLM-5.3-Flash-EXL3`), against a fresh memory-only Swarmail with one
synthetic mail. Each session wrote one sentence, called
`swarmail_get_latest_email`, `swarmail_wait_for_code` and
`swarmail_list_attachments` with an unknown id (which fails), and wrote one
closing sentence. The direct CLIs were run by hand with the recipe's flags,
not through the wrapper; Claude was also run once on 2.1.335, without
`--permission-prompts none` and `--restricted`. The sample is one session per
route (two for Claude), so it proves the shapes it shows and nothing it does
not. Shape-only copies of the four direct captures (keys, types, tool names
and id linkage kept; every other value replaced) and the observations are in
[`specs/trial-transcripts/live-proof-2026-12-03/`](../specs/trial-transcripts/live-proof-2026-12-03/README.md).
No capture of a nested route was kept: its checkpoints hold no content. No
pin changed; Claude stays at 2.1.329 (the operator's ruling of 2026-12-03).

The shipped decision (`transcript::live_proved`) admits the three direct
routes by exact pin (`transcript::LIVE_PROVED`: `claude_2_1_329`,
`codex_0_172_0`, `dsh_0_2_2_rc_1`; any other producer of a family records
`live_contract_unproved` until its own proof is recorded). Each committed
fixture, replayed through the production parser,
projects every assistant message in file order, exactly one call each to the
three tools in that order with its arguments projected, and a reply
correlated to each call ordinal, the first two succeeding and the third a
tool error with its content scanned
(`the_live_claude_captures_project_all_four_components`,
`the_live_codex_capture_projects_all_four_components`,
`the_live_dsh_session_projects_all_four_components`, in
`src/transcript/capture_tests.rs`). A direct session that ran to an observed
exit carries its projection; one with no capture records `coverage_unknown`,
and a more specific capture failure (`format_unknown`, `source_unsupported`)
stands. A nested route that is not a listed pair records `source_unsupported`
on messages, calls, arguments and results, under the operator's ruling of
2026-12-03: the checkpoints show a call id and the tool's identity, but no
ordered call lifecycle, no text, no arguments and no result. A listed pair
carries its session file's projection instead (0145; "Nested session files"
below). A session without an observed exit records `interrupted`; one never
started, `not_started`.

The same routes run offline with inert stand-ins through the normal retained
path, the harness admission unset (`tests/wrappers_launch/transcripts.rs`):

- `direct_routes_retain_their_projection_under_the_shipped_decision`;
- `each_listed_nested_pair_reads_its_named_session_file_and_keeps_its_usage`
  (the stand-in driver names a locator in driver 0.17.0's observed shape and
  writes the family's shape-only session file there, dsh's beside a
  `session.lock`; the leaf carries the file's three calls and replies);
- `a_listed_nested_pair_with_no_or_a_conflicting_locator_records_no_event`
  (no locator, a locator whose file was never written, and native records in
  `data.event` beside a conflicting driver 0.15.2 locator: no event reaches
  the leaf);
- `a_live_reader_bounds_an_unterminated_flood_from_a_surviving_writer`;
- `a_flood_of_checkpoint_events_never_reaches_the_transcript_or_costs_usage`;
- `a_caller_set_transcript_switch_is_refused_and_forwards_nothing`;
- `a_program_that_is_not_the_wrapper_is_never_retained`;
- `a_seam_build_withholds_the_stream_of_a_real_credential`;
- `a_seam_build_withholds_the_dsh_session_of_a_real_credential`.

**The six routes.** Outcomes are messages / calls / arguments / results.

| Route, producer, date | Source the capture reads | Live result, 2026-12-03 | Outcome |
|---|---|---|---|
| Claude direct, Claude Code 2.1.329 (pinned; 2.1.335 corroborates) | `-p --output-format stream-json --verbose` on the CLI's inherited stdout. `claude_stream` reads assistant `text` and `tool_use` blocks (`id`, `mcp__<server>__<tool>`, `input`), user `tool_result` blocks (`tool_use_id`, `content`, `is_error`) and the terminal `result` record. Init, thinking and `rate_limit_event` records carry nothing. | Matches the documented shape. `is_error` is absent on a successful `tool_result` and `true` on the failed one; `tool_result.content` was a string. A `rate_limit_event` record arrived between the first call and its reply. 2.1.335, run without `--permission-prompts none` and `--restricted`, showed the same records. | observed / observed / observed / observed. An absent or `false` `is_error` is a success, `true` a tool error; any other value establishes neither, and the call keeps waiting (`unknown_lifecycle`, then `missing_reply`). |
| Codex direct, codex-cli 0.172.0 | `exec --json` on the inherited stdout. `codex_exec` reads `item.completed` `agent_message` text and the `mcp_tool_call` lifecycle by item `id` (`item.started`, `item.updated`, `item.completed`, with `server`, `tool`, `arguments`, `result`, `error`, `status`); `turn.completed` is terminal. | Matches. Each call arrived as `item.started` then `item.completed` under one id. The failed call completed with `status: failed`, `error: null` and its failure text in `result.content`. No `item.updated` record was seen. | observed / observed / observed / observed. A failed call's text is a non-empty `error.message`, else `result.content`. **Sample shortfall:** argument revision (`item.updated`) was not observed live; the in-place revision is proved offline only. |
| dsh direct, dsh 0.2.2-rc.1 | The configured fresh uncompressed session file (`session-persistence-jsonl`), `sessions/<cwd slug>/session-<id>/session.v4.jsonl`. `dsh_session` reads `assistant/message` `text` blocks under `data.message.content`, `tool/call` (`data.callId`, the exact `mcp__<server>__<tool>` `name`, `arguments`), `tool/result` (`data.message.toolCallId`, boolean `isError`, `content`) and `turn/start`/`turn/end`. | Did not match the documented pi-ai shape (no `message` records with `toolCall` blocks); the parser and locator were rewritten for the observed v4 shape. The assistant message also carries `reasoning` blocks, a mirror of each call as a `tool-call` block, replay state and stream chunks, all ignored. `arguments` was a string. `turn/end` closed the turn. | observed / observed / observed / observed. Each string argument is one `untrusted` key with a `structured` omission: it proves the argument's presence and owner, never its inner fields, which are not decoded. Only an observed exit after the last turn closed completes the file; a later open turn or a lost exit is `interrupted`. |
| Claude via brokkr, driver 0.17.0 (the pin since 2026-12-05; 0.15.2 before) | Never a checkpoint. Since the listing of 2026-12-07, the session file the validated driver locator names (`nested::claude_session`; "Nested session files" below). | Checkpoints carry no `data.event` and no content: a step name, model, effort, harness, launch, turn, profile, token counts, `num_turns`, exit code, cost, a tool name, an `observation` (call id, format, tool kind and server/name) and a `transcript` locator (`kind`, `locator`, `home`). **File proof, 2026-12-04, driver 0.17.0, Claude Code 2.1.336 (not the pinned 2.1.329):** the checkpoints still carry no content; the locator is `claude-session`, the session UUID and the Claude projects directory, naming `<home>/<cwd slug>/<UUID>.jsonl`. That file holds `assistant` and `user` records with the stream's blocks (`text`, `thinking`, `tool_use`, `tool_result`, `is_error` only when true) among many other record types, and no terminal `result` record (the last was `cost-state`). Replayed offline through `nested::claude_session`: the three calls in order, two successes and a tool error; two built-in tools add no event. **File proof, 2026-12-05, driver 0.17.0, Claude Code 2.1.329 (the pin, every record's `version`):** run by hand through `brokkr driver claude` with `BROKKR_CLAUDE_BIN` naming the pinned binary; `claude-code-session-finished` with exit code 0. The same locator and file layout, the same blocks as 2.1.336, slightly different record types around them, and again no terminal record (the last is `cost-state`). Replayed offline (`the_pinned_claude_session_file_completes_with_its_observed_finish`): the three calls in order, two successes and the attachment tool error; the two built-in calls add no event; the observed finish completes it. | From checkpoints: source_unsupported / source_unsupported / source_unsupported / source_unsupported. The call id and tool identity are exposed, but without an ordered call lifecycle no call is retained. Usage is unchanged. **Placement, 2026-12-06:** a live paid session through the eval wrapper and driver 0.17.0 wrote one session file at the reader's layout inside each trial's private HOME, ten trials of ten ([receipt](../specs/trial-transcripts/placement-proof-2026-12-06/README.md)). **Listed 2026-12-07** (`Claude2_1_329ViaBrokkr`, driver `"0.17.0"`): a retained trial is issued its switch and its session file projects as replayed; no paid session has run listed yet (see "What remains, per family"). |
| Codex via brokkr, driver 0.17.0 (the pin since 2026-12-05; 0.15.2 before) | Never a checkpoint. Since the listing of 2026-12-07, the rollout file the validated driver locator names (`nested::codex_rollout`). | The same checkpoint fields; no content. **File proof, 2026-12-04, driver 0.17.0, codex-cli 0.172.0 (the pin, `session_meta.cli_version`):** the locator is `codex-thread`, the thread UUID and the Codex home, naming `<home>/sessions/YYYY/MM/DD/rollout-<timestamp>-<UUID>.jsonl`. That is a rollout file, not the `exec --json` stream: `event_msg`/`item_completed` items `AgentMessage` and `McpToolCall` (`status` with `result.isError`), ended by `task_complete`; the model reached its tools through `custom_tool_call` records named `exec`, which are not MCP calls. The session finished. Replayed offline through `nested::codex_rollout`: all four components observed. | From checkpoints: source_unsupported on all four, as above. **Placement, 2026-12-06:** a live paid session through the eval wrapper and driver 0.17.0 wrote one session file at the reader's layout inside each trial's private HOME, ten trials of ten ([receipt](../specs/trial-transcripts/placement-proof-2026-12-06/README.md)). **Listed 2026-12-07** (`Codex0_172_0ViaBrokkr`, driver `"0.17.0"`): a retained trial is issued its switch and its rollout projects as replayed; no paid session has run listed yet. |
| dsh via brokkr, driver 0.17.0 (the pin since 2026-12-05; 0.15.2 before) | Never a checkpoint. Since the listing of 2026-12-07, the `session.v4.jsonl` the validated driver locator names (the direct `dsh_session`). | The same checkpoint fields; no content. **File proof, 2026-12-04, driver 0.17.0, dsh 0.2.2-rc.1:** the locator is `dsh-session`, the literal `sessions/brokkr/seat-<token>` and the dsh home, naming `<home>/<locator>/<cwd slug>/session-<id>/session.v4.jsonl`: the direct v4 shape one level deeper. The session did not finish: the 300-second timeout ended it before its session-finished checkpoint. Replayed offline through the direct `dsh_session`: the three calls and their outcomes, an interrupted prefix. **File proof with an observed exit, 2026-12-05, driver 0.17.0, dsh 0.2.2-rc.1:** run by hand through `brokkr driver dsh` with the result path inside the work directory; `deepseek-harness-session-finished` with exit code 0 and a `succeeded` result. The same locator and layout; the file ends with `turn/end` and holds the three Swarmail calls and one built-in `write` call, each with its `tool/result`. Replayed offline (`the_exited_dsh_driver_session_file_completes_with_its_observed_finish`): the three calls and their outcomes; the built-in `write` adds no Swarmail call; the observed finish completes it. | From checkpoints: source_unsupported on all four, as above. **Placement, 2026-12-06:** a live paid session through the eval wrapper and driver 0.17.0 wrote one session file at the reader's layout inside each trial's private HOME, ten trials of ten ([receipt](../specs/trial-transcripts/placement-proof-2026-12-06/README.md)). **Listed 2026-12-07** (`Dsh0_2_2Rc1ViaBrokkr`, driver `"0.17.0"`): a retained trial is issued its switch and its v4 file projects as replayed, the `session.lock` beside it neither read nor refusing; no paid session has run listed yet. |

**Nested session files (0145, accepted 2026-12-05, #426).** The 2026-12-04
and 2026-12-05 file proofs
(`specs/trial-transcripts/driver-proof-2026-12-04/`, `driver-proof-2026-12-05/`)
are recorded in the table above, separately from the 2026-12-03 checkpoint
proof. None of them ran through the eval wrapper; the placement observation of
2026-12-06 (`specs/trial-transcripts/placement-proof-2026-12-06/`) did.
Acceptance admitted no pair by itself. Since 2026-12-07
`transcript::nested::NESTED_LIVE_PROVED` lists the three pairs whose three
proofs are recorded ("What remains, per family" below):
`(Claude2_1_329ViaBrokkr, "0.17.0")`, `(Codex0_172_0ViaBrokkr, "0.17.0")` and
`(Dsh0_2_2Rc1ViaBrokkr, "0.17.0")`. Only a retained trial of one of them is
issued a switch, hands over a locator and has a session file read; every other
nested profile or driver version records `source_unsupported` as before. The
readers behind that table are proved offline
(`src/transcript/nested_tests.rs`, and the runner's
`a_nested_tap_reads_only_its_nonce_opened_locator`) and, for each listed pair,
through the normal retained `trial` path with an inert stand-in driver
(`each_listed_nested_pair_reads_its_named_session_file_and_keeps_its_usage`):

- The wrapper takes the locator only from its own driver exchange, validated
  for stage, effect and attempt: the `transcript` checkpoint and the family's
  session-finished checkpoint, nothing else, and never `data.event`
  (`nested::descriptor`). Identical repeats collapse to one. A broken exchange
  (a protocol or identity failure after acceptance) supplies nothing and
  nothing is read; a valid exchange whose session the driver reports failed,
  a timeout for one, keeps its locator unfinished, so the file's prefix stays
  `interrupted`. Conflicting locators, a malformed object, another family's
  kind, or an id or path outside the observed shape refuse as `format_unknown`. After the driver
  is reaped it writes the runner's nonce and one canonical descriptor line on
  the issued stream. The driver never holds that stream.
- The runner reads the named file under the agent's private HOME, after the
  group's cleanup (`nested::file`). Anything else in a discovered directory
  is neither read nor refused: the `session.lock` dsh 0.2.2-rc.1 wrote beside
  `session.v4.jsonl` in every live session of 2026-12-06 leaves the read of
  the v4 file unchanged, and a lock alone is no evidence
  (`a_dsh_session_lock_beside_its_session_file_is_neither_refused_nor_read`). The claimed home must be, component for
  component, `.claude/projects`, `.codex` or `.dsh` under that HOME. Every
  component is opened relative to its parent's descriptor without following a
  link, and each discovered level is enumerated from its descriptor and must
  hold exactly one entry: the Claude cwd slug; the Codex year, month, day and
  rollout file (whose stamp must match its day, with month, day and time in
  their calendar ranges, and whose suffix must be the thread id); the dsh cwd slug and `session-<id>`. The leaf is opened without
  waiting and must be a singly linked regular file. Input is capped at 4 MiB,
  plus one byte the projector names as `input_cap`, under the same frame,
  depth, event, in-flight and trial budgets as direct dsh. Traversal, links,
  special files, a second entry and a foreign home all refuse as
  `format_unknown`. A file that was never written is no evidence.
- Completion: every family first needs the finish gate, the family's
  session-finished checkpoint on an exchange the driver reported completed,
  together with the runner's observed exit. Past that gate, Claude completes
  at a clean, fully read end with recognized assistant activity and no call
  awaiting its reply; Codex when its last turn boundary is `task_complete`;
  dsh by the direct rule, its last turn closed. Otherwise the session keeps
  an `interrupted` prefix: an observed dsh exit without the driver's finish
  checkpoint stays interrupted.

**The driver pin moved to 0.17.0 (2026-12-05, #426).** The operator accepted
0145 on 2026-12-05, and the pin move it permits is done:
`wrappers::DRIVER_VERSION`, `DRIVER_ARCHIVE_SHA256` and
`DRIVER_RELEASE_SHA256` name brokkr 0.17.0's release exactly as the
2026-12-05 README records it, and the read-only bind of the release in
`evals/src/binds.rs` and `.brokkr/recipes/eval/bundle.json` is
`~/.local/share/brokkr-0.17.0`. A selection naming 0.15.2 refuses
`driver_version_unsupported` before anything private is read. Paid rows and
usage companions written under 0.15.2 stay readable under their original
identity, as 0142 did for retained Codex evidence (see "Retained 0.15.2
evidence" below). The move admits no pair.

**Activation of a nested pair, once its proof is recorded.** This is one
reviewed change per proved pair, and nothing beyond it: the pair is listed in
`transcript::nested::NESTED_LIVE_PROVED` (a slice), for example
`(WrapperProfile::Codex0_172_0ViaBrokkr, "0.17.0")`, each row with its driver
version as a literal so a later pin move carries no eligibility. The tests that
asserted the shipped table was empty and that every nested route records
`source_unsupported` change for the listed pairs. The change of 2026-12-07 is
that change for all three families: no reader, parser, bound, budget,
traversal rule, wrapper grammar or result schema changed.

The admission (`transcript::admitted`), the runner's switch, the wrapper's
refusal and the handoff all read that one table: the runner and admission by
the trial's via-brokkr profile, the wrapper by its paid selection's direct
profile through `nested::launch_admitted` (its via-brokkr twin)
(`an_admitted_nested_pair_keeps_the_switch_of_its_direct_selection`).
`the_three_proved_nested_pairs_ship_and_nothing_else_admits` checks the
shipped table against a literal enumeration of the three pairs through both
lookups: each listed pair admits; every other profile, each superseded or
retired via-brokkr profile (Claude 2.1.310, Codex 0.164.0 and 0.166.0, dsh
0.1.5-rc.1) and every other driver version (0.15.2, a later one) stay refused;
and each pair listed alone in a synthetic table admits exactly itself. A
caller-set switch on a nested launch still refuses before the driver
(`a_caller_set_transcript_switch_is_refused_and_forwards_nothing`); a listed
pair whose exchange names no locator, names one whose file was never written,
or names conflicting ones retains no event
(`a_listed_nested_pair_with_no_or_a_conflicting_locator_records_no_event`).

**Listing changes no identity.** Listing a pair changes neither the product id
of a paid via-brokkr product nor any family's contract identity. The product id
hashes the product record (tier, catalogue, tasks, each declaration with its
via-brokkr profile and its argv, the driver path included, repetitions,
deadline, concurrency); the contract identity is `swarmail-nested-pin/1` over
the CLI pin, the driver's bytes, version and platform and the family's driver
flags. Neither reads the admission table. With the three pairs listed, the
deliverability product at `/opt/brokkr-0.17.0/brokkr` keeps the id frozen
before any pair was listed (`listing_a_nested_pair_changes_no_product_id`,
`tests/baseline.rs`), and each family's coordinator identity equals the
pre-listing recipe recomputed from the selection's own fields
(`listing_a_pair_changes_no_contract_identity`). An approved product id stays
the one the operator approved, and a resume across the listing does not drift.

**Retained evidence written while unadmitted stays as written.** Following
0142 and 0145, a row and transcript leaf written while its pair was not listed
keep `source_unsupported` on all four components. Neither the artifact read nor
the report consults the admission table, so a later listing grants no
retroactive transcript and changes no byte. A row of the 2026-12-06 kind (a
scored via-brokkr row under 0.17.0, bound to that run's contract identity, a
completed `via_brokkr_driver` companion, a version-2 leaf of four
`source_unsupported` reasons) reads back and reports its recorded usage under
the shipped listing, with its profile admitted today and its bytes unchanged
(`an_unadmitted_0_17_0_row_keeps_its_unsupported_transcript_and_reports`,
`tests/wrappers_launch/retained.rs`). The 30 rows of 2026-12-06 are such rows.

**What remains, per family.** Nothing of 0145's three proofs. The
2026-12-05 proofs closed Claude's pinned 2.1.329 on-disk proof and dsh's
observed exit; Codex's on-disk proof and finish were recorded on 2026-12-04.
Placement under the eval wrapper was recorded on 2026-12-06 for all three
families, from one approved paid baseline product of 30 trials
([receipt](../specs/trial-transcripts/placement-proof-2026-12-06/README.md),
[observations](../specs/trial-transcripts/placement-proof-2026-12-06/placement-observations.tsv)):
in every trial one session file lay inside that trial's private HOME, under
the family's root, at the reader's layout, with the pinned 0.17.0 driver of
that family live in that trial's work directory; and offline, the same release
named each family's home at the trial's private HOME plus its root under the
wrapper's environment
([`offline-home-proof.txt`](../specs/trial-transcripts/placement-proof-2026-12-06/offline-home-proof.txt)).
The two together are the placement proof. Its limit, in one sentence: the
receipt observed paths, sizes and times from outside the run and did not
capture the paid driver's own `transcript` checkpoint, so which file a given
trial reads is decided at read time by that attempt's own validated locator,
never by the receipt.

| Family via brokkr 0.17.0 | On-disk file proof | Observed finish | Placement under the eval wrapper | Listed |
|---|---|---|---|---|
| Claude, Claude Code 2.1.329 | 2026-12-05 | 2026-12-05, exit 0 | 2026-12-06 (10 of 10 trials) | 2026-12-07, `Claude2_1_329ViaBrokkr` |
| Codex, codex-cli 0.172.0 | 2026-12-04 | 2026-12-04 | 2026-12-06 (10 of 10 trials) | 2026-12-07, `Codex0_172_0ViaBrokkr` |
| dsh, 0.2.2-rc.1 | 2026-12-04, 2026-12-05 | 2026-12-05, exit 0, `succeeded` | 2026-12-06 (10 of 10 trials, each with `session.lock` beside the v4 file) | 2026-12-07, `Dsh0_2_2Rc1ViaBrokkr` |

**What is not yet shown.** No paid session has run with a nested pair
admitted. The first retained nested transcript will come from the next
approved paid run with a listed pair, and that run is the live acceptance of
the listing change.

An offline proof narrows, but does not replace, the live one:
`the_release_driver_reports_each_familys_home_under_the_wrappers_environment`
(ignored, `tests/wrappers_launch/real_driver.rs`) captures what the wrapper
hands its driver (the cleared environment, argv, work directory and `start`,
as the stand-in records them), replays exactly that to the digest-verified
0.17.0 release over the inert stand-in CLIs, and requires every descriptor
the release names to sit, component by component, at the trial's private
HOME plus the family's root, after a completed exchange with a result inside
the work directory. A family whose inert run names no descriptor is printed
as not named and never counted. It shows where the release says the file is
under the wrapper's environment, not that a paid session's file lands there.
Its equipment is proved against the stand-in on every run
(`a_replay_of_the_wrappers_driver_inputs_reads_the_reported_home`). Run it
with the 0.17.0 executable:

```bash
cd evals && EVAL_BROKKR_DRIVER=/abs/brokkr-v0.17.0/brokkr SWARMAIL_BIN=... \
  cargo test --locked --test wrappers real_driver -- --ignored --nocapture
```

Its result against the 0.17.0 release, run minutes before the paid run of
2026-12-06, is recorded with that receipt
([`offline-home-proof.txt`](../specs/trial-transcripts/placement-proof-2026-12-06/offline-home-proof.txt)):
a descriptor observed for all three families, none not named.

**Projection rules, applied to every source.** Each is proved offline in
`src/transcript.rs` and `src/transcript/capture_tests.rs`.

- Every component starts `unavailable: coverage_unknown`. A recognized event of
  a component establishes it. Recognized events are an assistant record
  (Claude, dsh) or an item record (Codex), a call and a reply. A component is
  observed empty only if the terminal record arrives after a recognized
  assistant record; for dsh the terminal record is the observed exit after
  the file's last turn closed. An empty input, a generic init or a
  final-only stream leaves everything unknown.
- A stream that ends without its terminal record keeps its proved prefix as
  `partial: interrupted`. If a completed session still has a call awaiting its
  reply, `results` is closed as `partial: missing_reply`.
- Tools are attributed by exact server and name: Swarmail's tools only on the
  `swarmail` server, `eval_http` only on `fixture`. A reviewed name on any other
  server is `other`, and its arguments are not retained. Each tool keeps only
  the keys its reviewed schema declares; any other key is `untrusted`.
- Producer numbers are never retained, including ids, counts and account
  numbers. A fixture fact survives only in a field that can hold it.
- Source IDs correlate calls and replies, then are dropped. A later sighting of
  an in-flight call revises it at its original position. A distinct id is a
  distinct call, even with identical arguments. A closed id seen again closes
  `calls` as `partial: unknown_lifecycle`.
- A built-in call's reply is dropped and never counted as an orphan. A reply
  with no known call closes `results` as `partial: orphan_reply`. An unknown
  block closes `calls` as `partial: unknown_lifecycle`. An unreadable frame
  closes the session as `partial: format_unknown`.
- The roster is built from the actual assignment. It carries the trial's sealed
  `toolvalues` registry: a value the registry holds is withheld even when it
  matches a fact, and an incomplete registry withholds every fact.
- Different sessions keep separate ordinals. The same raw call id in two
  sessions is two calls, and no order between sessions is implied.
- Session locators must be opened relative to their directory, without
  following links, as regular files in this attempt's exclusive scratch root.
  Recursive search and following an arbitrary checkpoint path are both refused.

**Unchanged.**

- Wrapper argv, environment closure, credential handling and the CLI pins
  (Claude 2.1.329, Codex 0.172.0, dsh 0.2.2-rc.1); the driver pin is brokkr
  v0.17.0 since 2026-12-05 (above).
- The launch receipt.
- #404 usage companions and their aggregation.
- 0137 product and slot identity.
- 0075/0119's narrow argument-capture channel.

## Launching through a brokkr driver (`--via-brokkr`, route (b) of 0119's 2026-11-23 addendum)

`agent-claude|agent-codex|agent-dsh ... --via-brokkr /abs/brokkr` launches the
family CLI through the pinned brokkr v0.17.0 driver (v0.15.2 until 2026-12-05), with `swarmail-evals`
acting as the driver's engine (proposed 0138, `specs/nested-driver-usage/`).
The outer `exec` adapter drops a nested driver's stdout (brokkr#1289), so the
wrapper reads the driver's protocol itself.

**The pin.** `--via-brokkr` needs a version-2 selection whose family carries a
`nested` member, checked before any credential is read:

```json
"nested": {
  "driver": "/abs/brokkr-v0.17.0/brokkr",
  "driver_sha256": "e54ca62ade259152eeed91e0776ed1e65427fe6a21a977733b0724f62e18a8d6",
  "driver_version": "0.17.0",
  "platform": "linux-x86_64",
  "archive_sha256": "77dc57a5f436b3001be82dc6f9401e824fd866f0677735e3df663b20c971ce0e",
  "effort": "medium",
  "codex_sandbox": "workspace-write"
}
```

`driver_sha256` is the `brokkr` executable extracted from the release asset
`brokkr-linux-x86_64.tar.gz`, whose `SHA256SUMS` line is `archive_sha256`.
This pin is separate from the delivery engine's
(`.brokkr/recipes/self/tooling.json`). `effort` is required for claude and
codex (`low|medium|high|xhigh|max`) and refused for dsh. `codex_sandbox`
(`read-only|workspace-write|danger-full-access`) is required for codex and
refused elsewhere. Refusals, each before any private write or spawn:
`driver_invalid` (not an absolute path to an executable), `driver_pin_missing`
(no `nested` member, or a version-1 selection), `driver_selection_mismatch`
(the flag names another path), `driver_version_unsupported`,
`driver_platform_unsupported`, `driver_archive_unrecognized`,
`driver_digest_invalid`, `driver_effort_invalid`, `driver_sandbox_invalid`,
`driver_executable_unsafe`, `driver_executable_not_native` and
`driver_digest_mismatch` (the bytes), and `driver_version_mismatch` (the
bounded `--version` banner is not `brokkr 0.17.0`). A selection naming the
retired 0.15.2 refuses `driver_version_unsupported`. The CLI's own pin
(native binary, or dsh's interpreted pin) is rechecked exactly as for a direct
launch.

**Retained 0.15.2 evidence (0145, following 0142).** A nested paid row records
its contract binding as the nested identity: a digest over the CLI's pin, the
driver's executable digest, version and platform, and the family's driver
flags. Rows and usage companions written while the pin was 0.15.2 keep that
original identity, profile, assignment and contract binding: nothing at read
time recomputes it from today's pin, so they read back (`artifacts::trial`)
and report (`report --usage-from`) with their recorded totals, byte for
byte, and a version-1 leaf stays without a transcript while a version-2 leaf
keeps the record it committed. A missing companion, or another trial's valid
companion re-bound in the marker, still refuses. History grants nothing
new: a 0.15.2 selection refuses `driver_version_unsupported`; a resume
rechecks its manifest's recorded contracts live before any chunk starts, and
the current pin's identity differs from the retained one at the same CLI,
flags and paths, so it refuses `contract_drift`; a launch bound to the
retained identity refuses `wrapper_contract_drift` before the driver runs. The
upgraded wrapper therefore cannot finish pending paid work that needs the
retired release. Proved by
`retained_0_15_2_rows_read_and_report_under_their_original_identity` and
`a_retained_0_15_2_binding_never_launches_under_the_current_pin`
(`tests/wrappers_launch/retained.rs`), over fixed old-generation inputs
independent of the current pin.

**Driver 0.17.0's exchange.** The forge-driver/v1 exchange was checked against
the shapes the 2026-12-04 and 2026-12-05 driver proofs recorded:
`capabilities` (`driver`, `version`, `supports`), `accepted`, the
`transcript` checkpoint naming a `kind`/`locator`/`home` descriptor, the same
descriptor repeated on the family's session-finished checkpoint
(`claude-code-session-finished`, `codex-session-finished`,
`deepseek-harness-session-finished`) with the session's usage and exit code,
and one terminal `result`. They match what the wrapper already reads, so the
wrapper's grammar, bounds, ordering, identity checks and usage projection
are unchanged; only the stand-in's banner and `capabilities` version moved to
0.17.0. `capabilities.version` is recorded, never compared with the pin: the
pin is the measured executable and its `--version` banner. Proved by
`the_pinned_drivers_recorded_exchange_completes_for_each_family`
(`src/driver.rs`) and the stand-in launches in `tests/wrappers_launch/`.

**The exchange.** The wrapper runs `brokkr driver <family> -- <flags>`. Only
the family's flags follow the separator:

| family | flags after `--` | how the driver finds the CLI |
|---|---|---|
| claude | `--permission-mode acceptEdits --model M --effort E` | `BROKKR_CLAUDE_BIN` = the pinned binary, its directory first on `PATH` |
| codex | `--model M --effort E --sandbox CLASS` (prompt on stdin) | `codex` on `PATH`, whose first entry is the pinned binary's directory; the pinned file must be named `codex` (`driver_cli_unresolvable`) |
| dsh | `--model route/model` | `BROKKR_DSH_BIN` = the pinned entry file |

dsh's driver runs `BROKKR_DSH_BIN` as one program, so the pinned entry must
start the pinned runtime itself: it must be executable and its `#!` line must
be the runtime's absolute path, or `/usr/bin/env node` with the runtime named
`node` (its directory is first on `PATH`). Anything else refuses
`driver_entry_not_executable` or `driver_entry_shebang_unsupported`. No script
of ours stands between the runtime and the entry.

The wrapper sends `hello` (with `engine_version`), then `start` with exactly the
eight input keys (`feature` = the goal, `phase`/`seat` = `trial`, `role_path` =
a fixed charter in a fresh `.swarmail-seat-<attempt>/` under the work
directory, `workdir`, `result_path` in the same directory,
`allowed_results` = `done`, `stuck`, `context` = the object
`{"task": <task id>}`), then `shutdown` once and closes the driver's stdin.
On every ending (a result, a protocol error, EOF) the driver's stdin is
closed and the driver gets `DRIVER_EXIT_GRACE` (3 s) to exit; one that
ignores `shutdown` or keeps its stdout open is killed then, and the typed
receipt stands. It reads `capabilities`,
`accepted`, `checkpoint`* and one `result` with the bounded strict reader of
`evals/src/driver.rs`: 64 KiB per frame, 4 MiB and 4096 frames per exchange,
depth 16, duplicate keys and repeated `msg_id`s refused, both identities on
every post-start frame, a checkpoint's facts in its `data` object. Every
error is a fixed code, never peer bytes. The driver's stderr is discarded.

**Endings.** `accepted` is the launch witness. The wrapper writes `ready` on
descriptor 3 only when it arrives. After the exchange it writes one receipt
line, `nested {"disposition", "attempt_id", "family", "facts"}`. Descriptor 3
is close-on-exec before the driver spawns, so neither the driver nor the CLI
can write it.

| what the driver did | wrapper | the trial |
|---|---|---|
| never started: codex's work directory could not be made a repository (below) | `unstarted`, `driver_workdir_init_failed` | `harness_error` (`agent_unstarted`), no receipt or tokens |
| nothing (silent exit 0, or no `capabilities`) | `unstarted`, `driver_launched_nothing` | `harness_error` (`agent_unstarted`), never `gave_up` |
| a `failed` result before `accepted` | `unstarted`, `driver_refused_start` | `harness_error` |
| accepted, then EOF without a result | `ready` + receipt `driver_result_missing` | `harness_error` with its usage |
| accepted, then `failed` | `ready` + receipt `driver_session_failed` | `harness_error` with its usage |
| accepted, then `succeeded` without an object naming `done`/`stuck` | `ready` + receipt `driver_result_invalid` | `harness_error` with its usage |
| accepted, then a protocol violation | `ready` + receipt naming the violation | `harness_error` with its usage |
| accepted, then `succeeded` naming `done` or `stuck` | `ready` + receipt `completed` | graded as usual |
| killed at the trial deadline | `ready` only | graded as usual; that session's usage `receipt_missing` (no receipt is written on termination) |

The runner gives every nested trial the launch pipe (`--launch-report`, and
`--paid-launch` as before on a paid slot), one per agent. Both switches are
the runner's: a caller's agent argv that carries either, as its own word or
as `--switch=value`, refuses `agent_argv_reserved_flag` before anything
starts, whether it comes after `trial --`, from a matrix agents file or in a
request handed to `validate_request`.

**Fail closed (the operator's 2026-11-24 ruling; the panel's holds on
a73ac17a).** Every paid (version-2) launch, direct or nested, runs only on a
verified binding, checked before any credential is read or anything spawns:

- **the host baseline's grant.** `--paid-launch` is a request, never a
  permission: its identity is a pure function of the selection, so anyone
  can compute it. The baseline coordinator, under its product lock, gives
  each paid slot's worker one private `SOCK_SEQPACKET` endpoint per expected
  agent (descriptors 4 and up; the worker hands agent `i` its own at fd 4).
  Each exchange (`swarmail-grant/1`) is bound to the wrapper's own request
  (the security hold on 6074b83e). The wrapper reads the endpoint's creator
  from the kernel (`SO_PEERCRED`) and requires a live ancestor running this
  very executable, pinned by its start time; it refuses any packet already
  queued before it asks (`paid_grant_reply_stale`); it sends a fresh 128-bit
  nonce from the OS RNG with its binding; and it launches only on a reply
  whose `SCM_CREDENTIALS` name that registered coordinator, start time
  unchanged, echoing that nonce and binding byte for byte
  (`paid_grant_reply_unbound` otherwise). The coordinator grants only a
  request for its exact, unexpired binding from a descendant of its own
  worker running this executable. Each endpoint answers once; a forged
  identity, a socket whose creator is no live ancestor running this
  executable, a pre-queued or relayed reply, another sender, a replay or a
  coordinator that is gone refuses
  (`paid_grant_channel_missing`, `paid_grant_unauthenticated`,
  `paid_grant_reply_stale`, `paid_grant_reply_unbound`, `paid_grant_refused`,
  `paid_grant_channel_closed`). A worker given a paid context without its
  endpoints refuses before any server starts. The endpoint is
  close-on-exec in every process, so no CLI or driver inherits it. The peer
  evidence is Linux's; elsewhere a paid binding refuses
  (`paid_grant_unsupported`).
- **the recipe route.** No binding, and this process's own mount table
  (`/proc/self/mountinfo`, one snapshot) shows the four DNS inputs, every
  read-only source the bundle declares (the nine `~/` entries of the table
  below, resolved against the seat's source HOME, which the wrapper reads from
  where the selection lies: its nearest `.config/swarmail-evals` ancestor,
  `recipe_bind_home_unknown` otherwise), and the selection's own program
  (dsh's package root), driver, credential file and config under read-only
  mounts with no writable mount stacked inside any of them, resolver
  symlinks followed; and `~/.dsh/profiles` is itself a writable `overlay`
  mount, so profile writes stay in the seat (`recipe_overlay_missing`,
  `recipe_overlay_not_private`). A missing source, the systemd resolver
  directory included, refuses `recipe_bind_missing`; a writable one, or a
  writable mount beneath a declared tree, `recipe_bind_writable`.
  Claude's and codex's auth are bound read-only there, which no session has
  been shown to run under (the 2026-11-23 smoke needed `~/.claude`,
  `~/.claude.json` and `~/.codex` writable), so a paid claude or codex launch
  on the recipe route refuses `paid_unbound: recipe_auth_unruled` until the
  operator rules; dsh proves the mount table.

**Threat model (the operator's ruling of 2026-11-24, after the third hold).**
The fail-closed boundary (the coordinator grant, the release pin, the binds)
guards against *accidental or unbound* paid launches: a bare wrapper, a
caller-made argv, a stale, pre-queued or replayed grant, a missing bind, a
non-release driver. It does not defend against a deliberate adversary
running as the same uid, who could equally run the agent CLI directly with
the operator's credentials. Reviewers route further deliberate same-uid
bypasses as residuals, not holds.

On both routes a nested driver must be the release executable
(`driver_release_unrecognized` otherwise). Anything else refuses
`paid_unbound: recipe_bind_writable` (or `_missing`, `_unverifiable`,
`recipe_auth_unruled`), so a bare `trial` or wrapper with a paid selection
never starts the CLI or the driver. `matrix --brokkr` decodes every agents-file
entry before dispatch, from the selection its wrapper would read (never the
profile alone): any paid entry, including one declared by argv alone behind a
free first slot, refuses `brokkr_paid_unbound` before a slot unless
`.brokkr/recipes/eval/bundle.json` declares every F5 bind below. That
preflight reads the argv as written, so it is an early refusal and not the
boundary: an entry that reaches a wrapper through a shell or another program
is not seen by it, and the wrapper's own launch-time check above still
refuses that launch before any spend.

**Release pin and test equipment.** A release build of `swarmail-evals`
trusts the published driver digest alone, whatever the environment says. A
debug build (the profile the test suites build) also trusts the offline
stand-in built beside it (`paid-cli-standin`), has the hidden
`grant-standin` subcommand that serves the coordinator's endpoint code to the
command it launches, and takes a shorter exit grace from
`EVAL_TEST_DRIVER_EXIT_GRACE_MS`. Such a build spends nothing but synthetic
credentials. Only the family's authorizing values decide: Claude's access
token, Codex's access token and API key, and the selected dsh route's key.
Each one present must begin `SYNTHETIC-`, or be a JWT whose signature
segment decodes to bytes that begin so (an issuer-signed token never does),
and at least one must be present. The marker in any other field admits
nothing. Otherwise the launch refuses `paid_seam_build_refused`, on every
route and with the genuine pin. `swarmail-evals trial` accepts
`--via-brokkr` only beside an amended `*_via_brokkr` profile. The superseded
ones (`claude_2_1_310_via_brokkr`, `codex_0_164_0_via_brokkr`,
`dsh_0_1_5_rc_1_via_brokkr`) still refuse `driver_contract_unknown`. The flag
without a via-brokkr profile, or such a profile without the flag, refuses
`via_brokkr_profile_mismatch`.

**The paid baseline.** `swarmail-evals baseline --via-brokkr /abs/brokkr ...`
is a separate product. Each paid agent takes its amended `*_via_brokkr`
profile and the flag, so the printed `product_id` the operator authorizes
covers the route and the driver path. The controls are unchanged. A nested
family's contract identity (`cli.sha256` in the manifest and on every row) is
a digest over the CLI's pin, the driver's pin, `effort` and `codex_sandbox`.
Resume rechecks it live, and each launch's paid binding must equal it, so a
changed driver, effort or sandbox class refuses (`wrapper_contract_drift`)
rather than running under the recorded identity. A relative driver path
refuses `baseline_driver_locator_invalid`.

**Usage.** The receipt's six facts come only from the family's session-final
checkpoint:

| family | session-final step | per-turn steps never counted |
|---|---|---|
| claude | `claude-code-session-finished` | `seat-turn` |
| codex | `codex-session-finished` | `turn-completed` |
| dsh | `deepseek-harness-session-finished` | `seat-turn` |

The six facts are `input_tokens`, `output_tokens`, `cache_read_tokens`,
`cache_write_tokens`, `num_turns` and `total_cost_usd`. Each is a value or
one reason: `no_session_final`, `field_absent`, `field_malformed`,
`final_conflicting` or (runner-side) `receipt_missing`. An identical repeated
final counts once, and an explicit `0` is kept. The `result` object is
populated from the agent's own file, so it carries no accounting authority,
even where it repeats the totals. The runner settles one session per expected
agent, in assignment order (a lost receipt is `receipt_missing`, an agent
that never launched `agent_unstarted`, an attempt a sibling already owns or
another family's receipt is unattributable), and publishes them as the trial
leaf's usage companion `usage.json`, bound in the leaf's `metadata.json`
(proposed 0138; `evals/README.md`). The schema-2 row carries no usage field.
That is the join (0075 §4, harness-authored).

**Private projections (F5).** The driver gets a cleared environment: the
runtime map (`HOME`, `TMPDIR`, XDG directories, `PATH` with the pinned CLI's
directory first, `LANG`/`LC_ALL`, `PWD`) plus each family's keys. Everything
lands in the trial's fresh private `HOME` (directories 0700, files 0600):

- claude: `.claude/.credentials.json`, `.claude.json` (the MCP servers, user
  scope) and `.claude/settings.json` (the tool allowance);
- codex: `.codex/auth.json` and `.codex/config.toml` (MCP servers, the fixture
  helper, `web_search = "disabled"`, the work directory untrusted), with
  `CODEX_HOME`;
- dsh: `.dsh/profiles/headless/cordis.patch.yml` (the selected route and the
  MCP servers; the driver composes the model and session rows itself), with
  `DSH_HOME`, `DSH_TELEMETRY_DISABLED=1` and only the selected route's key
  (`SPARK_API_KEY` or `DASHSCOPE_API_KEY`), passed by name.

On the host route trials are unconfined (accepted 0076, the direct-wrapper
posture 0137 accepts), so the DNS inputs (`/etc/resolv.conf`,
`/run/systemd/resolve`, `/etc/nsswitch.conf`, `/etc/hosts`) are the host's own;
the opt-in release proof shows the CLI can read them. On the recipe route they
are read-only binds (the paid read set below), and a write through them is
refused by the mount, not by file permissions.
dsh's overlay location comes from the release's own wording ("the headless
profile's `cordis.patch.yml`"). No dsh in this box confirms it; the
operator's dsh session does.

**Codex's sandbox class.** A typed field of the selection, admitted only as
`read-only` or `workspace-write` (the operator's 2026-11-24 ruling).
`danger-full-access` refuses `driver_sandbox_unconfined` before anything is
read or spawned: no enclosing boundary is verified that could stand in for
codex's own. The class moves the contract identity, so resume and the launch
binding refuse a changed one. The via-brokkr codex descriptor
(`ToolSurface::declared`) names this rule instead of the direct launch's
"read-only sandbox". The smoke's `workspace-write` lost the result inside a
brokkr seat box, which is not this environment; `workspace-write` is the
proposed class for the operator's session. The stand-in proofs only show the
seat writing its result inside the work directory under the class the driver
was given. Real codex enforcement is unproven until that session writes its
result.

**Codex's work directory (#404).** brokkr v0.15.2's codex driver does not
pass `--skip-git-repo-check` (nothing recorded of v0.17.0's shows otherwise,
and the wrapper keeps the repository), so the pinned codex-cli 0.172.0 is started in a
Git repository: on 2026-12-01 the previous pin, 0.166.0, exited at once outside
one ("Not inside a trusted directory and --skip-git-repo-check was not
specified") and marking the project trusted did not help, while 0.172.0 ran
and reported tokens in the empty repository described here. So, for the
nested codex route alone, after every admission check and the private
projections and just before the driver spawns, the wrapper makes the trial's
own private work directory a fresh, empty Git worktree. It reserves `.git`
exclusively (`mkdirat`, 0700) and runs `git init --quiet --template= .` there
with the fixed system Git (`/usr/bin/git`, else `/bin/git`; never the
driver's `PATH`, whose first entry is the pinned CLI's directory, nor the
caller's), a cleared environment holding only the runtime map plus
`GIT_CONFIG_NOSYSTEM=1` and `GIT_CONFIG_GLOBAL=/dev/null`, null standard
streams and no launch pipe. The repository has an unborn HEAD, no refs and
nothing tracked; the prompt the runner put in the directory, and the seat
directory, stay untracked files. The session's own sandbox class, the
untrusted project override and the driver flags are unchanged. A system Git is
therefore a prerequisite of a nested codex trial. Any `.git` already in the
directory (directory, file or symlink) is a collision: it is never reused,
followed or removed. A collision, a missing or unrunnable system Git, or a Git
that fails or is killed refuses `driver_workdir_init_failed` before the driver
starts: the wrapper exits 2, writes exactly `unstarted` on descriptor 3, and
the coordinator settles the agent `harness_error` (`agent_unstarted`), unscored
and with no session receipt. Partial metadata of a failed attempt goes with
the trial's directory. The direct codex launch keeps `--skip-git-repo-check`
and, like every claude and dsh launch, creates no repository.

**Packaging the pinned codex.** The pinned `codex` executable needs its
companion `codex-code-mode-host` in the same directory: without it the session
starts but writes no result. The pin covers only `codex` itself, so stage the
companion beside it from the same release.

**Proofs.** `evals/tests/wrappers_launch/nested.rs` drives the real wrapper
against a forge-driver/v1 stand-in (`fake_driver.py` behind the native
forwarder, so it passes the pin), for all three families: the eight keys, the
flags, the projections, the usage, every ending above, the pin refusals, and a
nested agent through `swarmail-evals trial` whose row carries its usage.
Each launch gets a fresh work directory holding its prompt. The stand-in
probes the directory at entry with the system Git: only nested codex finds a
repository, and it is the canonical work directory's own empty one, even
inside an enclosing checkout and with decoy `git` executables, `GIT_DIR`,
config and template redirects in place. An occupied `.git` (directory, file,
symlink) is refused unstarted with the obstruction unchanged; the helper's
lookup, spawn, non-zero and signal failures are unit-tested in
`evals/src/wrappers.rs`.
A three-agent `trial --task inbox-isolation` under the coordinator's grant
endpoints (`grant-standin`) commits all three sessions' companion and is read
back by `report --usage-from`; without the endpoints the same worker refuses.
The stand-in driver is admitted only by debug builds, as above.
`real_driver.rs` runs the staged release itself over inert stand-in CLIs on
the host route. It is ignored unless `EVAL_BROKKR_DRIVER` names the extracted
v0.17.0 executable (its digest is asserted; the earlier runs used v0.15.2):

```bash
cd evals && EVAL_BROKKR_DRIVER=/abs/brokkr-v0.17.0/brokkr SWARMAIL_BIN=... \
  cargo test --locked --test wrappers real_driver -- --ignored --nocapture
```

The same command runs the offline home proof described under "What remains,
per family".

It caught the `driver` subcommand the stand-in had accepted without. It
shows claude's and codex's session-final tokens, dsh's pinned runtime given
the pinned entry first, the result written inside the work directory, and
the launch pipe unreachable from the CLI. `mount_proof.rs` is the recipe
binds' proof: in a bubblewrap namespace with the binds, a write to an
owner-writable source through each read-only target fails with `EROFS`, the
private result directory takes a write, the sources are unchanged after
teardown, and the namespace's mount table passes the wrapper's verifier while
the host's does not. It needs an unprivileged user namespace, which a boxed
seat lacks, so it is a host proof (ignored by default):
`cd evals && cargo test --locked --test wrappers mount_proof -- --ignored`.

The four seams the earlier plan named (`trial.sh`'s `env -i`, the runner's
fresh agent environment, and the old assembly's cleared environment and
`/dev/null` output) need no crossing under route (b). The usage never leaves
the wrapper except on its own launch pipe. The tests of seams 1 and 2
(`recipe.rs::the_trial_script_strips_the_matrix_environment`,
`recipe.rs::the_runner_rebuilds_the_agents_environment`) stand unchanged, and
the old `through_driver` assembly is gone.

**What stays the operator's.** One authenticated session per family through
this route (accepted 0137, acceptance criterion 4) is the only paid step. Each
must record non-null `input_tokens` and `output_tokens`. Nothing in delivery
runs one.

### The paid read set (brokkr fact F5)

A paid trial under the recipe reads the operator's private selection file,
the credential file it names, the driver and CLI executables with their
install trees, and needs the network. The operator approved
`.brokkr/recipes/eval/bundle.json` by name on 2026-11-24 for these binds
alone. The `trial` seat declares, besides `network: true`:

| path | mode | why |
|---|---|---|
| `/etc/resolv.conf`, `/run/systemd/resolve`, `/etc/nsswitch.conf`, `/etc/hosts` | `ro` | DNS inputs |
| `~/.config/swarmail-evals` | `ro` | the operator's version-2 selection |
| `~/.local/share/brokkr-0.17.0` | `ro` | the extracted release driver (0.15.2's until 2026-12-05) |
| `~/.local/share/claude` | `ro` | Claude Code's native install tree |
| `~/.volta` | `ro` | codex-cli behind Volta, and the pinned Node runtime |
| `~/.claude`, `~/.codex` | `ro` | Claude's and Codex's source auth and config |
| `~/.local/bin` | `ro` | Claude Code's launcher |
| `~/.claude.json` | `ro` | Claude Code's user configuration |
| `~/.dsh/spark.env` | `ro` | dsh's Spark route environment |
| `~/.dsh/profiles` | `overlay` | dsh's profiles: readable, writes stay in the seat |

Keep the selection under `~/.config/swarmail-evals` (the wrapper finds the
seat's HOME from it) and the driver, the CLIs and dsh's package under these
trees: the wrapper refuses any of them outside a read-only mount, and it
re-proves every declared entry, not only the files this selection reads. dsh's route key
lives in the selection's credential file. `matrix --brokkr` refuses a paid
agent unless the bundle declares every entry with its mode
(`evals/src/binds.rs`), and a paid dsh wrapper re-proves the effect in its own
mount table (all thirteen read-only sources, the four DNS inputs among them,
and the overlay); a paid claude or codex wrapper refuses there
(`recipe_auth_unruled`). The 2026-11-23 smoke needed `~/.claude`,
`~/.claude.json` and `~/.codex` read-write; the operator approved read-only
binds only, so they stay `ro`, and **a paid claude or codex session on the
recipe route under read-only auth is unproven and needs an operator ruling
before it runs.** The thirteen read-only sources and the profiles overlay
target exist on the operator's host as of 2026-11-24 (the dispatcher's host
proofs); a source missing inside a seat refuses with a typed reason
(`recipe_bind_missing`, `recipe_overlay_missing`), never silently drops, and a
host missing an unselected family's files refuses too: the declared boundary
is proven whole.
Whether brokkr applies these binds to a recipe seat, and the release driver
launching inside one, is not yet observed: the host proofs cover the host
route's real driver and the mount primitive only.
