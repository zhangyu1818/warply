# Upstream Master Audit — 2026-12-24

Incremental audit for `576c20c7c..upstream/master` (`8d8c6aaa2`, 1 commit). The previous audit is `upstream-master-audit-2026-12-21.md`.

## Summary

Zero-port cycle. The one commit is rejected, so nothing is ported and no code changes.

- `8d8c6aaa2` has the agent SDK's cloud-run skill-reference loader report where each referenced skill came from, so the warp-server skill catalog can match a generated path to the authored skill.

Of the 24 distinct paths the range touches, 4 exist in this fork and 20 do not. The 4 are `Cargo.toml`, `Cargo.lock`, and two test files under `app/src/ai/blocklist/block/view_impl/`. None of their hunks applies: `git apply --check` fails on all four, and no symbol the hunks name occurs in the fork.

The range changes no manifest, toolchain, formatter, or build profile of a retained crate. Its manifest and lockfile lines are one revision pin of `warp_multi_agent_api`, a package this fork does not carry.

The upstream tip was `8d8c6aaa2` when the cycle began, when the suite ran, and when it was checked before this document was committed.

## Commit-by-Commit

### `8d8c6aaa2` Advertise resolved Factory skill sources in Oz (#17125) — rejected

What it does. Each skill that the driver loads from a referenced checkout gains its provenance, which the conversation's skills context then sends to warp-server.

- `crates/ai/src/skills/listed_skill.rs` adds `ReferencedSkillSource { repository, path, resolved_sha }` and an optional `referenced_source` on `SkillDescriptor`; `parse_skill.rs` adds the same field to `ParsedSkill`.
- `crates/ai/src/skills/conversion.rs` adds `From<SkillDescriptor>` for the proto `api::SkillDescriptor`, which carries the source as `api::ReferencedSkillSource { code_forge, owner, repo, path, resolved_sha }`. `app/src/ai/agent/api/convert_to.rs` uses it for `AIAgentContext::Skills`.
- In `app/src/ai/agent_sdk/driver/skill_references.rs`, `materialize` returns a map from each generated `SKILL.md` path to its source. `AgentDriver` keeps it in a new `referenced_skill_sources` field, and `agent_setup.rs`'s `load_skills_dirs` assigns it to each loaded skill whose local path is a key of the map.
- `Cargo.toml` and `Cargo.lock` move the `warp_multi_agent_api` pin from `1493ff4e` to `d7427a1b`, the schema of warp-proto-apis#422.
- The tests add one regression test, `skill_catalog_keeps_reference_provenance_after_another_run_loads_skills`, in `skill_references_tests.rs`, and 38 `referenced_source: None` lines in skill literals of 13 other test files, where they are the only change.

The description says: "Oz gives referenced integration skills generated filesystem paths. The skill catalog supplies the repository, exact source path, and checkout commit so the server can match the generated path to the authored skill." The server-side matcher is warp-server#24103.

Runtime owner. The driver of a cloud agent run in the removed agent SDK, the app-managed skill machinery, and a warp-server endpoint over the `warp_multi_agent_api` proto. `skill_references.rs` is the REMOTE-3119 stack introduced by `d6b50252c` and rejected on 2026-11-05; its later commits were rejected on 2026-11-07, 2026-11-21, 2026-11-25, and 2026-12-11 (`efb589213`).

Paths. 24, of which 20 are absent here: five under `app/src/ai/agent_sdk/` (`driver.rs`, `driver/agent_setup.rs` and its tests, `driver/skill_references.rs` and its tests), three under `app/src/ai/agent/api/`, seven under `app/src/ai/skills/` and `app/src/ai/blocklist/action_model/execute/read_skill_tests.rs`, and five under `crates/ai/src/skills/`.

Of the 20, ten were added upstream after the fork's baseline and never carried: the four under `agent_sdk/driver/` other than `driver.rs`, `agent/api/injected_attribution_tests.rs`, three test files under `app/src/ai/skills/`, and `crates/ai/src/skills/conversion_tests.rs` and `listed_skill.rs`. The other ten existed at the baseline and were removed by the fork's first cleanup commits: `agent_sdk/driver.rs` and `agent/api/convert_to.rs` by the baseline commit `19659d12b`, `agent/api/convert_conversation_tests.rs` and `crates/ai/src/skills/conversion.rs` by `3dfa8418f` (2026-05-14), and `crates/ai/src/skills/mod.rs` and `parse_skill.rs`, three test files under `app/src/ai/skills/`, and `read_skill_tests.rs` by `4c134aa91` (2026-05-15).

The 4 present paths:

- `Cargo.toml` and `Cargo.lock` carry the `warp_multi_agent_api` pin. The package left this fork's manifest and lockfile with `3dfa8418f` (2026-05-14), and the name has no occurrence in its code, scripts, workflows, or resources.
- `app/src/ai/blocklist/block/view_impl/common_tests.rs` adds `referenced_source: None` to a `ParsedSkill` in `query_prefix_highlight_len_highlights_invoke_skill_inputs`. `output_tests.rs` adds it to `ParsedSkill` literals in `make_skill` and the two `parsed_skill_for_common_locations_*` tests. None of these names occurs in the fork, and neither does `ParsedSkill`: the fork's `common_tests.rs` holds 17 tests on user queries, text sections, images, and lightbox triggers, and its `output_tests.rs` holds 10 tests on ACP tool-call rendering. The hunks are a new field of a struct the fork does not have, not a missing arm or a fix.

Anchors. `ParsedSkill`, `SkillDescriptor`, `ReferencedSkillSource`, `referenced_source`, `InvokeSkill`, `ReadSkill`, `parse_skill`, `SkillProvider`, `SkillScope`, `RepositoryIdentity`, `RepositoryForge`, `warp_multi_agent_api`, `warp-proto-apis`, and both revision hashes have no occurrence in the fork's code, manifests, lockfile, scripts, workflows, or resources.

Adapter classification. The rule for harness commits that classify one adapter's session updates does not apply: the commit touches no file under `agent_sdk/driver/harness/` and classifies no session update.

## Known Gaps

The code tree is the one verified on 2026-12-21, so every gap recorded in that audit still applies. No gap was added or closed this cycle.

- From the 2026-12-18 cycle, unchanged: this fork's ACP client reports an adapter that answers `initialize` or `session/new` with an error response as `AcpEvent::Failed` carrying only the error's text. The adapter's stderr reaches that message only when the process exits with a non-zero status, and then unbounded and unredacted (`agent-client-protocol-tokio` 0.11.1). Upstream's harness has carried a bounded, redacted stderr excerpt in `HarnessAuthCheckFailed` since `a443341c7`; there is no shared code between the two clients, so this would be a change to this fork's client rather than a port.
- From the 2026-12-17 cycle, unchanged: upstream added no test for the `sync_queue.rs` change and neither does this fork. The window is an interleaving of two threads. `cancel_all_cancels_running_and_queued_tasks` asserts the outcome the race breaks, after a 50 ms sleep, so it can fail on the code before the port but only by chance. The race was not reproduced.
- From the 2026-12-16 cycle, unchanged: `BlockList::insert_restored_block` and `BlockList::create_restored_command_block` are `pub` and have no caller in this fork. An upstream change confined to them (`51c1d3a1d`, `5bc220b85`) has no runtime effect here until a caller is ported.
- From the 2026-12-16 cycle, unchanged: `app/src/ai/blocklist/hooks/prompt.rs` differs from upstream's by the native-wait pieces listed in that audit, and this fork's `PromptDecision::Halted` is a tuple variant where upstream's carries the ticket and a reason. A later upstream hunk in `prepare_turn`, `prompt_dispatch`, or `PromptOutcome` conflicts on those lines.
- Unchanged from 2026-12-15: this fork's lock pins `chacha20` 0.10.2 where upstream's pins the yanked 0.10.0.
- Unchanged from 2026-12-14: `set_edit_buffer_text_for_test` on `QueuedPromptsPanelView` is never used.
- Unchanged from 2026-12-14: this fork carries 11 of the 40 tests of upstream's `queued_prompts_tests.rs`. Eleven of the 29 missing tests exercise behavior this fork keeps and need two test helpers.
- Unchanged from 2026-12-10: pi-acp's other non-model chunks that carry no `_meta` are rendered as agent output, the two Pi drops are keyed on the registry id `pi-acp`, and an extension failure that pi-acp tags as a notification with level `error` is dropped with the rest.
- Unchanged: a test-only build (`cargo nextest run -p warp`) reports `unused dependency embed_plist` for the `warp` manifest. It is a false positive of Cargo's `unused_dependencies` lint: the only user is the `warply` binary, which has `test = false`, so a test build never compiles it. `cargo build -p warp --all-targets` reports nothing.
- Unchanged, as last counted on 2026-12-13 and not recounted since: `clippy::collapsible_if` fires about 770 times across 274 files, because the edition-2024 port did not take `abea51cd1`'s let-chain collapse.
- Unchanged: `block v0.1.6` is reported by Cargo as rejected by a future Rust version.
- Unchanged warnings: `TerminalView::has_queued_command_in_flight` in `app/src/terminal/view.rs` is never used, because its one upstream caller is the read-only shared-session viewer, which this fork removed. The other 44 sites are 34 dead-code and unused-binding sites in `warp`, 1 in `ai`, 1 in `remote_server`, and the 8 `unsafe_op_in_unsafe_fn` in `warpui`. 20 of them are the unused bindings of one destructuring in `app/src/terminal/input/slash_commands/mod.rs`. There is also the linker note about the oversized `__eh_frame` section of the `warply` binary.
- Unchanged and not a defect: `script/install_cargo_binstall` lists one Windows and two Linux cargo-binstall archives with their SHA-256 pins. Nothing in this fork runs on those platforms.
- Unchanged: nextest reports `LEAK` when a test's stdout and stderr are still open 100 ms after the test process has exited, and counts such a test as passed. None was reported this cycle: neither nextest log has a `LEAK` line.
- Unchanged: `test_open_slash_command_clears_buffer_on_success` and `test_open_slash_command_expands_tilde` create `$TMPDIR/test_file.txt` and `~/warp_tilde_test_file.txt`, so two `warp` suites running at the same time on one machine make each other fail. Both passed in this cycle's single run.
- From the 2026-12-21 release, not a code gap: the release run of tag `v2026.12.21` (`50943125907`) was canceled by the repository owner about two minutes after the push, before a runner was assigned. No release exists for that tag; `v2026.12.24` carries its documentation and is the next release.

## Restored-Surface Scans

The three `AGENTS.md` scans, run as content deltas between `main` and a probe commit that holds this cycle's two documentation changes, with `git grep` under `bash` (ref and line number ignored): all three are identical to `main` (248, 7, and 16 hits). Both sides are commit objects, and the probe differs from `main` only under `docs/agents-wiki/`. The negative control holds: `v2026.12.05` against `main` reports `scan1: DELTA base=228 head=248`, and the 20 added lines are in `crates/warpui_core/src/core/ref_count_tests.rs`. The skill's literal `rg` commands give 254, 7, and 16, the same as on 2026-12-21. `rg` prints the same hits in a different order from one run to the next on this machine, so the outputs are compared as sorted sets, where they are identical.

This cycle adds no code and no `cfg(windows)` or `cfg(not(windows))` line.

## Verification

All cargo commands ran on Rust 1.100.1 with `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_INCREMENTAL=0`, and `--locked`, from a clean `target/`, in one pass; each cargo step ran under a guard that stops it below 1.5 GiB of free space, and the guard did not trip. The tree is `main` at `644bd63ad` (tree `00847e981`), on the merge branch. This cycle's commit adds only this document and one line to the README index, both under `docs/agents-wiki/`. The suite is the per-port sequence of the skill, with the full `warp` suite under `--no-fail-fast`:

| Step | Result | Time |
| --- | --- | --- |
| `cargo fmt -- --check` | passed | 5 s |
| `cargo metadata --locked` | passed | 1 s |
| `cargo check -p warp --all-targets` | passed | 63 s |
| `cargo check --workspace --all-targets` | passed | 50 s |
| nextest, the skill's focused filter | 162 passed | 79 s |
| nextest, full `warp` suite | 3285 passed, 3 skipped | 21 s |
| `cargo build -p warp --all-targets` | passed | 3 s |
| `script/lint_shellcheck` | passed | under 1 s |

Every step passed. The focused run's time includes the build of the test binaries. Neither nextest run reported a `FAIL`, `LEAK`, timeout, or signal.

On the same tree:

- `cargo build -p warp --all-targets --message-format short` — passed. No `unused_dependencies` warning in this build; the two test-only builds report the `embed_plist` one named under Known Gaps.
- `script/lint_shellcheck` — passed under ShellCheck 0.11.0 (empty output, exit 0).
- The warning site list is the same 45 as on 2026-12-21 in both checks, at the same positions: 35 in `app/`, 1 in `crates/ai`, 1 in `crates/remote_server`, and 8 `unsafe_op_in_unsafe_fn` in `warpui`. No step reported an error.
- `target/` was 6 GiB at the end (`du`). The data volume had about 48 GiB free when the suite began and 43 GiB at its end.

The integration tests were not run; they need the GUI harness, which cannot run in a headless session. This cycle changes no code.

## Tag

`v2026.12.24` on `main` via `merge/upstream-2026-12-24` merged with `--no-ff`; `cargo clean` runs after the push.
