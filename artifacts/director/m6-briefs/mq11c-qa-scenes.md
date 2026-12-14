# Task MQ11c: QA scenes of M11: the Propulsion Labs' panel, Advanced Mechanics' one-offs, the chopper's eight pips, the Sonic Grenade

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); grep a run's output, never read it whole. **Run every cargo command and every scene run with run_in_background**, one at a time, waiting for its notification before the next. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code, the client included) and build the client, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-af7596ad2c0b5cad2/target target && cargo build -p space_crystals -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## As built
- **The QA scripts:** `qa/walkthrough/m10/` (M10's): `README.md` (how a scene runs, its table of scenes and shots), `gen.py` (writes each scene's `<scene>.commands.json`, timed debug commands and spawns, and `<scene>.input.json`, input steps, with its helpers), `run.sh` (runs scenes by name: `SCENES='a|b' qa/walkthrough/m10/run.sh`).
- **M11 in the client** (`docs/playtest/controls.md` lists every panel's keys):
  - the Propulsion Labs: Q Reinforced Airframes (the next level; level 2 greyed "Requires a Supply Tower", level 3 "Requires an Industrial Powerplant"), W Automated Rearming, E Expanded Cargo Bay, X Cancel Upgrade;
  - Advanced Mechanics' one-offs beside its two lines: E Reinforced Barrels, R Advanced Minelaying;
  - the Supply Chopper's passenger pips: up to 8 after Expanded Cargo Bay;
  - the Grenadier's R, Sonic Grenade: then left-click a spot (right-click or Escape cancels); the grenade flies, bursts, and slows the infantry in its circle; after the throw R is greyed, reading "No sonic grenade"; Shift+left-click queues the throw behind the Grenadier's orders.
- **Setups to copy:** the client's tests (`crates/game/src/command_ui/interface/tests/{propulsion_labs,advanced_mechanics,syndicate}.rs`, `crates/game/src/command_ui/resolution/tests/queued_casts.rs`, `crates/game/src/combat_effects.rs`' `chopper_pips_tests`). A debug command gives a player a technology at once: `DebugCommand::CompleteResearch` (grep it in `qa/walkthrough/m10/gen.py`).

## Goal
1. **A new `qa/walkthrough/m11/`**: `gen.py` (m10's helpers copied, M11's scenes), `run.sh` (m10's, its paths changed) and `README.md` (how to run them, the table). Each scene lasts a few seconds, with shot ticks chosen so the moment is on screen:
   - `labs_panel` (factions `gdo,cults`): a Propulsion Labs selected, powered, with resources: Q, W, E, X (hovered: a name and price);
   - `labs_requirements`: Reinforced Airframes 1 granted, no Supply Tower: Q's level 2 greyed with its reason (hovered);
   - `mechanics_one_offs`: an Advanced Mechanics selected: E and R beside Q and W; then Reinforced Barrels queued: E In progress;
   - `chopper_eight`: Expanded Cargo Bay granted, a Supply Chopper with 8 Peacekeepers aboard, selected: 8 pips;
   - `grenade_throw` (factions `syndicate,gdo`): two Grenadiers selected, R pressed (the targeting), a click on a clump of enemy Peacekeepers with a Raptor among them: the grenade in flight, then the burst and the slowed infantry;
   - `grenade_empty`: after the throw: R greyed (hovered: "No sonic grenade");
   - `grenade_queued`: a move, then a Shift-queued throw: the queued steps on screen.
2. **Run them** (`SCENES='labs|mechanics|chopper|grenade' qa/walkthrough/m11/run.sh`): every shot written, no error in any log. If a scene's log shows an error or a shot is missing, fix the scene (its setup or its ticks), not the game. If the game itself seems wrong, describe it in your report.
   - **Sim first:** every walkthrough fault so far has been the scene's (wrong ids, wrong owners, targets dying, the cursor in the shot). When a shot shows the wrong thing, replay the scene's `commands.json` in a throwaway `TestSim` test (not committed) and read the state at the shot's tick.
3. **Look at every shot** yourself (Read the image) and say in the report what each shows.

## Checks, once each at the end
The scene run above; `cargo test --workspace --test sim_game design_citations` (if `gen.py`'s comments cite the design); `git status` shows only `qa/walkthrough/m11/`.

## Running beside you
**MQ11a** (the soak: `crates/sim/tests/pairings/`, `docs/architecture/sim-scenarios-and-tests-systems.md`); **MQ11b** (goldens, being merged: `crates/sim/tests/golden/`, `crates/game/tests/replay.rs`). Yours is `qa/walkthrough/m11/` only. Keep out of their files.

## Commit
One commit, `MQ11c: QA scenes of M11: the Propulsion Labs, Advanced Mechanics' one-offs, the chopper's eight pips, the Sonic Grenade`, amended as you go. Commit the scripts and their JSON, not the shots (as `qa/walkthrough/m10/` does). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **Code.** Scripts only. A wrong behaviour in the game: describe it in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a run finish), and don't leave runs going when you report.

## Report
At most 6 lines:
- the scenes, each with its shots (the paths of the images) and what each shows;
- anything the game showed wrong;
- the checks.
