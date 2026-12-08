# Task M8b: detection in the client: outlines, the refraction, revealed objects (design changes 0535, 0553)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, context and handoff apply. **Your phase is the client's** (`crates/game`): the sim's side is built (M8a, the Observer E6); add to the sim at most a read-only query the client lacks, no state.

## The design
- `systems/mechanics/stealth_and_detection.md` (37 lines, all of it): Hidden (the owner's outline; not on the map or the minimap for others), `> Invisible units show as a refraction`, Detection (revealed while inside a detector's radius, hidden again at once on leaving).
- `factions/colonists/units/observer.md > Stealth and detection`; the outline as first built: `factions/syndicate/units/subterranean_transport.md` (burrowed); `systems/controls/hud.md > Minimap`.
- **The change entries** `artifacts/designer/changes/0535-stealth-detection-observer.md` (the client's items: its owner sees it as an outline; a revealed object appears for the detector's owner, who can attack it, and disappears again when the detector moves away) and `0553-invisible-units-refraction.md` (its whole Verification). 0553 supersedes 0535's "not drawn" for an enemy's invisible unit in your sight: it is a refraction.

## As built
- **The sim** (M8a): `sc_sim::vision::hidden` (`hidden_from(object, vision, player)`, `Hiding`, `hides_from`), `PlayerVision::object_box_state` (it honours the revealed set), `ObjectDef::always_invisible` and `detection_radius`; `SimEvent::Died` says whom the dead object was revealed to. Read their module docs.
- **The client:**
  - `crates/game/src/object_render.rs`: a burrowed unit is drawn as an outline (`burrowed`, `units::burrowed_mesh`, the blending material): its owner sees it so, others only while it is detected. Generalise that arm to an always-invisible unit (the M7 plan's reading).
  - Picking: `crates/game/src/selection/pick.rs` (`Selectables`, `in_box`, the click's pick) and `selection/rules.rs`; the commands' targets: `crates/game/src/command_ui/resolution.rs`.
  - The minimap: `crates/game/src/hud/minimap.rs`. Deaths: `combat_effects.rs` (`DeathMarker::seen`, `shows_death`) and `viewer_events.rs`.
- **The client's tests:** `crates/game/tests/` (the `game` program; `tests/commands/portals.rs` spawns an Observer; its helpers in `tests/commands/main.rs`; note that the HUD's top bar covers the top of the world view in those tests, so keep clicks and boxes below about view y 700 there).

## Goal
1. **Its owner's invisible unit** (the Observer) is drawn as an outline, as a burrowed unit is; selectable and commanded as now.
2. **An enemy's invisible unit**, not detected by the viewer, on a tile the viewer sees: a **refraction**, a faint blur or distortion in its shape (a placeholder look), moving or still. No click, box or command picks it up (a right-click on it acts as on the ground there); not on the minimap. Where the viewer has no vision: nothing.
3. **Revealed** by a detector of the viewer's (or of a player sharing vision): drawn normally, selectable as an enemy object, a target for Attack, on the minimap. Out of the radius: back to a refraction (an invisible unit) or nothing (an underground object), at once.
4. **Underground hidden objects** (a Twister mine, a Syndicate expansion, a lowered Laser Turret, a burrowed Subterranean Transport) not detected: nothing at all, as now; check it.
5. **Deaths:** a hidden object's death shows where it shows today, and to a player it was revealed to; check that an undetected Observer's death shows its owner and no enemy.
6. **The docs:** the client's architecture doc for drawing objects (`docs/architecture/`, where the burrowed outline is documented) and your modules' docs.

## Tests (the client's, headless)
0553's Verification and 0535's client items:
- an enemy Observer in the viewer's sight with no detector near: a refraction drawn, at its position as it moves; a click on it and a box over it select nothing; Attack on it isn't offered (the click resolves as on the ground); not on the minimap;
- out of the viewer's sight: nothing drawn;
- the viewer's own Observer: an outline; a Relay Array's or Observer's detection near an enemy Observer: drawn normally, selectable, attackable, on the minimap; moved away: a refraction again;
- an enemy Twister mine in the viewer's sight, undetected: nothing drawn; detected: drawn and attackable.

## Checks
- **While you work:** `cargo test -p space_crystals --lib` and `cargo test -p space_crystals --test game`.
- **At the end, once each:**
  - `cargo test --workspace --no-fail-fast` to the end (no golden may move);
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations` and `cargo test -p space_crystals --test game playtest_docs`.
- **Not run by you:** the seed sweep, the perf A/Bs, QA shots (the Director takes them).
- One cargo command at a time.

## Running beside you
- **E3-2** finishes the Heavy Portal: the client's tests in `crates/game/tests/commands/portals.rs`, the command panel (`command_ui/interface/`: templates and their tests), `hud/info_panel.rs`, `kinds/`, the panel snapshot, the controls doc, `docs/playtest/m3.md`, `docs/architecture/sim-scenarios-and-tests-factions.md`. Keep out of those; put your client tests in a test file of your own.
- **E4** (the Lancer) may start while you work: the sim's defs, `kinds/colonists/`, the panel's templates, its own tests.

## Commits
- **One commit:** `M8b: detection in the client (0535, 0553)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once the outline and the refraction draw, and amend as you go. When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design:** don't change its rules. No sim state; no change to what the sim reveals.
- **Goldens:** don't re-bless any.
- **Paths:** don't write into the main checkout or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 8 lines: the outline; the refraction (its look, how picking and the minimap leave it out); revealed objects; underground objects and deaths (as found, or fixed); any sim query added; the tests; the checks and anything left.
