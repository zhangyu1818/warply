# Upstream Master Audit — 2026-12-05

Incremental audit for `f3ab08cf8..upstream/master` (`2bc200cbe`, 24 commits). The previous audit is `upstream-master-audit-2026-11-29.md`.

## Summary

Seven commits are ported (one verbatim, six adapted or partial) and seventeen are rejected or not applicable on fork-absent surfaces. The ports are a local security fix in the secret-redaction patterns (`9f7afa853`), a partial lockfile port of the dependency security audit (`686a64a26`), an explicit rustls provider and post-quantum pin (`311762068`), the removal of the telemetry-only payloads that the Next Command model kept carrying after telemetry was deleted (`3a09ce1a5`), lightbox scroll and zoom with its never-ported `ButtonTheme` prerequisite (`087f4b4f5`, `2e5ff6f42`), three of four timing-sensitive test stabilizations (`d872f1050`), and the removal of an unused composite-action input (`431cc5010`). No removed product surface was reintroduced.

## Commit-by-Commit

### `3a09ce1a5` Remove unused telemetry events (#16996) — adapted, ported as `bf30c90bc`

Upstream deletes four `TelemetryEvent` variants and everything that existed only to feed them. This fork removed external telemetry at its baseline, so the event enum and every `send_telemetry_from_ctx!` site were already gone; what survived were the telemetry-only payloads themselves.

- `app/src/ai/predict/next_command_model.rs`: applied with a three-way patch. `HistoryBasedAutosuggestionState`, the `request_duration_ms` timestamp plumbing (`chrono::Utc`, `start_ts_ms`, `end_ts_ms`), and both fields on `NextCommandSuggestionState::Ready` are removed exactly as upstream. `ZeroStateSuggestionInfo` shrinks to `{ predicted_command, is_from_ai }`. Conflicts were resolved to upstream's post-image with the fork's `TerminalInputSuggestions*` types in place of upstream's `GenerateAIInputSuggestions*` types.
- Fork adaptation: the `[terminal-suggestions] next command response received` debug line no longer logs `duration_ms`, because the value it reported is the field upstream deleted.
- `app/src/terminal/input.rs`: the `ZeroStateSuggestionInfo` destructure takes upstream's post-image (the let-chain form binding `predicted_command`), which also removes the fork's `_should_collect_ugc` placeholder that the baseline telemetry removal had left behind.
- `app/src/terminal/model/blocks.rs`: `bootstrap_block_contents` is deleted. It existed only for `TelemetryEvent::BootstrappingSlowContents` and has no caller here.
- Omitted: `app/src/server/telemetry/events.rs` (fork-absent) and the remaining hunks of `input_model.rs`, `input.rs`, and `view.rs`, which remove telemetry imports and emission sites that this fork never had (`should_collect_ai_ugc_telemetry`, `send_telemetry_from_ctx!`, `PrivacySettings`, `maybe_send_autodetection_telemetry_on_manual_toggle`, `SlowBootstrapInfo`, `BootstrappingSlowContents`: zero hits in the fork).

### `5083b5392` Append dogfood-gated fading Warp end cards to computer-use videos (#17011) — rejected (fork-absent surface)

A branded end card for computer-use recordings, built in the `crates/computer_use` recording, overlay, and post-process modules and the built-in `computer_use_mcp` server. Fourteen of the seventeen paths are fork-absent. The three that exist are touched only where this commit needs the recording stack: `app/src/lib.rs` inside `run_computer_use_mcp` and `crates/computer_use/src/lib.rs` inside `post_process_recording` (both absent here), and `crates/warp_features/src/lib.rs`, which adds a `VideoRecordingEndCard` flag beside `VideoRecording` — a flag this fork has never carried. This matches the 2026-11-29 classification: there is no computer-use recording surface to append an end card to.

### `156b3a0ca` Use wall-clock time for staging IAP token expiry (#17016) — rejected (fork-absent surface)

Staging in-app-purchase token expiry moves from `Instant` (which stops during macOS sleep) to wall-clock time. Three of the four paths are fork-absent (`crates/warp_server_client/src/iap{,_tests}.rs` and `app/src/settings_view/main_page.rs`); the fork-present `app/src/lib.rs` hunk subscribes to `SystemStatsEvent::CpuWasAwakened` for `IapManager`, which has zero occurrences in this fork (no `IapManager`, `iap_config`, or `CachedToken`). Staging IAP routing was rejected on 2026-11-05.

### `c89fa4097` Preserve cumulative Pi usage across executions with native session restoration (#16983) — rejected (fork-absent surface)

All seven paths are under the removed `app/src/ai/agent_sdk/driver/harness/` (the ACP harness `resume.rs`, `pi_transcript.rs`, `pi_usage.rs`). Zero fork anchors (`pi_usage`, `PiUsage`, `pi_transcript`).

### `0b7829feb` Add launch-gated wait-for-events harness skill (#16874) — rejected (bundled skill)

Adds `resources/bundled/harness_skills/wait-for-events/SKILL.md` and links it from the child-orchestration skill. Bundled harness skills are a removed surface (the directory is absent); the waiting logic it depends on lives in the removed `agent_sdk`.

### `686a64a26` fix(deps): patch CVE-2026-123609 and compatible security advisories (#17015) — partial lockfile port, ported as `3668bf306`

A lockfile-only security audit (36 advisory matches). Every hunk was walked against this fork's `Cargo.lock` and the packages present here were moved to the exact upstream version and checksum with `cargo update --precise`, then verified package by package against the upstream lockfile:

- Bumped to upstream's versions: `anyhow` 1.0.103, `crossbeam-epoch` 0.9.20, `event-listener` 5.4.2, `form_urlencoded` 1.2.3, `h2` 0.4.16, `idna` 1.1.0, `libz-sys` 1.1.33, `linux-raw-sys` 0.12.1, `memmap2` 0.9.11, `mio` 1.2.0, `percent-encoding` 2.3.2, `plist` 1.10.0, `quick-xml` 0.41.0, `rust_decimal` 1.43.0, `rustix` 1.1.6, `rustls` 0.23.46, `socket2` 0.6.3, `symbolic-common` 12.17.3, `tokio` 1.51.6, `tokio-macros` 2.7.0, `url` 2.5.9, `zstd` 0.13.4, and `zstd-safe` 7.4.0, with the matching consumer dependency-line updates (21 packages).
- Dropped from the lock because nothing in this fork consumes them any more: `ahash` 0.7.8, `base64` 0.21.7, `bitvec`, `funty`, `line-wrap`, `memmap2` 0.8.0, `memoffset` 0.9.0, `radium`, `safemem`, `seahash`, `simdutf8` 0.1.5, `tap`, `wyz`, and the whole rkyv 0.7 tree (`rkyv`, `rkyv_derive`, `bytecheck`, `bytecheck_derive`, `ptr_meta`, `ptr_meta_derive`, `rend`). Upstream moves the rkyv tree to 0.8 for `cynic`, which this fork does not have; here `rust_decimal` was the only consumer and 1.43.0 no longer depends on it.
- Omitted: the `cynic` 3.13 / `cynic-parser` / `cynic-codegen` / `cynic-proc-macros`, `rmcp` 3.9, `lru` 0.18.2, `wayland-scanner`, and `lalrpop` entries (fork-absent crates or different majors), `ctutils` (the fork is already on 0.4.8), `counter` (already deduplicated), and the `quick-xml` 0.37.4 copy that only upstream's Windows notification crate needs.
- Lock discipline: `cargo update` also rewrote ten unrelated `windows-sys` dependency lines down to 0.52.0 (the known resolver side effect); those lines were restored to their previous values and `rustix` 1.1.6 was aligned to upstream's `windows-sys 0.59.0`. `cargo metadata --locked` passes and every `cargo` command below ran with `--locked`.

### `c485d2629` Support loading agent hooks from deferred Factory repositories (#17039) — rejected (fork-absent runtime owner)

Adds on-demand activation of Factory agent hooks from deferred repositories after `$OZ_CLI environment-checkout` clones them. The deferred sources come from the Warp server's execution bootstrap (`supportsDeferredAgentHooks`, `allowDeferred` on `ConfiguredHookSource`) and are consumed by the `agent_sdk` driver, which partitions them and writes the `checkouts/` marker that `HookRuntime::active_snapshot` scans. Every producer is a removed surface: `crates/graphql`, `crates/warp_graphql_schema`, `app/src/server/server_api/prewarmed_sandbox.rs`, and eighteen `agent_sdk` files are fork-absent, and the fork has no `ConfiguredHookSource`, `RepositoryIdentity`, `CheckoutMarker`, `hook_repository_path`, or `supportsDeferredAgentHooks` anchor.

This fork's only hook-source producer is `load_project_hook_sources`, which loads a single local `<cwd>/.cursor/hooks.json`; there is no deferred slot, no checkout marker directory, and no `environment-checkout` writer, so nothing can activate. The fork-present hunks were read individually: the hooks-library refactor (`load_manifest`, `activate_deferred_sources`, `validate_explicit_source`, `rebuild_snapshot_from_manifest`) produces the same bindings, diagnostics, and load failures as the current `install_explicit_source` loop for an all-eager source list; the boundary hunks (`tool_result.rs`, `prompt.rs`, `session.rs`, `stream.rs`, `turn.rs`, `pre_tool.rs`, `controller.rs`) are a mechanical swap of `is_active(ctx)` + `snapshot(ctx)` for `active_snapshot(ctx)`; and `PreToolVerdictCache`'s new `registry_revision` key can only differ once a deferred source activates. None of them changes behavior here, so porting them would add scaffolding with no runtime owner.

### `6d29ad600` fix: bump graphql schema npm deps for remaining Dependabot advisories (#16902) — not applicable

Development-only `package.json`/`yarn.lock` bumps for the GraphQL codegen in `crates/warp_graphql_schema`, which is fork-absent.

### `431cc5010` Check out the release branch in release build jobs (#16944) — partial port, ported as `559e256f2`

The composite `prepare_environment` action declared a `ref` input that none of its steps read. Upstream removes the input and moves the ref onto each job's `actions/checkout`. The fork's Sparkle release workflow never passed `ref` to the action (its one checkout already builds the tag), so the twenty `create_release.yml` hunks are not applicable; the action's dead `ref` input exists here and is removed.

### `087f4b4f5` Add scroll and zoom to opened Mermaid diagrams (#17021) — adapted, ported as `b62b9bee0` (with prerequisite `a6d9bd79a`)

Adds minus/Fit/plus controls, centered Ctrl+wheel zoom (fit to 32× fit), and two-axis scrolling to the shared image lightbox used for Mermaid cards, Markdown and plan diagrams, and ordinary images, behind `FeatureFlag::LightboxZoom`. A purely local UI feature in a retained surface.

- `crates/ui_components/src/lightbox/viewport.rs` and `viewport_tests.rs` are copied from upstream; the only change is the `warpui_core::` import paths, which become `warpui::` because this fork kept the single `warpui` crate.
- `crates/ui_components/src/lightbox.rs` and `app/src/workspace/lightbox_view.rs` were applied with a three-way patch and match upstream's post-image apart from the fork's import block and the two pre-existing differences in `lightbox_view.rs` (export placement and the nested `if let` around `when_loaded`). The `LightboxZoom` enum variant and its `DOGFOOD_FLAGS` entry are content-identical to upstream.
- Prerequisite: upstream's zoom buttons use the lightbox's `ButtonTheme`, a dark-scrim button theme from `2e5ff6f42` (#11783) whose lightbox hunk was never ported — the 2026-08-12 re-audit took only that commit's paint-bound image sizing. The hunk is backfilled first (`a6d9bd79a`) so the zoom buttons and the existing close/navigation buttons share one theme.
- Flag wiring: `FeatureFlag::LightboxZoom` is enabled via the `lightbox_zoom` cargo feature in `app/Cargo.toml` `default` and bridged in `enabled_features()`, following the fork's retained-feature pattern; upstream enables it only through `DOGFOOD_FLAGS` (Dev and Local) and reports that the scrollbar styling has not had a visual verification pass. Removing `lightbox_zoom` from the `default` list returns the viewer to its fitted-image rendering.

### `2bcb32fe5` [3PCU] Let third-party harness runs publish screenshots like native runs (#17035) — rejected (fork-absent surface)

Third-party harness runs publish screenshots through the Warp server media-links endpoint. Twenty-eight of the twenty-nine paths are fork-absent (`agent_sdk`, `server_api/harness_support`, `crates/computer_use_mcp`, `crates/warp_cli` harness support, bundled harness skills). The fork-present `app/src/lib.rs` hunk edits `run_computer_use_mcp`, which this fork does not have.

### `ab6d6a880` Fix Windows cloud agent checkout: only request job breakaway when permitted (#17026) — rejected (Windows host code)

Windows process-creation flags in `crates/command`: `CREATE_BREAKAWAY_FROM_JOB` is requested only when the host job allows it, through a new `windows.rs` helper. Every hunk is inside `#[cfg(windows)]` blocks or the new Windows test module, and the fork's `crates/command` has no `CREATE_BREAKAWAY_FROM_JOB` or `windows` module. Local Windows host code is a removed platform.

### `5bb7254c8` Speed up Namespace build-cache setup: skip toolchain downloads and redundant mounts (#16553) — not applicable

All seven paths are in `crates/build_cache`, which is fork-absent.

### `e9e7f045d` [3PCU] Give Pi harness runs the computer use MCP server (#17045) — rejected (fork-absent surface)

All nine paths are under the removed `app/src/ai/agent_sdk/` (Pi harness, ACP MCP projection, `mcp_startup`). The server-side companion is warp-server#23236.

### `d872f1050` Stabilize four timing-sensitive Windows tests (#17051) — adapted, ported as `ef55bf904`

Test-only stabilization, with no production change. Three of the four tests exist here under different file names:

- `test_searcher_async` (`crates/warp_search_core/src/searcher_tests.rs` → the fork's `app/src/search/searcher_test.rs`): the four fixed `sleep(200ms)` waits become a five-second `assert_eventually_eq` poll. The function was byte-identical to upstream's, so the hunk applied as-is and is content-identical.
- `cmd_enter_from_active_non_empty_agent_view_requires_confirmation` and `drag_drop_image_in_cli_agent_long_running_command_pastes_via_clipboard` (`view_tests.rs` → the fork's `view_test.rs`): both confirmation keypresses are dispatched in one app transaction; the paste test awaits the first PTY write through a oneshot with a five-second timeout and keeps its image in a RAII temp directory.
- Fork adaptations in `view_test.rs`: the fixed `cmd-enter` keystroke and the macOS-only `0x16` paste byte stay (no `cfg!(windows)` arms), and the test's fork-specific setup (`initialize_agent_transcript_navigation_test`, no `AgentView` flag override) is kept.
- Omitted: `app/src/terminal/shared_session/sharer/network_tests.rs` (`test_reconnect_retries_eof_before_ack`), which belongs to the removed shared-session surface.

### `736e6457b` Build cache: cheap sub-project detection and resilient global mount (#16587) — not applicable

All six paths are in `crates/build_cache`, which is fork-absent.

### `9f7afa853` Improve detection of API keys in secret redaction (#17050) — ported verbatim as `e3288d2d6`

The default secret patterns now match OpenAI project, service-account, and admin keys and Anthropic admin keys with base64url bodies in full, and the generic `sk-` pattern accepts underscores. Cherry-picked with `git cherry-pick --no-commit`; the regex and test hunks are content-identical to upstream and `cargo nextest run -p secret_redaction` passes 16 tests including the three new ones. The one adaptation is the NOTE above `DEFAULT_REGEXES_WITH_NAMES`: upstream's replacement text describes Warp-server seeded and synced secret regex lists, which this fork does not have (the constant has no app-side consumer here), so the stale server-side NOTE line is removed instead of reworded.

### `d91648f4b` [3PCU] Enable the computer use MCP server for third-party harnesses in all builds (#17053) — rejected (fork-absent surface)

Promotes `FeatureFlag::ComputerUseMcp` to all builds and adds the `computer_use_mcp` cargo feature, plus `BlocklistAIPermissions::computer_use_allowed_without_asking` over `TeamScope` for the `agent_sdk` MCP startup path. The flag, the cargo feature, `crates/computer_use_mcp`, and the new method's anchors (`session_computer_use`, `TeamScope`) are all absent here; the fork has no app-side computer-use MCP server.

### `311762068` Pin rustls to aws-lc-rs with post-quantum key exchange preferred (#17058) — adapted, ported as `287a3dc3c`

The workspace `rustls` dependency names `aws_lc_rs` and `prefer-post-quantum` explicitly instead of inheriting them from rustls's default features, so the hybrid post-quantum key exchange stays first unless a dependency opts out on purpose. This fork's rustls use is the same aws-lc-rs provider (reqwest's `rustls-tls-*` features and the `rustls::crypto::aws_lc_rs::default_provider()` install in `app/src/lib.rs`), so the workspace `Cargo.toml` hunk applies content-identically. Omitted: the `crates/websocket` hunk (fork-absent crate). `Cargo.lock` is unchanged, as upstream noted.

### `1a2eae096` Fix native Oz progress reporting after wait resumption (#17044) — rejected (fork-absent surface)

Both paths are `app/src/ai/blocklist/local_agent_task_sync_model{,_tests}.rs`, which were removed with the ambient-agent stack. Zero fork anchors.

### `74fe69a4f` Report IN_PROGRESS before starting a harness driven over ACP (#17063) — rejected (fork-absent surface)

Reports `IN_PROGRESS` to the Warp server before an `agent_sdk` harness launches, so the server accepts the harness conversation request. Both paths are in the removed `app/src/ai/agent_sdk/`.

### `c02ba6d90` Report harness final-save failures instead of success (#16767) — rejected (fork-absent surface)

A new `agent_sdk` `harness_outcome.rs` classifies final conversation-save failures for the server report, with `server_api/presigned_upload` changes. All six paths are fork-absent; the fork's own ACP client has no server report or transcript upload.

### `b20533d06` Trace Claude harness startup stages (#16917) — rejected (fork-absent surface)

Setup timing events for Claude harness startup in `agent_sdk/driver/harness/claude_code.rs` and `setup_observability.rs`. All three paths are fork-absent and the tracing target is the removed telemetry stack.

### `2bc200cbe` Handle inference cost oneof without billing provider estimates (#17062) — rejected (fork-absent surface)

Re-pins the `warp_multi_agent_api` proto and migrates request metadata, persisted usage totals, and usage-popover aggregation to the `InferenceUsage.cost` oneof. The fork has no `warp_multi_agent_api` dependency, no `ChargedUsageTotals`/`EstimatedTokenCost`/usage popover anchors (the APP-5720 request-metadata stack was rejected on 2026-09-16), and its `crates/persistence/src/model.rs` hunk is anchorless. No lockfile hunk applies.

## Restored-Surface Scans

The three skill scans, run as baseline deltas between `main` and the merge branch with `git grep` (line numbers ignored), are content-identical: the cloud/auth/billing/telemetry pattern keeps its 228 hits (the literal `rg` command reports 234), the MCP/skills pattern its 7 (the agent-hooks Cursor adapter's `mcp_server_id` protocol field and `mcp_server_denylisted` permission bit), and the platform pattern its 16 (the retained SSH `ForwardX11=no` option, `#[cfg(windows)]` test shims, and a ConPTY comment in the zsh bootstrap). The only textual movement is two `searcher_test.rs` doc comments that shifted down with the ported test hunk.

## Verification

All commands ran with `CARGO_PROFILE_DEV_DEBUG=0` and `--locked` (as `.github/workflows/ci.yml` does). No errors surfaced, so nothing needed fixing; the warnings are the same pre-existing set as the 2026-11-29 run (eight `unsafe_op_in_unsafe_fn` warnings in `warpui`, one each in `remote_server` and `ai`, and dead-code/unused-variable sites in `warp`, none in a file this cycle touches).

- `cargo nextest run -p secret_redaction` — 16 passed, including the three new key-format tests.
- `cargo nextest run -p ui_components -E 'test(lightbox)'` — 4 passed (the upstream viewport tests, including event routing with the flag disabled and enabled).
- `cargo fmt -- --check` — passed repo-wide.
- `cargo check -p warp --all-targets --message-format short` — passed (53s; zero errors).
- `cargo check --workspace --all-targets --message-format short` — passed (54s; zero errors).
- `cargo nextest run -p warp -E 'test(slash_command) | test(acp) | test(terminal_suggestions)'` — 157 passed, 3075 skipped (83s).
- `cargo nextest run -p warp -E 'test(test_searcher_async) | test(cmd_enter_from_active_non_empty_agent_view_requires_confirmation) | test(drag_drop_image_in_cli_agent_long_running_command_pastes_via_clipboard)'` — 7 passed (the three stabilized tests plus four `test_searcher_async*` neighbors the filter also matches).
- `cargo build -p warp --all-targets --message-format short` — passed (3s on top of the test-binary build).
- `cargo metadata --locked` — passed after the lockfile edits.

## Tag

`v2026.12.05` on `main` via `merge/upstream-2026-12-05` merged with `--no-ff`; `cargo clean` runs after the push.
