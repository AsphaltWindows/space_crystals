# Task MQb1: M6's walkthrough, part 1: the GDO

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "QA screenshots". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 70 tool calls, a hard limit.** Save your screenshots in `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m6mqb1/`.

M6's QA has a walkthrough up both factions' trees, with every M6 unit and building (`artifacts/director/m6-plan.md > #### MQ: M6's QA`). You write its first half, the GDO's. MQb2 follows in the same script, with the Syndicate's and the Cults' M6 additions.

## Why
- **The model:** `qa/walkthrough/m5/run.sh` and its scene files, and M5-Mb's brief (`/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m5mb-qa.md`):
  - one scene per line of play, each a QA run (`docs/architecture/qa-mode.md > QA mode`) with its `--commands` and `--input-script` files;
  - screenshots at fixed ticks;
  - a line in `run.sh` for each screenshot, saying what it must show.
- **What each scene shows:** what its slice's Built entry says works (`artifacts/director/plan.md > ## Built`).
- **The earlier slices' QA scenes:** their commands and input files lie beside their screenshots, in `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m6<slice>/` (for example `m6gs2/` for the Chopper, `m6qa1/` for the mines). Reuse them where they fit, rather than building a scene from nothing.

## Goal
1. **`qa/walkthrough/m6/run.sh`** in M5's form, its header naming the slices.
2. **The GDO's lines of play,** one scene each, under `--fast`, hot-seat where both players act:
   - the Radar Station and its Scan;
   - the Defense System and its Missile Turrets;
   - the Drone Operator;
   - the Factory with the Raptor, and the Twister and its mines;
   - the Artillery Rig deployed;
   - the Prospector and an Outpost, with the build area round it shown while a building is placed;
   - **the Field Engineer:**
     - its W Construct menu;
     - a Bunker's site selected, with its X;
     - the Bunker with four Peacekeepers firing from inside, then its A Eject All;
     - a First Aid Tent healing a wounded unit within its radius, and not one further off;
   - the Airfield with Hornets landing and rearming;
   - Propulsion Labs and a Dragonfly;
   - the Supply Tower with a Chopper's supply run, and a transport of infantry.
3. **Look at every screenshot,** and check that it shows what its line says. Several at a time is fine, for example a contact sheet made with `montage`, if it is installed.
4. **Bugs:** anything that doesn't work as its slice's Built entry says is a bug.
   - Report it with its scene and screenshot.
   - Fix it only if it is a line or two of client or script code; never the sim.

## Checks
- `qa/walkthrough/m6/run.sh` runs from the repository's root, and writes every screenshot its lines name.
- If you change client code: `cargo test -p space_crystals`, `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Commits
- **Commit after the first scene works,** then amend after each scene, so that nothing is lost if the budget runs out. The final message: `MQb1: M6's walkthrough, the GDO's scenes`.
- Every commit message ends with:
  Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- If the budget message comes before the end, amend what you have, marked WIP, and list the scenes left.

## Running beside you
- **MQe** (soak checks): `crates/sim/src/testing/invariants/` and the state hash's tests.

## Don't
- **The sim:** don't change it. Don't edit anything under `artifacts/`. Don't run the full test suite.
- Don't leave cargo runs or game processes going when you report.

## Report
At most 7 lines:
- each scene: its name, its screenshots, and whether each shows what its line says;
- the bugs found, each with its scene and screenshot;
- anything left.
