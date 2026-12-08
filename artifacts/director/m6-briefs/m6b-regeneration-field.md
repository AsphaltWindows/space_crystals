# Task M6b: the Regeneration Field, a drain toggle on a unit's energy that speeds its owner's Shields around it (design change 0538, its Regeneration Field)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` whole (its "Determinism" and "Tunables" sections at most) or other briefs. **Your phase is a mechanic** in the sim; the Shield Battery itself, its D button and its look are a later phase's (E11). Keep tool output short (head, grep, cut, `-q`), and read files by the lines you need.

## First: design change 0555 (it answers the Director's Q0238), its own commit
- **The design:** `artifacts/designer/changes/0555-overcharge-through-transformation.md` and `factions/colonists/units/shield_battery.md > Overcharge` (Through a transformation): a unit switching forms keeps its Overcharge (the raised maximum and the time left); a unit becoming a building loses it at once, its Shields cut down to the new maximum, as at a wear-off.
- **The change:** `overcharge::holds` (`crates/sim/src/overcharge.rs`) to units only, its doc no longer a placeholder (and the module docs' line on it). `Sim::change_kind` (`crates/sim/src/sim/kinds.rs`) clamps the Shields with `overcharge::raise` before `buffs.rs` drops the buffs the new kind doesn't hold (`o.buffs.retain(...)`, about line 393): make the clamp see the buffs that stay.
- **The tests** (`crates/sim/src/sim/overcharge/tests.rs`): `a_drone_deploying_into_a_beacon_keeps_it` (line 234) rewritten to 0555's second Verification item; its first item added (a unit converting its weapon keeps the raise and the time, and it wears off on schedule: a Rifle Legionnaire's or a Slinger's conversion, `defs/colonists/units/slinger_rifle.rs`, or `TestDef`s with Shields).
- **Commit it first, on its own:** `M6a-3: Overcharge ends when its unit becomes a building (0555)`, then go on with the Regeneration Field in a second commit.

## The design
- `factions/colonists/units/shield_battery.md > Regeneration Field` (5 lines), and its placeholder stats' Energy and Regeneration Field lines, for your test caster's numbers: MaxEnergy 200, 50 at the start, 0.75 a second; the field drains 2 energy a second, needs 10 to switch on, reaches 5 grid units from the caster's centre, and makes Shields regenerate ×3 (12 a second at the base 4).
- `systems/mechanics/energy_and_effects.md > Drain toggle` (5 lines).
- **The change entry** `artifacts/designer/changes/0538-shield-battery.md`: its Verification's Regeneration Field item is your acceptance (on a `TestDef` caster).
- **Open with the Designer** (`artifacts/director/questions/Q0240-battery-energy-regeneration-under-its-field.md`): whether the caster's energy goes on regenerating while the field is on. Build its option 1 (it goes on: a net fall of 1.25 a second), in one place that is easy to change.

## As built
- **Energy:** `crates/sim/src/energy.rs` (read its module docs: `Object::energy` in fixed point, `step`, `spend`, `has`, `per_tick`); the Disciple's Shroud drains it each tick and ends at a dry pool (`orders::shroud`).
- **Drain toggles:** the Shadebringer's (`crates/sim/src/patches/tank.rs`, its module docs: `switch`, a drain each tick, an empty tank switching every toggle off; `Ability::Sludge { on }` in `crates/sim/src/command.rs`, dispatched by `Sim::use_ability` in `crates/sim/src/sim/modes.rs`; the gate's `Reject::TankEmpty`). Its toggles are a capability (`crate::sim::capabilities`), saved and hashed only when present: the model for your state.
- **Spells:** `crates/sim/src/defs/spells.rs` (`SpellDef::{Shroud, Cast, Mirage, OnUnit}`, `SpellDef::needs`; `UnitDef::spells`).
- **Shields:** `crates/sim/src/shields.rs` (`step`: 0.25 a tick, no delay after damage, up to `Object::max_shields`, which an Overcharge raises: `crate::overcharge`, M6a).

## Goal
1. **The def:** `SpellDef::Field(FieldDef { drain, needs, radius, factor })`: energy a second, the least energy to switch on, grid units from the caster's centre, the regeneration's multiplier.
2. **The press:** `Ability::Field { on: bool }`, a toggle press as the Sludge's: it keeps orders, isn't queueable, applies in the commands phase. Switching on is refused below `needs` (a `Reject` the client can name) and for a unit whose type has no field; a press that changes nothing does nothing.
3. **The drain:** while on, `drain` a second from the caster's energy, each tick, exactly (the pool's fixed point); its regeneration goes on (Q0240, one place); a tick that empties the energy switches the field off.
4. **The aura,** in the shields step: an object on the map of the caster's owner, with Shields, whose centre is within `radius` of the caster's centre, regenerates × `factor`; under several fields, the highest factor, never multiplied; up to its maximum (an Overcharge's raised one included). The caster's own Shields too; another player's objects and objects without Shields never.
5. **What else switches it off:** only what the docs name (the player, the empty energy, the caster gone). A caster frozen in a Transport's delay keeps it on, its aura where the caster is; a stasis is a later phase's (M7).
6. **The state, save and hash:** the field's state on the unit (a capability, as the tank's toggles), saved and hashed only while on, so that no golden moves.
7. **`Ruleset::check`:** refuses a field whose drain, radius or factor isn't above 0, or whose `needs` is below 0.
8. **The client:** only the least it needs to compile (an arm where it matches over `Ability` or `SpellDef`; a name for a new refusal). No button and no look: E11's.
9. **The docs:** `docs/architecture/combat.md` (beside the Overcharge's entry: the Shields' regeneration under a field), `crate::energy`'s module docs (its spending), and your modules' docs.

## Tests (a `TestDef` caster on the Shield Battery's numbers; `TestDef` targets with Shields, damaged first)
- **0538's item:** switched on, the energy falls 2 a second less its regeneration (a test named for Q0240's assumption); a damaged own unit within 5 grid units regains Shields at 12 a second; at 0 energy the field switches off and the unit is back at 4 a second.
- **The rest:** refused at 9 energy; switched off by a press; a unit whose centre is just inside, and one just outside; an own building inside; an enemy inside unaffected; two fields over one unit give ×3; an Overcharged unit inside regenerates at 12 a second up to its raised maximum; the caster's own Shields at ×3; save and load with the field on (the same state and hash).

## Behaviour, goldens, perf
- **Goldens:** none may move. A golden that moves is a bug: stop and report it.
- **Perf:** a tick with no field on costs what it does now (gather the fields that are on once a tick; none, the old path). The Director runs the A/B.

## Checks
- **While you work:** `cargo test -p sc_sim --lib -- shields energy tank` and your own module's tests.
- **At the end, once each:**
  - `cargo test --workspace --no-fail-fast` to the end;
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations`.
- **Not run by you:** the seed sweep and the perf A/Bs. One cargo command at a time.

## Running beside you
- **E8a-1** (the Transporter unit): `defs/colonists/units/transporter.rs`, `kind_registry!`, the Robo Portal's recipes, the client's `command_ui/interface/` (`PanelCommand::CastOn`, `templates/parts.rs`, `conditions/probes.rs`), `kinds/colonists/`, the panel snapshot, the controls doc, `sim/tests/transporter.rs`. Keep out of those, but for the least arm an exhaustive match needs.

## Commits
- **One commit:** `M6b: the Regeneration Field (0538)`, amended as you go, its message ending with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once 0538's item is green. When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design:** don't change its rules or numbers. Don't build the Shield Battery, its panel, its look or its Stasis Shield.
- **Goldens:** don't re-bless any.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 9 lines: 0555's change and its tests; the def and the press; the drain and Q0240's one place; the aura (where, how the fields are gathered); the state, save and hash; the check; the tests; the checks and anything left; the handoff for E11 (the def's values, what the D button and the look need).
