# Task E6-2: finish the Observer (design change 0535): its golden, two tests, the commit

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments and budget apply. **Your budget is 40 tool calls, a hard limit.** Keep tool output short (head, grep, cut, `-q`).

## Your starting point
Your worktree starts at origin/master (bb6362b1). Bring in the work: `git merge --ff-only worktree-agent-aa7c287a37face02d` (one WIP commit, `f22527f9`, on bb6362b1): E6, the Observer, the Colonists' invisible flying detector. Its brief, for what it was to build: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/e6-observer.md`. The design: `factions/colonists/units/observer.md`; 0535's Verification (`artifacts/designer/changes/0535-stealth-detection-observer.md`).

## What the WIP commit has (its author's report)
`crates/sim/src/defs/colonists/units/observer.rs` (`ObjectKind::Observer`, last in `kind_registry!`); the Robo Portal's W recipe (75 SC, 320 frames, requires a Relay Array); its panels (the Robo Portal's W, the Observer's: no attack commands, as the Prospector's); its client kind `OB`; the names; `crates/sim/tests/observer.rs` (4 tests, passing); the client test in `crates/game/tests/commands/portals.rs`; the panel snapshot and the controls doc regenerated.

## Goal
1. **Area damage on it** (0535: area damage centred on it still hurts it): beside `an_invisible_unit_is_hidden_from_the_enemy_but_not_from_area_damage` in `crates/sim/src/vision/detection/tests.rs`, a test with the real `ObjectKind::Observer` as the target, hurt by an area attack that can hit air (a `TestDef` attacker with an Air or Universal AoE attack fired at the ground or at a unit beside it), while no enemy scan or Attack can take the Observer.
2. **It leaves the portal flying:** in `crates/sim/tests/observer.rs`, assert that a trained Observer is in the air (its domain and its altitude) as it leaves, and flies to the rally point.
3. **The golden** `colonists_observer`, with the other Colonists goldens (`crates/sim/tests/golden/`, `colonists_skysling` is the latest model: its scenario in the Colonists file, its test in `main.rs`, the golden count and the list in `main.rs`'s docs and in `docs/architecture/replays-and-golden-hashes.md`): a Relay Array stands; the Robo Portal trains an Observer; it flies over a hidden enemy object (a Twister mine, or a Syndicate expansion underground) that a Colonists unit then attacks. No other golden may move: one that does is a finding, report it, don't re-bless it.
4. **The commit:** amend into one commit named `E6: the Observer (0535, 0534)`, with a body of a few lines (the unit, its recipe, its panels, the tests and the golden), ending with:
   Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
   Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

## Checks
- **While you work:** the program holding `observer.rs` and the golden program (find them in `crates/sim/Cargo.toml`), `cargo test -p sc_sim --lib -- vision::detection`.
- **At the end, once each:** `cargo test --workspace --test game` (the client's tests, unchecked since the last fix) and `cargo fmt --all -- --check`. The Director's gate runs the rest.
- One cargo command at a time.

## Running beside you
- **M3b-2** finishes a unit's second weapon in `crates/sim/src/combat*`, `orders/*`, `kept_reloads.rs`, `ruleset/`, the client's `templates/offers.rs`, `templates.rs`, `command_ui/resolution.rs`, `combat_effects/`. Keep out of those.

## Don't
- Change no number or rule of the design; re-bless no golden but your new one.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 6 lines: the area-damage test; the flight out of the portal; the golden (what it plays); the checks; anything left.
