# Upstream Master Audit — 2026-12-10

Incremental audit for `b30a48692..upstream/master` (`81190ebc0`, 10 commits). The previous audit is `upstream-master-audit-2026-12-09.md`.

## Summary

One commit in the range is ported, and one earlier commit is backfilled for the same reason. `112103428` stops Pi extension notifications from being shown as agent output. Upstream made the change in the old agent SDK's ACP client, but the behavior belongs to one adapter: pi-acp streams each extension notice as an agent message chunk, and this fork's own ACP client did what upstream's did before the fix, because `pi-acp` is selectable from the public ACP registry. The same reading showed that this fork also renders pi-acp's startup notice as agent output. Upstream drops that notice since `9e57f4f6a`, a commit rejected on 2026-10-15 with the Pi and Factory harness stack, so that one behavior is backfilled here.

Eight commits are rejected. Six belong to the old agent SDK and its server and GraphQL companions: Git mirror seeding for cloud checkouts and its release-bundle flag, assignment-command negotiation and execution, the prewarmed assignment fetches, and the shared ACP inbox drain. Two are the Linux-only `oz-dev publish-verified-commit` command and its follow-up.

One commit is not applicable: upstream's README edit, which removes a Warp Factories marketing sentence this fork's README never had.

No commit in the range changes the lockfile, a manifest, or the toolchain.

## Commit-by-Commit

### `112103428` Drop Pi extension notifications instead of rendering them as agent output (#17129) — adapted, ported as `28544b23a`

Pi runs showed lines such as `MCP: 1 servers connected (74 tools)` as if the model had written them. They come from pi-mcp-adapter's `ctx.ui.notify` calls. pi-acp has no other channel for them, so it streams each one as an `agent_message_chunk` tagged with `_meta: { piAcp: { notify: { level } } }`. For the Pi harness, upstream's ACP turn driver now drops those chunks and logs a debug line. Other harnesses and untagged chunks are unchanged.

All five paths are fork-absent, under `app/src/ai/agent_sdk/driver/harness/`. That is the agent SDK's ACP client for cloud runs, which earlier audits took as the reason to reject the harness commits as a family. This commit is different in one respect: it does not drive a run, it classifies session updates of one adapter, and this fork's client talks to the same adapter. `AcpRegistryModel` loads the public registry, which lists `pi-acp` (id `pi-acp`, `npx pi-acp@0.0.36` when checked), and `map_session_update` mapped the text of every agent chunk to `AssistantTextDelta`.

The adapter was read before porting. The pi-acp 0.0.36 tarball was downloaded and read, not executed: an extension UI request with method `notify` is emitted as an agent message chunk with `_meta.piAcp.notify`, and so is an extension's command, skill, or load failure, with level `error`.

- `acp/pi.rs` gets upstream's `is_notification` with its doc comment. The parameter is the schema crate's typed `Option<&Meta>` instead of upstream's `Value`, as `startup_message` in the backfill below, so the pointer `/piAcp/notify` is two keyed `get`s.
- `publish_session_update` in `acp/model.rs` drops a tagged chunk when the adapter is pi-acp, after the startup-notice check, and logs upstream's line: `Dropping a Pi extension notification streamed as agent output`.
- Upstream's gate `self.harness == Harness::Pi` is `is_pi`, which `run_conversation_session` sets from `launch.agent_id == pi::AGENT_ID`. The id is the registry entry's; upstream starts the same adapter under the command name `pi-acp`.
- Upstream's `protocol.rs` hunk that parses `_meta` has no counterpart. The schema crate's `ContentChunk::meta` already carries it.
- Not ported: `mapping.rs` gains only `..` in upstream's hand-written match, and `harness/pi.rs` holds the helper that is copied into `acp/pi.rs`.
- Tests: upstream's `pi_extension_notifications_are_not_shown_as_agent_output`, run against a fake adapter that speaks the same JSON. Without the gate it fails with `["MCP: 1 servers connected (74 tools)", "model output"]`, the output upstream reports for its master. A second test sends the same chunk under another agent id and expects it unchanged, which pins the `is_pi` gate. A third sends the startup notice and an extension notification together.

### `9e57f4f6a` Add Pi as a Factory-only ACP harness (#16427) — one behavior backfilled, ported as `6e3c9b429`

On 2026-10-15 this commit was rejected as part of the Pi and Factory harness stack. That stands for the harness, its managed configuration, and its credentials. One behavior belongs to this fork's ACP client and is ported now.

pi-acp returns its startup notice in `_meta.piAcp.startupInfo` of the `session/new` response and also streams the same text as the session's first agent message chunk, before any prompt. The 0.0.36 source confirms it: the chunk is scheduled with a zero timeout right after the response is written. Upstream's doc comment says that with `quietStartup` the text is only the "new Pi version available" notice. This fork writes no Pi configuration, so the text is the full startup banner. Before the port, every new Pi session in this fork showed that banner as the agent's first message.

Upstream's source is `pi::startup_message`, the `Harness::Pi => pi::startup_message(&session.meta)` arm where the session is created, and the driver's check, which drops a chunk whose trimmed text equals it and then clears the value. `4c509880f` later moved the value into a field of the turn driver; that is a refactor inside the removed driver and is not ported. Upstream has no test for the drop.

- `acp/pi.rs` gets `startup_message` with its doc comment and lookup chain, typed like `is_notification`.
- `acp/model.rs`: the notification callback's body moves to `publish_session_update`, which holds the drop. `StartupNotice` keeps the suppressed text under upstream's doc comment.
- `acp/mapping.rs` gains `chunk_text`, used by the comparison in place of the `as_text` of upstream's hand-written `ContentBlock`. It returns the text of a text chunk and an empty string for the other kinds, where `as_text` renders placeholders such as `[image image/png]`. The suppressed text is never empty, so a chunk of another kind is dropped in neither. `acp/mod.rs` declares `mod pi;`.
- A chunk can arrive before `session/new` has returned. `agent-client-protocol` 0.11.1 delivers the response to the code awaiting `block_task()` but goes on dispatching the messages behind it first, so a startup chunk written right after the response was handled before the notice was known. Such a chunk is now parked in `StartupNotice::unread_chunks`, and `run_conversation_session` publishes the parked chunks in order once it has read the response. No other update kind is parked, and after the response is read nothing waits.
- A first attempt used `on_receiving_result`, whose documentation says the dispatch loop waits for its callback. It failed the regression test. In 0.11.1 the `ack_tx` of a response payload is `None` at all three places that build one, so the callback is only a spawned task. Waiting inside the notification callback was not used, because the callback runs in the dispatch loop and would block the response it waits for if an adapter sent a chunk before answering `session/new`.
- Tests: the fake adapter writes the `session/new` response and the startup chunk in one write. `pi_startup_notice_is_not_shown_as_agent_output` fails on the unported code with `["new Pi version available: …", "model output"]` and passes after. A second test sends the same two lines under another agent id and expects both texts.

### `94da5d760` Seed Git mirrors from blobless cloud checkouts (#17112) — rejected

Both paths are fork-absent (`app/src/ai/agent_sdk/driver/environment_checkout.rs` and its tests). The runtime owner is the cloud agent worker's environment checkout on Linux Namespace sandboxes, which now seeds `git-mirrors/v2` from the blobless clone instead of downloading a second full clone. `git-mirrors`, `environment_checkout`, `GitMirrorCache`, and `promisor` have no occurrences in this fork.

### `f50ece6a5` Add assignmentCommands bootstrap capability and workspace handoff (#17100) — rejected

All 13 paths are fork-absent: 5 under `app/src/ai/agent_sdk/`, 3 in `app/src/server/server_api/`, 4 in `crates/graphql/`, and the GraphQL schema. Cold-start and prewarmed clients advertise `supportsAssignmentCommands` to warp-server through the `ExecutionConfig` and `PrewarmedSandboxConfig` documents. `assignmentCommands`, `PrewarmedSandboxConfig`, `ExecutionConfig`, and `prewarmed_sandbox` have no occurrences in this fork.

### `7c3f1f9e7` Run assignment commands after sandbox assignment (#17101) — rejected

All 12 paths are under `app/src/ai/agent_sdk/`, one of them added. The change runs the assignment's commands after workspace preparation or prewarmed assignment and imports their `$WARP_VARS_FILE` entries into the managed shell, Oz MCP environments, and managed secrets. `assignment_commands`, `setup_vars`, `setup_observability`, `WARP_VARS_FILE`, and `resolved_env_vars` have no occurrences in this fork.

### `34b0d1904` Prototype one-token GitHub-verified commit publication (#17120) — rejected

Four paths are fork-absent under `app/src/ai/agent_sdk/`, two of them added (`verified_commit.rs` and its tests). Two paths are fork-present, and neither hunk has a consumer here. `crates/warp_cli/src/lib.rs` adds a hidden `PublishVerifiedCommit` command and its arm in `prints_to_stdout`, both behind `#[cfg(target_os = "linux")]`. `app/src/lib.rs` adds the arm that calls `ai::agent_sdk::verified_commit::run`, also Linux-only. The command publishes staged content with the GitHub App installation token of a hosted run, read from Warp's managed credential store under `WARP_GITHUB_CREDENTIAL_MODE=restricted_installation`. It is Linux-only upstream, and its callee is removed here.

### `980734016` Enable Git mirror caching in release bundles (#17126) — rejected

The commit adds `FeatureFlag::GitMirrorCache` to `RELEASE_FLAGS`. This fork's `FeatureFlag` has no `GitMirrorCache` variant, and its `RELEASE_FLAGS` is `[ImeMarkedText, DragTabsToWindows]`. The flag enables the cloud checkout that `94da5d760` reworks.

### `6adb5ac10` Accept trailing newlines in verified commit messages (#17127) — rejected

Both paths are fork-absent. The change edits `verified_commit.rs`, which `34b0d1904` adds.

### `5da4e1eac` Update README to remove free usage offer (#17131) — not applicable

The commit removes "Eligible teams can receive up to $10,000 in free factory usage" from upstream's README. This fork's README is the Warply readme and has no Warp Factories text.

### `dfd8fdaea` Parallelize prewarmed assignment fetches (#17130) — rejected

Both paths are fork-absent (`app/src/ai/agent_sdk/driver/prewarmed.rs` and its tests). After the prewarmed sandbox installs the run key, the change overlaps the Git credential bootstrap, team metadata refresh, startup secrets, and attachment lookup, all of which are warp-server or managed-credential requests. `prewarmed`, `install_run_key`, and `git_credentials` have no occurrences in this fork.

### `81190ebc0` Deliver pending agent messages and lifecycle events through shared ACP inbox drain (#17023) — rejected

All five paths are fork-absent: three under `app/src/ai/agent_sdk/driver/harness/acp/` and two in `app/src/server/server_api/`. The change adds `GET /api/v1/harness-support/pending-inputs`, formats messages and lifecycle events for the agent SDK's harness, and acknowledges them through warp-server. It builds on the `sessionLifecycleEvents` negotiation that `ab844123a` introduced and the 2026-12-08 audit rejected. `PendingAgentInput`, `list_pending_agent_inputs_for_task`, and `uses_session_lifecycle_events` have no occurrences in this fork.

## Known Gaps

- New: pi-acp's other non-model chunks that carry no `_meta`, such as queue, retry, and compaction notices, are still rendered as agent output. Upstream leaves them out of scope as well.
- New: both drops are keyed on the registry id `pi-acp`. If the registry entry were renamed, the notice and the notifications would be rendered again, as before these ports.
- New: an extension failure that pi-acp tags as a notification with level `error` is dropped with the rest. That is upstream's rule, which keys on the tag and not on the level.
- Unchanged: a test-only build (`cargo nextest run -p warp`) reports `unused dependency embed_plist` for the `warp` manifest. It is a false positive of Cargo's `unused_dependencies` lint: the only user is the `warply` binary, which has `test = false`, so a test build never compiles it. `cargo build -p warp --all-targets` reports nothing.
- Unchanged: `clippy::collapsible_if` fires about 770 times across 274 files, because the edition-2024 port did not take `abea51cd1`'s let-chain collapse.
- Unchanged: `block v0.1.6` is reported by Cargo as rejected by a future Rust version.
- Unchanged warnings, none in a file this cycle touches: 39 dead-code and unused-binding warning sites across `warp`, `ai`, and `remote_server` (20 of them the unused bindings of one destructuring in `app/src/terminal/input/slash_commands/mod.rs`), eight `unsafe_op_in_unsafe_fn` in `warpui`, and the linker note about the oversized `__eh_frame` section of the `warply` binary.

## Restored-Surface Scans

The three `AGENTS.md` scans, run as content deltas between `main` and the merge branch with `git grep` under `bash` (line numbers ignored): all three are identical to `main` (248, 7, and 16 hits), and none of the hits is in a file this cycle touches. The skill's literal `rg` commands give 254, 7, and 16, the same as on 2026-12-09.

## Verification

All cargo commands ran on Rust 1.100.1 with `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_INCREMENTAL=0`, and `--locked`.

Each port was verified on its own before the next one started, on a clean `target/`:

- `6e3c9b429`: `cargo check -p warp --all-targets` passed (39 s), the 34 `ai::acp` tests passed, and `cargo build -p warp --all-targets` passed (3 s on top of the test build). `cargo clean` then removed 14385 files, 4.5 GiB.
- `28544b23a`: `cargo check -p warp --all-targets` passed (38 s), the 37 `ai::acp` tests passed, and `cargo build -p warp --all-targets` passed (3 s). The five new tests and the two existing adapter-runtime tests were then run 30 more times from the test binary with no failure. `cargo clean` removed 14589 files, 4.6 GiB.

On the tree that was merged:

- `cargo fmt -- --check` — passed repo-wide (5 s).
- `cargo metadata --locked` — passed. The lockfile is unchanged by this cycle.
- `cargo check -p warp --all-targets --message-format short` — passed (65 s).
- `cargo check --workspace --all-targets --message-format short` — passed (47 s).
- `cargo nextest run -p warp --no-fail-fast -E 'test(slash_command) | test(acp) | test(terminal_suggestions)'` — 162 passed (78 s with the build).
- `cargo nextest run -p warp --no-fail-fast` — 3277 passed, 3 skipped. The count is the 3272 of `main` plus the five new tests.
- `cargo build -p warp --all-targets --message-format short` — passed (4 s). No `unused_dependencies` warning in this build.
- `target/` was 2 GiB after the checks and 6 GiB at the end. The data volume had 23 GiB free before the suite and 17 GiB at the end.

The integration tests were not run; they need the GUI harness, which cannot run in a headless session. This cycle does not touch them.

## Tag

`v2026.12.10` on `main` via `merge/upstream-2026-12-10` merged with `--no-ff`; `cargo clean` runs after the push.
