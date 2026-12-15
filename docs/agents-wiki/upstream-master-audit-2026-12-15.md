# Upstream Master Audit — 2026-12-15

Incremental audit for `2ceab37d5..upstream/master` (`954f809c8`, 5 commits). The previous audit is `upstream-master-audit-2026-12-14.md`.

## Summary

One commit in the range is ported in part, one is not applicable, and three are rejected. The port is lockfile-only: three packages of a security update move to the upstream versions. No source file changes and no behavior is added.

Of the 27 paths the five commits touch, 3 exist in this fork: `Cargo.lock`, `app/Cargo.toml`, and `.github/workflows/ci.yml`. Only `Cargo.lock` is ported. The other two are edited only in content this fork never carried: two cargo features that are not declared here, and a CI step this fork's workflow does not have.

The range changes one lockfile and four manifests (`app/Cargo.toml`, `crates/managed_secrets_wasm/Cargo.toml`, and the `package.json` and `yarn.lock` of `crates/warp_graphql_schema`). None of the manifest changes applies here. No commit changes the toolchain. No commit is empty.

The upstream tip was `954f809c8` when the cycle began and when it was re-checked while the port's suite ran.

## Commit-by-Commit

### `2819f9e48` Patch CVE-2026-128242, CVE-2026-140009 and CVE-2026-141514 (#17090) — partial lockfile port (`031d95ffa`)

Upstream's `Cargo.lock` moves `actix-http` 3.12.1 to 3.21.3, `actix-router` 0.5.3 to 0.5.6, `actix-server` 2.6.0 to 2.9.4, `actix-web` 4.10.2 to 4.18.2, `impl-more` 0.1.9 to 0.3.11, `quinn-proto` 0.11.16 to 0.11.19, `quinn-udp` 0.5.13 to 0.5.16, `serde_json` 1.0.150 to 1.0.157, and `tauri-winrt-notification` 0.7.2 to 0.7.3. It drops `local-channel` 0.1.5 and the `quick-xml` 0.37.4 copy, and rewrites dependency lines of the moved packages and of the two consumers of `quick-xml` 0.41.0. The Actix update is the fix for CVE-2026-128242. Beside the lockfile, the commit pins `minimatch` 11.0.12 and `ws` 8.23.0 in the GraphQL codegen's `package.json` and `yarn.lock` (CVE-2026-141514 and CVE-2026-140009).

Three of the moved packages are in this fork's lock, each at another version than upstream's pre-commit entry:

| Package | This fork, before | Upstream, before | Upstream, after |
| --- | --- | --- | --- |
| `serde_json` | 1.0.145 | 1.0.150 | 1.0.157 |
| `quinn-proto` | 0.11.14 | 0.11.16 | 0.11.19 |
| `quinn-udp` | 0.5.14 | 0.5.13 | 0.5.16 |

The three differences predate this cycle. Upstream's `serde_json` 1.0.150 came with `2bb3a04b4` (the tink-rust upgrade; that crate is not here), and its `quinn-proto` 0.11.16 with the dependency-group bump `2fe6a4f56`. This fork has had `quinn-udp` 0.5.14 since `4c134aa91`.

The rest of the lockfile diff is for packages this fork does not have:

- The Actix tree is consumed upstream only by `sentry-actix`, which comes with `sentry`. Neither is in this fork, and neither are `impl-more` and `local-channel`. The CVE-2026-128242 fix has nothing to apply to here.
- `tauri-winrt-notification` is the Windows toast notifier of upstream's `warpui` and `notify-rust`. Its removal of `quick-xml` 0.37.4 does not apply: this fork's lock has only `quick-xml` 0.41.0 since `3668bf306`.
- The `socket2 0.5.10` to `0.6.3` lines do not apply: this fork has a single `socket2`, 0.6.3, also since `3668bf306`.
- `crates/warp_graphql_schema/` is removed. The npm pins are development-only dependencies of its codegen.

Application. `git cherry-pick --no-commit 2819f9e48` reported modify/delete on both `crates/warp_graphql_schema` files, resolved with `git rm`, and nine conflict blocks in `Cargo.lock`: the Actix blocks were aligned against the beginning of this fork's file, and each of the three target hunks conflicted on its pre-image. The lock was taken back to this fork's state and regenerated with `cargo update -p <name>@<old> --precise <new>` for the three packages, as on 2026-11-26 and 2026-12-05.

Result: 54 insertions and 9 deletions in `Cargo.lock`.

- `serde_json`, `quinn-proto`, and `quinn-udp` are at upstream's version and checksum.
- `serde_json` swaps `ryu` for `zmij`. `ryu` 1.0.20 stays in the lock for `serde_yaml`, `serde_urlencoded`, `jaq-json`, `csv`, and `compact_str`.
- `quinn-proto` 0.11.19 needs `rand` 0.10 and `rand_pcg`, which need `rand_core` 0.10 and `chacha20`. Five entries are added: `rand` 0.10.1, `rand_core` 0.10.1, `rand_pcg` 0.10.2, `zmij` 1.0.21, and `chacha20` 0.10.2. `getrandom` 0.4.3 gains the `rand_core` 0.10.1 dependency.
- Cargo resolved `rand` 0.10.5, `rand_pcg` 0.10.3, and `zmij` 1.0.23, newer than upstream's entries. They were re-pinned to upstream's versions. `rand_core` 0.10.1 came out equal.
- `cargo update` rewrote the `windows-sys` line of ten unrelated packages to 0.52.0: `colored`, `dlmalloc`, `errno`, `is-terminal`, `jiff`, both `rustix` entries, `tempfile`, `winapi-util`, and `quinn-udp`. Each was put back to its previous value.
- `cargo metadata --locked` passes and leaves the lock untouched.

Against upstream's post-commit lock, package by package, the `serde_json`, `rand_core`, `rand_pcg`, and `zmij` blocks are identical. The remaining differences:

- `chacha20` is 0.10.2 here and 0.10.0 upstream. This is the one entry of the port that does not follow upstream's version. Both 0.10.0 and 0.10.1 are yanked on crates.io and marked `[YANKED]` in the crate's changelog, and 0.10.2 (2026-08-27) fixes "Use of SSE4.1 intrinsic in SSE2 backend of RNG and legacy (64-bit counter) variants". `cargo update -p chacha20@0.10.2 --precise 0.10.0` prints a yank warning. 0.10.2 is a patch release inside `rand`'s `^0.10.0` requirement. Taking upstream's version is one `cargo update -p chacha20@0.10.2 --precise 0.10.0` away.
- `quinn-proto` lists `aws-lc-rs` upstream and not here. Upstream's dependency graph enables that crypto feature of `quinn-proto`; this fork's enables only `ring`. It was the same before the port, in 0.11.16 and in 0.11.14.
- `rand` lists `getrandom 0.4.3` here and `getrandom 0.4.2` upstream. This fork's lock already had `getrandom` 0.4.3, and the commit does not touch upstream's `getrandom` entry. 0.4.3 does not list the `wasip2` and `wasip3` target dependencies that 0.4.2 does.
- `rand` lists `chacha20` without a version here because the fork has one copy; upstream's reads `chacha20 0.10.0` beside a 0.9.1 copy. For the same reason `quinn-udp` lists `socket2` here and `socket2 0.6.3` upstream.

### `2e9445ae4` [QUALITY-2529] Enable session lifecycle events and agent messages in Warp builds (#17191) — rejected

The commit adds `session_agent_messages` and `session_lifecycle_events` to the `default` feature list of `app/Cargo.toml`, which turns two session-backed capabilities of cloud executions on in every Warp build. Upstream's description names a paired warp-server change.

Neither feature is declared in this fork. `session_agent_messages` and `session_lifecycle_events` have no occurrence in `app`, `crates`, or `Cargo.toml`, and none of the 43 entries of this fork's `default` list is a cloud session capability. The `session_lifecycle_events` cargo feature was introduced by `ab844123a`, rejected on 2026-12-08 together with `FeatureFlag::SessionLifecycleEvents`. `81190ebc0`, rejected on 2026-12-10, belongs to the same line of work.

### `54f0b8580` Support reasoning effort for custom gateway (#17132) — rejected

The reasoning effort saved on a custom OpenAI Responses gateway model becomes the default of third-party harness runs. The value arrives through the task-secrets GraphQL query (`reasoningEffort` on `TaskGatewayConfiguration`) and the startup JSON, `ResolvedGateway` gains a `reasoning_effort` field, and the agent SDK's driver applies it through the harness model configuration and the `models.json` it writes for Pi.

All 12 paths are fork-absent: seven under `app/src/ai/agent_sdk/driver/`, three under `app/src/server/server_api/`, `crates/graphql/src/api/queries/task_secrets.rs`, and the GraphQL schema. This fork has no occurrence of `ResolvedGateway`, `GatewayProtocol`, `HarnessModelConfig`, `third_party_harness_model_config`, `configure_model_and_thinking_through_acp`, `gateway_models`, `prepare_pi_environment_config`, `TaskGatewayConfiguration`, `reasoning_level`, or `WARP_PI_GATEWAY_API_KEY`.

The gateways were introduced by `73222f58f`, rejected on 2026-12-09, and the harness configuration writer was rejected with `085748e81` on 2026-12-11. The ACP client of this fork writes no agent configuration and has no gateway model. Its `reasoning_effort` occurrences in code are its own: the config-option tests in `app/src/ai/acp/tests.rs` and the OpenAI-compatible terminal suggestions client.

### `954f809c8` Fix managed Azure DevOps checkout on Windows (#17168) — rejected

Managed checkouts on hosted Windows runners use Warp's read-only git credential helper, with host matching, for Azure Repos only, and the failure diagnostics probe each checkout URL. The code is the managed environment checkout of the agent SDK driver: `EnvironmentCheckoutArgs` in `warp_cli`, run by `agent_sdk/driver/environment*.rs` with Warp-provisioned credentials on a Windows host.

All nine paths are fork-absent: six under `app/src/ai/agent_sdk/driver/`, `app/src/tracing/child_process_tests.rs` (this fork has no `app/src/tracing/`), and `crates/warp_cli/src/environment_checkout.rs` and `environment_checkout_tests.rs` (this fork's `warp_cli` has `completions.rs`, `config_file.rs`, `json_filter.rs`, `json_filter_tests.rs`, and `lib.rs`). `EnvironmentCheckoutArgs`, `READ_ONLY_CREDENTIAL_HELPER`, `managed_azure_devops_credentials`, `has_managed_azure_devops_credentials`, and `legacy_preparation` have no occurrence in the fork's code. The checkout stack was rejected before with `efb589213` (2026-12-11) and `ab6d6a880` (2026-12-05).

### `517d1146e` Avoid recompiling workspace during CI doc tests (#17185) — not applicable

Upstream's CI stops recompiling the workspace in its `Run doc tests` step. On Windows the step passes `--exclude integration`, and `managed_secrets_wasm` adds `rlib` to its crate types so that it stays in the doc-test unit graph.

This fork's `.github/workflows/ci.yml` is its own 62-line workflow with two jobs on `macos-15`. It has no doc-test step, no matrix, and no `WORKSPACE_TEST_ARGS`. The `integration` crate exists here as `crates/integration`, but no workflow step runs doc tests, so there is nothing to exclude it from. `crates/managed_secrets_wasm/` is removed.

## Known Gaps

- New, from this cycle: this fork's lock pins `chacha20` 0.10.2 where upstream's pins the yanked 0.10.0. Other entries that differ from upstream's lock for reasons that predate the cycle are listed under `2819f9e48`. One more is `rustix` 1.1.6: it lists `windows-sys 0.59.0` here and `0.61.2` upstream. That line is compiled only on Windows.
- Unchanged from 2026-12-14: `set_edit_buffer_text_for_test` on `QueuedPromptsPanelView` is never used. It is a test helper for the panel tests of `5a35550d3`. This fork carries two of those tests since 2026-12-13, and neither calls it.
- Unchanged from 2026-12-10: pi-acp's other non-model chunks that carry no `_meta`, such as queue, retry, and compaction notices, are rendered as agent output. Upstream leaves them out of scope as well.
- Unchanged from 2026-12-10: the two Pi drops are keyed on the registry id `pi-acp`. If the registry entry were renamed, the notice and the notifications would be rendered again.
- Unchanged from 2026-12-10: an extension failure that pi-acp tags as a notification with level `error` is dropped with the rest, which is upstream's rule.
- Unchanged: a test-only build (`cargo nextest run -p warp`) reports `unused dependency embed_plist` for the `warp` manifest. It is a false positive of Cargo's `unused_dependencies` lint: the only user is the `warply` binary, which has `test = false`, so a test build never compiles it. `cargo build -p warp --all-targets` reports nothing.
- Unchanged: `clippy::collapsible_if` fires about 770 times across 274 files, because the edition-2024 port did not take `abea51cd1`'s let-chain collapse.
- Unchanged: `block v0.1.6` is reported by Cargo as rejected by a future Rust version.
- Unchanged warnings: `TerminalView::has_queued_command_in_flight` in `app/src/terminal/view.rs` is never used, because its one upstream caller is the read-only shared-session viewer, which this fork removed. With the helper above, 33 further dead-code and unused-binding warning sites sit in no file this cycle touches: 31 in `warp`, 1 in `ai`, and 1 in `remote_server`. 20 of them are the unused bindings of one destructuring in `app/src/terminal/input/slash_commands/mod.rs`. There are also eight `unsafe_op_in_unsafe_fn` in `warpui`, and the linker note about the oversized `__eh_frame` section of the `warply` binary.
- Unchanged and not a defect: `script/install_cargo_binstall` lists one Windows and two Linux cargo-binstall archives with their SHA-256 pins, as `f3b156487` took them from upstream. Nothing in this fork runs on those platforms.
- Unchanged, with the measurements in the 2026-12-13 audit: nextest reports `LEAK` when a test's stdout and stderr are still open 100 ms after the test process has exited, and counts such a test as passed. It came up in a minority of back-to-back full-suite runs, on 7 different tests, under parallel load.
- Unchanged, with the measurements in the 2026-12-13 audit: `test_open_slash_command_clears_buffer_on_success` and `test_open_slash_command_expands_tilde` create `$TMPDIR/test_file.txt` and `~/warp_tilde_test_file.txt`. With two `warp` suites running at the same time on one machine, one deletes the file the other is about to open, and the other fails. Neither fails in a single-suite run. Both are byte for byte upstream's and are left as they are.
- Unchanged, open since 2026-12-14: this fork carries 11 of the 40 tests of upstream's `queued_prompts_tests.rs`. Eleven of the 29 missing tests exercise behavior this fork keeps and need two test helpers.

## Restored-Surface Scans

The three `AGENTS.md` scans, run as content deltas between `main` and this cycle's code tree (`031d95ffa`) with `git grep` under `bash` (ref and line number ignored): all three are identical to `main` (248, 7, and 16 hits). Both sides are commit objects. The negative control holds: `v2026.12.05` against `main` reports `scan1: DELTA base=228 head=248`. The skill's literal `rg` commands give 254, 7, and 16, the same as on 2026-12-14.

The cycle changes `Cargo.lock` only. No hunk adds a `cfg(windows)` or `cfg(not(windows))` line.

## Verification

All cargo commands ran on Rust 1.100.1 with `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_INCREMENTAL=0`, and `--locked`, from a clean `target/`. The suite is the per-port sequence of the skill: fmt, `cargo metadata --locked`, `cargo check -p warp --all-targets`, `cargo check --workspace --all-targets`, the skill's focused suite, the full `warp` suite with `--no-fail-fast`, `cargo build -p warp --all-targets`, and `script/lint_shellcheck`. It ran on the tree of the only code commit of the cycle (`031d95ffa`), checked against the tree hash before the commit. The commits after it change `docs/` only.

| Port | check `-p warp` | check workspace | focused | `warp` full | build |
| --- | --- | --- | --- | --- | --- |
| `2819f9e48` | 135 s | 109 s | 162 | 3283 | 9 s |

Every step passed. The full-suite count is passed tests; the run also skips 3. The focused suite took 183 s with the test-binary build, and the full suite 45 s. `cargo fmt -- --check` took 8 s.

The two checks took longer than on 2026-12-14 (67 s and 50 s). `serde_json` has 44 consumers in this lock, and its new version recompiles each of them.

On the same tree:

- `cargo build -p warp --all-targets --message-format short` — passed. No `unused_dependencies` warning in this build.
- `script/lint_shellcheck` — passed under ShellCheck 0.11.0 (empty output, exit 0).
- The warning site list is the same 45 as on 2026-12-14, in both checks: 35 in `app/`, 1 in `crates/ai`, 1 in `crates/remote_server`, and 8 `unsafe_op_in_unsafe_fn` in `warpui`.
- The full suite reported no `FAIL`, `LEAK`, timeout, or signal.
- `target/` was 6 GiB at the end. The data volume had 8 GiB free when the cycle began (`df -g`), 5 GiB while the test binaries were being built, and 11 GiB after `cargo clean`. This session removed no file for that.

No step reported an error. The integration tests were not run; they need the GUI harness, which cannot run in a headless session. This cycle does not touch them.

## Tag

`v2026.12.15` on `main` via `merge/upstream-2026-12-15` merged with `--no-ff`; `cargo clean` runs after the push.
