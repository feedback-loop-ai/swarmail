# Prepare the minor release on main

## Technical context and research

The supplied issue is the intake framing because this checkout has no .brokkr/state/tasks directory. At design time HEAD and origin/main both point to a835e069. Main’s first-parent history includes v0.1.0 through v0.5.1. The v0.5.1 preparation at 44bbe56a, its spec, the two preceding sets of release notes and CONTRIBUTING.md establish the procedure. The GitHub Release uses the versioned notes as its text.

Adopt simplicity’s finite search of tracked pins and its use of existing tests. Adopt robustness’s two comparisons. Inspect the diff from integrated main to isolate preparation edits, then inspect each merge since v0.5.1 to explain the release. Repeat both comparisons when main advances. The extra review catches mixed commits and avoids crediting #510 before its tests land.

Use robustness’s precise limits on delivery, retention and search in the release notes. Choose simplicity’s test scope for preparation. Repeating crash, chaos, certificate and webhook experiments would supply fresh failure observations at the cost of shared-host load and no additional proof of which version a newcomer installs. Existing real-protocol suites cover those paths. Decline a version generator and an automatic fallback to :main. Manual pin review recurs each release, and the pinned quickstart must wait for publication. A fallback would silently select a different revision.

## Project structure, data model and contracts

Search tracked files before editing. Update Cargo.toml, the swarmail version in Cargo.lock, charts/swarmail/Chart.yaml and clients/{playwright/package.json,pytest/pyproject.toml}. Check both version labels in docs/index.html, docs/guide/{kubernetes,quickstart,mcp}.md and the served src/static/llms.txt. The last currently contains no release literal. Preserve independent package and schema versions, advisory history, prior specs and published evidence.

Update the first Docker commands in README.md, docs/guide/{quickstart,overview,compat-shims}.md, docs/agents/setup.md and both command representations in docs/index.html. Preserve the named volume, agent loopback binds and compatibility listener options. Label the checkout install in the README and Kubernetes guide as the continuous build. The chart test extracts the flags from the README’s executable Helm line. Decision 0051 governs joint releases, cleanup and pull policy. The v0.5.1 spec’s rolling quickstart was specific to that cut. The records inspected supply no standing requirement for a rolling first command.

Write docs/releases/v0.6.0.md for a reader upgrading from v0.5.1. Start with #509. Use the existing routes and their tests to describe the directory disclosure and deep links. Feed scans bracket batches of up to 200 rows with begin and end. Each connection collects retained IDs. At most two blocking walks run at once, and a disconnected walk can occupy its slot until completion. Display fields are truncated, identity and JSON escaping affect encoded size, and a paused browser retains observations. A reconnect cannot recover already removed, unseen mail. The wall compares stored receipt time and ID within each inbox every two seconds. Search reuses the Mailpit search envelope over stored material. Extracted arrays have no dedicated predicate. Each action requests up to eight pages of 50 matches, each request can scan the scope, and pages can see different moments. Wall search opens one temporary global feed for matching summaries. These projections use existing stored fields. [Console contract and costs](../../docs/decisions/0148-inbox-stream-wall.md)

Check #503’s token publication, #504’s December 8 rulings retaining the frozen comparisons on #438 and #439, #508’s scoped results page and #512’s wait for server-side inbox clearing. Describe their effects on readers and contributors. Check #510 against the test modules in evals/src/{capture,wrappers}.rs and tests/mail_compare/api_section.rs if it lands. The current range adds accepted decisions 0147 (results page, December 8) and 0148 (console, including Node, December 10). Inspect changes to 0110, 0132, 0134, 0136 and 0146 as pointers or amendments. Open proposals are 0131 (agent deliverability), 0138 (binding nested driver usage to an attempt) and 0142 (retaining evidence across a Codex version change). Refresh this list against integrated main. [Results permission](../../docs/decisions/0147-public-results.md) · [Decision index](../../docs/decisions/README.md)

Append the release-cut pointer to docs/releases/v0.5.1.md. Draft specs/release-060/pr-body.md during implementation following release-051. Align the two client manifests under 0113. Package registry publication needs separate authorization.

## Constitution check and quickstart

Start with the following comparisons, recording the exact main commit used. Before final verification re-read origin/main, merge an advance without rebasing, and repeat the comparisons, edits and proofs on the integrated candidate.

```sh
git log --first-parent --decorate --oneline origin/main
git log --oneline v0.5.1..HEAD
git diff --stat v0.5.1..HEAD
git diff origin/main...HEAD
git grep -n -F '0.5.1'
git grep -n -E 'swarmail:main|image.tag=main|helm install'
```

Apply the full house inventory to the candidate. Keep CI’s event-baseline, platform, port-80, Docker and advisory checks and the tag run’s rate proof with their prescribed owners. Record actual results. Keep local load proofs within 32 parallel workers and ten minutes, using only resources owned by the run. [Gate inventory](../../docs/house-rules.md#gates--part-of-every-change)

## Risks

- A changed main revision can invalidate both notes and proof. Recheck ancestry and classify the new diff before rerunning gates.
- A bulk replacement can rewrite the version in a measured result or advisory. Classify residual hits and compare the old notes to the edited prefix byte for byte.
- Treating a displayed receipt as permanent would mislead readers after eviction, clear or volatile restart. Check the user-facing account against 0148 and the served console tests.
- A published image can precede a failed chart push. Document each artifact’s availability separately, keep recovery with the operator under 0051 and schedule the signed tag directly after merge. Leave the continuous build discoverable during the gap.
