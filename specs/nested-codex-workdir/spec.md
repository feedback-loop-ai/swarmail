# Let nested Codex start in the trial work directory

In the December 1 reproduction for #404, brokkr 0.15.2 launched Codex 0.166.0 in the private trial directory. Codex exited before producing tokens because the directory lacked a repository. Setting project trust to trusted still failed. Initializing an empty repository in the same directory let the same command report input and output tokens.

When an admitted `agent-codex --via-brokkr` launch reaches driver setup, the wrapper must prepare that agent's existing private work directory as a fresh Git worktree. The trial already put its prompt there. Empty describes the repository history and index. The prompt and subsequent seat files belong in the worktree as untracked files.

This repairs an implementation prerequisite within the accepted launch, privacy and settlement contracts. The driver owns the CLI arguments, the selection pins the sandbox, and the coordinator owns the score and session accounting. [Driver contract](../../docs/decisions/0119-eval-brokkr-recipe.md) · [Eval privacy](../../docs/decisions/0075-eval-privacy.md) · [Paid admission](../../docs/decisions/0137-paid-baseline.md)

## Acceptance Criteria

1. At entry to the nested Codex driver, Git identifies the canonical driver cwd as the top level of a non-bare worktree. HEAD is unborn, there are no refs or tracked paths, and the prompt bytes match the original goal. The driver's start message names that same directory and carries the original goal.
2. Setup runs only after admission. Only a fixed system Git can run, with an isolated environment, disabled global and system config, empty templates and closed launch-report access. A decoy Git beside the pinned CLI or on caller PATH, caller Git directory/config redirects and host template markers have no effect.
3. An existing .git entry of any kind is a collision. A collision, inability to prepare the private metadata directory, unavailable Git, or unsuccessful Git process terminates setup before driver entry. The wrapper exits 2 with the finite diagnostic `driver_workdir_init_failed`. Its enabled launch pipe carries exactly `unstarted\n`. The coordinator applies its existing unscored `harness_error` / `agent_unstarted` settlement. No session receipt or token count is attributed to that agent.
4. Direct Codex retains its skip-repository-check invocation. Both routes for Claude and dsh and direct Codex launch without creating Git metadata. Nested Codex retains its pinned sandbox, untrusted project override, disabled web search, driver arguments, launch grant and session-final usage accounting.
5. The nested Codex section of `evals/wrappers.md` identifies the private empty repository, the system Git prerequisite and the prelaunch failure. It states that the pinned Codex executable needs `codex-code-mode-host` beside it or the session writes no result. All new regression proofs run offline with synthetic credentials.
