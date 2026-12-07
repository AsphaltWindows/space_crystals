# Task M5a: targeted unit casts (the mechanism the Transport, Overcharge and Stasis Shield share)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, budget and handoff apply. **Your phase is a mechanic**, in the sim. **Your budget is 70 tool calls, a hard limit.**

## The design
- `systems/mechanics/energy_and_effects.md` (64 lines): `> Energy pools`, `> Cast archetypes > Targeted unit cast` and `> Queueing`.
- **Its three users**, for their parameters only (their effects are later phases'):
  - `factions/colonists/units/transporter.md > Transport`: own units only, anywhere on the map (no range), cost 25 energy × the target's BeaconCapacityCost, paid when cast; refused with too little energy for that unit.
  - `factions/colonists/units/shield_battery.md`: `> Energy` (its cast range: out of range, the caster moves until it is in range, edge to edge as weapon Range, then casts, as an Attack order approaches), `> Overcharge` (one own unit; 50 energy; range 6 grid units) and `> Stasis Shield` (one unit, own or enemy, units only, an enemy only if visible, detected when hidden; 100 energy; range 7).
- **Refusals** show the unavailable-command feedback and spend no energy (`systems/controls/interface.md > Pressing an unavailable command`).
- **The selection's casting rule:** `systems/controls/selection.md > SelectionGroup` (grep "smart-casting").

## As built
- **Energy and spells:** `crates/sim/src/energy.rs`, `pool.rs`, `crates/sim/src/defs/spells.rs` (`SpellDef`: `Shroud`, `Cast`, `Mirage`), `crates/sim/src/sim/casts.rs`.
- **The nearest model, a queueable instant cast:** the Disciple's Mirage: `Ability::Mirage` (`crates/sim/src/command.rs`), `OrderKind::Mirage` (`crates/sim/src/orders/mirage.rs`), its gate and refusals (`crates/sim/src/sim/gate/`, `Reject`).
- **Approaching to a range, edge to edge:** `crates/sim/src/orders/engage.rs` (`close_in`) and how an Attack order approaches.
- **Visible and detected:** `crates/sim/src/vision/hidden.rs` (`Hiding::of`) and `vision/detection.rs` (`PlayerVision::detected`).
- **New `Command`, `Ability`, `OrderKind` and `Reject` variants go last**, so recorded replays still load (`docs/architecture/commands-events-replays.md`).

## Goal
1. **The def:** `SpellDef::OnUnit` with the cast's parameters: its cost (a fixed amount, or an amount per BeaconCapacityCost of the target), its range (none: anywhere on the map), which units it may target (own only, or own and enemy; never a building; an enemy only if its caster's owner sees it, detected if hidden), and its effect. The effect is an enum the later phases fill (Transport, Overcharge, Stasis Shield); for now it has only what the tests need, observable in an event.
2. **The command and the order:** `Ability::CastOn { target }` and `OrderKind::CastOn`. Refused at the gate, with its own `Reject` and no energy spent, for a target the cast may not take, or a caster without the energy for that target. Shift queues it as an order step (`> Queueing`): at its turn it casts if there is enough energy and the target is still valid, paying then; else the step is dropped with the refusal feedback (an event the client shows, as a refused Mirage step does).
3. **Range:** with a range, a caster out of range moves until the target is within it, edge to edge, then casts; a target that moves is followed, as an Attack order follows. Without one, it casts at once wherever the target is.
4. **Paid at the cast**, from the caster's energy; the effect applies then (a delay is an effect's, M5b's).
5. **Several casters selected:** one cast, by one caster, as the design's casting rule says; follow how `Ability::Mirage` handles a group.
6. **The docs:** `docs/architecture/` where spells and orders are described (grep `Mirage`), and your modules' docs.

## Tests (with `TestDef`: a caster with an energy pool and an `OnUnit` spell)
- A cast on a valid target: paid at the cast, the effect's event once.
- Refusals at the gate: a building; an enemy for an own-only cast; an enemy out of sight, and a hidden one not detected; too little energy, for a fixed cost and for a per-capacity cost (a 2-capacity target at 25 each with 40 energy).
- Range: out of range it approaches and casts on arrival, edge to edge; a fleeing target is followed; no range: cast at once across the map.
- Queueing: a Move, then a CastOn, then a Move with Shift: it casts at its turn, then moves on; a step whose target died meanwhile, or whose cost the energy no longer covers, is dropped with the refusal event and the next step runs.
- Save and load with a CastOn under way: the same state and hash.

## Behaviour, goldens, perf
- **Goldens:** none may move (no unit has an `OnUnit` spell). A golden that moves is a bug: stop and report it.
- **Perf:** a tick with no cast under way costs what it does now.

## Checks
- **While you work:** your modules' lib tests and the program with the spells' tests (find it in `crates/sim/Cargo.toml`).
- **At the end, once each** (start them by about 50 of your calls; `cargo build` passing is not a check):
  - `cargo test --workspace --no-fail-fast` to the end;
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings` (new `Command`, `Ability`, `OrderKind` and `Reject` variants may need arms in the client, `crates/ai` and the tests: build the whole workspace);
  - `cargo test --workspace --test sim_game design_citations`.
- **Not run by you:** the seed sweep and the perf A/Bs.
- One cargo command at a time. The first build in a fresh worktree is slow, so give it a timeout of at least 30 minutes.

## Running beside you
- **M2** (damage by distance) is waiting to merge: `crates/sim/src/combat/phases.rs`, `combat/damage.rs`, `defs/units/attack.rs`, `ruleset/check.rs`. Keep out of those.
- **The entity phases** add Colonists kinds: `crates/sim/src/defs/colonists/`, `kind_registry!`, the client kinds and panels. Keep out of those.
- **The client's input for this cast** (a unit pick on the map or the minimap) is a later phase's (C2): add only the client arms the compiler asks for.

## Commits
- **One commit:** `M5a: targeted unit casts`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once a cast on a valid target is green, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP, and list what is left.

## Don't
- **The design:** don't change its rules or numbers. Don't build the Transport's teleport and freeze, Overcharge or Stasis (later phases), or the Transporter or Shield Battery.
- **Goldens:** don't re-bless any.
- **Paths:** don't write into the main checkout or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 7 lines: the def; the command, order and refusals; range and following; queueing; the group rule; the tests; the checks and anything left.
