# Prepare the nested Codex worktree

## Technical context and research

The runner creates a private cwd per agent before launching the wrapper. In the Rust eval workspace, the nested Codex branch of `evals/src/wrappers.rs` writes config.toml and assembles the pinned arguments immediately before calling `nested_session`. That function creates the private seat and starts the driver. Its outer error channel already distinguishes a refusal before work from a session ending after work. The paired December 1 observation in the spec is the evidence for the pinned CLI prerequisite. The offline stand-in can prove what the harness supplies at driver entry.

## Design ruling

Adopt simplicity's single synchronous system Git invocation in the existing cwd. Reject shared runner initialization, an extra checkout, driver flag changes, a trust upgrade and a Git library. Each adds another owner or changes the conditions of the trial. Adopt robustness's exclusive reservation of .git over simplicity's existence check. A separate check leaves a window before creation. The existing private mkdir primitive supplies exclusivity at the cost of one directory operation and a fresh cwd for each independent test launch. A failed initialization may leave partial metadata in that trial. Existing disposal handles it. Reusing the directory would require trusting local config and refs from the previous attempt.

Use simplicity's diagnostic name and both panels' existing unstarted disposition. Document the companion executable as a packaging prerequisite. A runtime probe would add an admission rule beyond the observed workdir failure.

## Project structure and implementation

1. In the nested Codex branch alone, after pin, grant, private directory and config checks, call a private setup function immediately before nested_session. Open the validated cwd with the existing directory helper and reserve .git with make_dir (exclusive mkdirat, mode 0700). Map setup errors at this boundary. Never remove an obstruction, follow a gitfile or retry a partial initialization.
2. Resolve an executable git only in /usr/bin then /bin. Build a separate Command with absolute program, validated cwd and literal arguments `init --quiet --template= .`. Clear its environment, supply only the existing closed runtime map and set GIT_CONFIG_NOSYSTEM=1 and GIT_CONFIG_GLOBAL=/dev/null. Use null standard streams and seal the launch fd before the child can inherit it. The driver's PATH includes the pinned CLI directory and is unsuitable for Git. Wait for successful exit before entering nested_session.
3. Use the existing outer launch error for reservation, lookup, spawn, wait, signal or nonzero exit. Git output, OS paths, credentials and goal text cannot enter the diagnostic. Keep Git overrides private to its command. The only new per-agent data is disposable .git metadata. Driver start, report, row, scoring and retained usage formats keep their current contracts.
4. Extend the existing offline launch equipment in `evals/tests/wrappers_launch/{nested.rs,fake_driver.py,mod.rs}` as needed. Observe repository state at driver entry. Model independent launches with fresh private workdirs and matching prompt paths. Give collision cases a deliberately occupied workdir. Add helper-level process failures through private test inputs. Update the nested Codex operator instructions in `evals/wrappers.md`.

## Constitution check and quickstart

This wrapper-local preparation uses std and existing private filesystem and process helpers. It adds no package or license allowance. Server guarantees 0001–0005 and eval trial separation under 0115 continue to apply. Run the wrappers integration target from evals with the candidate swarmail binary and synthetic fixtures, then the house gate inventory including the separate locked eval workspace. [House gates](../../docs/house-rules.md#gates--part-of-every-change)

## Risks

- An enclosing source checkout can give a false positive. Compare canonical top levels and inspect the index, refs and unborn HEAD with system Git.
- Ambient Git settings can redirect metadata or install templates. Exercise a sibling executable, config, template and directory canaries in child-scoped environments and verify both the private repository and the untouched decoys.
- Early failure can look like a spent session. Check wrapper status, diagnostic, exact report bytes and absence of driver entry together. Use an existing file or symlink for deterministic refusal even under root.
- A missing codex-code-mode-host can still prevent a session result after repository setup succeeds. The documentation identifies the required sibling. The offline proof covers preparation and reporting and uses no paid provider.
