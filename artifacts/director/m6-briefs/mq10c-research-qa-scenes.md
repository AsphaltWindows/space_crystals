# Task MQ10c: QA scenes of M10's research: the research panels and the gated shield

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); grep a run's output, never read it whole. **Run every cargo command and every scene run with run_in_background**, one at a time, waiting for its notification before the next. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code, the client included) and build the client, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a7a6ec57913d2b32d/target target && cargo build -p space_crystals -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## As built
- **The QA scripts:** `qa/walkthrough/m8/`:
  - `README.md`: how a scene runs, and its table of scenes and shots;
  - `gen.py`: writes each scene's `<scene>.commands.json` (timed debug commands and spawns) and `<scene>.input.json` (input steps), with its helpers;
  - `run.sh`: runs scenes by name (`SCENES='a|b' qa/walkthrough/m8/run.sh`).
- **M10's research:**
  - the Arsenal: Q, W, E research the next level of Missile Weapons, Barrel Weapons and Field Armor; a level is greyed with its requirement's reason; a queued level shows In progress; X is Cancel Upgrade;
  - the Career Campus: Q Shield Training, W Mechanical Expertise, E Improved Communications;
  - Advanced Mechanics: Q Vehicle Plating, W Reinforced Structures;
  - a Peacekeeper's R (Raise Shield) is greyed, reading "Requires Shield Training", until its owner has it.
- **Setups to copy:** the client's tests (`crates/game/src/command_ui/interface/tests/{arsenal,career_campus,advanced_mechanics}.rs`, `crates/game/tests/commands/riot_shield.rs`, `crates/game/tests/commands/production.rs`). A debug command gives a player a technology at once: `DebugCommand::CompleteResearch { player, tech }`.

## Goal
1. **A new `qa/walkthrough/m10/`**: `gen.py` (m8's helpers copied, M10's scenes), `run.sh` (m8's, its paths changed) and `README.md` (how to run them, the table). Each scene lasts a few seconds, factions `gdo,cults`, with shot ticks chosen so the moment is on screen:
   - `arsenal_panel`: an Arsenal selected, powered, with resources: Q, W, E at level 1, X Cancel Upgrade (hovered: its name);
   - `arsenal_requirements`: Missile Weapons 1 granted, no Supply Tower: Q's level 2 greyed with its reason (hovered);
   - `arsenal_in_progress`: Missile Weapons 1 queued: Q In progress, the queue showing it;
   - `campus_panel`: a Career Campus selected: Q, W, E, X;
   - `mechanics_panel`: an Advanced Mechanics selected: Q, W, X, and a level 2 greyed for want of a Supply Tower;
   - `shield_gated`: Peacekeepers selected in a new game: R greyed (hovered: "Requires Shield Training"), then pressed: the unavailable feedback;
   - `shield_trained`: the same after the grant: R ready, pressed: the shields up.
2. **Run them** (`SCENES='arsenal|campus|mechanics|shield' qa/walkthrough/m10/run.sh`): every shot written, no error in any log. If a scene's log shows an error or a shot is missing, fix the scene (its setup or its ticks), not the game. If the game itself seems wrong, describe it in your report.
   - **Sim first:** every walkthrough fault so far has been the scene's (wrong ids, wrong owners, targets dying, the cursor in the shot). When a shot shows the wrong thing, replay the scene's `commands.json` in a throwaway `TestSim` test (not committed) and read the state at the shot's tick. That finds the cause in a few calls, where re-shooting doesn't.

## Checks, once each at the end
The scene run above; `cargo test --workspace --test sim_game design_citations` (if `gen.py`'s comments cite the design); `git status` shows only `qa/walkthrough/m10/`.

## Running beside you
**MQ10a2** (an invariant: `crates/sim/src/testing/invariants/`, `testing/invariants.rs`, `crates/sim/tests/invariants_state.rs`, `docs/architecture/`); **MQ10a1** (research in the soak) is being merged. Yours is `qa/walkthrough/m10/` only. Keep out of their files.

## Commit
One commit, `MQ10c: QA scenes of M10's research: the Arsenal's, the Career Campus's and Advanced Mechanics' panels, the gated shield`, amended as you go. Commit the scripts and their JSON, not the shots (as `qa/walkthrough/m8/` does). Its message ends with:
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
- the scenes, each with its shots (the paths of the images);
- anything the game showed wrong;
- the checks.
