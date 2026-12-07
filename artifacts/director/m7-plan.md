# M7 plan (adopted 2026-12-07)

**The Director's adoption note.** The spike's plan below is adopted with these changes:
1. **Two agents at a time** (the user's process; the Director's limit), so the waves of section 4 become two lanes:
   - **lane A, the combat chain** (Opus): R1 → M1 → M2 → M4 → M3a → M3b;
   - **lane B, the rest:** an entity phase whenever one is unblocked, else the next mechanic or client phase: M8a, C1, M5a, M5b, M6a, M6b, M9 (after Q0231), C2, M8b, M7a, M7b.
   - Before each launch the Director checks the phase's files against the running one's; M5a doesn't run beside M3a or M3b, nor M5b, M7a or M7b beside any combat-chain phase.
2. **The entity phases wait for Q0230** (the four tech buildings' numbers) **and Q0231** (the portal upgrade). The design keeps a building whose cost is TBD unavailable (`factions/colonists/economy.md > Warp In`), so the Director puts no placeholders in its place: Q1's option (b) is dropped.
3. **Questions filed:** Q1 → Q0230, Q2 → Q0231, Q4 → Q0232, Q5 → Q0233, Q3 and Q6 → Q0234.
4. **The display names** (0534, 0542) fold into E2 (the Legionnaire's and the Slinger's) and E6 (the Observer).
5. **A tail:** MQ7, M7's QA (the playtest guide's M7 section, every perf program once, the soaks and ai_games), after E11.
6. **First launches:** R1 ∥ M8a, after MH2's merge (0532).
7. The uncommitted citation edits the spike saw are committed (`4320b146`).
8. **Technical decisions** T1 to T14 are adopted as recommended, except T6 (one `Object::held` for Transported and Stasis), which waits for Q0234.

---

# M7 plan: the Colonists' remaining content (spike M7-P)

Read at master **`ceec942a`** (2026-12-07). The working tree also held **uncommitted edits in 18 files** (design-citation
paths after the mechanics split, form names: `defs/units/attack.rs`, `combat/phases.rs`, `combat/attack_speed.rs`,
`toggle.rs`, `defs.rs`, `planned.rs`, both Legionnaires, `docs/architecture/combat.md`, …). Land them before M7 starts:
R1, M1 and E2 edit the same files.

Paths: `sim/` = `crates/sim/src/`, `game/` = `crates/game/src/`; design paths are relative to `artifacts/designer/design/`.
✓ = exists in code, **NEW** = to build.

## 1. Scope

| Object | Built | Design file | Needs | Build now? |
|---|---|---|---|---|
| Drone, Legionnaire (Sabre/Rifle) | yes | `factions/colonists/units/drone.md`, `legionnaire_*.md`, `weapon_conversion.md` | — | — |
| Slinger (Missile) + Slinger (Rifle) | no | `units/slinger_missile.md`, `units/slinger_rifle.md`, `weapon_conversion.md > Slinger (Missile ↔ Rifle)` | multi-hit ✓, HeadDisjointed homing ✓, Convert toggle ✓ (2nd pair is data), **per-weapon reload kept across forms (M1)**; prereq Exophysics Engine | yes (EE placeholders, Q1) |
| Observer | no | `units/observer.md` | HoverCraft ✓, unarmed panel ✓, air unit out of an energy doorway (first one: check), **always invisible + detector (M8)**; prereq Relay Array | yes |
| Transporter | no | `units/transporter.md` | HoverCraft ✓, energy ✓, queued cast ✓ (Mirage pattern), **targeted unit cast (M5a)**, **teleport + freeze (M5b)**, **minimap unit pick (C2)**; prereq Relay Array | yes |
| Lancer | no | `units/lancer.md` | HoverVehicle ✓ (first armed one), turret aimed by the hull ✓ (`turret::aims_by_hull`), FullyConnected ✓, **damage by distance (M2)**, **held beam (C1)**; Heavy Portal | yes after M9 (Q4 bends it) |
| Warden | no | `units/warden.md` | multi-hit ✓, DoublyDisjointed + AoE + MinRange + Attack Ground ✓, **multiple weapons (M3)**; Heavy Portal + EE | yes |
| Demolisher | no | `units/demolisher.md` | TrackedVehicle + turret ✓, **damage ramp (M4)**, held beam (C1); Heavy Portal + Structural Analyzer | yes (Q5 bends it) |
| Shield Battery | no | `units/shield_battery.md` | TrackedVehicle ✓, energy ✓, **unit casts (M5a)**, **Overcharge (M6a)**, **Regeneration Field (M6b)**, **Stasis (M7)**; Heavy Portal + Fusion Core + Structural Analyzer | yes, last (Q3 bends it) |
| Talon | no | `units/talon.md` | Glider ✓, ±30° turret ✓, FullyConnected ✓, unlimited ammo ✓ (as the Sparrow), glider out of a doorway (first: check); Star Portal | yes after M9 |
| Psionic unit, psionic air unit (tentative), large aircraft | no | `structures/psionic_amplifier.md`, `navigation_spire.md`, `star_portal.md` | not designed | **waits** |
| Beacon, Egress Node, Robo Portal, Bio Portal | yes | `economy.md`, `structures/*_portal.md` | — | — |
| Heavy Portal, Star Portal | no | `structures/heavy_portal.md`, `star_portal.md`, `structures/README.md > Portal Upgrade Line` | **upgrade in place (M9)**; doorway exits ✓ (`production/exit/energy.rs`, side letters TBD) | rules + numbers TBD (Q2); placeholders possible |
| Exophysics Engine, Fusion Core, Relay Array, Structural Analyzer | no | `structures/<name>.md` | plain buildings: Warp In ✓, `Recipe::requires` ✓, TechPrerequisite ✓ | stats, cost and WarpInTime TBD (Q1); placeholders |
| Skysling | no | `structures/skysling.md` | structure attack ✓ (Missile Turret), multi-hit ✓, HeadDisjointed ✓; needs EE | **yes: first slice** |
| Plasma Turret | no | `structures/plasma_turret.md` | structure attack ✓, FullyConnected ✓, streak look (C1); needs Fusion Core | yes |
| Navigation Spire, Psionic Amplifier | no | `structures/<name>.md` | unlock nothing designed; stats TBD | **waits** (stay `Planned`) |
| Alloy Furnace, Essence Refinery, Flux Reactor | no | `economy.md > Refining` | refinery logistics (Drone jobs, storages, rates): NEW and large | **waits**: numbers TBD, nothing costs refined resources yet |
| Research: Fusion Core (shield regen, energy weapons), Exophysics Engine (antimatter), Structural Analyzer (3 armor lines) | no | `structures/README.md > Upgrade Layout` | research levels | **waits**: levels, costs and times TBD. When built: the bonus goes per damage instance, after the falloff and inside the ramp |

## 2. Mechanics

**M1 Weapon reload clocks** (Slinger; reused by M3)
- **Design**: `factions/colonists/units/weapon_conversion.md > Slinger (Missile ↔ Rifle)`, `systems/mechanics/multiple_weapons.md > Rules`.
- **Exists**: `toggle.rs` (`ModeToggleDef`, `MidSwitch::FinishThenBack`, `toggle::waits`), `conversion.rs`, `sim/modes.rs`.
  A conversion cancels Aim/Reload and the new weapon starts ready. `AttackState { phase, elapsed }` (`combat.rs`) is the
  single weapon's clock.
- **New**: `ModeToggleDef::keeps_reloads: bool` (true for the Slinger, false for the Legionnaire). `AttackState::stashed:
  Option<Stashed { weapon: WeaponKey, ready_at: Tick }>`, keyed by (form kind, slot). A weapon that leaves the hand while
  Reloading stashes its end tick. Back in hand, it resumes Reloading with what is left. This runs at the conversion's
  completion (deferred path too) and at sequence start in 5e.
- **Save/hash**: new tag, only while set; the goldens don't move.
- **Tests**: 0541 #3 via `TestDef` on the Legionnaire pair (Reload 14, keeps_reloads); existing conversion tests
  unchanged. **Risk**: low.

**M2 Damage by distance**
- **Design**: `systems/mechanics/damage_by_distance.md`.
- **Exists**: edge-to-edge range (`shape.rs`, `combat/targeting.rs`). `combat/phases.rs::deliver` builds each `Hit` from
  the snapshot; `combat/damage.rs::hit_damage` applies armor.
- **New**: `AttackAttrs::falloff: Option<Falloff { min_damage }>`, with Damage read as MaxDamage. At delivery: linear from
  Damage at gap 0 to min_damage at base Range, floored; MinDamage beyond the base Range; then an ordinary hit.
  `Ruleset::check`: min ≤ max, instant deliveries only for now (T4).
- **Save/hash**: def data only.
- **Tests** (0531): 9/6/3 at 0/2/4 GU, 8/5/2 against PointArmor 1, MinDamage past Range under an elevation bonus.
  **Risk**: float rounding at exact points.

**M3 Multiple Weapons** (M3a refactor, M3b behaviour)
- **Design**: `systems/mechanics/multiple_weapons.md`.
- **Exists**: one weapon per form. `UnitDef::attack`; `combat::{weapon, weapon_ref, weapon_in_hand, weapon_of}`;
  `combat::threat` returns one `TargetDomain`; `AttackState` holds one cycle. About 30 non-def readers:
  `orders/{world,engage,attack_ground,turret,target_lock,run,resolution}.rs`, `combat/{step,targeting,turret,answer,occupants}.rs`,
  `relay.rs`, `augmentation/stats.rs`, `movement/yielding.rs`, `sim/gate/orders.rs`, `ruleset/check.rs`.
- **M3a** (no behaviour change): a `Weapons` view of the 1–2 weapons in hand, and accessors that know the target:
  `weapon_for(o, target)`, `ground_weapon(o)`, `reach_for(o, candidate)`, `threat` as the union. Every reader goes
  through them. Goldens and tests stay byte-identical.
- **M3b**: `UnitDef::alt_attack: Option<AttackAttrs>` (T3); `AttackState::weapon: u8`.
  - The target picks the weapon. A switch stashes the old reload (M1) and starts the new weapon's Aim and turret turn; it
    fires once its own reload is done. Firing and Cooldown are never cut short.
  - Scans take candidates that any weapon can hit, each at its own weapon's reach. Attack Ground uses the ground weapon.
    The gate accepts an Attack on anything some weapon can hit.
  - `Ruleset::check`: the domains don't overlap, at most one location weapon.
- **Save/hash**: `weapon` only when ≠ 0.
- **Tests**: 0544 Verification on a `TestDef` two-weapon unit; Attack Ground; MinRange; reach per weapon.
- **Risk**: **the widest reach in M7**: every unit's targeting goes through it. M3a must leave every hash alone.

**M4 Damage Ramp**
- **Design**: `systems/mechanics/damage_ramp.md`.
- **Exists**: `AttackState::target`; the turret's `locked` (`combat/turret.rs`); the target-lost paths (`orders/engage.rs`).
- **New**: `AttackAttrs::ramp: Option<RampDef { time_ticks, cap }>`; `AttackState::ramp: Option<Ramp { target, first_hit }>`.
  - Each hit is multiplied by `1 + (cap−1)·min(1, (t−first_hit)/time)`, before armor.
  - The reset is one function, called on a target switch, a destroyed target, one out of range or vision, and an order,
    mode or carrier change. AttackMove/Patrol keeping the target is not a reset.
- **Save/hash**: new tag, only while set.
- **Tests**: 0546; 0547's 6 → 18 per hit over 80 ticks; resets on a switch and on a step out of range.
- **Risk**: whether the ramp keys on the turret's lock or on the hull's target (Q5).

**M5 Targeted unit casts (M5a) and the Transport (M5b)**
- **Design**: `systems/mechanics/energy_and_effects.md > Targeted unit cast`, `> Queueing`; `factions/colonists/units/transporter.md > Transport`.
- **Exists**: energy (`energy.rs`, `pool.rs`) and spells (`defs/spells.rs`: Shroud, Cast, Mirage). `Command::Cast` takes
  a point. Mirage queues as `OrderKind::Mirage` (`orders/mirage.rs`). `Reject` gives the refusal feedback.
  `orders/engage.rs::close_in` approaches. The paradrop finds a landing spot (`sim/holding/drops.rs`, `nearest_spot`).
- **M5a**: `SpellDef::OnUnit(UnitCastDef { cost: Fixed | PerBeaconCapacity(25), range: Option<GU>, targets, effect })`
  and `Ability::CastOn { target }` + `OrderKind::CastOn`. Shift queues it; it is paid at the cast; an invalid or
  underfunded step is dropped with the feedback. A ranged cast approaches edge to edge first.
- **M5b**: `Object::held: Option<Held>` with `Held::Transported { by, until }` (T6).
  - **Frozen**: no move, turn or attack (`may_move`/`may_turn`, 5e, `Mover::speed_factor` 0). Its orders end at the cast;
    new orders wait.
  - **Arrival**: an aircraft beside the Transporter; a ground unit below it or at the nearest free walkable spot.
  - **Ends early**: Transporter dead → fails, energy lost. Target dead → just ends. Invalid targets: itself, a unit
    already being transported, a deploying Drone.
- **Save/hash**: new tag while `held` is set. New `Command`/`Ability`/`OrderKind` variants are appended last, so replays
  still load.
- **Tests**: the Verification of 0536 and 0537. **Risk**: orders kept through the freeze; crowded arrival spots.

**M6 Overcharge (M6a) and Regeneration Field (M6b)**
- **Design**: `factions/colonists/units/shield_battery.md > Overcharge`, `> Regeneration Field`; `systems/mechanics/energy_and_effects.md > Drain toggle`.
- **Exists**: `Object::buffs` (`buffs.rs`: `Buff { ability: BuffKind, until }`, recast restarts, buff marks).
  `shields.rs::step` regenerates. Drain toggles exist on tanks (`patches::switch`, `PoolDef::min`).
- **M6a**: `BuffKind::Overcharge` raising MaxShields; `Object::max_shields_with()`, read by regen, damage and the HUD.
  A recast re-grants Shields up to the raised max; wear-off clamps them to the base max.
- **M6b**: `SpellDef::Field(FieldDef { drain, needs, radius, factor })` and `Ability::Field { on }`, a drain toggle on
  the caster's own energy. The aura, in the shields step: own units and buildings whose centre is inside regenerate ×
  factor, taking the highest (T10).
- **Save/hash**: a new buff variant (tag 9); the toggle gets a new tag while on.
- **Tests**: 0538 #2 and #3. **Risk**: transforms' interpolated shield maxima (`transform::follow_max`).

**M7 Stasis (M7a core, M7b interactions)**
- **Design**: `factions/colonists/units/shield_battery.md > Stasis Shield`.
- **Exists**: Weapon Conversion's hold-still (`toggle::holds_still`); `Held` (M5b); one damage path
  (`combat::damage::resolve`); buff `until`s; `transform.rs` progress.
- **M7a**: `Held::Stasis { until }`. Valid targets: a visible unit, never a building, not one already in stasis (refused,
  no energy spent).
  - No damage at all, area included; it stays targetable (hits land and do nothing).
  - No move, turn, attack or ability.
  - Paused: the attack clock, HP and Shield regen, timed effects (`until` pushed each tick), conversions, transforms and
    production.
- **M7b**:
  - Orders: current orders resume when it ends; new ones wait.
  - Transport and carriers refuse it.
  - An aircraft (a glider too) holds its point in the air.
  - A queued Stasis on a unit already in stasis is dropped.
  - A ramp on it keeps counting.
- **Save/hash**: only while set. **Tests**: 0538 #4 and #5; 0539.
- **Risk**: **the riskiest mechanic to get right**: every clock and mover must honour the pause. Edge cases are in Q3.

**M8 Stealth and detection (M8a sim, M8b client)**
- **Design**: `systems/mechanics/stealth_and_detection.md`.
- **Exists**: one rule in `vision/hidden.rs` (`Hiding::of`/`of_kind`, `hidden_from`), asked through
  `PlayerVision::object_box_state`. That covers the behaviours' `World::sees`, combat's ValidTarget, the gate, the records
  and the client's `Sight`. `SimEvent::Died::hiding` filters deaths; damage never asks.
- **M8a**:
  - `UnitDef::invisible` as a new arm of `Hiding::of_kind`, and `UnitDef::detector: Option<DetectorDef { radius }>`
    (centre to edge).
  - In 5f, each detector reveals the hidden enemies in its radius to its owner (and vision sharers). The result is a
    per-player revealed set in `PlayerVision`, derived and rebuilt on load (T8); `object_box_state` honours it.
  - On leaving the radius it is hidden from the next tick, and attackers lose it through the lost-from-vision path.
    `Died` carries who it was revealed to.
- **M8b**: revealed enemies are drawn and targetable; own invisible units are drawn as an outline (generalise the
  burrowed-unit arm in `game/object_render.rs`); deaths are shown; the minimap follows.
- **Built objects it changes**: Twister mines, Syndicate expansions, lowered Laser Turrets and burrowed Subterranean
  Transports can now be revealed. Neutral ones stay hidden from nobody. With no detector nothing changes.
- **Save/hash**: def fields; the reveal is derived.
- **Tests**: `TestDef` detector and invisible unit: 0535 #2–#4 for each hidden kind; area damage still hits.
- **Risk**: the client's event filter. Non-Colonists factions have no detector yet (by design), so only area damage can
  touch an Observer.

**M9 Portal upgrade in place**
- **Design**: `factions/colonists/structures/README.md > Portal Upgrade Line`.
- **Exists**: `transform.rs`: an in-place kind change, with HP/Shields interpolation, production held back, and cancel
  with refund. The Tunnel's tier upgrade (`sim/upgrades.rs`). The doorway exits by side letters.
- **New**: `StructureDef::upgrade: Option<StructureUpgrade { to, cost, frames }>` and an Upgrade command. The rest per Q2;
  the placeholder is the Warp In pattern through `transform.rs`, refused while the queue isn't empty, footprint kept.
- **Tests**: a `TestDef` portal upgrade: cost, time, cancel and refund, production held, destroyed mid-upgrade.

**Client mechanics**
- **C1**: `game/combat_effects/beams.rs` holds a beam only for surge attacks (`surge::of_kind`). Key it on a `ClientKind`
  beam flag (Lancer, Demolisher), and add a plasma-streak `ShotStyle` (Plasma Turret). Fix the module doc's repeated
  lines 2–5.
- **C2**: a targeting mode for `Ability::CastOn`, plus a **minimap unit pick**: today a minimap click is on the ground
  alone (`game/command_ui/resolution.rs`).

## 3. Phases (28: 2 refactors, 12 sim mechanics, 3 client, 11 entities)

| Id | Title | Model | Calls | After | Files |
|---|---|---|---|---|---|
| R1 | AttackAttrs base | Opus | 45 | in-flight edits | `sim/defs/units/attack.rs`; every `AttackAttrs {` literal (defs/*/units, defs/*/structures, `combat/testing.rs`, `combat/turret/testing.rs`, tests) |
| M1 | Weapon reload clocks | Opus | 50–60 | R1 | `sim/combat.rs`, `combat/phases.rs`, `toggle.rs`, `conversion.rs`, `sim/modes.rs`, `defs/units.rs`, hash |
| M2 | Damage by distance | Opus | 45–55 | M1 | `sim/defs/units/attack.rs`, `combat/phases.rs`, `ruleset/check.rs`, new `combat/phases/tests/falloff.rs` |
| M4 | Damage Ramp | Opus | 50–60 | M2 | `attack.rs`, `combat.rs`, `combat/phases.rs`, `combat/turret.rs`, new `combat/ramp.rs`, hash |
| M3a | Weapons accessor refactor | Opus | 60–75 | M4 | `combat.rs`, `combat/{step,targeting,turret,answer,occupants}.rs`, `orders/{world,engage,attack_ground,turret,target_lock,run,resolution}.rs`, `sim/gate/orders.rs`, `relay.rs`, `augmentation/stats.rs`, `movement/yielding.rs` |
| M3b | Multiple Weapons | Opus | 65–80 | M3a | `defs/units.rs`, `combat.rs`, `combat/phases.rs`, `combat/targeting.rs`, `orders/engage.rs`, `orders/attack_ground.rs`, `sim/gate/orders.rs`, `ruleset/check.rs` |
| M5a | Targeted unit casts | Opus | 60–75 | (not beside M3a/b) | `defs/spells.rs`, `command.rs`, `orders.rs`, `orders/registry.rs`, new `orders/cast_on.rs`, `sim/gate/{orders,reject}.rs`, `sim/casts.rs`, `energy.rs` |
| M5b | Transport teleport + freeze | Opus | 65–80 | M5a | new `sim/transport.rs`, `object.rs`, `combat.rs`, `orders.rs`, `movement.rs`, `sim/holding/drops.rs`, pipeline, hash |
| M6a | Overcharge | Opus | 45–55 | M5a | `buffs.rs`, `shields.rs`, `defs/spells.rs`, object accessors |
| M6b | Regeneration Field | Opus | 50–60 | M6a | `energy.rs`, `pool.rs`, `shields.rs`, new `regen_field.rs`, `defs/spells.rs`, `command.rs`, `sim/modes.rs` |
| M7a | Stasis core | Opus | 65–80 | M5b, M6b, M3b | new `stasis.rs`, `object.rs`, `combat.rs`, `combat/{damage,phases}.rs`, `shields.rs`, `buffs.rs`, `transform.rs`, `toggle.rs`, `energy.rs` |
| M7b | Stasis interactions | Opus | 50–65 | M7a | `movement.rs`, `movement/yielding.rs`, glider movement, `orders.rs`, `sim/holding/*`, `transport.rs`, `stasis.rs` |
| M8a | Stealth and detection | Opus | 70–80 | — | `vision/hidden.rs`, `vision.rs`, `vision/*`, `defs/units.rs`, events, `orders/world.rs` if needed |
| M9 | Portal upgrade in place | Opus | 60–75 | — (Q2) | `defs/structures.rs`, `transform.rs`, `production/*`, `command.rs`, `sim/gate*` |
| C1 | Held beams + streak | Sonnet | 45 | — | `game/combat_effects.rs`, `combat_effects/beams.rs`, `kinds.rs` |
| C2 | Unit-target cast input | Sonnet | 50–60 | M5a | `game/command_ui/{systems,resolution,cursor}.rs`, `hud/minimap.rs`, bindings, `tests/commands/` |
| M8b | Detection in the client | Sonnet | 45–55 | M8a, E6 | `game/object_render.rs`, fog, viewer events, `hud/minimap.rs` |
| E1 | Exophysics Engine + Skysling | Sonnet | 55–65 | R1 | entity files (below) |
| E2 | Slinger (Missile + Rifle) | Sonnet | 65–75 | M1, E1 | + `defs/colonists/units/weapon_conversion.rs`, `bio_portal.rs` |
| E3 | Heavy Portal | Sonnet | 50–60 | M9 | + `bio_portal.rs` (upgrade) |
| E4 | Lancer | Sonnet | 55–65 | M2, C1, E3 | + `heavy_portal.rs` |
| E5 | Fusion Core + Plasma Turret | Sonnet | 55–65 | C1 | + Beacon Warp In list |
| E6 | Relay Array + Observer | Sonnet | 60–70 | M8a | + `robo_portal.rs` |
| E7 | Star Portal + Talon | Sonnet | 60–70 | E3 | + `heavy_portal.rs` |
| E8 | Transporter | Sonnet | 60–75 | M5b, C2, E6 | + `robo_portal.rs` |
| E9 | Structural Analyzer + Demolisher | Sonnet | 60–70 | M4, C1, E3 | + `heavy_portal.rs` |
| E10 | Warden | Sonnet | 60–70 | M3b, E1, E3 | + `heavy_portal.rs` |
| E11 | Shield Battery | Sonnet | 70–80 | M6b, M7b, C2, E5, E9 | + `heavy_portal.rs` |

**Every mechanic phase**: its section 2 rules; unit tests on `TestDef`; `docs/architecture/<system>.md`; existing
goldens unchanged. **R1**: `AttackAttrs::BASE` (hit_count 1, interval 0, surge/fall_ticks/projectile None); the ~59
literals end `..AttackAttrs::BASE` and keep their design numbers; no behaviour change.

**Every entity phase**:
- The def under `sim/defs/colonists/{units,structures}/`, with numbers from the design or placeholders citing Q1/Q2, and
  its line at the end of `kind_registry!` (`sim/defs.rs`), its recipe and prerequisite.
- The client kind (`game/kinds/colonists/` + `kinds.rs`), the panel (`templates/colonists/`, `templates.rs`), and its
  `Planned` entry removed.
- A scenario test from the entries' Verification (`crates/sim/tests/`), a panel test, QA screenshots, a golden per slice,
  and `docs/architecture/sim-scenarios-and-tests-factions.md`.

**What each entity phase adds beyond that**:
- **E1**: EE as a plain building; Skysling with its TechPrerequisite. Test: 0528. Golden `colonists_skysling`.
- **E2**: both Slinger forms, `SLINGER_CONVERSION` with keeps_reloads, Bio Portal W (requires EE), panel R. Tests: 0524,
  0541, 0542.
- **E3**: the Heavy Portal kind; the Bio Portal's Upgrade command; the Heavy Portal panel: Q Lancer, W/E/R greyed until
  built, X, C.
- **E4**: Lancer: ±15° turret, falloff, held beam. Test: 0531. Golden `colonists_heavy` (Bio → Heavy → Lancer).
- **E5**: Fusion Core and Plasma Turret (streak). Test: 0529.
- **E6**: Relay Array and Observer: Robo Portal W, unarmed air panel, an air unit out of a doorway, replacing
  `Planned::Scout`. Test: 0535's sim part.
- **E7**: Star Portal (the Heavy Portal's Upgrade) and Talon at Q. Test: 0543.
- **E8**: Transporter: Robo Portal E, panel F, shimmer. Tests: 0536, 0537.
- **E9**: Structural Analyzer and Demolisher. Test: 0547, including outranging the turrets on high ground.
- **E10**: Warden, with D Attack Ground. Test: 0545.
- **E11**: Shield Battery: R/D/F, the Overcharge mark, field and stasis-shell visuals. Tests: 0538, 0539.

## 4. Order

**Chains** (one phase at a time in each):
- **Combat**: R1 → M1 → M2 → M4 → M3a → M3b. M5b, M7a and M7b also edit `combat.rs`, so they run between these, never
  beside one.
- **Abilities**: M5a → M5b → M6a → M6b → M7a → M7b.
- **Vision**: M8a → (E6) → M8b.
- **Production**: M9 → E3 → E7.
- **Entities**: every entity phase edits `sim/defs.rs` (`kind_registry!`), `game/kinds.rs`, `templates.rs` and
  `planned.rs`, so they run one at a time.
- **Client**: C1 and C2 touch only `crates/game`.

**Waves** (phases in one wave share no files, as far as this read could check them; confirm against each brief's file
list):

| Wave | Phases | Playable after it |
|---|---|---|
| 1 | R1 ∥ M9 ∥ M8a ∥ C1 | |
| 2 | M1 ∥ M5a ∥ **E1** | **first playable**: Exophysics Engine + Skysling |
| 3 | M2 ∥ C2 ∥ **E2** | **first new unit**: the Slinger, both forms, at the Bio Portal |
| 4 | M4 ∥ **E3** | the Heavy Portal |
| 5 | M5b ∥ **E4** | **first portal + its first unit**: Bio → Heavy Portal → Lancer |
| 6 | M3a ∥ **E5** | Fusion Core, Plasma Turret |
| 7 | M3b ∥ **E6** | Observer |
| 8 | M6a ∥ M8b ∥ **E7** | Star Portal, Talon |
| 9 | M6b ∥ **E8** | Transporter |
| 10 | M7a ∥ **E9** | Demolisher |
| 11 | M7b ∥ **E10** | Warden |
| 12 | **E11** | Shield Battery |

## 5. Question drafts

- **Q1. Numbers for the four tech buildings** (blocks E1, E5, E6, E9).
  - **Gap**: `structures/{exophysics_engine,fusion_core,relay_array,structural_analyzer}.md` give "Size, SymmetryType,
    MaxHP, MaxShields, armor, SightRange, Groupable, ObjectInterfaceState: TBD". `economy.md > Warp In > Constructs List`
    has no cost or WarpInTime. Every buildable new unit needs one of them.
  - (a) The Designer sets placeholders now, under the user's standing permission.
  - (b) The Director uses `Placeholder (QNNNN)` consts (e.g. 2x2 AAAA, 150 SC, 400 frames) and the phases go ahead; the
    answer later changes one line per number.
- **Q2. The portal upgrade line** (blocks the rules of M9, E3 and E7).
  - **Gap**: `structures/README.md > Portal Upgrade Line` leaves the upgrade cost and time TBD, and the behaviour during
    it (production, cancel/refund, HP/Shields). `heavy_portal.md` and `star_portal.md` leave Size, open sides, stats,
    exits and ObjectInterfaceState TBD. No panel has an Upgrade command or hotkey, and `> Open Questions` keeps the
    footprint open.
  - (a) **As Warp In**: the new kind from frame 1, HP/Shields interpolate, production stops, Cancel refunds. Reuses
    `transform.rs`.
  - (b) **As the Tunnel's upgrade**: it stays the lower stage and keeps producing until done; paid at start, X refunds.
    Reuses `sim/upgrades.rs`.
  - (c) **A queue item**, queued like a unit. This needs non-unit queue entries.
  - Also to settle: what happens to a non-empty queue; whether the 3x3 AABB footprint is kept; the hotkey.
- **Q3. Stasis edge cases** (bends M7 and E11).
  - (i) **Energy regen and a drain toggle that is on**, e.g. the Battery's own field: frozen, switched off, or running?
  - (ii) **Stasis on a unit frozen mid-Transport**: refused, the transport fails, or it arrives after the stasis? And a
    Transporter put in stasis during a delay: do arrivals come to its frozen point?
  - (iii) **Crushing**: does a tracked vehicle crush a Light Infantry in stasis, or is it blocked by it? "Takes no
    damage" and "an obstacle that doesn't yield" pull different ways.
- **Q4. How close a Lancer fights** (bends E4).
  - **Context**: Attack and the scans stop a unit once the target is in Range (`systems/controls/command_behaviors.md >
    AttackingObject`; a turret aimed by the hull stands where it is). So a Lancer fights at 4 GU for 3 damage, though
    the design says it "wins by closing the gap", and 0531 says no new behaviour.
  - (a) **As designed**: closing in is the player's micro.
  - (b) **Damage-by-distance units keep closing** to point-blank, or to a parameter distance, while firing. This needs a
    new parameter in `close_in`.
- **Q5. When the ramp leaves its target** (bends M4).
  - **Cases**: the target is in range but out of the Demolisher's ±30° arc (Aiming cancelled while the hull turns back);
    the turret's lock differs from the hull's engaged target.
  - (a) **Reset on any break of the beam**: arc exit included; the ramp keys on the sequence's target.
  - (b) **Reset only on the listed causes**; the ramp keys on the turret's lock.
- **Q6. Transport and the target's own state** (bends M5b).
  - (i) A unit mid-conversion (4 uninterruptible frames): does it finish converting while frozen, or is it refused?
  - (ii) A Battery whose field is on: does the field keep working while it is frozen?
  - (iii) Its weapon reloads keep counting through the delay. Confirm.

## 6. Technical decisions (recommendations)

- **T1**: Do R1 first. Two new AttackAttrs fields would otherwise each touch ~59 literals and block parallel work.
- **T2**: One reload stash with an absolute `ready_at` tick, keyed by (form kind, slot), shared by the Slinger (M1) and
  the Warden (M3b).
- **T3**: Add the second weapon as `UnitDef::alt_attack`, not a slice. The design caps a unit at 2 weapons with disjoint
  domains, and the field rides on `..UnitDef::NONE`, so the 36 unit defs stay untouched.
- **T4**: Apply the falloff to instant deliveries only (FullyConnected, TailDisjointed); `Ruleset::check` refuses it on
  projectiles until a design needs it. Floor with a small epsilon so that 2 GU gives exactly 6.
- **T5**: Compute the ramp as a float on `Hit.damage` before armor, with its reset in one place (`combat/ramp.rs`).
- **T6**: One `Object::held: Option<Held { Transported | Stasis }>` with predicates. Stasis reuses the transport freeze.
- **T7**: The targeted cast = `SpellDef::OnUnit` + `Ability::CastOn` + `OrderKind::CastOn` (the Mirage pattern), with
  `close_in` for the approach.
- **T8**: Detection is derived in 5f into `PlayerVision`, rebuilt by `vision::load`, covered by invariant V1, and not
  hashed separately.
- **T9**: The portal upgrade goes through `transform.rs` with `StructureDef::upgrade` if Q2 says (a), else follows
  `sim/upgrades.rs`.
- **T10**: The field's sources are gathered once per tick in the shields step; each object takes the highest factor
  that covers it.
- **T11**: Kind names, appended in phase order and never renamed: `ExophysicsEngine`, `Skysling`, `SlingerMissile`,
  `SlingerRifle`, `HeavyPortal`, `Lancer`, `FusionCore`, `PlasmaTurret`, `RelayArray`, `Observer`, `StarPortal`, `Talon`,
  `Transporter`, `StructuralAnalyzer`, `Demolisher`, `Warden`, `ShieldBattery`.
- **T12**: Every mechanic's state is stored only while set, so no existing golden moves; each slice adds its own golden.
- **T13**: Mechanics test through `TestDef` overrides (no registry lines), which keeps them parallel-safe. Real kinds and
  `crates/sim/tests/` scenarios belong to the entity phases.
- **T14**: Defer weapon-class tags (energy vs antimatter) until research is designed. `crates/ai` gets compile fixes only.

## Not covered by this read

- **Design**: `drone.md`, the Legionnaire files, `modes.md > Archetype: Toggle (a mode switch)`, and the cited sections of
  `systems/combat.md`, `core/vision.md` and `core/tech_and_research.md`.
- **Code** not opened: the internals of `combat/phases.rs::deliver`, `orders/world.rs`, the gate, the shields and buff
  steps, the movement hooks, `crates/ai`.
- **Not verified in code**:
  - that an air unit or a glider leaves an energy doorway cleanly (`production/exit/energy.rs` filters by layer);
  - that HoverVehicle turrets take `aims_by_hull` (inferred from `can_turn_in_place: true` and the docs);
  - whether players can share vision;
  - that the phases in each wave share no files (inferred from module names).
