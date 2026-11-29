# Task MQb4: the walkthrough's Syndicate and Cults scenes that two QA passes couldn't fix

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "QA screenshots". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 60 tool calls, a hard limit.** Save your screenshots in `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m6mqb4/`.

M6's walkthrough is `qa/walkthrough/m6/run.sh`, on master. Its generator `gen_syndicate.py` writes the Syndicate's scenes (s1 to s9) and the Cults' (c1 to c5). Each scene is a QA run (`docs/architecture/qa-mode.md > QA mode`) with its `*.commands.json` and `*.input.json`. Each screenshot has a line in `run.sh` saying what it must show. `SCENES='^[sc]' qa/walkthrough/m6/run.sh` runs only these scenes.
- **Two Sonnet passes** (MQb2, MQb3b) wrote and fixed them. Their briefs are `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/mqb2-walkthrough-syndicate-cults.md` and `mqb3b-walkthrough-syndicate-cults-finish.md` beside it; their goal and rules stand. Their shots are in `.../scratchpad/m6mqb2/` and `.../scratchpad/m6mqb3b/`.
- **The faults found so far were all the scenes':**
  - wrong object ids (the first spawned object is id 27);
  - Load from the Transport where the units must Enter it;
  - targets that died before the line's moment;
  - the cursor over the subject.

## How to work: diagnose by the sim, then shoot
- **A screenshot shows that something is wrong, rarely why.** Before re-shooting a scene, find out what the sim does with its commands:
  - write a throwaway test, not committed, that feeds the scene's `*.commands.json` to a `TestSim` on the scene's map;
  - print the objects that matter at the line's ticks: ids, kinds, owners, positions, orders, HP, what is inside a building;
  - the sim's own tests and goldens for the same feature show a setup that works: compare them with the scene.
- **Then fix the scene,** run it, and look at the shots at full resolution: crop the region a line is about (`magick in.png -crop WxH+X+Y +repage out.png`), several crops to a contact sheet.

## Goal
1. **The Cults' conversion scenes:** c1_bastion_req, c1b_bastion_built and c3_pilgrim.
   - **The symptom:** Q on the Chop Shop or the Airstrip says "No free unit of that kind", and the menu never opens.
   - **What MQb3b saw:** the Recruits sent to Enter walk to the building's wall and stop, Inside 0/10.
   - **What the Director found:**
     - the Chop Shop takes Recruits only through its entrance side, B (`defs/cults/structures/chop_shop.rs`, its `HoldsDef`);
     - in c1 it stands at tile (16, 3), near the map's top. The Bastion's golden game (`crates/sim/tests/golden/cults_bastion.rs`) sends four Recruits into one in open ground, with an Armory and a Machine Shop beside it.
   - **Find which:** the scene (an entrance that can't be reached, a missing requirement) or the game. Then make the menus show:
     - the Chop Shop's greyed R with "Requires a Machine Shop";
     - the Bastion built once a Machine Shop stands;
     - the Airstrip's Pilgrim.
2. **The Bastion's scenes,** c2_bastion_ride and c2b_bastion_dies: re-check after MQb3b's id fix. Its riders fire on the move, F Eject All, and it is destroyed with its riders out alive where it stood.
3. **The Syndicate's scenes whose lines don't show:**
   - s1: no Assault Bike out at tick 900;
   - s2: the deployed Laser Battery's beam isn't in frame;
   - s5: the air doors and the Phantom aren't visible;
   - s7: no Prism out at tick 1200;
   - s9: no bomb from the Specter visible.
4. **The Cults' lines still to confirm:**
   - c4's Mirage shot;
   - c5's Inspire, whose R looks greyed: why, and make it castable for its shot.
- **Bugs:** anything that doesn't work as its slice's Built entry says (`artifacts/director/plan.md > ## Built`) is a bug.
  - Report it with its scene, its screenshot, and a failing sim test that shows it, written in the sim's tests and marked `#[ignore = "..."]` with the bug's one-line description.
  - Don't fix the sim.

## Checks
- `SCENES='^[sc]' qa/walkthrough/m6/run.sh` runs from the repository's root, and writes every screenshot the Syndicate's and the Cults' lines name.
- If you add an ignored test: `cargo test -p sc_sim` for its program, `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Commits
- **One commit:** `MQb4: M6's walkthrough, the Syndicate's and the Cults' remaining scenes`. Commit once the first scene is fixed, and amend after each.
- Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- If the budget message comes before the end, amend what you have and list what is left.

## Running beside you
- **DF**, a sim fix to the paths' knowledge of a deploying site: `paths.rs`, `knowledge`, `vehicle_deploy.rs` and their tests. Keep out of them.
- **The Director's gate** on SQ (the stock purchases).
- **MQb3a** may start later on the GDO's scenes: `gen_gdo.py` and the GDO's lines of `run.sh`.

## Don't
- **The sim:** don't change it.
- **The GDO's scenes:** `gen_gdo.py` and the GDO's lines of `run.sh` are MQb3a's.
- Don't commit the throwaway tests.
- Don't edit anything under `artifacts/`. Don't run the full test suite.
- Don't leave cargo runs or game processes going when you report.

## Report
At most 7 lines:
- each scene: its cause, the scene's or the game's, and the fix or the bug;
- the lines confirmed, and those that aren't;
- anything left.
