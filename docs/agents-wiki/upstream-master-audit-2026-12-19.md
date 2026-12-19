# Upstream Master Audit — 2026-12-19

Incremental audit for `6d363ca25..upstream/master` (`ee0a27286`, 1 commit). The previous audit is `upstream-master-audit-2026-12-18.md`.

## Summary

Zero-port cycle. The one new commit changes a command that this fork has never had, so nothing is ported and no code changes.

- `ee0a27286` adds an `--allow-reauthor` opt-in to `publish-verified-commit --rewrite-stack`. The stack publisher that the mode runs, and the managed GitHub credential store it reads a token from, are in code that was removed at the baseline. Of its five paths, two exist in this fork, and both are edited only inside that command.

Of the five paths the commit touches, 2 exist in this fork and 3 do not. Three are under `app/src/`, 2 of them in the removed `app/src/ai/agent_sdk/`. Two are under `crates/warp_cli/`. The commit changes no manifest, lockfile, toolchain, script, or workflow, and it is not empty.

For each of the 2 fork-present paths, no line that the patch removes is in the fork's file, and the patch does not apply.

The upstream tip was `ee0a27286` when the cycle began, when the suite ran, and when it was re-checked before the merge.

## Commit-by-Commit

### `ee0a27286` [REMOTE-3931] Add --allow-reauthor opt-in flag to publish-verified-commit --rewrite-stack (#17238) — rejected

`publish-verified-commit` publishes GitHub-signed replacement commits for a pull request from a Factory agent's hosted run. `34b0d1904` added the command (rejected on 2026-12-10), `c319dcefc` gave it the `--rewrite-stack` mode and the stack publisher in `app/src/ai/agent_sdk/verified_commit/stack.rs` (rejected on 2026-12-14), and `592f7af1c`, `ba34fe657`, and `64d2f7502` extended that mode (rejected on 2026-12-17). The commit adds one opt-in argument to it.

What the flag changes. Without it, the rewrite stops before signing when an original commit of the stack was authored by a human or is unverified, unless it is a proven merged base ancestor that is being dropped. With it, `verified_layer_author` still checks that the original commit IDs match the local plan but skips the author check and returns no bot address. The check that all stack commits have the same bot author is skipped as well. In its place, `publish` requires that every replacement commit it creates is authored by one GitHub installation bot for the whole stack, an address ending in `[bot]@users.noreply.github.com` (`BOT_AUTHOR_EMAIL_SUFFIX`), which it records in `signing_bot` after the first commit. The argument requires `--rewrite-stack` and conflicts with `--message-file`, `--base`, and `--merge-pr`. The pull request's description gives the purpose: a Factory agent can rewrite in place a PR that contains human-authored or unverified commits, once the requester has confirmed, instead of opening a replacement PR that discards the review threads.

Where it runs. `rewrite_stack` begins with `existing_publish_token`, which upstream keeps in `app/src/ai/agent_sdk/driver/git_credentials/restricted.rs`. It refuses unless `WARP_GITHUB_CREDENTIAL_MODE` is `restricted_installation` ("Verified publication requires a restricted hosted GitHub run") and reads the token from the managed GitHub store. The command belongs to a hosted run with managed credentials.

Paths. Three are fork-absent: `app/src/ai/agent_sdk/verified_commit/stack.rs`, `stack_tests.rs` beside it, and `crates/warp_cli/src/lib_tests.rs`.

The other two exist: `app/src/lib.rs` and `crates/warp_cli/src/lib.rs`. In `crates/warp_cli/src/lib.rs` the hunk is inside `pub enum Command`, where it adds the `allow_reauthor` field to the `PublishVerifiedCommit` variant after the `rewrite_stack` field whose doc comment it rewords. In `app/src/lib.rs` the hunk is the `PublishVerifiedCommit { .. }` arm of `run`, which now passes the flag to `ai::agent_sdk::verified_commit::rewrite_stack`. This fork's `Command` has three variants, `Worker`, `DumpSettingsSchema`, and `Completions`, and `run` dispatches only those. The fork's `crates/warp_cli/src/lib.rs` is 254 lines where upstream's is 872.

`PublishVerifiedCommit`, `publish_verified_commit`, `rewrite_stack`, `allow_reauthor`, `allow-reauthor`, `verified_commit`, `merge_pr`, `message_file`, `Co-authored-by`, `installation bot`, `existing_publish_token`, `BOT_AUTHOR_EMAIL_SUFFIX`, `verified_layer_author`, and `TargetSnapshot` have no occurrence in the fork's code at `main` or at the baseline `19659d12`. None of the 5 lines the two patches remove is in the fork's files, none of the 15 lines they add is there, and `git apply --check` fails for both (`app/src/lib.rs:827`, `crates/warp_cli/src/lib.rs:695`).

Tests. The commit adds `allows_reauthoring_human_and_unsigned_commits_across_stack_when_opted_in` and `allow_reauthor_still_requires_bot_signed_replacements_and_matching_commit_set` to `stack_tests.rs`. It extends `publish_verified_commit_exposes_a_separate_rewrite_mode` in `lib_tests.rs` with the new flag's help line, its acceptance beside `--rewrite-stack`, and the errors clap gives for it without `--rewrite-stack` (`MissingRequiredArgument`) and beside `--message-file` (`ArgumentConflict`). Both files are fork-absent.

Nothing in the commit reduces to a retained local utility. It is one argument of a command that has no counterpart here: this fork has no hosted run, no managed GitHub credential store, and no verified-commit publisher. Its one path that is aware of a git identity is the local code-review dialog (`app/src/code_review/git_dialog/mod.rs`), which the commit does not touch. The commit does not classify the session updates of an adapter, so the rule that made `112103428` and `9e57f4f6a` port candidates (2026-12-10) does not reach it.

## Known Gaps

The code tree is the one verified on 2026-12-18, so every gap recorded in that audit still applies. No gap was added or closed this cycle.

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
- Unchanged: nextest reports `LEAK` when a test's stdout and stderr are still open 100 ms after the test process has exited, and counts such a test as passed. None was reported this cycle.
- Unchanged: `test_open_slash_command_clears_buffer_on_success` and `test_open_slash_command_expands_tilde` create `$TMPDIR/test_file.txt` and `~/warp_tilde_test_file.txt`, so two `warp` suites running at the same time on one machine make each other fail. Neither fails in a single-suite run.

## Restored-Surface Scans

The three `AGENTS.md` scans, run as content deltas between `main` and a probe commit that holds this cycle's two documentation changes, with `git grep` under `bash` (ref and line number ignored): all three are identical to `main` (248, 7, and 16 hits). Both sides are commit objects, and the probe differs from `main` only under `docs/agents-wiki/`. The negative control holds: `v2026.12.05` against `main` reports `scan1: DELTA base=228 head=248`. The skill's literal `rg` commands give 254, 7, and 16, the same as on 2026-12-18.

This cycle adds no code and no `cfg(windows)` or `cfg(not(windows))` line.

## Verification

All cargo commands ran on Rust 1.100.1 with `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_INCREMENTAL=0`, and `--locked`, from a clean `target/`. The tree is `main` at `1a882ddbf` (tree `361dc0705`), which this cycle does not change: its only commit adds this document and one line to the README index. The suite is the per-port sequence of the skill, with the full `warp` suite under `--no-fail-fast`:

| Step | Result | Time |
| --- | --- | --- |
| `cargo fmt -- --check` | passed | 6 s |
| `cargo metadata --locked` | passed | under 1 s |
| `cargo check -p warp --all-targets` | passed | 66 s |
| `cargo check --workspace --all-targets` | passed | 49 s |
| nextest, the skill's focused filter | 162 passed | 81 s |
| nextest, full `warp` suite | 3285 passed, 3 skipped | 21 s |
| `cargo build -p warp --all-targets` | passed | 3 s |
| `script/lint_shellcheck` | passed | under 1 s |

Every step passed. The focused run's time includes the build of the test binaries.

A first run of the suite, earlier this cycle, was stopped by design and is not the run recorded above. The data volume had about 5 GiB free, so the sequence was split into two halves with a `cargo clean` between them. The first half passed (fmt, metadata, and the two checks; 85 s and 60 s). The second half was killed by a free-space guard 146 s into the build of the test binaries, with 1.5 GiB left and the build unfinished, so the full suite and the package build were skipped. After space was freed, the whole sequence ran in one pass from a clean `target/` on the same tree.

On the same tree:

- `cargo build -p warp --all-targets --message-format short` — passed. No `unused_dependencies` warning in this build; the two test-only builds report the `embed_plist` one named under Known Gaps.
- `script/lint_shellcheck` — passed under ShellCheck 0.11.0 (empty output, exit 0).
- The warning site list is the same 45 as on 2026-12-18 in both checks, at the same positions: 35 in `app/`, 1 in `crates/ai`, 1 in `crates/remote_server`, and 8 `unsafe_op_in_unsafe_fn` in `warpui`. No step reported an error.
- The full suite and the focused run reported no `FAIL`, `LEAK`, timeout, or signal.
- `target/` was 6 GiB at the end and `cargo clean` removed 5.1 GiB (18,484 files). The data volume had 98 GiB free when the suite began, 93 GiB at its end, and 97 GiB right after the clean.

The integration tests were not run; they need the GUI harness, which cannot run in a headless session. This cycle changes no code.

## Tag

`v2026.12.19` on `main` via `merge/upstream-2026-12-19` merged with `--no-ff`; `cargo clean` runs after the push.
