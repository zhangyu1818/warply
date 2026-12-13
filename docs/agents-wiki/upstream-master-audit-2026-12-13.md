# Upstream Master Audit — 2026-12-13

Incremental audit for `0f2224c2b..upstream/master` (`99c4ac1e2`, 2 commits). The previous audit is `upstream-master-audit-2026-12-12.md`.

## Summary

One commit in the range is ported and one is rejected. Six earlier upstream commits that this fork had never applied in full are backfilled in the same release.

One fork-authored change rides along, in a test: run back to back, the full suite failed one hooks test 3 times in 16 runs, because the test assumed that hook dispatches reach the recording adapter in the order they were spawned. The test now waits for the first dispatch before it starts the second. No product code changes.

The backfills start with the port itself. The panel that `99c4ac1e2` edits carried two methods with no caller. They are the unused halves of `9e3d6826b`, a focus fix the 2026-08-12 re-audit lists as applied; the half that gives them a caller was missing, and the fork had the bug that commit fixes. Checking the rest of the 2026-06-04 candidate list against the code found five more, and shows that the 2026-12-07 review's "present already" line was wrong for three of them.

Of the 18 paths the two commits touch, 3 exist in this fork: `app/src/terminal/view/queued_prompts_panel.rs`, `app/src/terminal/view/queued_prompts_tests.rs`, and `app/src/ai/blocklist/controller.rs`.

No commit in the range changes the lockfile, a manifest, or the toolchain. No commit is empty.

## Commit-by-Commit

### `36f2de556` Measure hosted Oz startup through first-turn dispatch (#17166) — rejected

The agent SDK measures hosted runs from shared-session establishment to the first turn's dispatch. `SetupTimestamp` pairs a wall-clock time with a monotonic instant, `SetupClientEventReporter` posts `Client setup phase timing` events with per-installation MCP waits, and `NativeFirstTurnSend` records the native and ACP first-turn boundaries once per run. The events are `AgentRunClientSetupMetricPayload` and `AgentRunClientMcpWait` requests on `AIClient`, and the description names their reader: warp-server #24570.

15 of the 16 paths are fork-absent: ten under `app/src/ai/agent_sdk/`, three under `app/src/ai/agent/api/`, `app/src/server/server_api/ai.rs`, and `crates/warp_multi_agent_client/src/lib.rs`.

The one fork-present path, `app/src/ai/blocklist/controller.rs`, gets five hunks: an import of `NativeFirstTurnSend`, a `native_first_turn_send` field, its initializer, a `set_native_first_turn_send` setter, and the request-path line that moves the observer into `request_params` for an input of kind `StartFromAmbientRunPrompt`. Each depends on something this fork does not have:

- `NativeFirstTurnSend` and `setup_observability` are in the removed agent SDK. `SetupClientEventReporter`, `SetupTimestamp`, and `post_timing` have no occurrences here either.
- `StartFromAmbientRunPrompt` belongs to ambient agents.
- `request_params` and `RequestParams` are in the fork-absent `app/src/ai/agent/api.rs`.
- The field's initializer sits beside `harness_commit_attribution`, `external_harness_cancel_sink`, `ambient_agent_task_id`, `attachments_download_dir`, `pending_auto_resume_handles`, and `pending_local_claude_wakes`. This fork's `BlocklistAIController` has none of them: its fields are `active_session`, `input_model`, `context_model`, `action_model`, `terminal_model`, `terminal_view_id`, and `pending_passive_follow_ups`.

`RequestInput::all_inputs` exists here, but the hunk's condition matches a variant that does not. The setter's callers are in `driver.rs`, which is removed.

The rule of 2026-12-10 does not make the `turn_driver.rs` hunk a candidate for `app/src/ai/acp/`: it timestamps the harness client's own prompt dispatch for a usage report, and this fork's ACP client has no usage reporting to feed.

### `99c4ac1e2` Clarify the Enter shortcut for queued items (#17175) — adapted port (`c472989dd`)

The queue header's short "⏎ to send" hint was easy to miss and disappeared while typing. The header now says "to send next queued item" when the composer is empty and "to send when input is empty" when there is a draft. Enter and the Send now button behave as before.

`should_show_enter_hint` becomes `enter_hint`, which returns the header text or `None`. `enter_can_target_queue` holds the conditions that `enter_hint` and `enter_sends_queued_prompt` share, and the test accessor is `enter_hint_for_test`. This is local AgentView UI on the retained prompt queue.

Both paths exist here, and `git cherry-pick --no-commit` conflicted in both. For `queued_prompts_panel.rs` the resolved file has the same 36 changed lines as upstream's patch, apart from the head-row test: upstream keeps its `is_some_and(|row| !row.is_locked() && row.is_ready())`, and this fork keeps the `queue(conv_id).first().is_some()` it already had. Two conditions that are unchanged context in upstream's patch are absent here because they never entered the fork:

- `self.can_send_prompt`, added by `5a35550d3` for the read-only shared-session viewer.
- `!queue_model.is_dispatch_blocked(conv_id)`, added by `af7d930a5` (steering follow-up injections, rejected 2026-09-16). The locked cloud-mode rows come from the same stack; `2f0db5c5e` added `is_ready()` (rejected 2026-09-17).

This fork had never carried the two tests the commit edits or their `build_panel_with_active_conversation` helper: none of the three names occurs in any commit of `main`'s history. They come from `5a35550d3`, whose test file was not carried when the queued-prompts stack was applied on 2026-08-12. They are added from upstream's post-image with these adaptations:

- No `FeatureFlag::QueueSlashCommand.override_enabled(true)`. The flag is removed and the behavior is unconditional.
- `start_new_conversation` takes three arguments here.
- The two `set_can_send_prompt` segments are omitted; the test keeps the draft, the enabled Send now button, and the hint that explains the empty-input condition.
- The locked initial cloud-mode head is omitted, so the second test is named `enter_hint_hidden_during_inline_edit`.
- The helper returns the host input's panel and no longer builds a second one. `Input` always owns a panel here, so upstream's flag-off branch could not run.

The module doc's last sentence and the imports change with them.

## Backfills

The first port left two dead-code warnings in `queued_prompts_panel.rs` and one in `app/src/terminal/input.rs`: `is_inline_edit_editor_focused` and `is_queued_prompt_inline_editor_focused` are never used. In upstream `9e3d6826b` gives them their callers. In this fork that commit had landed as its `input.rs` and panel halves only. `edf83549f` is its prerequisite and was missing entirely.

The remaining four came from checking the 2026-06-04 candidate list one commit at a time. Each was confirmed against the fork's code before it was ported.

### `edf83549f` Don't steal focus while navigating an AI block's code diff (#12107) — adapted port (`f699506e8`)

`focus_ai_block_if_self_focused` no longer moves focus into an AI block while the user is inside another one, for example arrowing through a code diff's hunks, unless the target block is blocked on user input. `redetermine_terminal_focus_with_policy` does not reset focus while an AI block is focused. `is_any_ai_block_focused` is new.

This fork had the pre-commit `focus_ai_block_if_self_focused`, and `is_any_ai_block_focused` has never occurred in its history. The 2026-06-04 audit lists the commit as an adapt candidate. The 2026-07-04 audit recorded its O(1) follow-up `2f4d1d246` as not applicable because the method did not exist here, and no later cycle went back for the method.

Adaptations:

- The second guard lands in `redetermine_terminal_focus_with_policy`. Upstream's hunk edits the single `redetermine_terminal_focus` of its day; this fork has the later `SelectionFocusPolicy` split, and upstream's current code places the guard in the `_with_policy` function as well.
- The `#[cfg(not(windows))]` attribute that upstream's hunk carries as context stays out. This fork has no such attribute on `ctrl_c_internal`.

`2f4d1d246` stays not applicable: its ancestor set needs `ctx.view_ancestors`, which this fork's warpui does not have. The method keeps its per-block `is_self_or_child_focused` form. The commit has no tests.

### `9e3d6826b` fix focus stealing (#12833) — the missing half (`b072d66e7`)

While the queued-prompt inline editor is focused, `focus_ai_block_if_self_focused` returns early and `redetermine_terminal_focus_with_policy` does not reset focus. Before, async AI and tool updates blurred the editor, and the editor commits and closes the edit on blur. `TerminalView::is_queued_prompt_inline_editor_focused` joins the two.

What was already here: `Input::is_queued_prompt_inline_editor_focused`, `QueuedPromptsPanelView::is_inline_edit_editor_focused` with its doc comment, and the doc comment of `set_edit_buffer_text_for_test`. What was missing: the three `view.rs` hunks, two doc comments on the `Input` methods, and the regression test.

Upstream's regression test, `redetermine_terminal_focus_preserves_focused_queued_prompt_editor`, was run on the code before this commit. It fails at `focused queued-prompt edits should hold focus during async focus reconciliation`. It passes after.

Adaptations: the test drops the `QueueSlashCommand` flag override and calls the three-argument `start_new_conversation`; its `expect` message no longer names the flag; the `#[cfg(not(windows))]` context attribute stays out.

The three warnings that led here are gone. The site list goes from 47 to 45.

### `a9daac2bf` Fix find match highlight offset in initial /agent queries (#11823) — adapted port (`3172cdb57`)

The initial query of a conversation is rendered through `display_user_query`, with its `/agent ` prefix. `AIBlock::run_find` matched the find query against `user_query()`, the stored text without the prefix, so every highlight in that block was offset by the prefix length. `run_find` now takes the query from `display_user_query` with the conversation's initial query.

This fork renders the prefix (`block.rs`, `view_impl.rs`) and had the un-prefixed lookup in `find.rs`. The 2026-06-04 audit lists the commit as an adapt candidate, beside `f2cc205f3` and `edf83549f`.

Upstream's two tests call `display_user_query` and `compute_find_matches` directly. They pass before and after the fix and do not reach `run_find`, so the evidence that this fork had the bug is the code: the renderer and `run_find` read different strings.

Adaptation: the tests' `user_query_input` constructor leaves out `intended_agent`, which this fork's `AIAgentInput::UserQuery` does not have. The new `use warpui::SingletonEntity;` sits with the other external imports.

### `64862fe33` Fix AI block crash rendering grouped images (#11766) — adapted port (`2f99b3788`)

`render_text_sections` carved each image group's tooltip handles out of the pre-allocated list with `handles[handle_start..handle_end]`. Once the running image-section index had outgrown the list, the slice panicked and took the AI block down. `image_tooltip_handles_for_group` takes the slice with `get`, so a group gets the handles that exist.

This fork had the slicing. `common.rs` is upstream's hunk unchanged. In `common_tests.rs` only the import layout differs: this fork orders the `super::{…}` list differently and imports `Element` and `elements::Empty` in one `use warpui::{…}`. Upstream's test is carried.

### `9f459842c` Fix symlinked gitignored paths in code review (#11856) — adapted port (`a725b8a47`)

`handle_watcher_event` attributed non-git file events with `StandardizedPath::from_local_canonicalized`. For a path below a symlink, such as an entry of a gitignored `node_modules`, canonicalization follows the link into its target's repository. The event was credited to the wrong repo with the wrong `is_ignored` value, and git then failed with "is outside repository". The upsert, deleted, and moved sites now use `from_local_absolute_unchecked`, and `find_existing_subpath`, which served the deleted site's canonicalized lookup, is removed.

The 2026-06-04 audit lists the commit as a port candidate. The 2026-12-07 review recorded it as present "with high added-line presence". All three regions were in their pre-commit state, and `find_existing_subpath` was still defined and called. This supersedes that line.

Adaptation: the three regions hold the same statements as upstream's, wrapped and nested one level differently here, so neither `git apply` nor `git apply --3way` places the patch. The new text is taken from upstream's patch and applied on the fork's anchors, then re-indented by rustfmt. `local_model.rs` carries upstream's one comment change. `from_local_absolute_unchecked` already existed in `crates/warp_util`. The commit has no tests; `repo_metadata`'s 72 pass.

### `186c8d1d2` Show "Maximize pane" in Rendered Markdown overflow menu (#11258) — adapted port (`7d6b7d7e6`)

The Raw markdown mode, `CodeView`, had a "Maximize pane" / "Minimize pane" entry in its overflow menu. The Rendered markdown pane did not. `FileNotebookAction::ToggleMaximized` emits `PaneEvent::ToggleMaximized` and refreshes the menu, and `pane_header_overflow_menu_items` leads with the toggle, separated from the file actions.

This fork's `pane_header_overflow_menu_items` was the pre-commit one, with an empty `actions`. The 2026-06-04 audit lists the commit as a port candidate, and the 2026-12-07 review counted it present by added-line presence. This supersedes that: a label-only check also passes here, because two other menus in the fork carry the same "Maximize pane" text. The identifier the commit introduces, `ToggleMaximized`, had no occurrence in `app/src/notebooks/file/`.

Adaptation: the file action below the new separator is gated on `SourceFile::Local` here, where upstream's context line names `SourceFile::FileBased`. The fork's line is kept.

## 2026-06-04 Candidate List: Disposition

The 2026-12-07 review went through the Port Candidates by added-line overlap. That method says "present" when a commit's comments and common words occur in the fork, which is how `9f459842c` and `186c8d1d2` passed, and it matched `c7272dc44` to a different log rotation. This cycle checks each commit against its own identifiers and, where that was not enough, against the code.

### Port Candidates

- Ported this cycle: `9f459842c`, `186c8d1d2`.
- Present, confirmed by a specific identifier or by the post-commit state: `43e3f58cf`, `bc4ccd180`, `c4946001f`, `2330f8e70`, `ce73fe07b`, `d6c0c69b3`, `5c57b3850`, `388f5dc12`, `89c2193e5`, `0f97ef18a`.
- Ported on 2026-12-05, 2026-12-07, and 2026-12-08: `2e5ff6f42`, `2196ce9b3`, `e1be4179c`, `e59e4aa18`, `654940eda`, `18e85d520`, `6ab1c167c`, `2dde6964c`, `5bee7a759`.
- Superseded by later bumps: `7940652d7`, `74fad4790`, `56e8617c3`.
- Not applicable: `bef008ca1` and `3497d1844` (2026-12-08), `294dbddcc`, `5767910b5`, `b8e86f34f`, and `a1a9315a6`. The last fixes the log path that `script/macos/run --open_with_launchd` tails per channel; this fork's script tails `~/Library/Logs/warply.log` and has no channel switch.
- Not ported, no caller: `c7272dc44`. It adds an opt-in in-session rotation for the log file, active only when `LogConfig::max_file_size_bytes` is `Some`. Upstream never set it on the GUI path: today the field occurs only in `crates/warp_logging`, and the one comment at a construction site says crash recovery passes `None`. The 2026-12-07 review took it for present because of `simple_logger`'s rotation, which is `92069590d` (ported 2026-11-11) in a different crate. Ported alone it would be a mechanism nothing turns on. Take it up when upstream adopts a cap.
- Deferred on 2026-12-08: the objc2 migration `f60116d3e`, `5becb10b8`, `94d29fe20`, `6889a1d50`, `0e9232430`.

### Adapt Candidates

- Ported this cycle: `edf83549f`, `a9daac2bf`, `64862fe33`, and the missing half of `9e3d6826b`.
- Applied on 2026-08-12: the queued-prompts stack `98af7b654`, `eadc05e6e`, `fb8d00b07`, `c6b842fe7`, `1aa03f9c8`, `86a602b99`, `0aee45df2`.
- Present: `f2cc205f3` (`clear_rich_content_matches` and its test). `040a7819f` is present in its mechanism and in the entries checked (`init_actions_from_parent_view`, `SettingActionPairDescriptions`, "SSH Warpification"); its Warp Drive and credit entries are removed surfaces. Its remaining entries were not checked one by one.
- Not applicable:
  - `69ffea411`. The behavior change is the Windows branch. The macOS path wrote `0x16` before and after; this fork has that one line.
  - `ade38b082` and `89f61b63b`. Both change the old agent's `RequestFileEdits`: its diff application and the `updated_files` payload returned to the server. In this fork `AIAgentActionType::RequestFileEdits` occurs only in destructuring patterns; nothing constructs it.
  - `82ec31fd5`. It fixes persistence of optimistic root tasks for cloud orchestration children. This fork's `TaskKind` is `Root` and `CLIAgent`, its restore path synthesizes the root task from the ACP transcript, and none of the commit's identifiers occurs here.
  - `530ca5229`. It merges two models of the removed server task sync. `LocalAgentTaskSyncModel` has no occurrences here.
  - `d86ad797c`. It restyles `render_autonomy_dropdown_setting_speedbump_footer` and the permissions dropdown built for it, which belong to the old agent's AI-autonomy speedbump. That function has no occurrence in this fork: its speedbump footer is `render_autonomy_checkbox_setting_speedbump_footer`, which the commit does not touch.
  - `00fa7aad1`. The `warp_search_core` crate extraction was not adopted; this fork keeps the search code under `app/src/search` (recorded 2026-09-18).
- Open. These are missing and touch retained code, and each is too large to add to a release without its own review:
  - `14c8c8ded` host-scoped remote-server requests: 28 files, +2243/−1271. `HostRequestHandle`, `pending_host_requests`, and `host_scoped_request` have no occurrences here. It rewrites the remote-server client and manager, and later remote work is layered on it.
  - `a35bf3a47` dependency tightening: 278 files. It moves non-app crates from the umbrella `warpui` crate to `warpui_core`. Here only `crates/ai` and `crates/asset_cache` declare `warpui_core`; about twenty other crates still depend on `warpui`.
  - `bbdc5a2ea` one owner for PR info: 23 files, +1283/−1272. `PrInfoChanged` and `set_pr_info_consumer` are absent, and the `GithubPrPromptChipCommandOutcome` machinery it removes is still live here.
  - `ba5dcd90e` dropdown item trait: 33 files, +375/−244. `DropdownItemAction` is absent.
  - `90f7a4c81` PR and repository context: 22 files, +903/−75. `RepositoryInfo` is absent. The server-bound half has no counterpart here, and the local half would need new ACP prompt plumbing to be of use.
  - `39dd121f3`, one hunk. The panel order is already this fork's. Upstream also removed the one-time auto-open of the conversation list, because the panel now leads with the project explorer; this fork still auto-opens it (`maybe_auto_open_conversation_list`). Whether to follow is a product decision, since this fork treats the conversation list as a retained ACP surface.

## Fork Fix

Not an upstream change. Upstream carries the same test with the same assumption and the same executor, and has no fix for it.

### `a_long_running_commands_real_exit_is_reported_again_on_its_own_action` fails under load (`a0648495c`)

Running the full `warp` suite back to back failed `ai::blocklist::hooks::tool_result::tests::a_long_running_commands_real_exit_is_reported_again_on_its_own_action` in 3 of 16 runs. Sixty isolated runs of the test all passed. On `main`, which has the test unchanged, a back-to-back loop of 10 runs failed it in the tenth.

The test observes a long-running command's snapshot, then a poll that reports the command's exit. Three hook dispatches follow: the snapshot's result, the poll's result, and the command's exit on its own action. The test waits for the recording adapter to hold all three envelopes and takes the last `tool.result` of the `shell` action as the exit. In every failure that envelope was the snapshot.

`HookRuntime::dispatch_detached` spawns each dispatch on the tokio runtime behind warpui's background executor, and a dispatch records its envelope at its first poll, in `run_binding`. That runtime has one worker per logical core unless `warpui_core` is compiled with `cfg(test)` or with its `integration_tests` feature. Neither holds for the `warp` package's own unit tests: `warpui_core` is an ordinary dependency there, and only `crates/integration` turns the feature on. On this machine 14 workers took the three dispatches that the test queued within microseconds of each other. Under CPU contention the first dispatch polled was not the first queued, and the adapter's order is the order of first polls.

The pre-fix test binary, run in 56 concurrent processes, failed 117 of 2240 runs. All 117 failed at the assertion on the exit result with the snapshot as the result. The envelopes came in three orders: 66 times poll, exit, snapshot; 27 times exit, snapshot, poll; 24 times exit, poll, snapshot. In all of them the snapshot's dispatch, the first queued, was polled after the exit's.

The test now waits for the snapshot's envelope to reach the adapter before it observes the poll. The exit's envelope is then the only later `tool.result` of the `shell` action, whatever order the workers poll in. One added line; the assertions are unchanged.

The other tests of the hooks suite that read more than one envelope are not exposed. `turn_tests.rs` awaits one dispatch before it starts the next, `stream_tests.rs` compares a set, and the rest count envelopes or read the first one.

After the change the rebuilt test binary passed the same 56-process run five times over: 0 failures in 11,200. Ten back-to-back runs of the full suite on the same binary each passed all 3283 tests. Before the change the same loop had failed the test in 1 of 10 runs, and a six-run loop in 2.

## Known Gaps

- Unchanged from 2026-12-10: pi-acp's other non-model chunks that carry no `_meta`, such as queue, retry, and compaction notices, are rendered as agent output. Upstream leaves them out of scope as well.
- Unchanged from 2026-12-10: the two Pi drops are keyed on the registry id `pi-acp`. If the registry entry were renamed, the notice and the notifications would be rendered again.
- Unchanged from 2026-12-10: an extension failure that pi-acp tags as a notification with level `error` is dropped with the rest, which is upstream's rule.
- Unchanged: a test-only build (`cargo nextest run -p warp`) reports `unused dependency embed_plist` for the `warp` manifest. It is a false positive of Cargo's `unused_dependencies` lint: the only user is the `warply` binary, which has `test = false`, so a test build never compiles it. `cargo build -p warp --all-targets` reports nothing.
- Unchanged: `clippy::collapsible_if` fires about 770 times across 274 files, because the edition-2024 port did not take `abea51cd1`'s let-chain collapse.
- Unchanged: `block v0.1.6` is reported by Cargo as rejected by a future Rust version.
- `set_edit_buffer_text_for_test` on `QueuedPromptsPanelView` is never used. It is a test helper for the panel tests of `5a35550d3` that this fork does not carry.
- Unchanged warnings: `TerminalView::has_queued_command_in_flight` in `app/src/terminal/view.rs` is never used. This cycle edits that file without touching the method. Upstream's one caller is the read-only shared-session viewer, which this fork removed. Beyond it and the helper above, 33 further dead-code and unused-binding warning sites sit in no file this cycle touches: 31 in `warp`, 1 in `ai`, and 1 in `remote_server`. 20 of them are the unused bindings of one destructuring in `app/src/terminal/input/slash_commands/mod.rs`. There are also eight `unsafe_op_in_unsafe_fn` in `warpui`, and the linker note about the oversized `__eh_frame` section of the `warply` binary.
- Unchanged and not a defect: `script/install_cargo_binstall` lists one Windows and two Linux cargo-binstall archives with their SHA-256 pins, as `f3b156487` took them from upstream. Nothing in this fork runs on those platforms.
- Not a failure, and not from this cycle: nextest reports `LEAK` when a test's stdout and stderr are still open 100 ms after the test process has exited. It counts such a test as passed. In back-to-back full-suite runs on this machine it came up in 5 of 27 runs on the branch and in 0 of 10 on `main`. With the two suites running at the same time, 7 runs on each side, it came up once, on `main`. That is 7 reports on 7 different tests: two in `search::mixer`, and one each in `ai::blocklist::block::cli_controller`, `object_ids`, `workspace::view`, `terminal::view`, and `pane_group`. nextest documents the report for subprocesses that inherit the test's output, and parallel load is a known source of spurious reports; its remedy is a larger `leak-timeout`, which this fork leaves at the upstream default. The suite does start real children in test processes. A sample taken during a run found none with the test's output pipes, and some `git` and `gh` children outlived their test process. The process that holds the pipes was not identified.
- Not a failure in a normal run: `test_open_slash_command_clears_buffer_on_success` and `test_open_slash_command_expands_tilde` create `$TMPDIR/test_file.txt` and `~/warp_tilde_test_file.txt` and delete them when they end. With two suites running at the same time on one machine, one deletes the file the other is about to open, and the other fails at `input.buffer_text(ctx).is_empty()`, because `/open-file` clears the input only when the file exists. The two tests were run from the `main` and the branch binaries at the same time, 40 times over. With a shared `TMPDIR` and `HOME` the first failed 20 and 15 times. With a private `TMPDIR` it did not fail, and the second failed 20 and 16 times. With a private `HOME` as well neither failed. In every single-suite run before that, 27 on the branch and 10 on `main`, neither test had failed. Both are byte for byte upstream's, in `app/src/terminal/input_tests.rs` there. They are left as they are. A unique file name in each would remove the clash.

## Restored-Surface Scans

The three `AGENTS.md` scans, run as content deltas between `main` and the final code tree of the merge branch (`a0648495c`) with `git grep` under `bash` (ref and line number ignored): all three are identical to `main` (248, 7, and 16 hits). Both sides are commit objects. The negative control holds: `v2026.12.05` against `main` reports `scan1: DELTA base=228 head=248`. The skill's literal `rg` commands give 254, 7, and 16 on the merge branch, the same as on 2026-12-12.

No hunk of this cycle adds a `cfg(windows)` or `cfg(not(windows))` line.

## Verification

All cargo commands ran on Rust 1.100.1 with `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_INCREMENTAL=0`, and `--locked`. Each port ran the package sequence on its own tree from a clean `target/`, followed by `cargo clean`: fmt, `cargo metadata --locked`, `cargo check -p warp --all-targets`, `cargo check --workspace --all-targets`, the nextest suite of `test(queued_prompts)`, the skill's focused suite, the full `warp` suite with `--no-fail-fast`, `cargo build -p warp --all-targets`, and `script/lint_shellcheck`.

| Port | check `-p warp` | check workspace | `queued_prompts` | focused | `warp` full | build |
| --- | --- | --- | --- | --- | --- | --- |
| `99c4ac1e2` | 61 s | 50 s | 10 | 162 | 3279 | 3 s |
| `edf83549f` | 60 s | 50 s | 10 | 162 | 3279 | 3 s |
| `9e3d6826b` | 37 s | 49 s | 11 | 162 | 3280 | 3 s |
| `a9daac2bf` | 60 s | 48 s | 11 | 162 | 3282 | 3 s |
| `64862fe33` | 58 s | 47 s | 11 | 162 | 3283 | 3 s |
| `9f459842c` | 59 s | 48 s | 11 | 162 | 3283 | 3 s |
| `186c8d1d2` | 60 s | 48 s | 11 | 162 | 3283 | 3 s |
| `a0648495c` test fix | 60 s | 47 s | 11 | 162 | 3283 | 3 s |

Every step passed in every run. The full suite counts are passed tests; each run also skips 3. `9f459842c` was additionally built and run with `cargo nextest run -p repo_metadata`: 72 passed, 3 skipped. The last row's run added five contention passes over the fixed test, 11,200 runs in all, between the `queued_prompts` suite and the focused suite.

The last row is the code tree of the final commit; the commits after it change `docs/` only. On that tree:

- `cargo fmt -- --check` — passed repo-wide (4 s).
- `cargo metadata --locked` — passed.
- The warning site list is the same 45 in both checks, line for line the same as on `186c8d1d2`: 35 in `app/`, 1 in `crates/ai`, 1 in `crates/remote_server`, and 8 `unsafe_op_in_unsafe_fn` in `warpui`. It was 47 before `9e3d6826b`.
- `cargo build -p warp --all-targets --message-format short` — passed. No `unused_dependencies` warning in this build.
- `script/lint_shellcheck` — passed under ShellCheck 0.11.0.
- `target/` was 5.2 GiB at the end of the last run (5.7 GiB after the port runs); the data volume had 47 GiB free before each run and 42 GiB at the end.
- Ten further back-to-back runs of the full suite on the same binary: 10 × 3283 passed, 3 skipped each. One of them reported a `LEAK`, on `search::mixer::mixer_test::test_results_with_mixed_tiers_scores_and_sources_sort_consistently`, and counted the test as passed. Before the fix the same loop failed the hooks test in 1 of 10 runs and reported two `LEAK`s.

`main` was also built in a throwaway worktree, to place the two kinds of report against code without this cycle's changes. Run alone, 10 back-to-back runs of its suite reported no `LEAK`. Nine of them passed all 3277 tests. In the tenth its hooks test, unchanged there, failed. Run at the same time as the branch's suite, 7 runs on each side, `main` reported one `LEAK`, and both sides failed the two `/open-file` tests, for the reason given under Known Gaps. The worktree and both `target/` directories were removed afterwards.

No step reported an error. The integration tests were not run; they need the GUI harness, which cannot run in a headless session. This cycle does not touch them.

## Tag

`v2026.12.13` on `main` via `merge/upstream-2026-12-13` merged with `--no-ff`; `cargo clean` runs after the push.
