# Task M7a-2: a targeted cast that replaces a cast approach (design change 0559), a perf fix for the Regeneration Field, then Stasis's "frozen in time" (0538, its Stasis Shield)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` or other briefs. **Your phase is a mechanic** in the sim, the second of three on Stasis. Keep tool output short (head, grep, cut, `-q`), and read files by the lines you need.

## Your starting point
Your worktree starts at origin/master. Bring in the work the Director is gating now: `git merge --ff-only worktree-agent-a00e29da924724327` (E8a-2, the client's targeting of a targeted cast, and **M7a-1**, Stasis's cast and freeze). If the gate finds something, the Director tells you. Read `crates/sim/src/stasis.rs`'s module docs first: M7a-1's design as built.

## Part 1, its own commit: design change 0559 (it answers the Director's Q0235)
- **The design:** `artifacts/designer/changes/0559-targeted-cast-like-a-turret.md` and `systems/mechanics/energy_and_effects.md > Cast archetypes > Targeted unit cast` (Casting and the caster's orders).
- **As built (M5a):** a targeted cast given without Shift in range (or with no range) casts at once and keeps the caster's orders; out of range, the approach replaces its orders and it stands after casting (`crates/sim/src/sim/cast_on.rs`, `crates/sim/src/orders/cast_on.rs`).
- **The change:** a non-Shift targeted cast given while the caster's current order is a cast approach (`OrderKind::CastOn`) replaces that order and the queue, even when the new target is in range: it casts at once and stands. Orders that aren't a cast approach are kept, as built.
- **The tests** (`crates/sim/src/sim/cast_on/tests.rs` or beside the Overcharge's): 0559's four Verification items, on `TestDef` casters (an Overcharge on the Shield Battery's numbers: 50 energy, cast range 6 grid units; a Transport with no range).
- **Ahead, not yours** (0560, queued as M10): every caster gets a cast source with a CastArc (360° for these casters; 90° for the Prayer-mobile, whose Suppress becomes a cast aimed at a point). Keep the rule "does a non-Shift cast keep the caster's orders" in one function, so that M10 can extend it to a turn.
- **Commit:** `M7a-2a: a cast replaces a cast approach (0559)`.

## Part 2, its own commit: the fields on without walking every object (M6b's perf)
- **The cost:** `crate::regeneration_field::Fields::on` (called by `shields::step`) walks every object each tick, even when no field is on anywhere: +1.8% on `structures_perf` on a quiet machine.
- **The fix:** a tick with no field on walks nothing. For example, a `BTreeSet<ObjectId>` on the Sim of the casters whose field was switched on (`regeneration_field::switch`): a superset. `Fields::on` reads only those, in id order as now, skipping an id that is off, gone or in stasis (Part 3), and pruning one that is off or gone. Rebuilt at load (or lazily), neither saved nor hashed: it changes no outcome. Your design if better, with the same cost.
- **No behaviour change:** the `regeneration_field` tests pass unchanged; one new test: a field switched on, saved and loaded, still regenerates the Shields around it.
- **Commit:** `M7a-2b: the fields on without walking every object (M6b's perf)`.

## Part 3: Stasis, frozen in time
- **The design:** `factions/colonists/units/shield_battery.md > Stasis Shield`: its "Frozen in time" and "Energy in stasis" lines; `artifacts/designer/changes/0552-stasis-transport-edge-cases.md` (its energy and drain toggle items).
- **Where:** M7a-1's handoff puts every pause at the per-unit check `crate::stasis::holds(o)`: `shields::step` and the HP regeneration; `energy::step`, `buffs::step` and the drain toggles (`crate::regeneration_field`, `crate::patches::tank`); the attack clocks; `sim/transform.rs`; production; `toggle` (a Weapon Conversion under way).
- **Goal:** while a unit is in stasis:
  1. no HP or Shield regeneration, whatever the source (natural, a Regeneration Field's aura, the Shrine's);
  2. no energy regeneration; a drain toggle that is on stays on but is paused: no drain and no effect (a Battery's aura gone; a Shadebringer's Sludge or Cover, `crate::patches::tank`, laying nothing), and it resumes when stasis ends;
  3. its timed effects pause and resume with the time they had left (shift each `until` forward a tick for each tick in stasis, or keep the time left: your choice, documented);
  4. an attack sequence under way (aim, firing, cooldown, reload) stops where it is and resumes after;
  5. a transformation (a Drone deploying, a Weapon Conversion) and any production progress on a unit stop where they are and resume after.
- **The tests** (`crates/sim/src/sim/stasis/tests.rs`, beside M7a-1's): one per pause, each checking the value before, during (unchanged over the 128 frames) and after (going on from where it stopped); 0538's "its shields/HP don't regenerate"; a Battery in stasis with its field on (no drain, no aura, both back after); save and load mid-stasis with a paused buff (the same state and hash).
- **Commit:** `M7a-2: Stasis, frozen in time (0538)`.

## Behaviour, goldens, perf
- **Goldens:** none may move. A golden that moves is a bug: stop and report it.
- **Perf:** a tick with no unit in stasis costs what it does now (one cheap check where a unit is stepped). The Director runs the A/B.

## Checks
- **While you work:** `cargo test -p sc_sim --lib -- cast_on stasis buffs shields energy` and your own tests.
- **At the end, once each:**
  - `cargo test --workspace --no-fail-fast` to the end;
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations`.
- **Not run by you:** the seed sweep and the perf A/Bs. One cargo command at a time.

## Running beside you
- **E8b** (the Transport's minimap pick, shimmer and golden): the client's `command_ui/systems.rs`, `hud/minimap/`, `object_render/`, `crates/game/tests/commands/`, and a new golden in `crates/sim/tests/golden/`. Keep out of those.

## Commits
- Three commits, as above, in that order, each amended as you go, each message ending with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- When the Director's context message comes, commit what you have, marked WIP, and report what is left.

## Don't
- **The design:** don't change its rules or numbers. Don't build M7b's part: orders held and resumed, Transports and carriers refusing a unit in stasis, aircraft holding their point, crushing and blocking, the look.
- **Goldens:** don't re-bless any.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 9 lines: 0559's change and its tests; the fields' set; each pause (where, how the timed effects keep their time); the tests; the checks and anything left; the handoff for M7b.
