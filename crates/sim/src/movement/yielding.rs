//! Friendly yielding — `systems/units.md > UnitCollision > Ground Collision > Friendly yielding`, `docs/movement.md >
//! 6.6`.
//!
//! A moving unit blocked by an **idle** unit of its own owner asks it to make way ([`ask`]), and the idle unit takes
//! **one short sidestep** ([`sidestep`]): a real move through the same collision predicates as every other
//! ([`World::is_free`]), so collision stays hard. Enemies never yield, and moving units never yield or swap.
//!
//! - **Who yields** ([`can_yield`], [`yields_to`]).
//! - **Requests** are collected while the units move, in id order, and applied when all have moved ([`apply`]): the
//!   first request a unit gets wins, so the lowest id that asked. The sidestep starts in the next tick, in the
//!   unit's own turn.
//! - **(G) Walking through a group**: a mover aims between the units of an idle group in its way (`World::lane`),
//!   and those it is about to walk into are asked a moment before, both sides at once, to step straight across
//!   its way ([`ask_ahead`]). The group parts instead of being shoved along.
//! - **A pop-up turret that wants to rise** asks its owner's idle units over its footprint the same way.
//! - **Dense idle groups**: a sidestep that another idle unit of the owner blocks passes the request on, the same way,
//!   at most `Movement::yield_chain_depth` units deep. A unit that can't get out of the way stands, and the mover
//!   treats it as an ordinary blocker (`docs/movement.md > 6.5`).

use std::collections::BTreeMap;

use glam::Vec2;

use super::collide::{Moved, World, on_free_tiles};
use super::scratch::{layer_of, obstacle_layer, unit_of};
use super::space::{Body, Layer, blocks, overlaps};
use super::stride;
use crate::augmentation::Research;
use crate::combat::AttackPhase;
use crate::defs::MovementAttrs;
use crate::ids::{ObjectId, PlayerId};
use crate::mover::{Locomotion, MoveGoal, Mover, Orientation, Side, Sidestep};
use crate::nav::{self, Nav, NavGrid};
use crate::object::Object;
use crate::paths;
use crate::ruleset::rules;

/// A sidestep: its direction, a unit vector, and its distance, space units.
type Step = (Vec2, f32);

/// A sidestep asked of a unit this tick.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(crate) struct Request {
    /// The unit asked, an index into the step's bodies.
    yielder: usize,
    /// The sidesteps it may take, in order: its own side's as asked, its own side's straight across the way, then the
    /// same two on the other side ([`spot`] takes the first whose spot is clear, the first slid along what it runs
    /// into after its own side's two). A request with fewer repeats them.
    steps: [Step; 4],
    /// The box of the mover that asked, standing at its goal: its centre and half extents. A spot over it as deep as
    /// the unit stands in it, or deeper, isn't out of the way ([`spot`]).
    goal: Option<(Vec2, Vec2)>,
    depth: u8,
    for_group: Option<u32>,
}

/// `systems/combat.md > AttackPhase`: whether `o` is in an attack sequence that keeps it busy: Aiming, Firing or in
/// Cooldown, a disjointed attack's at a location as well (`AttackPhase::AimingAt`, `AttackPhase::FiringAt`: the
/// Gunner's TailDisjointed shot at a unit is one). While Reloading it is free to do other things.
fn in_attack_sequence(o: &Object) -> bool {
    let phase = o.attack.as_ref().and_then(|attack| attack.phase);
    matches!(
        phase,
        Some(
            AttackPhase::Aiming { .. }
                | AttackPhase::AimingAt { .. }
                | AttackPhase::Firing { .. }
                | AttackPhase::FiringAt { .. }
                | AttackPhase::Cooldown
        )
    )
}

/// `systems/units.md > Friendly yielding > Who yields`: whether `o` is a unit that steps
/// aside for a blocked unit of its owner.
/// - It has an owner: nobody's units never yield.
/// - It has **no active command**: no current order and none queued. Hold Position is a command, so units on Hold
///   never yield (deliberate walls stay possible), and neither does a unit that is moving.
/// - It isn't busy with a stationary task: not in an attack sequence ([`in_attack_sequence`]). Mining and
///   constructing will be orders.
/// - **Unit modes don't matter**, but it must be able to move in its current mode (`Mover::can_move`, the hook for a
///   deployed Artillery Rig) by `movement`, its movement numbers (`Object::movement`).
/// - It isn't already taking a sidestep: one short sidestep per request.
/// - It isn't still in the exit doorway of the structure that made it (`Mover::exit`): it is walking out, not idle,
///   and out of a portal's energy doorway that walk is its only move until it is out (`doorway::emerge`).
/// - Its base yields: not a WheeledVehicle, and not a TrackedVehicle. Who asks doesn't matter. Its type's own flag over
///   its base's (`UnitDef::yields`): nor the Subterranean Transport above ground, a DrillUnit that stands as a
///   TrackedVehicle.
/// - It doesn't hold still for its drone: it is as firm as Hold Position.
/// - It isn't on a landing spot (`Object::landing`): an aircraft down on open ground stands in the ground layer as an
///   obstacle that never moves (`landing::blocks_ground`; `systems/mechanics/aircraft_landing.md > Landed aircraft
///   (every archetype)`).
/// - It isn't in stasis (`crate::stasis`) nor disabled (`crate::disable`): nothing moves it.
pub(super) fn can_yield(o: &Object, mover: &Mover, movement: &MovementAttrs) -> bool {
    o.def().unit.as_ref().is_some_and(|unit| unit.yields())
        && o.owner.is_some()
        && o.orders.as_ref().is_some_and(|orders| orders.is_idle())
        && mover.goal == MoveGoal::None
        && mover.sidestep.is_none()
        && mover.exit.is_none()
        && !in_attack_sequence(o)
        && mover.can_move(movement.max_speed())
        && !crate::tether::holds(o)
        && o.landing.is_none()
        && !crate::stasis::holds(o)
        && !crate::disabled::holds(o)
}

/// Whether `other` yields to a moving unit of `owner` that moves under the order group `group`.
/// - `systems/units.md > Friendly yielding`: only to its own owner's units (no teams yet, so no allies; TBD in the
///   design).
/// - `systems/units.md > No yielding within the same group order`: a unit that arrived under a
///   group order doesn't yield to members of the same order that are still arriving; a later order clears this
///   (`Body::arrived_with`).
pub(super) fn yields_to(other: &Body, owner: Option<PlayerId>, group: Option<u32>) -> bool {
    other.yields && owner.is_some() && other.owner == owner && !(group.is_some() && other.arrived_with == group)
}

/// The longest sidestep of a unit with half extents `half`: `Movement::yield_sidestep_widths` of its silhouette.
fn longest(half: Vec2) -> f32 {
    let tuning = &rules().tuning.movement;
    (half.max_element() * 2.0 * tuning.yield_sidestep_widths).max(tuning.yield_min_sidestep_su)
}

/// [`Request::goal`]: the box, half extents `half`, of a mover standing at its goal, if that is a point.
fn goal_of(mover: &Mover, half: Vec2) -> Option<(Vec2, Vec2)> {
    match mover.goal {
        MoveGoal::Point(goal) => Some((goal, half)),
        MoveGoal::None | MoveGoal::Object { .. } => None,
    }
}

/// `systems/units.md > Friendly yielding`: the unit of `world` wanted to move `d` from `pos`, and
/// `moved` is what became of it. If a unit that yields to it was in its way, that unit is asked for a sidestep:
/// - **Direction**: half across the mover's way and half along it, so the unit gets out of the lane and away from the
///   mover at once. A sidestep straight across the way left a line of movers facing a group as wide as itself with
///   nowhere to send it: each unit stepped into its neighbour's lane. Across the way it goes to the side of the mover's
///   line it already stands on; in the middle of the way (`Movement::yield_centred_su`), to the side the mover isn't
///   going round on (the side it stepped to this tick, else its `Mover::avoid_side`), so the two never chase each
///   other.
/// - **(G) Straight across** instead, with no step along the way, when the mover only clips the unit (its line
///   passes beside the unit's box) or walks between the units of a group (`in_lanes`: `World::lane` gave it a
///   lane). Half the step along the way is what shoved an idle group ahead of a group walking through it, a few
///   widths at a time; a mover that aims between two units needs each a little to its side, and nothing more.
/// - **Distance**: as far as takes its box out of the mover's lane, at most `Movement::yield_sidestep_widths` of its
///   own width. A mover still blocked when the sidestep is over asks again.
/// - **Where that spot isn't clear** (a wall, a structure, a unit that wouldn't yield): its own side's step straight
///   across, its own side's step slid along what blocks it, then the same two on the other side of the mover's line;
///   never onto the mover's goal ([`spot`]).
pub(super) fn ask(
    world: &World,
    pos: Vec2,
    d: Vec2,
    moved: &Moved,
    in_lanes: bool,
    mover: &Mover,
    requests: &mut Vec<Request>,
) {
    let tuning = &rules().tuning.movement;
    let Some(index) = moved.blocker else {
        return;
    };
    let (me, other) = (world.body(), &world.bodies[index]);
    if !yields_to(other, me.owner, mover.group) {
        return;
    }
    let Some(ahead) = d.try_normalize() else {
        return;
    };
    // The mover's Right: clockwise on screen.
    let right = Vec2::new(-ahead.y, ahead.x);
    let offset = (other.pos - pos).dot(right);
    let side = if offset.abs() > tuning.yield_centred_su {
        offset.signum()
    } else {
        let stepped = (moved.pos - pos).dot(right);
        let going_right = stepped > 0.0 || (stepped == 0.0 && mover.avoid_side == Side::Right);
        if going_right { -1.0 } else { 1.0 }
    };
    // The lane of the mover's box, widened by the other's: half its width across the way.
    let reach = me.half + other.half;
    let lane = right.x.abs() * reach.x + right.y.abs() * reach.y;
    let own = right.x.abs() * other.half.x + right.y.abs() * other.half.y;
    let clipped = in_lanes || offset.abs() >= own;
    let (min, max) = (tuning.yield_min_sidestep_su, longest(other.half));
    // Its two steps to `side` of the mover's line: as asked, then straight across.
    let to = |side: f32| {
        let across = lane - side * offset;
        let straight = (right * side, across.clamp(min, max));
        if clipped {
            return [straight; 2];
        }
        // At 45° to the way, the step is √2 times what it gains across it.
        let diagonal = (
            (right * side + ahead) * core::f32::consts::FRAC_1_SQRT_2,
            (across * core::f32::consts::SQRT_2).clamp(min, max),
        );
        [diagonal, straight]
    };
    let ([first, second], [third, fourth]) = (to(side), to(-side));
    requests.push(Request {
        yielder: index,
        steps: [first, second, third, fourth],
        goal: goal_of(mover, me.half),
        depth: 0,
        for_group: mover.group,
    });
}

/// (G) `systems/units.md > Friendly yielding`, for a mover walking between the units of an idle group (`World::lane`,
/// whose lanes `world` still holds; `shift` is the line the mover is taking, to the Right of its way `d`): the idle
/// units of its owner that it is about to be blocked by, within two steps, are asked now, both sides of its gap at
/// once, instead of one after the other as each stops it. Each steps **straight across** its way, away from the mover's
/// line, as far as its box reaches into the mover's lane, or where that spot isn't clear, out of the lane on the other
/// side ([`spot`]). So the group parts, and nobody is shoved along. A unit exactly on the line is left to [`ask`],
/// which knows the side the mover goes round on.
pub(super) fn ask_ahead(world: &World, d: Vec2, shift: f32, mover: &Mover, requests: &mut Vec<Request>) {
    let tuning = &rules().tuning.movement;
    let step = d.length();
    let Some(ahead) = d.try_normalize() else {
        return;
    };
    let right = Vec2::new(-ahead.y, ahead.x);
    for lane in world.lanes.iter() {
        let (centre, reach) = lane.centre_and_reach();
        let offset = centre - shift;
        if !lane.standing || lane.free > 2.0 * step || offset == 0.0 || offset.abs() >= reach {
            continue;
        }
        let other = &world.bodies[lane.index as usize];
        let (min, max) = (tuning.yield_min_sidestep_su, longest(other.half));
        let dir = right * offset.signum();
        let (own, across) = (
            (dir, (reach - offset.abs()).clamp(min, max)),
            (-dir, (reach + offset.abs()).clamp(min, max)),
        );
        requests.push(Request {
            yielder: lane.index as usize,
            steps: [own, own, across, across],
            goal: goal_of(mover, world.body().half),
            depth: 0,
            for_group: mover.group,
        });
    }
}

/// `factions/syndicate/structures/laser_turret.md > Pop-up rules`. A lowered pop-up turret of `owner` that wants to
/// rise, its footprint the box `half` around `centre`, asks each unit of `ground` (the ground layer) over it that
/// yields to its owner's units ([`can_yield`]: the idle ones) for a sidestep, as a blocked mover asks the idle unit in
/// its way: the same one short sidestep through the same predicates, passed on through a dense idle group the same way.
/// Nobody else is asked: an enemy never yields, and a unit with a command isn't idle.
/// - **Direction**: off the footprint along the axis on which the unit is out soonest, away from the footprint's
///   centre, as an idle unit moves off one it overlaps (`super::separate`; x on a tie, and east or south where the
///   centres coincide).
/// - **Distance**: to where its box touches the footprint's edge, which is clear: touching is free.
/// - **Where that spot isn't clear**: off the footprint's other edge, the opposite way ([`spot`]).
///
/// The turret asks again every tick it is still kept down, so a unit that a sidestep didn't take clear takes another.
pub(super) fn make_way(
    owner: Option<PlayerId>,
    centre: Vec2,
    half: Vec2,
    ground: &Layer,
    bodies: &[Body],
    requests: &mut Vec<Request>,
) {
    // A unit listed in several of the footprint's cells is asked more than once: the first request wins ([`apply`]).
    ground.near(centre - half, centre + half, |index| {
        let other = &bodies[index as usize];
        if !yields_to(other, owner, None) {
            return;
        }
        if let Some((dir, dist, back)) = off_box(centre, half, other.pos, other.half) {
            requests.push(Request {
                yielder: index as usize,
                steps: [(dir, dist), (dir, dist), (-dir, back), (-dir, back)],
                goal: None,
                depth: 0,
                for_group: None,
            });
        }
    });
}

/// The sidestep that takes a box `other_half` around `other` off the box `half` around `centre` ([`make_way`]), and
/// its distance off the other edge the opposite way; `None` if it isn't over it.
fn off_box(centre: Vec2, half: Vec2, other: Vec2, other_half: Vec2) -> Option<(Vec2, f32, f32)> {
    let (offset, reach) = (other - centre, other_half + half);
    let overlap = reach - offset.abs();
    // Strictly over it, as the turret's own test (`paths::box_overlaps_rect`): touching is clear.
    if overlap.x <= 0.0 || overlap.y <= 0.0 {
        return None;
    }
    let axis = usize::from(overlap.y < overlap.x);
    let mut dir = Vec2::ZERO;
    dir[axis] = if offset[axis] < 0.0 { -1.0 } else { 1.0 };
    let dist = overlap[axis].max(rules().tuning.movement.yield_min_sidestep_su);
    Some((dir, dist, reach[axis] + offset[axis].abs()))
}

/// `factions/syndicate/tunnel_menus.md` (ejected units come out single file; following units nudge idle ones
/// aside) and `factions/syndicate/structures/README.md` (the exit queue): the unit due out of a Tunnel's exit path,
/// owned by `owner`, its box the box `half` around `centre` (its spot), finds `o` over that spot. If `o` yields to it
/// ([`can_yield`], its owner's: an idle unit), `o` takes a sidestep off the spot, as off a rising pop-up turret's
/// footprint ([`make_way`]), whether or not it was asked: otherwise an idle friend that came to rest on the spot
/// would hold the queue, and no unit held behind it could ever come out to nudge it.
pub(crate) fn clear_spot(
    o: &mut Object,
    owner: Option<PlayerId>,
    centre: Vec2,
    half: Vec2,
    research: Research,
) -> bool {
    if owner.is_none() || o.owner != owner {
        return false;
    }
    let other_half = crate::shape::Shape::silhouette(o.kind, o.pos, o.facing).bound_half();
    let Some((dir, dist, _)) = off_box(centre, half, o.pos, other_half) else {
        return false;
    };
    let mut augmented = None;
    let Some(movement) = o.movement_ref(research, &mut augmented).copied() else {
        return false;
    };
    let free = o.mover.as_ref().is_some_and(|mover| can_yield(o, mover, &movement));
    let Some(mover) = o.mover.as_mut().filter(|_| free) else {
        return false;
    };
    let speed = movement.max_speed() * mover.speed_factor;
    mover.sidestep = Some(Sidestep::new(o.pos, dir, dist, speed, 0, None));
    true
}

/// One tick of a yielding unit's sidestep (`systems/units.md > Friendly yielding`): up to its speed along the
/// sidestep's direction, the whole step if it is free, else each axis as far as tiles and units allow. Its facing
/// stays, but for a StrideMovement unit's (below). An idle unit of its owner in its way is asked on
/// (`Movement::yield_chain_depth`): the way it still goes, as far as it still goes and a hundredth of a space unit
/// further, so that, if it can, the unit asked ends clear of its box at its spot, where [`spot`] counts it, rounding
/// aside. The sidestep ends when its distance is done or its time is up; the unit stays where it got to, with no way
/// back.
///
/// A StrideMovement unit walks its sidestep (`systems/units.md > StrideMovement > Rules`, Unordered moves are walked
/// too): to its spot ([`Sidestep::to`], fixed where it started, so a step its turning takes off the direction doesn't
/// move it), turning towards it at its TurnRate and taking its stride's steps (`stride::walk_to`), standing while it
/// turns in place, so it ends facing the way it moved; its stride is back at its start when the sidestep ends. What it
/// has left, for a request it passes on and for its end, is its distance to the spot, and the way it still goes is
/// straight to it from where it got to. `facing` is its facing, and `turned` gets the angle it turned.
#[expect(
    clippy::too_many_arguments,
    reason = "the unit's state, split into the borrows the step holds"
)]
pub(super) fn sidestep(
    pos: &mut Vec2,
    facing: &mut f32,
    turned: &mut f32,
    mover: &mut Mover,
    movement: &MovementAttrs,
    world: &mut World,
    touched: &mut Vec<usize>,
    requests: &mut Vec<Request>,
) {
    let tuning = &rules().tuning.movement;
    let Some(mut step) = mover.sidestep else {
        return;
    };
    let walks = matches!(movement, MovementAttrs::Stride { .. });
    let d = if walks {
        // Turning in place, it stands this tick.
        stride::walk_to(movement, mover, *pos, facing, turned, step.to).unwrap_or(Vec2::ZERO)
    } else {
        step.dir * (movement.max_speed() * mover.speed_factor).min(step.left)
    };
    touched.clear();
    let owner = world.body().owner;
    let asks_on = |other: &Body| step.depth < tuning.yield_chain_depth && yields_to(other, owner, step.for_group);
    let at = world.slip(*pos, d, touched, asks_on);
    let went = at - *pos;
    // A walker's step cut to nothing stops its stride (`systems/units.md > UnitCollision > Collision Response`).
    if walks && went == Vec2::ZERO && d != Vec2::ZERO {
        mover.end_stride();
    }
    *pos = at;
    step.left = if walks {
        at.distance(step.to)
    } else {
        step.left - went.dot(step.dir)
    };
    step.ticks_left = step.ticks_left.saturating_sub(1);
    if went != d && step.depth < tuning.yield_chain_depth {
        let way = if walks {
            (step.to - at).normalize_or(step.dir)
        } else {
            step.dir
        };
        for &index in touched.iter() {
            let other = &world.bodies[index];
            if yields_to(other, owner, step.for_group) {
                let on = (
                    way,
                    (step.left + 0.01).clamp(tuning.yield_min_sidestep_su, longest(other.half)),
                );
                requests.push(Request {
                    yielder: index,
                    steps: [on; 4],
                    goal: None,
                    depth: step.depth + 1,
                    for_group: step.for_group,
                });
            }
        }
    }
    // Less than a hundredth of a space unit left is the rounding of the steps, not a distance to go.
    if step.left < 0.01 || step.ticks_left == 0 {
        // Like an arrival: the unit stands from this tick on.
        mover.sidestep = None;
        super::stand(mover);
    } else {
        mover.sidestep = Some(step);
        mover.velocity = went;
        mover.locomotion = if went == Vec2::ZERO {
            Locomotion::Stationary
        } else {
            Locomotion::Moving
        };
    }
    mover.orientation = if *turned > 0.0 {
        Orientation::Turning(step.to)
    } else {
        Orientation::Maintaining
    };
    mover.blocked_ticks = 0;
}

/// Applies the tick's requests once every unit has moved, in the order they were made: movers ask in id order, so
/// of several requests to one unit the lowest id's wins. The unit must still be free to yield. It sidesteps
/// at its top speed as its Augmentations make it, at its owner's levels in `research`, to the spot [`spot`] picks
/// on its nav class's grid of `nav`, among the units of its layer of `layers`. With none, it stands, and a later
/// request may still move it.
pub(super) fn apply(
    objects: &mut BTreeMap<ObjectId, Object>,
    bodies: &[Body],
    layers: &[Layer],
    nav: &Nav,
    requests: &mut Vec<Request>,
    research: Research,
) {
    if requests.is_empty() {
        return;
    }
    // Per layer, the units taking their own sidestep, those that start one here included: their body's index and
    // where the sidestep ends ([`spot`]).
    let mut leaving = vec![Vec::new(); layers.len()];
    for (index, body) in bodies.iter().enumerate() {
        let Some(o) = objects.get(&body.id) else {
            continue;
        };
        let to = o.mover.as_ref().and_then(|mover| mover.sidestep).map(|step| step.to);
        let layer = o.def().unit.as_ref().and_then(|unit| obstacle_layer(o, unit));
        if let (Some(to), Some(l)) = (to, layer) {
            leaving[l].push((index, to));
        }
    }
    for request in requests.drain(..) {
        let Some(o) = objects.get_mut(&bodies[request.yielder].id) else {
            continue;
        };
        let mut augmented = None;
        let Some((unit, movement, half)) = unit_of(o, research, &mut augmented) else {
            continue;
        };
        if !o.mover.as_ref().is_some_and(|mover| can_yield(o, mover, movement)) {
            continue;
        }
        let grid = paths::unit_grid(nav, unit, half * 2.0);
        let l = layer_of(unit.domain());
        let layer = l.map(|l| (&layers[l], &leaving[l][..]));
        let Some((dir, dist)) = spot(grid, layer, bodies, &request) else {
            continue;
        };
        let mover = o.mover.as_mut().expect("units have movers");
        let speed = movement.max_speed() * mover.speed_factor;
        let step = Sidestep::new(o.pos, dir, dist, speed, request.depth, request.for_group);
        mover.sidestep = Some(step);
        if let Some(l) = l {
            leaving[l].push((request.yielder, step.to));
        }
    }
}

/// `systems/units.md > UnitCollision > Ground Collision > Friendly yielding` (one short sidestep out of the way;
/// Which side): the sidestep the yielder of `request` takes, the first of these whose spot is clear:
/// 1. its own side's two steps of `request`: as asked, then straight across the way;
/// 2. its own side's first step slid along what it runs into ([`slid`]): the tiles, and the units that wouldn't yield
///    to it, whose boxes it slides along as along a tile's face;
/// 3. the other side's two;
/// 4. as far along the first as it can go, the tiles on the way clear (`nav::los`) and its spot too, found in
///    `Movement::step_halvings` halvings; where that is nowhere, as far along the first slid along the tiles alone: a
///    unit against a wall its first step runs into goes along the wall, as its walk would, up to the first unit in
///    its way. `None` under a hundredth of a space unit.
///
/// A spot is clear where the unit fits, as `World::fits` has it: on free tiles of its `grid` (structures, impassable
/// terrain), and clear of the units of its `layer` but those that would yield to it ([`yields_to`]), which it asks on
/// when it gets there ([`sidestep`]); a unit of the layer's list taking its own sidestep (its body's index and where
/// that ends) counts there, at its sidestep's end, as it is leaving where it stands. And out of the way: not over the
/// mover's box standing at its goal ([`Request::goal`]), where the mover would find it in its way again, as deep as
/// the unit is where it stands or deeper (the overlap's depth on its shallower axis), so a unit on the goal steps off
/// it.
fn spot(
    grid: Option<&NavGrid>,
    layer: Option<(&Layer, &[(usize, Vec2)])>,
    bodies: &[Body],
    request: &Request,
) -> Option<Step> {
    let me = &bodies[request.yielder];
    let tiles = |pos: Vec2| pos.is_finite() && grid.is_none_or(|grid| on_free_tiles(grid, me, pos));
    // How deep a box at `pos` is in the mover's goal box, on its shallower axis; 0 or less when apart. A spot as deep
    // as where the unit stands, or deeper, is in the mover's way again: a unit on the goal steps off it, and one off it
    // never steps onto it.
    let depth = |pos: Vec2| {
        request
            .goal
            .map_or(0.0, |(goal, half)| (me.half + half - (pos - goal).abs()).min_element())
    };
    let aside = |pos: Vec2| {
        let deep = depth(pos);
        deep <= 0.0 || deep < depth(me.pos)
    };
    let fits = |pos: Vec2| {
        let mut free = tiles(pos);
        if let Some((layer, leaving)) = layer.filter(|_| free) {
            layer.near(pos - me.half, pos + me.half, |index| {
                let other = &bodies[index as usize];
                let sidesteps = leaving.iter().any(|&(i, _)| i == index as usize);
                let yields = yields_to(other, me.owner, request.for_group);
                free &= sidesteps || yields || !(overlaps(me, pos, other) && blocks(me, other));
            });
            // Its box at its sidestep's end; whether it blocks the unit at all, from where they both stand.
            free &= leaving
                .iter()
                .all(|&(i, to)| !(overlaps(me, pos, &Body { pos: to, ..bodies[i] }) && blocks(me, &bodies[i])));
        }
        free
    };
    let [first, across, other, other_across] = request.steps;
    let candidates = [
        Some(first),
        Some(across),
        slid(me.pos, first, fits),
        Some(other),
        Some(other_across),
    ];
    // A step repeated is tested once.
    let clear = candidates.iter().enumerate().find_map(|(i, &step)| {
        let (dir, dist) = step.filter(|_| !candidates[..i].contains(&step))?;
        let to = me.pos + dir * dist;
        (aside(to) && fits(to)).then_some((dir, dist))
    });
    if clear.is_some() {
        return clear;
    }
    // As far along a step as the unit goes.
    let partial = |(dir, dist): Step| {
        let reaches = |t: f32| {
            let to = me.pos + dir * t;
            grid.is_none_or(|grid| nav::los(grid, me.half, me.pos, to)) && fits(to)
        };
        let (mut lo, mut hi) = (0.0, dist);
        for _ in 0..rules().tuning.movement.step_halvings {
            let mid = (lo + hi) * 0.5;
            if reaches(mid) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        (lo >= 0.01 && aside(me.pos + dir * lo)).then_some((dir, lo))
    };
    partial(first).or_else(|| slid(me.pos, first, tiles).and_then(partial))
}

/// `systems/units.md > UnitCollision > Collision Response` (a blocked move keeps the part along what blocks it):
/// `step` from `pos` slid along what it runs into, a tile's face or a unit's box alike. Its two axis parts are taken
/// one after the other, the larger first, as a move that meets a tile slides (`World::shuffle`); each is kept if the
/// unit is `free` where it takes it, else dropped. `None` if it keeps both (nothing blocks it) or neither.
fn slid(pos: Vec2, (dir, dist): Step, free: impl Fn(Vec2) -> bool) -> Option<Step> {
    let d = dir * dist;
    let first = usize::from(d.x.abs() < d.y.abs());
    let mut kept = Vec2::ZERO;
    for axis in [first, 1 - first] {
        let mut part = kept;
        part[axis] = d[axis];
        if free(pos + part) {
            kept = part;
        }
    }
    let length = kept.length();
    (kept != d && length > 0.0).then(|| (kept / length, length))
}

#[cfg(test)]
mod tests;
