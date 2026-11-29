# Task MQb7: M6's walkthrough, its last items

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "QA screenshots". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 45 tool calls, a hard limit.** Save your screenshots in `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m6mqb7/`.

M6's walkthrough is `qa/walkthrough/m6/run.sh`, on master. `gen_gdo.py` writes the GDO's scenes, and `gen_syndicate.py` the Syndicate's and the Cults'. Each scene is a QA run (`docs/architecture/qa-mode.md > QA mode`) with its `*.commands.json` (sim commands) and `*.input.json` (the client's input: keys, clicks). Each screenshot has a line in `run.sh` saying what it must show. `SCENES=<regex>` runs a part.

**Read MQb6's brief first:** `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/mqb6-walkthrough-remaining.md`. Its sections "What the passes so far learned" and "How to work" apply to you, with MQb5's replay test. That test replays a scene's `commands.json` only, not its `input.json`: an order the scene gives by keys and clicks isn't in it.

## Goal, in this order
1. **s9_specter, a scene fault or a bug:** MQb6 found that the scene's D then click never issues an order. With a direct Attack order and auto-targeting off, the debug-spawned Specter flies over its target and drops no bomb (no ProjectileLaunched), and its order ends at about tick 90 with the target at full health.
   - **Setups that work:**
     - the golden `syndicate_specter` (`crates/sim/tests/golden/`);
     - `bomb_run_on` in `crates/sim/tests/air_doors/specter.rs`: a Specter spawned at a point, armed as it comes into the game (it asserts its ammo), bombs a debug-spawned Militant and a Factory.
   - **Compare the scene with them by the replay test:** the target's id, its owner and domain (the Specter bombs Ground only; an underground structure isn't visible to an enemy, so it can't be attacked), the Specter's ammo, and the Specter's Attack key in its panel template (`crates/game/src/command_ui/interface/templates/`).
   - **A scene fault:** fix the scene, and shoot the run and the bomb.
   - **A bug:** report it with a failing sim test, marked `#[ignore = "..."]` with the bug's one-line description, and don't fix the sim.
2. **c4_disciple, its Mirage shot:**
   - with auto-targeting on, the Peacekeeper next to the Disciple kills it at tick 123;
   - Shroud drains 5 energy a second, so after it the Disciple has too little left for Mirage's 50.
   - **Check Mirage's key and how it is aimed** in the Disciple's panel template (a key, then a click, or the other way round), and give it from the scene's input with energy to spare.
3. **g4_factory:** confirm the blast's shot at tick 112. A merged change gave the Twister a V, Cancel Purchase, shown while a purchase is queued: bring up to date any line that names its panel.
4. **g10_dragonfly:** re-shoot it. The cursor is now moved off at tick 1000.
- **Then** run the whole `run.sh` once, and check that every line's screenshot is written.

## Checks
- `qa/walkthrough/m6/run.sh` runs from the repository's root and writes every screenshot its lines name.
- If you add an ignored test: `cargo test` for its program, `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Commits
- **One commit:** `MQb7: M6's walkthrough, its last items`. Commit once the first item is done, and amend after each.
- Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- If the budget message comes before the end, amend what you have and list what is left.

## Running beside you
- **SU**, a sim change to an unarmed Specter's orders (`gate/orders.rs`, `sim/aircraft.rs`, the Tunnel's Eject) and maybe the client's Attack condition. An armed Specter's bombing run doesn't change. A scene with an unarmed Specter may behave differently once SU merges.

## Don't
- **The sim:** don't change it. Don't commit the throwaway tests.
- Don't edit anything under `artifacts/`. Don't run the full test suite.
- Don't leave cargo runs or game processes going when you report.

## Report
At most 6 lines:
- s9: its cause, and done or what is left; a bug, with its test;
- c4, g4 and g10: done, their causes if broken, or what is left;
- the whole run: every screenshot written or not;
- anything left.
