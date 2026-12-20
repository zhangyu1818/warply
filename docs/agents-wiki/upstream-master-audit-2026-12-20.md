# Upstream Master Audit — 2026-12-20

Incremental audit for `ee0a27286..upstream/master` (`ba9667492`, 1 commit). The previous audit is `upstream-master-audit-2026-12-19.md`.

## Summary

Zero-port cycle. The one new commit adds a CI trust policy for upstream's own GitHub organization, so nothing is ported and no code changes.

- `ba9667492` adds `.github/chainguard/agent-mode-evals-read.sts.yaml`, an Octo STS trust policy. It lets six workflows of upstream's `warpdotdev/agent-mode-evals` repository mint a read-only token for the repository that holds the file. This fork has no `.github/chainguard/`, its three `.github/` files are fork-owned and use no token federation, and nothing here runs the workflows the policy is written for.

Of the one path the commit touches, 0 exist in this fork. The path is under `.github/`. The commit changes no manifest, lockfile, toolchain, application code, or workflow, and it is not empty.

The upstream tip was `ba9667492` when the cycle began, when the suite ran, and when it was checked before this document was committed.

## Commit-by-Commit

### `ba9667492` Add Octo STS policy for agent-mode-evals (warp-internal read) (#16740) — not applicable

The commit adds one new file of six lines and changes nothing else.

What the file says. Its `issuer` is the GitHub Actions OIDC issuer. Its `subject_pattern` is `repo:warpdotdev/agent-mode-evals:.*`. Its `claim_pattern` accepts only a `job_workflow_ref` naming one of six workflow files of that repository: `ci`, `passive-code-diff-evals`, `run-request-replay-evals`, `swe-bench`, `swe-bench-single-test`, and `warp-bench`. The permission it grants is `contents: read`.

How such a file is used. Octo STS is a GitHub App that exchanges a workload's OIDC token for a short-lived token. A trust policy is checked into `.github/chainguard/<name>.sts.yaml` of the repository the token gives access to, and Octo STS typically reads it from that repository's default branch. When a workflow calls the App with `scope: <owner>/<repo>` and `identity: <name>`, the App loads that file, matches `subject_pattern` and `claim_pattern` against the whole values of the calling job's OIDC token, and if they match returns a token with the permissions in the policy. Upstream's own release workflow uses it this way: `.github/workflows/create_release.yml` mints with `scope: warpdotdev/warp` and `identity: release-changelog`, which is upstream's `.github/chainguard/release-changelog.sts.yaml`. A trust policy is therefore a grant that the holder's file makes to the callers it names.

Why upstream added it. The pull request says the CI of `warpdotdev/agent-mode-evals` used the deploy key `WARP_MACHINE_USER_SSH_PRIVATE_KEY`, which no longer exists, so its workflows failed with `Permission denied (publickey)`. They need read access to `warpdotdev/warp-internal`, the repository they check out for `prepare_environment` and clone into their evaluation images. The policy is synced into that repository. The change that uses the token is in `agent-mode-evals` itself: "The consuming PR in agent-mode-evals can't mint a token until this policy merges."

What exists here. `.github/chainguard/` was never in this fork: no commit on `main` and none on any `origin/*` ref touches it. This fork's `.github/` holds three files, `.github/actions/prepare_environment/action.yml` (last touched by `559e256f2`), `.github/workflows/ci.yml`, and `.github/workflows/create_release.yml` (both last touched by `934540868`). None of the three calls `octo-sts/action`, requests `id-token: write`, or exchanges a token. The release workflow signs with the `WARPLY_*` repository secrets and publishes with the run's own `github.token`.

`octo-sts`, `chainguard`, `sts.yaml`, `agent-mode-evals`, `agent_mode_evals`, `llm_judge`, `WARP_MACHINE_USER_SSH_PRIVATE_KEY`, `job_workflow_ref`, `subject_pattern`, `claim_pattern`, and `token.actions.githubusercontent.com` have no occurrence in the fork outside `docs/agents-wiki/`, at `main` and at the baseline `19659d12`. Two looser searches hit and are unrelated to this commit: `warp-internal` has 40 occurrences outside the wiki, which are 15 links to upstream's internal repository in comments, tests, and two saved workflows, 18 fixture paths and comments that use that repository's name as an example, and 7 SQLite test fixtures; `swe-bench` has one, a comment in `.dockerignore` that excludes the `warp-server/` checkout.

The earlier commits of this CI work were each recorded as not applicable: `1ed604025` and `65229eb52` (2026-10-28), `365e3c8b7` and `e7bb41fc4` (2026-11-04), and `eba011405` (2026-11-05). `1ed604025` is the same kind of commit, a policy file alone.

Not applicable, and not to be added by rote with other CI changes. The file is a grant, not a setting that some workflow of this fork reads. In this fork it would let no fork workflow do anything, and whether the Octo STS App is installed on the account that owns this repository was not determined. Nothing in the commit reduces to a retained local utility.

`git log --all -- .github/chainguard` also lists `1795c781c`. It is the pull request's head commit before the squash, it is reachable only from `upstream/harry/agent-mode-evals-octo-sts`, it is not on upstream `master`, and its file is the same blob. The audited unit is `ba9667492`.

## Known Gaps

The code tree is the one verified on 2026-12-19, so every gap recorded in that audit still applies. No gap was added or closed this cycle.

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
- Unchanged: nextest reports `LEAK` when a test's stdout and stderr are still open 100 ms after the test process has exited, and counts such a test as passed. One was reported this cycle, in the first full run: `editor::view::model::buffer::undo::tests::test_undo_stack_capacity`. It passed there in 0.218 s, and in 0.017 s in a second full run that reported none.
- Unchanged: `test_open_slash_command_clears_buffer_on_success` and `test_open_slash_command_expands_tilde` create `$TMPDIR/test_file.txt` and `~/warp_tilde_test_file.txt`, so two `warp` suites running at the same time on one machine make each other fail. Neither fails in a single-suite run.

## Restored-Surface Scans

The three `AGENTS.md` scans, run as content deltas between `main` and a probe commit that holds this cycle's two documentation changes, with `git grep` under `bash` (ref and line number ignored): all three are identical to `main` (248, 7, and 16 hits). Both sides are commit objects, and the probe differs from `main` only under `docs/agents-wiki/`. The negative control holds: `v2026.12.05` against `main` reports `scan1: DELTA base=228 head=248`, and the 20 added lines are in `crates/warpui_core/src/core/ref_count_tests.rs`. The skill's literal `rg` commands give 254, 7, and 16, the same as on 2026-12-19. `rg` prints the same hits in a different order from one run to the next on this machine, so the outputs are compared as sorted sets, where they are identical.

This cycle adds no code and no `cfg(windows)` or `cfg(not(windows))` line.

## Verification

All cargo commands ran on Rust 1.100.1 with `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_INCREMENTAL=0`, and `--locked`, from a clean `target/`, in one pass. The tree is `main` at `580e90c2c` (tree `1a4762889`), clean when the suite began. This cycle's commit adds only this document and one line to the README index, both under `docs/agents-wiki/`. The suite is the per-port sequence of the skill, with the full `warp` suite under `--no-fail-fast`:

| Step | Result | Time |
| --- | --- | --- |
| `cargo fmt -- --check` | passed | 5 s |
| `cargo metadata --locked` | passed | 1 s |
| `cargo check -p warp --all-targets` | passed | 60 s |
| `cargo check --workspace --all-targets` | passed | 47 s |
| nextest, the skill's focused filter | 162 passed | 78 s |
| nextest, full `warp` suite | 3285 passed (1 leaky), 3 skipped | 23 s |
| `cargo build -p warp --all-targets` | passed | 4 s |
| `script/lint_shellcheck` | passed | 1 s |

Every step passed. The focused run's time includes the build of the test binaries. The leaky test is the one named under Known Gaps, and it is counted as passed. A second full run on the same built tree, to see whether the report recurs, gave 3285 passed and 3 skipped in 19 s and reported none.

On the same tree:

- `cargo build -p warp --all-targets --message-format short` — passed. No `unused_dependencies` warning in this build; the two test-only builds report the `embed_plist` one named under Known Gaps.
- `script/lint_shellcheck` — passed under ShellCheck 0.11.0 (empty output, exit 0).
- The warning site list is the same 45 as on 2026-12-19 in both checks, at the same positions: 35 in `app/`, 1 in `crates/ai`, 1 in `crates/remote_server`, and 8 `unsafe_op_in_unsafe_fn` in `warpui`. No step reported an error.
- The full suite and the focused run reported no `FAIL`, timeout, or signal.
- `target/` was 5.2 GiB at the end (`du -sh`). The data volume had about 84 GiB free when the suite began and 79 GiB at its end.

The integration tests were not run; they need the GUI harness, which cannot run in a headless session. This cycle changes no code.

## Tag

`v2026.12.20` on `main` via `merge/upstream-2026-12-20` merged with `--no-ff`; `cargo clean` runs after the push.
