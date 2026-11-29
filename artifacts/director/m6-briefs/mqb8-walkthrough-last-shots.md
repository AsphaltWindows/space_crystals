# Task MQb8: M6's walkthrough, its last shots

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "QA screenshots". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 70 tool calls, a hard limit.**

M6's walkthrough is `qa/walkthrough/m6/run.sh`, on master. `gen_gdo.py` writes the GDO's scenes, and `gen_syndicate.py` the Syndicate's and the Cults'. Each scene is a QA run (`docs/architecture/qa-mode.md > QA mode`) with its `*.commands.json` (sim commands) and `*.input.json` (the player's input), and each line it shoots names its screenshot. `SCENES=<regex>` runs only the scenes it matches.

**Read MQb6's brief first:** `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/mqb6-walkthrough-remaining.md`. Its sections "What the passes so far learned" and "How to work: diagnose by the sim, then shoot" apply to you. Also from MQb7:
- s9's Specter now comes in straight. A Specter whose target lies inside its turning circle loops round, and a lone one can lose sight of its target on the way and end its Attack, as designed (`systems/controls/command_behaviors.md > AttackingObject`).
- c4's Disciple must not stand by the Peacekeepers; Mirage is F, cast at once; the scene stops Shroud's drain first.
- MQb5's throwaway replay test for any scene's commands: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m6mqb5_qa_replay.rs`.

Since MQb7, these looks and behaviours were merged. Each is a placeholder look until the art pass, so a screenshot shows that it is drawn, not how well:
- **The Twister's mine** (`factions/gdo/units/twister.md > Mines`): once set off, a bar under it while its fuse burns down, to its owner only; no red any more. A queued Lay Mine marks its point in green.
- **The Prospector** (`factions/gdo/units/prospector.md > Deploy into Outpost (ability)`): a queued Deploy into Outpost shows the Outpost's ghost at its site, and no point marker.
- **The Shadebringer's smoke** (`factions/syndicate/units/shadebringer.md > Cover (toggle)`): a light, pale grey-white haze; its owner's units inside it show, and aircraft are drawn over it.
- **The Laser Battery's Relay** (`factions/syndicate/units/laser_battery.md > Relay (ability, deployed only)`): while it aims, the pointer over a Prism it can reach is pale yellow with two linked rings in its corner.
- **An unarmed Specter** (`factions/syndicate/units/specter.md > Attack`): with no Tier 3 Tunnel, an Attack or Attack Ground is taken, then dropped when its turn comes, with "Out of ammo"; with nothing else queued, it circles.
- **The Specter's bomb** (`factions/syndicate/units/specter.md > Looks`): while it falls, its owner alone sees a ring closing in on its landing spot, with a cross.
- **Ammo** (`systems/controls/hud.md > Ammo display`), to the unit's owner alone:
  - the InfoPanel's line: "Bomb: 1/1" or "Unarmed" for the Specter, "Missiles: 5/5" for the Hornet and the Dragonfly;
  - pips under each portrait while several objects are selected;
  - pips under the aircraft itself whenever it has ammo, alone when it is undamaged and not selected.
- **The Subterranean Transport** (`factions/syndicate/units/subterranean_transport.md > Looks`):
  - a bar under it while it burrows or surfaces;
  - a pale cyan outline of the spot it has reserved while it surfaces;
  - burrowed, drawn as an outline to its owner.

## Goal, in this order
1. **s9_specter:**
   - the straight bombing run and its bomb, with the landing marker to its owner while the bomb falls;
   - the InfoPanel's ammo line for the selected Specter, full and then "Unarmed";
   - the unarmed Specter's A: taken, then dropped with "Out of ammo", the Specter circling.
2. **c4_disciple:** the Mirage shot.
3. **g4_factory:**
   - the fuse bar between the trigger and the blast, and the blast at tick 112;
   - bring up to date any line that names the Twister's panel: its V, Cancel Purchase, shows while a purchase is queued;
   - a queued Lay Mine's green point.
4. **g6_outpost:** a queued Deploy into Outpost's ghost at its site.
5. **g10_dragonfly:** re-shoot it (its cursor is moved off at tick 1000); the Dragonfly's ammo pips.
6. **s3_shade:** the smoke's haze, with a unit of its owner inside it.
7. **s8_relay:** the Relay pointer over a Prism the Battery can reach.
8. **s6_transport:** the burrow or surface bar, the reserved spot's outline while it surfaces, and a burrowed Transport's outline to its owner.
9. **The multi-selection's ammo pips:** two or more aircraft selected (g9_airfield's, or a scene of yours), their squares' pips.
- **Then** run the whole `run.sh` once, and check that every line's screenshot is written.

Each item: say in its line what the shot shows. If a look or behaviour doesn't show, find out by the sim and the replay test whether the scene is at fault (fix it) or the game (report it, with a failing test marked `#[ignore = "bug: ..."]` and the bug's one-line description; don't fix the game).

## Checks
- `qa/walkthrough/m6/run.sh` runs from the repository's root and writes every screenshot its lines name.
- If you add an ignored test: `cargo test` for its program, `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Commits
- **One commit:** `MQb8: M6's walkthrough, its last shots`. Commit once the first item is done, and amend after each.
- Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- If the budget message comes before the end, amend what you have and list what is left.

## Don't
- **The game:** don't change the sim or the client. Don't commit the throwaway tests.
- Don't edit anything under `artifacts/`. Don't run the full test suite.
- Don't leave cargo runs or game processes going when you report.

## Report
At most 8 lines:
- each item: done, or what is left and why; a bug, with its test;
- the whole run: every screenshot written or not;
- anything left.
