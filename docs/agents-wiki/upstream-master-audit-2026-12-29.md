# Upstream Master Audit — 2026-12-29

Incremental audit for `1ee63fe18..upstream/master` (`37ef90c8f`, 5 commits). The previous audit is `upstream-master-audit-2026-12-26.md`.

## Summary

Five commits, no ports: four are rejected and one is not applicable. Every one of them edits a surface this fork does not carry. Four commits live in the removed agent SDK (`app/src/ai/agent_sdk/`), three of those in its Antigravity harness, and one fixes the text layout of the winit backend that Warp on Web renders with.

- Rejected `3bc12e761`: the agent SDK driver's setup and assignment commands keep redacted output and explain a shell exit.
- Not applicable `7df5de9ae`: the `⌘` icon baseline on Warp on Web, fixed in the winit and cosmic-text text layout.
- Rejected `2020812d8`: the built-in computer-use MCP server for the Antigravity ACP harness.
- Rejected `7b0c49c11`: BYO gateway launch configuration for the Antigravity ACP harness.
- Rejected `37ef90c8f`: cumulative Antigravity usage snapshots uploaded to warp-server.

Of the 33 distinct paths the range touches, none existed in this fork before the cycle: 23 are under `app/src/ai/agent_sdk/` (eleven files of its driver and twelve of its harness directory, the ACP client of the agent SDK, whose Antigravity part `52ab0f625` was rejected on 2026-12-21), 7 are under `crates/warp_harness_usage/`, and 3 are the winit and cosmic-text files of `crates/warpui/src/windowing/winit/`. The code tree of this cycle is that of `v2026.12.26` (`7b94abb61`), unchanged.

One check went beyond the paths, because the merge guide asks for it when upstream's harness changes how it reads one adapter's session updates: `37ef90c8f` reads `usage_update` and `config_option_update` notifications of `antigravity acp`, an adapter in the public registry this fork loads. Neither is a rendering change upstream, and this fork's client handles both already, in the sense that neither produces model output; the result and one pre-existing behaviour of this fork's client are in that section and under Known Gaps.

The upstream tip was `37ef90c8f` when the cycle began and when the suite ran; it was checked again before this document was committed.

## Commit-by-Commit

### `3bc12e761` Include redacted command output and shell-exit guidance in SetupCommandExitedShell (#17249) — rejected

What it does. When a setup or assignment command makes the persistent setup shell of an agent run exit, the errors `SetupCommandExitedShell` and `AssignmentCommandExitedShell` dropped the command's terminal output and did not say why the shell exited. The driver's terminal now captures bounded output from the failing command's output grid when the shell exits, redacts secrets in it, keeps it across fail-fast follow-up commands, and the error text explains that a command running `exit` or failing under `set -e` terminates the persistent setup shell.

Runtime owner. `AgentDriver`, `AgentDriverError`, `PrepareEnvironmentError`, and `server::telemetry::secret_redaction` of the agent SDK: the environment a hosted agent run is prepared in. This fork removed the agent SDK at its baseline. An ACP agent here is started from the user's `AcpAgentLaunch` configuration; no setup or assignment command exists.

Paths. 8, all absent here: `driver.rs`, `environment.rs`, `error_classification.rs`, `terminal.rs`, and their four test files. `SetupCommandExitedShell`, `AssignmentCommandExitedShell`, and `error_classification` occur nowhere in the code of this fork (`agent_sdk` occurs in the wiki only).

Not separable. The capture reads `block.output_grid().contents_to_string(..)` from a terminal block, and this fork has that method, but the function around it, the two error variants it fills, and every caller are the driver's. Upstream adds no code outside the eight files.

### `7df5de9ae` Fix macOS command icon baseline alignment on Warp on Web (APP-6844) (#17315) — not applicable

What it does. On Warp on Web, `Roboto-Regular` has no glyphs for `⌘` and `⇧`, so cosmic-text falls back to `NotoSansSymbols2`, whose larger descent moved every line containing such a glyph up by about an eighth of the font size. The winit `TextLayoutSystem` now records the requested font's ascent and descent for each style run while it builds the attribute list, and `create_line` takes their maximum for the line instead of cosmic-text's fallback-inclusive `layout_line.max_ascent` and `max_descent`. A regression test, `test_fallback_font_does_not_shift_line_baseline`, is added.

Runtime owner. `crates/warpui/src/windowing/winit/fonts.rs` and `fonts/text_layout.rs`: the winit and cosmic-text backend that Warp on Web and the Linux and Windows clients render with. This fork has neither the directory nor a cosmic-text dependency; `build_attrs_list`, `create_line`, and `cosmic_text` occur nowhere in its code. Its macOS backend lays text out with CoreText in `crates/warpui/src/platform/mac/text_layout.rs`.

Paths. 3, all absent here, including the new `text_layout_tests.rs`.

Relation to this fork. The macOS backend fills a line's `ascent` and `descent` from CoreText's typographic bounds of the whole line, fallback runs included, which is the shape of the code upstream fixed. It is a different implementation, and the fonts of the report are the WASM bundle's. Whether a fallback glyph shifts a baseline on macOS was not measured; it is under Known Gaps. Upstream's change cannot be applied to the CoreText path: it reads the requested font's tables through cosmic-text's font database.

### `2020812d8` Enable computer-use MCP for Antigravity harness (#17313) — rejected

What it does. `mcp_startup.rs` of the agent SDK driver now starts the built-in `warp-computer-use` stdio MCP server for Antigravity runs, mapping the harness to the `anthropic` model family so the smaller screenshot limits apply, as Pi does for Gemini models.

Runtime owner. The agent SDK's MCP startup: Warp starts an MCP server for a hosted agent run and registers it with the harness over ACP. In this fork MCP servers belong to the ACP agent process and the app starts none (`crates/mcp` is removed; `mcp_startup`, `ComputerUseModelFamily`, and `computer-use-mcp` occur nowhere in its code). The `computer_use` crate this fork keeps is the macOS actor behind the ACP host actions `use_computer` and `request_computer_use`, called from `app/src/ai/blocklist/action_model/execute/`; it has no MCP server.

Paths. 2, both absent here.

### `7b0c49c11` Wire Antigravity custom gateway launch configuration (#17314) — rejected

What it does. For an Antigravity run that arrives with a BYO gateway, the agent SDK's `antigravity` harness writes `{"modelProvider": "gateway"}` to `~/.gemini/antigravity-cli/settings.json`, exports `AGY_LLM_GATEWAY_URL`, `AGY_LLM_GATEWAY_API_KEY`, `AGY_LLM_GATEWAY_WIRE_PROTOCOL`, and `AGY_LLM_GATEWAY_MODELS`, and rejects the two gateway protocols Antigravity cannot speak; `AcpHarness::gateway_config` routes `Harness::Antigravity` to it.

Runtime owner. The agent SDK's ACP harness runner (added upstream by `52ab0f625`, rejected on 2026-12-21) and the gateway configuration that warp-server delivers with the task, which the description names as its companion change. This fork's Antigravity surface is the third-party CLI-agent recognition ported on 2026-10-16: `CLIAgent::Antigravity` in `app/src/terminal/`, its session listener, color, and icon. Its ACP client takes the agent's command, arguments, and environment from the user's `AcpAgentLaunch` configuration and writes no Antigravity settings file. The two earlier commits of the gateway lineage, `73222f58f` and `54f0b8580`, were rejected on 2026-12-09 and 2026-12-15.

Paths. 4, all absent here. `gateway_config`, `GatewayProtocol`, `AGY_LLM_GATEWAY`, `prepare_antigravity_settings`, and `AcpHarness` occur nowhere in the code of this fork.

### `37ef90c8f` Emit cumulative Antigravity ACP usage snapshots (#17258) — rejected

What it does. Upstream's hand-written ACP protocol gains fields on `SessionUpdate::UsageUpdate` (`used`, `size`, `_meta`) and a `ConfigOptionUpdate` variant. The turn driver tracks the active model from `session/new`, `session/set_config_option`, and `config_option_update`, and feeds `_meta.antigravity.turnUsage` of each `usage_update` into a new `AntigravityUsageAccumulator` of `crates/warp_harness_usage`. On `PostTurn` and `Final` save points the runner attaches the cumulative usage to the persistence upload through `HarnessPersistence` and `UsageReporter`.

Runtime owner. Usage capture for warp-server: the consumer is `UsageReporter`, the payload the `ANTIGRAVITY` usage envelope with `execution_id` and `capture_sequence`. `crates/warp_harness_usage` does not exist in this fork; its earlier commits `5558ba14f` and `26bb182c6` were rejected on 2026-11-14 and 2026-12-12, and `HarnessPersistence` and `UsageReporter` occur in this wiki only.

Session-update classification. `antigravity-acp` is in the public registry this fork loads (version 1.6.2 on 2026-12-29), so the notifications this commit reads do reach this fork's own client, and the merge guide asks for this check in that case.

- `config_option_update` is a variant of the typed `agent-client-protocol` 0.11.1 that this fork's client is built on, and `map_session_update` in `app/src/ai/acp/mapping.rs` already turns it into `AcpEvent::ConfigOptionsUpdated`. Upstream's mapper returns no event for it, before and after this commit.
- `usage_update` produced no event upstream before the commit and produces none after; the commit only reads its data for the usage report. Nothing of it is a rendering change to carry over.
- This fork's client parses notifications with the typed crate rather than a hand-written protocol. `UsageUpdate` is a variant of that crate only behind its `unstable_session_usage` feature, which this fork does not enable, so an `usage_update` notification fails to parse there. What the crate then does is recorded under Known Gaps; it is the client's own behaviour and predates this cycle.

Paths. 17, all absent here: 10 under `app/src/ai/agent_sdk/driver/harness/` and 7 under `crates/warp_harness_usage/`.

## Known Gaps

New in this cycle, both pre-existing and neither introduced by a port:

- When an adapter sends `session/update` with `sessionUpdate: "usage_update"`, this fork's client cannot parse the notification: the typed `agent-client-protocol` 0.11.1 (schema 0.12.0) has the `UsageUpdate` variant only behind `unstable_session_usage`, which this fork does not enable. The crate's `NotificationHandler` then returns the parse error, the incoming actor sends a JSON-RPC error notification back to the adapter, and the connection stays open; the update is not rendered, which loses no model output. Checked with the crate alone at the versions of this fork's lock: `usage_update` fails with `Invalid params`, while `config_option_update` and an `agent_message_chunk` parse. Not checked against a running `antigravity acp`, which is not installed here, so whether the adapter takes notice of the error notification is unknown. Enabling the feature would be a change to this fork's client, not a port.
- The macOS text layout fills a line's ascent and descent from CoreText's typographic bounds, fallback runs included. Whether a glyph served by a fallback font shifts a baseline on macOS the way `7df5de9ae` fixed on Warp on Web was not measured.

Closed since the 2026-12-26 audit:

- The `install_test_deps` branch of `.github/actions/prepare_environment`, ported on 2026-12-26, had not run in CI when that audit was written, and the scripts had been checked by syntax and ShellCheck only. It ran in job "macOS checks" of CI run `51881388181` on attempt 8 (2026-12-28, 01:07:35Z to 01:21:10Z): `prepare_environment` took 53 s, printed the Metal toolchain guard line, poured protobuf 37.0 and abseil, then fish 4.9.3, ncurses 6.6, bash 5.3.20, and vim 9.2.1519 from bottles in about 17 s with no index refresh, and every step of the job passed.
- CI run `51881388181` of `v2026.12.26` ended `success`: attempts 1 to 7 of "macOS checks" were canceled for runner capacity before any step ran (the annotation of the attempt 7 job was `The job was not acquired by Runner of type hosted even after multiple attempts`, the capacity kind, not an owner's cancel), the bundle check passed on attempt 2, and attempt 8 passed both jobs. Not a code gap.

Unchanged from the 2026-12-26 audit and still open:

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

The three `AGENTS.md` scans, run as content deltas between `main` (`7b94abb61`) and a probe commit holding the only two files this cycle changes, both under `docs/agents-wiki/` (the scan paths are `app`, `crates`, `script`, and `Cargo.toml`), with `git grep` under `bash` and ref and line number ignored: all three are identical to `main` (248, 7, and 16 hits). The negative control holds: `v2026.12.05` against `main` reports `scan1: DELTA base=228 head=248`, the 20 `upgrade_result` lines of `crates/warpui_core/src/core/ref_count_tests.rs`.

The skill's literal `rg` commands on the working tree give 254, 7, and 16, the same as on 2026-12-26 compared as sorted sets of path and content. Their raw line order differs between the two runs, as `rg` output order does on this machine from run to run.

The branch's diff against `main` contains no code file, so it adds no `cfg(windows)`, `cfg(not(windows))`, or any other code line.

## Verification

The cycle ports nothing, so the suite ran once, on the tree of `main` (`7b94abb61`, the code tree of `v2026.12.26`), from a clean `target/` in one pass, on Rust 1.100.1 with `CARGO_INCREMENTAL=0` and `--locked` and the dev profile as committed (no `CARGO_PROFILE_DEV_DEBUG`). Each cargo step ran under a guard that stops it below 1.5 GiB of free space; the guard did not trip (the volume never fell below 37 GiB free) and was 43 GiB free at the start and after the clean.

| Step | Result | Time |
| --- | --- | --- |
| `cargo fmt -- --check` | passed | 5 s |
| `cargo metadata --locked` | passed | 1 s |
| `cargo check -p warp --all-targets` | passed | 62 s |
| `cargo check --workspace --all-targets` | passed | 50 s |
| nextest, the skill's focused filter | 162 passed | 82 s |
| nextest, full `warp` suite (`--no-fail-fast`) | 3285 passed, 3 skipped | 21 s |
| `cargo build -p warp --all-targets` | passed | 39 s |
| `script/lint_shellcheck` | passed | under 1 s |
| `cargo clean` | removed 18,909 files, 6.9 GiB | 3 s |

Every step passed and no step reported an error. The focused run's time includes the build of the test binaries. Neither nextest run reported a `FAIL`, timeout, signal, or `LEAK`. The full suite has the same 3288 tests as on 2026-12-26: none of the five commits adds a test to this fork.

- The warning site list is the same 45 as on 2026-12-26 in both checks, at the same positions: 35 in `app/`, 1 in `crates/ai`, 1 in `crates/remote_server`, and 8 `unsafe_op_in_unsafe_fn` in `warpui`. `cargo build` printed 30 of them, the `warp` library and binary units it rebuilt; the rest were cached by the checks.
- `target/` was 7 GiB at the end of the suite.
- The probe of the ACP crate under Known Gaps is not part of the suite: it is a separate program that calls `SessionNotification::parse_message` of `agent-client-protocol` 0.11.1 at the lock's versions and prints the outcome of three notifications.

## Tag

`v2026.12.29` on `main` via `merge/upstream-2026-12-29` merged with `--no-ff`; `cargo clean` runs after the push.
