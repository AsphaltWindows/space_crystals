//! Travelling behaviours — `systems/controls/command_behaviors.md > MovingToObject` (with Follow), `>
//! AttackMovingToLocation` and `> Patrolling`.

use glam::Vec2;

use crate::combat::{Weapons, inside_min_range, range_distance, within_range};
use crate::defs::AttackAttrs;
use crate::ids::ObjectId;
use crate::mover::{MoveGoal, MoveStatus, Mover, PathState};
use crate::nav::PathGroup;

use super::aim::Leash;
use super::engage::{Closing, close_in};
use super::reach::{self, Reach, Verdict};
use super::state::{Approach, Behaviour, Judged, Leg, Patrol, Pursuit};
use super::steps::{OrderGate, Run, Steps, path_group};
use super::world::{Candidate, Known, Scan, Unit, View, World};
use super::{Order, Target, kinds};
use crate::ruleset::rules;
use crate::sim::Reject;

/// One tick of a unit's walk to `spot` (`core/vision.md > Explored > Targeting remembered objects`), the last-known
/// position of an object its owner remembers but doesn't see. `walking` says whether the unit's current move is this
/// walk. The walk is a move to the point (`MoveGoal::Point`): the centre of the remembered footprint, which the owner's
/// path knowledge blocks, so the path ends at its edge, as near as the unit gets. It never names the object, so neither
/// the path serving nor the movement reads anything of it, and the walk is the same whether or not the object still
/// stands. It starts once the unit's attack sequence lets it move. Returns whether it is over without the owner having
/// seen the object: arrived as near as it gets, or failed; the order then ends.
pub(super) fn walk_to_remembered(unit: &mut Unit, walking: &mut bool, spot: Vec2, world: &World) -> bool {
    if !*walking {
        if unit.may_move() {
            unit.mover.go_to(MoveGoal::Point(spot), None, world.tick);
            *walking = true;
        }
        return false;
    }
    unit.mover.status != MoveStatus::Moving
}

/// `> MovingToObject`: one tick of a Move to the object `id`, as the unit's owner knows it ([`World::known`]). Returns
/// whether the behaviour is complete.
///
/// **Proximity** (`> Proximity`): a gap of at most `Orders::proximity_su` between the unit's Silhouette and the
/// object's shape, edge to edge.
///
/// **A static object** (`> Completion`: a structure, a map resource): complete within proximity. The move also ends,
/// and the order with it, at the reachable point nearest to an object the unit can't get to (`> MovingToLocation >
/// Unreachable target location`), when the unit is stuck near it behind units that aren't moving
/// (Blocked near the target; `movement::stuck`), and when it fails (`> Failure`). Out of the owner's sight, the unit
/// walks to the object's last-known position ([`walk_to_remembered`]) and on to the object once the owner sees it; once
/// the owner sees its place without it, the order ends (`Sim::follow_targets`).
///
/// **A unit: Follow**. The behaviour never completes on reaching it. Stuck within 3 grid units behind units that aren't
/// moving, it waits there, with no re-route, until the target moves on. It ends when
/// - the target dies (the removal path completes the order) or leaves the map: entering a carrier or a building doesn't
///   exist yet. The hook: such an object will be gone from `World::get`, or carry a flag this function reads where it
///   looks the target up;
/// - the move fails (`> Failure`);
/// - the target goes out of the owner's vision (as in AttackingObject > Target lost from vision): the fog delay of the
///   tiles that just left sight counts as seen (`World::sees`). A unit out of sight as the order begins (queued behind
///   others) ends it at once the same way. The player's own units are always seen.
///
/// **Itself** (`systems/controls/commands.md > Move`): a unit whose Move names itself, one of the units a right-click
/// on it ordered, stops: its order ends at once. Queued, the step ends as soon as it starts, and the next one follows.
pub(super) fn approach(unit: &mut Unit, id: ObjectId, state: &mut Approach, world: &World) -> bool {
    if id == unit.id {
        unit.halt();
        return true;
    }
    let target = match world.known(unit.owner, id) {
        Known::Seen(target) => target,
        Known::Remembered { position } => {
            state.moving = false;
            return walk_to_remembered(unit, &mut state.remembered, position, world);
        }
        // A followed unit out of the owner's sight, or an object it knows nothing of.
        Known::Gone => {
            state.moving = false;
            unit.halt();
            return true;
        }
    };
    // Seen at last: the move goes on to the object itself.
    if std::mem::take(&mut state.remembered) {
        state.moving = false;
    }
    let goal = MoveGoal::Object {
        id,
        reach: rules().tuning.orders.proximity_su,
    };
    let within = unit.shape().gap(&target.shape) <= rules().tuning.orders.proximity_su;
    if !target.is_unit {
        if within {
            unit.halt();
            return true;
        }
        if !state.moving {
            unit.mover.go_to(goal, None, world.tick);
            state.moving = true;
            return false;
        }
        return unit.mover.status != MoveStatus::Moving;
    }
    if within {
        if state.moving {
            unit.mover.stop();
            state.moving = false;
        }
        state.parked = Some(target.pos);
        return false;
    }
    if state.moving {
        match unit.mover.status {
            MoveStatus::Moving => return false,
            MoveStatus::Failed | MoveStatus::TargetLost | MoveStatus::Idle => return true,
            // It reached the target as far as it can: blocked near it, or at the nearest point it can stand on.
            // It waits there until the target moves.
            MoveStatus::Arrived => {
                state.moving = false;
                state.parked = Some(target.pos);
                return false;
            }
        }
    }
    if state.parked != Some(target.pos) {
        unit.mover.go_to(goal, None, world.tick);
        state.moving = true;
        state.parked = None;
    }
    false
}

/// How a leg stands after [`march`].
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) enum LegStatus {
    Running,
    /// The unit arrived (also at the reachable point nearest to the destination, or behind the crowd on it:
    /// `> MovingToLocation > Unreachable target location`, `> Occupied target location`).
    Arrived,
    /// The move gave up (`> MovingToLocation > Failure`).
    Failed,
}

impl Leg {
    /// A leg from `from`, where the unit stands, to `to`.
    pub(super) fn new(from: Vec2, to: Vec2) -> Self {
        Self {
            to,
            reference: vec![from, to],
            planned: false,
            marching: false,
            engaged: None,
            walking: Vec::new(),
            resumed: false,
            rejected: Vec::new(),
            chase: None,
        }
    }

    /// What the path of the leg's own move, `mover`'s, makes of the reference ([`Leg::reference`]). The first path of
    /// the leg is the reference (the path planned when the AttackMove started); the path planned when the unit resumes
    /// after a fight is only the walking path ([`Leg::walking`]), re-planned while the leash line isn't. A path that
    /// takes the place of the walking path while the move goes on is a re-route: the move found its way blocked (stuck
    /// behind units, or an obstacle its owner didn't know of, `paths`), and the detour is the reference from now on. So
    /// is the path a debug teleport makes the unit plan again. One the deviation check asked for (`Mover::strayed`) is
    /// planned again because the unit strayed from its route, not because its way is blocked: only the walking path, as
    /// after a fight. So is a path with a rejoin leg in it (`Mover::rejoin`): the unit's way back to its route, not
    /// another route (`paths::checks::deviation_check`). A new reference undoes the rejections judged by the old one
    /// ([`Leg::set_reference`]).
    fn follow_path(&mut self, mover: &Mover) {
        if mover.path_state != PathState::Ready {
            return;
        }
        let path = &mover.path;
        if !self.planned {
            self.set_reference(path);
            self.planned = true;
        } else if self.resumed {
            self.walking.clone_from(path);
            self.resumed = false;
        } else {
            let walking = if self.walking.is_empty() {
                &self.reference
            } else {
                &self.walking
            };
            if path != walking && (mover.strayed || mover.rejoin.is_some()) {
                self.walking.clone_from(path);
            } else if path != walking {
                self.set_reference(path);
                self.walking.clear();
            }
        }
    }
}

/// `> AttackMovingToLocation`: one tick of a leg. `group` is the order group of a leg ordered as one (for the shared
/// path field and for yielding, `docs/movement.md > 5.5`, `docs/movement.md > 6.6`).
///
/// 1. MovingToLocation towards the leg's destination.
/// 2. While moving, the unit scans for ValidTarget enemies in its acquisition reach ([`World::pick`]) and switches to
///    AttackingObject on the one it acquires ([`close_in`]), locking its turret on it, but only for a chase it can
///    finish (the reach rule, [`acquire`], [`reach::judge`]). Otherwise it walks on.
/// 3. While engaged ([`pursue`], the leash limits chasing only): a target within weapon range is always fought. Out of
///    range, the unit goes after it only within AttackMoveLeashDistance of the PathReference ([`Leg::reference`],
///    [`Leg::follow_path`]). Let go, destroyed or no longer a ValidTarget (out of sight: its AttackingObject
///    completes): the unit disengages and resumes MovingToLocation from where it is, with a new walking path; the
///    PathReference stays. Each target let go is judged anew by the reach rule in step 2.
///    A Glider's leash is measured on its target instead, in steps 2 and 3 ([`acquire`], [`pursue`]).
/// 4. Arrived: the leg is over. `> Failure`: as MovingToLocation.
///
/// Further:
/// - **A chase the unit gives up** ([`Closing::GaveUp`]: its move failed by `> MovingToLocation > Failure`, because the
///   way is blocked by own units, which the path check can't see, or it stands as near as it gets). The enemy is judged
///   again only on the design's change triggers (`orders::reach`), and fought as always once within weapon range. It
///   takes the place of the 32-tick retry an idle unit has, by which units behind their own side in a corridor took the
///   target again and again and never finished their leg.
/// - **A target inside the unit's MinRange** is let go at once: the scan picks a hittable one instead.
pub(super) fn march(
    unit: &mut Unit,
    leg: &mut Leg,
    group: Option<PathGroup>,
    world: &World,
    reach: &mut Reach,
) -> LegStatus {
    if let Some(mut pursuit) = leg.engaged {
        if pursue(unit, leg, &mut pursuit, world, reach) {
            leg.engaged = Some(pursuit);
            return LegStatus::Running;
        }
        unit.engage(None);
        leg.engaged = None;
        leg.chase = None;
    }
    if !leg.marching {
        unit.mover.go_to(MoveGoal::Point(leg.to), group, world.tick);
        leg.marching = true;
        // After a fight the walking path is planned again, the PathReference isn't.
        leg.resumed = leg.planned;
        leg.walking.clear();
    }
    match unit.mover.status {
        MoveStatus::Moving => {}
        MoveStatus::Arrived => return LegStatus::Arrived,
        MoveStatus::Failed | MoveStatus::TargetLost | MoveStatus::Idle => return LegStatus::Failed,
    }
    leg.follow_path(unit.mover);
    let weapons = unit.weapons();
    if !weapons.armed() {
        return LegStatus::Running;
    }
    if let Some((view, chase)) = acquire(unit, weapons, leg, world, reach) {
        unit.engage(Some(view.id));
        unit.lock(Some(view.id));
        let mut pursuit = Pursuit::new(view.id);
        // The leg's own move ends here: the unit stops in range or goes after the target.
        close_in(unit, pursuit.closer(), view, Leash::Route(&leg.reference), world);
        leg.engaged = Some(pursuit);
        leg.chase = chase;
        leg.marching = false;
        // An engagement before the path came keeps the straight line as the reference.
        leg.planned = true;
    }
    LegStatus::Running
}

/// `> AttackMovingToLocation` 2: the enemy the unit takes this tick, if any, and the judgement it goes after it by
/// (`None` for one within its weapon range). The candidates are judged in target-priority order ([`World::pick`]).
/// - One whose rejection stands ([`Leg::rejects`]), or that the PathReference rules out by itself
///   ([`reach::near_route`], or the unit standing beyond the leash), is passed over at no cost.
/// - Any other out of range is judged by a path ([`reach::judge`]), and rejected if the unit can't finish the chase: a
///   rejection its own movement re-checks too, from where it stands ([`Judged::by_reach`]).
/// - Once the unit's paths for the tick are spent ([`Verdict::Later`]), the candidates not yet judged wait for the next
///   tick, and the best within weapon range is taken now.
/// - A Glider (`> AttackMovingToLocation`, GliderMovement exception) takes any enemy it sees whose own position lies
///   within the leash, wherever the glider is, and judges no path: it flies.
fn acquire<'w>(
    unit: &Unit,
    weapons: Weapons,
    leg: &mut Leg,
    world: &'w World,
    reach: &mut Reach,
) -> Option<(&'w View, Option<Judged>)> {
    let version = world.knowledge_version(unit.owner);
    let on_leash = reach::within_leash(unit.pos, &leg.reference);
    let glides = unit.glides();
    loop {
        let admit = |c: &Candidate| {
            if glides {
                return weapons.for_target(c.view.domain).is_some() && reach::within_leash(c.view.pos, &leg.reference);
            }
            c.in_range
                || (on_leash
                    && !leg.rejects(c.view, version, unit.pos)
                    && (weapons.for_target(c.view.domain))
                        .is_some_and(|attrs| reach::near_route(unit, attrs, c.view, &leg.reference)))
        };
        let view = world.get(world.pick(unit, Scan::Sight, false, admit)?)?;
        let attrs = weapons.for_target(view.domain)?;
        if glides || in_range(unit, attrs, view, world) {
            return Some((view, None));
        }
        match reach::judge(unit, attrs, &leg.reference, view, world, reach) {
            Verdict::Reachable => return Some((view, Some(Judged::of(view, version)))),
            Verdict::Unreachable => reject(unit, weapons, leg, Judged::by_reach(view, version, unit.pos), world),
            Verdict::Later => {
                let id = world.pick(unit, Scan::Sight, false, |c| c.in_range)?;
                return Some((world.get(id)?, None));
            }
        }
    }
}

/// Whether the unit's attack reaches `target` from where the unit stands (`combat::within_range`).
fn in_range(unit: &Unit, attrs: &AttackAttrs, target: &View, world: &World) -> bool {
    let distance = range_distance(attrs, &unit.shape(), &target.shape);
    within_range(attrs, distance, world.elevation(unit), target.elevation)
}

/// The unit can't finish a chase of the enemy of `judged`: the rejection is kept ([`Leg::reject`]).
fn reject(unit: &Unit, weapons: Weapons, leg: &mut Leg, judged: Judged, world: &World) {
    leg.reject(judged, |judged| {
        world.get(judged.target).is_some_and(|t| {
            (weapons.for_target(t.domain))
                .is_some_and(|attrs| world.valid_target(unit, attrs, t) && world.within(unit, attrs, Scan::Sight, t))
        })
    });
}

/// `> AttackMovingToLocation` 3: one tick of the leg's fight with the target of
/// `pursuit`. Returns whether the unit keeps it ([`march`]).
/// - Within weapon range it is always fought.
/// - Out of range, the unit goes after it while it stands within the leash itself and the chase is one it can
///   finish: by the judgement it took the target by ([`Leg::chase`]) while that stands, else by a new one (the
///   target moved on, the owner's knowledge of the obstacles changed, or the unit had only fought it within range).
///   A chase it can't finish is a rejection, as in step 2, and so is one that took the unit beyond the leash: both
///   by the reach rule, so its own movement re-checks them. One it gives up ([`march`]) is a
///   rejection on the design's triggers alone (Failure-rule and fog rejections keep the reach rule's
///   triggers).
/// - A target that is no longer a ValidTarget (out of the owner's sight) is let go. If the unit was going after it,
///   that chase was one it couldn't finish without losing sight of the target, whatever its judgement had made of the
///   path (the judgement measures sight as the scan does, edge to edge, which is a little farther than the unit's eyes
///   see tiles): the judgement becomes a rejection, where the target stood when it was judged (never where it is now,
///   out of sight), on the design's triggers alone. Seen again, it is judged like any other enemy once it has moved.
/// - A Glider (`> AttackMovingToLocation`, GliderMovement exception) keeps a target it sees while the target stands
///   within the leash, however far its strafing run's loops take it from the PathReference, and lets it go once the
///   target is beyond it; it resumes its route as its movement turns it (`movement::glider`).
fn pursue(unit: &mut Unit, leg: &mut Leg, pursuit: &mut Pursuit, world: &World, reach: &mut Reach) -> bool {
    let id = pursuit.target;
    // Its Riot Shield is up (it can't attack now), or the target is destroyed.
    let weapons = unit.weapons();
    let Some((target, attrs)) = world.get(id).and_then(|t| Some((t, weapons.for_target(t.domain)?))) else {
        return false;
    };
    if !world.valid_target(unit, attrs, target) {
        if let Some(judged) = leg.chase.filter(|judged| judged.target == id) {
            reject(unit, weapons, leg, judged, world);
        }
        return false;
    }
    let distance = range_distance(attrs, &unit.shape(), &target.shape);
    if inside_min_range(attrs, distance) {
        return false;
    }
    if unit.glides() {
        // Kept while the target stays within the leash, wherever the strafing run's loops take the glider (its run
        // never gives up).
        return reach::within_leash(target.pos, &leg.reference)
            && !matches!(
                close_in(unit, pursuit.closer(), target, Leash::Route(&leg.reference), world),
                Closing::GaveUp
            );
    }
    let version = world.knowledge_version(unit.owner);
    if !within_range(attrs, distance, world.elevation(unit), target.elevation) {
        if !leg.chase.is_some_and(|judged| judged.stands(target, version, unit.pos)) {
            match reach::judge(unit, attrs, &leg.reference, target, world, reach) {
                Verdict::Reachable => leg.chase = Some(Judged::of(target, version)),
                Verdict::Unreachable => {
                    reject(unit, weapons, leg, Judged::by_reach(target, version, unit.pos), world);
                    return false;
                }
                // No path to judge by this tick: the chase goes on as it was.
                Verdict::Later => {}
            }
        } else if !reach::within_leash(unit.pos, &leg.reference) {
            // The chase took it beyond the leash after all (pushed aside, or after a target that crept on).
            reject(unit, weapons, leg, Judged::by_reach(target, version, unit.pos), world);
            return false;
        }
    }
    match close_in(unit, pursuit.closer(), target, Leash::Route(&leg.reference), world) {
        Closing::InRange | Closing::Approaching => true,
        // The Failure rule, or as near as the unit gets: the design's triggers alone.
        Closing::GaveUp => {
            reject(unit, weapons, leg, Judged::of(target, version), world);
            false
        }
    }
}

/// `> Patrolling`: one tick. Returns whether the Patrol is over.
///
/// The unit attack-moves ([`march`]) to and fro between the PatrolOrigin and the PatrolDestination, and never completes
/// on its own, except by `> Failed legs`: a leg that fails counts as arrived and the unit turns around; after
/// `Orders::patrol_failed_legs` failed legs in a row it ends the Patrol, and an unreachable or crowded endpoint also
/// ends a leg as arrived, and fighting on the way isn't a failure. Each leg takes its targets by AttackMove's reach
/// rule, and starts with no rejections of the leg before.
pub(super) fn patrol(unit: &mut Unit, state: &mut Patrol, group: PathGroup, world: &World, reach: &mut Reach) -> bool {
    // A leg that ends starts the next one in the same tick.
    for _ in 0..2 {
        // The way back is each unit's own: the group's path field is anchored on the destination's click.
        let group = state.outbound.then_some(group);
        match march(unit, &mut state.leg, group, world, reach) {
            LegStatus::Running => return false,
            LegStatus::Arrived => state.failed_legs = 0,
            LegStatus::Failed => {
                state.failed_legs = state.failed_legs.saturating_add(1);
                if state.failed_legs >= rules().tuning.orders.patrol_failed_legs {
                    return true;
                }
            }
        }
        state.outbound = !state.outbound;
        let to = if state.outbound {
            state.destination
        } else {
            state.origin
        };
        state.leg = Leg::new(unit.pos, to);
    }
    false
}

/// `systems/controls/command_behaviors.md > MovingToLocation`, to a point; to an object, [`approach`].
impl Steps for kinds::Move {
    /// An object the player sees or remembers (`Sim::check_target_known`); a point is on the map already.
    fn check(&self, gate: &OrderGate, units: Vec<ObjectId>, target: Target) -> Result<Vec<ObjectId>, Reject> {
        if let Target::Object(id) = target {
            gate.sim.check_target_known(gate.player, id)?;
        }
        Ok(units)
    }

    /// To a point, the unit goes to its own destination (the magic box), the group's path field anchored on the
    /// clicked point; to an object, it sets off in its first tick, from a standstill.
    fn start(&self, order: &Order, target: Target, unit: &mut Unit, world: &World) -> Behaviour {
        match target {
            Target::Point(click) => {
                let goal = MoveGoal::Point(order.slot.unwrap_or(click));
                unit.mover.go_to(goal, Some(path_group(order, click)), world.tick);
                Behaviour::Plain
            }
            Target::Object(_) => {
                unit.mover.stop();
                Behaviour::Approach(Approach::default())
            }
        }
    }

    /// To a point: complete when stopped at the target, or after failing to make progress
    /// (`systems/controls/command_behaviors.md > Failure`). A Glider's completes as it first reaches the point, within
    /// the idle circle's radius, and circles it from then on (`movement::glider`).
    fn run(&self, _order: &mut Order, target: Target, state: &mut Behaviour, cx: &mut Run) -> bool {
        match (target, state) {
            (Target::Point(_), _) => cx.unit.mover.status != MoveStatus::Moving,
            (Target::Object(id), Behaviour::Approach(state)) => approach(cx.unit, id, state, cx.world),
            (Target::Object(_), _) => true,
        }
    }
}

/// `systems/controls/command_behaviors.md > ReversingToLocation`: a Move to the point whose leg is driven backwards
/// (`Mover::reverses`).
impl Steps for kinds::Reverse {
    fn check(&self, gate: &OrderGate, units: Vec<ObjectId>, _at: Vec2) -> Result<Vec<ObjectId>, Reject> {
        gate.sim.check_reverse(units, gate.queue)
    }

    fn start(&self, order: &Order, click: Vec2, unit: &mut Unit, world: &World) -> Behaviour {
        let goal = MoveGoal::Point(order.slot.unwrap_or(click));
        unit.mover.go_to(goal, Some(path_group(order, click)), world.tick);
        unit.mover.reverse();
        Behaviour::Plain
    }

    fn run(&self, _order: &mut Order, _at: Vec2, _state: &mut Behaviour, cx: &mut Run) -> bool {
        cx.unit.mover.status != MoveStatus::Moving
    }
}

/// `systems/controls/command_behaviors.md > AttackMovingToLocation`: to this unit's own destination.
impl Steps for kinds::AttackMove {
    fn start(&self, order: &Order, click: Vec2, unit: &mut Unit, _world: &World) -> Behaviour {
        unit.mover.stop();
        Behaviour::AttackMove(Leg::new(unit.pos, order.slot.unwrap_or(click)))
    }

    fn run(&self, order: &mut Order, click: Vec2, state: &mut Behaviour, cx: &mut Run) -> bool {
        let Behaviour::AttackMove(leg) = state else {
            return true;
        };
        march(cx.unit, leg, Some(path_group(order, click)), cx.world, cx.reach) != LegStatus::Running
    }
}

/// `systems/controls/command_behaviors.md > Patrolling` 1: for a queued Patrol, the origin is where the order before it
/// ended.
impl Steps for kinds::Patrol {
    fn start(&self, order: &Order, click: Vec2, unit: &mut Unit, _world: &World) -> Behaviour {
        unit.mover.stop();
        let destination = order.slot.unwrap_or(click);
        Behaviour::Patrol(Patrol {
            origin: unit.pos,
            destination,
            outbound: true,
            failed_legs: 0,
            leg: Leg::new(unit.pos, destination),
        })
    }

    fn run(&self, order: &mut Order, click: Vec2, state: &mut Behaviour, cx: &mut Run) -> bool {
        let Behaviour::Patrol(state) = state else {
            return true;
        };
        patrol(cx.unit, state, path_group(order, click), cx.world, cx.reach)
    }
}
