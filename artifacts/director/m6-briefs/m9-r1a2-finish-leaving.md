# Task M9-R1a2: finish M9-R1a (leaving a game is a defeat): test, fix, check

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work": its rules on reading, tests, comments, context and handoff apply. Then M9-R1a's brief, for its goal, design and rules: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m9-r1a-leaving-is-a-defeat.md`. Don't read `ARCHITECTURE.md`, the plans or other briefs. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`); **don't read the whole diff**: read what an error or a failing test points at. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -60`). Start no timers or sleeps of your own. **Compile after each fix; amend after each step that compiles.**

## Your first command
Your worktree starts at origin/master, which has M9-C1 (the Custom Game screen) merged. Bring in M9-R1a's work-in-progress (one commit, made on a copy of C1), seed your build cache from its worktree, and build, in the background:
`git cherry-pick c74599bc && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-af161b3778ce3e9e3/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -60`

## What M9-R1a wrote (its report)
- **The command:** `Command::Leave`; the gate accepts it from a player in the game, not defeated, while it isn't over (else `Reject::GameOver`, `Defeated`, `UnknownPlayer`); `apply_command` adds the player to a tick-local `leavers` list (`phase.rs`): no state, no hash change.
- **The defeat:** `defeat::step` takes `leavers` and defeats them beside the players whose last structure went, owned or never: `defeated_at`, `PlayerDefeated`, the units neutral, `GameOver`.
- **A leaver's buildings (Q0250's assumption):** `crates/sim/src/sim/abandon.rs` (`Sim::abandon_buildings`, right after `defeat::step` and before `clear_defeated_networks`; `abandon_building`: the queue refunded with its cancels, the rally point cleared, a pop-up turret lowered, attacks dropped; a completed Syndicate expansion starts to decay through `tunnels.rs`' `neutralise`, refactored to call `abandon_building`); `to_neutral` skips structures.
- **The client:** `launch::leave_game` at the start of `quit_to_menu` and `restart` (F8's too): the local player's leave, one tick stepped with `sim_driver::step_now` (factored out of `step_sim`), then `record_step`. Nothing sent without a `Launch` (the replay viewer, the editor's playtest), when the gate would refuse, or when the local player sits in a computer player's seat (an AI-vs-AI watcher isn't a player).
- **Tests:** `crates/sim/tests/game_end/leaving.rs` (four, green in `sim_game`); `crates/game/tests/playtest_menu/leaving.rs` (Quit records the leave and the computer's victory; Restart the same and the new game starts; Quit after the end adds no leave), **not run**. In `sim_game`, a design citation in `abandon.rs` failed `design_citations`: fixed, not rerun. `sim_gdo_colonists` and the later programs haven't run.

## Goal, in this order
1. **Build;** `cargo fmt --all` (`abandon.rs`' first line is long). Amend.
2. **Known:** `crates/game/tests/playtest_menu/quit.rs`' `another_game_on_another_map_starts_after_quit` expects the replay to end at the quit's tick; with the leave it ends one tick later and its hash changes: update the test to what the design now says (the replay ends at the leave). Amend.
3. **The client's new tests** (`playtest_menu::leaving`): run, fix (a wrong scene: fix the test; a wrong rule: fix the code, as the design and R1a's brief say). Amend after each.
4. **Golden safety:** `tunnels.rs`' `neutralise` was refactored; a Syndicate Tunnel lost on the map must behave exactly as before: `cargo test --workspace --test sim_golden` (none may move) and the Syndicate's tunnel tests (grep `neutralise`' callers' tests) green.
5. **The end checks, once each:** `cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden`; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals --test game playtest_docs` (if the playtest docs must change, re-bless with `UPDATE_DOCS=1` and revert `docs/playtest/placeholders.md`, which must not change).

## Running beside you
- **M8-4b1b** (the Disable's ends: `crates/sim/src/{disable*, sim/disable*, sim/stasis*, sim/removal*}`, `events.rs`' `DisableEnded`). Keep out of those.

## Commit
Amend M9-R1a's commit as you go; at the end its subject is `M9-R1a: leaving a game is a defeat: a leave command; Quit and Restart send it (0575)`, ` WIP` dropped only when every check is green, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The replay's info, names and file names** (M9-R1b), the replay list or viewer.
- **The design:** don't change its rules; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: what failed and what you fixed; the client's tests (each, green or fixed how); the goldens and the Tunnel tests; the checks (each, green or not); anything left. Then **Handoff**, at most 5 lines, for M9-R1b.
