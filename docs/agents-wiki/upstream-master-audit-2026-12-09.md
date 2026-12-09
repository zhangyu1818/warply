# Upstream Master Audit — 2026-12-09

Incremental audit for `ab844123a..upstream/master` (`b30a48692`, 11 commits). The previous audit is `upstream-master-audit-2026-12-08.md`.

## Summary

One commit is ported: the Bash preexec state fix (`1bd8fe44b`). A prompt callback that the user appends after bootstrap used to switch `preexec` off for every later command.

Three commits are not applicable. The LRC flag promotion (`b644a4dcf`) describes a state this fork is already in. The shared-session scrollback exclusion (`4028eee1a`) adds a field whose only reader belongs to the removed cloud session-sharing surface. The Claude Code ACP system prompt (`3c6010cd9`) is written for the agent SDK's harness client, and this fork's ACP host client has no system prompt and no reopened session.

Seven commits are rejected. Five are the old agent SDK and its server, GraphQL, and managed-secrets companions: prewarmed standby credential renewal, the streamer teardown guard, shell-aware Claude launch commands, the Codex PowerShell prompt, and BYOE gateways. The sixth removes invite links from the removed Teams product, and the seventh promotes the flag of the removed app-managed cloud skills.

No commit in the range changes the lockfile or the toolchain. Two flag promotions touch `app/Cargo.toml`; neither is ported.

## Commit-by-Commit

### `1bd8fe44b` fix: preserve Bash preexec state across trailing prompt callbacks (#17098) — accepted, ported as `aec5ed79f`

Warp's Bash bootstrap installs `__bp_interactive_mode` as the last `PROMPT_COMMAND` callback. It sets `__bp_preexec_interactive_mode`, the flag that lets the DEBUG trap run `preexec` for the next command. A callback the user appends after bootstrap (`PROMPT_COMMAND+=(':')`) runs after it, and in `__bp_preexec` it reached the `__bp_in_prompt_command` branch, which cleared that flag before returning. From then on `preexec` was not run for any later command.

The prompt-callback branch now returns without touching the flag, and the subshell check that clears it moves below that branch, so it only runs for a command that is not a prompt callback.

- Cherry-picked with `git cherry-pick --no-commit`. This fork's `app/assets/bundled/bootstrap/bash.sh` is byte-identical to upstream's parent, and the result is byte-identical to upstream's file (blob `5bd2d4ae0`). No adaptation was needed.
- `crates/integration/src/test/bootstrapping.rs` auto-merged, and its changed lines are identical to upstream's. `test_bash_bootstraps_with_prompt_command_array` gains two steps: append a `:` callback, then run a command whose output is asserted.
- Not ported: `app/src/ai/blocklist/orchestration_event_streamer_tests.rs` and `app/src/server/server_api/ai_tests.rs`. Both are fork-absent (modify/delete), and each changes one line that re-spells the `SessionLifecycleEvents` flag path in a test of the stack `ab844123a` introduced, which was rejected on 2026-12-08.
- The integration test is registered in this fork (`crates/integration/src/bin/integration.rs` and `shell_integration_tests.rs`). It runs only on Bash 5.1 or later, where `PROMPT_COMMAND` is an array, and it needs the GUI integration harness, so here it is compile-verified only.
- Checked outside the repository, because this machine has Bash 3.2 only. The bootstrap's function definitions were loaded by an interactive Bash in a pseudo-terminal, with the test's `PROMPT_COMMAND` of two callbacks and a callback appended after install with a newline separator, which is how a trailing callback is added where `PROMPT_COMMAND` is a string (Bash before 5.1). Before the port, `preexec` runs for the `PROMPT_COMMAND+=` command and for none of the three commands after it. After the port, it runs for all four.

### `b644a4dcf` Promote LRC activity signals to Stable (#17097) — not applicable

The commit makes three changes, and this fork already has all of them. `lrc_activity_signal` is in the `default` list of `app/Cargo.toml` and is declared as a feature. The `#[cfg(feature = "lrc_activity_signal")]` bridge to `FeatureFlag::LrcActivitySignal` is in `app/src/lib.rs`; this fork has no `app/src/features.rs`. `PREVIEW_FLAGS` does not contain the flag. The 2026-11-15 audit recorded the same for the Preview promotion.

The warp-server rollout that the commit asks to ship first has no counterpart here. This fork's monitor (`lrc_activity.rs`) samples local process trees and reports the activity on the command's snapshot, which the ACP prompt renders (2026-08-31 audit).

### `fe7a4ccb4` Renew Warp-managed credentials during prewarmed standby (#17078) — rejected

All 23 paths are fork-absent: 18 under `app/src/ai/agent_sdk/`, 2 in `app/src/server/server_api/`, 2 in `crates/graphql/`, and the GraphQL schema.

The runtime owner is the cloud agent worker on a prewarmed sandbox. It negotiates a renewal contract through the `PrewarmedSandboxConfig` GraphQL query and renews the Git, AWS OIDC, and managed-MCP credentials that warp-server issued. `PrewarmedSandboxConfig`, `ManagedSecretValue`, and `standby_credential_renewal` have no occurrences in this fork.

### `bf6b9079f` Guard streamer teardown after terminal window closes (#16077) — rejected

Both paths are fork-absent (`app/src/ai/agent_sdk/driver.rs`, `driver_tests.rs`). The hunk is in the old agent driver's teardown, where it reaches the terminal through `terminal_driver` and unbinds the native prompt conversation on `terminal.ai_controller()`, tolerating a closed window. `TerminalDriver`, `terminal_driver`, and `unbind_native_prompt_conversation` have no occurrences in this fork.

### `4028eee1a` Exclude restored history inserted after bootstrap from shared-session scrollback (#17099) — not applicable

Two of the four paths are present (`app/src/terminal/model/block.rs`, `blocks.rs`), and the other two are not (`blocks_tests.rs`, `shared_session/mod_tests.rs`).

The commit adds `Block::restored_after_bootstrap`, set by `insert_restored_block`, and reads it in one place: `is_scrollback_block_for_shared_session`. That method has no occurrences in this fork, nor do `SharedSessionScrollbackType` and `session_sharing`. `insert_restored_block` is here, so the write side would apply and leave a field nothing reads.

The bug it fixes cannot occur here: a cloud agent's follow-up on a prewarmed sandbox re-sent the whole conversation history in the session-sharing `Initialize` message until that message exceeded the upload timeout.

### `3c6010cd9` Have Claude Code use the system prompt each ACP session is opened with (#17107) — not applicable

All six paths are fork-absent, under `app/src/ai/agent_sdk/driver/harness/acp/`.

That is the agent SDK's ACP client for cloud runs. The system prompt is composed by warp-server, the session is opened for a `TaskId` with an `Arc<ServerApi>`, and sessions are reopened through `session/resume` and `session/load`. This fork's ACP host client (`app/src/ai/acp/`) opens a session with `NewSessionRequest::new(cwd)`. It has no system prompt, no resume or load path, and does not parse `sessionCapabilities`. `system_prompt`, `systemPrompt`, and `AcpHarness` have no occurrences here, so there is no prompt that the request could carry.

### `629c874ca` Remove reusable invite links from Teams settings and client queries (#16999) — rejected

34 of the 36 paths are fork-absent, among them the four deleted GraphQL mutations, `server_api/team.rs`, `teams_page.rs`, and `settings_view/tab_menu.rs`.

The two fork-present files have no anchor for the change. `app/src/integration_testing/assertions.rs` has no `join_a_workspace`, and `app/src/settings_view/mod.rs` has neither `mod tab_menu` nor `teams_page`. `invite_link`, `invite_link_domain_restrictions`, and `TeamsInviteOption` have no occurrences in this fork.

### `0c7fc4cdd` Keep shell-aware Claude commands in the harness runner (#16904) — rejected

All 8 paths are fork-absent, under `app/src/ai/agent_sdk/`.

The change threads the sandbox's active `ShellType` through `AgentDriver::create` and the `ThirdPartyHarness` launch method so that the managed Claude Code launch command is built for that shell. `create_with_terminal_factory`, `ThirdPartyHarness`, and `ClaudeCodeHarness` have no occurrences in this fork.

### `243ab749a` Preserve multiline Codex PTY prompts in PowerShell (#17061) — rejected

Both paths are fork-absent (`app/src/ai/agent_sdk/driver/harness/codex.rs`, `codex_tests.rs`).

The change is in `codex_command`, which builds the managed Codex launch line for cloud runs. It has no occurrences in this fork. The Codex agent here is the `codex-acp` entry of the ACP registry, which the user configures.

### `73222f58f` Receive typed gateways to support BYOE for 3rd party harnesses(#17038) — rejected

All 33 paths are fork-absent: 17 under `app/src/ai/agent_sdk/`, 8 under `app/src/server/`, 2 in `crates/graphql/`, 3 in `crates/managed_secrets/`, the GraphQL schema, `orchestration_event_streamer_tests.rs`, and `local_harness_launch.rs`.

A gateway is a team's BYOE endpoint (model id, protocol, base URL, API key). warp-server decrypts it and returns it beside the task secrets, and the client's harness adapters map it to environment variables for the managed Claude Code, Codex, and Pi runs. `TaskGatewayConfiguration`, `ResolvedGateway`, and `GatewayLaunchConfig` have no occurrences in this fork.

### `b30a48692` Promote cwd-scoped cloud skills to Stable (#17095) — rejected

The commit moves `FeatureFlag::CwdScopedCloudSkills` out of `DOGFOOD_FLAGS` and into the default Cargo feature set: it declares the `cwd_scoped_cloud_skills` feature, adds it to `default`, and bridges it in `app/src/features.rs`.

Cwd-scoped cloud skills are app-managed skills, a removed surface, and the flag itself never entered this fork. `CwdScopedCloudSkills` and `cwd_scoped_cloud_skills` have no occurrences in it; the 2026-11-21 audit already declined the `crates/warp_features` hunk that added the flag (`fdb20a15f`). This fork has no `app/src/features.rs`, and the flag would have no reader.

This commit landed upstream while this audit was under way, before the merge branch was merged. It is reviewed here so that the tag covers the current tip.

## Known Gaps

- Observed this cycle and older than it: a test-only build (`cargo nextest run -p warp`) reports `unused dependency embed_plist` for the `warp` manifest. It is a false positive of the `unused_dependencies` lint that Cargo 1.100 turns on by default, which came in with the 2026-12-07 toolchain bump. `embed_plist` is used by `app/src/bin/oss.rs` to embed the `warply` binary's `Info.plist`, and that target has `test = false`, so a test build never compiles its only user. Cargo documents the lint as depending on which targets an invocation builds; `cargo build -p warp --all-targets` compiles the binary and reports nothing. Upstream carries the same notice. The manifest's `[package.metadata.cargo-udeps.ignore]` entry does not silence it, Cargo has no per-dependency ignore, and `[lints.cargo] unused_dependencies = "allow"` would also hide dependencies that are really unused, so it is left as it is.
- Unchanged: `clippy::collapsible_if` fires about 770 times across 274 files, because the edition-2024 port did not take `abea51cd1`'s let-chain collapse. It still costs a manual conflict on each upstream hunk that lands on one of those sites.
- Unchanged: `block v0.1.6` is reported by Cargo as rejected by a future Rust version.
- Unchanged warnings, all in files this cycle does not touch: 39 dead-code and unused-binding warning sites across `warp`, `ai`, and `remote_server` (20 of them the unused bindings of one destructuring in `app/src/terminal/input/slash_commands/mod.rs`), eight `unsafe_op_in_unsafe_fn` in `warpui`, and the linker note about the oversized `__eh_frame` section of the `warply` binary.

## Restored-Surface Scans

The three `AGENTS.md` scans, run as content deltas between `main` and the merge branch with `git grep` under `bash` (line numbers ignored): all three are identical to `main` (248, 7, and 16 hits), and none of the hits is in a file this cycle touches.

## Verification

All cargo commands ran on Rust 1.100.1 with `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_INCREMENTAL=0`, and `--locked`, on the tree that became `aec5ed79f`.

- `cargo fmt -- --check` — passed repo-wide.
- `cargo metadata --locked` — passed (2 s). The lockfile is unchanged by this cycle.
- `cargo check -p warp --all-targets --message-format short` — passed (61 s).
- `cargo check --workspace --all-targets --message-format short` — passed (50 s). This compiles the `integration` crate, which holds the extended test.
- `cargo nextest run -p warp --no-fail-fast -E 'test(slash_command) | test(acp) | test(terminal_suggestions)'` — 157 passed (107 s with the build).
- `cargo nextest run -p warp --no-fail-fast` — 3272 passed, 3 skipped, the same count as on `main`.
- `cargo build -p warp --all-targets --message-format short` — passed (4 s on top of the test build). No `unused_dependencies` warning in this build.
- `script/lint_shellcheck` — passed. It lints `bash_body.sh`. ShellCheck 0.11.0 run on `bash.sh` itself reports one SC2034 at line 6, before and after the port alike.
- The data volume had about 6 GiB free, so the suite ran in the skill's order with a `cargo clean` between the checks and the test build. `target/` was 1.8 GiB after the checks and 4.2 GiB after the test build and package build. A watch would have stopped the build below 1.5 GiB free; it did not trigger.

## Tag

`v2026.12.09` on `main` via `merge/upstream-2026-12-09` merged with `--no-ff`; `cargo clean` runs after the push.
