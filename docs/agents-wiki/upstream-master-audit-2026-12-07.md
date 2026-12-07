# Upstream Master Audit — 2026-12-07

Incremental audit for `2bc200cbe..upstream/master` (`46ce2b203`, 3 commits). The previous audit is `upstream-master-audit-2026-12-05.md`.

## Summary

All three commits are ported with fork adaptations: the cross-crate re-export removal (`82e414a95`), the shared settings storage code (`d8fb04545`), and the Rust toolchain bump from 1.94.0 to 1.100.1 with its Clippy, rustc, and Cargo 1.100 cleanup (`46ce2b203`). None of the three restores a removed surface; the toolchain commit touches manifests, the build script, and the fork-owned CI workflow and each was reviewed as engineering work independently of the product hunks it carried.

Reviewing conflicts against upstream source exposed a second problem: several commits that the 2026-06-04 audit listed as port candidates were never ported, although the 2026-08-12 re-audit range covers them. Five of them are backfilled here, each as its own cherry-pick, and the rest are listed below with their current status so they are not lost again.

The full `warp` test suite also had 15 failing tests whose inputs this cycle does not touch (nextest's default fail-fast hid all but the first group). They are fixed in `1810b8992`; none came from this cycle's ports.

## Commit-by-Commit

### `82e414a95` Remove cross-crate convenience re-exports across app and workspace crates (#17081) — adapted, ported as `b5b58d5f3`

Upstream deletes the shim modules and `pub use` re-exports that let crates name each other's items through a third path, and points every import at the defining crate. The same change is applied to the files this fork keeps: the shim files (`app/src/{channel,features,interval_timer}.rs`, `app/src/settings/{macros,manager}.rs`, `app/src/ui_components/blended_colors.rs`, `app/src/util/color.rs`, `crates/remote_server/src/host_id.rs`) go, and their importers name `warp_core`, `warp_features`, and the defining modules directly.

- Where this fork keeps an upstream crate's code inside another crate, imports take the path that exists here: `warpui_core::x` becomes `warpui::x` in the crates that depend on the umbrella, and the code of `warp_terminal`/`warp_search_core` is named `crate::terminal::…`/`crate::search::…` from the app.
- The 735-file import rewrite was done with a statement-level three-way merge tool and then verified by compilation; imports that the rewrite left without a user were removed by hand, and three test-only imports (`BlockId`, `CloudModel`, `ShellName`) are gated `#[cfg(test)]` as they were before.
- Kept on purpose: `command_executor` still re-exports `shell_escape_single_quotes` and `shell_quote_arg` (they live in `shared.rs` here, not in the `warp_terminal` crate), and `ai::agent` keeps its `action::*`/`action_result::*` globs public. The `pub use remote_server::*;` umbrella, the `crate::themes::theme` alias, and the `permissions::{CommandExecutionPermission, …}` re-exports go because nothing imports them through those paths.
- Crate manifests gain `warp_features` (and `warp_terminal` for the integration tests) where upstream did; the cloud-only dependency additions are not applicable.
- Also dropped: the `blocklist/mod.rs` re-export of `action_model::AIActionStatus`, whose only importer moved to the defining module, and upstream's Windows-only import of `AvailableShells` in `workspace/view.rs`, which the import rewrite had carried along although nothing here compiles it.

### `d8fb04545` Share settings storage code per value type (#17080) — adapted, ported as `6924339d0`

The `Setting` trait's four storage methods (`get_stored_value`, `get_stored_value_or_default`, `set_stored_value`, `clear_stored_value`) become one-line wrappers around functions in the new `crates/settings/src/persistence.rs`, so a body is compiled once per value type instead of once per setting, and `SettingsManager::register_setting` takes its callbacks already boxed (`UpdateFn`, `LoadFn`, `EqualsFn`).

- `persistence.rs` keeps the fork's two-branch `preferences_for` (no `SettingsFile` feature flag), reports parse failures with `log::error!` (no `warp_errors`), and names the umbrella crate `warpui`.
- `register_setting` keeps the fork's callback set; there are no cloud-sync callbacks.
- `cargo nextest run -p settings`: 65 passed.

### `46ce2b203` Bump Rust toolchain from 1.94.0 to 1.100.1 (#17082) — adapted, ported as `fe1912488`

Upstream moves the workspace to Rust 1.100.1 and resolves the resulting diagnostics. Cherry-picked with `git cherry-pick --no-commit`; each of the 33 conflicted paths was resolved against git's own three-way merge output (`git merge-file`), never against a hand-written merge. The 80 files git merged on its own were checked hunk by hunk against upstream's diff: every one has the same added/removed line count as upstream's change.

- Applied as upstream wrote it: the toolchain channel; `get_build_profile_name` walking up from `OUT_DIR` to the `build` directory (Cargo 1.100's intermediate build-dir layout); the Clippy and rustc fixes on every retained path.
- Hunks that belong to code this fork keeps under another path are ported to that path: `app/src/terminal/model/ansi/mod.rs` (`parse_number`), `app/src/editor/view/snapshot.rs` (the `core::f32` import), and the rename-detected `app/src/search/searcher.rs`, `app/src/terminal/model/find.rs`, `app/src/terminal/model/grid/{displayed_output_test,filtering_tests}.rs`, `app/src/editor/view/mod_test.rs`, and the four `crates/warpui_core/src/elements/{hoverable.rs,new_scrollable/*,table/mod.rs}` files.
- Adapted rewrites keep the fork's bodies. The match-guard, `?`, and `filter` rewrites (match arms with a single `if`, `None => return None` matches, `and_then` that only filters) carry no voice toggle, telemetry, feature-flag gate, or ambient-task code. `completer/engine/command.rs` takes upstream's let-chain form from `abea51cd1`, which this fork had skipped.
- Dependency cleanup, as upstream scoped it: `ipc`, `prost-build`, and `tempfile` leave `app`; `derive-new` and `shellexpand` leave `warp_completer`; `takecell` leaves `warpui`; `async-broadcast`, `infer`, and `similar` leave `warpui_core`; `thiserror` leaves `markdown_parser`; `typed-path` leaves `virtual_fs`; `simplelog` leaves `integration`; `async-trait` leaves `node_runtime`; `shellexpand` leaves `warp_core`. `env_logger` is a dev-dependency of the lsp crate (its `rust-lsp` example uses it) and `nix` sits under `cfg(unix)` there.
- Cargo 1.100's `unused_dependencies` also flags dependencies that only removed product areas used. They are removed: the workspace entries `arboard`, `ashpd`, `bytemuck`, `cfg_aliases`, `ipc`, `crc`, `field_mask`, `humantime`, and `backtrace`; `comfy-table`, `crc`, `field_mask`, `inquire`, `lz4_flex`, `os_info`, `permissions`, `siphasher`, `tabwriter`, `thousands`, `validator`, and the `sha2` build-dependency from `app`; `base16ct`, `bincode`, `line-span`, `priority-queue`, and `prost-types` from `ai`; `bincode`, `warp_core`, `warpui_core`, `pathfinder_geometry`, and `log` from `local_object_model`; `humantime` from `warp_cli`; `asset_macro` and `url` from `warp_core`; `backtrace` from `integration`. Four that `cargo build` flags and `cargo check` does not are test-only and move to `[dev-dependencies]`: `nix` in `ai`, `futures-lite` in `command`, `unindent` in `app` and `vim`. `futures-lite` in `warpui_core` has no user and is removed.
- Lockfile: only orphaned packages and edges leave; upstream's `cfg_aliases` 0.2.1 → 0.2.2 bump stays because four third-party build scripts still consume it. This fork has no direct `cfg_aliases` dependency, so the workspace entry is not added.
- New rustc diagnostics on fork-only code are resolved the way upstream resolves its own: `HookRuntimeEvent` has one variant here, so the controller subscription's `let … else` had an unreachable `else` and is now a plain destructuring. The Clippy fixes of the kinds this commit makes are applied where fork code still had them (reverse `sort_by`, useless conversions and borrows, `question_mark`, collapsible match arms, unused `settings::Setting` imports).
- Not applicable: Windows, Linux, WASM, and TUI-only hunks; the `agent_sdk`, handoff, drive, onboarding, billing, cloud-environment, and telemetry paths; crates this fork does not carry (`app-installation-detection`, `build_cache`, `onboarding`, `serve-wasm`, `warp_server_client`, `warp_web_event_bus`, `websocket`, `local_control`, `graphql`, `warp_tui`); the fork-owned `.github/workflows/ci.yml`; and `prevent_sleep`'s `log`, which is used here.
- A warning baseline settles what is new: `main` built with 1.100.1 has the same warnings as this branch apart from the nine `std::f32` deprecations this port removes. The one warning the branch added on top (the unused `AIActionStatus` re-export left by the first port) is fixed in that port. `unsafe_op_in_unsafe_fn` in `warpui`, the dead-code sites, and the `test-util` `unexpected_cfgs` warning in `terminal/event.rs` predate this cycle.

## Backfilled Port Candidates

These five were listed under "Port Candidates" in `upstream-master-audit-2026-06-04.md` and fall inside the range of the 2026-08-12 full re-audit, but the fork's code was still the pre-fix version. Each is cherry-picked with `git cherry-pick --no-commit` and committed separately.

### `654940eda` Fix WeakModelHandle::upgrade creating zombie handles after last strong handle dropped (#11767) — ported as `f759ef827`

`WeakModelHandle::upgrade` and `WeakViewHandle::upgrade` only checked that the entity was still in the store. During event processing the entity stays there until `remove_dropped_items` runs, so an upgrade after the last strong handle dropped created a handle to a logically dead model, the ref count bounced from zero, and reading it panicked with "circular model reference" (upstream saw it after sleep/wake with a dropped `GitRepoStatusModel` subscription). Both upgrades now also consult `RefCounts::is_model_dropped`/`is_view_dropped`. The only conflict is the test-module declaration: upstream registers `ref_count_tests` in `mod_tests.rs`, this fork's file is `mod_test.rs` and also carries `try_update_view_tests`; both declarations are kept. `cargo nextest run -p warpui_core`: 299 passed, including the new regression test.

### `18e85d520` Make StandardizedPath::strip_prefix component-aware (#11936) — ported as `ce5278b03`

`strip_prefix` matched raw bytes, so for `/repository/foo.rs` a base of `/repo` returned `sitory/foo.rs`. It now gates on the component-aware `starts_with` and slices at the base length. Applies cleanly. `cargo nextest run -p warp_util`: 83 passed.

### `5bee7a759` Fix "cannot detect diffs" error (#12126) — adapted, ported as `0c25efa20`

`LocalDiffStateModel` started in `NotInRepository`, so a code-review pane opened while its repository was still being detected could show the "not a repository" verdict first. A new `InternalDiffState::Detecting` variant holds the model in the loading state until detection finishes. The fork's `local.rs` predates upstream's streaming file-invalidation queue and telemetry, and its detection callback goes through `maybe_set_new_active_repository`, so the "detection found no repository" reset to `NotInRepository` sits after that call, guarded on no repository having been activated.

### `e59e4aa18` Fix empty RPROMPT handling in zsh (#11868) — ported as `195e26912`

Warp's zsh bootstrap replaced a right prompt it does not manage with an empty `RPROMPT`. Even empty, zsh reserves right-prompt layout space and could corrupt wrapped command redraws in the command grid, so the bootstrap now leaves an empty `RPROMPT` unset. The integration test registration list conflicts with this fork's two `test_copy_block_command_and_output_honor_ps1_*` entries; both sides are kept.

### `2196ce9b3` Clarify create-file palette item (#11799) — adapted, ported as `fe892b1cd`

The command palette fallback reads `Create a file named <file-name>…`, and `run_fuzzy_search_query` takes `allow_create_file` so the fallback is offered only for queries that carry the `Files` filter. The import block of `data_source.rs` conflicts with this fork's import order; `QueryFilter` joins the existing `crate::search::data_source` import. `skills-lock.json` is fork-absent and stays deleted.

## Still Open From The 2026-06-04 Candidate List

Checked against the current tree by anchor; none of these has a recorded decision after the candidate listing.

- Not ported, conflicts with the fork's current files (dry-run `cherry-pick` counts in parentheses): `e1be4179c` `warp://action/open_file_editor` URIs (2, `app/src/uri/{mod.rs,uri_test.rs}`); `2dde6964c` working-directories cleanup (2, `app/src/pane_group/working_directories{,_tests}.rs`); `6ab1c167c` portable custom-theme path sync (3, `app/src/{settings/theme.rs,themes/theme.rs,themes/theme_test.rs}`); `bef008ca1` file-invalidation error logs (2 — the fork's `file_invalidation_queue.rs` is an older lineage without `SyncQueue::new_streaming`); `3497d1844` stop watching gitignored directories (8, `crates/repo_metadata/src/{entry,local_model,repository}.rs` and tests).
- Not ported, engineering migration: the objc2 move of retained macOS code (`f60116d3e`, `5becb10b8`, `94d29fe20`, `6889a1d50`, `0e9232430`). 27 files still use `cocoa::`/`objc::` (15 in `crates/warpui`, 9 in `app`, one each in `warp_core`, `warpui_extras`, `languages`).
- Present already: `bc4ccd180` (`ancestor_is_ignored`), `c7272dc44` (`simple_logger` rotation), `2330f8e70` (`markdown_tables` is a default cargo feature), and the candidates with high added-line presence (`43e3f58cf`, `ce73fe07b`, `186c8d1d2`, `2e5ff6f42`, `d6c0c69b3`, `9f459842c`, `5c57b3850`, `388f5dc12`, `89c2193e5`, `0f97ef18a`).
- Superseded by later bumps: `7940652d7`, `74fad4790`, `56e8617c3`. Not applicable: `b8e86f34f` (`report_error` frequency mode; no `warp_errors`), `294dbddcc` (settings-file migration tests; no settings file), `5767910b5` (`script/format`; the fork runs plain `cargo fmt`).

## Pre-Existing Test Failures Fixed

`1810b8992` repairs 15 tests that fail on `main`:

- `terminal::model::blocks::selection::tests::test_smart_selection_{override,in_single_block,in_multiple_blocks}` and `warp_core::semantic_selection::tests::test_email_selection` select by byte range and by wrapped column. The fork baseline replaced `warp.dev` with `example.com`/`warply.local` in their test data, the longer strings moved the pinned boundaries, and the assertions have failed since. The data goes back to upstream's wording; the code under test is unchanged.
- The eleven `code::buffer_location` tests build `GlobalBufferModel` without `RemoteServerManager`. Upstream gates that subscription on `FeatureFlag::SshRemoteServer`, which is off in its tests; this fork retains the feature unconditionally, so the subscription always runs. The tests now register the singleton, as the fork's other tests do.

## Known Gaps

- `clippy::collapsible_if` fires about 770 times across 274 files. `abea51cd1` collapsed those nested `if`s into let chains upstream; the fork's edition migration (`7ec00c837`) took the manifests and the required syntax changes but not this rewrite, and later audits did not sweep it in. It is not new with 1.100.1 and is not part of any commit in this range. It costs a manual conflict on every later upstream hunk that touches one of those sites (six in this cycle). A follow-up should port the collapses from upstream's post-migration source where the fork's code is otherwise identical, and leave fork-only sites alone unless reviewed: turning `if let Some(x) = guard_dropped_here() { … }` into a let chain keeps the temporary alive through the block, which can deadlock a mutex the block re-locks.
- `unexpected_cfgs` on `feature = "test-util"` in `app/src/terminal/event.rs`: upstream's app crate declares that feature; this fork dropped the declaration when its list lost the cloud crates, and the port of `f42c4ab6c` later brought in the `cfg`. Harmless, but the feature should be declared (restricted to retained crates) or the `cfg` reduced to `test`.
- `block v0.1.6` is reported by Cargo 1.100 as rejected by a future Rust version (third-party, reached through the macOS window stack).

## Restored-Surface Scans

The three `AGENTS.md` scans, run as content deltas between `main` and the merge branch with `git grep` under `bash` (line numbers ignored):

- The MCP/skills pattern and the platform pattern are content-identical to `main` (7 and 16 hits).
- The cloud/auth/billing/telemetry pattern goes from 228 to 248 hits. All 20 new lines are in `crates/warpui_core/src/core/ref_count_tests.rs`, the regression test upstream ships with `654940eda`, and match on the word "upgrade" in `upgrade_result`.
- A first run flagged one more platform hit: a new `#[cfg(target_os = "windows")]` import of `AvailableShells` in `app/src/workspace/view.rs`. The first port's import rewrite had carried upstream's Windows-only import along although nothing here compiles it (the only user is a function-scoped import that predates the cycle). It is removed in that port, and the scan is clean afterwards.

The scan earned its keep on this cycle: the leftover compiled without a warning on macOS because the `cfg` never fires.

## Verification

All cargo commands ran on Rust 1.100.1 with `CARGO_PROFILE_DEV_DEBUG=0` and `CARGO_INCREMENTAL=0`.

- `cargo fmt -- --check` — passed repo-wide.
- `cargo metadata --locked` — passed after the manifest edits.
- `cargo check -p warp --all-targets --message-format short` — passed on the final tree.
- `cargo check --workspace --all-targets --message-format short` — passed on the tree with the five backfills.
- `cargo build --workspace --all-targets --message-format short` — passed, which covers `cargo build -p warp --all-targets` for every port in the branch; `cargo clean` ran after each workspace build. No `cargo::unused_dependencies` warning remains. Getting there took several passes, because `cargo check` does not report five dependencies that `cargo build` does.
- `cargo nextest run -p warp -E 'test(slash_command) | test(acp) | test(terminal_suggestions)'` — 157 passed, 3075 skipped.
- `cargo nextest run -p warp --no-fail-fast` — 3229 passed (one leaky: `pane_group::tests::test_active_session_id_reset_on_last_pane_close`), 3 skipped. Run without `--no-fail-fast`, nextest stops at the first failing group, which is why earlier audits saw only part of the breakage.
- `cargo nextest run` for the crates this cycle touches (`ai`, `command`, `local_object_model`, `lsp`, `markdown_parser`, `node_runtime`, `remote_server`, `settings`, `simple_logger`, `vim`, `virtual-fs`, `warp_cli`, `warp_completer`, `warp_core`, `warp_editor`, `warpui_core`, `warp_util`) — 1761 passed, 11 skipped. `warpui_core` includes the new ref-count regression test and `warp_util` the new `strip_prefix` cases.
- `cargo clippy --workspace --all-targets` — informational; the fork's CI does not run it. The lint classes this commit fixes (unnecessary `sort_by`, useless conversions and borrows, `question_mark`, collapsible match arms, `manual_filter`, `single_range_in_vec_init`, `while_let_loop`) are clear of the fork. What remains is pre-existing and listed under Known Gaps.
- Remaining warnings, all older than this cycle: eight `unsafe_op_in_unsafe_fn` in `warpui`, the dead-code and unused-variable sites in `warp`, `remote_server`, and `ai`, the `test-util` `unexpected_cfgs` warning, Cargo's future-incompatibility note for `block v0.1.6`, and a linker note on the `warply` binary about an oversized `__eh_frame` section.

## Tag

`v2026.12.07` on `main` via `merge/upstream-2026-12-07` merged with `--no-ff`; `cargo clean` runs after the push.
