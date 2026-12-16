# Upstream Master Audit — 2026-12-16

Incremental audit for `954f809c8..upstream/master` (`583ffb44e`, 10 commits). The previous audit is `upstream-master-audit-2026-12-15.md`.

## Summary

One commit in the range is ported in part, three are not applicable, and six are rejected. The port is four lines of `app/src/ai/blocklist/hooks/prompt.rs`: a prompt whose `prompt.submit` hook let it through is no longer reported as "send" when it was cancelled or replaced before the controller read the decision. Two regression tests are added; both fail on the code before the port.

Of the 67 paths the ten commits touch, 10 exist in this fork: `Cargo.lock`, `app/src/ai/blocklist/context_model.rs`, `app/src/ai/blocklist/controller.rs`, `app/src/ai/blocklist/hooks/prompt.rs`, `app/src/ai/blocklist/hooks/prompt_tests.rs`, `app/src/persistence/sqlite_tests.rs`, `app/src/terminal/model/block.rs`, `app/src/terminal/model/blocks.rs`, `app/src/terminal/view.rs`, and `crates/warp_cli/src/lib.rs`. Only the two hooks files are ported. `Cargo.lock` changes by one line, for a package this fork does not have, and no manifest of a retained crate changes. No commit changes the toolchain. No commit is empty.

`6b493c39b` landed after the 2026-12-15 tag and is recorded here, since the previous audit ends at `954f809c8`.

The upstream tip was `583ffb44e` when the cycle began, when the port's suite ran, and when it was re-checked before the merge.

## Commit-by-Commit

### `6b493c39b` Keep routine ACP inbox progress out of model turns (#17167) — rejected

The ACP inbox is the queue through which warp-server delivers pending agent inputs to a cloud run of the agent SDK. The commit lets a detail-free `InProgress` lifecycle event skip the model turn when the batch carries no opening context and no actionable input, marks such records `context_only` in the prompt, and appends a guidance line to every inbox prompt. Upstream's description names a companion warp-server change (#24611).

All four paths are fork-absent, under `app/src/ai/agent_sdk/driver/harness/` (`acp/inbox.rs`, `acp/inbox_tests.rs`, `acp/resume_tests.rs`, `codex_tests.rs`). `PendingAgentInput`, `PendingLifecycleEventType`, `PendingLifecycleEventDetail`, `UndeliveredAgentMessage`, and `ExternalHarnessPrompt` have no occurrence in the fork's code, and `ServerApi` has none either (its one hit is a binary test fixture). This is the inbox of `81190ebc0`, rejected on 2026-12-10. It decides which server-delivered inputs open a turn of the harness client; it does not classify the session updates of an adapter, so it is not a candidate for `app/src/ai/acp/`.

### `6328cb69b` Fix cloud preferences reverting when a duplicate object row exists (#17070) — not applicable

Upstream's `upsert_cloud_object` wrote new content to the first of two metadata rows that share one object while it bumped `revision_ts` on both, so the stale twin looked current and won the read at the next launch. `delete_cloud_object` removed one of the two rows. The commit makes both functions act on every matching row, changes `UpdateCloudObjectFn` to take the list of row ids and `DeleteCloudObjectFn` to `FnMut`, and adds regression tests at the persistence layer and through the SQLite writer.

This fork has both functions in the pre-fix shape: `upsert_cloud_object` in `crates/local_object_model/src/persistence/mod.rs` and `delete_cloud_object` in `app/src/persistence/sqlite.rs`, each reading the first row of `metadata_filter`. The state the commit converges cannot occur here:

- The duplicate comes from `update_object_after_server_creation`, where a server insert races the client-id ack and leaves one row with both ids and one with the server id only. It has no occurrence in this fork, and none at the fork baseline, so no fork build ever wrote it.
- The only application code that inserts an `object_metadata` row is the create arm of `upsert_cloud_object`, which runs after a lookup by the same hashed id finds nothing. (The raw `INSERT INTO object_metadata` statements are three old migrations that create and rebuild the table.) An object keeps one `SyncId` here, and nothing assigns it a second id form.
- The fork's database is `warply.sqlite` under `dev.zhangyu1818.warply`. No upstream database feeds it.

Of the eight paths, two exist here. The `Cargo.lock` line adds `diesel_migrations` to the dependency list of `cloud_object_persistence`, a package this fork does not have. The two tests added to `app/src/persistence/sqlite_tests.rs` drive notebooks, which were removed at the baseline. The other six paths are under `crates/cloud_object_persistence/` and `crates/cloud_object_models/`, both removed.

### `00e319e06` [REMOTE-3926] Refresh Git credentials just after the server replaces a GitHub user token (#17195) — rejected

Running cloud agents of the agent SDK keep an installed GitHub user token until their next 50-minute poll. The commit polls shortly after the server's `refreshAfter` window opens, with a one-minute minimum, and updates the deadline of each credential the client installs. Upstream's description names a warp-server dependency (#25084).

All 12 paths are fork-absent: seven under `app/src/ai/agent_sdk/` (`driver/git_credentials.rs`, `driver/git_credentials/restricted.rs`, three test files beside them, `mod_tests.rs`, and `standby.rs`), two under `app/src/server/server_api/`, two under `crates/graphql/src/api/queries/`, and the GraphQL schema. `refreshAfter`, `TaskGitCredentials`, `GitCredentials`, `RestrictedGitCredential`, and `standby` have no occurrence in the fork's code. The stack was rejected before with `651109041` and `619c82aa7` (2026-11-11), `20ec69711` (2026-11-12), `10ea335c2` (2026-11-15), and `1c7fda119` (2026-11-27).

### `0a0866550` Add the integration app credential secret type to the CLI (#17190) — rejected

The commit adds `integration_app_credential` to the managed-secret model, the GraphQL schema, the Rust type mapping, the browser/WASM export, and the `oz secret create linear app` command, and teaches the CLI to list secret types it does not know.

All 14 paths are fork-absent: four under `app/src/ai/agent_sdk/`, `app/src/ai/auth_secret_types.rs`, `app/src/server/server_api/managed_secrets_tests.rs`, `crates/graphql/src/managed_secrets.rs`, three under `crates/managed_secrets/src/`, `crates/managed_secrets_wasm/src/lib.rs`, `crates/warp_cli/src/secret.rs` and `secret_tests.rs`, and the GraphQL schema. `ManagedSecretType`, `IntegrationAppCredential`, `integration_app_credential`, and `managed_secrets` have no occurrence in the fork's code. Managed secrets are a removed system, and this fork's `warp_cli` has no `secret.rs`.

### `51c1d3a1d` Keep headless setup and replayed commands out of automatic agent context (#17202) — not applicable

The commit has two parts.

The first marks a block that `insert_restored_block` inserts after bootstrap as restored history before it completes, so `BlockType::from` reports `Restored` instead of `User` and the completion is not saved as a typed command. Restoring a conversation gives saved commands new block ids; in upstream, the completions of those blocks let a later prompt save the same commands again.

The second gates the automatic attachment of completed user blocks on an interactive launch, with `should_auto_attach_commands`: `FeatureFlag::AgentViewBlockContext` and `!mode.is_headless()`, because a headless driver's terminal also runs checkout and setup commands for the platform.

Neither part has a runtime effect here:

- `insert_restored_block` has no caller in this fork. Upstream's production callers are `restore_cli_agent_block_snapshot` in `app/src/terminal/view/load_ai_conversation.rs`, which this fork never carried, and `prepare_conversation_block_restoration` in `app/src/terminal/conversation_restoration.rs`, which `992610422` added for the TUI (not applicable on 2026-07-14). The field it would set, `restored_after_bootstrap`, was introduced by `4028eee1a` (not applicable on 2026-12-09). This fork's conversation restoration after view creation creates no command blocks: the `should_create_requested_command_block` argument of `process_restored_outputs` is unused.
- `BlocklistAIContextModel::new` has one caller, the `TerminalView` constructor. The fork's headless execution modes are `RemoteServerProxy` and `RemoteServerDaemon`, which create no terminal view and no context model, so the new guard has nothing to gate. `FeatureFlag::AgentViewBlockContext` has no occurrence here; the fork's subscription pushes a completed user block unconditionally when agent view is fullscreen and the block was not part of an agent interaction.

Of the five paths, `context_model.rs`, `block.rs`, and `blocks.rs` exist here. `context_model_tests.rs` and `blocks_tests.rs` are fork-absent; this fork keeps the context-model tests in `context_model_test.rs` and the block-list tests in `blocks_test.rs`.

### `f3ed883a9` Migrate desktop usage purchases to purchaseUsage (#17159) — rejected

Billing & usage and the terminal purchase banner send the selected pack's usage face value to a new `purchaseUsage` GraphQL mutation in place of `purchaseAddonCredits`. The server resolves the billing team.

All 13 paths are fork-absent: `app/src/server/server_api/workspace.rs`, the two `billing_and_usage_page` files, `app/src/terminal/buy_credits_banner.rs`, two under `app/src/workspaces/user_workspaces/`, six under `crates/graphql/src/api/`, and two under `crates/warp_graphql_schema/api/`. `purchaseUsage`, `PurchaseAddonCredits`, `billing_and_usage_page`, and `user_workspaces` have no occurrence in the fork's code. Billing and workspaces are removed systems.

### `5bc220b85` Batch terminal history restoration after view creation (#17203) — not applicable

The commit replaces the per-block loop in the TUI's `prepare_conversation_block_restoration` with `BlockList::insert_restored_blocks`, which restores a whole batch with one fresh active block and a new parser per snapshot. It builds on `51c1d3a1d`: both call `restore_block_from` with `RestoreSource::Conversation`.

The caller is `app/src/terminal/conversation_restoration.rs`, which this fork does not have (see `51c1d3a1d`). `insert_restored_block`, which the commit turns into a wrapper around the new batch function, has no caller here either. Of the four paths, only `app/src/terminal/model/blocks.rs` exists.

### `3fbcf134e` Support verified bot-only stack rewrites across multiple commits (#17201) — rejected

The agent SDK's verified-commit publisher rewrites a linear PR stack with several commits per PR: it checks GitHub's signature and the identity of every original commit before it signs any replacement, and moves all heads in one update.

Two of the three paths are under `app/src/ai/agent_sdk/verified_commit/`. The third, `crates/warp_cli/src/lib.rs`, is edited only in the doc comment of the `rewrite_stack` argument of `PublishVerifiedCommit`. This fork's `Command` has three variants (`Worker`, `DumpSettingsSchema`, `Completions`); `PublishVerifiedCommit` was never carried. The stack was rejected before with `c319dcefc` and `e4b198b69` (2026-12-14) and `0f2224c2b` (2026-12-12).

### `c9545fcc4` Preserve structured content in native MCP tool results (#17205) — rejected

The native Warp agent's MCP client dropped the `structuredContent` object of a successful tool result. The commit appends it as a `Text` result in `crates/ai/src/agent/action_result/convert.rs`, with converter tests.

Both paths are fork-absent. This fork's `crates/ai/src/agent/action_result/` holds `mod.rs` only, and `structuredContent`, `McpToolResult`, and `call_mcp_server_tool` have no occurrence in the fork's code. The conversion belongs to the old Warp Agent backend and to app-managed MCP, both removed; MCP servers belong to the ACP agent process here.

### `583ffb44e` Drain one queued native prompt when the agent waits or goes idle (#17196) — adapted port (`531451ca9`)

The native Oz agent can wait for events between turns. The commit dispatches the first queued prompt when that wait becomes interruptible or the stream closes at idle, and lets a prompt interrupt a wait without aborting its watchdog: the turn id is reserved before `prompt.submit` runs and activated only when the prompt goes out, orchestration events are held while the hook decides, and a watchdog result that expires meanwhile does not open a competing request.

That machinery is rejected. `ConversationStatus::WaitingForEvents`, `WaitForEventsResult`, `native_prompt_conversation_id`, `is_native_waiting_for_events`, `DirtyOrchestrationEvent`, `OrchestrationEventService`, `ResolvedTeamScope`, `rejects_shared_session_prompts`, and `can_dispatch_queued_warp_agent_prompt` have no occurrence in the fork's code, and `app/src/ai/blocklist/controller/startup_queue.rs` is fork-absent. In this fork the ACP client owns turn lifecycle, and there is no wait-for-events action and no wake.

One hunk is kept, from `hooks/prompt.rs`. `finish_turn_preparation` now computes `send` as a `Proceed` decision whose ticket is not cancelled:

```rust
    let send = matches!(
        decision,
        PromptDecision::Proceed(ticket) if !ticket.0.load(Ordering::Acquire)
    );
```

The fork's hooks path is live for ACP conversations. A prompt's ticket is cancelled by `PendingPrompts::begin`, when a newer prompt replaces it, and by `cancel_pending`, when the conversation is cancelled. `run_prompt_dispatch` returns `Proceed` only while the ticket is still valid, but the controller reads the decision in the callback of the spawned future, so a cancellation or a newer prompt that is processed in between leaves a `Proceed` with a cancelled ticket. Before the port, `finish_turn_preparation` reported `send: true` for it and `conclude_prepared_query` sent it — against the rule the file already states, that a replaced or cancelled prompt is dropped before it is sent. The guard is upstream's fix for the same window, where its cancelling path is the watchdog.

Two tests are added to `hooks/prompt_tests.rs`, `a_prompt_cancelled_after_its_hook_approved_it_is_not_sent` and `a_prompt_replaced_after_its_hook_approved_it_is_not_sent`. Upstream's six tests for the commit are in `startup_queue_tests.rs` and need the native wait and its watchdog, so they cannot run here. The two new ones follow the file's existing shape for a prompt that is cancelled while its hooks run, and move the cancellation after the decision. On the code before the port both fail at their first `send` assertion (`assert!(!outcome.send)` and `assert!(!first_outcome.send)`); the second also checks that the newer prompt stays pending and is then sent.

Application. `git cherry-pick --no-commit 583ffb44e` reported modify/delete on `controller/startup_queue.rs` and `controller/startup_queue_tests.rs`, resolved with `git rm`, a content conflict in `controller.rs`, and clean merges of `hooks/prompt.rs`, `hooks/prompt_tests.rs`, and `terminal/view.rs`. Of the applied upstream source, the kept lines are the four above, byte for byte. Omitted:

- `controller.rs`: `PreparedQuery::native_wait_interruption`, `NativeWaitInterruption`, `completed_wait`, `is_native_waiting_for_events`, `has_active_or_pending_request`, `is_preparing_native_prompt`, and the two `maybe_dispatch_native_idle_prompt` calls. Each reads the native wait, the orchestration event service, the team scope, or the shared session, none of which this fork has. `has_active_or_pending_request` only names what `turn_in_flight` already computes inline. `QueryKind` and `interrupt_for_query` are the refactor that moves the cancel-and-collect code out of `send_query`, so that the interruption can run it only once the prompt is accepted. With no interruption to serve, the refactor changes nothing here, and is not ported either.
- `terminal/view.rs`: the `FinishReason::Complete` early return, which reads `native_prompt_conversation_id()`.
- `hooks/prompt.rs`: `SubmittedPrompt::deferred_turn` with `DeferredTurn` and its `HookTurnId` import, the `prepare_turn` branch that skips `start_turn` for a deferred turn, and the `prompt_dispatch` line that puts the reserved id on the envelope. Their only producer is `NativeWaitInterruption`, which is not ported, so each would be dead here.
- `hooks/prompt.rs`: `PromptOutcome::halted` and the `Halted { ticket, .. }` arm that computes it. Its only readers are the native-wait branches of the controller. This fork's `PromptDecision::Halted` is also a tuple variant, `Halted(PromptTicket)`.
- `hooks/prompt_tests.rs`: the two `deferred_turn: None` lines, which exist for the omitted field.

## Known Gaps

- New, from this cycle: `BlockList::insert_restored_block` and `BlockList::create_restored_command_block` are `pub` and have no caller in this fork. They are left as they are. An upstream change confined to them (`51c1d3a1d`, `5bc220b85`) has no runtime effect here until a caller is ported.
- New, from this cycle: `app/src/ai/blocklist/hooks/prompt.rs` differs from upstream's by the native-wait pieces listed under `583ffb44e`, and this fork's `PromptDecision::Halted` is a tuple variant where upstream's carries the ticket and a reason. A later upstream hunk in `prepare_turn`, `prompt_dispatch`, or `PromptOutcome` conflicts on those lines.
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

The three `AGENTS.md` scans, run as content deltas between `main` and this cycle's code tree (`531451ca9`) with `git grep` under `bash` (ref and line number ignored): all three are identical to `main` (248, 7, and 16 hits). Both sides are commit objects. The negative control holds: `v2026.12.05` against `main` reports `scan1: DELTA base=228 head=248`. The skill's literal `rg` commands give 254, 7, and 16, the same as on 2026-12-15.

The port adds no `cfg(windows)` or `cfg(not(windows))` line.

## Verification

All cargo commands ran on Rust 1.100.1 with `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_INCREMENTAL=0`, and `--locked`, from a clean `target/`. The suite is the per-port sequence of the skill: fmt, `cargo metadata --locked`, `cargo check -p warp --all-targets`, `cargo check --workspace --all-targets`, the `queued_prompts` filter, the skill's focused suite, the full `warp` suite with `--no-fail-fast`, `cargo build -p warp --all-targets`, and `script/lint_shellcheck`. It ran on the tree of the only code commit of the cycle (`531451ca9`), checked against the committed files before the docs commit.

| Port | check `-p warp` | check workspace | focused | `warp` full | build |
| --- | --- | --- | --- | --- | --- |
| `583ffb44e` | 129 s | 95 s | 162 | 3285 | 4 s |

Every step passed. The full-suite count is passed tests; the run also skips 3. The two checks took longer than on 2026-12-14 (67 s and 50 s), as they did on 2026-12-15. The `queued_prompts` filter ran 11 tests, with the test-binary build, in 123 s. `cargo fmt -- --check` took 7 s.

Before the port, the two new tests were run on the same tree without the guard: 2 run, 0 passed, each at its `send` assertion. After the port both pass in the full suite.

On the same tree:

- `cargo build -p warp --all-targets --message-format short` — passed. No `unused_dependencies` warning in this build.
- `script/lint_shellcheck` — passed under ShellCheck 0.11.0 (empty output, exit 0).
- The warning site list is the same 45 as on 2026-12-15, in both checks: 35 in `app/`, 1 in `crates/ai`, 1 in `crates/remote_server`, and 8 `unsafe_op_in_unsafe_fn` in `warpui`. No step reported an error.
- The full suite reported no `FAIL`, `LEAK`, timeout, or signal.
- `target/` was 6 GiB at the end and `cargo clean` removed 5.1 GiB. The data volume had 73 GiB free when the cycle began (`df -g`) and 68 GiB after the clean; the difference is not under this repository (`target/` is gone), and swap held 7.2 GB when measured afterwards. This session removed no file for that.

The integration tests were not run; they need the GUI harness, which cannot run in a headless session. This cycle does not touch them.

## Tag

`v2026.12.16` on `main` via `merge/upstream-2026-12-16` merged with `--no-ff`; `cargo clean` runs after the push.
