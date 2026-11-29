# Task MQb6: M6's walkthrough, the remaining shots

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "QA screenshots". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 60 tool calls, a hard limit.** Save your screenshots in `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m6mqb6/`.

M6's walkthrough is `qa/walkthrough/m6/run.sh`, on master. `gen_gdo.py` writes the GDO's scenes (g1 to g11), and `gen_syndicate.py` the Syndicate's (s1 to s9) and the Cults' (c1 to c5). Each scene is a QA run (`docs/architecture/qa-mode.md > QA mode`) with its `*.commands.json` and `*.input.json`. Each screenshot has a line in `run.sh` saying what it must show. `SCENES=<regex>` runs a part.

## What the passes so far learned
Six passes so far: MQb1, MQb1b, MQb2, MQb3b, MQb4 and MQb5. Their briefs are in `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/` (`mqb4-walkthrough-hard-scenes.md`, `mqb5-walkthrough-last-pass.md`), their shots in `.../scratchpad/m6mqb4/` and `m6mqb5/`.

**Every fault so far was the scene's.** No game bug was found. Before you trust a scene, check:
- **Ids:** an object's id depends on the factions in play. The first spawned object is 27 in some pairings and 30 in Cults against the GDO.
- **Owners:** a neutral object, such as a Supply Delivery Station, is spawned with no owner. A spawned Tower's first Chopper needs an AttachToTower. A Schedule needs a station the player knows.
- **Entering:** the units Enter a carrier; a carrier doesn't Load them. A Pilgrim boards only while docked on an Airstrip.
- **Pool buildings:** a building takes Recruits only by its entrance side.
- **The Syndicate's units:** the Vehicle and Aerospace Assemblies train into the Tunnel Network. A unit comes out only by the Tunnel's Eject, and an aircraft only through a Tier 3 Tunnel's air doors.
- **Energy:** an ability may need the unit's energy to build up first (Inspire: 75, from 50 at 0.5 a second).
- **Timing:** targets die early unless auto-targeting is off, and the cursor can hide the subject.

## How to work: diagnose by the sim, then shoot
- **A screenshot shows that something is wrong, rarely why.** Before re-shooting a scene, find out what the sim does with its commands.
- **MQb5's replay test does that:** `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m6mqb5_qa_replay.rs`.
  - It replays any scene's `*.commands.json`, set by the env vars `QA_SCENE`, `QA_FACTIONS`, `QA_TICKS`, `QA_IDS` and `QA_EV`.
  - Copy it into `crates/sim/tests/supply_tower/` as `qa_tmp.rs`, and add `mod qa_tmp;` to that directory's `main.rs`.
  - Run `cargo test --workspace --test sim_economy -- supply_tower::qa_tmp --ignored --nocapture`.
  - Never commit it; remove both before your commit.
- **The sim's own tests and goldens** for the same feature show a setup that works.
- **Then fix the scene,** run it, and look at the shots at full resolution: crop the region a line is about (`magick in.png -crop WxH+X+Y +repage out.png`), several crops to a contact sheet.

## Goal, in this order
1. **The Raptor at work:** no shot shows it yet. Its Built entry is the "M6-GF" one in `artifacts/director/plan.md` (`grep -n 'The Raptor' artifacts/director/plan.md`).
   - Show it hitting a target at Range 6, its turret on the target while the hull drives.
   - Use g4's Raptor, once it is out of the Factory, or a new scene `g12_raptor`.
2. **The Cults':**
   - **c2_bastion_ride's 02-fire:** the riders fire on the move. The sim shows the Peacekeepers hit, but no shot is visible. Say whether the client draws a rider's shots at all; if not, make the line say what shows (for example, the target's health bar dropping).
   - **c4_disciple:** its Mirage shot.
   - **c3_pilgrim's 03-loaded and 04-drop:** the docked Pilgrim is at the view's top edge, so move the camera or the scene.
3. **Quick ones:**
   - **g10_dragonfly:** re-shoot it; the cursor is now moved off at tick 1000.
   - **g4_factory:** confirm the blast's shot at tick 112. A merged change gave the Twister a V, Cancel Purchase, shown while a purchase is queued: bring up to date any line that names its panel.
4. **s9_specter, the Specter's bombing run:** the golden `syndicate_specter` (`crates/sim/tests/golden/`) has a setup that works. An earlier pass shot it from that golden's replay, so a scene needs only the run and the bomb.
5. **If budget is left,** closer shots of:
   - g2's Missile Turrets firing;
   - g7's Peacekeepers firing from inside the Bunker;
   - g9's Hornets rearming;
   - g5's shell in flight.
- **Bugs:** anything that doesn't work as its slice's Built entry says is a bug.
  - Report it with its scene, its screenshot, and a failing sim test that shows it, marked `#[ignore = "..."]` with the bug's one-line description.
  - Don't fix the sim.

## Checks
- `qa/walkthrough/m6/run.sh` runs from the repository's root and writes every screenshot its lines name.
- If you add an ignored test or change client code, run `cargo test` for the crate and program you touched, then `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Commits
- **One commit:** `MQb6: M6's walkthrough, the remaining shots`. Commit once the first item is done, and amend after each.
- Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- If the budget message comes before the end, amend what you have and list what is left.

## Running beside you
- **MQc**, the playtest guide: `docs/playtest/m6.md` only.
- **The Director's gate on DS:** a moving vehicle now brakes to a complete stop before its deploy's frames start. A deploy from rest is timed as before, and so is g5's Rig, which deploys from a standstill. A scene where a unit deploys from motion (for example a Prospector arriving at its Outpost's site) may shift by its braking ticks once DS merges.

## Don't
- **The sim:** don't change it. Don't commit the throwaway tests.
- Don't edit anything under `artifacts/`. Don't run the full test suite.
- Don't leave cargo runs or game processes going when you report.

## Report
At most 7 lines:
- each item: done, its cause if it was broken, or what is left;
- the bugs found, each with its scene and screenshot;
- anything left.
