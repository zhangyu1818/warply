# Upstream Master Audit — 2026-12-26

Incremental audit for `8d8c6aaa2..upstream/master` (`1ee63fe18`, 6 commits). The previous audit is `upstream-master-audit-2026-12-24.md`.

## Summary

Six commits, six ports. None of them touches a removed product surface: the range is build targets and build profiles, macOS dependency scripts, local shell startup, and the integration-test driver.

- Ported `cfd8534de`: `cargo test -p warp --no-run` has one root, the `warp` test binary, instead of three (`9ec73f2e1`).
- Ported `dff4ea8e1`: the macOS install scripts own the Homebrew dependencies and skip the index refresh; this fork's CI action routes through them (`5b1579988`).
- Ported `7c4816d63`: build scripts and proc-macros get no debuginfo and `warp` compiles in 32 codegen units (`abd83ccfb`).
- Ported `8d82f9b63`: dependencies get no debuginfo in dev builds (`518d4a53a`).
- Ported `b17ced75b`: the bootstrap script of a local zsh, bash, or PowerShell session arrives through an inherited pipe on FD 3 instead of through the PTY (`11ccbbd41`).
- Ported `1ee63fe18`: an integration test whose `should_run_test` is false returns before the app boots (`f8ab05a76`).

Of the 23 distinct paths the range touches, 13 existed in this fork before the cycle. Eight belong to surfaces this fork does not carry: `crates/channel_versions/Cargo.toml`, `crates/onboarding/Cargo.toml`, `crates/serve-wasm/Cargo.toml`, and `crates/warp_tui/Cargo.toml`; `crates/warp_terminal/src/local_tty/unix.rs`, whose spawn layer stayed in the app crate here; and the three winit and wgpu files under `crates/warpui/src/`. The other two are files this cycle adds: `app/src/bin/generate_default_settings.rs` and `script/macos/install_test_deps`.

The upstream tip was `1ee63fe18` when the cycle began, when the suite ran, and when it was checked before this document was committed.

## Commit-by-Commit

### `cfd8534de` Eliminate dual-target warp nextest builds and redundant bin test harnesses (#17271) — adapted

What it does. `cargo nextest run -p warp` invokes `cargo test --no-run`, which built the non-test `warp` library twice more: once as a dependency of the `doctest` unit and once for the auto-discovered example `generate_default_settings`. The example becomes an explicit binary with `test = false` and `autoexamples = false`, the library sets `doctest = false`, and eleven zero-test binaries in six crates set `test = false`.

Runtime owner. The build only. No product behavior changes: `generate_default_settings` runs as `cargo run -p warp --bin generate_default_settings`, and `cargo test -p warp --doc` still runs the doctests of the app crate (checked below).

Paths. 8, of which 4 are absent here: the manifests of `channel_versions`, `onboarding`, `serve-wasm`, and `warp_tui`. The other 4 are ported: `app/Cargo.toml`, the move of `app/examples/generate_default_settings.rs` to `app/src/bin/`, `crates/computer_use/Cargo.toml`, and `crates/input_classifier/Cargo.toml`. Upstream has 27 insertions and 2 deletions; this port has 14 and 2. Every added line of the four paths is upstream's, except that the two usage lines of the moved file keep this fork's argument list, which has no `--surface`.

Adaptation. The new `[[bin]]` block follows `warply`, the one binary this fork's manifest declares, where upstream places it after its channel binaries.

Result here.

- `cargo test -p warp --no-run --unit-graph` had the roots `warp` (lib, test), `warp` (lib, doctest), and `generate_default_settings` (example). It has the single root `warp` (lib, test) now.
- `cargo metadata --no-deps`: targets with `test = true` went from 57 to 55 (`use_computer` of `computer_use` and `evaluate` of `input_classifier`), and the `warp` package has no example any more. Upstream's counts went from 98 to 87.
- `target/debug/generate_default_settings` ran once after the build: 164 settings written, 0 failed, so the `inventory` registrations are linked into the binary.
- `cargo test -p warp --doc` on the ported tree: 3 passed, 0 failed, 2 ignored, the figures upstream reports. `script/presubmit` runs that command, and it keeps covering the app crate.

Not changed. The workspace keeps 25 auto-discovered examples in other crates (`lsp` 1, `ui_components` 1, `warp_ripgrep` 1, `warpui` 22). Upstream's commit moves only the example of the app package.

### `dff4ea8e1` Fix macOS CI brew update lock failure by moving deps into install scripts (#17294) — adapted

What it does. Upstream's macOS CI job ran `ConorMacBride/install-package` three times, and each call runs `brew update`. The dependencies move into `script/macos/install_build_deps` (protoc, then `script/install_cargo_build_deps`) and a new `script/macos/install_test_deps` (build dependencies, then fish, bash, and vim), both under `HOMEBREW_NO_AUTO_UPDATE=1`. `script/install_cargo_build_deps` no longer calls `install_build_deps` back, and `script/macos/bootstrap` runs `install_build_deps` first.

Runtime owner. Developer and CI setup of the macOS host, which is retained.

Paths. 6; 5 existed here and `script/macos/install_test_deps` is new.

- `script/install_cargo_build_deps` loses the four lines that called `install_build_deps` on Darwin. They are the only lines upstream removes from this file; the channel-config installer that surrounds them upstream is not in this fork.
- `script/macos/bootstrap` and `script/macos/install_test_deps` carry upstream's lines unchanged: the added and removed lines of both files are identical to upstream's.
- `script/macos/install_build_deps` takes upstream's `bash` interpreter, `set -e`, the protoc install, and the call to `install_cargo_build_deps`, and keeps this fork's guard around the Metal toolchain download (`21bae30d6`, for an `xcodebuild` without `-downloadComponent`). Its header names Warply. The guard matters under `set -e`: on the `macos-15` runners of this fork's CI and release jobs, `xcodebuild -help` does not list the option, and the logs of both runs named below carry the guard's line, `xcodebuild does not support -downloadComponent; skipping MetalToolchain download.` The script now stops at its first failing command, so a later sync of this file with upstream must keep the guard.
- `.github/actions/prepare_environment/action.yml` is this fork's macOS-only composite action (`8a14a62f3`). It takes upstream's routing for the macOS case — `install_test_deps` for a test job, `install_build_deps` then `install_cargo_release_deps --no-build-deps` for a release job, `install_build_deps` otherwise — and loses its own `brew install fish bash || true` and `brew install protobuf` steps, which the scripts now cover. This part is required, not optional: with the Darwin call gone from `install_cargo_build_deps`, the action is what still runs `install_build_deps`.

Omitted. The 19 removed lines of upstream's `ci.yml` (two `Install Shells` steps and `Install vim`) and the rest of upstream's `prepare_environment` (Linux, Windows, and wasm routing, the Windows protoc steps). This fork's workflow has none of those steps.

Facts checked for this fork.

- In this fork's last successful runs, release `51480647564` attempt 6 and CI `50563666957`, `brew install protobuf`, `brew install fish bash`, and `brew install create-dmg` went straight to `Downloading bottle manifests`. No `Updating Homebrew` line is in either log, and each install took under 12 seconds. The failure upstream fixed did not reproduce here; plain `brew install` did not refresh the index on those runners. The port keeps this fork's scripts in step with upstream's and makes "no index refresh" explicit.
- The issue the upstream description cites, `actions/runner-images#14298`, is titled "It outdated", has an empty body, and was closed as not planned on 2026-07-03. It documents no brew or lock failure. The comments of `install_build_deps` and `install_test_deps` refer to "the macOS runner lockf regression" and are carried as upstream wrote them; the reference itself could not be verified from that issue.

Verification. `bash -n` on the three bash scripts, `sh -n` on `bootstrap`, ShellCheck 0.11.0 at warning severity on all four, `script/lint_shellcheck`, and a YAML parse of the action. The install scripts were not executed: they install software on the machine. This fork's CI runs them on the next push.

### `7c4816d63` Tune dev Cargo profile and drop overriding CI RUSTFLAGS (#17273) — adapted

What it does. Two dev-profile settings: `[profile.dev.build-override] debug = 0` for build scripts and proc-macros, and `warp.codegen-units = 32` under `[profile.dev.package]`. The third part removes `RUSTFLAGS` from upstream's `ci.yml`, which overrode the `[target.*].rustflags` of `.cargo/config.toml`.

Runtime owner. Build configuration of every retained crate. Applied as upstream wrote it: the 8 added lines of `Cargo.toml` are identical to upstream's.

Omitted. The `ci.yml` hunk. This fork's workflow never set `RUSTFLAGS`, so the flags of `.cargo/config.toml` were already in effect.

Result here, from `cargo build --workspace --all-targets --unit-graph` on the tree after this port: both `warp` library units (the normal and the test build) resolve to `debuginfo = "line-tables-only"` with `codegen_units = 32`, and the 121 build-script compile units and 64 proc-macro units resolve to `debuginfo = 0`. The unit graph also carries 4 proc-macro units at `line-tables-only`; they were not investigated further, since upstream's setting is the same.

### `8d82f9b63` Skip DWARF debuginfo for third-party dependencies in dev profile (#17274) — accepted

What it does. `[profile.dev.package."*"] debug = 0`: dependencies are built without line tables in dev and test builds, and the workspace crates keep `debug = "line-tables-only"` from `[profile.dev]`. A panic still prints its own `file:line:col`, and frames inside a dependency keep their symbol names without a source position.

Runtime owner. Build configuration. The 7 added lines are identical to upstream's, and the whole commit is carried.

Result here, from a second unit graph taken after this port: all 766 third-party library units resolve to `debuginfo = 0`, and every workspace unit keeps `line-tables-only`. The graph went from 1305 units to 1218. The drop was not traced unit by unit; the likely reason is that a dependency built once for the host and once for the target now has the same debuginfo setting on both.

### `b17ced75b` Deliver local Unix shell bootstrap scripts via inherited pipe FD (#17295) — adapted

What it does. When many local shells start at once, such as restoring a session with many panes, the bootstrap script of each was written through its PTY. Upstream now fills an anonymous pipe with the script before the spawn and gives the read end to the shell on FD 3; `PtyController` then types a one-line command that reads FD 3, closes it, and evaluates the script.

- `app/src/terminal/local_tty/unix.rs` (upstream: `crates/warp_terminal/src/local_tty/unix.rs`): `create_bootstrap_pipe_fd` builds the script for zsh, bash, and PowerShell, returns `None` for Fish, for a script over 64 KiB, and for any failed pipe setup. `spawn_command_in_pty` takes the optional pipe, `pre_exec` dup2s its read end onto `BOOTSTRAP_SCRIPT_FD` (3) and skips that descriptor in the close-all loop, and `PtySpawnResult` and `Pty` carry `bootstrap_fd_shell`.
- `app/src/terminal/writeable_pty/pty_controller.rs`: the `pending_bootstrap_fd_shell` field, set by `set_pending_bootstrap_fd_shell` and cleared in `shell_bootstrapped`. `initialize_shell` sources the script from the pipe for a local top-level session whose shell type matches, through `source_bootstrap_from_fd`, and otherwise takes the existing paths unchanged.
- `app/src/terminal/local_tty/terminal_manager.rs`: the shell type is handed to the controller right after the PTY exists and before the event loop starts, so it is set before the first `InitShell` event can be handled.

Runtime owner. Local PTY spawn and the write controller, both retained. Subshells, SSH sessions, and Docker sandbox sessions do not go through this path: the sandbox passes `None`, and the other two never call this `spawn`.

Adaptation. The module paths of the three files follow this fork (`crate::terminal::bootstrap`, `crate::terminal::local_tty`, `crate::terminal::model::session`), and `Pty::new` keeps this fork's two-argument `spawn_pty` call. `pty_controller.rs` is 62 added lines, the same as upstream, and every line is upstream's but the one import path. `unix.rs` is 147 added and 5 removed lines against upstream's 149 and 8; the difference is the import block, which this fork orders differently, and the spawn call.

Omitted. The first hunk of `terminal_manager.rs`, 7 lines in upstream's cloud shell-recovery `replace_shell`, which this fork never carried. So this file has 7 added lines where upstream has 14.

Checked outside the app. The app needs a display to start a session, so the delivery was exercised in real shells on this machine: `/bin/zsh` 5.9 and `/bin/bash` 3.2 on a fresh PTY with an empty `HOME`, the read end of a pipe on FD 3, and the command line of `source_bootstrap_from_fd` typed in. The scripts were the output of this fork's `script_for_shell` for zsh and bash (33,186 and 35,253 bytes; pwsh is 20,870 and fish 21,362, all under the 64 KiB limit).

| Check | zsh | bash |
| --- | --- | --- |
| `Bootstrapped` hook emitted, i.e. the script ran to its end | yes, 0.1 s | yes, 0.1 s |
| FD 3 closed afterwards | yes | yes |
| `warp_bootstrapped` function defined | yes | yes |
| `WARP_BOOTSTRAPPED` set to 1 | yes | yes |
| Error output | none | none |

An empty script on the same path produced no hook, no function, and no flag, so those three checks do not pass on their own. The harness rebuilt the scripts the way `build_script_for_shell` does and matched the dumped output byte for byte.

Not verified. The PowerShell command line was not run: `pwsh` is not installed here. The motivating case, a session restore with many panes in the running app, was not exercised either. Upstream's description says it benchmarked concurrent zsh and bash startup on macOS and Linux, verified the pwsh read and close on macOS, and left manual verification in the desktop app pending when the PR merged.

Tests. `cargo nextest run -p warp -E 'test(bootstrap) | test(pty_controller)'`: 31 passed. Upstream adds no test in this commit.

### `1ee63fe18` Speed up integration tests on Linux: early skip, skip non-recording teardown sleep, and no-GPU winit mode (#17296) — adapted

What it does. Three parts upstream: a skipped integration test returns before the app boots; the 50 ms teardown sleep of `finalize_recording` runs only when a recording was active; and the winit backend gets a no-GPU `test_mode`, with the real-display environment variable scoped to UI tests in `ci.yml`.

Runtime owner. The integration-test driver (`crates/warpui_core/src/integration/driver.rs`) and the integration binary, both retained.

Paths. 6; 3 absent here (`crates/warpui/src/windowing/winit/app.rs`, `window.rs`, and `crates/warpui/src/rendering/wgpu/mod.rs`), and 3 present.

- `driver.rs` is ported as upstream wrote it: 21 added and 3 removed lines, identical to upstream's. `check_should_run_or_cleanup` runs the predicate, cleans up when it is false, and replaces a true predicate with a constant so `run_test_and_cleanup` does not run it twice.
- `crates/integration/src/bin/integration.rs`: the binary calls `check_should_run_or_cleanup` right after building the driver and prints `Skipping integration test: <name>` on a skip. It initializes the feature flags first, because a predicate may read them and that used to happen inside `run_integration_test`; in this fork that function is `warp::init_feature_flags`, not `warp::features::init_feature_flags`. The `cfg_attr(not(unix), ...)` on the binding is dropped: this fork has no non-Unix build.

Omitted. The winit and wgpu hunks (neither backend is in this fork) and the `ci.yml` hunk (this fork's workflow never set `WARPUI_USE_REAL_DISPLAY_IN_INTEGRATION_TESTS`).

Result here. `target/debug/integration test_zshrc_keypress` with `WARP_SHELL_PATH=/bin/bash`, a shell for which that test's predicate is false, printed `Skipping integration test: test_zshrc_keypress` and exited with status 0 in 3.9 s, after the test's setup and cleanup ran. No window was opened. Before the port the binary passed every driver to `run_integration_test`, which boots the app. The tests that do run were not run: they need the GUI harness, which cannot run in a headless session.

## Known Gaps

New in this cycle:

- The PowerShell branch of the pipe bootstrap is upstream's code and was not executed here. A PowerShell session started after this cycle reads its bootstrap script from FD 3 with a command line that no one in this fork has run.
- The pipe bootstrap was checked in real zsh and bash outside the app, not in a session of the running app, and not with many sessions starting at once.
- The macOS install scripts were checked by syntax, ShellCheck, and reading, not by running them.
- No before-and-after timing was measured on this machine for the build-target and profile ports, only the times of the ported tree, which are in Verification.

Unchanged from the 2026-12-24 audit and still open:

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
- `TerminalView::has_queued_command_in_flight` in `app/src/terminal/view.rs` is never used, because its one upstream caller is the read-only shared-session viewer. The other 44 warning sites are dead-code and unused-binding sites in `warp`, `ai`, and `remote_server`, and the 8 `unsafe_op_in_unsafe_fn` in `warpui`.
- `script/install_cargo_binstall` lists one Windows and two Linux archives with their SHA-256 pins. Nothing in this fork runs on those platforms.
- nextest reports `LEAK` when a test's stdout and stderr are still open 100 ms after the test process has exited, and counts such a test as passed. One was reported this cycle: `completion_sources_resolution_tests::multiline_buffer_never_selects_native`.
- `test_open_slash_command_clears_buffer_on_success` and `test_open_slash_command_expands_tilde` create `$TMPDIR/test_file.txt` and `~/warp_tilde_test_file.txt`, so two `warp` suites running at once on one machine make each other fail. Both passed this cycle.
- From the 2026-12-21 release, not a code gap: the release run of tag `v2026.12.21` (`50943125907`) was canceled by the repository owner. No release exists for that tag.
- From the 2026-12-24 release, not a code gap: CI run `51480646802` ended `failure` after 7 attempts, all canceled for runner capacity before any step ran. The release job built, signed, and published the same commit.

## Restored-Surface Scans

The three `AGENTS.md` scans, run as content deltas between `main` (`2c0f130ca`) and the last code commit of the branch (`f8ab05a76`, which holds every port; the documentation commit that follows touches only `docs/agents-wiki/`), with `git grep` under `bash` and ref and line number ignored: all three are identical to `main` (248, 7, and 16 hits). The negative control holds: `v2026.12.05` against `main` reports `scan1: DELTA base=228 head=248`.

The skill's literal `rg` commands on the branch tree give 254, 7, and 16, the same as on 2026-12-24 compared as sorted sets of path and content. Five hits in `app/src/terminal/local_tty/terminal_manager.rs` keep their content and move down seven lines, where the port of `b17ced75b` inserted its block.

This cycle adds no `cfg(windows)` or `cfg(not(windows))` line: the branch's diff against `main` contains none.

## Verification

All cargo commands ran on Rust 1.100.1 with `CARGO_INCREMENTAL=0` and `--locked`, from a clean `target/`, with the dev profile as committed: unlike earlier cycles, `CARGO_PROFILE_DEV_DEBUG=0` was not set, because two of the ports change that profile and the verification would otherwise have replaced what it checks. Each cargo step ran under a guard that stops it below 1.5 GiB of free space; the guard did not trip, and its kill path was tested first on a `sleep`. The data volume had 47 to 48 GiB free at the start of each run.

Each port was verified on its own tree, before it was committed and before the next one was applied.

| Port | Steps | Result |
| --- | --- | --- |
| `cfd8534de` | `cargo metadata --locked`, the test unit graph, `cargo check -p warp --all-targets`, `cargo build -p warp --all-targets`, the settings binary | passed; check 61 s, build 101 s; clean removed 7.7 GiB |
| `dff4ea8e1` | `cargo fmt -- --check`, `cargo check -p warp --all-targets`, `cargo build -p warp --all-targets`, plus the script checks above | passed; check 64 s, build 102 s; clean removed 7.7 GiB |
| `7c4816d63` | `cargo build --workspace --all-targets` | passed; 117 s, `target/` 11 GiB; clean removed 10.5 GiB |
| `8d82f9b63` | `cargo build --workspace --all-targets` | passed; 115 s, `target/` 10 GiB; clean removed 9.3 GiB |
| `b17ced75b` | `cargo fmt -- --check`, `cargo check -p warp --all-targets`, nextest `test(bootstrap) | test(pty_controller)`, `cargo build -p warp --all-targets` | passed; check 62 s, tests 32 of 32 with the build in 81 s, build 38 s; clean removed 6.3 GiB |
| `1ee63fe18` | `cargo fmt -- --check`, `cargo check --workspace --all-targets`, `cargo build -p warp --all-targets`, the integration binary built and run on a skipped test | passed; check 68 s, build 95 s, integration binary 55 s, skip run exit 0; clean removed 9.5 GiB |

The 32 tests of the `b17ced75b` row include one temporary test that wrote the four bootstrap scripts to a file for the shell check; it was removed before the commit, so the row's lasting count is 31.

The two profile ports were also compared through the build unit graph, in their sections above.

On the last code commit of the branch (`f8ab05a76`), from a clean `target/` in one pass:

| Step | Result | Time |
| --- | --- | --- |
| `cargo fmt -- --check` | passed | 5 s |
| `cargo metadata --locked` | passed | 1 s |
| `cargo check -p warp --all-targets` | passed | 64 s |
| `cargo check --workspace --all-targets` | passed | 51 s |
| nextest, the skill's focused filter | 162 passed | 82 s |
| nextest, full `warp` suite | 3285 passed, 3 skipped | 21 s |
| `cargo build -p warp --all-targets` | passed | 38 s |
| `script/lint_shellcheck` | passed | under 1 s |

Every step passed. No step reported an error. The focused run's time includes the build of the test binaries. Neither nextest run reported a `FAIL`, timeout, or signal; the one `LEAK` report is named under Known Gaps. The full suite has the same 3288 tests as on 2026-12-24: none of the six commits adds a test to this fork.

- The warning site list is the same 45 as on 2026-12-24 in both checks, at the same positions: 35 in `app/`, 1 in `crates/ai`, 1 in `crates/remote_server`, and 8 `unsafe_op_in_unsafe_fn` in `warpui`.
- `cargo test -p warp --doc`, run separately from a clean `target/`: 3 passed, 0 failed, 2 ignored, in 90 s with the build of the library.
- `target/` was 7 GiB at the end of the suite. `cargo clean` removed 6.9 GiB, and the volume was back at 47 GiB free.

The integration tests were not run beyond the one skipped test; they need the GUI harness.

## Tag

`v2026.12.26` on `main` via `merge/upstream-2026-12-26` merged with `--no-ff`; `cargo clean` runs after the push.
