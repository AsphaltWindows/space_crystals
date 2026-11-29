# Task MQb5: M6's walkthrough, the last pass

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "QA screenshots". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 60 tool calls, a hard limit.** Save your screenshots in `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m6mqb5/`.

M6's walkthrough is `qa/walkthrough/m6/run.sh`, on master. `gen_gdo.py` writes the GDO's scenes (g1 to g11), and `gen_syndicate.py` the Syndicate's (s1 to s9) and the Cults' (c1 to c5). Each scene is a QA run (`docs/architecture/qa-mode.md > QA mode`) with its `*.commands.json` and `*.input.json`. Each screenshot has a line in `run.sh` saying what it must show. `SCENES=<regex>` runs a part.
- **Five passes so far:**
  - the GDO's: MQb1, MQb1b;
  - the Syndicate's and the Cults': MQb2, MQb3b, MQb4.
  - Their briefs are in `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/`: `mqb1-walkthrough-gdo.md`, `mqb1b-fix-gdo-scenes.md`, `mqb4-walkthrough-hard-scenes.md`. Their shots are in `.../scratchpad/m6mqb1/`, `m6mqb1b/`, `m6mqb4/`.
- **Every fault so far was the scene's.** No game bug was found. What the passes learned:
  - **Ids:** an object's id depends on the factions in play. The first spawned object is 27 in some pairings and 30 in Cults against the GDO. Check by the sim.
  - **Entering:** the units Enter a carrier; a carrier doesn't Load them. A Pilgrim boards only while docked on an Airstrip.
  - **Pool buildings:** a building takes Recruits only by its entrance side.
  - **The Syndicate's units:** what the Vehicle and Aerospace Assemblies train goes into the Tunnel Network, and comes out only by the Tunnel's Eject; an aircraft only through a Tier 3 Tunnel's air doors.
  - **Energy:** an ability's cost may need the unit's energy to build up first.
  - **Timing:** targets die early unless auto-targeting is off; the cursor can hide the subject.

## How to work: diagnose by the sim, then shoot
- **A screenshot shows that something is wrong, rarely why.** Before re-shooting a scene, find out what the sim does with its commands:
  - write a throwaway test, not committed, that feeds the scene's `*.commands.json` to a `TestSim` on the scene's map;
  - print the objects that matter at the line's ticks;
  - the sim's own tests and goldens for the same feature show a setup that works.
- **Then fix the scene,** run it, and look at the shots at full resolution: crop the region a line is about (`magick in.png -crop WxH+X+Y +repage out.png`), several crops to a contact sheet.

## Goal, in this order
1. **g11_supply:** the Supply Chopper's Schedule and its transport: units in, carried, out; its rally point.
   - The Chopper is out and on the Tower by tick 400.
   - Its Built entries (`artifacts/director/plan.md > ## Built`, `grep -n -i chopper`) and tests show how each works.
2. **The Raptor:** no scene has it yet. Add one, or shots in a scene, of the Raptor at work, by its Built entry.
3. **The Cults':**
   - c2_bastion_ride's 02-fire, its riders firing on the move. The sim shows the Peacekeepers hit, but no shot is visible: say whether the client draws such shots at all, and, if not, make the line say what shows;
   - c4_disciple's Mirage shot;
   - c3_pilgrim's 03-loaded and 04-drop: the docked Pilgrim is at the view's top edge, so move the camera or the scene.
4. **s9_specter:** the Specter's bombing run.
5. **Quick ones:**
   - g10_dragonfly: re-shoot it, with the cursor now moved off at tick 1000;
   - g4_factory: confirm the blast's shot at tick 112. A merged change gave the Twister a V Cancel Purchase, shown while a purchase is queued: bring up to date any line that names its panel.
6. **If budget is left,** closer shots of:
   - g2's Missile Turrets firing;
   - g7's Peacekeepers firing from inside the Bunker;
   - g9's Hornets rearming;
   - g5's shell in flight.
- **Left as they are:** s1's Assault Bike out and s2's Laser Battery firing. Earlier QA passes covered both, and s4, s5 and s7 show the Tunnel's Eject.
- **Bugs:** anything that doesn't work as its slice's Built entry says is a bug.
  - Report it with its scene, its screenshot, and a failing sim test that shows it, marked `#[ignore = "..."]` with the bug's one-line description.
  - Don't fix the sim.

## Checks
- `qa/walkthrough/m6/run.sh` runs from the repository's root and writes every screenshot its lines name.
- If you add an ignored test or change client code: `cargo test` for the crate and program you touched, `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Commits
- **One commit:** `MQb5: M6's walkthrough, the last pass`. Commit once the first item is done, and amend after each.
- Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- If the budget message comes before the end, amend what you have and list what is left.

## Running beside you
- **SM**, a sim change to where the Shadebringer's smoke is laid: `patches.rs`, the vision's docs and the smoke tests. A scene with Cover may look different once it merges.
- **The Director's gate** on DF (the paths' knowledge of a deploying site), and later DS (a deploy starting at rest, which changes a moving Rig's deploy).

## Don't
- **The sim:** don't change it. Don't commit the throwaway tests.
- Don't edit anything under `artifacts/`. Don't run the full test suite.
- Don't leave cargo runs or game processes going when you report.

## Report
At most 7 lines:
- each item: done, its cause if it was broken, or what is left;
- the bugs found, each with its scene and screenshot;
- anything left.
