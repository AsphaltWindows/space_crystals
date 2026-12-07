# Task M5b: the Transport, a targeted unit cast that freezes its target and brings it to the caster (design changes 0536, 0537, 0552)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, budget and handoff apply; above all, **start `cargo build --workspace --all-targets` in the background with your first call**. **Your phase is a mechanic** in the sim; the Transporter itself, its panel and the shimmer are a later phase's (E8). **Your budget is 80 tool calls, a hard limit.**

## The design
- `factions/colonists/units/transporter.md > Transport` (all of it): targeting, cost, the delay and the freeze, what the freeze doesn't stop, the caster not blocked, arrival, interruption, queueing. Its placeholder stats only for your test caster's numbers (energy, the delay).
- `systems/mechanics/energy_and_effects.md > Cast archetypes > Targeted unit cast` and `> Queueing`.
- **Orders given during the delay** are held as a falling passenger's are: `systems/mechanics/carrying.md > Paradrop`.
- **The change entries** `artifacts/designer/changes/0536-transporter.md`, `0537-transport-shift-queueable.md` and `0552-stasis-transport-edge-cases.md`: their Verification is your acceptance, the sim's part; 0552's stasis items wait for Stasis (a later phase).

## As built
- **Targeted unit casts (M5a):** `crates/sim/src/sim/cast_on.rs` (the gate's checks, the cast, `Sim::step_casts`; read its module docs), `crates/sim/src/orders/cast_on.rs` (the order, its approach, the queued step judged at its turn), `crates/sim/src/defs/spells.rs` (`SpellDef::OnUnit`, `OnUnitDef`, `CastTargets`, `CastCost` by BeaconCapacityCost, `OnUnitEffect::Mark`: a placeholder whose event is all it does). Their tests show a caster set up with `TestDef`.
- **A ground unit put down on the map:** the Paradrop's landing spot (`crates/sim/src/sim/holding/drops.rs`, `nearest_spot`), and how a falling passenger's orders wait and are given on landing (`sim/holding/`).
- **What already holds a unit still:** `toggle::holds_still`, `Mover::speed_factor`, phase 5e's `may_attack` (`combat/step.rs`); a Weapon Conversion under way (`crate::toggle`); kept reloads (`kept_reloads.rs`).
- **A Drone deploying into a Beacon:** `crate::vehicle_deploy` (`under_way`).
- **Names:** `network::Held` exists and is something else; name your state otherwise.

## Goal
1. **The effect:** `OnUnitEffect::Transport` with its delay in ticks; a Transport cast costs 25 per BeaconCapacityCost of its target (`CastCost`), targets the caster's own units, and has no range (`CastTargets`, `range: None`). Keep `Mark` only if tests still need a do-nothing effect.
2. **Valid targets,** at the press and at a queued step's turn: not the caster; not a unit already in a Transport's delay; not a Drone deploying into a Beacon; else `Reject::InvalidCastTarget`, nothing spent. (A unit in stasis is refused too, once Stasis exists: name the place for that check in your report.)
3. **The state** on the target: its caster and the tick its delay ends; saved and hashed only while set, so that no golden moves. A `Sim` query the client will use: whether a unit is in a Transport's delay, and until when.
4. **The freeze**, for the delay: no move, no turn, no attack (a sequence under way is abandoned, as on a cancel). Its orders end at the cast; orders given to it during the delay are held and given on arrival. Not stopped: a Weapon Conversion under way finishes, reloads run on, and it can be damaged and killed.
5. **Arrival** at the end of the delay, at the caster's position then: an aircraft in the air beside it; a ground unit on the ground below it, else at the nearest free walkable spot (as a Paradrop's). It arrives idle, or with its held orders. An event for the client.
6. **Interrupted:** the caster destroyed during the delay: the transport fails, the unit stays where it is, unfrozen and idle, the energy lost. The target destroyed: the transport ends.
7. **The caster isn't blocked:** it keeps moving and acting, and may cast again at once, each cast paid on its own; several transports from one caster run side by side. Shift-queued Transports cast one after another at their turns without waiting for the delays.
8. **`Ruleset::check`** refuses a Transport with a delay of 0.
9. **The docs:** `docs/architecture/` (where M5a documented targeted casts) and your modules' docs.

## Tests (a `TestDef` caster on the Transporter's numbers: a HoverCraft with MaxEnergy 200, starting at 50, regenerating 0.75 a second, a 16-tick delay; targets: a Drone, a unit of BeaconCapacityCost 2, an aircraft, another caster)
- **0536's Verification:** 25 spent on a Drone, which is frozen 16 ticks and arrives below the caster; the caster moving during the delay: the Drone arrives where the caster is at the end; a target costing 50 with 40 energy refused; an order given during the delay carried out on arrival; the caster killed during the delay: the unit stays, free and idle, the energy lost; a caster over a cliff: the nearest walkable spot.
- **0537's:** Shift-queued Move, Transport A, Transport B, Move: both paid at their turns, the caster flying on at once, each arriving at the end of its own delay; too little energy at its turn: the step skipped with the refusal, the next one runs; a target dead before its turn: skipped.
- **0552's** (5 and 6): a unit converting when transported finishes its conversion; a weapon reloading at the cast fires at once on arrival if its reload ran out meanwhile.
- **The rest:** each invalid target refused; an aircraft arrives in the air beside the caster; a ground unit into a crowded spot lands at the nearest free one; one caster transports another; the frozen unit can be damaged and killed; save and load mid-delay: the same state and hash.

## Behaviour, goldens, perf
- **Goldens:** none may move. A golden that moves is a bug: stop and report it.
- **Perf:** a tick with no Transport under way costs what it does now. The Director runs the A/B.

## Checks
- **While you work:** `cargo test -p sc_sim --lib -- cast_on` and the programs with M5a's tests (find them in `crates/sim/Cargo.toml`).
- **At the end, once each** (start them by about 62 of your calls; `cargo build` passing is not a check):
  - `cargo test --workspace --no-fail-fast` to the end;
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations`.
- **Not run by you:** the seed sweep and the perf A/Bs.
- One cargo command at a time.

## Running beside you
- **E3** (the Heavy Portal) adds a Colonists structure and the Bio Portal's upgrade: `crates/sim/src/defs/colonists/`, `kind_registry!`, the client's `kinds/`, `templates/` (the Bio Portal's and Heavy Portal's panels, `planned.rs`, the Production template), `hud/info_panel.rs`, the panel snapshot. Keep out of those.
- **The Observer** (E6) may merge while you work: a new kind at the end of `kind_registry!`; rebase over it if asked.

## Commits
- **One commit:** `M5b: the Transport (0536, 0537, 0552)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once 0536's first item is green, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP, and list what is left.

## Don't
- **The design:** don't change its rules or numbers. Don't build the Transporter, its panel, the shimmer or the minimap pick.
- **Goldens:** don't re-bless any.
- **Paths:** don't write into the main checkout or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 8 lines: the effect and the state; the freeze and the held orders; arrival and interruption; queueing; the check; the tests; the checks and anything left; the handoff for the Transporter's phase (what the client needs).
