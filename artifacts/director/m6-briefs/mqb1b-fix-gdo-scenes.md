# Task MQb1b: Finish MQb1: the GDO scenes that don't show their lines yet

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "QA screenshots". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 60 tool calls, a hard limit.** Save your screenshots in `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m6mqb1b/`.

MQb1 wrote the GDO's half of M6's walkthrough: `qa/walkthrough/m6/run.sh`, and `gen_gdo.py`, which writes each scene's `*.commands.json` and `*.input.json`. Its header explains the screen mapping, and its helpers are `build` (structures), `spawn` (units), `click`, `key`, `drag` and `order`. All 11 scenes run, and its screenshots are in `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m6mqb1/`. MQb1's brief is `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/mqb1-walkthrough-gdo.md`: its goal and rules stand.

## Start
- **Take MQb1's work:** your worktree is fresh from master, so `git reset --hard worktree-agent-a9078001a3c0891c8`. That branch is master plus MQb1's one commit.
- **MQb1's tip:** a debug spawn places a structure at `{"Tile":[x,y]}`; a `Point` is silently ignored for buildings.

## Goal
1. **Five scenes don't show their lines yet.** For each, find out whether the scene or the game is at fault: read the slice's Built entry (`artifacts/director/plan.md > ## Built`) and its tests, which show what works and how it is set up.
   - **g1_radar:** the Scan is cast, its button greys out, but at tick 40 no revealed circle shows and the fogged enemy Peacekeeper isn't revealed (`g1_radar-02-scan.png`).
   - **g4_factory:** the Twister's R Lay Mine and a click laid no visible mine, and a Peacekeeper walked over the spot with no blast (`g4_factory-02-mine.png`, `03-blast.png`).
   - **g5_rig:** the deployed Rig's Attack Ground on a spotted enemy shows no shell, and its earlier Attack click said "Invalid target" (`g5_rig-03-shell.png`).
   - **g10_dragonfly:** the Airfield shows W Train Dragonfly, but no Dragonfly is out by tick 1100 (`g10_dragonfly-02-out.png`).
   - **g11_supply:** the Chopper never appears, and its Schedule and the transport do nothing visible. The scene needs the Chopper's id and its rally point.
   - **If the scene is at fault,** fix it in `gen_gdo.py`, and check the new screenshots.
   - **If the game is at fault,** that is a bug: report it with its scene, its screenshot, and where the code or a test shows the cause. Don't fix the sim; a line or two of client code is fine.
2. **Three lines to confirm, if a closer shot can:**
   - g2's Missile Turrets firing;
   - g7's Peacekeepers firing from inside the Bunker;
   - g9's Hornets rearming.
3. **The Raptor's lines,** which MQb1 didn't script: a scene or shots of the Raptor at work, by its Built entry.
4. **Look at every new screenshot,** and check that it shows what its line says.

## Not yours
- **The Twister's F (Buy Mine) refusal text:** with a full stock it says "Already carries a drone". A later phase reworks the Twister's purchases (design change 0504) and fixes it.
- **The group Lay Mine:** design change 0503 makes a group's Lay Mine follow the magic box, in a later phase. g4 needs one Twister laying one mine.

## Checks
- `qa/walkthrough/m6/run.sh` runs from the repository's root and writes every screenshot its lines name.
- If you change client code: `cargo test -p space_crystals`, `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Commits
- **Amend** MQb1's commit as each scene is fixed. The final message: `MQb1: M6's walkthrough, the GDO's scenes`.
- Every commit message ends with:
  Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- If the budget message comes before the end, amend what you have and list what is left.

## Running beside you
- **MQb2** (the Syndicate's and the Cults' scenes): its own generator files in `qa/walkthrough/m6/`, and lines appended at the end of `run.sh`. Keep your edits to `gen_gdo.py` and the GDO's lines of `run.sh`.
- **The Director's gate** on MQe (soak checks).

## Don't
- **The sim:** don't change it. Don't edit anything under `artifacts/`. Don't run the full test suite.
- Don't leave cargo runs or game processes going when you report.

## Report
At most 7 lines:
- each of the five scenes: the cause, the scene's or the game's, and the fix or the bug;
- the three lines to confirm, and the Raptor's;
- anything left.
