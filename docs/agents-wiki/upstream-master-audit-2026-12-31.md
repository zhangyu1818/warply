# Upstream Master Audit — 2026-12-31

Incremental audit for `4636c671d..upstream/master` (`d8c8319cd`, 8 commits). The previous audit is `upstream-master-audit-2026-12-30.md`.

## Summary

One commit in the range is ported, and seven are rejected. `62d6e68c6` gives two ACP prompt-turn failures a user-facing message: a turn the agent rejects for missing credentials (JSON-RPC `-32000`), and a turn the provider rejects for a reached usage limit (`-32603` carrying Anthropic's workspace-limit text or Codex's `codexErrorInfo: "usageLimitExceeded"`). Upstream made the change in the old agent SDK's ACP client, but the behavior belongs to the adapters' answers, and this fork's own ACP client did what upstream's did before the fix: it published the error's `Display` text as the failure message. The classification is ported into `app/src/ai/acp/`; the server task-state classification, the shared-session tee, and the harness plumbing that carry it upstream are rejected with the rest of the SDK.

Six commits are rejected. Three edit bundled skills this fork does not carry: the Factory MCP and `factory-files` skills under `resources/bundled/skills/` (`9329c6e40`, `f76bb218a`) and the orchestration skills the agent SDK publishes for hosted Factory runs (`41830c86e`). Two belong to the managed runtime's GitHub Enterprise Server support: qualified code-forge instances through checkout, prewarm, hooks, and the build cache (`abe47d103`), and host-scoped Git credentials for GHES standby pools (`a0ff931ee`). One is warp-server's presigned-upload request builder (`3636b24f1`). One arrived while this document was being written and changes no code here: the agent SDK driver's reasoning-level read for BYOE gateway models (`d8c8319cd`).

Of the 80 distinct paths the range touches, 4 exist in this fork (`app/src/ai/agent/mod.rs`, `app/src/ai/blocklist/hooks/mod.rs`, `app/src/ai/blocklist/agent_view/agent_message_bar.rs`, and `app/src/ai/blocklist/view_util.rs`), and none of their hunks has an anchor here: the fork's `RenderableAIError` is the single `Other` variant, `hooks/mod.rs` has no `RepoIdentityKey`, and `git apply --check` fails for all four. The other 76 were deleted at the baseline or in `f08e83810` (15) or were added upstream after it and never carried (61).

No commit in the range changes the lockfile, a manifest, or the toolchain.

The upstream tip was `41830c86e` when the cycle began and when the suite ran, and `d8c8319cd` when this document was committed. That last commit was reviewed before the merge; it touches one fork-absent path, so the suite's result stands for the tree.

## Commit-by-Commit

### `62d6e68c6` Improve ACP turn error messages for usage limits and auth (REMOTE-4062, REMOTE-4063) (#17309) — adapted

Ported as `4041f6a2a`.

Two prompt-turn failures reached upstream's users as `Response stream finished unexpectedly with internal error: ACP error -32000: Authentication required` and `… ACP error -32603: Internal error: {"codexErrorInfo":"usageLimitExceeded"}`, with the task in `ERROR`. Upstream now reads the agent's error answer to a prompt before the generic path: `classify_user_facing_turn_error` returns `RenderableAIError::HarnessAuthFailed` for code `-32000`, `RenderableAIError::ProviderUsageLimit` for code `-32603` whose message or string `data` contains Anthropic's `You have reached your specified workspace API usage limits` or whose `data.codexErrorInfo` is `usageLimitExceeded`, and `None` for everything else, which stays on the internal-error path. Both messages name the harness and tell the user what to check; the Anthropic text keeps its reset time and is cut to `MAX_RENDERED_DATA_CHARS`. `TurnHost::fail_turn` and `BlocklistAIController::fail_external_harness_turn` carry a recognized error past the internal-error prefix, the task is classified `AgentTaskState::Failed` with `PlatformErrorCode::AuthenticationRequired` or `BudgetExceeded` and `metrics_category = "acp_auth_failed"`, and the two variants render as `Message` in `failed_output_presentation` and do not offer a fork from the last known good state.

This fork's client has the same failure and the same two adapters. `run_conversation_session` takes a turn's outcome from the `session/prompt` response (`app/src/ai/acp/model.rs`), and an error response was published as `AcpEvent::Failed { message: err.to_string() }`, which `fail_history_target` stores as `RenderableAIError::Other`. The schema crate's `Display` is the message followed by the pretty-printed `data`, so a Claude turn rejected for the workspace limit showed `… You will regain access on 2027-01-01 at 00:00 UTC.: { "errorKind": "unknown" }` and an expired login showed `Authentication required`, neither with a hint. `AcpRegistryModel` loads the public registry, which lists `claude-acp` (Claude Agent 0.120.1) and `codex-acp` (Codex 2.18.0).

The adapters were read before porting: both npm tarballs were downloaded and read, not executed. In claude-agent-acp 0.120.1, a turn that ends in an authentication failure fails with `RequestError.authRequired()` (`v1/acp-agent.js`, the `failActiveWithSessionFailure("auth_required", …)` calls), and a provider error that is not a rejected rate-limit window goes through `internalErrorForClient(turnErrorData(errorKind, rateLimit), rawDetail)`, an internal error whose message is the API text when the client does not support AIR session failures, as this fork's does. In codex-acp 2.18.0, `finishPromptTurn` returns `RequestError.authRequired()` when the turn's `codexErrorInfo` is `unauthorized` or carries HTTP 401, and for a protocol-v1 client that supports no typed session failures `RequestError.internalError({ message: "Codex turn failed.", codexErrorInfo })`. So the `-32000` case reaches this fork from both adapters, and the Anthropic text reaches it under `-32603`.

One shape upstream's classifier does not read is recorded under Known Gaps: both adapters now report their own exhausted quota as `-32003` (`QuotaStatusReporter.exceededError` in claude-agent-acp for a rejected Claude Code rate-limit window; `QuotaExceededError` in codex-acp for `usageLimitExceeded` and the spend limits, which `finishPromptTurn` returns before the internal error). Upstream's classifier checks `-32603`, so a Codex usage limit on the registry's current adapter stays on the generic path here as it does upstream.

- `acp/turn_failure.rs` is new and holds upstream's `62d6e68c6` additions to `turn_failure.rs`: `classify_user_facing_turn_error`, `format_turn_auth_error`, `format_provider_usage_limit_error`, `extract_anthropic_usage_limit_detail`, `sentence_separator`, the constants `ANTHROPIC_USAGE_LIMIT_PHRASE` and `CODEX_USAGE_LIMIT_EXCEEDED`, and their doc comments, copied as they are. From `connection.rs` it takes `AUTHENTICATION_REQUIRED`, `INTERNAL_ERROR`, `MAX_RENDERED_DATA_CHARS`, `truncate_rendered_data`, and the body of `RpcError::detail`, which becomes the free function `detail` because `agent_client_protocol::Error` is a foreign type.
- The adaptations are at the type boundary. The schema crate's `Error` replaces upstream's hand-written `RpcError`, so there is no `anyhow` downcast, and `code` is the crate's `ErrorCode` read through `i32::from`. `Harness` does not exist here; the parameter is the agent's display name, the registry entry's `name`, which `run_conversation_session` already has as `launch.display_name`.
- `RenderableAIError` stays the single `Other` variant, as it was. Upstream's two variants display as their message and differ from the other error kinds only in the three places this fork does not have (`failed_output_presentation`, the per-variant `should_fork_from_last_known_good_state`, and the server task state), so the classifier returns `Option<String>` and the message is published through the existing `AcpEvent::Failed`.
- The copy changes three phrases for the fork's local run: `Harness '{harness}'` becomes `Agent '{agent}'`, `for harness '{harness}'` becomes `for agent '{agent}'`, and `configured for this harness on the runner or environment` becomes `configured for this agent`. This fork's user-facing copy never says "harness" and has no runner or environment. Everything else in the four format strings is upstream's.
- `acp/model.rs`: the `Err` arm of the prompt request calls the classifier with the display name. A recognized error is logged with upstream's line (`ACP: turn failed with a user-facing error: {err}`, the raw error kept in the log as upstream keeps `{error:#}`) and its message is published; an unrecognized one keeps `err.to_string()`. `acp/mod.rs` declares `mod turn_failure;`.
- Tests: upstream's two classification tests, `classify_user_facing_turn_error_handles_auth_and_usage_limit_variants` and `overlong_anthropic_usage_limit_payload_is_truncated_to_bound`, in `acp/tests.rs` with upstream's fixtures and expected strings under the fork's copy. `rpc_error` builds the schema crate's `Error` through `Error::new(code, message).data(…)` because the struct is `#[non_exhaustive]`, and the non-RPC case of upstream's test (`anyhow!("transport closed")`) is the crate's own transport error, `util::internal_error("transport closed")`, which is what `block_task` returns when a response never arrives. Upstream's three `acp_turn_*_is_not_reported_as_internal_error` tests of `turn_driver_tests.rs` are ported under their names into `acp/model.rs`'s test module, driven through the fork's own path: a Python adapter (`run_fake_acp_failed_turn`, on the pattern of the Pi tests' `run_fake_pi_acp`) answers `session/prompt` with the error, and the test reads the `AcpEvent::Failed` the client publishes. Upstream's `Harness::Claude` and `Harness::Codex` become the display names `claude` and `codex`, and its telemetry assertions have no counterpart. Run against the pre-port wiring (`err.to_string()`), the three fail on `Authentication required`, on `Internal error: {"codexErrorInfo": "usageLimitExceeded"}` with the object pretty-printed, and on `Internal error: API Error: 400 … 00:00 UTC.: {"errorKind": "unknown"}` the same way, which is what this fork showed before the port. All five run under the skill's focused filter as `ai::acp::*`.
- Not ported: `turn_driver.rs` and `turn_driver_tests.rs` (`TurnHost::fail_turn`; their three `acp_turn_*` tests are ported in the fork's form, under Tests); `mod.rs` of the harness ACP client (the `fail_turn` host and the `AUTHENTICATION_REQUIRED` rename in the handshake path); `connection.rs` beyond the helpers named above; `external_harness.rs` and its tests (`fail_external_harness_turn` tees the terminal event to shared-session viewers); `local_agent_task_sync_model.rs` and its tests (`AgentTaskState::Failed`, `PlatformErrorCode`, `metrics_category`); the three fork-present files, whose hunks add the variants between `CloudStartupFailed` and `ChatGPTSubscriptionError` and arms in `failed_output_presentation` and `should_fork_from_last_known_good_state`, none of which exist here.

### `d8c8319cd` Enabled reading reasoning level from anthropic response byoe models (#17329) — rejected

What it does. `split_run_options` in the agent SDK driver read a third-party harness run's reasoning level from the gateway's `reasoning_effort` only when the gateway's protocol was `OpenAiResponses`. It now reads it for every protocol except `OpenAiChatCompletions`, so that Anthropic "response BYOE" models, for which warp-server started specifying a reasoning level (warp-server#26639), carry one into the harness's model configuration.

Runtime owner. The agent SDK driver's run options for hosted harness runs, fed by the server's gateway model configuration. The same lineage was rejected on 2026-12-15 (`54f0b8580`, reasoning effort for custom gateways) and 2026-12-17 (`87b471dd7`, Claude Code reasoning through ACP). In this fork, model and reasoning choice is ACP adapter configuration (`fork-contract.md`); a session's `reasoning_effort` is an adapter config option the user sets.

Paths. 1, absent here: `app/src/ai/agent_sdk/driver.rs`, deleted at the baseline and already in this range's set through `abe47d103` and `41830c86e`. `GatewayProtocol`, `split_run_options`, `reasoning_level`, `OpenAiResponses`, and `OpenAiChatCompletions` have no occurrences in this fork's code; its `reasoning_effort` hits are the OpenAI-compatible terminal-suggestions request field and the ACP config-option id.

### `9329c6e40` Align bundled Factory MCP skills with runs-based tools (#17174) — rejected

What it does. The bundled `factory-files` and `factory-mcp` skill manifests guide agents toward runs-based discovery, status, conversation history, and handback using `run_id`, in place of the legacy Factory MCP tool identifiers. Step 2 of a rollout that ships only after warp-server deploys the runs-based tools.

Runtime owner. The bundled skill directories the Warp app ships and publishes to an agent's skill folders. This fork has no `resources/` directory: it was removed at the baseline, and the commits on it since have been rejected (`19dc50535` on 2026-08-17, `1eae40994` on 2026-08-21, the validator on 2026-09-12, and the skill's `SKILL.md` on 2026-12-21). Skills belong to the ACP agent process (`fork-contract.md`).

Paths. 2, both absent here and never in the fork's history (added upstream by `19dc50535` and `144568278`).

### `abe47d103` Support qualified code-forge instances in the managed runtime (#17135) — rejected

What it does. Managed cloud runs must tell a GitHub Enterprise Server repository from a same-named one on GitHub.com. `git_host` and `code_forge_instance_uid` are carried through eager and deferred checkout, fork substitution, prewarm, hooks, recovery snapshots, and build cache keys. `RunGitHubCredentialMode::RestrictedPerHost` is added on top of the restricted GitHub credential store (`git_credentials/restricted/per_host.rs`, new), which issues, refreshes, and removes host-specific Git and `gh` credentials under GitHub credential contract V2. `ExecutionBootstrap` and `PrewarmedSandboxConfig` gain the instance-aware fields with a fallback for older servers, and `RepositoryIdentity::identity()` returns a five-tuple.

Runtime owner. The agent SDK driver's environment checkout and credential installation for hosted runs, the warp-server API that configures them, and the GraphQL client and schema this fork removed at its baseline. An ACP agent here is a local process started from the user's `AcpAgentLaunch` configuration and uses the user's own Git credentials.

Paths. 48, 47 absent here: 32 under `app/src/ai/agent_sdk/`, 4 under `app/src/server/server_api/`, 6 under `crates/graphql/`, `app/src/ai/blocklist/orchestration_event_streamer_tests.rs`, `crates/build_cache/src/lib.rs`, `crates/cloud_object_models/src/cloud_environment.rs`, `crates/warp_cli/src/agent.rs`, and the GraphQL schema. The one fork-present path, `app/src/ai/blocklist/hooks/mod.rs`, is edited only inside `RepoIdentityKey`, which keys an agent run's repositories by `warp_cli::agent::RepositoryIdentity`; neither name occurs in this fork's code, `crates/warp_cli/src/agent.rs` was deleted here by `f08e83810` (2026-05-15), and the hunk does not apply. `RunGitHubCredentialMode`, `RestrictedPerHost`, `code_forge_instance_uid`, and `per_host` have no occurrences in this fork.

### `a0ff931ee` Support host-scoped Git credentials for GHES agent standby (#17232) — rejected

What it does. Agent-scoped prewarmed pools prepare GHES checkouts with per-host credentials before a run claims the standby: GitHub credential contract 2 and `supportsCodeForgeInstances` together with standby credential renewal; managed credentials required for each Enterprise host before preparation; credential files isolated per host; standby credentials retired before run credentials are installed; the Git author configured by agent setup preserved across handoff when all checkouts are deferred.

Runtime owner. The agent SDK's `standby.rs` and `driver/prewarmed.rs`, the prewarmed standby sandbox stack rejected since 2026-10-16, and its GraphQL mutation. It stacks on `abe47d103`.

Paths. 7, all absent here: 6 under `app/src/ai/agent_sdk/` (`git_credentials/restricted.rs`, `restricted/per_host.rs` and its tests, `driver/prewarmed.rs`, `standby.rs`, `standby_tests.rs`) and 1 under `crates/graphql/`. `standbyCredentialRenewal` and `githubCredentialContractVersion` have no occurrences in this fork.

### `3636b24f1` Fix 412 on screenshot uploads to AWS S3 multipart targets (#17325) — rejected

What it does. Screenshot uploads from third-party harnesses (`oz harness-support report-artifact screenshot`, `warp-computer-use report_screenshot`) failed with `412 Precondition Failed` on workspaces using the AWS S3 storage target: for S3 the server issues a multipart `POST` target, and `report_screenshot`'s `Content-Type: image/png` header gave the request two `Content-Type` headers. The shared presigned-upload request builder now skips a target `Content-Type` header when the target has multipart form fields.

Runtime owner. `app/src/server/server_api/presigned_upload.rs`, the client of warp-server's presigned upload targets, used by the hosted computer-use and third-party-harness artifact reports. This fork has no `app/src/server/`: the file and the computer-use recording stack it serves were deleted at the baseline, and the stack's last upstream commit was rejected on 2026-11-29. `presigned_upload` and `report_screenshot` have no occurrences in this fork's code.

Paths. 2, both absent here: `presigned_upload.rs` and `presigned_upload_tests.rs`, deleted at the baseline.

### `f76bb218a` Remove unused --factory-uid flag from factory-files validator (#17327) — rejected

What it does. The bundled `factory-files` skill's validator drops its `--factory-uid` flag and the scoped `POST /api/v1/factory/{uid}/validate` path; the companion warp-server route was closed without merging.

Runtime owner. The bundled `factory-files` skill and its test script. As for `9329c6e40`, this fork carries neither.

Paths. 2, both absent here and never in the fork's history: `resources/bundled/skills/factory-files/scripts/validate_factory_files.py` and `script/test_factory_files_skill.py`.

### `41830c86e` Omit bundled orchestration skills for Factory MCP runs (#17324) — rejected

What it does. When the hosted `warp-factory` MCP provides messaging or `wait_for_events` tools for third-party Factory runs, publishing the bundled `oz-child-agent-orchestration` and `wait-for-events` skills can surface superseded CLI instructions. The GraphQL `ExecutionBootstrap` query sends `capabilities` and decodes `ExecutionConfiguration.enabledFeatures`; `BundledHarnessSkillExclusions` derived from it is threaded through `AgentDriverOptions`, `AgentDriver`, and `HarnessSupportSkills::Bundled` so `skill_dirs_publish::publish_skills_for_harness` omits the one skill when `factory_third_party_mcp_messaging` is enabled and the other when `factory_mcp_wait_for_events` is.

Runtime owner. The agent SDK's skill publication for hosted Factory runs and the warp-server API and GraphQL schema that describe it. This fork publishes no skills: `skill_dirs_publish` is the agent SDK's skill publication, whose Factory MCP consumer (`a48ff8014`) was rejected on 2026-09-06, and skills belong to the ACP agent process here.

Paths. 21, all absent here: 16 under `app/src/ai/agent_sdk/` (`driver.rs`, the harness modules for ACP, Antigravity, Claude Code, Codex, Gemini, and Pi, and `skill_dirs_publish.rs` with its tests), 2 under `app/src/server/server_api/`, 2 under `crates/graphql/`, and the GraphQL schema. `BundledHarnessSkillExclusions`, `factory_third_party_mcp_messaging`, `factory_mcp_wait_for_events`, and `skill_dirs_publish` have no occurrences in this fork's code.

## Known Gaps

New in this cycle:

- The registry's current adapters report their own exhausted quota as JSON-RPC `-32003`, a code upstream's `62d6e68c6` classifier does not read: claude-agent-acp 0.120.1 for a rejected Claude Code rate-limit window (`isQuotaExceeded(errorKind, rateLimit)` is `errorKind === "rate_limit" && rateLimit.status === "rejected"`; any other `rate_limit` failure, such as a burst 429 or a limit message without a `rate_limit_event`, keeps the internal error), and codex-acp 2.18.0 for `usageLimitExceeded` and the three spend limits. For those the ported classification returns `None` and the turn shows the adapter's own message (`Quota exceeded` or the readable service message, then the pretty-printed pool and reset data). Reading `-32003` would be a classification upstream has not written, not a port.
- `should_fork_from_last_known_good_state` in `app/src/ai/blocklist/agent_view/agent_message_bar.rs` returns `true` for every error here, where upstream returns `false` for the two new variants and for its other credential and limit errors. The fork never had the per-variant table; the fork stays offered after an authentication or usage-limit failure.

From the 2026-12-30 release, not a code gap:

- Release run `52652458150` of `v2026.12.30` published on attempt 4: attempts 1 to 3 were zero-step capacity cancels of the release job (01:12Z to 01:58Z, `runner_id` 0, `steps` 0), attempt 4 acquired a runner at 01:59:21Z and the job ended 02:22:57Z. `Warply.dmg` (76,573,782 bytes) and `appcast.xml` (977 bytes) were published 02:22:52Z. CI run `52652458233` ended `failure` on attempt 1 with both jobs cancelled before any step (annotation `The job was not acquired by Runner of type hosted even after multiple attempts`, the capacity kind, not an owner cancel). It was re-queued on 2026-12-31 as the already-active owner; attempt 2 (queued 01:03:08Z, cancelled 01:18:09Z) was the same zero-step capacity cancel of both jobs, and the run was not re-queued again in this cycle, because the push of `v2026.12.31` starts a new run on `main` (`ci.yml` cancels an in-progress run of the same ref) and re-queueing a starved macOS pool twice in an hour has had no yield since 2026-12-26.

Unchanged from the 2026-12-30 audit and still open:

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

The three `AGENTS.md` scans, run as content deltas between `main` (`259eb0e0e`) and the port commit `4041f6a2a` (the scan paths are `app`, `crates`, `script`, and `Cargo.toml`), with `git grep` under `bash` and ref and line number ignored: scan 2 (7 hits) and scan 3 (16 hits) are identical to `main`; scan 1 is 248 on `main` and 254 on the port, and the six added lines are the word `billing` in the ported usage-limit copy and its tests: the two format strings in `acp/turn_failure.rs`, their two expected strings in `acp/tests.rs`, and the two `contains("billing and usage limits")` assertions of the wiring tests in `acp/model.rs`. `Check your provider workspace billing and usage limits.` names the user's own provider account, not Warp billing. The negative control holds: `v2026.12.05` against `main` reports `scan1: DELTA base=228 head=248`, the 20 `upgrade_result` lines of `crates/warpui_core/src/core/ref_count_tests.rs`.

The skill's literal `rg` commands on the working tree give 260, 7, and 16, against 254, 7, and 16 on 2026-12-30; compared as sorted sets of path and content, the only difference is the same six lines.

The branch's diff against `main` adds no `cfg(windows)`, `cfg(not(windows))`, or any other platform line; the port is 355 insertions and 3 deletions in four files under `app/src/ai/acp/`.

## Verification

The suite ran three times, each under a guard that stops a cargo step below 1.5 GiB of free space (it never tripped; 48.4 GiB free at the first start, 33 GiB after the last build), with `--locked` and the dev profile as committed. Unlike the 2026-12-30 run, `CARGO_INCREMENTAL` was not set to 0.

The first run started from an absent `target/` and stopped at `cargo check -p warp --all-targets` (67 s from clean, after compiling every dependency) on a compile error in the new classifier test: `Error::into_internal_error("transport closed")` takes a `StdError` and `&str` is not one. The test now builds the crate's own transport error, `util::internal_error("transport closed")`. The second run passed on the classifier port and its two tests (focused 164, full 3287). Then the three wiring tests were added and checked both ways: with the `Err` arm's wiring put back to `err.to_string()` they fail on the pre-port text named under Tests, and with it in place they pass. The third run is the one recorded below, on the final port commit `4041f6a2a` from a `target/` that already held the dependency build.

| Step | Result | Time |
| --- | --- | --- |
| `cargo fmt -- --check` | passed | 5 s |
| `cargo metadata --locked` | passed | 1 s |
| `cargo check -p warp --all-targets` | passed | 47 s (67 s from clean in the first run) |
| `cargo check --workspace --all-targets` | passed | 56 s |
| nextest, the skill's focused filter | 167 passed | 42 s |
| nextest, full `warp` suite (`--no-fail-fast`) | 3290 passed, 3 skipped | 22 s |
| `cargo build -p warp --all-targets` | passed | 47 s |
| `script/lint_shellcheck` | passed | 1 s |
| `cargo clean` | removed 30,780 files, 15.4 GiB | 3 s |

Every step passed and no step reported an error. The focused run's time includes the build of the test binary. Neither nextest run reported a `FAIL`, timeout, signal, or `LEAK`. The five tests of the port are the 5 the focused filter and the full suite gained over 2026-12-30 (162 and 3285).

- The warning site list is the same 45 as on 2026-12-30 in both checks, at the same positions: 35 in `app/`, 1 in `crates/ai`, 1 in `crates/remote_server`, and 8 `unsafe_op_in_unsafe_fn` in `warpui`. `cargo build` printed 30 of them, the units it rebuilt. The port adds none.
- `target/` was 14 GiB by `du` at the end of the suite, 7.3 GiB of it `incremental/`; the 2026-12-30 run, with `CARGO_INCREMENTAL=0`, ended at 7 GiB. `cargo clean` also ran after the first passing run (30,684 files, 14.0 GiB) and runs again after the push.

## Tag

`v2026.12.31` on `main` via `merge/upstream-2026-12-31` merged with `--no-ff`; `cargo clean` runs after the push.
