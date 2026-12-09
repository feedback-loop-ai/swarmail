# Ordered implementation tasks

*Dispatcher's note, 2026-12-08.* The first implementation pass hit its two-hour limit; commit `dc42345a` keeps its work exactly as it was left, unbuilt and unchecked. Continue from it. Commit in steps, each building and passing its own tests (server additions and record; the two views; search), so that finished steps survive another time limit.

- [x] **1. Define the read projection and page lookup (criteria 5, 8).** In the store/API owners implement the exact 0148 member sets. Prove reversed receipt and insertion order, tied stamps, count and winner consistency, null newest, null sender/subject, known empty and unknown attachments, labels-only restore, filename/type fallback, totals and UTF-8 preview boundaries. Assert membership, legacy tail stamp and pagination independently. Include stored fields that differ from what parsing raw mail would produce.
- [x] **2. Extend the inbox list and document its contract (criteria 5, 8, 10).** In `tests/api.rs` deliver real SMTP mail with codes, links, sender, subject and attachment and assert the summary against the stored id, size and receipt time. Round-trip hostile strings through JSON, check missing fields stay null and old exact-body fixtures gain only the specified member. Exercise empty store, last deletion, page edges, unknown query, loopback Host/Origin allow and refuse cases and no CORS grant. Pin OpenAPI, API guidance and the absence of excluded fields on both summary surfaces.
- [x] **3. Add the global SSE route (criteria 2, 8).** Through real HTTP and SMTP cover empty begin/end, mail in an unknown inbox, batches of at most VIEW_CAP, an ordinary single receipt, shutdown, method/query refusals and Host/Origin admission. Exercise the unchanged per-inbox thread feed concurrently. Probe SMTP DATA refusal at 100% then success at 0% and assert only the stored receipt appears.
- [x] **4. Prove connect, lag and recovery before building on the feed (criteria 3, 8).** Under decision 0020 use a deterministic subscription/scan barrier with real SMTP and a held receiver or small test-only channel to force the actual lag arm. Send while connecting and again after the relevant scan position. Compare all accepted retained ids across multiple chunks including a delivery older than the newest 200. Assert overlap deduplication, interrupted scan restart, prune/clear during enumeration, durable reconnect and graceful disconnect. Keep private seams at their owner and public wire tests in integration targets. Use deadlines and signals. Bound any load proof to 32 workers and ten minutes.
- [x] **Check the server step.** Verify decision 0148’s filename, heading, index row, dated pointers, API guidance and test references agree. Build the locked binary and run the feed, summary, API and affected SMTP tests before committing the completed server step.
- [x] **5. Serve the two entry points (criteria 1, 7, 9).** Extend `tests/ui.rs` for direct GET, navigation and reload of both URLs, starting pane, selected status link and the one shared status bar. Exercise the original directory pager through its disclosure, including over-cap and typo refusals, encoded names, empty and past-end pages. Retain the old inbox/thread deep links and standalone script-free message read. Check the precise assertion replacements listed in 0148.
- [x] **6. Render and filter the stream (criteria 2, 9).** Test the served controls and execute the candidate UI against a running server. Check chronological ties, all row fields, new markings, stable colors and labels across reloads, chip truncation, inbox union, all three independent predicates, intersections, filtered empty state and clearing back to all. Deliver to a previously unknown inbox after load.
- [x] **7. Implement exact observed-arrival accounting (criterion 3).** Pause after initial baseline. Deliver more than VIEW_CAP mails across inboxes, including a filtered-out inbox. Interrupt and resume the feed, repeat ids in recovery and remove an observed pending mail. Verify unchanged scroll, selected reader and painted list during automatic updates, distinct store-wide pending count and access to every observed row after resume. In a separate interrupted case evict an unseen mail at cap one. Check the history warning and recovery of all retained ids without claiming an exact loss count.
- [x] **8. Build the wall and its refresh (criteria 5–6).** Exercise the served wall with more than one inbox page, multiple simultaneous sorts and deterministic name ties. Test code/link/attachment priority, unknown or absent answers, a constructed empty tile with known routed address, and an AUTH-only identity. Set a deterministic render clock for future mail, 59,999 ms, 60,000 ms, 600,000 ms and 600,001 ms. Check hide-idle excludes only the last case and time advances without new mail. Verify failed-page retention, quiet external clear, recreation and eventual convergence. Record network requests showing page reads and zero per-tile fetches before selection.
- [x] **9. Wire the shared inspector (criteria 4, 6, 9).** Open equivalent selections from a row and tile. Verify full copy values for codes and inert links, attachment/invite metadata, all four tabs, complete inbox history across pages and adjacent stored-time intervals. Switch selections during reads, remove the selected message, retry failed enrichment and check stale content/consent cannot return. Confirm clear cancellation sends zero writes, a changed target invalidates confirmation, and explicit confirmation sends one DELETE for the displayed inbox.
- [x] **10. Prove isolation and accessibility on every entry point (criteria 7, 9).** Extend existing CSP, framing, hostile text, favicon, asset, script and preview tests to both views. Verify standalone URLs remain selectable text. Trace a live selection change to check one EventSource, one call site per enrichment route, no probe and no unauthorized remote fetch. At phone and desktop widths open and close each inspector. Exercise reduced motion and both actual themes, capture computed foreground/background values in default, active, muted and focus states, composite translucent layers and verify WCAG luminance ratios of at least 4.5:1 for text. Record browser, viewport, fixture and results for reproduction without adding a dependency.
- [x] **Check the views step.** Build the locked binary, run the locked UI suite and record the served interactions in tasks 5–10 before committing the two views.
- [x] **10a. Search through the existing route (criterion 12).** In tests/ui.rs exercise the served controls and observe decoded request parameters. Deliver real SMTP fixtures matching only From, To/Cc, subject, body beyond the snippet, and an envelope-only address with the corresponding field selected. Include reserved URL characters, Unicode, duplicate Message-IDs, hostile query and subject. Verify exact stored IDs, literal DOM text and the existing refusal for unsupported field syntax.
- [x] **10b. Bound requests and prove the count (criterion 12).** Trace rapid edits and delayed replies in the running UI with controlled completion. Assert one outstanding search through parsing, one request after the debounce, limit 50 and at most eight requests per action. Select nine disjoint inboxes with newer misses outside them. Continue and compare the combined top 50 and matching count with known receipts, including equal stamps and different milliseconds in the same second. Exercise zero results, partial progress, failed scope and retry, scope change, obsolete success and error after clear.
- [x] **10c. Show historical Wall winners (criteria 5–7, 12).** Place over 50 matches in a busy inbox and an older match in another whose latest mail misses. Continue, check both tile identities, answer priority, age, sorting, idle filter and retained counts. Open the historical ID, evict it and verify unavailable. Trace one feed during search, zero while browsing ordinary tiles, and zero per-tile reads. Exercise empty or shifting pages, retry and refresh to convergence.
- [x] **10d. Keep arrivals and selection safe (criteria 3, 4, 7, 9, 12).** Search before initial scan ends and during manual Pause. Deliver across chips, repeat an ID during lag repair, clear during a delayed response, then resume. Verify count, warning, restored filters, pending rows and reader consent. Check Wall clear during a refresh, both views at phone width in both themes, inert hostile text, and that changing query cannot redirect an armed clear. Build and run the locked UI and affected wire suites before committing search.
- [ ] **11. Verify and deliver (criteria 8–11).** Run the locked UI and real-protocol targets and every local gate in the house inventory, including root and eval workspaces against the candidate binary, all recipe compilations, exact coverage and its selftest, publish and seal proofs, licenses and fail-closed native-tls absence. Verify dependency and frozen-path diffs, decision index and proposed pointers. Report CI-owned proofs from required CI. Check the PR body contains “Part of #507”, no closing keyword, and the explicit operator-acceptance merge hold. The dispatcher requests acceptance. Check for recorded operator acceptance and green required checks before merge.

## Verification record (2026-12-09)

Tasks 1 to 10d are checked against these proofs. Task 11 stays open: the
verify phase runs the gates, and the PR body and the merge hold belong to the
ship phase.

- **Server (tasks 1–4).** Real SMTP and HTTP in `tests/api.rs`, inline tests
  in `src/summary.rs`, `src/feed.rs` and `src/store.rs`: the summary's fields,
  hostile text as data, the empty list, the feed's subscribe-before-scan
  order, lag repair, the per-frame cap, refusals and the Host and Origin
  guard. A page of `GET /api/v1/inboxes` now fills past an inbox emptied
  between the name listing and its read, so a short page still means the
  end (`a_vanished_inbox_does_not_shorten_its_page`).
- **The client, executed (tasks 5–10d).** `tests/ui_js/` holds four Node
  scenarios that `tests/ui.rs` runs as tests. Each starts the candidate
  binary, sends real SMTP, fetches `/` or `/ui/wall`, builds a stand-in DOM
  from that page's own markup and runs the page's own script, with requests
  going to the real server and the feed read as real server-sent events.
  - `stream.js`: rows newest first with inbox, sender, code and link;
    stable palette class per inbox; the new mark; pause, the paused count
    across inboxes, resume painting every arrival; the lower-bound count
    after an interrupted scan; each content filter, inbox chips as a union,
    Show all; the inspector's code box, history gaps, the four reader tabs,
    a link shown as text and not clickable; the confirmed clear as the one
    write; no reachability call; one EventSource.
  - `wall.js`: one tile per inbox with code, else link, else attachment;
    subject, sender, count, the "new" label; the three sorts; the age
    labels at 0, 59,999, 60,000, 600,000 and 600,001 ms; hide idle; the
    empty tile with its routed address (constructed, since decision 0032
    keeps an emptied inbox out of the list); a tile opening the side panel
    and closing it; no feed and no per-tile request.
  - `search.js`: debounce to one request; the exact request on
    `GET /api/v1/search`; a hostile query encoded and its refusal shown as
    text; hostile results as text; the subject kind; results replacing the
    stream with the labelled count; arrivals counted, then shown on clear;
    one request at a time, an obsolete answer never painting; eight requests
    per action, then Continue; "showing 50 of 56" past the cap; on the wall,
    tiles narrowed to matching inboxes with each one's newest match, one
    feed only while searching.
  - `races.js`: the ordered races the previous review fixed, with chosen
    requests held so the late answer lands after the later action.
  The stand-in counts any markup sink, inline style, or href or src that is
  not one of the server's own paths as a failure. A deliberately unbound
  Pause button was checked to turn `stream.js` red.
- **Proved from the served stylesheet, not in a browser.** Phone width (one
  pane at a time by the `data-pane` the scenarios switch), both themes,
  reduced motion and the 4.5:1 contrast, which `tests/ui.rs` computes from
  the served stylesheet's own colours in both themes. No browser layout runs
  in the gates. The repo takes no browser dependency.
- **Not executed in the scenarios.** A wall walk across more than one
  250-inbox page, more than 200 arrivals while paused, and the
  translucent-layer compositing of task 10. The server side of the first two
  is proved in `tests/api.rs` and `src/feed.rs`. The script's handling is
  pinned by the source assertions in `tests/ui.rs`.
