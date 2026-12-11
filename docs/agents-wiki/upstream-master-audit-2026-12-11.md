# Upstream Master Audit — 2026-12-11

Incremental audit for `81190ebc0..upstream/master` (`efb589213`, 6 commits). The previous audit is `upstream-master-audit-2026-12-10.md`.

## Summary

No commit in the range is ported. All six are rejected on removed surfaces. Four belong to the old agent SDK and its warp-server and GraphQL companions: managed MCP config batching, the GitHub-verified commit publisher, the Codex harness configuration, and Factory skill references. One is Oz cloud-agent copy. One is a Windows-only branch of a bootstrap script this fork keeps.

Of the 30 touched paths, 3 exist in this fork: `app/src/lib.rs`, `crates/warp_cli/src/lib.rs`, and `script/install_cargo_binstall`. Each hunk in them is listed under its commit below with the reason it has no effect here.

No commit in the range changes the lockfile, a manifest, or the toolchain.

## Commit-by-Commit

### `e66785261` Batch managed MCP config resolution at startup (#17134) — rejected

Agent startup resolved managed MCP server configs one request at a time, eight in flight. It now requests up to 50 at once, in spec order, and sends no request when there is nothing managed to resolve. The request is a new warp-server mutation, `createManagedMcpClientConfigs`, and the description says startup does not fall back to the single-config mutation.

All eight paths are fork-absent: three under `app/src/ai/agent_sdk/driver/`, two in `app/src/server/server_api/` (one added), two in `crates/graphql/` (one added), and the schema in `crates/warp_graphql_schema/`. `ManagedMcpClient`, `create_managed_mcp_client_config`, `mcp_startup`, `resolve_mcp_spec`, `WellKnownMcpIds`, and `managed_mcp` have no occurrences in this fork. MCP servers are configured by the ACP agent process here; the app neither resolves nor starts them.

### `ffc929571` [REMOTE-3931] Port the Factory verified commit publisher to macOS and Windows (#17143) — rejected

The 2026-12-10 audit rejected `34b0d1904`, which added the hidden `PublishVerifiedCommit` command, for two reasons: it was Linux-only, and its callee is removed here. This commit removes the first reason by widening the cfg gates to Linux, macOS, and Windows. The second stands.

Five of the seven paths are fork-absent under `app/src/ai/agent_sdk/`. The publisher's `run`, the restricted GitHub App credential store it reads (`~/.warp/github-git`), and `verified_commit.rs` all live there. `existing_publish_token` returns the token only when `WARP_GITHUB_CREDENTIAL_MODE` is `restricted_installation`, which its own message states as "Verified publication requires a restricted hosted GitHub run". The rest of the commit makes that reader work with native path separators: `validate_publish_credential_path` checks owner and mode on unix and reparse points on Windows, `read_publish_token` opens with `O_NOFOLLOW` on unix and a reparse-point flag on Windows, and the origin URL, the credential file, and the commit message accept CRLF.

The two fork-present paths are edited only inside the command this fork never carried:

- `crates/warp_cli/src/lib.rs`: the cfg on the `PublishVerifiedCommit` variant and on its arm in `prints_to_stdout`.
- `app/src/lib.rs`: the cfg on the arm that calls `ai::agent_sdk::verified_commit::run`.

This fork's `warp_cli::Command` has `Worker`, `DumpSettingsSchema`, and `Completions`. `PublishVerifiedCommit`, `verified_commit`, `restricted_installation`, `WARP_GITHUB_CREDENTIAL_MODE`, and `git_credentials` have no occurrences in this fork.

### `026f835ec` Mention Jira in the cloud agent setup guide and loading tips (#17144) — rejected

The commit adds Jira to the subtitle of the Oz cloud agent setup guide and a cloud-mode loading tip that links to the Jira integration docs.

Both paths are fork-absent: `app/src/ai/agent_management/cloud_setup_guide_view.rs` is the cloud agent management UI and `app/src/terminal/view/ambient_agent/tips.rs` belongs to ambient agents. `CloudSetupGuideView`, `get_cloud_mode_tips`, `CloudModeTip`, and `ambient_agent` have no occurrences in this fork.

### `085748e81` Pin Codex ACP model before resume and raise instruction budget (#17145) — rejected

The change is in the old harness's Codex configuration writer, `prepare_codex_environment_config`, which edits `config.toml` under `$CODEX_HOME` or `~/.codex` before the adapter starts. It does three things: it writes the run's model into the file, because Codex reads the rollout's model before ACP config options apply on resume; it stops writing the TUI model-migration stamp for the ACP transport and keeps it for PTY; and it writes `project_doc_max_bytes = 262144` for both transports, overwriting an existing value.

All three paths are fork-absent under `app/src/ai/agent_sdk/driver/harness/`. The rule added on 2026-12-10 does not make this a candidate for `app/src/ai/acp/`: that rule is for a change that classifies the session updates of one adapter, and this one edits a configuration writer.

This fork's ACP client has no such writer and nothing for the three behaviors to act on, checked in the source:

- `CODEX_HOME`, `.codex`, `project_doc_max_bytes`, `model_reasoning_effort`, `codex_config_dir`, and `set_codex_model` have no occurrences. The client starts the `codex-acp` adapter from the registry with the user's own Codex installation and configuration.
- The model is chosen through the adapter's session config options. After `session/new`, the client sends `SetSessionConfigOptionRequest` for the defaults read from settings (`default_config_options_to_apply` in `acp/model.rs`).
- The client has no resume path. Its requests are `initialize`, `session/new`, the config-option update, and `session/prompt`; `session/load` and `LoadSessionRequest` have no occurrences. So there is no resume at which a pinned model matters.
- The writer's inputs are removed types: `HarnessModelConfig`, `ManagedSecretValue`, `ResolvedGateway`, and `ResolvedMCPServers` have no occurrences.

### `dfce78207` Extract cargo-binstall ZIPs with PowerShell on Windows without unzip (#17146) — rejected

When `unzip` is absent, `extract()` now runs `powershell.exe Expand-Archive` if `OS` is `Windows_NT`, and falls back to `tar -xf` only elsewhere. Git for Windows can resolve `tar` to GNU tar, which cannot read the ZIP. The comment above the function is rewritten to match.

The one path is fork-present. `script/install_cargo_binstall` was ported on 2026-08-08 with `f3b156487`. The new branch is Windows-only build support, which this fork does not carry: its CI and release workflows run on `macos-15`, and on macOS `OS` is unset, so the branch could not run. The ZIP is extracted by `unzip` or bsdtar as before. The comment hunk goes with the code hunk, since it describes the branch. The fork's script is unchanged and still holds the archive table of `f3b156487`.

### `efb589213` Reuse environment checkout objects for Factory skill references (#17147) — rejected

A Factory skill reference can name a Git repository that the run's environment already prepared. `SkillReferenceDiscovery::plan_sources` now matches each requested source against the workspace repositories and passes the matching checkout as `CheckoutRequest::reuse_objects_from`. The checkout helper resolves the revision with the forge and reuses the Git objects when that checkout has it.

All nine paths are fork-absent under `app/src/ai/agent_sdk/`: `driver.rs`, `environment.rs`, three `environment_checkout*` files, two `skill_references*` files, and two other test files. `SkillReferenceDiscovery`, `resolve_skill_references`, `CheckoutRequest`, `reuse_objects_from`, `environment_checkout`, and `plan_checkouts` have no occurrences in this fork. This is the Factory skill-reference stack rejected on 2026-11-05 and again on 2026-11-07 (`abb3fe33e`). Skills are the ACP agent's here; the app resolves none.

## Known Gaps

- Unchanged from 2026-12-10: pi-acp's other non-model chunks that carry no `_meta`, such as queue, retry, and compaction notices, are rendered as agent output. Upstream leaves them out of scope as well.
- Unchanged from 2026-12-10: the two Pi drops are keyed on the registry id `pi-acp`. If the registry entry were renamed, the notice and the notifications would be rendered again.
- Unchanged from 2026-12-10: an extension failure that pi-acp tags as a notification with level `error` is dropped with the rest, which is upstream's rule.
- Unchanged: a test-only build (`cargo nextest run -p warp`) reports `unused dependency embed_plist` for the `warp` manifest. It is a false positive of Cargo's `unused_dependencies` lint: the only user is the `warply` binary, which has `test = false`, so a test build never compiles it. `cargo build -p warp --all-targets` reports nothing.
- Unchanged: `clippy::collapsible_if` fires about 770 times across 274 files, because the edition-2024 port did not take `abea51cd1`'s let-chain collapse.
- Unchanged: `block v0.1.6` is reported by Cargo as rejected by a future Rust version.
- Unchanged warnings, in no file this cycle touches: 39 dead-code and unused-binding warning sites across `warp` (37), `ai` (1), and `remote_server` (1), 20 of them the unused bindings of one destructuring in `app/src/terminal/input/slash_commands/mod.rs`; eight `unsafe_op_in_unsafe_fn` in `warpui`; and the linker note about the oversized `__eh_frame` section of the `warply` binary.
- Unchanged and not a defect: `script/install_cargo_binstall` lists one Windows and two Linux cargo-binstall archives with their SHA-256 pins, as `f3b156487` took them from upstream. Nothing in this fork runs on those platforms.

## Restored-Surface Scans

The three `AGENTS.md` scans, run as content deltas between `main` and the merge branch with `git grep` under `bash` (ref and line number ignored): all three are identical to `main` (248, 7, and 16 hits). The code tree is `main`'s; the branch adds this file and one line to the README index. The skill's literal `rg` commands give 254, 7, and 16, the same as on 2026-12-10.

## Verification

All cargo commands ran on Rust 1.100.1 with `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_INCREMENTAL=0`, and `--locked`, on the tree that was merged. The code is `main`'s unchanged, so the results are the baseline.

- `cargo fmt -- --check` — passed repo-wide (4 s).
- `cargo metadata --locked` — passed (1 s). The lockfile is unchanged by this cycle.
- `cargo check -p warp --all-targets --message-format short` — passed (60 s).
- `cargo check --workspace --all-targets --message-format short` — passed (50 s). Its warning site list is the same 47 as the package check; only Cargo's tally for the `warp` lib reads 33 here against 32 elsewhere.
- `cargo nextest run -p warp --no-fail-fast --locked -E 'test(slash_command) | test(acp) | test(terminal_suggestions)'` — 162 passed (79 s with the build).
- `cargo nextest run -p warp --no-fail-fast --locked` — 3277 passed, 3 skipped (19 s on top). The counts are those of 2026-12-10.
- `cargo build -p warp --all-targets --message-format short` — passed (3 s). No `unused_dependencies` warning in this build.
- `script/lint_shellcheck` — passed under ShellCheck 0.11.0.
- `target/` was 1.2 GiB after the package check, 1.8 GiB after the workspace check, and 5.2 GiB at the end. The data volume had 19 GiB free before the suite and 14.6 GiB at the end.

No step reported an error. The integration tests were not run; they need the GUI harness, which cannot run in a headless session. This cycle does not touch them.

## Tag

`v2026.12.11` on `main` via `merge/upstream-2026-12-11` merged with `--no-ff`; `cargo clean` runs after the push.
