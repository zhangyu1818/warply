# Upstream Master Audit — 2026-12-14

Incremental audit for `99c4ac1e2..upstream/master` (`2ceab37d5`, 5 commits). The previous audit is `upstream-master-audit-2026-12-13.md`.

## Summary

One commit in the range is ported, one is not applicable, and three are rejected. The port is a revert. Upstream withdrew the queued-prompts header hint that the 2026-12-13 audit ported from `99c4ac1e2`, and this fork follows. No behavior is added.

The upstream tip moved twice while the cycle was running. The range was `99c4ac1e2..4fe8cfccd` (2 commits) when the port started. A first re-check found `c319dcefc` and `e4b198b69`, and the check that precedes the merge found `2ceab37d5`. All three were reviewed before the merge. None changes the code tree.

Of the 14 paths the five commits touch, 4 exist in this fork: `app/src/terminal/view/queued_prompts_panel.rs` and `app/src/terminal/view/queued_prompts_tests.rs` from the revert, and `app/src/lib.rs` and `crates/warp_cli/src/lib.rs` from `c319dcefc`.

No commit in the range changes the lockfile, a manifest, or the toolchain. No commit is empty.

## Commit-by-Commit

### `8bf2b5547` Revert the expanded Enter hint for queued items (#17177) — adapted port (`a1ef00cf0`)

The commit reverts #17175, which is `99c4ac1e2`. This fork ported that commit on 2026-12-13 as `c472989dd`, so the revert applies here as well.

It is a pure revert: both files are byte for byte what they were at `99c4ac1e2^`. The queue header shows `↵ to send` again, and only when the composer is empty and the first row can be sent. `enter_hint` and `enter_can_target_queue` are gone, `should_show_enter_hint` is back, `render_header` takes a bool again, and the test accessor is `enter_hint_shown_for_test`. Enter and the Send now button behave as before.

Both paths exist here, and `git cherry-pick --no-commit` conflicted in both.

`queued_prompts_panel.rs` has two conflicts, in `enter_sends_queued_prompt` and in the hint predicate. Each is resolved as upstream's side without the conditions this fork never had: `&& self.can_send_prompt`, `&& !queue_model.is_dispatch_blocked(conv_id)`, and the locked-row test `.is_some_and(|row| !row.is_locked() && row.is_ready())`, which is `.is_some()` here.

One line merged on its own and still needed this fork's wording. `99c4ac1e2` removed the doc comment of `should_show_enter_hint`, so the revert found nothing on this side to conflict with and restored upstream's text, "(not the locked initial cloud-mode prompt)". This fork has no locked rows. Its comment before `c472989dd` ended "and the queue has a head row.", and that is restored.

The resolved file is byte-identical to the panel file before `c472989dd` (blob `522c32ba3`). That is the expected result, not a shortcut: no other commit of `main` has touched the file since. It was checked before the port, by comparing the content delta of `c472989dd^..main` with the panel diff of `c472989dd`.

`queued_prompts_tests.rs`. The revert restores the two tests that `99c4ac1e2` edited. This fork received them with the port of that commit, taken from the post-image of `5a35550d3`, so they return to their `5a35550d3` form with the adaptations the forward port made:

- `set_can_send_prompt` does not exist here. The first test drops upstream's two segments for it and keeps the other two: by default the button is enabled and the hint shows; with a draft the hint hides and the button stays enabled. Upstream's name, `can_send_prompt_gates_buttons_and_hint_while_nonempty_input_gates_only_the_hint`, describes both behaviors, so the test is named `nonempty_input_gates_only_the_hint` and keeps the second sentence of upstream's comment.
- No `FeatureFlag::QueueSlashCommand.override_enabled(true)`.
- The second test keeps its fork name, `enter_hint_hidden_during_inline_edit`, since the locked initial cloud-mode head is not in this fork. Its three assertions return to `enter_hint_shown_for_test`.

Against upstream's post-commit file, the two tests differ in those lines only.

The file had two conflicts. The first is in the first test, where the upstream side holds the two `set_can_send_prompt` segments and the comment of the draft segment. The comment is kept and the segments are dropped.

The second conflict is an artifact of alignment. This fork's file ends after the second test and upstream's file goes on. Git placed what follows that point in upstream's file on the upstream side, as additions at the end of the fork's file: the locked-head segment of the second test, then three tests from other commits, `multi_cycle_queue_keeps_each_rows_attachments_independent` (`19018bf4a`) and `finish_reason_is_scoped_to_the_finished_conversation` and `finished_receiving_output_drains_queue_when_sibling_block_masks_turn_end` (`53e6cd193`). The revert's last hunk is the second test's last assertion (`@@ -1818,7 +1822,7 @@`), so none of that is part of the commit. The block was resolved to the fork's side.

The module doc and the imports stay as they are: the helper `build_panel_with_active_conversation` and both tests remain.

### `4fe8cfccd` Refresh APT indexes before installing agent-dev dependencies (#17160) — not applicable

The commit adds `apt-get update` before `./script/linux/install_test_deps` in `docker/agent-dev/Dockerfile`, the Ubuntu agent development image. It follows up on `7ffa6b330`, which the 2026-12-12 audit recorded as not applicable. `docker/` was removed with the Linux and Windows build-support paths, and `script/linux/` is not in this fork either.

### `c319dcefc` Publish guarded GitHub-signed rewrites of Factory PR stacks (#17165) — rejected

The verified-commit publisher of the agent SDK gets a `--rewrite-stack` mode. It signs each prepared layer of a Factory pull request stack on its new parent and moves the affected refs in one GitHub update.

Four of the six paths are fork-absent: `app/src/ai/agent_sdk/verified_commit.rs`, the new `verified_commit/stack.rs` and `verified_commit/stack_tests.rs` under it, and `crates/warp_cli/src/lib_tests.rs`.

The two fork-present paths are edited only inside a command this fork never carried:

- In `crates/warp_cli/src/lib.rs` the hunk sits in the `PublishVerifiedCommit` variant. Its `message_file` becomes optional and it gains `rewrite_stack`. This fork's `Command` is `Worker`, `DumpSettingsSchema`, and `Completions`.
- In `app/src/lib.rs` the hunk is the match arm of that variant, which calls `ai::agent_sdk::verified_commit::run` and now `rewrite_stack` as well.

None of `PublishVerifiedCommit`, `verified_commit`, `publish-verified-commit`, `rewrite_stack`, and `merge_pr` occurs in the code of this fork. The commit is from the same family as `ffc929571`, `e73fab48c`, and `0f2224c2b`, rejected on 2026-12-11 and 2026-12-12.

### `e4b198b69` Diagnose signed GitHub publication failures and trim merge uploads (#17183) — rejected

The same publisher reports which GitHub operation failed, with its HTTP status, and stops re-uploading files that a merge publication already put on the pull request's base. All five paths are under `app/src/ai/agent_sdk/verified_commit/`, which is removed.

### `2ceab37d5` Refresh sourced headers on OAuth Streamable HTTP MCP connections (#17184) — rejected

The app-managed MCP client refreshes, on every request of an OAuth Streamable HTTP connection, the headers it sources dynamically, such as the staging `Proxy-Authorization` token. They had been frozen at startup.

All three paths are under `crates/mcp/`, which is removed. In this fork the ACP agent process configures and runs MCP servers. Of the names the commit works with, `RefreshableHeaderClient`, `refreshable_headers`, `determine_transport`, and `StreamableHttpClientTransport` do not occur here. Its `spawn_server` is a method of that crate; the one in this fork belongs to `crates/http_server`.

## Queued-Prompts Test Coverage

The second conflict led to a count. This fork carries 11 of the 40 tests of upstream's `queued_prompts_tests.rs`. Nine have upstream's names. Two came with the port of `99c4ac1e2` on 2026-12-13 and carry fork names, because each had a segment removed with the surface it tested. The other 29 were never carried. Most were left behind when the queued-prompts stack was applied on 2026-08-12. The rest belong to five commits outside that stack, `27ff15b50`, `a572a2d9d`, `098c307c7`, `9e1055004`, and `07c5e048d`, each of which the wiki records elsewhere.

The 2026-08-12 re-audit records that port as keeping "the final upstream local queue model and tests as its source baseline". The test file does not bear that out. The 2026-12-13 audit noted it for the two tests of `5a35550d3`.

None of the 29 was ported this cycle. What was checked is what each one calls. Every function, method, and type name in the test bodies was looked up in the code of `app/` and `crates/`. That is a coarse test: it does not show that a test compiles or passes here, and it does not look at enum variants or fields.

- 17 of the 29 call code that is not in this fork. They exercise cloud mode and its setup, ambient agents, shared sessions, and Teams, and come from `6fe675601`, `fb8d00b07`, `a572a2d9d`, `27ff15b50`, and `1aa03f9c8`.
- One more, `copying_locked_initial_cloud_mode_prompt_copies_full_prompt_to_clipboard` (`9e1055004`), tests the locked initial cloud-mode prompt, which is removed here.
- 11 call nothing that is absent except two test helpers: `query_with_attachments`, a helper of upstream's test file, and `insert_dummy_streaming_ai_block`, a `TerminalView` test helper that upstream keeps in `app/src/terminal/view.rs`. This fork has the neighboring `insert_dummy_ai_block` and not that one.

Of the 11, nine test behavior this fork keeps: the drain of edited command rows and the Send now action (`e367c9de8`), LRC row edits (`2d8587373`), prompt attachments (`19018bf4a`), and the per-conversation drain when a sibling block masks the turn end (`53e6cd193`). The other two belong to commits the wiki records elsewhere: `098c307c7` (`/compact-and`, not applicable on 2026-07-04) and `07c5e048d` (Interrupt and Steer prompting, rejected on 2026-10-23).

Open. Porting the nine means copying them and their helpers from upstream's post-image, adapting them as the tests of `5a35550d3` were adapted, and running them. Whether they pass on this fork's code is not known. That is also the way to find out whether the fixes they cover are present in behavior and not only in name.

## Known Gaps

- `set_edit_buffer_text_for_test` on `QueuedPromptsPanelView` is never used. It is a test helper for the panel tests of `5a35550d3`. This fork carries two of those tests since 2026-12-13, and neither calls it.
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

## Restored-Surface Scans

The three `AGENTS.md` scans, run as content deltas between `main` and this cycle's code tree (`a1ef00cf0`) with `git grep` under `bash` (ref and line number ignored): all three are identical to `main` (248, 7, and 16 hits). Both sides are commit objects. The negative control holds: `v2026.12.05` against `main` reports `scan1: DELTA base=228 head=248`. The skill's literal `rg` commands give 254, 7, and 16, the same as on 2026-12-13.

No hunk of this cycle adds a `cfg(windows)` or `cfg(not(windows))` line.

## Verification

All cargo commands ran on Rust 1.100.1 with `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_INCREMENTAL=0`, and `--locked`, from a clean `target/`. The suite is the per-port sequence of the skill, with the `queued_prompts` tests added: fmt, `cargo metadata --locked`, `cargo check -p warp --all-targets`, `cargo check --workspace --all-targets`, the nextest suite of `test(queued_prompts)`, the skill's focused suite, the full `warp` suite with `--no-fail-fast`, `cargo build -p warp --all-targets`, and `script/lint_shellcheck`. It is the tree of the only code commit of the cycle. The commits after it change `docs/` only.

| Port | check `-p warp` | check workspace | `queued_prompts` | focused | `warp` full | build |
| --- | --- | --- | --- | --- | --- | --- |
| `8bf2b5547` | 67 s | 50 s | 11 | 162 | 3283 | 3 s |

Every step passed. The full-suite count is passed tests; the run also skips 3. The `queued_prompts` step took 84 s with the test-binary build, the focused suite 3 s, and the full suite 21 s. `cargo fmt -- --check` took 5 s.

On the same tree:

- `cargo build -p warp --all-targets --message-format short` — passed. No `unused_dependencies` warning in this build.
- `script/lint_shellcheck` — passed under ShellCheck 0.11.0.
- The warning site list is the same 45 as on 2026-12-13, in both checks: 35 in `app/`, 1 in `crates/ai`, 1 in `crates/remote_server`, and 8 `unsafe_op_in_unsafe_fn` in `warpui`.
- The full suite reported no `FAIL`, `LEAK`, timeout, or signal.
- `target/` was 5.1 GiB at the end. The data volume had 2.2 GiB free when the cycle began, less than the suite needs, and 51 GiB when the suite started. This session removed no file for that.

No step reported an error. The integration tests were not run; they need the GUI harness, which cannot run in a headless session. This cycle does not touch them.

## Tag

`v2026.12.14` on `main` via `merge/upstream-2026-12-14` merged with `--no-ff`; `cargo clean` runs after the push.
