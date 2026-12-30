# Upstream Master Audit — 2026-12-30

Incremental audit for `37ef90c8f..upstream/master` (`4636c671d`, 4 commits). The previous audit is `upstream-master-audit-2026-12-29.md`.

## Summary

Four commits, no ports: all four are rejected, and every one edits a surface this fork does not carry. Three load skills into an agent run of the removed agent SDK, two of them Factory skill references, and one changes the validation of the standby configuration that warp-server hands to a prewarmed sandbox.

- Rejected `2498283bc`: shared skill YAML references of a Factory import, read from the pinned checkout.
- Rejected `c3d18e88c`: standby assignment margins of 1 to 300 seconds in the prewarmed sandbox configuration.
- Rejected `855ddb4ca`: Warp-hosted skills loaded through the skill importer of the agent SDK.
- Rejected `4636c671d`: fixture Git credentials kept out of the agent SDK's standby preparation tests.

Of the 20 distinct paths the range touches, none existed in this fork before the cycle: 13 are under `app/src/ai/agent_sdk/`, 4 under `app/src/server/server_api/`, 2 under `crates/graphql/`, and one is the GraphQL schema. Four of them (`driver/environment.rs`, `driver/environment_tests.rs`, `server_api/ai.rs`, and `schema.graphql`) existed at the fork's baseline and were deleted there; the other 16 were added upstream after the baseline, in commits this fork rejected or found not applicable, and were never carried. The code tree of this cycle is that of `v2026.12.29` (`7984fba6b`), unchanged.

None of the four commits classifies the session updates of an ACP adapter, so the check the merge guide asks for in that case does not apply.

The upstream tip was `4636c671d` when the cycle began and when the suite ran; it was checked again before this document was committed.

## Commit-by-Commit

### `2498283bc` Load shared skill YAML references from the pinned checkout (REMOTE-4068) (#17318) — rejected

What it does. A Factory can import a skill from a shared source that holds `skills/review.yaml` rather than a skill folder. `SkillReferenceDiscovery::checkout_sources` of the agent SDK driver now checks out the sources in two batches: the configured ones under `sources`, then, when `expand_imports` finds such YAML files in an import's pinned checkout under its `skills` directory, the repositories those files reference under `targets`. `shared_references` applies the import's include and exclude selectors to the files, `ImportProvenance::Reference` marks the resulting level files so that they cannot introduce a further level of references, `plan_checkouts` counts the already resolved sources against `MAX_CHECKOUT_REQUESTS`, and `materialize` no longer reports an import as unmatched when one of its YAML files matched. The description lists 93 targeted tests.

Runtime owner. The agent SDK's `AgentDriver::resolve_skill_references`: the skill sources of a hosted agent run, resolved from the server's `factorySkillReferences` description (REMOTE-3119, `d6b50252c`, rejected on 2026-11-05). This fork removed the agent SDK at its baseline, and skills belong to the ACP agent process here (`fork-contract.md`). The later commits of the same loader were rejected on 2026-11-07 (`abb3e33e7`), 2026-12-11 (`efb589213`), 2026-12-17 (`25b59bbc8`), 2026-12-18 (`09422e8b0`), and 2026-12-24 (`8d8c6aaa2`).

Paths. 2, both absent here: `skill_references.rs` and `skill_references_tests.rs`, added upstream by `d6b50252c` and never carried. `SkillReferenceDiscovery`, `shared_references`, `ImportProvenance`, and `resolve_skill_references` occur nowhere in the code of this fork (`agent_sdk` occurs in the wiki only).

### `c3d18e88c` fix(prewarmed): accept standby assignment margins in 1..=300 seconds (#17320) — rejected

What it does. `PrewarmedSandboxConfiguration::try_from(GraphqlConfiguration)` accepted `standby_assignment_margin_seconds` only when it was 120 or 300. It now accepts any value from 1 to 300, so that warp-server can lower the margin of standby assignments (the description names 30 seconds hosted and 60 seconds self-hosted) once the standby runtimes are updated. The 300 seconds fallback for a configuration without the renewal contract stays. The three tests cover the bounds and the shorter margins.

Runtime owner. The configuration warp-server returns for a prewarmed standby sandbox of a cloud agent run, parsed in `app/src/server/server_api/prewarmed_sandbox.rs` (added upstream by `6b3a036ad`; the prewarmed sandbox series was rejected from 2026-10-16 on) and consumed by the agent SDK's `standby_renewal` (`fe7a4ccb4`, rejected on 2026-12-09). This fork has no `app/src/server/` and no standby sandbox: an ACP agent here is a local process started from the user's `AcpAgentLaunch` configuration.

Paths. 3, all absent here: `prewarmed_sandbox.rs` and its tests under `app/src/server/server_api/`, and `standby_renewal_tests.rs` under `app/src/ai/agent_sdk/driver/`. `PrewarmedSandboxConfiguration`, `standby_assignment_margin_seconds`, and `standby_renewal` occur nowhere in the code of this fork.

### `855ddb4ca` Load Warp-hosted skills through the existing skill importer (#17316) — rejected

What it does. The agent SDK's skill importer also fetches Warp-hosted skills from `warpdotdev/factory-components` at the commit warp-server selected. The GraphQL `ExecutionBootstrap` query gains an `anonymousPublic` field on `FactoryImportedSkillReference` behind a new `SkillReferenceSupport` level (`None`, `Imports`, `AnonymousPublic`), and `skill_reference_fallback` retries the bootstrap request on the schema errors of older servers. The standby control request advertises `x-warp-supports-hosted-skill-references`. `imported_skill_references` accepts such a reference only for a single `skills/<folder>` path selector, and `ImportProvenance::WarpHosted` ranks those skills below local skills and customer imports, in a level appended after every configured skill folder, with or without a Factory definition checkout. The environment checkout helper runs an `anonymous_public` request as a Git process stripped of the customer's credentials, configuration, and object reuse: `CheckoutRequest::validate` accepts one only for `warpdotdev/factory-components` at a pinned commit, the request gets its own mirror group, a cleared environment with an empty global configuration, a fetch by URL with `--depth=1` under a 35 second timeout, no `origin` remote, no object reuse from a workspace repository, and neither the output nor the identity diagnostics of a failure. The description names warp-server#26863 as the paired server change and lists 207 affected tests.

Runtime owner. Warp-hosted skills for hosted agent runs: the agent SDK driver (`skill_references.rs`, and `environment_checkout.rs` of the checkout stack of `b113a6c95`, rejected on 2026-10-10), the warp-server API (`app/src/server/server_api/ai.rs`, and `execution_config.rs` of `b61e9ca31`, rejected on 2026-10-10), and the GraphQL client and schema this fork removed at its baseline. In this fork the ACP agent process loads its own skills.

Paths. 18, all absent here: 11 under `app/src/ai/agent_sdk/`, 4 under `app/src/server/server_api/`, 2 under `crates/graphql/`, and the GraphQL schema. `anonymous_public`, `factory-components`, `factorySkillReferences`, `SkillReferenceSupport`, and `x-warp-supports-hosted-skill-references` occur nowhere in the code of this fork.

### `4636c671d` Keep Git credentials out of standby preparation validation tests (#17321) — rejected

What it does. A test-only change in `app/src/ai/agent_sdk/standby_tests.rs`. Since `fe7a4ccb4`, `prepare()` installs the Git credentials of a configuration before it validates skill checkout collisions, so the five validation tests wrote the fixture credentials, Git identity, and SSH-to-HTTPS rules into the home directory of the machine running them. A `preparation_config()` helper now clears `config.git_credentials` for those five tests.

Runtime owner. The tests of the agent SDK's standby preparation (`3f02b7028`, the prewarmed standby sandbox stack, not applicable on 2026-10-18). None of it runs in this fork, and the test it fixes is not here to fix.

Paths. 1, absent here. Nothing separable: the commit adds no code outside the test file.

## Known Gaps

New in this cycle, not a code gap:

- CI run `52423812036` of `v2026.12.29` ended `failure` after 5 attempts, each canceled for runner capacity before any step ran: both jobs of every attempt had no runner (`runner_id` 0, `steps` 0) and the annotation `The job was not acquired by Runner of type hosted even after multiple attempts`, the capacity kind and not an owner's cancel. The release job of the same commit built, signed, and published `v2026.12.29`, and the local suite is green on the identical code tree. Attempt 5 was re-queued on 2026-12-29 and was canceled the same way; the run was not re-queued again in this cycle, because the CI run of the next tag is the coverage and two runs would compete for the same scarce runners.

Unchanged from the 2026-12-29 audit and still open:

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
- `TerminalView::has_queued_command_in_flight` in `app/src/terminal/view.rs` is never used, because its one upstream caller is the read-only shared-session viewer. The other 44 warning sites are dead-code and unused-binding sites in `warp`, `ai`, and `remote_server`, and the 8 `unsafe_op_in_unsafe_fn` in `warpui`.
- `script/install_cargo_binstall` lists one Windows and two Linux archives with their SHA-256 pins. Nothing in this fork runs on those platforms.
- nextest reports `LEAK` when a test's stdout and stderr are still open 100 ms after the test process has exited, and counts such a test as passed.
- `test_open_slash_command_clears_buffer_on_success` and `test_open_slash_command_expands_tilde` create `$TMPDIR/test_file.txt` and `~/warp_tilde_test_file.txt`, so two `warp` suites running at once on one machine make each other fail.
- From the 2026-12-21 release, not a code gap: the release run of tag `v2026.12.21` (`50943125907`) was canceled by the repository owner. No release exists for that tag.
- From the 2026-12-24 release, not a code gap: CI run `51480646802` ended `failure` after 7 attempts, all canceled for runner capacity before any step ran. The release job built, signed, and published the same commit.

## Restored-Surface Scans

The three `AGENTS.md` scans, run as content deltas between `main` (`7984fba6b`) and a probe commit holding the only two files this cycle changes, both under `docs/agents-wiki/` (the scan paths are `app`, `crates`, `script`, and `Cargo.toml`), with `git grep` under `bash` and ref and line number ignored: all three are identical to `main` (248, 7, and 16 hits). The negative control holds: `v2026.12.05` against `main` reports `scan1: DELTA base=228 head=248`, the 20 `upgrade_result` lines of `crates/warpui_core/src/core/ref_count_tests.rs`.

The skill's literal `rg` commands on the working tree give 254, 7, and 16, the same as on 2026-12-29 compared as sorted sets of path and content.

The branch's diff against `main` contains no code file, so it adds no `cfg(windows)`, `cfg(not(windows))`, or any other code line.

## Verification

The cycle ports nothing, so the suite ran once, on the tree of `main` (`7984fba6b`, the code tree of `v2026.12.29`), from a clean `target/` in one pass, on Rust 1.100.1 with `CARGO_INCREMENTAL=0` and `--locked` and the dev profile as committed (no `CARGO_PROFILE_DEV_DEBUG`). Each cargo step ran under a guard that stops it below 1.5 GiB of free space; the guard did not trip (the volume never fell below 37 GiB free) and was 43 GiB free at the start and after the clean.

| Step | Result | Time |
| --- | --- | --- |
| `cargo fmt -- --check` | passed | 5 s |
| `cargo metadata --locked` | passed | 1 s |
| `cargo check -p warp --all-targets` | passed | 65 s |
| `cargo check --workspace --all-targets` | passed | 55 s |
| nextest, the skill's focused filter | 162 passed | 82 s |
| nextest, full `warp` suite (`--no-fail-fast`) | 3285 passed, 3 skipped | 21 s |
| `cargo build -p warp --all-targets` | passed | 39 s |
| `script/lint_shellcheck` | passed | 1 s |
| `cargo clean` | removed 18,909 files, 6.9 GiB | 3 s |

Every step passed and no step reported an error. The focused run's time includes the build of the test binaries. Neither nextest run reported a `FAIL`, timeout, signal, or `LEAK`. The full suite has the same 3288 tests as on 2026-12-29: none of the four commits adds a test to this fork.

- The warning site list is the same 45 as on 2026-12-29 in both checks, at the same positions: 35 in `app/`, 1 in `crates/ai`, 1 in `crates/remote_server`, and 8 `unsafe_op_in_unsafe_fn` in `warpui`. `cargo build` printed 30 of them, the `warp` library and binary units it rebuilt; the rest were cached by the checks.
- `target/` was 7 GiB at the end of the suite.

## Tag

`v2026.12.30` on `main` via `merge/upstream-2026-12-30` merged with `--no-ff`; `cargo clean` runs after the push.
