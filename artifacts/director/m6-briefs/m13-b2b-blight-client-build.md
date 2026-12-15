# Task M13-B2b: the Blight Payload in the client: make it build and its tests pass (continuing M13-B2)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Then read lines 12 to 20 of `/home/iv/dev/space_crystals/artifacts/director/m6-briefs/m13-b2-blight-client.md` (the design's locations and the map; this brief replaces the rest of it). Don't read `ARCHITECTURE.md`, the plans or other briefs. **Let the compiler and the tests tell you what is wrong**: read only the lines each fix needs (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phase's commit (rebased on master), seed your build cache from its idle one (built at master's code before its edits), and build, in the background:
`git cherry-pick efad87fc8 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a3a17869e0980db2c/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## What the commit has (written, never compiled)
- **R Payload:** `PanelCommand::Payload { blight }` (`crates/game/src/command_ui/interface/commands.rs`, after `Toggle`); its row in `commands/table.rs` (the label shows the current payload: Smite while the press goes to Blight, Blight the other way; it gives `Ability::Payload`); a `payload` part in `templates/parts.rs` (R), its offer in `templates/offers.rs`; `Conditions::blighted` (the active group's first unit on Blight) driving `Conditions::key` in `conditions.rs`, pushed by `hud/info_panel/hint.rs`. The greying comes from `probes.rs`'s refusal (`RequiresTech`), with no new code.
- **The patch:** `crates/game/src/blight_view.rs`: `blight_cells(sim, shows)`, the uncleaned cells over tiles the local player sees, each an 8 su square, rims then bodies, in the ground decals layer.
- **The mark and the timer:** in `crates/game/src/combat_effects/buffs.rs`, `BlightMark`, `blight_marks`, `blight_shape`, a `mark_center` helper; the owner's timer bar under the mark, full at `TIMER_FULL_SECONDS`, drawn in `draw.rs`.
- **Tests:** `command_ui/interface/tests/hand_of_heaven.rs` (2), `blight_view/tests.rs` (2; its `landed()` scenario `pub(crate)`), `combat_effects/blight_mark_tests.rs` (1). The scenario assumes object ids 1 to 5 in spawn order (Storages 1 and 2, the Hand 3, a Militant 4, player 1's Storage 5 at tile 13,10), the Hand's Attack Ground landing within 400 ticks, the Militant and the Storage both poisoned at the landing, the Selection's first instance id 1: check each against what the sim does, and build the scenario from what it returns (the ids from the spawns, the landing tick from `Sim::blights()`), not from assumptions.
- The earlier phase's own guesses at what will fail: non-exhaustive matches on `PanelCommand`, the label's type (`&'static str`), `ClientTuning::default()`, `hp_bar`'s visibility from the test module, the import order in `lib.rs` (the app's plugin tuple nests `(PatchesViewPlugin, BlightViewPlugin)` to stay under Bevy's tuple limit).

## Goal, in this order (amend the commit after each)
1. **A green build:** `cargo build --workspace --all-targets`, no warnings.
2. **The five tests pass** by name; each asserting what its doc says (fix the test or the code, whichever is wrong; a test changed to pass must still show its point).
3. **The game crate's own tests:** `cargo test -p space_crystals --lib` to the end. The panels' snapshot test will fail on the Hand of Heaven's new button: leave it (the next phase regenerates the snapshot); any other failure is yours.
4. **The comments:** every new comment in the commit cites design locations, never quotes them, and has no history words; placeholders marked **Placeholder (not in the design: ...)**.

## Running beside you
- **M14-E4b**, the Colonists' Drone mining's goldens and docs (`crates/sim/`, `docs/architecture/`); none of your files.
- The Director's merge gates, one build at a time beside you.

## Commit
The cherry-picked commit is yours: amend it, its subject `WIP M13-B2: the Blight Payload in the client: R Payload, the patch, the poisoned mark` (`WIP` first: the next phase regenerates the generated files, writes the docs, runs the workspace checks). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **The generated files** (the panels' snapshot, the playtest docs), **the docs**, **the workspace checks**: the next phase.
- **The sim** (done and tested: change it only if a client test shows a fault, and say so), **sounds**, **the computer player**, **other units' panels**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the build (what you fixed); each test's name and what it shows; what you changed in the scenario; the `--lib` run (anything failing besides the snapshot); any fault found in the sim; any design gap.
