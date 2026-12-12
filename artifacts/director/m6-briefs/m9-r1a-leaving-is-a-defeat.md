# Task M9-R1a: leaving a game is a defeat (design change 0575): a sim command, and Quit and Restart sending it

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` whole (grep it), the plans or other briefs. **One concern**: a player leaving is defeated; the replay's info and names are M9-R1b's. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Start no timers or sleeps of your own. **Compile after each step; amend your commit after each step that compiles.**

## Your first command
Your worktree starts at origin/master (the menus' widgets, M9-U1, merged). Bring in M9-C1 (the Custom Game screen and the main menu as the game's start, one commit; the Director is gating it: if the gate finds something, he tells you), seed your build cache from its worktree, then build, in the background:
`git cherry-pick 095fe31e && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a9d2809976fc85be5/target target && cargo build --workspace --all-targets -q 2>&1 | tail -3`

Note: since M9-C1, a launch with no flag opens the main menu; `--game` (or any game flag) starts a game directly.

## The design
- `core/game_rules.md > End of Game`: **Leaving a game is a defeat** (a player who leaves before the end, by Quit or Restart from the Playtest menu, is defeated as if they had lost their last building; the usual results follow: in a 1v1 the other player wins, and the replay records it), with `> On Defeat`.
- The change entry `artifacts/designer/changes/0575-leaving-is-a-defeat-and-player-names.md` (its first part and Verification).
- **Q0250 (open, not blocking):** a leaver's buildings. Build the assumption: they become neutral in the tick of leaving, as the leaver's units do (a Syndicate leaver: as for any defeated Syndicate player). One place to change if the answer differs; name it in your report.

## As built
- **Defeat** (`crates/sim/src/economy/defeat.rs`): `step` (the players who owned a structure at the tick's start and own none at the end of its economy phase are defeated: `Player::defeated_at`, `SimEvent::PlayerDefeated`, `to_neutral`, then `game_end` and `SimEvent::GameOver` with the `Outcome`); `to_neutral` assumes units only. The gate refuses a defeated player's commands and every command once the game is over (`sim/gate.rs`).
- **Commands:** `crates/sim/src/command.rs`; the gate; the commands phase.
- **The client:** `crates/game/src/front_end/launch.rs` (`quit_to_menu`, `end_game`: the recording written one last time and closed); `crates/game/src/playtest_menu/restart.rs` (`restart`); `crates/game/src/sim_driver.rs` (`step_sim`: pending commands into `TickInputs`, step, record, forward events).

## Goal
1. **The command:** a player's leave (`Command::Leave` or a name that fits the code's), accepted from a player in the game while it isn't over and they aren't defeated. In its tick the player is defeated (in `defeat::step`, beside the structure count, so one path defeats: `defeated_at`, `PlayerDefeated`, the On Defeat rules, the End of Game check), whether or not they own a structure (a player who never owned one is defeated too when they leave). What the leave needs in state (if anything beyond `defeated_at`) is saved and hashed only while set, so no golden moves.
2. **On Defeat for a leaver** with buildings: Q0250's assumption above, in `to_neutral` or beside it.
3. **The client:** Quit and Restart, in a game that isn't over, give the local player's leave and step that one tick the way `step_sim` does (recorded, its events forwarded) before the game is torn down or restarted; so the recording ends with the leave and the result. A game already over, the replay viewer, the editor's playtest and a QA run's exit at its tick give none.
4. **Playback:** a replay of a game left early plays to the leave, ends with the same `Outcome`, and its hashes match.

## Tests
- The sim (beside `defeat.rs`'s tests): in a 1v1 the leaver is defeated in the tick of the leave and the other player wins (`GameOver`); a leaver who never owned a structure is defeated too; the leaver's units and buildings are neutral after; a defeated player's leave and a leave after the game's end are refused; three players: one leaves, the game goes on, the two left play on.
- The client (`crates/game/tests/`): Quit in a running game writes a recording whose last tick holds the leave and whose outcome is Victory for the computer; Restart does the same and the new game starts; Quit after the game ended adds no leave; replaying the left game's recording reproduces the outcome.
- No golden moves.
- **The docs:** `defeat.rs`' module docs, `docs/architecture/` where defeat and the playtest menu's Quit and Restart are described (grep `defeated_at`, `quit_to_menu`).

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals --test game playtest_docs` (if the playtest docs must change, re-bless them with `UPDATE_DOCS=1` and revert `docs/playtest/placeholders.md`, which must not change). Not the seed sweep or `ai_games`.

## Running beside you
- **The M8 phases** (the Psion's Disable: `crates/sim/src/{disable*, sim/disable*, sim/stasis*, sim/removal*, acts*}`, `events.rs`' Disable events). Keep out of those; `events.rs` you may need only to read.

## Commit
One commit, `M9-R1a: leaving a game is a defeat: a leave command; Quit and Restart send it (0575)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The replay's info, names and file names** (M9-R1b), the replay list or viewer.
- **The design:** don't change its rules; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit, and never a cherry-picked one.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the command and its refusals; where the defeat is decided; a leaver's buildings (and the one place to change for Q0250); the client's Quit and Restart; playback; the tests and checks; anything left. Then **Handoff**, at most 5 lines, for M9-R1b (what the recording holds at its end: the outcome, where the client reads it).
