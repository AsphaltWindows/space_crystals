# Task MQb2: M6's walkthrough, part 2: the Syndicate, and the Cults' M6 additions

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "QA screenshots". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 70 tool calls, a hard limit.** Save your screenshots in `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m6mqb2/`.

M6's QA has a walkthrough up both factions' trees, with every M6 unit and building (`artifacts/director/m6-plan.md > #### MQ: M6's QA`). MQb1 wrote its first half, the GDO's, in `qa/walkthrough/m6/run.sh`. You add the second half to the same script.

## Start
- **Take MQb1's work:** your worktree is fresh from master, so `git reset --hard worktree-agent-a9078001a3c0891c8`. That branch is master plus MQb1's one commit, with `qa/walkthrough/m6/run.sh` and `gen_gdo.py`.
- **Your files:** write your scenes in generators of your own, for example `gen_syndicate.py` and `gen_cults.py`, reusing `gen_gdo.py`'s helpers (`build` for structures, `spawn` for units, `click`, `key`, `drag`, `order`; its header explains the screen mapping). Append your lines at the end of `run.sh`.
- **MQb1's tip:** a debug spawn places a structure at `{"Tile":[x,y]}`; a `Point` is silently ignored for buildings.

## Why
- **The model:** MQb1's scenes in `qa/walkthrough/m6/`, and before them `qa/walkthrough/m5/run.sh` with M5-Mb's brief (`/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m5mb-qa.md`):
  - one scene per line of play, each a QA run (`docs/architecture/qa-mode.md > QA mode`) with its `--commands` and `--input-script` files;
  - screenshots at fixed ticks;
  - a line in `run.sh` for each screenshot, saying what it must show.
- **What each scene shows:** what its slice's Built entry says works (`artifacts/director/plan.md > ## Built`).
- **The earlier slices' QA scenes:** their commands and input files lie beside their screenshots, in `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m6<slice>/` (for example `m6qa1/` for the mines, smoke and Relay, `m6qa2/` for the Specter, the burrow and the Prospector, `m6sl/` for the Laser Battery, `m6cpqa/` for the Pilgrim). Reuse them where they fit, rather than building a scene from nothing.
- **Nested menus:** a shot of a command inside a menu needs the key presses into it, for example the Airstrip's Build Pilgrim, which is W inside a pool kind's menu (Q Plain, then W).

## Goal
1. **The Syndicate's lines of play,** one scene each, under `--fast`, hot-seat where both players act:
   - the Vehicle Assembly with the Assault Bike;
   - the Laser Battery mobile and deployed;
   - the Shadebringer's Sludge and Cover;
   - the Null Chamber and the Vault;
   - the Forge, the Aerospace Assembly, the air doors and the Phantom;
   - the Subterranean Transport loaded, burrowed and surfacing;
   - the Orbital Command and the Prism's Thrust;
   - the Relay, with its targeting in a live game;
   - the Specter's bombing run.
2. **The Cults' M6 additions:**
   - **the Bastion:**
     - the Chop Shop's R greyed with "Requires a Machine Shop", then the Bastion built once one stands;
     - its riders firing on the move;
     - its F Eject All;
     - destroyed, its riders out alive where it stood;
   - the Pilgrim and the Airstrip;
   - the Disciple's Shroud, with the cloud's soft edge, and its Mirage;
   - the Prayer-mobile's Inspire.
3. **Look at every screenshot,** and check that it shows what its line says. Several at a time is fine, for example a contact sheet made with `montage`, if it is installed.
4. **Bugs:** anything that doesn't work as its slice's Built entry says is a bug.
   - Report it with its scene and screenshot.
   - Fix it only if it is a line or two of client or script code; never the sim.

## Checks
- `qa/walkthrough/m6/run.sh` runs from the repository's root, and writes every screenshot its lines name, MQb1's included.
- If you change client code: `cargo test -p space_crystals`, `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Commits
- **Commit after the first scene works,** then amend after each scene, so that nothing is lost if the budget runs out. The final message: `MQb2: M6's walkthrough, the Syndicate's and the Cults' scenes`.
- Every commit message ends with:
  Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- If the budget message comes before the end, amend what you have, marked WIP, and list the scenes left.

## Running beside you
- **MQb1b** (fixing five of the GDO's scenes): `gen_gdo.py` and the GDO's lines of `run.sh`.
- **The Director's gate** on MQe (soak checks).

## Don't
- **The sim:** don't change it. Don't edit anything under `artifacts/`. Don't run the full test suite.
- **MQb1's scenes:** don't change them, unless one breaks on master.
- Don't leave cargo runs or game processes going when you report.

## Report
At most 7 lines:
- each scene: its name, its screenshots, and whether each shows what its line says;
- the bugs found, each with its scene and screenshot;
- anything left.
