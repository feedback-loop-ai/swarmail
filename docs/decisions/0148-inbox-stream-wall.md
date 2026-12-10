# 0148 — A store-wide receipt feed and the newest mail on each inbox summary

- **Status:** accepted (operator, 2026-12-10 — "yes, accept 0148 with the Node requirement", given in chat in answer to the dispatcher's question whether the operator accepts this record, the Node test requirement included)
- **Date:** 2026-12-08
- **Scope:** Part of #507. The operator selected the stream and wall layouts. Acceptance of their server contracts belongs to the operator.
- **Specification:** [Live stream and inbox wall](../../specs/inbox-stream-wall/spec.md), [plan](../../specs/inbox-stream-wall/plan.md), [tasks](../../specs/inbox-stream-wall/tasks.md).
- **Authority and hold:** 0001–0005, 0030, 0032, 0043, 0044, 0112, 0134 and 0135. Compatible work proceeds. The dispatcher requests operator acceptance before merge.

## Context

The inbox feed publishes thread snapshots for one inbox. Opening one feed per tile would multiply connections and miss the first delivery to an unknown inbox. The paged inbox list has a count and the last inserted receipt stamp. Neither field identifies the mail whose code a tile should show.

## Proposed ruling

1. Serve `GET /api/v1/feed` as same-origin `text/event-stream` through the same router, loopback Host and Origin checks, keepalive and shutdown path as the inbox feed. Reject query keys through the closed parser (400), unsupported methods such as POST with 405 (HEAD answers GET's headers without a body, as on every GET route), guard refusals with 403, no CORS grant. Each connection owns an independent global receiver. Subscribe before collecting any initial ids and keep that receiver through scanning and draining. Reconnect starts from retained storage. No replay cursor or acknowledgment.
2. Emit named SSE events with single-line JSON data. `begin` carries `{"reason":"initial"}` on connect or `{"reason":"lag"}` on watcher overrun. Zero or more `rows` events each carry an array of at most VIEW_CAP (currently 200) retained receipt summaries. `end` carries `{}`. Between scans, `arrival` carries one summary for a published accept. A new begin discards incomplete scan membership. Keep overlapping observations by id. Initial and repair scans enumerate retained ids across all inboxes, omit ids removed before lookup and finish even when the store is empty. Insertions concurrent with enumeration also reach the already subscribed receiver. A broadcast receipt establishes delivery, not continued availability for reads. Shutdown or disconnect releases scan state. At most two id walks run at once on the blocking pool; a walk cannot be cancelled, so one whose connection has ended keeps its place until it finishes.
3. Each summary has exactly `id, inbox, received_ms, size, sender, subject, codes, links, attachment_count, first_attachment`. Id and inbox are the exact stored identity. Receipt time and size are stored integers. Sender is the stored From address or null. Sender, subject and first attachment are nullable display strings represented when present as `{"text":string,"truncated":bool}`. Take at most 256 UTF-8 bytes at a character boundary. Codes and links each carry `{"total":integer,"items":[display string, ...]}` with the first three stored entries in stored order. Totals precede truncation. Attachment count is null for unknown historical metadata, zero for known empty, otherwise the stored total. First attachment is its stored filename, falling back to content type for an unnamed part, or null without a known part. Mark omissions. Copy complete values only from the selected reader. The bound is in rows per event, as for the inbox feed. Projected display fields also have byte limits. The exact inbox name has the existing admission rules, which place no fixed byte limit on a valid name. Encoded byte cost therefore includes identity lengths and JSON escaping. A hard transport-byte ceiling would need another framing rule. No body, raw MIME, bytes, hash, calendar details or analysis enters a summary.
4. Keep rows ordered for display by descending `(received_ms, id)`. An older stamp may arrive later. Lag starts a fresh retained scan. A reconnect or lag warns that mail already deleted, evicted or lost on volatile restart before observation may be missing. Distinct observed paused receipts survive repeated scans, filters, and disappearance until resume, and a repair scan still running at resume keeps them. A repaired scan cannot regenerate an unobserved, removed message. An unconditional promise across that boundary would require a separately retained delivery journal and deletion policy.
5. Every item of `GET /api/v1/inboxes` gains `newest` (summary from §3 or null). Existing name order, page limits, offsets, refusals and members keep their meanings. An inbox emptied between the name listing and its read is skipped and the page fills from the names after it, so a page shorter than its limit still means the list has ended. Select the greatest receipt/id pair in that inbox. Read winner, count and deque-tail stamp from the same inbox observation. Keep 0134’s `last_received_ms` from the tail even when it differs from the winner. Missing entries disappear from subsequent refreshes. An existing empty entry has count zero, both newest and tail stamp null. Neither a read nor an address allocation creates an inbox. Derive a display address only for names routable under 0112 using the configured route domain available to the page. A fallback AUTH inbox has its name as its identity.
6. Both projections use stored fields exclusively. The new read of first attachment label and count extends 0110 §7 and 0134’s limited REST exposure upon acceptance, solely for these two metadata summaries. The exact five-member projection of 0134 and the inline-image exception of 0135 stand. Existing Email serialization, per-inbox feed, message lists, thread reads, webhook and MCP payloads keep their contracts. No schema migration, extraction, new accept-path work or new dependency. Implementers record proposed pointers and the index entry without changing accepted text or status.

## UI assertions displaced by the new landing page

The old root doubles as the paged inbox directory under 0044 §3. Keep that real directory, including escaped links, paging, empty sentences and validated attributes, accessible from a disclosure on Stream. Paging the directory does not limit the stream. Keep legacy deep links and their existing rail and per-inbox feed. This preserves the root paging, hash-name, hostile-name and empty-store assertions at their original URLs.

- In `every_console_route_serves_the_three_panes_under_one_status_bar`, replace only the root’s initially visible `data-pane="inboxes"` with stream. Assert Wall opens on tiles and both share the reader and status. Retain the three legacy pane identities and the deep-link initial pane assertions where they apply.
- In `the_stream_states_are_distinct_strings`, replace the unscoped “Pick an inbox to watch its mail.” prompt with connecting, empty-and-live and filter-empty states. Root is immediately watching every inbox. Preserve all scoped, failure and findings states.
- In `the_console_ships_no_demo_controls`, replace the blanket bans on `aria-pressed` and chip buttons with proof that only the actual filters/pause use toggle state and that chaos is still a read-only span. Keep both demo-label prohibitions.
- In `the_stylesheet_shows_one_pane_at_phone_width_and_has_both_themes`, extend the visible-pane selector assertion to cover Wall, directory, Stream and reader. Prove exactly one visible primary pane at 680px, including after opening and closing a tile. Retain the breakpoint, dark and reduced-motion assertions.
- In `the_only_write_is_the_confirmed_clear`, the exact fetch expression may take a captured inbox argument. Assert the confirmed target equals the still-selected inbox and keep the count of one DELETE plus every prohibited route/method assertion.

All other assertions in `tests/ui.rs` continue to exercise working behavior. Extend shared policy, framing, local resource and favicon cases to Wall. The standalone message page’s extracted link becomes escaped selectable text, preserving its URL text and script-free rendering.

## Costs and proof

Each scanning connection retains an identity list proportional to retained mail. The browser retains summaries and pending observations, and pages the rendered rows. Repeated top-200 snapshots would be cheaper but can lose the 201st arrival. Repeated full-store top-K selection would limit scan workspace at the price of revisiting all mail for every chunk. Choose one identity enumeration. The wall pays a winner comparison per retained mail in each returned inbox and repeats paged reads on refresh. Offset pages can mix observations under concurrent writes and converge after quiescence. Strict clients comparing whole inbox JSON objects need an update. Paging bounds tile requests by pages. The wall and the stream's inbox directory read the inbox list every two seconds, so the winner walk repeats at that rate while a page is open. The stream forgets a removed mail only on a lag repair or a reconnect; until then its rows, chip counts and total keep receipts the store has since cleared or evicted, so a long run against a capped store grows the page's memory while the store stays flat. Reloading the page resets it.

Prove scan/subscribe overlap, actual lag, per-event caps, restart and clear, old metadata, out-of-order receipts, unchanged wire surfaces and hostile text. The linked tasks pair each contract with its proof. The client is proved by running it: `tests/ui_js/` scenarios, run by `tests/ui.rs`, execute each served page's own script against the candidate binary over real SMTP and HTTP. They need Node's standard library at test time. That is a test tool, not a crate or lock entry. A missing Node fails those tests rather than skipping them. The delivery PR merges only after the operator accepts this record.

## Mail search clarification, 2026-12-08

The status-bar box consumes the existing Mailpit search envelope. Its default containing predicate examines stored text, HTML, subject, header addresses and raw source. Explicit sender and recipient predicates retain their existing envelope semantics. A code or URL appearing in searched text is findable. A match solely in an extracted array would require another predicate and a separate proposal. This decision adds no search route, index, MIME processing or wire fields.

A page holds up to 50 matches. The UI reads one page at a time and at most eight per user action. A scoped search uses one first page per selected inbox. Each request may scan its whole scope. The match count comes from messages_count. Reads at different offsets or in different inboxes have no common snapshot. Wall offers continuation so an older matching inbox behind a full page is reachable. It uses stored receipt summaries keyed by the matching ID for the tile’s answer.

In the partial implementation’s `each_view_opens_at_most_one_feed`, extend the stream-only global-path assertion to allow Wall while a mail query is active. Ordinary Wall still polls without a feed. Wall search opens one global feed to recover historical summaries without a detail read per matching tile. Clear or navigation releases it. Preserve the single construction site and the existing inbox feed. The additional cost during Wall search is one scan and retained client summaries. Prove the connection count across repeated edits and verify an older hit uses its own stored answer.

## Acceptance, 2026-12-10

The operator accepted this decision on 2026-12-10 (status line above). The
text above is as proposed and reads in the proposal's voice.

Once the delivery pull request (#509) was open, the dispatcher asked
"do you accept 0148, including the requirement that `cargo test` needs Node?" and recommended yes. The stated alternative was to run the four Node
scenarios in CI only, at the cost of a local run not checking the page's
script. The operator answered "yes, accept 0148 with the Node requirement".

Acceptance therefore takes the ruling proposed above, the UI assertions it
displaces and the mail search clarification, with one test requirement:
`cargo test --workspace --locked` needs Node.js 18 or later on PATH, or
`SWARMAIL_NODE` naming one, because `tests/ui.rs` runs the four
`tests/ui_js/` scenarios that execute each served console page's own script.
They use Node's standard library only, so no package, lockfile or crate
enters the tree, and a missing Node fails them rather than skipping them. The
house rules' Gates section and the contributor docs state the requirement.
0110 §7 and 0134 are extended only as §6 states; no other accepted text
changes.
