# Upstream Master Audit — 2026-12-08

Incremental audit for `46ce2b203..upstream/master` (`ab844123a`, 2 commits). The previous audit is `upstream-master-audit-2026-12-07.md`.

## Summary

Neither new commit is ported. The common-skills lock update (`6425862dd`) edits a file this fork does not have, and the session lifecycle-events negotiation (`ab844123a`) is cloud-execution orchestration against warp-server. Neither has a part that runs here.

The rest of this cycle dispositions the candidates the 2026-12-07 audit listed as still open from the 2026-06-04 list. Three are ported: the repository-roots reverse map (`2dde6964c`), portable custom-theme paths in the settings file (`6ab1c167c`), and the `open_file_editor` action URI (`e1be4179c`). Two turn out not to apply (`bef008ca1`, `3497d1844`), and the objc2 migration is left for a release that can be smoke-tested by hand. The `test-util` `unexpected_cfgs` warning from the previous audit's Known Gaps is fixed.

Two of the earlier classifications were corrected by reading the source rather than the conflict count. `2dde6964c` fixes a regression that never reached this fork, so its port is a structural sync rather than a bug fix. `6ab1c167c` is half cloud settings sync (rejected) and half settings-file storage that this fork keeps (ported).

## Commit-by-Commit

### `6425862dd` Update common skills lock for warpdotdev/common-skills#116 (#17071) — not applicable

The commit adds a `merge-risk` entry and refreshes three `computedHash` values in `skills-lock.json`, the lock file for the common skills Warp bundles from `warpdotdev/common-skills`. The file and the script that generates it (`scripts/update_common_skills_lock`) are absent in this fork, and app-managed skills are a removed surface, so there is nothing to apply.

### `ab844123a` Negotiate session lifecycle events, batch ACK echoed inputs, and suppress SSE lifecycle injection (#17022) — rejected

The commit lets a cloud execution ask warp-server to deliver its session lifecycle events over AgentWake, acknowledges echoed messages and lifecycle events in one batch request (`POST /api/v1/harness-support/inputs/delivered`), and stops injecting lifecycle events from the SSE stream once that is negotiated. Upstream's description names the paired warp-server stack as a deployment dependency.

- Ten of the twelve paths are fork-absent: `app/src/ai/agent_sdk/standby_test_support.rs`, both `orchestration_event_streamer` files, `app/src/features.rs`, the three `server_api` files, both `crates/graphql` files, and the GraphQL schema.
- The two fork-present files, `app/Cargo.toml` and `crates/warp_features/src/lib.rs`, receive only the registration of `FeatureFlag::SessionLifecycleEvents` ("Delivers cloud agent lifecycle events through typed shared-session wakes") and its cargo feature. Upstream inserts them between `session_agent_messages` and `create_environment_slash_command`; none of those neighbours exists here either, and the flag would have no reader.
- Every symbol the commit introduces or touches has zero occurrences in the fork, among them `OrchestrationEventStreamer`, `OrchestrationEventService`, `ServerApi` (`uses_session_lifecycle_events`, `mark_agent_inputs_delivered_for_task`), `ExecutionBootstrap`, `AmbientAgentTaskId`, and the `MessagesReceivedFromAgents`/`EventsFromAgents` output types.

The runtime owner is the old Warp Agent orchestration service, not a local or ACP path, and nothing in it reduces to a local utility.

## Ported From The Open Candidate List

### `2dde6964c` Fix working directories clean up (#11789) — adapted, ported as `2db75ddea`

`WorkingDirectoriesModel::repository_roots` becomes `PaneGroupRepositoryRoots`, a bidirectional map (pane group to ordered repository roots, repository path to pane groups) whose `set_paths` and `remove_pane_group` return the paths that no pane group references any more. `drop_unused_diff_state_models` takes those pre-filtered orphans instead of deciding for itself.

Upstream's commit fixes a regression: its `drop_unused_diff_state_models` had been changed to drop a shared `DiffStateModel` unconditionally, so closing one pane group broke the code review pane of another pane group viewing the same repository. That regression never reached this fork. Its `drop_unused_diff_state_models` kept the cross-pane-group check as a linear scan over `repository_roots`, and upstream's three end-to-end regression tests (`shared_diff_state_model_survives_when_other_pane_group_still_references_repo`, `diff_state_model_is_dropped_when_no_pane_group_references_repo`, `remove_pane_group_does_not_drop_diff_state_model_shared_with_other_pane_group`) pass on the code before this port. The port therefore changes no behavior; it adopts upstream's structure so that later upstream hunks on this file apply without hand-merging.

Cherry-picked with `git cherry-pick --no-commit`. `PaneGroupRepositoryRoots` and the call sites applied on their own. Three conflicts in `working_directories.rs`: the doc comment and body of `drop_unused_diff_state_models` take upstream's form, where the pre-filtered orphans replace this fork's `if` wrapper (the fork's comment on the code-review view cache is kept), and the forward set is updated through `set_paths`. The fork-only `update_repo_index_set` helper, which did the same retain-and-insert for `LocalOrRemotePath` sets, loses its only caller and is removed. The test file's import conflict keeps this fork's `warp_util::local_or_remote_path::LocalOrRemotePath` path.

`cargo nextest run -p warp -E 'test(pane_group::working_directories)'`: 13 passed (5 existing, 5 of upstream's unit tests for the new type, 3 end-to-end).

### `6ab1c167c` fix(themes): sync custom theme selections portably (#9728) — adapted, ported as `5243769a6`

A custom theme that lives under the themes directory is written to the settings file, and to serde, as a path relative to that directory (`base16/ocean.yml`), and such a stored path is read back against the themes directory. A theme stored with an absolute path keeps resolving as before and is rewritten relative the next time the file is saved; a theme outside the directory stays absolute. `CustomTheme` gets a manual `SettingsValue` impl for the file form, and its `path` field serializes through the same helpers.

The commit has two halves, and only one belongs here.

- Ported: the settings-file and serde half. This fork keeps `settings.toml`; `crates/settings/src/persistence.rs` and `registration.rs` read and write values through `from_file_value` and `to_file_value`, so the new impl is on a live path.
- Not ported: the cloud settings-sync half. `Theme::current_value_is_syncable`, `SystemThemes::current_value_is_syncable`, the new `settings/theme_tests.rs`, and `ThemeKind::is_custom_theme_reference_syncable`, whose only callers are that gate. This fork has no settings sync; `current_value_is_syncable`, `sync_to_cloud`, and `SyncToCloud` have no occurrences in it.

Two consequences inside the ported half. `custom_theme_path_is_portable` and the two foreign-absolute-path helpers it calls lose their production caller and are kept `#[cfg(test)]`, where upstream's tests use them as the reference model for the storage helpers. In the tests the two `assert_custom_theme_is_*_syncable` helpers and their calls go with the method they call, and the `#[cfg(windows)]` test module is left out.

Cherry-picked with `git cherry-pick --no-commit`. Git's rename detection maps upstream's `themes/theme_tests.rs` onto this fork's `theme_test.rs`; the import conflicts keep this fork's import order and its `warp_core::ui::color::OPAQUE` path. The fork's rustfmt breaks the longest test signature differently from upstream's committed text, so `cargo fmt` reformats that one line. The `#[cfg(not(windows))]` attributes on three backslash tests are upstream's and are kept as written; they are always true on the maintained platform.

23 of upstream's tests come over unchanged; `themes::theme::tests` now runs those 23 and the existing `in_memory_theme_generation_test`, all passing.

### `e1be4179c` Support warp://action/open_file_editor URIs (#10233) — adapted, ported as `a5836612b`

`<scheme>://action/open_file_editor?path=<absolute>[&line=N][&column=M]` opens a file in Warp's code editor at the given position. `path` must be absolute after `~` expansion, `line` and `column` are 1-based, and `column` requires `line`. The action is refused for anything that is not a file Warp can open in the editor, binary files included, and it never falls through to running the file in a session. With no window open it creates one. It is a local deep link that a shell function, a script, or an ACP agent can call; the fork already had every piece it uses (`CodeSource::Link`, `open_new_with_workspace_source`, `Workspace::open_file_with_target`) in the `file://` handler.

The three-way merge could not be used: it aligned upstream's cloud-action context (`CreateEnvironment`, `AutoHandoffToCloud`, `WindowBehaviorHint`) against code this fork deleted, and for the test file it pulled in upstream-only cloud and Drive link tests. Both files were reset and upstream's retained hunks were copied onto this fork's anchors from the upstream post-image. A line-by-line comparison of the result with upstream's diff shows only the expected differences.

- Not ported: the `WindowBehaviorHint` arm (this fork's `Action` has no `window_behavior_hint`), the `Notebook` branch of `classify_open_file_action` (no notebooks here), and rustfmt's re-indentation of the two cloud variants.
- `classify_open_file_action` takes upstream's flattened shape on this fork's two-argument signature. Routing is unchanged: `is_runnable_shell_script` is false for anything that is not a file, so non-files still reach `ExecuteInSession`.
- `ensure!` joins this fork's `anyhow` import for the new parser.
- In the tests the `#[cfg(windows)]` path of `open_file_editor_test_path` is dropped for the macOS-only target.

`cargo nextest run -p warp -E 'test(uri::)'`: 54 passed (12 new: 9 for the parser, 3 for `can_open_file_editor_path`).

## Not Applicable From The Open Candidate List

### `bef008ca1` Update file invalidation error logs (#11712)

The commit exists to keep repository paths out of Sentry: it classifies `FileInvalidationError` into a `FileInvalidationErrorKind`, routes the per-file failure through `warp_core::report_error!` with an `is_actionable` classification, and sends the kind instead of the message to telemetry. Its one code hunk sits in a streaming file-invalidation broadcast closure inside `LocalDiffStateModel`, which this fork's older lineage does not have (per-file invalidation runs through the `SyncQueue` in `code_review_view.rs`, which logs a failed task itself). `warp_core::errors`, `report_error!`, `register_error!`, `ErrorExt`, and `send_telemetry_from_ctx!` have no occurrences in the fork. With no external reporting the sanitized message would only make the local log less useful, so there is no retained utility to reduce it to.

### `3497d1844` Stop watching gitignored directories in the repo file watcher (#12122)

The commit makes the repository watcher's descend predicate gitignore-aware so that the recursive walk stops registering watches on gitignored directories. The memory it saves is the per-directory watch table of `notify`'s inotify backend, on a Linux remote-server daemon.

That predicate never runs on the maintained platform. The fork's `RecommendedWatcher` is the FSEvents backend (`macos_fsevent` is the default and `macos_kqueue` is not enabled), and in Warp's `notify` fork at the pinned revision (`f3afcda`) that backend's `append_path` stores `(recursive_mode.is_recursive(), watch_filter)` in `recursive_info` and nothing reads the filter back. The filter this fork passes at its two registration sites (`watcher.rs`, `local_model.rs`) is inert on macOS today, and a gitignore-aware one would be too.

The other half is the plumbing for app-managed skills: `ignored_path_interests` becomes `force_included_paths`, and `app/src/lib.rs` registers `::ai::skills::SKILL_PROVIDER_DEFINITIONS` on both watchers. This fork has none of it: `repo_watch_filter`, `should_watch_directory_in_git_path`, `ignored_path_interests`, `register_ignored_path_interests`, and `SKILL_PROVIDER_DEFINITIONS` have zero occurrences here, and its gitignore sets are `Arc<Gitignore>` rather than upstream's `Gitignore`.

## Still Open: The objc2 Migration

`f60116d3e`, `5becb10b8`, `94d29fe20`, `6889a1d50`, and `0e9232430` move the retained macOS code from the `cocoa` and `objc` crates to `objc2`. 27 files still use them: 15 in `crates/warpui`, 9 in `app`, and one each in `warp_core`, `warpui_extras`, and `integration`. The workspace manifest already declares `objc2`, `objc2-app-kit`, `objc2-core-foundation`, `objc2-core-graphics`, and `objc2-foundation` for other code.

`git merge-tree --write-tree --merge-base=<commit>^ HEAD <commit>` gives the conflict picture without touching the worktree. Only `6889a1d50` applies without conflicts; for the others:

| Commit | Conflicted paths | Breakdown |
| --- | --- | --- |
| `f60116d3e` warpui leaf modules | 7 | the six source files it touches, plus `Cargo.lock` |
| `5becb10b8` app crate | 12 | six source files, `app/Cargo.toml`, `app/build.rs`, and `Cargo.lock`; `app/src/crash_reporting/mac.rs` and `app_bundle.{h,m}` as modify/delete |
| `94d29fe20` warp_core, warpui_extras | 5 | two source files, two crate manifests, and `Cargo.lock` |
| `6889a1d50` computer_use keycode cache | 0 | — |
| `0e9232430` Metal renderer and window layer | 12 | nine source files, `crates/warpui/Cargo.toml`, and `Cargo.lock`; `rendering/wgpu/mod.rs` as modify/delete |

It is not ported in this cycle, and the reason is verification rather than size. `0e9232430` rewrites the Objective-C calls of the window layer and the Metal renderer, which unit tests cannot exercise at runtime. Only the GUI integration tests could, and they cannot run in the agent's session. The tag this cycle publishes is delivered to users by Sparkle, so a mistake there would reach the terminal they work in. The migration should go into a release that is launched and used by hand first. Two adaptations are already known: upstream's `5becb10b8` deletes `app_bundle.{h,m}`, which here also holds the fork's own `scan_editor_apps_json` (external-editor app discovery), and `app/src/crash_reporting/mac.rs` is absent.

## Known Gaps

- Fixed in `e42a24b13`: the `app` crate now declares `test-util` (`http_client/test-util`, `warp_core/test-util`, `ai/test-util`, which is upstream's list reduced to the crates this fork keeps), so the `any(test, feature = "test-util")` gate on `UserBlockCompleted::new_for_test` no longer produces `unexpected_cfgs`. Nothing enables the feature by default.
- Unchanged: `clippy::collapsible_if` fires about 770 times across 274 files, because the edition-2024 port did not take `abea51cd1`'s let-chain collapse. It still costs a manual conflict on each upstream hunk that lands on one of those sites.
- Unchanged: `block v0.1.6` is reported by Cargo as rejected by a future Rust version.
- Unchanged warnings, all older than this cycle: the 20 unused bindings of one destructuring in `app/src/terminal/input/slash_commands/mod.rs`, the dead-code sites in `warp`, `remote_server`, and `ai`, eight `unsafe_op_in_unsafe_fn` in `warpui`, and the linker note about the oversized `__eh_frame` section of the `warply` binary.

## Restored-Surface Scans

The three `AGENTS.md` scans, run as content deltas between `main` and the merge branch with `git grep` under `bash` (line numbers ignored): all three are identical to `main` (248, 7, and 16 hits). Neither upstream commit is ported, and none of the ports introduces a `cfg(windows)` branch: the Windows path of the `open_file_editor` test helper and the `#[cfg(windows)]` theme test module are left out.

## Verification

All cargo commands ran on Rust 1.100.1 with `CARGO_PROFILE_DEV_DEBUG=0` and `CARGO_INCREMENTAL=0`.

- `cargo fmt -- --check` — passed repo-wide.
- `cargo metadata --locked` — passed. The lockfile is unchanged by this cycle; the `test-util` declaration adds a feature, not a package.
- `cargo check -p warp --all-targets --locked --message-format short` — passed (40 s).
- `cargo check --workspace --all-targets --locked --message-format short` — passed (50 s).
- `cargo nextest run -p warp --locked --no-fail-fast -E 'test(slash_command) | test(acp) | test(terminal_suggestions)'` — 157 passed.
- `cargo nextest run -p warp --locked --no-fail-fast` — 3272 passed, 3 skipped. That is 43 more than on `main` (3229 passed), the 8, 23, and 12 tests the three ports bring.
- `cargo build -p warp --all-targets --locked --message-format short` — passed. No `unused_dependencies` and no `unexpected_cfgs` warning remains.
- Every port touches files under `app/` only, so there are no separate crate runs; the focused runs per port are recorded with it above.
- The full suite ran from a `target/` that already held the earlier focused builds, not from a clean one.

## Tag

`v2026.12.08` on `main` via `merge/upstream-2026-12-08` merged with `--no-ff`; `cargo clean` runs after the push.
