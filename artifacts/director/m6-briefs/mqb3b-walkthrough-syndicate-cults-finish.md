# Task MQb3b: Finish the Syndicate's and the Cults' half of M6's walkthrough

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "QA screenshots". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 70 tool calls, a hard limit.** Save your screenshots in `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m6mqb3b/`.

M6's walkthrough is `qa/walkthrough/m6/run.sh`, with two generators: `gen_gdo.py` (the GDO's scenes) and `gen_syndicate.py` (the Syndicate's s1 to s9 and the Cults' c1 to c5). Each scene is a QA run (`docs/architecture/qa-mode.md > QA mode`) with its `*.commands.json` and `*.input.json`, and a line in `run.sh` for each screenshot, saying what it must show. `run.sh` takes `SCENES=<regex>`, so `SCENES='^[sc]' qa/walkthrough/m6/run.sh` runs only the Syndicate's and the Cults'.
- **MQb2's brief** (`/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/mqb2-walkthrough-syndicate-cults.md`): its goal and rules stand.
- **Its shots** are in `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m6mqb2/`, with the contact sheets `shS.jpg` and `shC.jpg`.
- **The earlier slices' QA scenes** lie beside their screenshots, for example `m6qa2/` for the Specter, `m6cpqa/` for the Pilgrim. The goldens' scenes show working setups too: `crates/sim/tests/golden/` (`syndicate_specter.rs`, `syndicate_burrow.rs`, and others).

## Start
Your worktree is fresh from master. Take the walkthrough's branch with `git reset --hard <the branch the Director names in your prompt>`: that is master plus the walkthrough's commits.

## What is done
- All 17 scenes run, but MQb2 saw them only in contact sheets.
- **Shown:** s3 (the Sludge's trail, the Cover panel), s4 (the Vault, the Null Chamber), s8 (the Relay's beams to a Prism).

## Goal
1. **Scenes that don't show their lines:**
   - **s6_transport:** surfacing says "No free unit inside": the Guards never boarded. Get them in, then show it burrowed and surfacing.
   - **s7b and s9:** the Prism's Thrust and the Specter's bombing run don't show.
   - **s1_vehicle:** no Assault Bike is out at tick 900.
   - **The Cults' c1_bastion_req, c1b_bastion_built and c3_pilgrim:** Q on the Chop Shop or the Airstrip only says "No free unit of that kind", so the menu doesn't open. A conversion menu needs a free Recruit in the building. Give it one, then show:
     - the Chop Shop's greyed R with "Requires a Machine Shop";
     - the Bastion built once a Machine Shop stands;
     - the Airstrip's Pilgrim.
   - **For each:** find out whether the scene or the game is at fault. The slice's Built entry (`artifacts/director/plan.md > ## Built`) and its tests show what works and how it is set up.
2. **Lines to confirm:**
   - s2: the Laser Battery firing;
   - s5: the air doors and the Phantom;
   - s7: the Prism;
   - c2_bastion_ride, c2b_bastion_dies, c4_disciple and c5_prayer: they run but nobody has looked at them closely.
3. **Look at every shot,** at full resolution:
   - crop the region a line is about (`magick in.png -crop WxH+X+Y +repage out.png`), several crops to a contact sheet;
   - a whole screen shrunk to a tile is too small to judge;
   - check that each shows what its line says, and tune the shot ticks.
- **Bugs:** anything that doesn't work as its slice's Built entry says is a bug. Report it with its scene, its screenshot, and where the code or a test shows the cause. Fix it only if it is a line or two of client or script code; never the sim.

## Checks
- `SCENES='^[sc]' qa/walkthrough/m6/run.sh` runs from the repository's root and writes every screenshot the Syndicate's and the Cults' lines name.
- If you change client code: `cargo test -p space_crystals`, `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Commits
- **One new commit** on top of the branch: `MQb3b: M6's walkthrough, the Syndicate's and the Cults' scenes finished`. Amend it as each scene is done.
- Every commit message ends with:
  Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- If the budget message comes before the end, amend what you have and list what is left.

## Running beside you
- **MQb3a** (the GDO's scenes): `gen_gdo.py` and the GDO's lines of `run.sh`. Keep your edits to `gen_syndicate.py` and the lines at the end of `run.sh`.

## Don't
- **The sim:** don't change it.
- Don't edit anything under `artifacts/`. Don't run the full test suite.
- Don't leave cargo runs or game processes going when you report.

## Report
At most 7 lines:
- each scene worked on: its cause, the scene's or the game's, and the fix or the bug;
- the lines confirmed, and those that aren't;
- anything left.
