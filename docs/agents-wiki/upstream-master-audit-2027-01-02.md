# Upstream Master Audit — 2027-01-02

Incremental audit for `c1f5e4b3c..upstream/master` (`d44974983`, 1 commit). The previous audit is `upstream-master-audit-2027-01-01.md`.

## Summary

The single commit is not applicable and nothing is ported. `d44974983` removes the `warpctrl` CLI and its local-control client code from Warp, because, in its own words, `warpctrl` will not launch: the `local_control` workspace crate with its manifest and lockfile entries, the `warpctrl` argument parser under `crates/warp_cli` and the `--warpctrl` dispatch that ran ahead of the normal parser, the app's local-control server and bridge, `LocalControlSettings`, the `Scripting` settings page, the macOS `InstallWarpctrl` and `UninstallWarpctrl` actions with their bindings and install helpers, the bundled `warpctrl` skill and its skill template variables, `FeatureFlag::WarpControlCli`, the `warp_control_cli` Cargo feature, `Channel::warpctrl_command_name`, the wrapper and bundling scripts, and the `specs/warp-control-cli/` documents.

This fork never carried that surface. Its lineage was rejected as it arrived: `5967abf0b` (Warp Control CLI v2, audited 2026-06-07), `aa0a2c210` and `1384dfac8` (the `warpctrl` implementation and its dogfood flag, audited 2026-06-16), and `1d65e362b` (the channel-specific wrappers and PATH install, audited 2026-06-19). At `main`, `warpctrl`, `local_control`, `Warp Control`, `WarpControlCli`, `warp_control_cli`, `LocalControlSettings`, `InstallWarpctrl`, `UninstallWarpctrl`, `warpctrl_command_name`, and `Scripting` have no occurrence under `app/`, `crates/`, `script/`, `.github/`, `Cargo.toml`, or `Cargo.lock`; the one case-insensitive match for `Scripting` is the word `scripting` in the test data `crates/natural_language_detection/stack_overflow.txt`.

Of the 73 paths the commit touches, 18 exist in this fork and 55 do not. Each of the 18 patches removes only wiring this fork does not have, read hunk by hunk: every removed and every added line of every hunk belongs to a `local_control`, `warpctrl`, `WarpControlCli`, `warp_control_cli`, `LocalControlSettings`, or `Scripting` construct, the added lines being the conditions and `use` lists left once the name is dropped (`"$ARTIFACT" == cli` for `cli || warpctrl`, `page.unwrap_or_default()` for the flag-gated `Scripting` fallback). The removed lines that do occur verbatim in the fork's files are generic (`}`, `};`, `fi`, `#[cfg(feature = "local_fs")]`, dependency names in `Cargo.lock`), none names the surface, and `git apply --check` fails for all 18. Of the 55 absent paths, 5 were deleted by this fork (`app/src/ai/blocklist/action_model/execute/read_skill_tests.rs` and `app/src/ai/skills/skill_manager_tests.rs` in `4c134aa91`, `app/src/features.rs` in `b5b58d5f3`, `app/src/workspace/cli_install.rs` at the baseline `19659d12b`, and `script/linux/bundle` in `8a14a62f3`) and 50 were never carried (added upstream by `5967abf0b` (38), `aa0a2c210` (7), `1d65e362b` (3), `b5c64ff4d` (1), and `2522c8760` (1)).

The commit changes no behavior this fork has. Its one lockfile hunk removes the `local_control` package block and the two dependency lines that named it, for a crate this fork does not have; no manifest or toolchain file changes otherwise.

The upstream tip was `d44974983` when the cycle began, when the suite ran, and when this document was committed.

## Commit-by-Commit

### `d44974983` Remove warpctrl CLI and local_control client code (APP-6860) (#17334) — not applicable

What it does. Upstream deletes the Warp Control CLI, the `warpctrl` command-line tool of `aa0a2c210` ("a set of non-authenticated, safe commands"), together with the client code it shared with the app. The `local_control` workspace crate (`crates/local_control/`: discovery, auth, protocol, catalog, selectors, and selection) goes with its entries in `Cargo.toml`, `app/Cargo.toml`, `crates/warp_cli/Cargo.toml`, and `Cargo.lock`. The `warpctrl` parser (`crates/warp_cli/src/local_control/`: `ControlArgs`, commands, completions, output, selectors) goes with the `--warpctrl` dispatch in `app/src/lib.rs` (`ControlArgs::from_control_mode_env()` then `run_and_exit`, before `warp_cli::Args::from_env()`) and the two doc comments that described it. On the app side, `app/src/local_control/` (the `LocalControlBridge` and `LocalControlServer` with handlers for app state, close, layout, metadata, metadata config, settings surfaces, permissions, and the resolver) goes with its `mod local_control` declaration and the `initialize_app` registration behind `FeatureFlag::WarpControlCli`, `LocalControlSettings` (`app/src/settings/local_control.rs`) with its registration in `settings/init.rs` and `test_util/settings.rs`, and the `Scripting` settings page (`app/src/settings_view/scripting_page.rs`, `SettingsSection::Scripting` with its label, slug, and slug parsing, `SettingsPageViewHandle::Scripting`, the page handle, and the nav item inserted before Shared Blocks). The macOS `InstallWarpctrl` and `UninstallWarpctrl` actions go with `install_warpctrl` and `uninstall_warpctrl` in `workspace/view.rs`, the `cli_install` helpers, and the `workspace:install_warpctrl` and `workspace:uninstall_warpctrl` editable bindings. The bundled `warpctrl` skill goes with the `warpctrl_*` skill template variables in `app/src/ai/skills/bundled.rs`, and the feature-gated bundled-skill tests are retargeted to `factory-mcp` and `FeatureFlag::FactoryMcp`. `FeatureFlag::WarpControlCli` (with its `DOGFOOD_FLAGS` entry), the `warp_control_cli` Cargo feature, and `Channel::warpctrl_command_name` go, as do `script/macos/create_warpctrl_wrapper` and its test, the wrapper creation and `warpctrl` artifact in `script/macos/bundle` and `script/macos/run`, `script/linux/test_bundle_warpctrl`, `script/test_warpctrl_early_dispatch`, and `specs/warp-control-cli/`.

This fork is already in that state. The whole surface was rejected on arrival, so there is nothing here to remove. `mod local_control`, `LocalControlBridge`, `LocalControlServer`, and `ControlArgs` have no occurrence in the fork's `app/src/lib.rs` or `crates/warp_cli/src/lib.rs`, where `init_feature_flags()` is followed directly by `warp_cli::Args::from_env()`; `SettingsSection` here has no `Scripting` variant and no `slug` or `from_slug`, and `let initial_page = page.unwrap_or_default();` is already the fork's line; `Channel` here has `is_dogfood` and `cli_command_name` and no `warpctrl_command_name`; the fork's `script/macos/bundle` has no artifact selector (`cli`, `tui`, or `warpctrl`) and no `warp_control_cli` feature.

Paths. 73, 18 present here: `Cargo.lock`, `Cargo.toml`, `app/Cargo.toml`, `app/src/lib.rs`, `app/src/settings/init.rs`, `app/src/settings/mod.rs`, `app/src/settings_view/mod.rs`, `app/src/settings_view/settings_page.rs`, `app/src/test_util/settings.rs`, `app/src/workspace/action.rs`, `app/src/workspace/mod.rs`, `app/src/workspace/view.rs`, `crates/warp_cli/Cargo.toml`, `crates/warp_cli/src/lib.rs`, `crates/warp_core/src/channel/mod.rs`, `crates/warp_features/src/lib.rs`, `script/macos/bundle`, and `script/macos/run`. Each patch removes only wiring that this fork does not have, and `git apply --check` fails for all 18.

The other 55 are absent: 5 deleted by this fork, as named under Summary, and 50 never carried. The 50 are the 14 files of `crates/local_control/`, the 15 files of `app/src/local_control/`, the 5 files of `crates/warp_cli/src/local_control/` with `crates/warp_cli/src/local_control_tests.rs`, `app/src/settings/local_control.rs` and its tests, `app/src/settings_view/scripting_page.rs`, `app/src/settings_view/mod_tests.rs`, `app/src/workspace/cli_install_tests.rs`, `app/src/ai/skills/bundled.rs`, `resources/bundled/skills/warpctrl/SKILL.md`, `script/linux/test_bundle_warpctrl`, `script/macos/create_warpctrl_wrapper` and its test, `script/test_warpctrl_early_dispatch`, and the 4 files of `specs/warp-control-cli/`.

## Known Gaps

New in this cycle: none. The range changes no code here.

From the 2027-01-01 release, not a code gap:

- Release run `53067391102` of `v2027.01.01` published on attempt 9. Attempts 1 to 8 (01:12Z to 03:16Z) each ended after about 15 minutes with the release job cancelled before any step (`runner_id` 0, annotation `The job was not acquired by Runner of type hosted even after multiple attempts`, the capacity kind, not an owner cancel). Attempt 9 acquired a runner at 03:22:09Z and the job ended 03:48:52Z ("Build signed DMG" 25m 13s). `Warply.dmg` (76,612,525 bytes) and `appcast.xml` (977 bytes) were published 03:48:46Z, and the appcast points at `v2027.01.01/Warply.dmg`.
- CI run `53067391277` of the same commit passed on attempt 3. Attempt 1 (01:12Z) was the same zero-step capacity cancels of both jobs. Attempt 2 (03:49Z) ran "macOS arm64 bundle check" green ("Check Warply bundle" 5m 39s) and cancelled "macOS checks" before any step. Attempt 3 ran "macOS checks" green (04:10Z to 04:28Z: `prepare_environment` 1m 36s, Format 10 s, Check app 4m 52s, Check workspace 3m 45s, "Focused tests" 7m 30s with 167 passed, equal to the local run). CI run `52652458233` of `v2026.12.30` stays `failure` at attempt 2 for the same reason and is covered by the 2026-12-31 and 2027-01-01 runs.

Unchanged from the 2027-01-01 audit and still open:

- The registry's current adapters report their own exhausted quota as JSON-RPC `-32003`, a code upstream's `62d6e68c6` classifier does not read (claude-agent-acp 0.120.1 for a rejected Claude Code rate-limit window; codex-acp 2.18.0 for `usageLimitExceeded` and the three spend limits). For those the ported classification returns `None` and the turn shows the adapter's own message. Reading `-32003` would be a classification upstream has not written, not a port.
- `should_fork_from_last_known_good_state` in `app/src/ai/blocklist/agent_view/agent_message_bar.rs` returns `true` for every error here, where upstream returns `false` for its credential and limit errors. The fork stays offered after an authentication or usage-limit failure.
- When an adapter sends `session/update` with `sessionUpdate: "usage_update"`, this fork's client cannot parse the notification: the typed `agent-client-protocol` 0.11.1 has the `UsageUpdate` variant only behind its `unstable_session_usage` feature, which this fork does not enable. The update is not rendered, which loses no model output. Enabling the feature would be a change to this fork's client, not a port.
- The macOS text layout fills a line's ascent and descent from CoreText's typographic bounds, fallback runs included. Whether a glyph served by a fallback font shifts a baseline on macOS was not measured.
- The PowerShell branch of the pipe bootstrap is upstream's code and was not executed here. A PowerShell session started after 2026-12-26 reads its bootstrap script from FD 3 with a command line that no one in this fork has run.
- The pipe bootstrap was checked in real zsh and bash outside the app, not in a session of the running app, and not with many sessions starting at once.
- No before-and-after timing was measured on this machine for the build-target and profile ports of 2026-12-26, only the times of the ported tree.
- This fork's ACP client reports an adapter that answers `initialize` or `session/new` with an error response as `AcpEvent::Failed` carrying only the error's text. The adapter's stderr reaches that message only when the process exits with a non-zero status, and then unbounded and unredacted (`agent-client-protocol-tokio` 0.11.1). Changing that is a change to this fork's client, not a port.
- Upstream added no test for the `sync_queue.rs` change of 2026-12-17 and neither does this fork; the race was not reproduced.
- `BlockList::insert_restored_block` and `BlockList::create_restored_command_block` are `pub` and have no caller in this fork.
- `app/src/ai/blocklist/hooks/prompt.rs` differs from upstream's by the native-wait pieces listed in the 2026-12-16 audit, and `PromptDecision::Halted` is a tuple variant here.
- This fork's lock pins `chacha20` 0.10.2 where upstream's pins the yanked 0.10.0.
- `set_edit_buffer_text_for_test` on `QueuedPromptsPanelView` is never used.
- This fork carries 11 of the 40 tests of upstream's `queued_prompts_tests.rs`; 11 of the missing tests exercise retained behavior.
- pi-acp's other non-model chunks that carry no `_meta` are rendered as agent output, the two Pi drops are keyed on the registry id `pi-acp`, and an extension failure tagged as a notification with level `error` is dropped with the rest.
- A test-only build reports `unused dependency embed_plist` for the `warp` manifest. It is a false positive of Cargo's `unused_dependencies` lint: the only user is the `warply` binary, which has `test = false`.
- `clippy::collapsible_if` fires about 770 times across 274 files, because the edition-2024 port did not take `abea51cd1`'s let-chain collapse (counted on 2026-12-13).
- `block v0.1.6` is reported by Cargo as rejected by a future Rust version.
- `TerminalView::has_queued_command_in_flight` in `app/src/terminal/view.rs` is never used, because its one upstream caller is the read-only shared-session viewer. The other 44 warning sites are dead-code and unused-binding sites in `warp`, `ai`, `remote_server`, and the 8 `unsafe_op_in_unsafe_fn` in `warpui`.
- `script/install_cargo_binstall` lists one Windows and two Linux archives with their SHA-256 pins. Nothing in this fork runs on those platforms.
- nextest reports `LEAK` when a test's stdout and stderr are still open 100 ms after the test process has exited, and counts such a test as passed.
- `test_open_slash_command_clears_buffer_on_success` and `test_open_slash_command_expands_tilde` create `$TMPDIR/test_file.txt` and `~/warp_tilde_test_file.txt`, so two `warp` suites running at once on one machine make each other fail.

## Restored-Surface Scans

The three `AGENTS.md` scans, run as content deltas between `main` (`34df22991`) and this branch (the scan paths are `app`, `crates`, `script`, and `Cargo.toml`), with `git grep` under `bash` and ref and line number ignored: the code tree of the branch is `main`'s, and all three scans are identical at 254, 7, and 16 hits. The negative control holds: `v2026.12.05` against `main` reports `scan1: DELTA base=228 head=254`, the 20 `upgrade_result` lines of `crates/warpui_core/src/core/ref_count_tests.rs` and the six `billing` lines of the 2026-12-31 port.

The skill's literal `rg` commands on the working tree give 260, 7, and 16, the same as on 2027-01-01.

The branch's diff against `main` adds no code and no platform line.

## Verification

The code tree is `main`'s. The suite ran once from an absent `target/`, under a guard that stops a cargo step below 1.5 GiB of free space (it never tripped; 44 GiB free at the start, 32 GiB after the build, 44 GiB after the clean), with `--locked` and the dev profile as committed.

| Step | Result | Time |
| --- | --- | --- |
| `cargo fmt -- --check` | passed | 5 s |
| `cargo metadata --locked` | passed | 1 s |
| `cargo check -p warp --all-targets` | passed | 67 s |
| `cargo check --workspace --all-targets` | passed | 56 s |
| nextest, the skill's focused filter | 167 passed | 92 s |
| nextest, full `warp` suite (`--no-fail-fast`) | 3290 passed, 3 skipped | 20 s |
| `cargo build -p warp --all-targets` | passed | 46 s |
| `script/lint_shellcheck` | passed | 1 s |
| `cargo clean` | removed 30,684 files, 14.0 GiB | — |

Every step passed and no step reported an error. The focused run's time includes the build of the test binary. Neither nextest run reported a `FAIL`, timeout, signal, or `LEAK`. The test counts are those of 2027-01-01 (167 and 3290). The shellcheck log is empty with rc 0, which is a pass.

- The warning site list is the same 45 as on 2027-01-01 in both checks, at the same positions: 35 in `app/`, 1 in `crates/ai`, 1 in `crates/remote_server`, and 8 `unsafe_op_in_unsafe_fn` in `warpui`. `cargo build` printed 30 of them.
- `target/` was 13 GiB by `du` at the end of the suite; `cargo clean` ran once before the docs commit so its result could be recorded here and runs again after the push.

## Tag

`v2027.01.02` on `main` via `merge/upstream-2027-01-02` merged with `--no-ff`; `cargo clean` runs after the push.
