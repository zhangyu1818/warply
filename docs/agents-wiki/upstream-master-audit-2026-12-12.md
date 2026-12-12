# Upstream Master Audit — 2026-12-12

Incremental audit for `efb589213..upstream/master` (`0f2224c2b`, 6 commits). The previous audit is `upstream-master-audit-2026-12-11.md`.

## Summary

No commit in the range is ported. Five are rejected on removed surfaces and one is not applicable. Four belong to the old agent SDK and its warp-server companions: the harness usage report, the commit attribution of third-party harness follow-ups, and the verified commit publisher (two commits). One is the staging IAP routing, a Warp server request path. One is a warp-server development image this fork does not have.

Of the 32 touched paths, 6 exist in this fork: `app/src/search/slash_command_menu/static_commands/commands.rs`, `app/src/search/slash_command_menu/static_commands/mod.rs`, `app/src/terminal/input/slash_commands/mod.rs`, `app/src/ai/blocklist/controller.rs`, `app/src/lib.rs`, and `crates/warp_cli/src/lib.rs`. Each hunk in them is listed under its commit below with the reason it has no effect here.

No commit in the range changes the lockfile, a manifest, or the toolchain. The one workflow file is upstream's `publish-agent-dev-image.yml`, which is fork-absent. No commit is empty.

## Commit-by-Commit

### `7ffa6b330` Use PostgreSQL 17 in the agent development image (#17155) — not applicable

The agent development image installed PostgreSQL 16 while warp-server uses 17 in CI and production. The Dockerfile drops `postgresql`, `postgresql-client`, `postgresql-16-pgvector`, and `libpq-dev` from the Ubuntu package layer and adds a layer that writes a PGDG `apt` source pinned by key fingerprint, installs `libpq-dev`, `postgresql-17`, `postgresql-client-17`, and `postgresql-17-pgvector`, then removes the source and the key. The PGDG public key is checked in as `pgdg.asc`, and the workflow's path filter gains that file.

All three paths are fork-absent. This fork has no `docker/` directory, and its `.github/workflows/` holds `ci.yml` and `create_release.yml` only. The image is a Linux container for building Warp and running its integration tests beside a warp-server database. Nothing in this fork builds it. `pgdg` and `pg_ctlcluster` have no occurrences here.

### `26bb182c6` Report native harness session origin with usage captures (#17115) — rejected

The harness usage report now says whether a third-party harness opened fresh native history or resumed it. `HarnessSessionOrigin { Fresh, Resumed }` is added in `crates/warp_harness_usage/src/api.rs` as an optional `session_origin` field of `HarnessUsageRequest`. `UsageReporter::set_session_origin` records the value, and only before the first capture. `CaptureIdentity` then carries it into every request of the execution, so retries repeat the origin. The Claude Code and Codex runners set it from `preexisting_conversation_id`; the ACP runner sets it from the `SessionOrigin` returned when the session opens. The description gives the purpose: a server-side boundary for cumulative token accounting, with warp-server #24065 deployed first because the worker sends known origins directly.

All nine paths are fork-absent: six under `app/src/ai/agent_sdk/driver/harness/`, one in `app/src/server/server_api/`, and two in `crates/warp_harness_usage/`. `HarnessSessionOrigin`, `HarnessUsageRequest`, `HarnessPersistence`, `UsageReporter`, `CaptureIdentity`, `HarnessUsageCapability`, `ResolvedHarnessPrompt`, `set_session_origin`, and `session_origin` have no occurrences in this fork. `warp_harness_usage`, `harness_usage`, and `usage_reporting` occur in this wiki only.

The rule added on 2026-12-10 does not make the `harness/acp/mod.rs` hunk a candidate for `app/src/ai/acp/`. That rule is for a change that classifies the session updates of one adapter. This hunk records a fact about session startup for a usage report. This fork's ACP client has nothing for it to act on: under `app/src/ai/acp/`, `session/load`, `LoadSessionRequest`, `session_origin`, `usage_report`, and `token_usage` have no occurrences, so the client neither resumes a session nor reports usage.

### `a87fc1406` Enable staging IAP routing by default and add TUI controls (#17156) — rejected

`IapRoutingEnabled` defaults to true instead of false, and its setting surface widens from `GUI` to `ALL`, so the TUI registers `IapRoutingSettings`. A staging-only `/iap [status|on|off]` command shows or changes the routing preference. The command is `SlashCommandKind::Iap` on `SlashCommandSurfaces::TuiOnly`, is listed only when `ChannelState::iap_config()` is set, and is handled by the TUI's `configure_iap`.

IAP routing decides whether the app's requests to the staging API go through GCP's Identity-Aware Proxy, whose configuration upstream carries only on staging builds. It is Warp server request routing. This fork makes no Warp server requests, and the same stack was rejected on 2026-11-05 (`3fe2ac676`, the routing itself), 2026-11-24 (its toast copy), and 2026-12-05 (`156b3a0ca`, its token expiry).

Four of the seven paths are fork-absent: `app/src/settings/iap.rs`, `app/src/settings/iap_tests.rs`, and the two `crates/warp_tui` files. The three fork-present paths are edited through a type this fork does not have. `SlashCommandKind` and `SlashCommandSurfaces` have no occurrences under `app/` or `crates/`:

- `static_commands/commands.rs` adds the `IAP` command with `kind: SlashCommandKind::Iap` and pushes it in `all_commands_for_all_surfaces` beside `ORCHESTRATE`. `ORCHESTRATE` and `SlashCommandKind` do not exist in this fork's file, whose list builder pushes each command directly.
- `static_commands/mod.rs` adds the `Iap` variant to the `SlashCommandKind` enum, between `Theme` and `Exit`.
- `terminal/input/slash_commands/mod.rs` adds `| SlashCommandKind::Iap` to a match arm beside `SlashCommandKind::Theme` and `SlashCommandKind::Voice`.

`ChannelState` exists here, but `iap_config` does not: `crates/warp_core/src/channel/state.rs` has no such function, and the name occurs in this wiki only. `IapRoutingSettings`, `IapRoutingEnabled`, `IapRouting`, and `execute_tui_slash_command` have no occurrences in code either. The only code occurrences of "IAP" are unrelated to the routing: `WARP_STAGING_IAP_BOOTSTRAP_JWT`, a name in the hook runner's `HOST_SCRUB_LIST` and in its test, and the `gcloud compute start-iap-tunnel` proxy command of an SSH integration test.

### `e73fab48c` Support Factory partial clones in the verified commit publisher (#17163) — rejected

Factory's blobless partial clones could not publish GitHub-verified commits, because the publisher's Git library rejected the partial-clone extension. The publisher now reads the staged tree with native Git (`git_bytes`, `git_path`) and reconciles the signed commit in place, leaving unstaged files and the partial-clone configuration as they were.

Both paths are fork-absent under `app/src/ai/agent_sdk/`: `verified_commit.rs` and `verified_commit_tests.rs`. `PublishVerifiedCommit` and `verified_commit` have no occurrences in this fork's code. The names occur in this wiki's records of `34b0d1904`, which introduced the command, and `ffc929571`, which widened its cfg gates; both were rejected, on 2026-12-10 and 2026-12-11. The publisher's callee and its restricted GitHub credential store are removed here.

### `0301cf35a` Gate third-party follow-up commit attribution (#17162) — rejected

`BaseUserQuery::format_third_party_prompt` takes a `commit_attribution` flag and returns the prompt unchanged unless it is set (control inputs were already returned as they are). With the flag set, it prepends the `[Query identity]` block with the origin, author, and co-author uids. `AgentDriver::set_harness_commit_attribution` turns the flag on the `BlocklistAIController` when the harness starts, and only for a run whose GitHub credential mode is `RestrictedInstallation`; it turns it off when the run ends. The external harness prompt sink and the startup queue pass the flag to `ExternalHarnessPrompt::new`, and `terminal_view_adaptor::accept_agent_prompt` passes it when a follow-up is written to a live CLI agent's PTY or queued for one.

Eight of the nine paths are fork-absent: `base_user_query.rs` and its tests, `agent_sdk/driver.rs`, `controller/external_harness.rs` and its tests, `controller/startup_queue.rs`, and `terminal/local_tty/terminal_view_adaptor.rs` and its tests.

The one fork-present path, `app/src/ai/blocklist/controller.rs`, gets a `harness_commit_attribution: bool` field after `external_harness_prompt_sink`, and its initializer after `external_harness_prompt_sink: None`. This fork's `BlocklistAIController` has neither neighbor: its fields are `active_session`, `input_model`, `context_model`, `action_model`, `terminal_model`, `terminal_view_id`, and `pending_passive_follow_ups`. The field's writers and its one reader are among the fork-absent paths, so the field would have no use here.

`format_third_party_prompt`, `BaseUserQuery`, `Query identity`, `coauthor_user_uid`, `ExternalHarnessPrompt`, `accept_agent_prompt`, `submit_text_to_cli_agent_pty`, `QueuedCliHarnessPrompt`, `GitHubCredentialMode`, and `harness_commit_attribution` have no occurrences in this fork's code. `external_harness`, `startup_queue`, and `terminal_view_adaptor` occur in this wiki only. No prompt is wrapped in identity metadata for a CLI agent here. The commit continues two stacks this fork rejected: the third-party harness identity header (`d69768ec6`, 2026-11-14) and the GitHub commit-attribution stack (2026-11-15).

### `0f2224c2b` Warp CLI: Support verified merges for same-repository PR branch sync (#17164) — rejected

`publish-verified-commit` gains `--merge-pr <n>`, and `verified_commit::run` takes `merge_pr`. For a restricted Factory run, the publisher resolves a merge of the PR's base into its existing head: it requires an open same-repository PR and rejects queued or auto-merge-enabled ones, verifies the staged tree, the ordered parents, and the GitHub signature, rechecks the PR, then updates the expected head without force and reconciles the local branch without resetting the index or worktree.

Two paths are fork-absent: `verified_commit.rs` and `verified_commit_tests.rs` under `app/src/ai/agent_sdk/`. The two fork-present paths are edited only inside the command this fork never carried:

- `crates/warp_cli/src/lib.rs`: the `merge_pr` argument of the `PublishVerifiedCommit` variant. This fork's `Command` has `Worker`, `DumpSettingsSchema`, and `Completions`.
- `app/src/lib.rs`: the arm that destructures `merge_pr` and passes it to `ai::agent_sdk::verified_commit::run`. This fork's `run()` has no such arm.

`merge_pr`, `PublishVerifiedCommit`, and `verified_commit` have no occurrences in this fork's code. `publish-verified-commit` occurs in this wiki's 2026-12-10 records only.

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

The three `AGENTS.md` scans, run as content deltas between `main` and the merge branch with `git grep` under `bash` (ref and line number ignored): all three are identical to `main` (248, 7, and 16 hits). The code tree is `main`'s; the branch adds this file and one line to the README index. The skill's literal `rg` commands give 254, 7, and 16, the same as on 2026-12-11.

Both sides of the comparison were commit objects. Passing a bare tree object as the head side is not comparable: for the same content, `git grep` reports `bert_tiny_tokenizer.json` as a binary match under a commit but as text under a tree, and its six vocabulary entries ("billing", "credits", "upgrade") then show as a 248 → 254 delta that is not a code change.

## Verification

All cargo commands ran on Rust 1.100.1 with `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_INCREMENTAL=0`, and `--locked`. The code is `main`'s unchanged, so the results are the baseline.

- `cargo fmt -- --check` — passed repo-wide (5 s).
- `cargo metadata --locked` — passed (1 s). The lockfile is unchanged by this cycle.
- `cargo check -p warp --all-targets --message-format short` — passed (67 s).
- `cargo check --workspace --all-targets --message-format short` — passed (50 s). Its warning site list is the same 47 as the package check; only Cargo's tally for the `warp` lib reads 33 here against 32 elsewhere.
- `cargo nextest run -p warp --no-fail-fast --locked -E 'test(slash_command) | test(acp) | test(terminal_suggestions)'` — 162 passed (77 s with the build).
- `cargo nextest run -p warp --no-fail-fast --locked` — 3277 passed, 3 skipped (21 s on top). The counts are those of 2026-12-11.
- `cargo build -p warp --all-targets --message-format short` — passed (3 s). No `unused_dependencies` warning in this build.
- `script/lint_shellcheck` — passed under ShellCheck 0.11.0.
- `target/` was 1.2 GiB after the package check, 1.8 GiB after the workspace check, and 5.2 GiB at the end. The data volume had 19 GiB free before the suite and 14 GiB at the end.

No step reported an error. The integration tests were not run; they need the GUI harness, which cannot run in a headless session. This cycle does not touch them.

## Tag

`v2026.12.12` on `main` via `merge/upstream-2026-12-12` merged with `--no-ff`; `cargo clean` runs after the push.
