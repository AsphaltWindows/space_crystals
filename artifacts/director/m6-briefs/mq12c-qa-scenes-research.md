# Task MQ12c: QA scenes of the Syndicate's, the Cults' and the Colonists' research

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. Read only the lines each step needs (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); grep a run's output, never read it whole. **Run every cargo command and every scene run with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a run for low memory, don't start it again: report at once. While a run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code, the client included) and build the client, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aec90152fdc42972b/target target && cargo build -p space_crystals -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## As built
- **The QA scripts:** `qa/walkthrough/m11/` (M11's): `README.md` (how a scene runs, its table of scenes and shots), `gen.py` (writes each scene's `<scene>.commands.json`, timed debug commands and spawns, and `<scene>.input.json`, input steps, with its helpers), `run.sh` (runs scenes by name: `SCENES='a|b' qa/walkthrough/m11/run.sh`).
- **The research in the client:** `docs/playtest/controls.md` lists every panel's keys; its sections (grep `^#### ` and the name): the Syndicate's Optics Lab, Chemical Plant, Null Chamber, Forge, Orbital Command, the Shadebringer's and the Phantom's D (Refract); the Cults' Gunworks, Grease Pit, Scrap Hangar, Temple (with their releases of one Recruit of a kind, and Eject); the Colonists' Fusion Core, Structural Analyzer, Exophysics Engine, Psionic Amplifier, Navigation Spire, Relay Array, the Shield Battery's F (Stasis Shield). A greyed button says why when hovered. A Cults research building's InfoPanel shows its staff (`crates/game/src/hud/info_panel/activity.rs`).
- **Setups to copy:** the client's tests (`crates/game/src/command_ui/interface/tests/{syndicate,refract,cults,temple,colonists_research,shield_battery}.rs`); the goldens `crates/sim/tests/golden/{syndicate_research,cults_research,colonists_research}.rs` (Recruits entering a Gunworks through the real commands; Refract and the Stasis Shield cast). A debug command gives a player a technology at once: `DebugCommand::CompleteResearch` (grep it in `qa/walkthrough/m11/gen.py`).

## Goal
1. **A new `qa/walkthrough/m12/`** (the research of M12 to M14): `gen.py` (m11's helpers copied, these scenes), `run.sh` (m11's, its paths changed) and `README.md` (how to run them, the table). Each scene lasts a few seconds, with shot ticks chosen so the moment is on screen; **at most 3 shots a scene**:
   - `syndicate_labs` (factions `syndicate,gdo`): the Optics Lab, then the Chemical Plant, then the Null Chamber selected, powered, with resources: each one's panel (one shot each);
   - `syndicate_labs_late`: the Forge and the Orbital Command, then the Optics Lab with Laser Weapons 1 granted and no Aerospace Assembly: Q's Level 2, R greyed and hovered (its reasons);
   - `refract` (factions `syndicate,gdo`): a Shadebringer and a Phantom selected, no Refract: D greyed, hovered (its reason); Refract granted, D pressed on the Shadebringer: the Shadebringer refracting; after it.
   - `gunworks_staff` (factions `cults,gdo`): a Gunworks with Gun Tuning 1 queued and no Recruit inside: its staff 0, the progress held; three Recruits enter: its staff 3, the progress moving; one released (A): its staff 2;
   - `cults_labs`: the Grease Pit, the Scrap Hangar and the Temple selected in turn: each one's panel;
   - `colonists_labs` (factions `colonists,gdo`): the Fusion Core, the Structural Analyzer and the Exophysics Engine selected in turn: each one's panel;
   - `colonists_labs_late`: the Psionic Amplifier, the Navigation Spire and the Relay Array: each one's panel;
   - `energy_weapons`: Energy Weapons 1 granted, a Fusion Core selected: W's Level 2 hovered (name and price); queued: In progress; Level 3 greyed while Level 2 is under way, hovered (its reason);
   - `stasis_shield` (factions `colonists,gdo`): a Shield Battery selected, no Stasis Shield: F greyed, hovered (its reason); Stasis Shield granted, F pressed and a click on a friendly unit: the shield on it.
2. **Run them** (`SCENES='syndicate|refract|gunworks|cults|colonists|energy|stasis' qa/walkthrough/m12/run.sh`): every shot written, no error in any log. If a scene's log shows an error or a shot is missing, fix the scene (its setup or its ticks), not the game. If the game itself seems wrong, describe it in your report.
   - **Sim first:** every walkthrough fault so far has been the scene's (wrong ids, wrong owners, targets dying, the cursor in the shot). When a shot shows the wrong thing, replay the scene's `commands.json` in a throwaway `TestSim` test (not committed) and read the state at the shot's tick.
3. **Look at every shot** yourself (Read the image) and say in the report what each shows.

## Checks, once each at the end
The scene run above; `cargo test --workspace --test sim_game design_citations` (if `gen.py`'s comments cite the design); `git status` shows only `qa/walkthrough/m12/`.

## Running beside you
**M15-PB4** (pursuit braking: `crates/sim/src/`, the goldens it re-records, `docs/architecture/`); the Director's merge gates. Yours is `qa/walkthrough/m12/` only. Keep out of their files.

## Commit
One commit, `MQ12c: QA scenes of the Syndicate's, the Cults' and the Colonists' research`, amended as you go. Commit the scripts and their JSON, not the shots (as `qa/walkthrough/m11/` does). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **Code.** Scripts only. A wrong behaviour in the game: describe it in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a run finish), and don't leave runs going when you report.

## Report
At most 8 lines:
- the scenes, each with its shots (the paths of the images) and what each shows;
- anything the game showed wrong;
- the checks.
