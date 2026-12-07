# Task E6: the Observer, the Colonists' invisible flying detector (design change 0535, its unit)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, budget and handoff apply. **This is an entity phase**: you assemble a unit from what exists; stealth and detection are built (M8a). **Your budget is 65 tool calls, a hard limit.**

## The design
- **The unit:** `factions/colonists/units/observer.md` (30 lines, all of it): air, a HoverCraft, always invisible, a detector, unarmed; its placeholder stats (cite the heading above them: the design-citation test checks headings), its cost and hotkey, its panel.
- **The change entry** `artifacts/designer/changes/0535-stealth-detection-observer.md`: its Verification is your acceptance, except what a player sees of an invisible unit (the owner's outline, the enemy's refraction: M8b, a later phase).
- **The Robo Portal:** `factions/colonists/structures/robo_portal.md` (its W; units leave in any direction, `> Portals > Portal Exits` in the Colonists docs).
- **Stealth and detection:** `systems/mechanics/stealth_and_detection.md` (for the rules the tests check).

## As built
- **How to add a unit:** `docs/architecture/adding-a-unit-or-structure.md` (read it whole). Append `Observer` at the end of `kind_registry!` (`crates/sim/src/defs.rs`).
- **Stealth and detection** (M8a): `ObjectDef::always_invisible` and `ObjectDef::detection_radius` (`crates/sim/src/defs.rs`); `crates/sim/src/vision/hidden.rs` (`Hiding::of`), `vision/detection.rs` (`PlayerVision::detected`); their tests show how a hidden object is set up and found (grep `always_invisible` in `crates/sim`).
- **Models to copy:** a HoverCraft air unit (grep `HoverCraft` in `crates/sim/src/defs/`); the Robo Portal's def and its Drone recipe (`defs/colonists/structures/robo_portal.rs`), and a recipe with `requires` (the Bio Portal's Slinger, `defs/colonists/units/slinger_missile.rs`, `RECIPE`). The Robo Portal's client panel: `crates/game/src/command_ui/interface/templates/colonists/robo_portal.rs`, whose W is today a greyed `Planned::Scout` (`templates/planned.rs`).
- **Panels:** the BasicCombatUnit template offers each command the type can use and greys the rest (`templates/offers.rs`); the Slinger (Missile)'s greyed D is the precedent.
- **Generated files:** the panel snapshot (`crates/game/src/command_ui/interface/tests/panels.snapshot.txt`, `SC_BLESS=1`) and the controls doc (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs::controls`).

## Goal
1. **The def,** `crates/sim/src/defs/colonists/units/observer.rs`: air, HoverCraft, Silhouette, SeparationRadius, MaxHP, MaxShields, armour, Groupable true, BeaconCapacityCost 1, SightRange 11 and DetectionRadius 10 (grid units), always invisible, unarmed; trained at the Robo Portal's W for 75 Space Crystals over 320 frames, only while its owner has a Relay Array.
2. **Out of the Robo Portal:** an air unit leaving the portal as its units leave (any direction); check it rises and flies to the rally point, and that a Drone still leaves as before.
3. **The Robo Portal's panel:** W is the Observer (`Planned::Scout` goes), greyed with its requirement until a Relay Array stands, as the Bio Portal's Slinger is.
4. **The Observer's panel:** the BasicCombatUnit template without attack commands (Move, Hold Position, Patrol, Stop live; Reverse, Attack, Attack Ground greyed); right-click Move, Follow on a unit.
5. **Its client kind:** a placeholder look like the other Colonists units', label `OB`, drawn for its owner as other own units are (the outline and the enemy's refraction are M8b's).
6. **The display names** (0534): wherever the old "Scout" name shows (the Robo Portal's button, its hint, the guides: grep `Scout` in `crates/game` and `docs/playtest`), it becomes "Observer".
7. **The computer players** (`crates/ai`): only what no longer compiles.

## Tests
- **The sim** (a test file of your own under `crates/sim/tests/`, in the program that holds the Colonists' tests; `tests/slinger.rs` is the nearest model): W is refused without a Relay Array and trains with one, for its cost and time; a finished Observer's stats; it leaves the portal and flies; 0535's Verification, the sim's part: an enemy can neither select nor target it, even inside its own units' sight; area damage centred on it still hurts it; flown to within 10 grid units (centre to edge) of a hidden enemy object (a Twister mine, or a Syndicate expansion underground), the object becomes targetable by the Observer's owner, and is lost again (attackers drop it) when the Observer moves away.
- **The client:** the Robo Portal's W greyed without a Relay Array and live with one; the Observer's panel.
- **One golden,** `colonists_observer`, with the other Colonists goldens: a Relay Array, then an Observer flown over a hidden enemy object. No other golden may move.
- **QA shots** at 720p (`docs/architecture/qa-mode.md`; units spawn at a world `Point`, buildings at a `Tile`): the Robo Portal's panel with and without a Relay Array; an Observer selected (its panel, its InfoPanel name); an Observer flying over an enemy Twister mine that a Colonists unit then attacks. Look at each PNG yourself; give their paths in your report.
- **The docs:** `docs/architecture/sim-scenarios-and-tests-factions.md` (the Colonists' part), the regenerated controls doc, the panel snapshot, and the guides' lists of what is greyed (`docs/playtest/m3.md`).

## Checks
- **While you work:** the program with your sim tests, and `cargo test --workspace --test game`.
- **At the end, once each** (by about 50 of your calls):
  - `cargo test --workspace --no-fail-fast` to the end;
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations` and `cargo test -p space_crystals --test game playtest_docs`.
- **Not run by you:** the seed sweep and the perf A/Bs.
- One cargo command at a time.

## Running beside you
- **A sim mechanic** (M3b, a unit's second weapon) works in `crates/sim/src/combat*`, `orders/*`, `kept_reloads.rs`, `sim/gate/orders.rs`, `ruleset/check.rs`, `defs/units.rs` (a new `UnitDef` field), and the client's `templates/offers.rs`, `templates.rs`, `command_ui/resolution.rs` and `combat_effects/`. Keep out of those; an unarmed unit needs none of them.

## Commits
- **One commit:** `E6: the Observer (0535, 0534)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once the Observer trains, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP, and list what is left.

## Don't
- **The design:** don't change its numbers. Don't build the outline or the refraction (M8b), the Transporter (the Robo Portal's E stays planned) or any detector for another faction.
- **Goldens:** re-bless none but your new one.
- **The placeholders list** (`docs/playtest/placeholders.md`): don't regenerate or commit it.
- **Paths:** don't write into the main checkout or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 8 lines: the def and its kind's place; the recipe and its requirement; leaving the portal; the panels and the names; the client kind; the tests and the golden; the shots' paths and what they show; the checks and anything left.
