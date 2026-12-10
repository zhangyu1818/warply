# Upstream Merge Guide

Use this guide when pulling commits from original Warp into this fork.

## First Question

For every upstream commit, ask:

```text
Which parts improve local terminal/ACP/provider-backed behavior, and which parts restore a removed Warp cloud product feature?
```

That answer decides the merge path at the smallest meaningful unit. A feature need not have existed at baseline to qualify — purely local features that upstream adds later are in scope. A settings page, module, or umbrella section is not an atomic product feature.

## ACP Agent Ownership

The ACP client is the only agent execution, session, and provider boundary in this fork. AgentView and terminal code may retain local UI, context, navigation, permissions, and protocol rendering, but they must not become a second Warp Agent backend.

Treat each upstream Warp Agent feature as a migration candidate. Inspect its source, call graph, persistence, and service dependencies, then classify it as:

- ACP protocol/client behavior or a host capability: accept or adapt while preserving ACP semantics.
- Local AgentView/terminal behavior or provider-neutral context/UI: accept or adapt and route it through ACP.
- Old Warp Agent service, SDK, cloud-agent, account, billing, orchestration, or backend-only behavior: reject.

An upstream setting is not missing merely because the field or page row survives. Classify its live runtime ownership and retain it only when it controls an ACP or local path. Settings whose ownership cannot be mapped to either path are legacy Warp Agent residue, not ACP settings.

## Decision Process

1. Inspect upstream changed paths.
2. Classify each path as accept, adapt, or reject.
3. Apply the exact upstream commit, patch, files, or hunks for every accepted and adapted path.
4. Resolve conflicts on that applied upstream source according to the classification.
5. Compare the result with upstream and record intentionally omitted paths and meaningful hunks.
6. Run focused tests for touched areas.
7. Run workspace checks before considering the merge complete.

Prefer small upstream batches. Large upstream merges are likely to reintroduce deleted cloud modules.

## Source-First Application

Upstream source and commit history are the implementation authority. For a fully retained commit, prefer `git cherry-pick --no-commit <commit>` so the exact patch is present before adaptation. For a mixed commit, apply the retained upstream paths with an exact three-way patch or copy the exact upstream files and hunks. Resolve conflicts by preserving the upstream core and removing only fork-incompatible service, tracking, platform, or provider plumbing.

Do not write an equivalent implementation from a description, screenshot, observed behavior, or memory. A selective or manual port means selecting upstream source and adapting it after application; it does not mean implementing the behavior from scratch.

## Accept

Accept or cherry-pick directly when the change is limited to local generic behavior (retained **or new**):

- Terminal rendering, blocks, PTY, shell integration, session restoration.
- Input editor, completions, command parsing, natural language detection.
- GPUI/Warp UI framework and platform windowing fixes.
- macOS host platform, packaging, signing, local secure storage, user preferences, launch-at-login, and AppKit/windowing fixes.
- Local settings infrastructure.
- Dependency security updates that do not re-add removed cloud/API/reporting crates.
- Remote terminal fixes that do not require Warp account tokens.
- Warpify fixes for subshell and SSH sessions, including tmux wrapper behavior.
- ACP protocol rendering, including generic tool-call display.
- New local or provider-backed behavior added by upstream after the baseline date. Accept or adapt after inspecting runtime ownership, data flow, and service dependencies. Strip rollout/service plumbing only after applying the authoritative upstream implementation.

## Adapt

Apply the exact upstream retained code first, then adapt it when upstream touches retained but forked areas:

| Area | Adaptation rule |
| --- | --- |
| `app/src/ai/blocklist/` | Keep AgentView shell/UI improvements, but route backend behavior through ACP. |
| `app/src/ai/agent/` and conversation history | Preserve local ACP transcript/history semantics. Do not restore server transcript APIs. |
| `app/src/ai/acp/` | Preserve ACP protocol-native state and event mapping. |
| `app/src/ai/predict/` | Keep Next Command and Prompt Suggestions context/UI improvements, but use the OpenAI-compatible suggestions provider. |
| `app/src/ai/terminal_suggestions/` | Keep OpenAI-compatible endpoint/model/API key flow for Next Command and Prompt Suggestions. |
| `app/src/settings/ai.rs` and `app/src/settings_view/ai_page.rs` | Keep ACP, terminal suggestions, and retained local third-party CLI-agent settings; strip old Warp Agent, account, cloud, billing, telemetry, MCP, and skills sections. |
| `app/src/terminal/input*` | Keep NLD and `/agent` behavior entering ACP AgentView. |
| AgentView conversation list/navigation | Keep as retained local ACP UI. Do not restore rollout flags that make the local conversation list optional. |
| Local context references | Keep `<plan:...>`, `<block:...>`, `<change:...>`, file, and diff context wiring when it becomes ACP prompt context. Do not reinterpret this as app-managed skills or MCP. |
| `app/src/cloud_object/` and `crates/local_object_model/` | Inspect whether the data supports local workflows/prompts/facts/history before accepting. |
| `crates/persistence/` | Accept migrations/schema only for retained local data. |
| `crates/remote_server/` | Keep local/SSH terminal behavior; reject account-auth token requirements. |
| SSH/subshell Warpify | Preserve command blocks, completions, input editor behavior, syntax highlighting, file tree/code diff integration, and other full Warp terminal features inside nested or remote sessions. Do not remove Warpify as cloud cleanup. Do not restore Warp-hosted portable tmux download/install paths; remote package-manager install scripts are the retained Linux path. |
| Web/network-backed PTY (`remote_tty`, `ssh-proxy-server`, websocket PTY client) | Reject. This fork keeps SSH remote server and Warpify, not the old Warp-on-Web remote PTY path. |

### Settings pages are not atomic

For every upstream settings page, inspect each widget, action, setting, persistence path, and runtime call site before deciding. The page name, file name, location under an AI/Code umbrella, or the presence of one removed sibling section is not enough to reject the page.

- Keep local and retained-provider settings when their state and execution remain in the macOS client, ACP, OpenAI-compatible suggestions, SSH/remote terminal, or an external local CLI/plugin.
- Selectively port mixed pages from the exact upstream widgets and hunks. Preserve local UI and behavior, then remove only Warp account, cloud API, billing, sync, hosted-agent, telemetry, app-managed MCP/skills, or unsupported-platform plumbing.
- The upstream Third party CLI agents page is a retained local candidate: toolbar visibility, Rich Input lifecycle/submission, command-pattern mapping, and CLI toolbar layout are all local CLI-agent behavior. Do not restore Warp-hosted Agent, cloud handoff, plugin marketplace, or telemetry rows that may appear elsewhere in the AI settings implementation.
- The upstream Code settings page is mixed: local editor, code review, project explorer, external editor, and LSP controls remain candidates, while cloud/remote codebase indexing and account/workspace controls must be rejected or split away.
- Reject a widget only when its core behavior requires a removed Warp service or unsupported local platform and cannot run through a retained local or provider boundary. Do not reject it merely because the page is large, shared with cloud widgets, missing from the fork, or absent at the baseline.

## Reject

Reject or strip these upstream changes unless they can be reduced to a retained local utility:

- `app/src/auth/` or any access-token acquisition path.
- Billing, credits, usage, referrals, upgrade, invite, Teams, workspace discovery.
- Unused cloud/billing/team/referral icons and assets. Do not remove retained generic upload/publish icons merely because their filename contains `cloud`.
- Cloud Warp Drive sharing/sync/import/export UI.
- `app/src/ai/agent_sdk/`, `agent_management`, `ambient_agents`, scheduled/cloud agents.
- Legacy Warp Agent settings whose runtime ownership cannot be mapped to a live ACP or local path.
- Old server-backed AI APIs, Warp-hosted suggestion APIs, cloud orchestration, handoff, remote-control cloud controls.
- Ambient/cloud agent icons or menu entries. Keep the retained `agentmode.svg` entrypoint only when it routes to ACP AgentView.
- `crates/graphql/`, `crates/warp_graphql_schema/`, cloud GraphQL generated queries/mutations.
- Managed secrets, cloud environments, hosted isolation.
- Voice input/transcription.
- Onboarding/marketing UI and assets, including `app/assets/async/png/onboarding/`.
- Internal plugin/template installers or debug bindings that write Warp-owned GitHub plugin entries into user tool configs.
- App-bundled skills, channel-gated skills, bundled MCP skill directories, local skill scanners/managers, `/skills`, `/open-skill`, `ReadSkill`, `InvokeSkill`, tab-config skill CTAs, or CLI skill spec parsing. ACP agents own their own skills and MCP configuration; OpenAI-compatible terminal suggestions do not use skill bundles.
- Inert skill resource directories are still rejected. Do not keep `resources/bundled/skills/`, `resources/bundled/mcp_skills/`, or `resources/channel-gated-skills/` just because runtime code no longer references them.
- Agent shared-session viewer action sync, cloud session sharing, remote action execution mirroring, view-only action-result replay, shared-session resize sync, or input peer-edit sync. Keep local transcript viewing and ACP read-only diff rendering only when they do not restore cloud session services.
- Shared-block cloud sharing actions, title-generation settings, keymap flags, dialogs, or user-facing copy. Retained local terminal blocks may keep local layout helpers, but not Warp cloud sharing surfaces.
- WASM-only cloud conversation web-viewer contexts and shortcut gates. Keep local conversation transcript viewing only when it stays local and ACP-compatible.
- Telemetry, crash reporting, Sentry release/upload, event stores.
- Linux/Windows native host platform implementations, WSL/MSYS2 local host executors, Linux packaging, Windows packaging, and Linux/Windows-only build dependencies.
- Web/WASM app, CLI, search/menu, code review, terminal, plugin-host, and remote-server compile branches or no-op stubs. This fork keeps a native macOS host path; remote OS detection may remain only when required by retained SSH/remote-server behavior.
- Shell bootstrap hooks that only support Warp app/package updates on non-macOS hosts, such as `FinishUpdate` and Linux apt-source repair helpers.
- Upstream spec and planning documents, including `specs/**`, standalone `PRODUCT.md` or `TECH.md` files, and `docs/superpowers/plans/**`. Do not merge them as future fork work; keep fork-specific decisions and retained-behavior notes in `docs/agents-wiki/` instead.

## Conflict Examples

### Upstream edits `app/src/ai/blocklist/agent_view`

Port layout, keyboard, scrolling, accessibility, or rendering fixes. Do not restore cloud agent controls, usage banners, remote-control cloud controls, or old model/profile selectors.

### Upstream edits old Warp Agent SDK files

Ignore the commit unless it contains a protocol/UI idea that should be reimplemented in `app/src/ai/acp/` or ACP rendering. Do not restore `app/src/ai/agent_sdk/`.

### Upstream changes how its ACP harness handles one adapter's session updates

Upstream's agent SDK has its own ACP client (`app/src/ai/agent_sdk/driver/harness/`), used for cloud runs. A change there that drives turns, steers, or delivers server messages is rejected with the rest of the SDK.

A change that classifies the session updates of one adapter, such as dropping chunks the adapter tags as non-model output, is a candidate for this fork's `app/src/ai/acp/` when that adapter is listed in the public ACP registry this fork loads. Read the adapter's source and `map_session_update` before deciding, then port the classification from the upstream hunks. Do not restore the harness client for it.

### Upstream edits prediction APIs

Keep terminal context collection or UI placement improvements. Replace network calls with the OpenAI-compatible terminal suggestions client.

### Upstream adds persistence migrations

Accept if the migration supports retained local conversations, workflows, prompts, AI facts, terminal sessions, or UI state.

Reject if it supports users, teams, billing, cloud refresh, cloud sharing, hosted agents, managed secrets, or usage tracking.

Reject migrations that only preserve Warp app-managed MCP server config, OAuth tokens, capability caches, or running-server state. MCP belongs to the ACP agent process in this fork.

Reject migrations or UI/action changes that preserve Warp app-managed local skills, skill file watches, bundled skill discovery, skill invocation history, or skill-specific editor buttons. Skills belong to the ACP agent process in this fork.

Do not confuse ACP client capabilities with MCP capability probing. ACP client capabilities may advertise retained Warp host handlers to the ACP process; Warp must not query MCP server capabilities, manage MCP config, or route OpenAI-compatible terminal suggestions through skills.

Reject UI/action changes that make retained local objects depend on network online status, Warp cloud sync state, sharing permissions, server-assigned IDs, or client-id to server-id backfill for local create/edit/delete flows.

When upstream changes retained local AgentView action rendering such as grep/file-glob display, port UI and local-result handling without restoring rollout gates or Warp-hosted tool execution. ACP tool calls should remain protocol-native UI events; app-managed MCP/skills and cloud agent tooling should not be reintroduced.

Keep local Docker sandbox terminal support when upstream changes `sbx` spawning, shell bootstrap, or terminal-session UI. Do not restore rollout gates, stale-setting fallbacks, hosted sandbox/cloud isolation, or old agent sandbox routing around that local terminal mode.

Port local code-review UI improvements, including find/search behavior, save/edit behavior, discard controls, context-line comments, local git operations, and editor state handling, as direct retained functionality. Do not restore code-review rollout gates, read-only fallback modes for old rollout states, unconnected embedded-comment prototypes, old non-git-operation header fallbacks, or old Agent SDK/cloud-agent routing to enable those UI paths.

Reject Drive/local-object UI changes that restore cloud sync badges, cloud save progress, or cloud save-error indicators. Keep local pending state only when it supports local persistence or quit-warning behavior.

Reject changes that restore workflow or environment-variable collection runtime names and schema fields as `CloudWorkflow`, `WorkflowType::Cloud`, `WorkflowSource::PersonalCloud`, `CloudEnvVarCollection`, or `cloud_workflow_id`. Port them as saved/local object behavior without legacy compatibility aliases.

Reject saved workflow pane, saved environment-variable pane, or command-history link readers that fall back from client IDs to old server-style object hashes.

Reject local object reference parsing that guesses by trying server-style IDs first and client IDs second. When both retained `SyncId` forms are still necessary, parse by the stored prefix.

Reject workflow import/deserialization changes that silently default malformed or old argument data to text arguments. Current-format workflow arguments must include a valid `arg_type`.

Reject local settings migrations that keep deleted private setting keys alive only to respect older local preferences. Port retained settings to the current key only.

Reject UI-state readers that accept deleted old formats, such as bare ANSI tab colors instead of the current `SelectedTabColor` payload.

Reject AI-query runtime fields that revive old Warp planning-model selector state. ACP model metadata may be retained for local history display, but model routing belongs to ACP configuration.

Reject local-object metadata changes that restore online-only pending metadata, permission, untrash, or delete flags. Adapt them to direct local SQLite persistence when the object type is retained.

When touching retained `CloudModel`, `CloudObject`, `SyncId`, or `ServerId` code, keep behavior local. Do not add comments, schema descriptions, or UI copy that implies server ownership, cloud sync, cloud conflict resolution, or server-assigned identity beyond the legacy type names already present.

Reject changes that restore app-level cloud online/offline state, offline cloud indicators, debug network-status toggles, or Next Command/Prompt Suggestions gates based on Warp cloud connectivity. OpenAI-compatible providers should fail through their own request path.

### Upstream changes `Cargo.toml` or `Cargo.lock`

Regenerate dependency state from retained manifests. Do not accept reintroduced GraphQL, Sentry, telemetry, managed-secret, onboarding, old-agent-SDK, voice-input, Linux host, or Windows host crates unless a retained macOS or SSH/remote-terminal feature explicitly needs them.

### Upstream changes Rust edition, toolchain, resolver, formatter, or build profiles

Treat the workspace migration as a first-class retained change, independently of feature or service triage. Apply the exact upstream migration to every retained manifest, configuration file, build path, and Rust source it affects. A mixed commit may be rejected for removed product paths while remaining required for retained crates.

Do not rewrite retained upstream syntax into an older Rust dialect when the fork can adopt the upstream edition. Inventory every retained workspace crate, resolve compiler diagnostics with minimal source-faithful edits, and do not mark the commit fully reviewed until every retained path is migrated or a concrete blocker is recorded.

### Upstream changes Linux or Windows platform paths

Reject Linux/Windows host application, packaging, single-instance, secure-storage, user-preferences, local PTY, WSL/MSYS2, and windowing changes. Do not reject SSH or remote terminal code merely because it can connect to Linux/Windows hosts; inspect whether the code runs on the macOS client or on a remote terminal path.

## Post-Merge Audit

Run targeted searches and inspect every hit:

```bash
rg -n "access token|AuthState|billing|credits|referral|upgrade|Teams|Warp Drive|GraphQL|Sentry|telemetry|crash reporting|agent_sdk|ambient_agents|managed secret|cloud environment" app crates script Cargo.toml
rg -n "target_os = \"linux\"|target_os = \"windows\"|cfg\\(windows\\)|WSL|MSYS2|x11|wayland|winreg|windows-registry|x11rb" app crates Cargo.toml
```

Allowed hits should be documentation, local logs, legacy local naming, or retained remote-terminal/local-object code. Product code that restores removed systems should be removed again.

## Verification

Use focused checks for the touched area. Every independently ported feature must then pass the package build, followed immediately by `cargo clean`:

```bash
cargo check -p warp --all-targets --message-format short
cargo check --workspace --all-targets --message-format short
cargo fmt -- --check
cargo nextest run -p warp -E 'test(slash_command) | test(acp) | test(terminal_suggestions)'
cargo build -p warp --all-targets --message-format short
cargo clean
```

For edition, toolchain, resolver, formatter, build-profile, or other workspace-wide migrations, use `cargo build --workspace --all-targets --message-format short` instead of the package build, then run `cargo clean`. Only clean after the corresponding build succeeds, and record both outcomes in the audit.
