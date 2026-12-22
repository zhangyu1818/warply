# Upstream Master Audit — 2026-12-21

Incremental audit for `ba9667492..upstream/master` (`576c20c7c`, 9 commits). The previous audit is `upstream-master-audit-2026-12-20.md`.

## Summary

Zero-port cycle. Seven commits are rejected and two are not applicable, so nothing is ported and no code changes.

- Three commits extend the cloud computer-use recording stack with narration: `e58be681a` (a `narrate` tool and a `Narrate` agent action), `1250905b1` (speech mixed into the recording), and `ac3dccad3` (speech that outlasts the video). The fork carries none of that stack.
- `52ab0f625` adds Antigravity as a harness of the agent SDK's ACP client, for cloud runs.
- `7afd8a155` and `0e8d0b136` edit bundled skills, and `b80f2ff3f` edits the warp-server API client.
- `44784ab29` and `576c20c7c` are not applicable: the first edits a settings file the fork does not have, and the second changes a code path that the fork's only non-GUI modes never reach.

Of the 117 distinct paths the range touches, 29 exist in this fork and 88 do not. The 29 are touched by four commits (`e58be681a` 21, `1250905b1` 3, `52ab0f625` 5, `576c20c7c` 2), and none of their hunks has an anchor in the fork's files: `git apply --check` fails on every one, and the lines each patch removes are absent from the fork's copy (the 0-of-N counts under each commit below). The one partial exception is two closing `};` lines in `app/src/pane_group/mod.rs`, which match everywhere.

The range changes no manifest, toolchain, formatter, or build profile of a retained crate. Its two `Cargo.lock` hunks and its manifest hunks belong to packages this fork does not carry: the `warp_multi_agent_api` revision pin, the `computer_use_narration` feature of `app`, `futures-lite` for `computer_use_mcp`, and the Linux, FreeBSD, and Windows recording dependencies of `computer_use`.

The upstream tip was `576c20c7c` when the cycle began, when the suite ran, and when it was checked before this document was committed.

## Commit-by-Commit

### `e58be681a` Capture timestamped narration cues during cloud computer use (#17233) — rejected

What it does. It adds a `Narrate { text }` variant to `AIAgentActionType` and a `Narrate(NarrateResult)` variant to `AIAgentActionResultType`, a `RecordingActionLog` of `NarrationCue`s on the recorder clock (`crates/computer_use/src/recording_action_log.rs`, new), and a `narrate` tool in the `computer_use_mcp` router. The tool is exposed only when `FeatureFlag::ComputerUseNarration` is enabled and the destination is `RecordingDestination::OzRun`; the native controller checks conversation ownership and cloud-run eligibility (`ambient_agent_task_id.is_some()`). The flag is mapped from a new `computer_use_narration` Cargo feature in `app/src/features.rs` and listed in `DOGFOOD_FLAGS`. The commit also moves the `warp_multi_agent_api` pin to warpdotdev/warp-proto-apis#424.

Runtime owner. A cloud agent's tool call during a cloud computer-use recording, over the old Warp Agent action protocol, the computer-use recording stack, `computer_use_mcp`, and ambient-agent task identity. Each of these is a removed surface here, and the pull request says the tool targets cloud recordings.

Paths. 52, of which 31 are absent here: the conversion layer under `app/src/ai/agent/api/`, `conversation_yaml.rs`, the task helper, the agent SDK driver output, the recording executors and controller under `app/src/ai/blocklist/action_model/`, `handoff/touched_repos.rs`, `app/src/features.rs` and the new `app/src/features_tests.rs`, the action-result conversions, `crates/computer_use/src/recording_*` (four files, two new), all of `crates/computer_use_mcp/` (eight), and `crates/warp_tui/src/tool_call_labels.rs`.

The 21 present paths. Fifteen of them add a `Narrate` arm to a match, next to `StartRecording` and `StopRecording` arms that this fork never carried: `crates/ai/src/agent/action/mod.rs` and `action_result/mod.rs` (the variants themselves), `app/src/ai/agent/redaction.rs`, `blocklist/action_model/execute.rs` (three matches, which route `Narrate` to the `stop_recording_executor`), `blocklist/block.rs`, `blocklist/block/view_impl/output.rs`, `blocklist/hooks/pre_tool.rs` and `tool_result.rs` (three matches), `blocklist/persistence.rs`, the five Cursor hooks adapter files under `crates/ai/src/hooks/adapters/cursor/`, and the hooks test adapter. The other six are the two manifest and lockfile pins of `warp_multi_agent_api`, the `app/Cargo.toml` feature, `app/src/lib.rs` (an argument of `run_computer_use_mcp`), `crates/computer_use/src/lib.rs` (the `NarrationCue` re-export), and `crates/warp_features/src/lib.rs` (the flag and its `DOGFOOD_FLAGS` entry, placed after `VideoRecordingEndCard`).

Anchors. `StartRecording`, `StopRecording`, `Narrate`, `NarrationCue`, `RecordingActionLog`, `ComputerUseNarration`, `computer_use_narration`, `run_computer_use_mcp`, `computer_use_mcp`, `warp_multi_agent_api`, `VideoRecordingEndCard`, `ambient_agent_task_id`, and `RecordingDestination` have no occurrence in the fork's code, manifests, lockfile, scripts, workflows, or resources. The fork's hooks files do carry the functions the patch edits (`permission_floors`, `shell_progress`, `ran_and_returned`, `tool_input`, `tool_name`, `tool_parts`, `test_tool_name`), so these are new arms for a variant the fork's enums do not have, not a missing match.

### `1250905b1` Mix synchronized speech into narrated computer-use demos (#17234) — rejected

What it does. It adds `crates/computer_use/src/recording_narration.rs`, which schedules the cues of `e58be681a`, and mixes synthesized speech into the finished MP4 in `recording_post_process.rs` by streaming PCM into FFmpeg. The speech comes from a warp-server endpoint (`POST /internal/computer-use/narration`), reached through a hidden `harness_support` command of `crates/warp_cli` and the agent SDK, and through `app/src/server/server_api/harness_support.rs`. The recorder sends the script over stdin, "not through process arguments".

Paths. 21, of which 18 are absent here: the agent SDK (`harness_support.rs`, `mod.rs`, `telemetry.rs`), the server API, the recording finalize path, and the recording, overlay, and post-process modules of `computer_use` and `computer_use_mcp`.

The 3 present paths. `Cargo.lock` gains `"futures-lite 1.13.0"` in the dependency list of `computer_use_mcp`, a package the fork's lock does not have. `crates/computer_use/Cargo.toml` adds `io-util` to the `tokio` features and `tempfile` to the Linux, FreeBSD, and Windows target sections; the fork's manifest has `tokio` with `["rt", "macros"]`, `tempfile` already in its main dependencies, and no target section. `crates/computer_use/src/lib.rs` declares `recording_narration` and exports `prepare_narrated_recording`; the fork's crate has no recording module. The two added lines that do occur in the fork's manifest are the two `tempfile.workspace = true` lines.

Runtime owner. The cloud computer-use recorder and a warp-server text-to-speech endpoint. Rejected with the rest of the narration series.

### `44784ab29` Update incorrect detection Typeform URL in settings (#17251) — not applicable

What it does. It changes the target of the "Let us know" link of the natural-language-detection setting from `https://warpdotdev.typeform.com/to/offrTIpq` to `https://form.typeform.com/to/offrTIpq`, in two places.

Paths. One, `app/src/settings_view/warp_agent_page.rs`, which this fork does not have; the commit says it updated both the AgentView and the legacy copies of the widget, and both are in that file.

What exists here. `typeform` occurs once in the fork outside `docs/`, in the binary fixture `crates/integration/tests/data/restored_settings.sqlite`, and the fork's blob (`b78547178c`) is the same as upstream's at this commit and at the fork baseline `19659d12`. The fixture is read by `crates/integration/src/test/session_restoration.rs`. No settings code of the fork builds this link, so there is no occurrence to update.

### `7afd8a155` Support Factory-scoped validation in the factory-files skill (#17217) — rejected

What it does. It extends the bundled `factory-files` skill: the validator sends local blueprint prompt files to the server for diagnostics, handles HTTP 401 and 403, and the documentation is updated. The description says "Scoped validation requires the companion warp-server endpoint".

Paths. Four, none of them here: `resources/bundled/skills/factory-files/SKILL.md`, `references/validation.md`, `scripts/validate_factory_files.py`, and `script/test_factory_files_skill.py`. The fork removed `resources/` with the app-bundled skills; `factory-files` has no occurrence in its code.

### `b80f2ff3f` [REMOTE-3965] Preserve sanitized request-layer failure category in task git credentials errors (#17221) — rejected

What it does. Errors from fetching a task's git credentials gain a fixed-vocabulary, secret-free category for workload-token, GraphQL or HTTP, transport, and auth failures.

Paths. Three, none of them here: `app/src/server/server_api/ai.rs`, `ai_tests.rs`, and `app/src/ai/agent_sdk/driver/error_classification_tests.rs`. `TaskGitCredentials` and `credential_request_error` have no occurrence in the fork's code. The only code hit for `server_api` is the same binary settings fixture as above.

Runtime owner. The warp-server API client behind cloud agent runs, where the task's git credentials are fetched; the 2026-11-27 and 2026-12-19 audits rejected the two earlier commits on that credential path. Nothing reduces to a retained local utility: the fork's only git-identity-aware path is the local code-review dialog (`app/src/code_review/git_dialog/mod.rs`).

### `0e8d0b136` Clarify human blockers in bundled harness skills (#17161) — rejected

What it does. It rewrites instructions in two bundled harness skills about when a parent or child agent should report itself blocked while a human decision is outstanding.

Paths. Two, neither here: `resources/bundled/harness_skills/oz-finish-task/SKILL.md` and `wait-for-events/SKILL.md`. They instruct cloud orchestration runs; skills belong to the ACP agent process in this fork.

### `ac3dccad3` Keep narration audible when speech outlasts the recording (#17255) — rejected

What it does. When the last narration cue runs past the video, the recorder now recovers lead-in footage and holds the last frame instead of falling back to a silent file, and the MCP tool asks for shorter cues.

Paths. Four, none of them here: `crates/computer_use/src/recording_narration.rs`, `recording_narration_tests.rs`, `recording_post_process.rs`, and `crates/computer_use_mcp/src/server.rs`. It is the follow-up to `1250905b1` and shares its runtime owner.

### `52ab0f625` Add Antigravity ACP-only third-party agent harness (#17240) — rejected

What it does. It adds `Harness::Antigravity` (`config_name = "antigravity"`) to `crates/warp_cli`, as a harness of the agent SDK's ACP client: the SDK manifest registers `antigravity acp` as the default adapter, model and reasoning are configured through ACP, and the client sends Warp's system prompt on `session/new` as `_meta.antigravity.systemPrompt.append`. A new `antigravity.rs` writes `{"modelProvider": "gemini"}` into `$HOME/.gemini/antigravity-cli/settings.json` and publishes the bundled harness skills to `~/.gemini/config/skills/`. A managed `LlmProviderApiKey` for `google` becomes `GEMINI_API_KEY`, and the GraphQL execution config and cloud conversation history learn `ANTIGRAVITY`.

Paths. 42, of which 37 are absent here: the agent SDK (17 files: the driver and its tests, `mcp_startup.rs`, the execution config and its tests, `mod.rs`, and eleven harness files, two of them new), orchestration (six), the ambient-agent terminal view (three), `auth_secret_types.rs`, `harness_availability.rs`, `harness_display.rs`, `local_harness_setup.rs`, the local harness pane launch, the server API, `crates/graphql` (two), the GraphQL schema, `crates/warp_tui`, and `crates/warp_cli/src/agent.rs`.

The 5 present paths. Each hunk has no anchor:

- `app/src/ai/agent/conversation.rs` adds a variant to `AIAgentHarness`. That enum has no occurrence in the fork.
- `app/src/ai/blocklist/history_model/conversation_loader.rs` adds it to the server-conversation loader. `load_conversation_from_server` has no occurrence in the fork.
- `app/src/ai/conversation_details_panel.rs` adds it to a match over `warp_cli` harnesses. `Harness::Gemini` has no occurrence in the fork; the fork removed `warp_cli::agent::Harness`.
- `app/src/pane_group/mod.rs` replaces two matches over `cli_conversation.metadata.harness` with `Harness::from`. `CloudConversationData` has no occurrence in the fork; the only removed lines present in its file are the two closing `};`.
- `app/src/terminal/cli_agent.rs` maps `Harness::Antigravity` to `CLIAgent::Antigravity` in a match over `warp_cli` harnesses. The fork has `CLIAgent::Antigravity` since the 2026-10-16 port of the CLI agent, but nothing that converts a `warp_cli` harness to it.

Runtime owner. Cloud agent runs over the removed agent SDK: managed secrets, bundled skills, the GraphQL schema, orchestration, and `warp_isolation_platform`. This fork's ACP client writes no agent configuration and publishes no skills, the same boundary that rejected the Codex harness `config.toml` writer on 2026-12-11.

Adapter classification. The rule for harness commits that classify one adapter's session updates does not apply: this commit classifies no session update. Its description defers cost attribution (`SessionUpdate::UsageUpdate`) to a stacked follow-up, which is warp-server usage tracking and would be rejected for that reason. The system-prompt change delivers Warp's cloud-run prompt, which this fork has no source for: its client builds `NewSessionRequest` with the working directory alone (`app/src/ai/acp/model.rs`), and `claude_system_prompt` and `supports_system_prompt` have no occurrence in its code.

The adapter itself is already available here. The registry this fork loads (`https://cdn.agentclientprotocol.com/registry/v1/latest/registry.json`, fetched on 2026-12-22) lists `antigravity-acp`, "Google Antigravity" 1.5.32, among its 46 agents, so an ACP conversation with Antigravity is configured through ACP settings and needs none of this commit.

### `576c20c7c` Keep terminal pane open on shell exit in autonomous modes (#17256) — not applicable

What it does. In `handle_terminal_view_event`, the `Event::Exited` arm returns before `close_pane` when `AppExecutionMode::as_ref(ctx).is_autonomous()`, so the pane stays open on shell exit in autonomous modes and desktop behavior is unchanged. The description gives the reason: when a setup command exits the shell in the SDK or daemon mode, closing the pane tears down the window while driver teardown is still running, which panics with `window does not exist`. A second change makes the agent SDK driver's `set_harness_commit_attribution` return when the terminal window is already closed. The commit adds three unit tests: one for that driver guard, one for the new pane behavior, and one for the unchanged desktop behavior.

Paths. Four. `app/src/ai/agent_sdk/driver.rs` and `driver_tests.rs` are absent here.

The 2 present paths:

- `app/src/pane_group/pane/terminal_pane.rs` adds the six-line guard. This fork has no `is_autonomous()`: its `ExecutionMode` is `App | Headless`, where `Headless` covers the remote-server proxy and daemon (`app/src/lib.rs`), because the SDK mode is removed. Upstream's autonomous set is `Sdk | RemoteServerDaemon`, so the fork's counterpart of the guard would be its headless mode, and that mode never reaches the arm. `launch()`'s daemon branch only calls `remote_server::unix::launch_daemon`, which registers the `ServerModel`; that model runs commands through `executor.execute_local_command` and `app/src/remote_server/` and `crates/remote_server/` contain no reference to a `PaneGroup`, a `TerminalView`, or a terminal driver; the headless event loop of `crates/warpui/src/platform/headless/` calls `initialize_app` and then processes events. A terminal pane exists in this fork only inside a GUI window, where the guard is false upstream as well. The teardown the guard protects is the agent SDK driver's, which is removed.
- `app/src/pane_group/mod_tests.rs` adds the two tests and their fixture. The first needs `ExecutionMode::Sdk`, which the fork does not have. The second, `app_mode_closes_bootstrapped_terminal_pane_on_shell_exit`, pins existing behavior and is the control half of the pair; it was not carried on its own.

## Known Gaps

The code tree is the one verified on 2026-12-20, so every gap recorded in that audit still applies. No gap was added or closed this cycle.

- From the 2026-12-18 cycle, unchanged: this fork's ACP client reports an adapter that answers `initialize` or `session/new` with an error response as `AcpEvent::Failed` carrying only the error's text. The adapter's stderr reaches that message only when the process exits with a non-zero status, and then unbounded and unredacted (`agent-client-protocol-tokio` 0.11.1). Upstream's harness has carried a bounded, redacted stderr excerpt in `HarnessAuthCheckFailed` since `a443341c7`; there is no shared code between the two clients, so this would be a change to this fork's client rather than a port.
- From the 2026-12-17 cycle, unchanged: upstream added no test for the `sync_queue.rs` change and neither does this fork. The window is an interleaving of two threads. `cancel_all_cancels_running_and_queued_tasks` asserts the outcome the race breaks, after a 50 ms sleep, so it can fail on the code before the port but only by chance. The race was not reproduced.
- From the 2026-12-16 cycle, unchanged: `BlockList::insert_restored_block` and `BlockList::create_restored_command_block` are `pub` and have no caller in this fork. An upstream change confined to them (`51c1d3a1d`, `5bc220b85`) has no runtime effect here until a caller is ported.
- From the 2026-12-16 cycle, unchanged: `app/src/ai/blocklist/hooks/prompt.rs` differs from upstream's by the native-wait pieces listed in that audit, and this fork's `PromptDecision::Halted` is a tuple variant where upstream's carries the ticket and a reason. A later upstream hunk in `prepare_turn`, `prompt_dispatch`, or `PromptOutcome` conflicts on those lines.
- Unchanged from 2026-12-15: this fork's lock pins `chacha20` 0.10.2 where upstream's pins the yanked 0.10.0.
- Unchanged from 2026-12-14: `set_edit_buffer_text_for_test` on `QueuedPromptsPanelView` is never used.
- Unchanged from 2026-12-14: this fork carries 11 of the 40 tests of upstream's `queued_prompts_tests.rs`. Eleven of the 29 missing tests exercise behavior this fork keeps and need two test helpers.
- Unchanged from 2026-12-10: pi-acp's other non-model chunks that carry no `_meta` are rendered as agent output, the two Pi drops are keyed on the registry id `pi-acp`, and an extension failure that pi-acp tags as a notification with level `error` is dropped with the rest.
- Unchanged: a test-only build (`cargo nextest run -p warp`) reports `unused dependency embed_plist` for the `warp` manifest. It is a false positive of Cargo's `unused_dependencies` lint: the only user is the `warply` binary, which has `test = false`, so a test build never compiles it. `cargo build -p warp --all-targets` reports nothing.
- Unchanged, as last counted on 2026-12-13 and not recounted since: `clippy::collapsible_if` fires about 770 times across 274 files, because the edition-2024 port did not take `abea51cd1`'s let-chain collapse.
- Unchanged: `block v0.1.6` is reported by Cargo as rejected by a future Rust version.
- Unchanged warnings: `TerminalView::has_queued_command_in_flight` in `app/src/terminal/view.rs` is never used, because its one upstream caller is the read-only shared-session viewer, which this fork removed. The other 44 sites are 34 dead-code and unused-binding sites in `warp`, 1 in `ai`, 1 in `remote_server`, and the 8 `unsafe_op_in_unsafe_fn` in `warpui`. 20 of them are the unused bindings of one destructuring in `app/src/terminal/input/slash_commands/mod.rs`. There is also the linker note about the oversized `__eh_frame` section of the `warply` binary.
- Unchanged and not a defect: `script/install_cargo_binstall` lists one Windows and two Linux cargo-binstall archives with their SHA-256 pins. Nothing in this fork runs on those platforms.
- Unchanged: nextest reports `LEAK` when a test's stdout and stderr are still open 100 ms after the test process has exited, and counts such a test as passed. None was reported this cycle: the full run's log has no `LEAK` line.
- Unchanged: `test_open_slash_command_clears_buffer_on_success` and `test_open_slash_command_expands_tilde` create `$TMPDIR/test_file.txt` and `~/warp_tilde_test_file.txt`, so two `warp` suites running at the same time on one machine make each other fail. Neither fails in a single-suite run.

## Restored-Surface Scans

The three `AGENTS.md` scans, run as content deltas between `main` and a probe commit that holds this cycle's two documentation changes, with `git grep` under `bash` (ref and line number ignored): all three are identical to `main` (248, 7, and 16 hits). Both sides are commit objects, and the probe differs from `main` only under `docs/agents-wiki/`. The negative control holds: `v2026.12.05` against `main` reports `scan1: DELTA base=228 head=248`, and the 20 added lines are in `crates/warpui_core/src/core/ref_count_tests.rs`. The skill's literal `rg` commands give 254, 7, and 16, the same as on 2026-12-20. `rg` prints the same hits in a different order from one run to the next on this machine, so the outputs are compared as sorted sets, where they are identical.

This cycle adds no code and no `cfg(windows)` or `cfg(not(windows))` line.

## Verification

All cargo commands ran on Rust 1.100.1 with `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_INCREMENTAL=0`, and `--locked`, from a clean `target/`, in one pass; each cargo step ran under a guard that stops it below 1.5 GiB of free space, and the guard did not trip. The tree is `main` at `bef470e80` (tree `e53a6e51e`), on the merge branch. This cycle's commit adds only this document and one line to the README index, both under `docs/agents-wiki/`. The suite is the per-port sequence of the skill, with the full `warp` suite under `--no-fail-fast`:

| Step | Result | Time |
| --- | --- | --- |
| `cargo fmt -- --check` | passed | 5 s |
| `cargo metadata --locked` | passed | 1 s |
| `cargo check -p warp --all-targets` | passed | 65 s |
| `cargo check --workspace --all-targets` | passed | 54 s |
| nextest, the skill's focused filter | 162 passed | 82 s |
| nextest, full `warp` suite | 3285 passed, 3 skipped | 26 s |
| `cargo build -p warp --all-targets` | passed | 5 s |
| `script/lint_shellcheck` | passed | 1 s |

Every step passed. The focused run's time includes the build of the test binaries. Neither nextest run reported a `FAIL`, `LEAK`, timeout, or signal.

On the same tree:

- `cargo build -p warp --all-targets --message-format short` — passed. No `unused_dependencies` warning in this build; the two test-only builds report the `embed_plist` one named under Known Gaps.
- `script/lint_shellcheck` — passed under ShellCheck 0.11.0 (empty output, exit 0).
- The warning site list is the same 45 as on 2026-12-20 in both checks, at the same positions: 35 in `app/`, 1 in `crates/ai`, 1 in `crates/remote_server`, and 8 `unsafe_op_in_unsafe_fn` in `warpui`. No step reported an error.
- `target/` was 5.2 GiB at the end (`du -sh`). The data volume had about 52 GiB free when the suite began and 48 GiB at its end.

The integration tests were not run; they need the GUI harness, which cannot run in a headless session. This cycle changes no code.

## Tag

`v2026.12.21` on `main` via `merge/upstream-2026-12-21` merged with `--no-ff`; `cargo clean` runs after the push.
