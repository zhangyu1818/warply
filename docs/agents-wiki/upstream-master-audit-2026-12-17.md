# Upstream Master Audit — 2026-12-17

Incremental audit for `583ffb44e..upstream/master` (`25b59bbc8`, 8 commits). The previous audit is `upstream-master-audit-2026-12-16.md`.

## Summary

One commit in the range is ported in part and seven are rejected. The port is one file of `592f7af1c`, `crates/warp_core/src/sync_queue.rs`: `SyncQueue::cancel_all` and the worker's dequeue now take the task map and the active abort handle under one guard, so a task queued behind the one being aborted can no longer be dequeued and run after `cancel_all` has passed. The 28 added and 14 removed lines are upstream's.

Of the 34 paths the eight commits touch, 3 exist in this fork: `crates/warp_cli/src/lib.rs`, `crates/warp_core/src/sync_queue.rs`, and `crates/warp_features/src/lib.rs`. Only the second is ported. 26 of the 34 are under `app/src/`, 25 of them in the removed `app/src/ai/agent_sdk/`. No commit changes a manifest, the lockfile, the toolchain, a script, or a workflow, and no commit is empty.

The upstream tip was `25b59bbc8` when the cycle began, when the port's suite ran, and when it was re-checked before the merge.

## Commit-by-Commit

### `87b471dd7` [APP-6796] Restore Claude Code reasoning through ACP (#17211) — rejected

The agent SDK's ACP harness has a per-harness table that says whether a model and a reasoning level are configured through ACP or through the harness's own configuration. The commit moves Claude's `reasoning` entry from `Unsupported` to `Acp`, so a run that names a reasoning level is no longer rejected before the adapter's advertised settings are read, and renames the test to match.

Both paths are fork-absent, under `app/src/ai/agent_sdk/driver/harness/acp/` (`mod.rs` and `model_config_tests.rs`). `ModelConfigMethods`, `ConfigMethod`, `HarnessModelConfig`, `acp_setting_id`, `model_config_methods`, and `requested_settings` have no occurrence in the fork's code. This fork's ACP client has no such table: after `session/new` returns it applies the user's default options that the adapter advertises, one `SetSessionConfigOptionRequest` each (`default_config_options_to_apply` in `app/src/ai/acp/model.rs`). Nothing here rejects a Claude reasoning level before the adapter is asked.

The commit does not classify the session updates of an adapter, so the rule that made `112103428` and `9e57f4f6a` port candidates (2026-12-10) does not reach it.

### `8eaa8d44e` Use PowerShell syntax for setup CI commands (#17210) — rejected

The driver's `run_shell_commands` sets `CI=true` around a third-party harness's setup commands. `export CI=true` is not valid in a PowerShell session, so the commit picks the syntax from the active shell (`$env:CI = 'true'` and `Remove-Item Env:CI` for PowerShell) and adds a test that runs on Windows only.

All four paths are fork-absent, under `app/src/ai/agent_sdk/driver/`: `environment.rs`, `terminal.rs`, `mcp_startup_tests.rs`, and the new `powershell_setup_tests.rs`. `run_shell_commands`, `active_shell_type`, `mcp_startup_tests`, and `powershell_setup_tests` have no occurrence in the fork's code. The driver is part of the removed agent SDK.

### `592f7af1c` [REMOTE-3931] Harden verified commit rulesets, base ancestry, and uploads (#17208) — partial port (`2038828a8`)

The commit's subject is the agent SDK's `publish-verified-commit` command: `--rewrite-stack` no longer requires a `factory/` branch prefix, repo-wide rulesets are judged by an allowlist of rule types, `--base` and `--merge-pr` accept a base branch that moved ahead, and object uploads inline small text blobs. Four of its five paths are that publisher, under `app/src/ai/agent_sdk/` (`verified_commit.rs`, `verified_commit/stack.rs`, `verified_commit/stack_tests.rs`, and `verified_commit_tests.rs`). This fork's `warp_cli::Command` has three variants (`Worker`, `DumpSettingsSchema`, `Completions`); `PublishVerifiedCommit` was never carried. `rewrite_stack`, `merge_pr`, `verified_commit`, `verified_bot_author`, `branchProtectionRule`, `refUpdateRule`, `write_objects`, and `required_signatures` have no occurrence in the fork's code. The stack was rejected before with `3fbcf134e` (2026-12-16), `c319dcefc` and `e4b198b69` (2026-12-14), and `0f2224c2b` (2026-12-12).

The fifth path is `crates/warp_core/src/sync_queue.rs`. The commit's description does not mention it, and the publisher does not use `SyncQueue`. The hunk is read from the diff.

Before the port, the fork's `cancel_all` and `process_queue` were the same code as upstream's: the fork's file differed from upstream's parent in its import block, the `cfg(target_arch = "wasm32")` associated type, and two doc comments, none of them in these two functions. The race is this:

- `cancel_all` took the active abort handle and aborted the task, then cleared `task_map`.
- `process_queue` removed the next task from `task_map`, and registered the new abort handle in a later step.
- The abort wakes the worker. Between the abort and the clear, the worker could take the next queued id from the channel, find its task still in the map, remove it, and register its abort handle after `cancel_all` had taken the old one. The clear then found nothing to drop, and the task ran and delivered its result although every task had been cancelled.

After the port, `process_queue` removes a dequeued task and registers its abort handle under one `task_map` guard. `cancel_all` takes the pending tasks and the active handle under that guard, drops the pending tasks outside it, and then aborts the active task. Either `cancel_all` finds the handle of a task the worker just dequeued and aborts it, or the worker finds the map empty and skips the id.

The queue is live in this fork for code review: `SyncQueue<FileInvalidationTask>` in `app/src/code_review/code_review_view.rs` is created with `new_streaming`, and `cancel_all` is called when the active repository changes (`update_current_repo`), when a full invalidation is queued (`queue_full_invalidation`), and when the view closes (`on_close`).

Application. The hunk is upstream's exact patch for the path, `git diff 592f7af1c^ 592f7af1c -- crates/warp_core/src/sync_queue.rs`, applied with `git apply --3way`, cleanly and without conflicts. All 42 changed lines are kept, byte for byte: the `+`/`-` lines of the fork's commit compare equal to the upstream hunk's. The fork's file differs from upstream's by the same 25 lines as before the port. Nothing of the hunk is omitted.

Tests. Upstream's commit adds no test for this file, and none is added here. The window is an interleaving of the thread that calls `cancel_all` with the worker thread, which a test can hit only by chance. `cancel_all_cancels_running_and_queued_tasks` does assert the outcome the race breaks (the queued task's receiver resolves to an error), after a 50 ms sleep that lets the worker start. It and `streaming_cancel_all_clears_queued_tasks` pass with the change. The race was not reproduced here; the fork's exposure is established by the code being the same as upstream's.

### `ba34fe657` [REMOTE-3931] Support flexible commit counts, merge originals, and branching stacks in rewrite-stack (#17209) — rejected

The same publisher: `--rewrite-stack` lists the original commits with `git rev-list`, accepts merge commits among them, and takes an optional `base_branch` per layer, so sibling PRs stacked on one parent rewrite together. Three of the four paths are fork-absent (`verified_commit/stack.rs`, `verified_commit/stack_tests.rs`, and `crates/warp_cli/src/lib_tests.rs`). The fourth, `crates/warp_cli/src/lib.rs`, is edited only in the doc comment of the `rewrite_stack` argument of `PublishVerifiedCommit`. `original_range` has one occurrence in the fork's code, a local of the editor in `app/src/code/editor/view.rs` that is unrelated to the publisher's function of that name.

### `8f301f5ff` Wait for Windows ACP to exit before interrupting (#17215) — rejected

On Windows the driver could send Ctrl-C while the ACP bridge's PowerShell pipeline was still shutting down, and the exit code made a completed run look failed. The commit adds `GracefulExitStrategy` to the exit-escalation ladder. For the ACP harness it closes the connection and waits for the terminal command to finish or for the 15-second budget to expire, then sends one Ctrl-C.

All five paths are fork-absent: `app/src/ai/agent_sdk/driver.rs` and, under `driver/harness/`, `acp/mod.rs`, `exit_escalation.rs`, `exit_escalation_tests.rs`, and `mod.rs`. `ExitEscalation`, `GracefulExitStrategy`, `exit_escalation`, and `AcpHarnessRunner` have no occurrence in the fork's code. The new strategy is chosen under `cfg!(windows)`; on other platforms the ladder is what it was. The harness client belongs to the removed agent SDK, and this fork's ACP client owns its own connection.

### `937386c47` Fail hosted ACP turns after 15 minutes without progress (#17216) — rejected

The harness client's turn driver gets a progress watchdog. A hosted ACP turn that makes no progress for 15 minutes ends with `AgentDriverError::AcpTurnTimedOut`; real progress resets the timer, an unfinished tool call pauses it, and a retry notice does not reset it. `AcpTurnMapper::has_unfinished_tool_calls` is added for the pause.

All eight paths are fork-absent, under `app/src/ai/agent_sdk/`: `driver.rs`, `driver/error_classification.rs` and its tests, `driver/harness/acp/mapping.rs`, `mod.rs`, `turn_driver.rs` and its tests, and `driver/harness/mod.rs`. `AcpTurnMapper`, `TurnDriver`, `TurnState`, `AcpTurnTimedOut`, `AgentDriverError`, `AgentTaskState`, `PlatformErrorCode`, `sandbox_deadline`, and `has_unfinished_tool_calls` have no occurrence in the fork's code.

Upstream gates the watchdog to hosted runs itself: `watch_progress: self.task_id.is_some() && sandbox_deadline().is_some()`, a server task id and a server-sent sandbox deadline. Its description says PTY runs and local runs are unchanged. This fork has no source for either value, so by upstream's own condition no run here would start the timer. The `mapping.rs` hunk adds a predicate for the watchdog; it does not classify the session updates of an adapter.

### `64d2f7502` [REMOTE-3931] Ignore proven merged/former base ancestors in rewrite-stack (#17223) — rejected

The same publisher again: `--rewrite-stack` skips the bot-only check for commits that GitHub's PR metadata proves came from a former base branch that was squash-merged. Three of the five paths are fork-absent (`verified_commit.rs`, `verified_commit/stack.rs`, and `verified_commit/stack_tests.rs`), and so is `crates/warp_cli/src/lib_tests.rs`. `crates/warp_cli/src/lib.rs` is edited only in the same doc comment, and the test asserts a help marker of the command this fork does not have. `BaseRefForcePushedEvent`, `rewrite_stack`, and `verified_commit` have no occurrence in the fork's code.

### `25b59bbc8` Load server-resolved Factory import skills at the applied commit (#17214) — rejected

A Factory import can select skills from a source the customer hosts. warp-server resolves them and sends one reference per import in a new `ExecutionConfiguration.factorySkillReferences` field, behind a new `FactoryImportedSkillReferences` flag that is off by default; the agent SDK loads each reference at the commit the Factory applied.

Of the 14 paths, 13 are fork-absent: eight under `app/src/ai/agent_sdk/`, `app/src/server/server_api/ai.rs`, `crates/ai/src/skills/references.rs`, two under `crates/graphql/`, and the GraphQL schema. The fourteenth, `crates/warp_features/src/lib.rs`, gains the flag. `FactoryImportedSkillReferences`, `factorySkillReferences`, `skill_references`, `ExecutionConfiguration`, `pinned_sha`, `FactoryDeferredRepositories`, and `SessionLifecycleEvents` have no occurrence in the fork's code; the hunk inserts after `FactoryDeferredRepositories`, which this fork never carried. Skills belong to the ACP agent process here, and the flag would have no reader.

## Known Gaps

- New, from this cycle: upstream added no test for the `sync_queue.rs` change and neither does this fork. The window is an interleaving of two threads. `cancel_all_cancels_running_and_queued_tasks` asserts the outcome the race breaks, after a 50 ms sleep, so it can fail on the code before the port but only by chance. The race was not reproduced here.
- From the 2026-12-16 cycle, unchanged: `BlockList::insert_restored_block` and `BlockList::create_restored_command_block` are `pub` and have no caller in this fork. An upstream change confined to them (`51c1d3a1d`, `5bc220b85`) has no runtime effect here until a caller is ported.
- From the 2026-12-16 cycle, unchanged: `app/src/ai/blocklist/hooks/prompt.rs` differs from upstream's by the native-wait pieces listed in that audit, and this fork's `PromptDecision::Halted` is a tuple variant where upstream's carries the ticket and a reason. A later upstream hunk in `prepare_turn`, `prompt_dispatch`, or `PromptOutcome` conflicts on those lines.
- Unchanged from 2026-12-15: this fork's lock pins `chacha20` 0.10.2 where upstream's pins the yanked 0.10.0.
- Unchanged from 2026-12-14: `set_edit_buffer_text_for_test` on `QueuedPromptsPanelView` is never used.
- Unchanged from 2026-12-14: this fork carries 11 of the 40 tests of upstream's `queued_prompts_tests.rs`. Eleven of the 29 missing tests exercise behavior this fork keeps and need two test helpers.
- Unchanged from 2026-12-10: pi-acp's other non-model chunks that carry no `_meta` are rendered as agent output, the two Pi drops are keyed on the registry id `pi-acp`, and an extension failure that pi-acp tags as a notification with level `error` is dropped with the rest.
- Unchanged: a test-only build (`cargo nextest run -p warp`) reports `unused dependency embed_plist` for the `warp` manifest. It is a false positive of Cargo's `unused_dependencies` lint: the only user is the `warply` binary, which has `test = false`, so a test build never compiles it. `cargo build -p warp --all-targets` reports nothing.
- Unchanged: `clippy::collapsible_if` fires about 770 times across 274 files, because the edition-2024 port did not take `abea51cd1`'s let-chain collapse.
- Unchanged: `block v0.1.6` is reported by Cargo as rejected by a future Rust version.
- Unchanged warnings: `TerminalView::has_queued_command_in_flight` in `app/src/terminal/view.rs` is never used, because its one upstream caller is the read-only shared-session viewer, which this fork removed. The other 44 sites are 34 dead-code and unused-binding sites in `warp`, 1 in `ai`, 1 in `remote_server`, and the 8 `unsafe_op_in_unsafe_fn` in `warpui`; none sits in a file this cycle touches. 20 of them are the unused bindings of one destructuring in `app/src/terminal/input/slash_commands/mod.rs`. There is also the linker note about the oversized `__eh_frame` section of the `warply` binary.
- Unchanged and not a defect: `script/install_cargo_binstall` lists one Windows and two Linux cargo-binstall archives with their SHA-256 pins. Nothing in this fork runs on those platforms.
- Unchanged: nextest reports `LEAK` when a test's stdout and stderr are still open 100 ms after the test process has exited, and counts such a test as passed. None was reported this cycle.
- Unchanged: `test_open_slash_command_clears_buffer_on_success` and `test_open_slash_command_expands_tilde` create `$TMPDIR/test_file.txt` and `~/warp_tilde_test_file.txt`, so two `warp` suites running at the same time on one machine make each other fail. Neither fails in a single-suite run.

## Restored-Surface Scans

The three `AGENTS.md` scans, run as content deltas between `main` and this cycle's code commit (`2038828a8`) with `git grep` under `bash` (ref and line number ignored): all three are identical to `main` (248, 7, and 16 hits). Both sides are commit objects. The negative control holds: `v2026.12.05` against `main` reports `scan1: DELTA base=228 head=248`. The skill's literal `rg` commands give 254, 7, and 16, the same as on 2026-12-16.

The port adds no `cfg(windows)` or `cfg(not(windows))` line.

## Verification

All cargo commands ran on Rust 1.100.1 with `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_INCREMENTAL=0`, and `--locked`, from a clean `target/`. The suite is the per-port sequence of the skill: fmt, `cargo metadata --locked`, `cargo check -p warp --all-targets`, `cargo check --workspace --all-targets`, the `warp_core` `sync_queue` filter for the crate the port touches, the skill's focused suite, the full `warp` suite with `--no-fail-fast`, `cargo build -p warp --all-targets`, and `script/lint_shellcheck`. It ran on the tree of the only code commit of the cycle (`2038828a8`), checked against the committed file before the commit.

| Port | check `-p warp` | check workspace | `warp_core` | focused | `warp` full | build |
| --- | --- | --- | --- | --- | --- | --- |
| `592f7af1c` | 118 s | 78 s | 8 | 162 | 3285 | 4 s |

Every step passed. The full-suite count is passed tests; the run also skips 3. `cargo fmt -- --check` took 6 s.

On the same tree:

- `cargo build -p warp --all-targets --message-format short` — passed. No `unused_dependencies` warning in this build.
- `script/lint_shellcheck` — passed under ShellCheck 0.11.0 (empty output, exit 0).
- The warning site list is the same 45 as on 2026-12-16 in both checks, at the same positions: 35 in `app/`, 1 in `crates/ai`, 1 in `crates/remote_server`, and 8 `unsafe_op_in_unsafe_fn` in `warpui`. No step reported an error.
- The full suite and the two filtered runs reported no `FAIL`, `LEAK`, timeout, or signal.
- `target/` was 6 GiB at the end and `cargo clean` removed 5.6 GiB. The data volume had 25 GiB free when the suite began and 24 GiB right after the clean.

The integration tests were not run; they need the GUI harness, which cannot run in a headless session. This cycle does not touch them.

## Tag

`v2026.12.17` on `main` via `merge/upstream-2026-12-17` merged with `--no-ff`; `cargo clean` runs after the push.
