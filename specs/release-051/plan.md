# Release preparation plan

## Technical context and research

The December 8 intake approves one patch on main. The checkout began at a175b05c, equal to origin/main. The first-parent history of origin/main contains v0.1.0 through v0.5.0. The v0.5.0 preparation commit ee31cf1e (#371) records a refresh after main advanced during preparation. CONTRIBUTING.md assigns the signed tag to release time and uses the versioned notes as GitHub Release text. The local intake result and merge records supply the issue framing here. The live issue and PR bodies were unavailable to this seat.

Adopt simplicity’s single release note, finite pin review and existing tests. Adopt robustness’s two comparisons. Compare the candidate to its main base to isolate preparation edits, then compare the previous tag to the candidate to explain the release. Reviewing both costs a second diff but catches dependency churn that belongs to neither preparation nor its description. On bridge reachability, use simplicity’s source evidence: src/stdio.rs parses JSON locally before forwarding. Describing forwarding alone would conceal exposure of the bridge process. Keep robustness’s HTTP-specific account of the regression. Reject an expanded crash, webhook, concurrency or certificate test matrix for a metadata change. That trades a fresh release-specific exercise of those paths for the existing protocol suites and exact coverage gate. Additional parser guards would change the input contract and duplicate the fixed dependency.

## Project structure, data model and contracts

The released version has one value across Cargo.toml, the swarmail stanza of Cargo.lock, charts/swarmail/Chart.yaml (three fields), clients/playwright/package.json and clients/pytest/pyproject.toml. Review the existing tag guard and client version tests under decisions 0051 and 0113. MCP initialize already derives the server version from Cargo. No stored data migration or server code change is needed.

Classify tracked version references in context. Update both labels in docs/index.html, the versioned guidance in docs/guide/{kubernetes,quickstart,mcp}.md and any additional current pins found. Add a short release reference to src/static/llms.txt, which contains no literal old version. Preserve receipt examples, the OpenAPI document’s own version, foreign packages such as heck, and dates and versions in earlier releases.

Write docs/releases/v0.5.1.md and append to docs/releases/v0.5.0.md. For the new notes, map every first-parent merge since ee31cf1e to a reader-facing paragraph, using file diffs to resolve mixed commits. Keep that working inventory out of the shipped files. The initial comparison yields:

- Product changes are in the parser lock, console assets and preview handler. Check the preview’s bounded raster image handling and per-message remote-content choice against 0135. Loading remote content contacts external hosts from the reader’s browser. For #398, the affected URL parsing route was unreachable at Swarmail’s restricted callers. Check both security updates against the actual lockfiles.
- Socket, deadline and parse-admission tests became more reliable. The changes under src/lib.rs and src/store.rs are in test modules. CI began auditing both lockfiles. Delivery recipes and model assignments changed independently.
- Eval changes include paid-run execution and token accounting, the reference matrix, trial cleanup, redacted transcripts, nested driver updates and client receipts. Comparison work includes operation latency, best available waits, parallel reference suites, retention and cleanup proofs, the v4 freeze and collection bounds. The root ring addition is a bench dev-dependency already on main. Cite the published GLM baseline, December 6 v4 and December 7 v3 collections and the limited comparison quoted on the landing page and README. Review any later merges before settling the notes.
- Newly accepted records are 0135 (preview), 0136 (token reference), 0137 (paid baseline with amendment), 0140 (Inspector evidence), 0141 (delivery recipe), 0143 (trial transcripts), 0144 (fourth client), 0145 (nested session locators) and 0146 (published comparison). Current proposals are 0131 (agent deliverability), 0138 (nested usage) and 0142 (evidence across the Codex pin change). Read the dated rulings on older records, including 0075, 0119 and 0132 and the roster addenda. Reconcile this inventory with the final decision headers and index.

## Constitution check and quickstart

Inspect the production diff for 0001–0003 and 0005. The bounded read-time check for preview images under 0135 preserves extraction at ingest. Apply the complete [house gate inventory](../../docs/house-rules.md#gates--part-of-every-change) and the additional chart and packaging checks in tasks.md to the final candidate. Do not add a dependency, change CI or introduce another regression test for behavior already covered.

For a reproducible review, start with these read-only commands:

```sh
git log --first-parent --decorate --oneline origin/main
git log --first-parent --oneline v0.5.0..HEAD
git diff --stat v0.5.0..HEAD
git grep -n -F '0.5.0'
git diff origin/main...HEAD -- Cargo.toml Cargo.lock evals/Cargo.lock
```

Record the exact integrated main SHA before using it as the preparation baseline. The usage example in the notes can name the versioned image subject to publication. Keep the executable quickstart on :main.

## Risks

- An advancing main can invalidate the inventory or the candidate’s proofs. Reconcile newly merged paths and decisions, refresh provenance and repeat verification on the integrated tree.
- A global substitution would rewrite recorded observations. Review all residual hits and compare the old notes to the same-length prefix of the new file byte for byte.
- A parse rejection alone would miss the availability guarantee. Use #497’s existing assertions for HTTP 400, JSON-RPC error -32700 with null id, followed by HTTP 200 on ping. Establish bridge scope by source inspection.
- Tag and chart jobs can fail independently. Describe image availability only after the image job succeeds and chart availability only after its image preflight and push succeed. A packaging dry run is evidence of package validity. Publication remains the operator’s handoff.
