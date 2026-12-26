//! Phase 5d, the one movement pipeline — `docs/movement.md > 4`, `docs/movement.md > 6`. The only code that writes
//! a unit's `pos` (besides a debug teleport).
//!
//! Units move one after another in id order. Each steers at its path's steering waypoint, sweeps its box against
//! the tiles and the other units of its layer, and commits a position that overlaps nothing that blocks it
//! ([`space::blocks`]: every unit but the exceptions, and a crusher's crushable
//! enemies, which it kills); the spatial grid is updated at each commit, so later units see earlier ones where they
//! now are. No overlap therefore holds by construction, and the id order makes it deterministic
//! (`docs/movement.md > 4`).
//!
//! - [`space`]: the spatial grids (one per collision layer), the box sweep, and [`space::blocks`], the single
//!   filter for collision exceptions: gathering Drones, units that already overlap, and
//!   a crusher's crushable enemies.
//! - [`crush`]: crushing (`systems/units.md > UnitCollision > Crushing`): whose move crushes this tick, and the
//!   crushable enemies it kills, which leave the grid at once and the game at the end of the phase.
//! - [`scratch`]: the phase's scratch, rebuilt every tick: every unit as the others see it, the objects the units
//!   head for, and the turn budget phase 5e reads ([`Turns`]).
//! - [`collide`]: one unit's move by the rules of `docs/movement.md > 6.3`: lane seeking among the units it has to
//!   pass (oncoming ones, and idle groups that make way), then the rules after the sweep.
//! - [`stuck`]: progress, stuck detection and recovery (`docs/movement.md > 6.5`); [`creep`]: the creeping turn in
//!   the plan of a vehicle whose leg starts pressed against terrain or a structure (`docs/movement.md > 6.11`).
//! - [`yielding`]: an idle unit's sidestep for a blocked unit of its owner (`docs/movement.md > 6.6`).
//! - [`model`]: the models of the units with momentum, [`drag`] (DragMovement), [`wheeled`]
//!   (FixedTurnRadiusMovement: the turn by speed on a fixed radius, braking, backing up on the Reverse order, the
//!   forward loop) and [`tracked`] (SpeedTurnRadiusMovement: the tread law, the spin, the speed each turn is
//!   taken at); [`follow`]: one unit's tick along its path, shared by every model.
//! - [`separate`]: an idle unit that overlaps another moves off it.
//! - [`glider`]: GliderMovement, the model of the units that never stop, in place of a unit's tick along its
//!   path; [`air`]: the soft separation of air units from each other, after every unit has moved.
//!   [`approach`]: a Glider's landing approach, which ends stopped over its point, in place of its flight, and its hold
//!   in the air while it is over that point, on an Airfield's slot or rising off one.
//! - [`doorway`]: a released unit walking out of its producer's exit doorway, the one case in
//!   which a unit's box overlaps a structure: `collide::World::door` is where the tiles of that building stop
//!   blocking it. Out of a portal's energy doorway the unit walks straight from the
//!   centre along its heading, in its own movement model, and makes no other move until it is clear
//!   (`doorway::emerge`, `collide::World::straight`).
//!
//! **Object goals** (`MoveGoal::Object`): the step looks up the object each such unit heads for
//! ([`Chased`]). The unit has arrived once the gap between the two shapes is within the goal's `reach`, or at the
//! end of its path when the object hasn't moved since it was planned (the nearest point it can reach); the
//! chase's progress, the occupied-target rule and queueing behind attackers are in [`stuck`].
//!
//! Other movement models replace the `desired direction → facing and velocity` part of a
//! unit's tick, as [`drag`], [`wheeled`] and [`tracked`] do in [`follow`]; crushing is an exception in
//! [`space::blocks`] and a kill at the crusher's commit ([`crush`]).

mod air;
mod approach;
mod collide;
mod creep;
mod crush;
mod doorway;
mod drag;
mod follow;
mod glider;
mod model;
mod round;
mod scratch;
mod separate;
mod space;
mod stride;
mod stuck;
mod tracked;
mod turns;
mod wheeled;
mod yielding;

use std::collections::BTreeMap;

use glam::Vec2;

use crate::augmentation::Research;
use crate::combat;
use crate::defs::{Domain, MovementAttrs, UnitBaseDef, UnitDef};
use crate::events::SimEvent;
use crate::ids::ObjectId;
use crate::map::Map;
use crate::math;
use crate::mover::{Approach, Locomotion, MoveGoal, Mover, Orientation};
use crate::nav::Nav;
use crate::object::Object;
use crate::paths;
use crate::popup;
use crate::production::ExitDoor;
use crate::shape::Shape;
use crate::units::{SU_PER_GU, TICKS_PER_SECOND, Tick, TilePos, secs};

use collide::World;
pub(crate) use drag::flight_ticks;
#[cfg(test)]
use follow::step_unit;
use follow::step_unit_on;
use glider::Glider;
use model::Model;
pub(crate) use scratch::{Chased, Scratch, Turns};
pub use scratch::{Deviations, MOVEMENT_MODELS, MoveCounters, TightSpots, TurnWaypoints};
use scratch::{body_of, layer_of, obstacle_layer, oriented_of, unit_of};
#[cfg(test)]
use space::Body;
pub use tracked::tight::NODE_BUDGET as MANOEUVRE_NODE_BUDGET;
pub(crate) use tracked::tight::tight_route;
pub(crate) use yielding::clear_spot;

/// The most a unit turns in one tick, radians: its TurnRate (`systems/combat.md >
/// LocomotionOrientationConstraints[TurnRateMovement]`). None for a Glider: its flight alone turns it, by its
/// speed (`glider`), so nothing is left of a tick's turn for an aim of its base in phase 5e. None for a
/// FixedTurnRadiusMovement unit either (`systems/combat.md >
/// LocomotionOrientationConstraints[FixedTurnRadiusMovement]`:
/// it can't turn stationary, and moving its turn is `currentSpeed / MinimumTurnRadius`, made by its drive in
/// phase 5d, `wheeled`). A SpeedTurnRadiusMovement unit's SpinRate, the most its treads turn it in a tick,
/// stopped (`systems/units.md > SpeedTurnRadiusMovement > The turning law`): a stopped one aims by
/// spinning its hull. Moving it turns less (`tracked`), and phase 5d notes what its speed took of the budget with
/// what it turned ([`tracked_turn_noted`]).
pub(crate) fn turn_rate(movement: &MovementAttrs) -> f32 {
    match movement {
        MovementAttrs::Glider { .. } | MovementAttrs::FixedTurnRadius { .. } => 0.0,
        MovementAttrs::SpeedTurnRadius { .. } => movement.spin_rate().unwrap_or(0.0),
        _ => movement.turn_rate().unwrap_or(f32::INFINITY),
    }
}

/// What phase 5d notes in [`Turns`] for a SpeedTurnRadiusMovement unit that turned `turned` and carries
/// `momentum` into the next tick: the angle turned, and the part of SpinRate its speed leaves no tread for
/// (`SpinRate × |v| ÷ MaxSpeed`, the law's `maxTurnRate = SpinRate × (1 − |v| ÷ MaxSpeed)` the other way round). So
/// phase 5e's aim of its hull has what the law leaves it at that speed, never less than nothing, and the full SpinRate
/// once it stands.
fn tracked_turn_noted(movement: &MovementAttrs, turned: f32, momentum: Vec2) -> f32 {
    let spin = movement.spin_rate().unwrap_or(0.0);
    let max = movement.max_speed();
    let taken = if max > 0.0 {
        spin * (momentum.length() / max).min(1.0)
    } else {
        0.0
    };
    (turned + taken).min(spin)
}

/// What only DragMovement asks of a unit of `movement` whose base is `base`, at `pos` (`drag::Terms`), not pressed
/// against anything (the moving tick takes that from the mover).
fn terms_at(movement: &MovementAttrs, base: &UnitBaseDef, pos: Vec2, map: &Map) -> drag::Terms {
    drag::Terms {
        rugged: matches!(*movement, MovementAttrs::Drag { .. })
            && map
                .tile_preset(TilePos::containing(pos))
                .is_some_and(|preset| preset.rugged),
        drag_only: base.brakes_by_drag,
        pressed: false,
        brakes: false,
    }
}

/// The speed, in space units a tick, a unit of acceleration `accel` (space units a tick²) restarts at from rest when
/// its last move met an obstacle (`Mover::pressed`): the un-sticking creep
/// (`systems/units.md > UnitCollision > Collision Response (Un-sticking)`), a frame's acceleration at the design's
/// 16 frames a second (`core/scale.md > Units in the design docs`), so as fast a second at any rate of ticks.
pub(crate) fn creep_speed(accel: f32) -> f32 {
    accel * TICKS_PER_SECOND as f32 / 16.0
}

/// A vehicle's step out of what it is pressed against, `step`, its part against the unit vector `travel` of its leg's
/// travel dropped: it drives to the side or along that travel, never against it, backwards on a forward leg and
/// forwards on a leg of the Reverse order. No vehicle drives backwards by itself (`systems/units.md > UnitCollision >
/// Collision Response (Un-sticking)`, Collision handling, not driving): only a blocked turn's push may move it back
/// off what it is pressed against (`World::push_clear`).
pub(super) fn scraped(step: Vec2, travel: Vec2) -> Vec2 {
    step - travel * step.dot(travel).min(0.0)
}

/// Where a vehicle at `from` gets to by the step `step` it takes pressed, one already [`scraped`] of its part against
/// the unit vector `travel`: the whole step where its Silhouette lies free at its end (`World::clear`), else its
/// slide along what blocks it (`World::shuffle`). Not a slide with a part against `travel`: a slide along the axes can
/// leave a step to the side of a turned vehicle partly backwards, a wall square to that step taking the rest, and such
/// slides tick after tick would back it up; then it stays. `touched` is scratch.
fn scrape(world: &mut World, from: Vec2, step: Vec2, travel: Vec2, touched: &mut Vec<usize>) -> Vec2 {
    touched.clear();
    if world.clear(from, step, touched) {
        return from + step;
    }
    let at = world.shuffle(from, step, touched);
    if (at - from).dot(travel) < 0.0 { from } else { at }
}

/// The step a unit of the type `unit`, moving by `movement` (its Augmentations'), would make in its next tick if it
/// braked (`Locomotion::Stopping`: its model's coast), before what blocks it: zero for one that stops within the tick.
/// `orders::engage::close_in` asks it of a chaser (`systems/controls/command_behaviors.md > AttackingObject`, step 4's
/// Pursuit braking).
pub(crate) fn braking_step(
    unit: &UnitDef,
    movement: &MovementAttrs,
    mover: &Mover,
    pos: Vec2,
    facing: f32,
    map: &Map,
) -> Vec2 {
    let terms = terms_at(movement, unit.base_def(), pos, map);
    Model::of(movement, mover, terms).map_or(Vec2::ZERO, |model| model.braked(mover.momentum, facing))
}

/// A unit's stop if it braked from now ([`stopping`]).
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub(crate) struct Stop {
    /// The ticks phase 5d takes for it, the one it brakes to rest in included: none for a unit at rest. A turn in
    /// place waits for them ([`turn_in_place`] turns a unit at rest only), unless it turns as it slides on.
    pub(crate) ticks: u32,
    /// How far it goes in them, su.
    pub(crate) drift: Vec2,
    /// Whether it turns in place as it slides on ([`turn_while_sliding`]), its turn alongside its stop.
    pub(crate) turns_sliding: bool,
}

/// How a unit of the type `unit`, moving by `movement` (its Augmentations'), would stop if it braked from now: its
/// [`braking_step`] tick after tick, before what blocks it, as phase 5d steps it ([`Stop`]). `orders::approach` prices
/// a turn in place by a unit that is moving with it (`systems/controls/command_behaviors.md > AttackingObject >
/// Algorithm` 4).
pub(crate) fn stopping(
    unit: &UnitDef,
    movement: &MovementAttrs,
    mover: &Mover,
    pos: Vec2,
    facing: f32,
    map: &Map,
) -> Stop {
    let terms = terms_at(movement, unit.base_def(), pos, map);
    let model = Model::of(movement, mover, terms);
    let turns_sliding = !terms.drag_only && matches!(model, Some(Model::Drag(_)));
    let stop = |ticks, drift| Stop {
        ticks,
        drift,
        turns_sliding,
    };
    // A unit with momentum coasts this tick (`step`), the one it brakes to rest in among them.
    if mover.momentum == Vec2::ZERO {
        return stop(0, Vec2::ZERO);
    }
    let Some(model) = model else {
        return stop(1, Vec2::ZERO);
    };
    let (mut momentum, mut drift) = (mover.momentum, Vec2::ZERO);
    for ticks in 1..=STOPPING_TICKS {
        momentum = model.braked(momentum, facing);
        if momentum == Vec2::ZERO {
            return stop(ticks, drift);
        }
        drift += momentum;
    }
    stop(STOPPING_TICKS, drift)
}

/// The most ticks [`stopping`] follows a unit's braking for, 16 s: every model stops well within it.
const STOPPING_TICKS: u32 = secs(16.0);

/// A tick of a unit of the type `unit`, moving by `movement` (its Augmentations') at `speed_factor` (`Mover`'s), at
/// `pos` facing `facing` with `momentum`, driving at the point `to` with nothing in its way: its model's open tick, as
/// phase 5d drives it where no tile or unit is in its way. A unit with no model turns at its [`turn_rate`] first and
/// steps at its MaxSpeed once it faces the point. Returns its move, which a model carries on as its momentum.
/// `orders::approach` rolls a chase out by it (`systems/controls/command_behaviors.md > AttackingObject > Algorithm`
/// 4).
#[expect(
    clippy::too_many_arguments,
    reason = "the unit, how it moves, where it stands, faces and goes, and the ground"
)]
pub(crate) fn drive_open(
    unit: &UnitDef,
    movement: &MovementAttrs,
    speed_factor: f32,
    pos: Vec2,
    facing: &mut f32,
    momentum: Vec2,
    to: Vec2,
    map: &Map,
) -> Vec2 {
    let terms = terms_at(movement, unit.base_def(), pos, map);
    let mover = Mover {
        speed_factor,
        ..Mover::default()
    };
    let (rate, leg) = (turn_rate(movement), to - pos);
    if let Some(model) = Model::of(movement, &mover, terms) {
        return model.open(leg, facing, rate, momentum);
    }
    if leg == Vec2::ZERO || !math::turn_toward(facing, math::wrap_angle(math::vector_angle(leg)), rate).done {
        return Vec2::ZERO;
    }
    leg.clamp_length_max(movement.max_speed() * speed_factor)
}

/// Phase 5d (`docs/movement.md > 4`): builds the spatial grids from **all** units, this tick's spawns included
/// (they are obstacles, though not moved), then moves every unit before `first_new`, in id order, updating the
/// grid at each commit. A unit whose attack holds its base (`combat::may_move`, `combat::may_turn`) stands and
/// keeps its goal, and so does an aircraft rising out of an air door (`Mover::rises`), and a Glider
/// held in the air by its landing: over its slot, on it, or rising off it (`approach`), a Glider otherwise flying
/// whatever its attack does. An idle unit asked to
/// make way takes its sidestep in its turn, like any move (`yielding::sidestep`); the sidesteps asked for in this tick
/// are noted when every unit has moved (`yielding::apply`) and begin in the next. A lowered pop-up turret that
/// wants to rise asks its owner's idle units over its footprint the same way (`yielding::make_way`). The angle each
/// unit turned goes to [`Turns`], for phase 5e. Each moves by its movement numbers as its Augmentations make
/// them, at its owner's levels in `research`. A crusher whose move crushes passes through the crushable enemies
/// in its way and kills those it overlaps or sweeps (`crush`): they make no move of their own after it, and their
/// `SimEvent::Crushed` come once every unit has moved. Returns them, for the removal path.
#[expect(
    clippy::too_many_arguments,
    reason = "phase 5d's state, in the parts of the sim it reads and writes"
)]
pub(crate) fn step(
    objects: &mut BTreeMap<ObjectId, Object>,
    first_new: ObjectId,
    map: &Map,
    nav: &Nav,
    scratch: &mut Scratch,
    tick: Tick,
    research: Research,
    vision: &crate::vision::Vision,
    events: &mut Vec<SimEvent>,
) -> Vec<ObjectId> {
    // The deviations are phase 5c's, counted before this step (`paths::checks::deviation_check`).
    scratch.counters = MoveCounters {
        deviations: scratch.counters.deviations,
        ..MoveCounters::default()
    };
    scratch.bodies.clear();
    scratch.chased.clear();
    scratch.engaged.clear();
    scratch.doors.clear();
    scratch.requests.clear();
    scratch.rising.clear();
    scratch.turns.0.clear();
    scratch.crushed.clear();
    for layer in &mut scratch.layers {
        layer.reset(map.width(), map.height());
    }
    for o in objects.values() {
        let mut augmented = None;
        let Some((unit, movement, half)) = unit_of(o, research, &mut augmented) else {
            // A pop-up turret that a unit keeps from rising (`popup`).
            if popup::is_blocked(o)
                && let Some(placement) = &o.placement
            {
                let half = Vec2::new(placement.w as f32, placement.h as f32) * (SU_PER_GU / 2.0);
                scratch.rising.push((o.owner, o.pos, half));
            }
            continue;
        };
        let mover = o.mover.as_ref().expect("units have movers");
        let index = scratch.bodies.len() as u32;
        let body = body_of(o, mover, movement, half);
        // Its box: a turned Silhouette's bounding box.
        let half = body.half;
        scratch.bodies.push(body);
        scratch.chased.push(match mover.goal {
            // Where it counts as being: a Glider past the map's edge at the nearest edge tile.
            MoveGoal::Object { id, .. } => objects.get(&id).map(|target| Chased {
                id,
                pos: target.map_pos(map),
                shape: Shape::on_map(target, map),
                velocity: target.mover.as_ref().map_or(Vec2::ZERO, |mover| mover.velocity),
                airborne: crate::combat::object_domain(target) == crate::defs::Domain::Air,
            }),
            MoveGoal::None | MoveGoal::Point(_) => None,
        });
        scratch.engaged.push(o.attack.as_ref().and_then(|attack| attack.target));
        // Only while its box still overlaps the footprint (a teleport may have taken it away).
        let door = mover.exit.and_then(|building| ExitDoor::of(objects.get(&building)?));
        scratch.doors.push(door.filter(|door| door.holds(o.pos, half)));
        if let Some(layer) = obstacle_layer(o, unit) {
            let kinds = scratch.bodies[index as usize].kinds();
            let pos = scratch.bodies[index as usize].pos;
            scratch.layers[layer].insert(index, pos, half, kinds);
        }
    }

    // The bodies were pushed in this same order.
    let mut index = 0;
    for o in objects.values_mut() {
        // The braking its behaviour asked of it in phase 5a, for this tick alone (`Mover::brake`): taken from every
        // mover, so that none keeps it past the tick.
        let brakes = o.mover.as_mut().is_some_and(|mover| std::mem::take(&mut mover.brake));
        let mut augmented = None;
        let Some((unit, movement, half)) = unit_of(o, research, &mut augmented) else {
            continue;
        };
        let me = index;
        index += 1;
        // The turn its behaviour asked of it in phase 5a, for this tick alone (`Mover::turn_to`).
        let (turn_to, creep_to) = o
            .mover
            .as_mut()
            .map_or((None, None), |mover| (mover.turn_to.take(), mover.creep_to.take()));
        // A unit crushed earlier in the tick is dead: it makes no move.
        if o.id >= first_new || scratch.crushed.iter().any(|crush| crush.victim == me) {
            continue;
        }
        // A unit in stasis is left as it is, its mover's velocity and path kept for afterwards (`crate::stasis`).
        if crate::stasis::holds(o) {
            continue;
        }
        // An aircraft rising out of an air door holds still, keeping its goal, until its rise is over
        // (`Mover::rises`).
        // A falling unit holds still, on its landing spot (`crate::paradrop`), and so does one in a Transport's delay
        // (`crate::transport`) and one disabled, its goal and path kept (`crate::disable`): the units that can't act
        // but for those in stasis, left above.
        let frozen = !crate::acts::can_act(o);
        let rising = o.mover.as_mut().is_some_and(Mover::rises) || frozen;
        // `systems/combat.md > UnitBaseSource`: while its attack aims, fires or cools down, a unit's base neither
        // moves nor turns (the attack turns it while aiming, in phase 5e).
        let held = rising || !combat::may_move(o) || !combat::may_turn(o);
        // A Glider on an Airfield's slot, landing or down, holds still there (`approach::holds`), and so does
        // one over the point of its landing approach while the order that sent it there runs (`approach::stale`).
        let on_slot = crate::landing::of(o).is_some();
        // Its landing's frames, for one landing along a runway or down on one (`approach::touch_down`).
        let descent = crate::landing::of(o).map(|landing| landing.descent);
        let ordered = o.orders.as_ref().is_some_and(|orders| orders.current.is_some());
        let mover = o.mover.as_mut().expect("units have movers");
        let base = unit.base_def();
        // Its type's Domain, its own over its base's (`UnitDef::domain`).
        let domain = unit.domain();
        let layer = layer_of(domain);
        let (from, facing) = (o.pos, o.facing);
        let door = scratch.doors[me];
        if door.is_none() {
            mover.exit = None;
            mover.exit_heading = None;
        }
        // Whether its move this tick crushes (`crush::drives`): its own body says so, for its turn alone.
        // By its type's flag, its own over its base's (`UnitDef::crushes`).
        let crushing = crush::drives(unit.crushes(), mover, held || brakes);
        scratch.bodies[me].crushes = crushing;
        let mut world = World {
            grid: paths::unit_grid(nav, unit, half * 2.0),
            layer: layer.map(|l| &scratch.layers[l]),
            bodies: &scratch.bodies,
            me,
            contact: base.contact_step,
            door,
            lanes: &mut scratch.lanes,
            counters: &mut scratch.counters,
            mine: scratch.bodies[me],
        };
        let mut turned = 0.0;
        // A unit with momentum brakes it off before anything else (`drag`), and its drag is doubled on
        // Rugged terrain: the tile under its centre (`systems/units.md > Which tile counts`).
        // An air HoverCraft brakes by its drag alone (`UnitBaseDef::brakes_by_drag`, `drag`).
        // A unit whose last move met an obstacle restarts pressed against it, in this tick only (`creep_speed`).
        // A chaser braking for this tick steers on as it brakes (`drag::Terms::brakes`), but a FixedTurnRadiusMovement
        // one: it can't turn as it stops, and brakes straight along its facing, below (`systems/combat.md >
        // LocomotionOrientationConstraints[FixedTurnRadiusMovement]`).
        let straight = brakes && matches!(movement, MovementAttrs::FixedTurnRadius { .. });
        let terms = drag::Terms {
            pressed: std::mem::take(&mut mover.pressed),
            brakes: brakes && !straight,
            ..terms_at(movement, base, o.pos, map)
        };
        let coasting = mover.momentum != Vec2::ZERO;
        let failed = if let Some(glider) = Glider::of(movement) {
            if approach::stale(mover, ordered) {
                mover.stop();
            }
            if let (Some(_), Some(descent)) = (mover.touchdown, descent) {
                // Its landing along a runway, and its stand on it once down (`approach::touch_down`).
                approach::touch_down(&mut o.pos, &mut turned, mover, descent);
            } else if approach::holds(mover, on_slot, rising) {
                // Its landing holds it still in the air: over its slot, on it, and rising off it (`approach`).
                approach::hold(mover, &mut turned);
            } else if let (Some(Approach::Flying), MoveGoal::Point(spot)) = (mover.approach, mover.goal) {
                // Its landing approach, in place of its flight (`approach`).
                approach::fly(&glider, &mut o.pos, &mut o.facing, &mut turned, mover, spot);
            } else {
                // A Glider never stands, waits nor yields: it flies, whatever its attack does (`glider`). It flies over
                // the building it came out of and circles back over it: its doorway is left for good.
                mover.exit = None;
                mover.exit_heading = None;
                glider.fly(
                    &mut o.pos,
                    &mut o.facing,
                    &mut turned,
                    mover,
                    scratch.chased[me].as_ref(),
                    half,
                    map,
                );
            }
            false
        } else if held || straight || (brakes && !coasting) {
            // A unit in an attack sequence is busy: it doesn't yield. So is a chaser braking for a tick: at rest it
            // stands, and a FixedTurnRadiusMovement one brakes straight along its facing, its coast; one of any other
            // model with momentum steers along its way as it brakes, below (`drag::Terms::brakes`).
            mover.sidestep = None;
            wait(mover, tick);
            if let Some(model) = Model::of(movement, mover, terms) {
                model.coast(&mut o.pos, o.facing, mover, &mut world, &mut scratch.touched);
            }
            false
        } else if let Some(ExitDoor::Centre(portal)) = door {
            // Out of a portal's energy doorway the unit walks straight along its heading, with or without a
            // goal, and makes no other move until it is clear.
            doorway::emerge(
                &mut o.pos,
                &mut o.facing,
                &mut turned,
                mover,
                movement,
                terms,
                &portal,
                &mut world,
                &mut scratch.touched,
                &mut scratch.requests,
                scratch.chased[me].as_ref(),
                &scratch.engaged,
                tick,
            )
        } else if scratch.bodies[me].yields
            && !coasting
            && door.is_none()
            && separate::step(
                &mut o.pos,
                &mut o.facing,
                &mut turned,
                mover,
                movement,
                &mut world,
                &mut scratch.touched,
            )
        {
            // An idle unit that overlaps another moves off it.
            false
        } else if mover.goal == MoveGoal::None && mover.sidestep.is_some() && !coasting {
            yielding::sidestep(
                &mut o.pos,
                &mut o.facing,
                &mut turned,
                mover,
                movement,
                &mut world,
                &mut scratch.touched,
                &mut scratch.requests,
            );
            false
        } else if let Some(ExitDoor::Side(door)) = door.filter(|_| mover.goal == MoveGoal::None) {
            // A unit with momentum walks out by its model, braking to rest where it is out.
            doorway::leave(
                &mut o.pos,
                &mut o.facing,
                &mut turned,
                mover,
                movement,
                terms.pressed,
                &door,
                &mut world,
                &mut scratch.touched,
                &mut scratch.requests,
            );
            false
        } else if let Some(toward) = turn_to.filter(|_| mover.goal == MoveGoal::None && !coasting) {
            // At rest, stopped by its behaviour to aim with its hull (`Mover::turn_to`, `Mover::creep_to`).
            turn_in_place(
                &mut o.pos,
                &mut o.facing,
                &mut turned,
                toward,
                creep_to.unwrap_or(toward),
                mover,
                movement,
                &mut world,
                &mut scratch.touched,
                &mut scratch.requests,
            );
            false
        } else if let Some(toward) = turn_to.filter(|_| mover.goal == MoveGoal::None && !terms.drag_only)
            && let Some(Model::Drag(drag)) = Model::of(movement, mover, terms)
        {
            // Sliding, stopped by its behaviour to aim with its hull: a HoverVehicle's momentum doesn't follow its
            // facing, so it turns as it coasts on.
            turn_while_sliding(
                &mut o.pos,
                &mut o.facing,
                &mut turned,
                toward,
                mover,
                movement,
                &drag,
                &mut world,
                &mut scratch.touched,
            );
            false
        } else {
            step_unit_on(
                &mut o.pos,
                &mut o.facing,
                &mut turned,
                mover,
                movement,
                terms,
                &mut world,
                &mut scratch.touched,
                &mut scratch.requests,
                scratch.chased[me].as_ref(),
                &scratch.engaged,
                tick,
            )
        };
        // A HoverCraft stays on the map (`systems/units.md > Air Collision > Map edge`): its own move is held where its
        // box lies on the map (`Map::clamp_box`), as the push of the soft separation is ([`air`]). The edge stops it as
        // an obstacle does: the blocked part of the move is dropped, and no momentum is left. Its path ends where its
        // box lies on the map (`paths::serve`), so it lands there and arrives. A Glider may fly past the edge
        // (`glider`).
        if domain == Domain::Air && !unit.glides() {
            let on_map = map.clamp_box(o.pos, half);
            if on_map != o.pos {
                o.pos = on_map;
                let mover = o.mover.as_mut().expect("units have movers");
                mover.velocity = on_map - from;
                mover.momentum = Vec2::ZERO;
                if mover.velocity == Vec2::ZERO {
                    mover.locomotion = Locomotion::Stationary;
                }
            }
        }
        // A thrust's burst (`crate::thrust`; `factions/syndicate/units/prism.md > Movement`): on top of the unit's own
        // move, after the clamp above, which writes that move into its velocity, so that the burst stays out of its
        // drift. Against what blocks it and on the map as its own move is; not while it rises out of an air door.
        if !rising && let Some(step) = crate::thrust::burst_step(&mut o.thrust) {
            let to = world.shuffle(o.pos, step, &mut scratch.touched);
            o.pos = if domain == Domain::Air && !unit.glides() {
                map.clamp_box(to, half)
            } else {
                to
            };
        }
        // A turn its tick made outside `World::turn` (DragMovement's, a portal's doorway) is tried where the
        // unit now stands, and cut at contact as every turn of a Silhouette that turns is: it never ends up
        // overlapping, and a cut turn loses the unit its speed (`systems/units.md > UnitCollision > Collision
        // Response (Un-sticking)`). DragMovement's, out of a doorway, is made all the same as far as a push clear frees
        // it, as a vehicle's is (`World::push_clear_turn`): the unit is pushed out of the contact as it turns, by the
        // least push in any direction, back the way it came (back along its tick's move, or along its facing where it
        // didn't move) by at most what its corners sweep, or another way by at most its creep's speed or its move.
        if let Some(lies) = world.body().oriented
            && lies.facing != o.facing
        {
            let turn = world.turn(o.pos, lies.facing, o.facing);
            if turn.cut {
                let mover = o.mover.as_ref().expect("units have movers");
                let creep = match Model::of(movement, mover, terms) {
                    Some(Model::Drag(drag)) if door.is_none() => Some(drag.creep()),
                    _ => None,
                };
                let came = o.pos - from;
                let way = if came == Vec2::ZERO {
                    math::facing_vector(lies.facing)
                } else {
                    came.normalize()
                };
                let pushed = creep.and_then(|creep| {
                    world.push_clear_turn(
                        o.pos,
                        lies.facing,
                        o.facing,
                        way,
                        f32::INFINITY,
                        creep.max(came.length()),
                    )
                });
                match pushed {
                    Some((reached, at)) => (o.facing, o.pos) = (reached, at),
                    None => o.facing = turn.facing,
                }
                turned = turned.min(math::wrap_angle(o.facing - facing).abs());
                let mover = o.mover.as_mut().expect("units have movers");
                mover.momentum = Vec2::ZERO;
            }
        }
        if failed {
            events.push(SimEvent::MoveFailed { unit: o.id });
        }
        // A model that turns by its speed has no TurnRate to spend (`turn_rate` 0: FixedTurnRadiusMovement,
        // GliderMovement): its turn is no part of the budget, and phase 5e's aim, which has none either, isn't left
        // a budget overdrawn by it. A SpeedTurnRadiusMovement unit's budget is its SpinRate, of which its
        // speed takes a part (`tracked_turn_noted`).
        let noted = match movement {
            MovementAttrs::SpeedTurnRadius { .. } => {
                tracked_turn_noted(movement, turned, o.mover.as_ref().map_or(Vec2::ZERO, |m| m.momentum))
            }
            _ => turned,
        };
        if noted > 0.0 && turn_rate(movement) > 0.0 {
            scratch.turns.0.push((o.id, noted));
        }
        // Out of the doorway: from now on the building blocks the unit like everything else, for good. One that walked
        // out without a goal stands there.
        let bound = oriented_of(o, half).map_or(half, |lies| lies.bound_half());
        let mover = o.mover.as_mut().expect("units have movers");
        if door.is_some_and(|door| !door.holds(o.pos, bound)) {
            mover.exit = None;
            mover.exit_heading = None;
            if mover.goal == MoveGoal::None && mover.sidestep.is_none() && mover.momentum == Vec2::ZERO {
                stand(mover);
            }
        }
        // Commit: later units see this one where it is now. A unit that turned lies another way: its box,
        // a turned Silhouette's bounding box, may have changed where it didn't move.
        let mover = o.mover.as_ref().expect("units have movers");
        let before = scratch.bodies[me];
        scratch.bodies[me] = body_of(o, mover, movement, half);
        let after = &scratch.bodies[me];
        if let Some(l) = layer {
            if o.pos != from || after.half != before.half {
                scratch.layers[l].remove(me as u32, from, before.half);
                scratch.layers[l].insert(me as u32, o.pos, after.half, after.kinds());
            } else if after.kinds() != before.kinds() {
                scratch.layers[l].mark(o.pos, after.half, after.kinds());
            }
        }
        // The crushable enemies its move crushed leave the grid at once (`crush::victims`): the units after it
        // no longer meet them, and those that haven't moved yet don't move.
        if crushing && let Some(l) = layer {
            let first = scratch.crushed.len();
            crush::victims(
                &scratch.bodies,
                &scratch.layers[l],
                me,
                from,
                facing,
                &mut scratch.crushed,
            );
            for crush in &scratch.crushed[first..] {
                let victim = &scratch.bodies[crush.victim];
                scratch.layers[l].remove(crush.victim as u32, victim.pos, victim.half);
            }
        }
    }
    // After the movers' own requests, which come first for a unit asked twice.
    for &(owner, centre, half) in &scratch.rising {
        let ground = &scratch.layers[0];
        yielding::make_way(owner, centre, half, ground, &scratch.bodies, &mut scratch.requests);
    }
    yielding::apply(
        objects,
        &scratch.bodies,
        &scratch.layers,
        nav,
        &mut scratch.requests,
        research,
    );
    // The air units keep apart, from where the moves left them.
    air::separate(objects, first_new, map, &mut scratch.air);
    crush::tell(objects, &scratch.bodies, &scratch.crushed, vision, events)
}

/// A unit at rest without a goal that its behaviour asked to turn toward `toward` (`Mover::turn_to`: a turret unit's
/// way to a firing position that turns where it stands, `orders::engage::close_in`,
/// `systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4) turns toward it in place and does nothing
/// else this tick: as its model spins at rest (`Tracked::spin`, the SpinRate of a TrackedVehicle, pushed clear or
/// creeping out of a contact as its spin toward its way does, its creep toward `creep`: `Mover::creep_to`, its mark),
/// or by its TurnRate for another model ([`turn_rate`]), as far as its Silhouette stays free (`World::turn`, invariants
/// I1 and I2). The unit that stopped the turn, if one did, is asked to make way (`yielding::ask`), as one that stops a
/// turn on a path is (`follow::creep_on`). It stands, Turning (`systems/controls/action_channels.md >
/// OrientationChannel`), and what it turned goes to `turned`, for [`Turns`]. `touched` is scratch.
#[expect(
    clippy::too_many_arguments,
    reason = "the unit's state, split into the borrows the step holds"
)]
fn turn_in_place(
    pos: &mut Vec2,
    facing: &mut f32,
    turned: &mut f32,
    toward: Vec2,
    creep: Vec2,
    mover: &mut Mover,
    movement: &MovementAttrs,
    world: &mut World,
    touched: &mut Vec<usize>,
    requests: &mut Vec<yielding::Request>,
) {
    let (start, from) = (*facing, *pos);
    let dir = toward - from;
    if dir != Vec2::ZERO {
        let blocker = match Model::of(movement, mover, drag::Terms::default()) {
            Some(Model::Tracked(tracked)) => {
                let (at, blocker) = tracked.spin(from, facing, dir, creep - from, world, touched);
                *pos = at;
                blocker
            }
            _ => {
                math::turn_toward(facing, math::wrap_angle(math::vector_angle(dir)), turn_rate(movement));
                let turn = world.turn(from, start, *facing);
                *facing = turn.facing;
                turn.blocker.filter(|_| turn.cut)
            }
        };
        let stopped = collide::Moved {
            pos: from,
            forward: false,
            blocker,
            aside: false,
            slid: false,
        };
        yielding::ask(world, from, dir, &stopped, false, mover, requests);
    }
    *turned = math::wrap_angle(*facing - start).abs();
    stand(mover);
    mover.orientation = Orientation::Turning(toward);
}

/// [`turn_in_place`] for a unit with momentum whose DragMovement slides it whichever way it faces (a HoverVehicle,
/// `systems/units.md > HoverVehicle`; `factions/colonists/units/lancer.md > TurretAttributes`): it turns toward `toward`
/// by its TurnRate, as far as its Silhouette stays free (`World::turn`), then brakes off its momentum along the way it
/// was going ([`drag::Drag::coast`]). The HoverCraft, which drifts by its drag alone, doesn't come here: it turns once
/// it holds still. `touched` is scratch.
#[expect(
    clippy::too_many_arguments,
    reason = "the unit's state, split into the borrows the step holds"
)]
fn turn_while_sliding(
    pos: &mut Vec2,
    facing: &mut f32,
    turned: &mut f32,
    toward: Vec2,
    mover: &mut Mover,
    movement: &MovementAttrs,
    drag: &drag::Drag,
    world: &mut World,
    touched: &mut Vec<usize>,
) {
    let start = *facing;
    let dir = toward - *pos;
    if dir != Vec2::ZERO {
        math::turn_toward(facing, math::wrap_angle(math::vector_angle(dir)), turn_rate(movement));
        *facing = world.turn(*pos, start, *facing).facing;
    }
    *turned = math::wrap_angle(*facing - start).abs();
    drag.coast(pos, *facing, mover, world, touched);
    mover.orientation = Orientation::Turning(toward);
}

/// The unit stands this tick.
pub(crate) fn stand(mover: &mut Mover) {
    mover.velocity = Vec2::ZERO;
    // A StrideMovement unit sets off again at its stride's first step.
    mover.end_stride();
    mover.locomotion = Locomotion::Stationary;
    mover.orientation = Orientation::Maintaining;
}

/// The unit stands this tick but keeps its goal and path: it waits for its path, or for its attack to let it go.
/// The stuck clock doesn't run meanwhile.
fn wait(mover: &mut Mover, tick: Tick) {
    stand(mover);
    mover.blocked_ticks = 0;
    if mover.goal != MoveGoal::None {
        mover.last_progress = mover.last_progress.saturating_add(1).min(tick);
    }
}

#[cfg(test)]
mod tests;
