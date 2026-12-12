# M8 plan (adopted 2026-12-12)

**The Director's adoption note.** The spike's plan below is adopted with these changes:
1. **Two lanes with M9** (two agents at a time): M8's chain runs in one lane and M9's in the other; Sonnet phases slot in where their files allow. First launches: **M8-1** beside **M9-A1**. Before each launch the Director checks the phase's files against the running one's (section 4 lists the client files M9 keeps out of).
2. **Not Shift-queueable:** Disable, Preserve, Phase Anchor and Phase Shift. A cast is queueable only when its doc says so (`systems/mechanics/energy_and_effects.md > Queueing`), and `psion.md` doesn't. The spike's Q6 is dropped.
3. **Dropped question drafts:** Q2 (the Prism is a HoverCraft in the Air domain, not a ground vehicle, so it can't be disabled); Q3 (the design says a disabled unit isn't in stasis: its clocks run, and only what `disable.md` lists stops); Q6 (above); Q8 (nothing refuses it: a vehicle disabled in a Transport's delay arrives, and the leash step judges the gap after); Q9 (a clicked point is on the map, so the flight stays on it).
4. **Questions filed:** Q1 → **Q0245** (a process under way when Disable lands), Q7 → **Q0246** (pushing a disabled vehicle), Q4 and Q5 → **Q0247** (the anchor when its Psion dies or is Transported; Preserve's cooldown in its own stasis). None blocks a phase before M8-4b; M8-3 and M8-5 build Q0247's working assumptions.
5. **The Fusion Core's energy weapon upgrades** aren't in the game (as for the Talon and the Demolisher): the def's docs say so, and 0568's last Verification line waits for that research.
6. **M8-1 writes no golden:** M8-7's `colonists_psion` covers the melee too. No QA shots by agents: the Director takes them.

# M8 plan: the Psion (spike M8-P)

Master read: **be8be142**. Wrapped up early at the Director's call (context 120k); see "Not checked" at the end.

Design read: `factions/colonists/units/psion.md`; `systems/mechanics/{ability_cooldowns,disable,anchored_teleport,stasis}.md`;
`energy_and_effects.md > Cast source, Targeted unit cast, Queueing, Timed effects`; `bio_portal.md > Produces`;
`psionic_amplifier.md`; `fusion_core.md > Research`; `interface.md > Pressing an unavailable command`;
`selection.md > No smart-casting`; change entries 0566, 0567, 0568.

## 1. Scope

| Piece | Exists (code) | New |
|---|---|---|
| Unit def, melee, recipe | Sabre's melee def (`defs/colonists/units/sabre_legionnaire.rs`), `Recipe::requires` (Slinger (Missile) needs Exophysics Engine), `Planned::PsionicUnit` placeholder on the Bio Portal's E | `ObjectKind::Psion`, `defs/colonists/units/psion.rs`, recipe in `bio_portal.rs` requiring `PsionicAmplifier`, client kind |
| Fusion Core energy weapon upgrades | **not in the game** (Talon/Demolisher defs say so) | nothing; a doc line in the def, as Talon's |
| Ability cooldowns | `crate::cooldown` + `Object::cooldown: Option<Progress>` (tag 10): **one** Power-scaled cooldown, the Radar Station's Scan; `Reject::CoolingDown` + client text `COOLING_DOWN_TEXT` | per-ability cooldowns on a unit, paused in stasis, for casts with **no energy** |
| Targeted unit cast | `SpellDef::OnUnit(OnUnitDef)`, `sim/cast_on.rs` (`check_cast_on`, `may_cast_on`, `casts_at_once`, `cast_on`, `step_casts`), `OrderKind::CastOn` | `OnUnitEffect::Disable`; a cast that costs nothing (today `cast_on` fails without an energy pool) |
| Stasis | `crate::stasis`, `sim/stasis.rs` (`Sim::stasis`, `holds`, `untouched`, `pause`, tag 43) | a **self-cast** source (Preserve): instant, no target |
| Shut-down-but-damageable unit | Transport's delay (`Sim::freeze`: stops mover, kills momentum, cancels attack but Cooldown/Reload) and the "can't act" checks spread over `orders.rs:254`, `orders/run.rs:62`, `movement.rs:233`, `movement/air.rs:90`, `combat/step.rs:111`, `sim/gate/orders.rs:614` | `Object::disabled`, one shared "can act" predicate, a leash step |
| Point projectile with teleport | combat projectiles store (`combat/projectiles.rs`, damaging only), Transport's arrival (`Sim::arrival_spot` + `holding::drops::nearest_spot`), invariants' `teleported()` (`testing/invariants.rs:170`) | `Object::anchor` (flight state), `Ability::PhaseAnchor{at}`, `Ability::PhaseShift`, shared arrival helper |
| Client | `combat_effects/{beams,projectiles,stasis_looks,locks}.rs`; button progress bars (`hud/progress_bar.rs`, `hud/command_panel.rs`); a key that turns into another command (`Conditions::key`, the Regeneration Field) ; `templates/parts.rs::casts_on` | cooldown on buttons, F→Phase Shift, point targeting for Phase Anchor, anchor drawing, tether line, disabled look |

Name clash: `crate::tether` / `Object::tether` / `UnitDef::tether` already mean the Drone Operator's drone leash. The new
mechanic must be `crate::disable` (`Object::disabled`, `Disabled { caster, until }`), never "tether" in code.

## 2. Mechanics

### 2.1 Ability Cooldowns (`ability_cooldowns.md`; stasis.md "cooldowns pause")
- **Exists**: `cooldown.rs` (Radar only: one `Progress` stepped in the economy phase at the owner's Power speed).
- **New**: `crate::ability_cooldown` (name TBD): `Object::cooldowns: Option<Cooldowns>` = small sorted vec of
  `(SpellKey, ticks_left: u32)`; `SpellKey` derived from the `SpellDef` (e.g. `OnUnit(effect)`, `Anchor`, `SelfStasis`),
  stable across def edits (not a spell index). Def: a `cooldown: u32` (ticks) on each Psion spell def (0 = none).
- **Rules in code**: set at the **cast** (commands phase for at-once casts; `step_casts` for order casts), never at the
  press or on a refused/dropped cast; ready at birth (field absent); gate refuses with `Reject::CoolingDown`
  (reuse); step: every tick, each entry −1, entry removed at 0, **skipped while `stasis::holds`**. Run it next to
  `cooldown::step` (economy phase) so timing matches Scan's: cast in tick t, castable again in t+cooldown.
- **Cost-free casts**: `CastCost::Free` (or `Fixed(0)` with the energy spend skipped when 0): `may_cast_on`/`cast_on`
  must not demand an energy pool. Psion has no energy.
- **Save/hash**: new capability, new tag (44+), serialized and hashed only while set → no golden changes.
- **Meets**: stasis (pause), Radar's cooldown (left alone), client panel greying via `Sim::can_*`.
- **Tests**: cast → refused until t+N, castable at t+N; refused cast starts nothing; dropped queued step starts nothing;
  each ability's own timer; new unit ready; paused across a stasis exactly by its duration.
- **Invariant**: each left ≤ its def's cooldown; between two checks −1 exactly, or unchanged if in stasis at both.
- **Risk**: low. Keep Radar's `Object::cooldown` untouched (Power scaling differs).

### 2.2 Preserve: self-cast stasis, no early release
- **Exists**: `Sim::stasis(target, time)`, `stasis::takes`, X1 invariant (`testing/invariants/frozen.rs`).
- **New**: an instant self-cast spell archetype `SpellDef::OnSelf(OnSelfDef { effect: Stasis, time, cooldown })`
  and `Ability::CastSelf { spell }` (generic, not "Preserve"); gate: can act, cooldown, `stasis::takes(self)`; cast at once
  in the commands phase, orders kept (held by stasis). Cooldown starts at the cast and is then paused by its own stasis.
- **Meets**: Disable (a Disable it cast holds: nothing to do, the Disable lives on the target); Anchor in flight flies
  on and fizzles (anchor is not on a frozen clock — store `lands_at` absolute and do **not** add it to `stasis::pause`).
- **Save/hash**: none new beyond `Object::stasis`.
- **Tests**: D → in stasis 48 ticks, hits do nothing, release on time; refused while cooling; a Disable it cast holds.
- **Invariant**: X1's "longest Stasis Shield's time" bound must become the longest of every stasis source.

### 2.3 Disable (`disable.md`)
- **Data**: `OnUnitEffect::Disable` on `OnUnitDef` (range 5 GU, time 80, cost Free, cooldown 320) + Disable params:
  `DisableDef { targets: &[UnitBase], leash_gu: 8.0 }` (where to put it: a field on `OnUnitDef` or a `UnitDef::disable`
  row keyed by the caster — decision 6.3). Targets: Wheeled, Tracked, HoverVehicle, Mech, DrillUnit not underground;
  enemy only (`CastTargets::Enemy` new variant), seen/detected (existing check).
- **State**: `Object::disabled: Option<Disabled { caster: ObjectId, until: Tick }>` on the target; new tag; saved only while set.
- **The cast** (`Sim::disable`): refuse if already disabled (`Reject::AlreadyDisabled` or InvalidCastTarget), in stasis
  (existing), not a ground vehicle on the surface. Then: stop mover, momentum 0 (as `Sim::freeze`), abandon attack as
  `freeze` does, **keep orders** (unlike freeze), event `SimEvent::Disabled`.
- **Held**: introduce one predicate `crate::acts::can_act(o)` = !falling && !in_delay && !stasis && !disabled and use it
  at the six sites listed in §1 (orders don't run, movement holds still, phase 5e skips, gate gives no ability,
  air separation n/a). Separate it from "untouchable" (stasis only): a disabled unit is damaged, buffed, castable on.
  Orders given meanwhile are held (`Object::holds_orders` learns `disabled`). Movement: an obstacle that doesn't yield.
  Turret: must not turn (verify where turret slewing runs; not checked).
- **Ends** (a step right after movement 5d, beside `tether::ends`): `until` reached; caster gone (removal path's
  `forget_references` clears targets naming it) or target gone; gap > leash (edge to edge, `Shape::gap`); target put in
  stasis (`Sim::stasis` clears `disabled`). Caster in stasis: nothing (holds). Event `SimEvent::DisableEnded{why}`.
- **Meets**: Transport (a transported disabled target: leash judged after arrival), carriers (held orders → no load/unload;
  Load of it: it can't walk), vehicle deploy/transform/burrow under way (**Q1**), Laser Battery relay / Prism (**Q2**),
  crushing (it can't move so crushes nothing; a held body doesn't yield), detection (existing), stasis (ends it).
- **Tests** (0567 Verification): tank stops dead, can't fire/turn turret 80 ticks, still takes damage; infantry and
  aircraft refused; underground DrillUnit refused; Psion walks > 8 GU → ends; Psion in Preserve → holds; second Disable
  refused; target in stasis → ends; caster dies → ends; orders resume after.
- **Invariants** (new, e.g. "V1"): a disabled unit is a unit of a listed base, on the surface, not in stasis; its end is
  within the longest Disable time; its caster exists and is within leash after the leash step; disabled at both checks
  (and not teleported/transported) → same position, facing, turret facing; it attacked nothing (no `Attacked` by it).
- **Risk**: **highest** — touches many systems (gate, orders, movement, combat 5e, turret, relay, deploy, carriers).

### 2.4 Anchored Teleport (`anchored_teleport.md`)
- **Data**: `SpellDef::Anchor(AnchorDef { speed: 16.0 su/tick, max_gu: 8.0, cooldown: 240 })`.
- **State**: `Object::anchor: Option<Anchor { from: Vec2, to: Vec2 (clamped to max), launched: Tick, lands_at: Tick }>` on
  the caster; position = lerp by elapsed ticks; new tag; saved only while set. Dies with its caster (placeholder, **Q4**).
- **Stage 1** `Ability::PhaseAnchor { at }`: gate (can act, cooldown, has spell), at once in commands phase, orders kept
  (360° cast arc), cooldown starts, `SimEvent::AnchorLaunched`. Not queueable (no OrderKind).
- **Stage 2** `Ability::PhaseShift`: gate (can act, anchor in flight; else `Reject::NoAnchor`); teleport to the anchor's
  current position via a helper extracted from `Sim::arrival_spot` (`nearest_spot` + `check_unit_fits_facing`):
  pos/prev_pos set, `mover.repath`, orders kept, anchor cleared, `SimEvent::PhaseShifted`. Fizzle: a step drops the
  anchor at `lands_at` (`SimEvent::AnchorFizzled`); cooldown stays spent.
- **Meets**: Disable leash (a shift away breaks it next leash step), stasis (can't shift; anchor flies on), Transport
  (shared arrival helper), invariants' `teleported()` must add `PhaseShifted`.
- **Tests**: launch clamps at 512 su, flight 32 ticks; shift mid-flight lands on high ground past a cliff; spot on a
  building/water → nearest free; fizzle at end; shift refused with none in flight / in stasis; orders continue.
- **Invariants**: anchor at most one per unit, `to` within max of `from`, `lands_at` ≤ launched + flight; shifted units
  exempt from movement checks (teleported set).
- **Risk**: medium (arrival correctness, same-tick ordering of shift vs fizzle: shift in commands phase at tick t is
  valid iff `lands_at > t` — decide and test the boundary).

## 3. Phases

| Id | Title | Model | After |
|---|---|---|---|
| M8-1 | Psion entity slice (def, melee, production) | Sonnet | — |
| M8-2 | Ability Cooldowns + cost-free casts | Opus | — |
| M8-3 | Self-cast stasis (Preserve archetype) | Opus | M8-2 |
| M8-4a | Disable core: state, cast, "can act" refactor | Opus | M8-2 |
| M8-4b | Disable: leash, ends, interactions, invariants | Opus | M8-4a |
| M8-5 | Anchored Teleport | Opus | M8-2 (M8-3/M8-4 share `command.rs`, gate: run serially) |
| M8-6a | Client: ability buttons (cooldown shown, F→Phase Shift, point targeting) | Opus | M8-3, M8-4a, M8-5 |
| M8-6b | Client: anchor drawing, tether line, disabled look | Sonnet | M8-4a, M8-5 |
| M8-7 | Psion gets its abilities: def, panel, QA shots, golden, docs | Sonnet | M8-6a, M8-6b |
| MQ8a | Soak fight + new invariants | Opus | M8-7 |
| MQ8b | Seed sweep, `ai_games`, perf A/B | Sonnet | MQ8a |
| MQ8c | Playtest guide M8 section | Sonnet | M8-7 |

- **M8-1**: `ObjectKind::Psion` (+ every exhaustive match, `crates/ai` compiling only); `defs/colonists/units/psion.rs`
  (32x32, 50/50, armor 0/0, sight 7, groupable false, HeavyInfantry speed 5, beacon 2, melee 30 dmg, aim 4/fire 4/cd 2/
  reload 6); Bio Portal recipe 150/400 requires PsionicAmplifier; client `kinds/colonists/psion.rs` (label "PS",
  BasicCombatUnit without Attack Ground); remove `Planned::PsionicUnit`, Bio Portal panel E trains it. Tests: def test,
  0568 Verification (greyed without Amplifier, melee vs a Sabre). Files: `crates/sim/src/defs.rs`, `defs/colonists/units.rs`,
  `defs/colonists/units/psion.rs`, `defs/colonists/structures/bio_portal.rs`, ObjectKind enum file;
  client `kinds/colonists.rs`, `kinds/colonists/psion.rs`, `command_ui/interface/templates/planned.rs`,
  `templates/colonists/bio_portal.rs`.
- **M8-2**: §2.1. Files: new `crates/sim/src/ability_cooldown.rs` (+tests), `object.rs`, `sim/capabilities.rs`,
  `economy.rs` (step call), `defs/spells.rs` (cooldown field, `CastCost::Free`), `sim/cast_on.rs`, `sim/gate/*`, `energy.rs`?
  Test defs only (no Psion spells yet). Docs: `docs/architecture/combat.md`.
- **M8-3**: §2.2. `defs/spells.rs`, `command.rs` (`Ability::CastSelf`), `sim/gate/orders.rs`, `sim/stasis.rs`,
  `testing/invariants/frozen.rs`. Client mapping of the new `Ability` only if exhaustive matches force it (stub).
- **M8-4a**: §2.3 state + cast + `can_act` refactor at the six sites + `holds_orders`; tests with a test caster def.
  Files: new `crates/sim/src/disable.rs`, `sim/disable.rs`, `object.rs`, `orders.rs`, `orders/run.rs`, `movement.rs`,
  `movement/yielding.rs`, `combat/step.rs`, `sim/gate/orders.rs`, `sim/cast_on.rs`, `defs/spells.rs`, `sim/capabilities.rs`.
- **M8-4b**: leash/end step (after 5d), stasis ends it, removal path, Transport/carrier/deploy/relay/turret cases (per Q1/Q2
  answers), invariants V1. Files: `disable.rs`, `sim/stasis.rs`, `sim/removal.rs`, `relay.rs`, `vehicle_deploy.rs`,
  `combat/turret.rs`, `testing/invariants/` (new `disabled.rs`).
- **M8-5**: §2.4. New `crates/sim/src/anchor.rs` + `sim/anchor.rs`; `command.rs`, `sim/gate/orders.rs`, `sim/transport.rs`
  (extract the arrival helper), `object.rs`, `sim/capabilities.rs`, `events.rs`, `testing/invariants.rs` (`teleported`).
- **M8-6a**: `PanelCommand::{CastSelf, PhaseAnchor, PhaseShift}`; cooldown time left on the button (progress bar +
  seconds); F's key turns to Phase Shift while `Sim::anchor_of` is set (`Conditions::key`); Phase Anchor point
  targeting; feedback texts (CoolingDown wording per ability, NoAnchor, AlreadyDisabled). Files: `command_ui/interface/
  {commands/table.rs, commands/sim.rs, conditions.rs, panel.rs, templates/parts.rs}`, `command_ui/resolution*`,
  `command_ui/feedback.rs`, `hud/command_panel.rs`, `hud/progress_bar.rs`.
- **M8-6b**: anchor drawn while its ground point is over a Visible tile (as `combat_effects/projectiles.rs`), no lob;
  tether line caster→target seen by whoever sees either (as `beams.rs`); disabled look on the target (as
  `stasis_looks.rs`). Files: `combat_effects/{anchors.rs (new), disables.rs (new)}`, `combat_effects.rs`.
- **M8-7**: Psion's three spells in its def (R Disable, F Anchor, D Preserve), parts slots, QA screenshots, golden
  `colonists_psion` (train, Disable a tank, anchor+shift, Preserve, melee), docs (`docs/architecture/combat.md`, unit list).
- **MQ8a**: Psion in `crates/sim/tests/pairings/soak/fight.rs` (casts each ability); invariants: cooldowns (2.1),
  X1 bound (2.2), V1 (2.3), anchor (2.4), `teleported` learns PhaseShifted.

## 4. Order

- Chain A (entity): **M8-1** → (waits) → M8-7. Chain B (sim mechanics, serial: they share `command.rs`, gate, `object.rs`,
  `capabilities.rs`): M8-2 → M8-3 → M8-4a → M8-4b → M8-5. Chain C (client): M8-6a and M8-6b in parallel (disjoint files)
  once B's sim queries exist (6b can start after M8-5). Then M8-7 → MQ8a → MQ8b; MQ8c after M8-7.
- M8-1 and M8-2 can run at once (M8-1 touches defs/client; M8-2 touches cooldown/spells/gate) — check `defs.rs` overlap.
- **First playable**: after **M8-1**: train a Psion (with an Amplifier) and fight in melee. Abilities usable from M8-7
  (sim-wise from M8-3/4/5 via tests and debug only).
- **M9 must keep out of**: `crates/game/src/kinds/colonists/**`, `kinds.rs`, `command_ui/interface/**`
  (templates, conditions, commands, panel), `command_ui/resolution*`, `command_ui/feedback.rs`, `hud/command_panel.rs`,
  `hud/progress_bar.rs`, `combat_effects/**`, and the QA/golden lists M8-7 edits. M8 must keep out of M9's menu/replay
  files (`replay/`, `playtest_menu/`, `main.rs` app states).

## 5. Question drafts

- **Q1 Processes under way when Disable lands** (vehicle deploy/undeploy frames, transform, burrow/surface of a DrillUnit,
  a vehicle in a Transport's delay, a carrier mid-unload). Options: (a) pause as stasis does (progress holds; code reuses
  stasis's skip sites); (b) cancel the process (as a cancel order); (c) refuse the Disable on such a vehicle (as Transport
  refuses a deploying vehicle). (a) most code, (c) least.
- **Q2 Laser Battery relay and Prisms**: a disabled relaying Laser Battery: relay order held (its beam stops) — fine. A
  **disabled Prism** used as a relay link or target: (a) still reflects (passive, not an "attack"); (b) out, as a Prism in
  stasis (reroute or cancel). (b) reuses the stasis check in `relay::step`.
- **Q3 Is a disabled vehicle "in time"?** Shields/energy regeneration, buffs ticking, kept reloads, drain toggles (a tank's
  sludge/cover on): run normally (design says it isn't in stasis) or pause? Recommend run, except drain toggles that lay
  ground patches while moving (it can't move anyway) — confirm toggles keep draining.
- **Q4 Anchor whose Psion dies, is loaded or is transported mid-flight**: (a) the anchor vanishes with its caster (death),
  stays usable after a Transport; (b) it flies on to fizzle regardless (visible warning continues). Code: (a) is free with
  object-held state; (b) needs a sim-level store.
- **Q5 Preserve's own cooldown pauses during its own stasis** (480 + 48 = 528 ticks effective). Intended, or exempt the
  cooldown its own stasis started?
- **Q6 Shift-queue**: is Disable Shift-queueable (every targeted unit cast is in code) and Preserve (instant cast)? Anchor
  stages are stated not queueable.
- **Q7 Pushing a disabled vehicle**: disable.md says the leash breaks if the target is "pushed", but also "held in place".
  Options: (a) not pushable (an obstacle as in stasis; "pushed" means only Transport-like moves); (b) pushable by
  movement's yielding like an idle vehicle. Recommend (a).
- **Q8 Disable on a vehicle in a Transport's delay**: allowed (it arrives, leash judged then) or refused (as Stasis is)?
- **Q9 Shift into an unseen spot / map edge**: the anchor's clicked point beyond the map or MaxDistance off the map —
  clamp to the map (placeholder) — confirm no vision is needed for the click either.

## 6. Technical decisions (recommendations)

1. **New per-ability cooldown store**, keyed by a derived `SpellKey`; leave the Radar's `Object::cooldown` alone (Power
   scaling, golden hashes). Unify later only if a third user appears.
2. **Countdown (`ticks_left`) skipped in stasis**, not absolute `ready_at` moved by `stasis::pause`: simpler, and the
   step already exists per tick.
3. **Disable params on the spell def** (`OnUnitDef` gets an optional `leash` + target bases via a `CastTargets::Enemy`
   and a base list), so the gate reads one def; `Ruleset::check` refuses leash ≤ range and time 0.
4. **One `can_act` predicate** replacing the six hand-written "falling || in_delay || stasis" checks (M8-4a); keep
   `stasis::untouched` separate (damage/casts/loads).
5. **Disable state on the target** (`Object::disabled`), caster on the anchor/cooldown — removal path clears both ends.
6. **Anchor on its caster object**, not in `Sim::projectiles` (non-damaging, one per caster, no store-wide hash change).
7. **Shared arrival helper** extracted from `Sim::arrival_spot` for Transport and Phase Shift (ground branch).
8. Every new state: capability with a new tag (44..47), serialized/hashed only while set → existing goldens unchanged.
9. Cooldown on the button: the existing progress bar plus whole seconds left; Phase Shift as a key turn (`Conditions::key`).
10. AI: none beyond `match` arms so `crates/ai` compiles (it must not train or use the Psion).

## Not checked
- `crates/sim/tests/pairings/soak/fight.rs` structure; seed sweep / `ai_games` / perf scripts; `docs/playtest/`.
- Where turret slewing runs (5e or elsewhere) — needed for "turret stops"; `relay::step` details for Q2.
- `check_unit_fits_facing` semantics (water/cliff/occupied) for the arrival; the anchor's point-targeting path in
  `command_ui/resolution`.
- ObjectKind enum location and `crates/ai` exhaustive matches; `PowerSummary::speed` for Colonists.
- Client panel internals beyond `parts.rs`, `planned.rs`, `conditions.rs::key`, `hud/progress_bar.rs`.
- Underground model for "DrillUnit on the surface" (`crate::underground` predicate name).
