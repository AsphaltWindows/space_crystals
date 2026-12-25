# Object model — Carriers, kind changes, augmented stats and adding a type

Read this when you work on carriers, changing kind, type and form, augmented stats, vehicle deploy, sides, or add an object type or a capability.

- **Changing kind** (`sim/kinds.rs`): an object that transforms (a Drone deploying into a Beacon,
  a Beacon warping in a building, a Legionnaire converting its weapon, a Peacekeeper raising or lowering its Riot
  Shield) stays the same object, its id included.
  `Sim::change_kind(id, kind, placement)` is the one place a kind changes, and it emits `SimEvent::KindChanged`. It
  keeps the id, owner and facing; the position too, unless the object gets a placement, whose centre it then jumps
  to (`prev_pos` too); the HP, clamped to the new MaxHP (callers interpolate HP themselves); the Shields, clamped
  to the new MaxShields (a kind without any has none, one that gains them starts full); and the energy,
  kept at most the new maximum (`energy::after_change`: a kind without a pool has none, one that gains a pool starts
  at its type's start, so the Recruit a Cathedral trains comes out a Disciple with 50). It rebuilds the
  capabilities from the new def with `capabilities::of_kind` (`sim/capabilities.rs`), which `Sim::insert_object` uses as well: a
  capability whose def part is unchanged keeps its state, a new one starts fresh, one the new kind lacks goes. A
  unit that stays a unit keeps its orders and its move, replanning if its grid changes; a
  kept attack keeps its target and restarts its sequence, or keeps its whole state when the weapon in hand
  stays the same (`combat::weapons`: the Riot Shield's two types, and a Legionnaire pressed to convert, which keeps its
  form's weapon until its conversion ends; a shot or a reload goes on). A unit with two weapons records the one in
  hand in `AttackState::weapon` (the slot, changed only by `combat::take_weapon`; *Combat > The weapons in hand*): left
  out of files while 0 and hashed only while not 0 (`combat/hash.rs`), so a one-weapon unit's state saves and hashes
  as before; the other weapon's running reload waits in `kept_reloads`. Paid state the new kind has no place for (a production
  queue, a construction) is refunded first, as on removal. Call it before 5b (in the commands phase, or a step
  right after 5a), or sync the grids yourself (`paths::sync`). A caller whose new kind isn't functional yet (a
  building warping in) holds its functions back itself. The Warp In and its cancel are its first callers
  (`sim/transform.rs`), then a toggle's press (`Sim::use_ability` in `sim/modes.rs`: Weapon Conversion and
  Riot Shield, see *Type and form*), the deployment (`sim/deploy.rs`, the step right after
  5a) and a vehicle deploy's completion (`sim/vehicle_deploy.rs`, the step right after the Modes step, see
  *Vehicle deploy*). `sim/kinds/tests.rs` unit-tests it. The client rebuilds the visuals of
  a changed object and keeps it selected (see *Commands, events and replays > Events*).
- **Type and form**: a toggle, the Legionnaires' Convert or the Peacekeeper's Riot Shield, sets the state the unit works
  toward. Its **type**, `Object::kind`, is that target: the press switches it at once (`Sim::use_ability`,
  `Ability::switched_kind`, through `Sim::change_kind`, so with a `SimEvent::KindChanged`), whatever the unit is doing,
  a shot it waits for included. What commands the unit reads the type: the gate, the default command
  (`orders::resolution`), the client's selection groups, panel and right-click, so a second press goes to the units the
  first reached, as they are now. Its **form** is what it has in the world now, which its toggle holds: one state,
  `Object::mode_toggle` (`toggle::ModeToggle`: a switch from a form, its ticks done), and one def on both types,
  `UnitDef::mode_toggle` (`ModeToggleDef`: the two forms, the ticks a switch takes, what a press mid-switch does,
  `MidSwitch::Reverse` for the shield and `MidSwitch::FinishThenBack` for the conversion, the commands, and what the
  unit may do between its forms and in each, `Between` and `FormAllows`, and its Tech gate, *Production > Tech
  gates*). The state hash writes it where each mode's own
  state was, as a Riot Shield (`Object::riot_shield`) and as a Weapon Conversion (`Object::conversion`). What the unit
  does in the world reads the form, each through one function of `toggle.rs`: `toggle::form(o)` (its weapon's form, what
  the client draws, `object_render::drawn_kind`), with `combat::weapons(o)` (its AttackAttributes: 5e, the behaviours,
  the threat it is), `allows_attack(o)`, `damage_factor(o)`, `speed_factor(o)` and `holds_still(o)`;
  `riot_shield::mode(o)` tells a shield as the design does. The Modes step works the form toward the type
  (`toggle::step`): at once, or after a shot under way (Firing and Cooldown, `combat::mid_attack`; *Combat > Changes
  that wait for an attack*). Pressed again, a unit waiting takes the new target and drops a change that is back to its
  form (a deferred raise never starts), a conversion under way finishes and converts back, and a shield turns back from
  where it is. Which orders a unit takes follows its type at once, while carrying them out waits for its form
  (`toggle::takes_attack_orders(kind)` for the first, `allows_attack(o)` for the second). A Legionnaire's two forms
  share everything but the weapon, so its shape, sight and speed are its type's and its form's alike.
- **Augmented stats** (amend it; `augmentation.rs`; `augmentation/stats.rs`; `augmentation/levels.rs`;
  `factions/cults/augmentation.md > Increments`): a unit's MaxHP, top speed and weapon are read through accessors that
  apply its Augmentations, and only through them: `Object::max_hp_with(research)`, `Object::movement(research)` and
  `Object::max_speed(research)` (before the mode's `Mover::speed_factor`), and `combat::weapons(o, research,
  slots)` (a `Weapons` view by reference, `docs/architecture/combat.md`), or `combat::cycling_weapon(o, research)`, a
  copy; by reference, `Object::movement_ref` (below). The kind's
  numbers (`ObjectDef::max_hp`, `UnitDef::movement`, `UnitDef::attack`) and `Object::max_hp` (a tier's, a site's, a
  transformation's) are the values before them. The effects table is data (`defs/cults/augmentation.rs`: Levels 1 to 3 of each line, `Level::L3` in `augmentation/levels.rs`, researched at the Temple, Level 3 needing a Shrine, `factions/cults/structures/temple.md > Research (first set)`), and which
  kinds take Augmentations, armed or not, is `UnitDef::augmentable` (the four Cults infantry types, the Recruit alone
  unarmed).
  - **The amounts follow the owner's current levels**, read whenever a stat is (research is
    retroactive: every Cults stat upgrade applies to the units that exist). A unit stores which Augmentations it
    has, never their amounts or a level. `Research<'a>` is a view of the players' research. `LineLevels::of(player)`
    is the one place a player's levels come from: each `ResearchLine`'s highest level among the technologies they have
    completed (`Player::techs`; 0 without one), small, `Copy` and stored nowhere, allocating nothing; every effect of a
    line reads it, the Augmentations' amounts through `Levels::of` (`Levels::of_lines`), a weapon's Damage and a
    type's armour (`docs/architecture/combat.md`, weapon and armour upgrades). `Research::lines(owner)` and `Research::lines_of(o)` give the line
    levels, `Research::levels` and `levels_of` the Cults' `Levels`; `Research::at(levels)` and `at_lines(lines)` put
    everyone at given levels, for tests. **A defeated player's units keep their research** as they turn neutral,
    frozen at the defeat (`core/game_rules.md > On Defeat`), so nothing on them
    changes: `economy::defeat` sets `Object::kept_research` to their owner on those whose stats follow it,
    `economy::defeat::keeps_research` (an Augmentation, a weapon in hand that a level of the owner's raises, or a
    type whose armour a level of the owner's raises, so a game without research keeps none but the augmented units'; hashed
    under a tag and saved only while set), and `Research::levels_of(o)`, the accessors' one lookup, reads the levels of
    `o.owner.or(o.kept_research)`. No copy of the levels is needed: a defeated player owns no structure, so
    completes no research again. A1 checks that only a neutral unit keeps research, a defeated player's, and only one whose stats follow it.
  - **Why this shape.** The systems that hold the objects mutably (phases 5a, 5d and 5e, the network's regeneration)
    take a `Research` beside them, a borrow of the players alone, which a `Sim` method couldn't be; code that has the
    `Sim` asks `Sim::research()`. Stats stored on the object would go stale when a level completes or a def changes
    (rejected alternative). A unit without an Augmentation costs a branch (`Augmentation::is_none`): the loops over
    every unit (phases 5a, 5d and 5e) borrow its kind's numbers (`Object::movement_ref`, `combat::weapons`, which make
    an augmented unit's in a slot of the caller's), through accessors inlined into them, their augmented paths out of
    line (`augmented_increments`, `augmented_movement`); an augmented unit looks its owner up among the few players.
    Research that changes a kind's accelerations (`Effect::Acceleration`; `factions/colonists/structures/
    relay_array.md > Research > Low-Latency Control`) takes the out-of-line path too, which applies it first
    (`tech_effects::accelerated`): the fast path's one check more is a bit per player that has such an effect, found as
    the `Research` is made (`Research::may_accelerate`), so a unit whose owner has none costs a mask test. The
    behaviours keep a unit's increments (`orders::world::Unit::increments`) and work out its top speed only where they
    need it. Measured (release, 10 interleaved rounds against build, load average 1.5 to 2.2): `movement_perf` 0.481 ms
    and `recruits_perf` 0.078 ms a whole tick on both sides; a first version that copied the numbers out
    (`Object::movement`, `combat::weapons` in the loops) ran `movement_perf` 2% slower.
  - **HP restored** goes up to `max_hp_with`: the repair's (`repair::damage`, whose MaxHP also sets its rate and its
    price's steps) and the regeneration's (`crate::hp_restoration::regeneration`). No repairer repairs infantry yet.
  - **HP when MaxHP changes**: `augmentation::follow_max`, applied by
    `augmentation::set` (the Altar's orders, and `DebugCommand::SetAugmentation`), by a completed level
    to every unit of its owner's with the line's Augmentation, on the map or held (`Sim::complete_research`).
    Up, the HP rises as
    much: `transform::follow_max`'s rule, the damage staying. Down, the HP stays unless it is above the new MaxHP:
    there the two rules part, as a transformation's keeps the damage. No floor; an augmentation
    never kills.
  - **Kind changes** (`Sim::change_kind`): a unit keeps its Augmentations as a kind that can have them, loses them as
    any other, its HP within the new kind's MaxHP with those it keeps; `Sim::train` follows the MaxHP with them before
    and after (a Constitution Recruit's 60 is a Militant's 60).
  - **What they don't change** reads the weapon before them (`combat::weapon_in_hand`): the threat a unit is to the
    scans (`combat::threat`, its TargetDomain) and `can_attack_now` (its ranges); and the TurnRate. A weapon borrowed
    from another kind (a Recruit's or a Disciple's in the Garrison, the Militant's) is that kind's, read
    from its def (`combat::occupants::weapon`, `weapon_of`), and the effects apply to a unit's own attack only
    (`augmentation::augmented`; `factions/cults/structures/garrison.md`);
    a Militant or a Gunner inside fires its own through `combat::weapons`.
  - **The guard**: `tests/augmentation/raw_reads.rs` scans the sim's and the client's code, outside the defs, the
    accessors and the tests, for the reads past the accessors (`.max_hp()`, a `.movement` field, `weapon_of(`), and
    fails on any its list doesn't allow with a reason (a structure's MaxHP, a turn rate, a kind's weapon). A new read
    goes through the accessor, or joins the list with its reason. A test rather than unreachable fields: the defs are
    public data that their own tests and the client's panels read, and `Object::max_hp` stays the structures' MaxHP.
- **Vehicle deploy** (`vehicle_deploy.rs`; `orders/vehicle_deploy.rs`; `sim/vehicle_deploy.rs`): a unit of a pair of
  types becomes the pair's other type in place, by an order that takes its type's frames and can't be cancelled, unlike
  a toggle (`"**the deploying process is what actually changes the` `unit**: it stays the mobile type until the process
  completes"`). **Data**: each type of a pair has a row, `UnitDef::vehicle_deploy` (`VehicleDeploy { into, frames }`),
  so a new pair is a def row on each type (the Artillery Rig's and the Laser Battery's pairs; the Transport's next).
  **The order**, `OrderKind::VehicleDeploy { into }` (the panel's R, `PanelCommand::VehicleDeploy`), names the type the
  unit becomes, so a Deploy pressed twice is no Undeploy; it starts in 5a (`Behaviour::VehicleDeploy`, a `Progress`),
  stops the unit where it is and keeps it from attacking (`Unit::may_attack`), and the step after the Modes step counts
  its frames and completes it (*Tick pipeline*). **Held orders**: a deploy under way stays the current order whatever is
  given (`Orders::give`, `Sim::drop_orders`): an order given meanwhile is held behind it, Shift-queued ones after that.
  **The gate** skips its per-unit capability filters for a deploying unit (its target checks still apply) and refuses it
  only another deploy (`Reject::Deploying`); every other unit goes through `vehicle_deploy::can_take`, the one rule the
  gate and the completion share, which adds that a type that can't move (`vehicle_deploy::immobile`: MaxSpeed 0, a
  deployed Rig) takes no order that would move it (`vehicle_deploy::moves`; `Reject::CannotMove`). **The client** judges
  a deploying unit as the type it becomes (`Modes::becomes`: its A and its right-click), and says a dropped order as the
  gate's refusal of it (`feedback::dropped_text`). **The targeted form** (the Prospector's, `OrderKind::VehicleDeployAt
  { into, origin, orientation }`): the unit walks to its site (`vehicle_deploy::site`, turned as the ghost was), checks
  it on arrival, brakes, turns in place to face the structure's Side B (`vehicle_deploy::facing`), then takes its
  frames, and becomes the structure on its site, turned so (`Sim::complete_deploy_at`).
- **Mechanics implemented once**: `Progress` (`progress.rs`), ticks done of a total
  in the fixed point of the design, so that a tick at part speed counts its share of a tick; a transformation
  counts its frames with one (`Transform`). The toggle rule (`toggle.rs`, see *Type and form*):
  `toggle::pressed` switches the type at the press and `toggle::step` works the form toward it, for the Riot Shield
  and the Weapon Conversion alike, in one state (`ModeToggle`). The other timers don't use `Progress` yet, because
  their hashed bytes would change: production, construction, the Extraction Facility's cycle, the Weapon Conversion,
  the Riot Shield, a worker's mining and unloading, and the Tunnel Network's held units. Each moves at the next
  re-bless of the goldens that touches it. **New timers use `Progress`.**
- **Sides** (`sides.rs`): `sides(kind, orientation)` gives the letters of a structure's sides
  that face north, east, south and west (`[SideLetter; 4]`, `None` for other objects). Unturned, the letters of its
  `SymmetryType` (AAAA to ABCD) run clockwise from the top side; a flip mirrors them, then the rotation turns them
  with the building. A Barracks (ABAC) has its exit B on the east side unturned, on the south side turned 90°
  clockwise.
- **Footprints don't overlap** (no buildings on resources), with one exception, the pair of an
  Extraction Plate and the uncovered crystal patch it is placed onto (`ObjectKind::may_overlap`;
  `factions/gdo/economy.md > ExtractionPlate`). Scenario validation (`scenario/validate/occupied.rs`, for the map's
  objects and the Starting Layouts alike), debug spawns (`Reject::Overlaps`) and the placement check (see *Placement
  and the build area*) apply it. A plate must stand exactly on a patch (`placement::Onto`), which the placement check
  and map validation ask alike; only a debug spawn puts one on bare ground, where it mines nothing (see *Economy*).

**Adding an object type**
1. Add its def module with its `static ObjectDef`, a citation for every value (*Adding a unit or structure*), and its
   line at the end of the kind registry (`kind_registry!` in `defs.rs`), whose doc comment cites the design section.
   That one line makes the `ObjectKind` variant, its place in `ObjectKind::ALL` and its arm of `ObjectKind::def()`.
   Missing numbers become named consts tagged with the question id.
2. Its capability state follows from its def (`Capability::fresh`, `sim/capabilities.rs`; units get idle `orders`
   and `mover`), and give it its client module, with its line in the client's kind registry (*Adding a unit or
   structure*). Its per-object values, if it has any, are `SpawnSettings::defaults`' (the editor's fields follow
   them).
3. Test it. Spawn it in a small inline scenario, then check its initial state and its behaviour.

## Adding a capability
1. Give it its own module with its state type (deriving `Clone, Debug, PartialEq, Serialize, Deserialize`) and logic.
2. Add `pub <name>: Option<State>` to `Object`, with a doc comment citing the design, and unset it in `bare`
   (`sim/capabilities.rs`), whose `Object` literal names every field.
3. Put its per-type parameters on `ObjectDef`, with citations (`UnitDef::NONE` gives the default for the types that
   lack it).
4. In its module, implement `Capability` (`sim/capabilities.rs`) on a unit struct, and add that struct as one row at
   the end of `CAPABILITIES`, the list that a new object, a load, a change of kind, the removal path, the state hash
   and the invariants go through in order. Its steps:
   - `tags` and `hash`: its tag in the state hash, always the next free number, above the highest in the list, never
     one reused; it hashes only while set, so the goldens stand. The list's test pins the order and checks the tag;
   - `fresh`: what a new object of a kind starts with, from its def;
   - `load`: what a state saved before it existed lacks;
   - `on_change_kind`: keep it, start it afresh from the new kind's (the `fresh` object), or drop it. A paid state is
     refunded by `Sim::change_kind` itself, before;
   - `forget`: its references to the objects leaving the game;
   - `invariant`: its module under `testing/invariants/`.

   A step it doesn't implement keeps the trait's default: unset on a new object, nothing added on a load, kept as it
   is through a change of kind, nothing to forget, no invariant. `tags` and `hash` have no default.
5. Insert its update phase into `Sim::step` at a deliberate position (see *Tick pipeline*).
6. Add the `Command`s that drive it, with validation, and the `SimEvent`s the client needs. A unit's mode (a
   toggled ability such as the Riot Shield) is not an order: it goes through `Command::Ability` (an `Ability`
   variant, see *Commands, events and replays*), never into the order queue.
7. Write unit tests in the module and a scenario test in `crates/sim/tests/`.
