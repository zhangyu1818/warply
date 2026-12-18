# Upstream Master Audit — 2026-12-18

Incremental audit for `25b59bbc8..upstream/master` (`6d363ca25`, 3 commits). The previous audit is `upstream-master-audit-2026-12-17.md`.

## Summary

Zero-port cycle. None of the three commits changes code that this fork has, so nothing is ported and no code changes.

- `09422e8b0` removes a feature flag this fork never carried, from a stack this fork never had (skills resolved by warp-server for Factory imports).
- `a443341c7` fixes the agent SDK's driver, its ACP harness runner, and the cloud shared-session prompt path. All nine paths are in code that was removed at the baseline.
- `6d363ca25` removes the Referrals panel, its wiring, and the `validator` dependency. This fork removed all of it at its baseline.

Of the 33 paths the three commits touch, 13 exist in this fork and 20 do not. 26 are under `app/src/`, 8 of them in the removed `app/src/ai/agent_sdk/`. Two are the app manifest and the lockfile (`app/Cargo.toml` and `Cargo.lock`), both only dropping `validator`. No commit changes the toolchain, a script, or a workflow, and no commit is empty.

For each of the 13 fork-present paths, no line that the patch removes and that names the removed surface is in the fork's file. The removed lines that do occur in the fork's files are ones such as `[[package]]`, `]);`, and `&mut self,` that occur in any file. None of the 13 patches applies.

The upstream tip was `6d363ca25` when the cycle began, when the suite ran, and when it was re-checked before the merge.

## Commit-by-Commit

### `09422e8b0` Load imported Factory skills without a client flag (#17227) — rejected

`25b59bbc8` (rejected on 2026-12-17) put the skills that a Factory's imports select behind the flag `FactoryImportedSkillReferences`, off by default. The commit removes the flag. The execution bootstrap query now always selects `factorySkillReferences`; when a server released before that field rejects the query, the client sends it once more without the field and the run loads no imported skills.

Five of the six paths are fork-absent: `app/src/ai/agent_sdk/execution_config.rs` and `execution_config_tests.rs`, `app/src/server/server_api/ai.rs` and `ai_tests.rs`, and `crates/graphql/src/api/queries/execution_config.rs`. The sixth, `crates/warp_features/src/lib.rs`, is edited only to delete the flag's doc comment and variant. `FactoryImportedSkillReferences`, `factorySkillReferences`, `imported_skill_references`, `factory_skill_dirs`, `unknown_factory_skill_references_schema`, `ExecutionBootstrap`, and `build_with_capabilities` have no occurrence in the fork's code, at `main` and at the baseline `19659d12`. None of the three removed lines is in the fork's file, and the patch does not apply.

The references reach the client through a warp-server response field that this fork never requests, and skills belong to the ACP agent process here. There is no gate to remove and no reader for the field.

### `a443341c7` Fix ACP clean-shutdown exit handling, exiting-run follow-up rejection, and handshake stderr logs (REMOTE-4009) (#17218) — rejected

The commit fixes three failures seen in upstream's staged end-to-end runs of the agent SDK, and each is read from the diff against this fork's code.

All nine paths are fork-absent. Six are under `app/src/ai/agent_sdk/`: `driver.rs`, `driver_tests.rs`, `driver/harness_outcome.rs`, `driver/harness_outcome_tests.rs`, `driver/harness/acp/mod.rs`, and `driver/harness/acp/mod_tests.rs`. The other three are `app/src/ai/blocklist/controller/shared_session.rs`, `app/src/ai/blocklist/controller_tests.rs`, and `app/src/terminal/local_tty/terminal_view_adaptor.rs`. `AgentDriver`, `AgentDriverError`, `AcpHarnessRunner`, `HandshakeError`, `HarnessSetupStage`, `HarnessCleanupDisposition`, `finish_harness_run`, `shutdown_requested`, `block_output_plaintext`, `prepare_harness_failure_output`, `native_prompt_conversation_id`, `idle_on_complete`, `OrchestrationEventService`, `is_conversation_exiting`, `rejects_shared_session_prompts`, `execute_warp_agent_prompt_from_shared_session_injection`, and `send_agent_prompt_rejection` have no occurrence in the fork's code, at `main` and at the baseline.

Exit status after a shutdown the driver asked for. `finish_harness_run` turned a non-zero exit code into `HarnessCommandFailed` even when the driver itself had asked the harness to shut down after the run had settled, and the cleanup dropped the resumption state. The commit adds a `shutdown_requested` flag: such an exit is logged and the settled status and resumption state are kept.

This fork's ACP client has no step that maps the adapter's exit status to the status of a run, so the defect has no counterpart. `run_conversation_session` in `app/src/ai/acp/model.rs` takes the outcome of a turn from its `session/prompt` response: a `stop_reason` of `cancelled` publishes `AcpEvent::Cancelled`, any other publishes `AcpEvent::Completed`. A connection that ends with an error while no prompt is active is logged (`ACP: adapter connection ended while idle`) and publishes nothing. The client also has no resumption state to keep or drop.

Follow-ups during a run's exit. `rejects_shared_session_prompts` also rejects when `OrchestrationEventService::is_conversation_exiting` returns true for the conversation, and `terminal_view_adaptor.rs` answers a shared-session prompt with `AgentPromptFailureReason::InvalidConversation` instead of accepting it. The same commit stops sharing the terminal session at the end of a run unless a setup failure retains it, and skips the one-second post-exit pause when a positive `idle_on_complete` window is set.

A shared-session prompt is one that a viewer of a cloud-shared terminal sends through the removed `terminal_view_adaptor.rs` network path. This fork has no shared sessions, no orchestration event service, and no server-injected follow-ups. Prompts queued locally go through `QueuedQueryModel`, which the commit does not touch. The post-exit pause and `idle_on_complete` belong to the ambient agent lifecycle.

Stderr on a handshake failure. The ACP harness runner now reads the plaintext of the terminal block the adapter was launched in, bounds and redacts it with `prepare_harness_failure_output`, logs it, and appends it to the detail of `HarnessAuthCheckFailed` (the harness's `-32000` error code, with which it refuses a session for lack of credentials).

This fork's client launches the adapter as a piped subprocess through `agent_client_protocol_tokio::AcpAgent`, not in a terminal block. An error from `initialize` or `session/new` ends the connection task and is published as `AcpEvent::Failed` with `err.to_string()`. The crate collects the adapter's stderr and puts it, unbounded and unredacted, into the error it returns when the process exits with a non-zero status; an error response to `initialize` carries no stderr. So an adapter that refuses the handshake with an error response is reported here with less detail than upstream now reports. No line of the upstream hunks has a counterpart in this fork's client: each names the harness runner, its handshake error and stage types, or the terminal block. Adding the detail here would be a new implementation in this fork's client, not a port of the commit, so it is recorded and not done.

Commit attribution. One further hunk of `driver.rs` seeds `committed_conversation_id` from the conversation bound before the run starts (`native_prompt_conversation_id`), so that a commit made during the run is attributed to it. That binding belongs to the native Warp Agent's conversation, and `on_commit` runs on the orchestration service's exit-commit handle; neither exists here.

The six tests the commit adds (`acp_auth_check_detail_appends_redacted_stderr_excerpt`, `driver_initiated_shutdown_with_nonzero_exit_preserves_success_and_resumption`, `pre_settlement_nonzero_exit_fails_and_drops_resumption`, `oz_post_exit_flush_delay_skips_sleep_after_positive_idle_window`, `end_of_run_teardown_stops_shared_session_unless_retained_for_setup_failure`, and `exiting_conversation_rejects_shared_session_prompt_without_queueing`) exercise those paths.

The commit does not classify the session updates of an adapter, so the rule that made `112103428` and `9e57f4f6a` port candidates (2026-12-10) does not reach it.

### `6d363ca25` Remove the Referrals panel from desktop Settings (#17231) — not applicable

Upstream removes the Referrals settings page as the referral program winds down, with the "Earn rewards" row of the Account page, the `ReferAFriend` item of the macOS app menu, the "Invite a friend to Warp" button of the Resource Center, the "Invite a friend" item of the workspace's user menu, the `ShowReferralSettingsPage` and `ReferAFriend` actions, their editable bindings, the `send_referral_invite_emails` mutation, and the `validator` dependency whose one user was the page (`use validator::ValidateEmail`). A saved session or Warp Control request for the old page now opens Account instead.

This fork is already in that state. The referrals page, its actions and bindings, and `validator` have no occurrence in the fork's code at `main` or at the baseline `19659d12`: `validator` is in neither `app/Cargo.toml` nor `Cargo.lock`, `ShowReferralSettingsPage`, `ReferAFriend`, `SettingsSection::Referrals`, `referrals_page`, `ReferralsPage`, `EarnRewardsWidget`, `REFERRAL_CTA`, `SECTION_SPACING_BOTTOM`, `render_invite_button`, `SEND_SVG_PATH`, `send_referral_invite_emails`, and `get_referrals_client` have no text occurrence under `app/` or `crates/`. The only matches for `referral` are bytes inside the SQLite fixtures of `crates/integration/tests/data/`.

Of the 18 paths, 6 are fork-absent: `app/src/settings_view/referrals_page.rs`, `app/src/settings_view/main_page.rs`, `app/src/settings_view/mod_tests.rs`, `app/src/server/server_api/referral.rs`, `crates/graphql/src/api/mutations/mod.rs`, and `crates/graphql/src/api/mutations/send_referral_invite_emails.rs`.

The other 12 exist: `Cargo.lock`, `app/Cargo.toml`, `app/src/app_menus.rs`, `app/src/resource_center/main_page.rs`, `app/src/resource_center/section_views/mod.rs`, `app/src/settings_view/mod.rs`, `app/src/settings_view/settings_page.rs`, `app/src/util/bindings.rs`, `app/src/workspace/action.rs`, `app/src/workspace/mod.rs`, `app/src/workspace/view.rs`, and `crates/integration/src/test/session_restoration.rs`. Each patch removes only wiring that this fork does not have, and `git apply --check` fails for all 12. Two details of the commit have a fork counterpart worth naming:

- Upstream's slug mapping sends `"Referrals"` to `SettingsSection::Account`. This fork has no `from_slug` and no Referrals section, so there is no old slug to redirect.
- Upstream's `test_restore_snapshot_with_settings_page` expects `SettingsSection::Account`. This fork's copy of the test already expects `SettingsSection::AI`.

Nothing is left in this fork for the commit to remove.

## Known Gaps

- Recorded this cycle, not introduced by it: this fork's ACP client reports an adapter that answers `initialize` or `session/new` with an error response as `AcpEvent::Failed` carrying only the error's text. The adapter's stderr reaches that message only when the process exits with a non-zero status, and then unbounded and unredacted (`agent-client-protocol-tokio` 0.11.1). Upstream's harness has carried a bounded, redacted stderr excerpt in `HarnessAuthCheckFailed` since `a443341c7`; there is no shared code between the two clients, so this would be a change to this fork's client rather than a port.
- From the 2026-12-17 cycle, unchanged: upstream added no test for the `sync_queue.rs` change and neither does this fork. The window is an interleaving of two threads. `cancel_all_cancels_running_and_queued_tasks` asserts the outcome the race breaks, after a 50 ms sleep, so it can fail on the code before the port but only by chance. The race was not reproduced here.
- From the 2026-12-16 cycle, unchanged: `BlockList::insert_restored_block` and `BlockList::create_restored_command_block` are `pub` and have no caller in this fork. An upstream change confined to them (`51c1d3a1d`, `5bc220b85`) has no runtime effect here until a caller is ported.
- From the 2026-12-16 cycle, unchanged: `app/src/ai/blocklist/hooks/prompt.rs` differs from upstream's by the native-wait pieces listed in that audit, and this fork's `PromptDecision::Halted` is a tuple variant where upstream's carries the ticket and a reason. A later upstream hunk in `prepare_turn`, `prompt_dispatch`, or `PromptOutcome` conflicts on those lines.
- Unchanged from 2026-12-15: this fork's lock pins `chacha20` 0.10.2 where upstream's pins the yanked 0.10.0.
- Unchanged from 2026-12-14: `set_edit_buffer_text_for_test` on `QueuedPromptsPanelView` is never used.
- Unchanged from 2026-12-14: this fork carries 11 of the 40 tests of upstream's `queued_prompts_tests.rs`. Eleven of the 29 missing tests exercise behavior this fork keeps and need two test helpers.
- Unchanged from 2026-12-10: pi-acp's other non-model chunks that carry no `_meta` are rendered as agent output, the two Pi drops are keyed on the registry id `pi-acp`, and an extension failure that pi-acp tags as a notification with level `error` is dropped with the rest.
- Unchanged: a test-only build (`cargo nextest run -p warp`) reports `unused dependency embed_plist` for the `warp` manifest. It is a false positive of Cargo's `unused_dependencies` lint: the only user is the `warply` binary, which has `test = false`, so a test build never compiles it. `cargo build -p warp --all-targets` reports nothing.
- Unchanged: `clippy::collapsible_if` fires about 770 times across 274 files, because the edition-2024 port did not take `abea51cd1`'s let-chain collapse.
- Unchanged: `block v0.1.6` is reported by Cargo as rejected by a future Rust version.
- Unchanged warnings: `TerminalView::has_queued_command_in_flight` in `app/src/terminal/view.rs` is never used, because its one upstream caller is the read-only shared-session viewer, which this fork removed. The other 44 sites are 34 dead-code and unused-binding sites in `warp`, 1 in `ai`, 1 in `remote_server`, and the 8 `unsafe_op_in_unsafe_fn` in `warpui`. 20 of them are the unused bindings of one destructuring in `app/src/terminal/input/slash_commands/mod.rs`. There is also the linker note about the oversized `__eh_frame` section of the `warply` binary.
- Unchanged and not a defect: `script/install_cargo_binstall` lists one Windows and two Linux cargo-binstall archives with their SHA-256 pins. Nothing in this fork runs on those platforms.
- Unchanged: nextest reports `LEAK` when a test's stdout and stderr are still open 100 ms after the test process has exited, and counts such a test as passed. None was reported this cycle.
- Unchanged: `test_open_slash_command_clears_buffer_on_success` and `test_open_slash_command_expands_tilde` create `$TMPDIR/test_file.txt` and `~/warp_tilde_test_file.txt`, so two `warp` suites running at the same time on one machine make each other fail. Neither fails in a single-suite run.

## Restored-Surface Scans

The three `AGENTS.md` scans, run as content deltas between `main` and a probe commit that holds this cycle's two documentation changes, with `git grep` under `bash` (ref and line number ignored): all three are identical to `main` (248, 7, and 16 hits). Both sides are commit objects, and the probe differs from `main` only under `docs/agents-wiki/`. The negative control holds: `v2026.12.05` against `main` reports `scan1: DELTA base=228 head=248`. The skill's literal `rg` commands give 254, 7, and 16, the same as on 2026-12-17.

This cycle adds no code and no `cfg(windows)` or `cfg(not(windows))` line.

## Verification

All cargo commands ran on Rust 1.100.1 with `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_INCREMENTAL=0`, and `--locked`, from a clean `target/`. The tree is `main` at `2d21c8d8f` (tree `4b57a5777`), which this cycle does not change: its only commit adds this document and one line to the README index. The suite is the per-port sequence of the skill, with the full `warp` suite under `--no-fail-fast`:

| Step | Result | Time |
| --- | --- | --- |
| `cargo fmt -- --check` | passed | 6 s |
| `cargo metadata --locked` | passed | under 1 s |
| `cargo check -p warp --all-targets` | passed | 94 s |
| `cargo check --workspace --all-targets` | passed | 64 s |
| nextest, the skill's focused filter | 162 passed | 103 s |
| nextest, full `warp` suite | 3285 passed, 3 skipped | 25 s |
| `cargo build -p warp --all-targets` | passed | 3 s |
| `script/lint_shellcheck` | passed | under 1 s |

Every step passed. The two nextest times include the build of the test binaries.

On the same tree:

- `cargo build -p warp --all-targets --message-format short` — passed. No `unused_dependencies` warning in this build; the two test-only builds report the `embed_plist` one named under Known Gaps.
- `script/lint_shellcheck` — passed under ShellCheck 0.11.0 (empty output, exit 0).
- The warning site list is the same 45 as on 2026-12-17 in both checks, at the same positions: 35 in `app/`, 1 in `crates/ai`, 1 in `crates/remote_server`, and 8 `unsafe_op_in_unsafe_fn` in `warpui`. No step reported an error.
- The full suite and the focused run reported no `FAIL`, `LEAK`, timeout, or signal.
- `target/` was 6 GiB at the end and `cargo clean` removed 5.1 GiB (18,484 files). The data volume had 43 GiB free when the suite began and 40 GiB right after the clean.

The integration tests were not run; they need the GUI harness, which cannot run in a headless session. This cycle changes no code.

## Tag

`v2026.12.18` on `main` via `merge/upstream-2026-12-18` merged with `--no-ff`; `cargo clean` runs after the push.
