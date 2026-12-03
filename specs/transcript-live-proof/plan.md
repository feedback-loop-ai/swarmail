# Implement the live-proof admission decision

Part of #427. Part of #391.

## Technical context and research

The standalone Rust eval harness already has a closed `Session` vocabulary, per-component `Coverage`, an attempt-local projector and a verifier. Sanitization preserves tool identity, ID linkage and value types. It replaces argument objects and string contents. The evidence supports testing ownership, order and omissions. Free synthetic regressions supply field-specific scanner and revision tests that this sample cannot supply.

Adopt the robustness position on dsh. For all three recognized tools, `SessionProjector::arguments` already represents a present non-object value as a structured omission. That constitutes the closed projection specified in 0143. Requiring a decoded inner key as simplicity proposes would withhold the other three components even though the fixture proves the argument’s type and owner. The cost of admission is that a reader cannot diagnose a wrong inner field from this producer. Require positive per-call replay before flipping the allowlist.

Adopt simplicity on nested routes. Driver 0.15.2 exposed checkpoint metadata, and the evidence inventory has no sequence capture establishing repeat, update or completion semantics. Decline robustness’s proposed checkpoint adapter. This gives up potentially useful call names in retained transcripts, avoids inventing argument evidence on `SourceEvent::Call`, and leaves the documented observations available for #426. Adopt robustness’s content-sensitive fixture assertions and simplicity’s reuse of existing parser and retention boundaries.

## Project structure, data model and contracts

- `evals/src/transcript.rs` owns the native parsers, projection, locator, admission and lifecycle fallback. Keep Claude’s matching behavior and handle malformed result flags conservatively. For Codex, prefer a usable failure message, otherwise feed the observed completion’s result content through the existing scanner. Preserve call positions when an item is updated.
- For dsh, take text only from `assistant/message` at `data.message.content`. Ignore reasoning, replay state, stream chunks and mirrored assistant `tool-call` blocks. Take the call once from `tool/call` using `data.callId`, the exact qualified `name` and `arguments`. Join `tool/result` using `data.message.toolCallId`, `isError` and `content`. Use file order and fresh local ordinals. Track turn start/end separately from process exit. End promotion requires a closed last turn and respects malformed, truncated and interrupted input.
- In `capture::dsh_file` extend the existing descriptor-relative walk by one directory and use a fixed leaf. Require one attributable directory per variable level, enforce the session name shape, open each component without following links and open the leaf nonblocking before checking its descriptor is regular. Preserve missing versus refused reads and the cap-plus-one bound. The runner owns scratch selection and post-reap timing.
- In `evals/src/runner.rs` and `evals/src/wrappers.rs` use existing resolved launch identity, per-assignment reconciliation and private transport. Select the direct allowlist only after replay proofs. Use `coverage_unknown` for an exited admitted route with no capture and preserve more specific capture failures. Select the nested typed absence at production tap selection and retention, while preserving the validated driver launch, usage exchange and isolated inert seam. Never consume a checkpoint’s claimed native event or open its locator in production. Keep old bound leaves readable under their original recorded reasons.
- Update `evals/src/transcript/capture_tests.rs`, the relevant `evals/tests/wrappers_launch/` tests and inert producers for v4. Reference the four existing fixture files directly. Update the six rows in `evals/wrappers.md` and the reader guidance in `evals/README.md` together with production admission.

## Constitution check and quickstart

Accepted 0143 sets the authority and bounds for this evidence update, including the narrow exceptions to 0063, 0075, 0083 and 0137. Implementation stays in evals and its documentation, uses existing dependencies, and leaves mail ingestion, waiting, extraction and pruning untouched. Replay offline using `cargo test --manifest-path evals/Cargo.toml --locked --lib transcript` and exercise the real retained-trial entry point with inert stand-ins. Verify the candidate using the entire gate inventory in [the house rules](../../docs/house-rules.md#gates--part-of-every-change), resolving `SWARMAIL_BIN` from the locked candidate build artifact. CI owns the platform and network checks identified there.

## Risks

- Terminal markers can turn zero observed calls into a misleading complete session. Check concrete event sequences and include missing, malformed and cut-off streams, including two turns with the last open.
- A stale file or repeated producer ID can bind another session’s evidence. Refuse ambiguity and link substitution, isolate scratch and ID maps per attempt, and verify assignment indices during retention.
- Failure text and opaque arguments may carry sensitive data. Use the existing bounded scanner and typed omission path, retain only verified bytes, and exercise the planted-canary publication refusals. Cap input, frames, nesting, events, outstanding calls and encoded output through the existing limits.
- A hand-run sample cannot establish wrapper teardown or future producer behavior. Pair committed fixture replay with inert launches through the actual capture and retention paths. Keep pins and paid-slot policy fixed. A missing capture grants no retry authority.
