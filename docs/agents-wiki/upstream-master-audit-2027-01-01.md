# Upstream Master Audit — 2027-01-01

Incremental audit for `d8c8319cd..upstream/master` (`c1f5e4b3c`, 4 commits). The previous audit is `upstream-master-audit-2026-12-31.md`.

## Summary

All four commits are rejected and nothing is ported. `9a7a21146` teaches the desktop and CLI clients to recognize warp-server's `401` answer that carries `X-Warp-SSO-Required`, the response an enterprise workspace's SSO enforcement gets for a stale non-SSO session, and to show one banner that sends the user to SSO sign-in. `2f1c551eb` reads the equivalent model's context and output limits from warp-server's `taskSecrets` response and applies them to the third-party harnesses a hosted run starts against a custom gateway. `9d7a0640c` adds plain-English guidance to a hosted run's clone failure when no Git credentials are connected for the host. `c1f5e4b3c` lets the agent SDK's standby pool advertise and bootstrap a credential proxy, and re-bootstrap it when a run claims the standby.

Each runs on a surface this fork removed: account SSO (`app/src/auth/`, `crates/warp_server_auth`, the GraphQL and server clients), the agent SDK's driver, harness modules, and standby stack, and the warp-server GraphQL schema. None of the four classifies adapter output, changes a bootstrap script, or touches a retained local path.

Of the 46 distinct paths the range touches, 2 exist in this fork (`app/src/workspace/view.rs` and `crates/http_client/src/lib.rs`, both edited by `9a7a21146`), and neither hunk has an anchor here: the fork's `WorkspaceBanner` is the single `InvalidSettings` variant and `banner_fields` renders only the settings-error banner, so `Reauth`, `reauth_banner_dismissed`, `auth_state`, `AuthManagerEvent`, and `render_reauth_banner_element` have no occurrence in the fork's `view.rs`, and the `lib.rs` hunk is the `pub mod sso;` line for a module this fork does not carry, placed after a `pub mod iap;` line the fork does not have either (`git apply --check` fails for both). The other 44 were deleted at the baseline (15), in `4c134aa91` (1: `app/src/ai/mcp/templatable_manager/native.rs`), or were added upstream after it and never carried (28).

No commit in the range changes the lockfile, a manifest, or the toolchain.

The upstream tip was `c1f5e4b3c` when the cycle began, when the suite ran, and when this document was committed.

## Commit-by-Commit

### `9a7a21146` Handle 401 X-Warp-SSO-Required with a deduplicated SSO banner (#17239) — rejected

What it does. With SSO enforcement enabled for an enterprise workspace, warp-server's `UserAuth` middleware answers a stale non-SSO Firebase session with HTTP `401` and an `X-Warp-SSO-Required` header. The clients now recognize that answer: `http_client::sso::is_sso_required_response` (`401` plus the header) is read in the GraphQL client (new `GraphQLError::SsoRequired`), the public/REST API client, the harness-usage publication, and `ServerApi`'s request paths (`observe_sso_required`, which does nothing when auth refresh is not allowed, as for API-key clients), and the connected-worker and MCP-manager paths handle the new `AuthEvent::SsoRequired` and `AuthManagerEvent::SsoRequired`. `AuthState` keeps an `sso_required: AtomicBool` whose `set_sso_required` reports the `false -> true` edge, so concurrent `401` responses raise one banner; `AuthManager::on_user_fetched` emits `SsoRequired` before `AuthFailed` when `GetUser` fails that way. The workspace renders one `WorkspaceBanner::SsoRequired` error banner (`Your organization requires SSO.` / `Sign in with SSO to continue.`) ahead of the reauth banner, its button routed through `WorkspaceAction::Reauth`; the CLI's `authenticate_and_execute` reports `Your organization requires SSO.` with the `login` hint instead of a wrapped error, and `CliCommand::Login` runs after `ensure_iap_then` establishes staging IAP access.

Runtime owner. Warp account authentication: the `AuthManager`, `AuthState`, and `AuthManagerEvent` of `app/src/auth/` and `crates/warp_server_auth`, the Warp server clients in `crates/warp_server_client` and `crates/graphql`, and the staging IAP front of warp-server. This fork removed them at its baseline (`fork-contract.md`: account login and access tokens, SSO). A `401` from a Warp server cannot reach this fork, which makes no Warp server request.

Paths. 23, 2 present here. `app/src/workspace/view.rs` (+36/−1) and `crates/http_client/src/lib.rs` (+1) are the two named under Summary; `AuthManagerEvent`, `needs_reauth`, `X-Warp-SSO-Required`, `is_sso_required_response`, `sso_required`, `GraphQLError`, `AuthEvent`, `AuthState`, `ensure_iap_then`, `CliCommand::Login`, `warp_server_auth`, and `warp_server_client` have no occurrence in this fork's code. The other 21 are absent: 7 deleted at the baseline (`agent_sdk/mod.rs`, `auth_manager.rs`, `retry_strategies.rs`, `server_api.rs`, `server_api/ai.rs`, `graphql/src/client.rs`, and `warp_server_client/src/auth/mod.rs`), 1 deleted in `4c134aa91` (`mcp/templatable_manager/native.rs`), and 13 never carried (`driver/git_credentials/restricted.rs`, `connected_self_hosted_workers.rs`, `auth_manager_tests.rs`, `harness_usage/publication.rs`, `sso.rs`, `sso_tests.rs`, `auth_state.rs`, `auth_state_tests.rs`, and five under `warp_server_client`: `auth/session.rs`, `base_client.rs`, `graphql_helpers.rs`, `graphql_helpers_tests.rs`, and `public_api.rs`).

### `2f1c551eb` [APP-6767] Apply equivalent model configuration in gateway harnesses (#17157) — rejected

What it does. A custom gateway run gives a third-party harness the team gateway's connection details without the equivalent model's limits, so the harness can fall back to its own default context window or output limit. The `taskSecrets` GraphQL response gains an optional `modelConfiguration` (`contextWindow`, `maxOutputTokens`, `vision`; warp-server#24500), decoded into `ResolvedGateway.model_configuration: Option<GatewayModelConfiguration>` in `app/src/server/server_api/gateway.rs`, where both limits must be above zero. Each harness applies what it supports: Pi's `gateway_models` writes `contextWindow`, `maxTokens`, and `input` (`["text", "image"]` or `["text"]`) into the `models.json` entry it generates; Claude Code's `gateway_config` sets `CLAUDE_CODE_MAX_CONTEXT_TOKENS` and `CLAUDE_CODE_MAX_OUTPUT_TOKENS` in the gateway environment shared by its ACP and PTY launches; Codex keeps its native limits and instructions, with a comment saying that raising its unknown-model context cap would need a catalog entry that replaces its instructions. Reasoning stays deferred to #17149.

Runtime owner. warp-server's `taskSecrets` response and the agent SDK's harness modules for hosted runs, the lineage rejected on 2026-12-15 (`54f0b8580`, reasoning effort for custom gateways), 2026-12-17 (`87b471dd7`, Claude Code reasoning through ACP), and 2026-12-31 (`d8c8319cd`, the reasoning level of BYOE gateway models). In this fork a harness's limits are the ACP adapter's own configuration (`fork-contract.md`); this fork's client writes no `models.json` and sets no `CLAUDE_CODE_*` variable (`models.json`, `contextWindow`, `gateway_models`, and both variable names have no occurrence in its code).

Paths. 11, all absent here: `harness/claude_code.rs`, `harness/codex.rs`, `graphql/src/api/queries/task_secrets.rs`, and the GraphQL schema deleted at the baseline; the other 7 never carried (`driver/gateway_tests.rs`, `harness/pi.rs`, `harness/pi_tests.rs`, `harness/antigravity_tests.rs`, `server_api/gateway.rs`, `server_api/ai_tests.rs`, and `server_api/managed_secrets_tests.rs`). `ResolvedGateway`, `GatewayModelConfiguration`, `model_configuration`, `TaskSecrets`, and `TaskGatewayConfiguration` have no occurrence in this fork's code.

### `9d7a0640c` Clarify private repo clone error when Git credentials are missing (REMOTE-4019) (#17248) — rejected

What it does. When a hosted run's checkout failed to clone a private repository and no Git credential was connected for the host, `PrepareEnvironmentError::CloneRepo` showed the credential helper's raw diagnostics beside `Repository not found`. Its message now appends `missing_credentials_guidance_suffix`: when the output matches `is_clone_auth_or_not_found_error` (ten phrases such as `repository not found`, `could not read username`, `terminal prompts disabled`, `http basic: access denied`, `returned error: 401`, plus `fatal: repository … not found`) and `CloneFailureIdentityDiagnostics` lists a credential whose `username` is `None`, the message ends with `No Git credentials are configured for {host} on this environment or run. Connect your {forge} integration and grant repository access, or verify the repository URL.`, where `forge_integration_label` maps `github.com`, `gitlab.com`, and `dev.azure.com` to `GitHub`, `GitLab`, and `Azure DevOps` and several hosts are joined into one sentence. `classify_driver_error` still classifies the error `AgentTaskState::Failed` with `PlatformErrorCode::EnvironmentSetupFailed`.

Runtime owner. The agent SDK driver's environment checkout (`driver/environment.rs`) for hosted runs, whose Git credentials are the forge integrations connected to the Warp account and installed by the driver's restricted credential store, the stack rejected on 2026-12-31 (`abe47d103`, `a0ff931ee`). An ACP agent here is a local process that uses the user's own Git configuration; nothing in this fork clones a repository into a managed environment, and the error text lives in a file this fork does not have.

Paths. 3, all absent here, all three deleted at the baseline (`driver/environment.rs`, `driver/environment_tests.rs`, `driver/error_classification_tests.rs`). `PrepareEnvironmentError`, `CloneFailureIdentityDiagnostics`, `classify_driver_error`, `TaskGitCredentialsError`, `AgentDriverError`, and `EnvironmentSetupFailed` have no occurrence in this fork's code.

### `c1f5e4b3c` Support credential proxy warmup and post-claim handoff in run-cloud-standby (WAR-7654) (#17328) — rejected

What it does. `run-cloud-standby`, the agent SDK's prewarmed standby sandbox, now advertises credential-proxy support: the `PrewarmedSandboxConfig` mutation sends `supportsCredentialProxy` behind a `credential_proxy` GraphQL feature and falls back for an older server whose schema error names the new fields (`is_unknown_credential_proxy_schema_error`); the configuration and `PrewarmedSandboxControlEvent::Assignment` carry `credentialProxyRequired`. The new `driver/standby_credential_proxy.rs` reports support when a self-hosted `WARP_CREDENTIAL_PROXY_URL` is valid or `WARP_CREDENTIAL_PROXY_ENABLED=1` and `/agent/warp-proxy-forwarder` is executable, then `bootstrap_credential_proxy` starts the forwarder, fetches `/internal/credential-proxy/client-token`, pins the combined CA bundle, and returns the proxy environment (`HTTP_PROXY`, `HTTPS_PROXY`, `NO_PROXY` and their lowercase forms, `SSL_CERT_FILE`, `CURL_CA_BUNDLE`, `REQUESTS_CA_BUNDLE`, `GIT_SSL_CAINFO`, `AWS_CA_BUNDLE`, and `NODE_EXTRA_CA_CERTS`) with a handle whose `Drop` kills the child. During warmup `prepare_and_wait` bootstraps the proxy with `WARP_API_KEY` when the configuration requires it; on assignment `graduate_sandbox` tears that handle down, clears the proxy variables, and bootstraps again with the assignment's `api_key`, failing closed on an error.

Runtime owner. The agent SDK's `standby.rs` and driver for hosted standby pools and the warp-server GraphQL client and schema, the stack rejected on 2026-10-18 (`3f02b7028`), 2026-12-30 (`c3d18e88c`), and 2026-12-31 (`a0ff931ee`). It stacks on `a0ff931ee`.

Paths. 10, all absent here: `driver.rs` and the GraphQL schema deleted at the baseline (the schema is the one path this commit shares with `2f1c551eb`); the other 8 never carried (`driver/standby_credential_proxy.rs` and its tests, `driver/git_credentials/restricted_lifecycle_tests.rs`, `standby.rs`, `standby_test_support.rs`, `server_api/prewarmed_sandbox.rs`, and `graphql/src/api/mutations/prewarmed_sandbox_config.rs` with its tests). `PrewarmedSandbox`, `standby_credential_proxy`, `credential_proxy`, `WARP_CREDENTIAL_PROXY`, `warp-proxy-forwarder`, `graduate_sandbox`, and `CredentialStoreGuard` have no occurrence in this fork's code; its three `WARP_API_KEY` hits are the hooks runner's scrub list and the secret-redaction pattern.

## Known Gaps

New in this cycle: none. The range changes no code here.

From the 2026-12-31 release, not a code gap:

- Release run `52879853312` of `v2026.12.31` published on attempt 13. Attempts 1 to 12 (01:36Z to 04:43Z) each ended after about 15 minutes with the release job cancelled before any step (`runner_id` 0, annotation `The job was not acquired by Runner of type hosted even after multiple attempts`, the capacity kind, not an owner cancel). Attempt 13 acquired a runner at 04:49:23Z and the job ended 05:19:20Z ("Build signed DMG" 28m 51s). `Warply.dmg` (76,612,390 bytes) and `appcast.xml` (977 bytes) were published 05:19:16Z, and the appcast points at `v2026.12.31/Warply.dmg`.
- CI run `52879852765` of the same commit passed on attempt 3. Attempts 1 and 2 (01:36Z and 05:19Z) were the same zero-step capacity cancels of both jobs. Attempt 3 ran both: "macOS arm64 bundle check" ("Check Warply bundle" 6m 12s) and "macOS checks" (Format, Check app, Check workspace, "Focused tests" 5m 31s, where the five ACP tests of the 2026-12-31 port ran in CI for the first time). CI run `52652458233` of `v2026.12.30` stays `failure` at attempt 2 for the same reason and is covered by this run.

Unchanged from the 2026-12-31 audit and still open:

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

The three `AGENTS.md` scans, run as content deltas between `main` (`461dd2d3c`) and this branch (the scan paths are `app`, `crates`, `script`, and `Cargo.toml`), with `git grep` under `bash` and ref and line number ignored: the code tree of the two commits is the same, and all three scans are identical at 254, 7, and 16 hits. The negative control holds: `v2026.12.05` against `main` reports `scan1: DELTA base=228 head=254`, the 20 `upgrade_result` lines of `crates/warpui_core/src/core/ref_count_tests.rs` and the six `billing` lines of the 2026-12-31 port.

The skill's literal `rg` commands on the working tree give 260, 7, and 16, the same as on 2026-12-31; compared as sorted sets of path and content, all three are identical (the raw order differs from run to run on this machine).

The branch's diff against `main` adds no code and no platform line.

## Verification

The code tree is `main`'s. The suite ran once from an absent `target/`, under a guard that stops a cargo step below 1.5 GiB of free space (it never tripped; 45 GiB free at the start, 33 GiB after the build), with `--locked` and the dev profile as committed.

| Step | Result | Time |
| --- | --- | --- |
| `cargo fmt -- --check` | passed | 5 s |
| `cargo metadata --locked` | passed | 1 s |
| `cargo check -p warp --all-targets` | passed | 69 s |
| `cargo check --workspace --all-targets` | passed | 57 s |
| nextest, the skill's focused filter | 167 passed | 95 s |
| nextest, full `warp` suite (`--no-fail-fast`) | 3290 passed, 3 skipped | 22 s |
| `cargo build -p warp --all-targets` | passed | 49 s |
| `script/lint_shellcheck` | passed | 1 s |
| `cargo clean` | removed 30,684 files, 14.0 GiB | 3 s |

Every step passed and no step reported an error. The focused run's time includes the build of the test binary. Neither nextest run reported a `FAIL`, timeout, signal, or `LEAK`. The test counts are those of 2026-12-31 (167 and 3290). The shellcheck log is empty with rc 0, which is a pass.

- The warning site list is the same 45 as on 2026-12-31 in both checks, at the same positions: 35 in `app/`, 1 in `crates/ai`, 1 in `crates/remote_server`, and 8 `unsafe_op_in_unsafe_fn` in `warpui`. `cargo build` printed 30 of them.
- `target/` was 13 GiB by `du` at the end of the suite; `cargo clean` ran once before the docs commit so its result could be recorded here and runs again after the push.

## Tag

`v2027.01.01` on `main` via `merge/upstream-2027-01-01` merged with `--no-ff`; `cargo clean` runs after the push.
