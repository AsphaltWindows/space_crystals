# Task MQb3a: Finish the GDO's half of M6's walkthrough

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "QA screenshots". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 70 tool calls, a hard limit.** Save your screenshots in `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m6mqb3a/`.

M6's walkthrough is `qa/walkthrough/m6/run.sh`, with two generators: `gen_gdo.py` (the GDO's scenes g1 to g11) and `gen_syndicate.py` (the Syndicate's and the Cults'). Each scene is a QA run (`docs/architecture/qa-mode.md > QA mode`) with its `*.commands.json` and `*.input.json`, and a line in `run.sh` for each screenshot, saying what it must show. `run.sh` takes `SCENES=<regex>`, so `SCENES='^g' qa/walkthrough/m6/run.sh` runs only the GDO's.
- **MQb1's brief** (`/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/mqb1-walkthrough-gdo.md`): its goal and rules stand.
- **The earlier shots:** MQb1's in `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m6mqb1/`, MQb1b's in `.../scratchpad/m6mqb1b/`.

## Start
Your worktree is fresh from master, which has the walkthrough so far.

## How to work: diagnose by the sim, then shoot
- **A screenshot shows that something is wrong, rarely why.** Before re-shooting a scene, find out what the sim does with its commands:
  - write a throwaway test, not committed, that feeds the scene's `*.commands.json` to a `TestSim` on the scene's map;
  - print the objects that matter at the line's ticks: ids, kinds, owners, positions, orders, HP, cargo;
  - the sim's own tests and goldens for the same feature show a setup that works: compare them with the scene.
- **The faults found so far were all the scenes':** wrong object ids, the wrong order (Load where the units must Enter), targets that died too early, the cursor over the subject.
- **Then fix the scene,** run it, and look at the shots.

## What is done
- **Seven scenes show their lines:**
  - the Defense System, the Drone Operator, the Factory's panel, the Outpost's build area;
  - the Field Engineer's menu, site, Bunker and Eject All, and the Tent's radius;
  - the Hornets landing;
  - g4: the Twister's mine laid (blue), turning red when a Peacekeeper comes on it, then gone, the Peacekeeper damaged.
- **MQb1b's fixes, all the scenes' faults; no game bug was found:**
  - g1's enemy stood in a lake;
  - g4's Move cut the lay short;
  - g5's Peacekeepers killed each other before the Rig's attack, so auto-targeting is now off;
  - g10's cursor hid the Dragonfly.

## Goal
1. **g10_dragonfly:** re-shoot it, now that the cursor moves off at tick 1000. The Dragonfly is out and landed on its pad by tick 1100.
2. **g11_supply:**
   - the Chopper is out and on the Tower by tick 400, its id should be 31;
   - run the scene past 400 and make its lines show: its Schedule, its transport (units in, carried, out), its rally point;
   - the Chopper's Built entry and tests show how each works (`artifacts/director/plan.md > ## Built`, `grep -n -i chopper`).
3. **Closer shots,** cropped where needed, of three lines:
   - g2's Missile Turrets firing;
   - g7's Peacekeepers firing from inside the Bunker;
   - g9's Hornets rearming.
4. **g5_rig:**
   - the Rig's target ring and the splash on the two Peacekeepers show, but no shell in flight;
   - try a shot or two between its fire and the landing. If none catches it, its line says the ring and the damage.
5. **g4_factory:**
   - a merged change gave the Twister a V Cancel Purchase, shown while a purchase is queued (design change 0504);
   - if a g4 line names the Twister's panel, bring it up to date;
   - confirm the blast's shot at tick 112.
6. **The Raptor's lines:** MQb1 didn't script them. Add a scene, or shots in a scene, of the Raptor at work, by its Built entry.
7. **Look at every GDO shot,** at full resolution:
   - crop the region a line is about (`magick in.png -crop WxH+X+Y +repage out.png`), several crops to a contact sheet;
   - a whole screen shrunk to a tile is too small to judge;
   - check that each shows what its line says.
- **Bugs:** anything that doesn't work as its slice's Built entry says is a bug. Report it with its scene, its screenshot, and where the code or a test shows the cause. Fix it only if it is a line or two of client or script code; never the sim.

## Checks
- `SCENES='^g' qa/walkthrough/m6/run.sh` runs from the repository's root and writes every screenshot the GDO's lines name.
- If you change client code: `cargo test -p space_crystals`, `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Commits
- **One new commit** on top of the branch: `MQb3a: M6's walkthrough, the GDO's scenes finished`. Amend it as each scene is done.
- Every commit message ends with:
  Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- If the budget message comes before the end, amend what you have and list what is left.

## Running beside you
- **MQb4** (the Syndicate's and the Cults' scenes): `gen_syndicate.py` and the lines at the end of `run.sh`. Keep your edits to `gen_gdo.py` and the GDO's lines of `run.sh`.

## Don't
- **The sim:** don't change it. Don't commit the throwaway tests.
- Don't edit anything under `artifacts/`. Don't run the full test suite.
- Don't leave cargo runs or game processes going when you report.

## Report
At most 7 lines:
- each item: done, or what is left;
- the bugs found, each with its scene and screenshot;
- anything left.
