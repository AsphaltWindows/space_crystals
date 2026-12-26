//! The `Mover` capability: goal in, motion out — `docs/movement.md > 3`.
//!
//! Behaviours (`orders::update`, phase 5a) write a unit's [`Mover::goal`] and read its [`Mover::status`]; nothing
//! else moves a unit. Path serving (`paths::serve`, 5c) fills [`Mover::path`], and the movement step
//! (`movement::step`, 5d) follows it and commits the unit's position, facing, velocity and channels.
//!
//! Paths are **state, not cache** (`docs/movement.md > 3`): every field is serialized and hashed, so a save loaded
//! mid-move continues bit-identically.
//!
//! The replanning fields (`repaths_left`, `last_repath`, `avoid_tiles`, `best_remaining`, `last_progress`,
//! `best_turn`) follow `docs/movement.md > 5.6` and `> 6.5`; `blocked_ticks`, `avoid_side` and `avoid_until` follow
//! `> 6.3`; `sidestep` is friendly yielding, `> 6.6`.
//!
//! - `schedule`: when a unit counts as stuck, when it looks for another route and when it gives up
//!   (`docs/movement.md > 5.6`).
//! - `sidestep`: the one short sidestep of a yielding unit (`docs/movement.md > 6.6`).
//! - `aside`: the contact step a moving unit is taking (`docs/movement.md > 6.3`).
//! - `hash`: the state hash of the mover and its parts.

mod aside;
mod flight;
mod hash;
mod schedule;
mod sidestep;
/// `Object::mover` as a capability (`crate::sim::capabilities`): every unit moves (`systems/units.md > Unit`), from
/// standing.
pub(crate) struct MoverCapability;

impl cap::Capability for MoverCapability {
    fn tags(&self) -> &'static [u8] {
        &[]
    }

    fn hash(&self, o: &cap::Object, h: &mut cap::StateHasher) {
        cap::StateHash::hash(&o.mover, h);
    }

    fn fresh(&self, o: &mut cap::Object, _at: &cap::Fresh) {
        o.mover = o.def().unit.is_some().then(Mover::default);
    }

    /// A unit that stays a unit keeps its move, and plans its path again if it walks on another grid; one whose Riot
    /// Shield goes loses its slowdown with it.
    fn on_change_kind(&self, o: &mut cap::Object, fresh: &mut cap::Object, change: &cap::KindChange) {
        o.mover = cap::rebuilt(o.mover.take(), fresh.mover.take(), true);
        if let Some(mover) = &mut o.mover {
            if grid_key(change.from.def()) != grid_key(change.to.def()) {
                mover.repath(change.tick);
            }
            if !crate::toggle::kept_through_change(change.from, change.to) {
                mover.speed_factor = Mover::default().speed_factor;
            }
        }
    }

    fn forget(&self, o: &mut cap::Object, gone: &cap::Gone) {
        if let Some(mover) = &mut o.mover {
            // The walk of a unit waiting to set off forgets as the unit does (`crate::jitter`).
            if let Some(wait) = &mut mover.jitter.wait {
                forget(&mut wait.walk, gone);
            }
            forget(mover, gone);
        }
    }
}

/// The capability's `forget` for one mover: a unit's own, or the walk it carries on with while it waits to set off.
fn forget(mover: &mut Mover, gone: &cap::Gone) {
    // There is no walk to where the target was last seen (it went on there without an order: `behaviours_soak`'s
    // seed 17); a walk to a remembered target outlives the target, as its order does. A back-off from a
    // target inside the unit's MinRange, the one walk to a point left, ends at the unit's next turn in 5a, as any
    // move left over from an order (`orders::engage::idle`, or the start of its next order).
    if let MoveGoal::Object { id, .. } = mover.goal
        && gone.is(id)
    {
        mover.finish(MoveStatus::TargetLost);
    }
    // The building whose doorway a unit stood in: nothing is left to overlap, nor to leave along. `core/entities.md >
    // Structure Type > Exit Doorway` says the unit walks out toward its rally point, or straight out of the exit side
    // with none, but not what happens when the building
    // goes meanwhile. The Director's reading: one walking out without a goal stands where it is, as one
    // that has walked out does (`movement`), and one walking out toward its rally point goes on there.
    if mover.exit.is_some_and(|id| gone.is(id)) {
        mover.exit = None;
        mover.exit_heading = None;
        if mover.goal == MoveGoal::None && mover.sidestep.is_none() && mover.momentum == glam::Vec2::ZERO {
            crate::movement::stand(mover);
        }
    }
}

/// The grid a unit of this type plans and collides on (`docs/movement.md > 5.2`): its type's class
/// (`UnitDef::nav_class`: its base's, but for a type of a Domain of its own) and its size class.
fn grid_key(def: &crate::defs::ObjectDef) -> Option<(Option<crate::nav::NavClass>, u8)> {
    let class = def.unit.as_ref()?.nav_class();
    Some((class, crate::nav::size_class(def.silhouette()?)))
}

#[cfg(test)]
mod tests;

use crate::sim::capabilities as cap;
use glam::Vec2;
use serde::{Deserialize, Serialize};

use crate::ids::ObjectId;
use crate::jitter::Jitter;
use crate::nav::PathGroup;
use crate::progress::Progress;
use crate::ruleset::rules;
use crate::units::{Tick, TilePos};

/// A tunable of `tuning::movement`, re-exported here for the client, whose tests read it by this path.
pub use aside::StepAside;
pub use flight::{Approach, Pass, Strafe, Takeoff, Touchdown};
pub use sidestep::Sidestep;

/// `docs/movement.md > 3`: at most this many `avoid_tiles` (a technical cap).
pub const MAX_AVOID_TILES: usize = 16;

/// What a unit is asked to reach (`docs/movement.md > 3`).
#[derive(Copy, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum MoveGoal {
    /// No goal: the unit stands still, unless it sidesteps for a blocked unit of its owner ([`Sidestep`]).
    #[default]
    None,
    /// A point, space units.
    Point(Vec2),
    /// An object, until the gap between the unit's shape and the object's is at most `reach` space units, edge to
    /// edge (`systems/controls/command_behaviors.md > MovingToObject > Proximity`; `shape`). The path is kept aimed at
    /// the object as it moves (`paths::chase_check`). The behaviours' chases and follows (`orders::engage`,
    /// `orders::travel`).
    Object { id: ObjectId, reach: f32 },
}

/// How the current goal is going (`docs/movement.md > 3`). Behaviours read it in phase 5a.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum MoveStatus {
    /// No goal was given since the last outcome was read, or the unit was stopped.
    #[default]
    Idle,
    /// On the way, or waiting for its path.
    Moving,
    /// Reached the goal, or the reachable point nearest to it, or stopped within
    /// `Movement::occupied_arrival_gu` of it behind units that won't move.
    Arrived,
    /// Gave up: no path, or stuck with no repath left (`systems/controls/command_behaviors.md > MovingToLocation >
    /// Failure`). Two units head-on in a passage too narrow to pass both end here (moving units never yield or swap).
    Failed,
    /// The goal object no longer exists.
    TargetLost,
}

/// `systems/controls/action_channels.md > LocomotionChannel`.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Locomotion {
    /// Moving along the path.
    Moving,
    /// Moving backwards along the path (bases with CanReverse only; none in M1).
    Reversing,
    /// Slowing down to a stop. With infinite deceleration (every M1 unit) it never lasts beyond the tick. A
    /// DragMovement unit without a goal is Stopping while it brakes off its [`Mover::momentum`].
    Stopping,
    /// Not moving.
    #[default]
    Stationary,
}

/// `systems/controls/action_channels.md > OrientationChannel`. Not [`crate::Orientation`], the map symmetry type.
#[derive(Copy, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Orientation {
    /// Rotating towards a point, at most the base's turn rate per tick.
    Turning(Vec2),
    /// Holding the current facing.
    #[default]
    Maintaining,
}

/// Where the unit's path stands (`docs/movement.md > 3`, `> 5.5`).
#[derive(Copy, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum PathState {
    /// No path, none wanted.
    #[default]
    None,
    /// A path is wanted since tick `since`; phase 5c serves requests in `(since, id)` order. `group` is the order
    /// group it was ordered with, for a shared field (`docs/movement.md > 5.5`).
    Wanted { since: Tick, group: Option<PathGroup> },
    /// `path` holds the path.
    Ready,
}

/// Which way a unit sidesteps an oncoming one (`docs/movement.md > 6.3`, rule 4).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Side {
    /// Everyone starts with Right, so head-on units pass like traffic.
    #[default]
    Right,
    Left,
}

impl Side {
    pub fn other(self) -> Side {
        match self {
            Side::Right => Side::Left,
            Side::Left => Side::Right,
        }
    }
}

/// A rejoin under way (`paths::checks::deviation_check`; `systems/controls/command_behaviors.md > MovingToLocation >
/// Algorithm`, step 4): the unit, pushed off its route, heads back to it at `point`, a waypoint of its path, by the
/// waypoints of the way back it planned (`paths::checks::WayBack`), the first leg from where it stood.
/// That is its way back, not a new route: until the unit reaches the point or plans a new path, its route is still the
/// one it planned, `left` and then the path on from the point ([`Mover::planned_route`]). Kept past the point while
/// the unit is still off its route: it passed over the point, and chooses no other on that leg.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rejoin {
    /// The rejoin point, a point of the planned route.
    pub point: Vec2,
    /// The part of the planned route the unit left, kept aside: from the start of the leg it left through the
    /// waypoints it passes over; the point lies on the leg from the last of them.
    pub left: Vec<Vec2>,
    /// Where the unit left its route: the point of its planned route nearest it when first found off it, kept by a
    /// rejoin chosen again. Its way back is measured from there (`paths::checks::deviation_check`).
    pub left_at: Vec2,
}

/// A unit's movement state (`docs/movement.md > 3`). Only units have one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mover {
    pub goal: MoveGoal,
    pub status: MoveStatus,
    /// The design's channels (`systems/controls/action_channels.md > BaseActionChannels`); combat and crushing read
    /// them.
    pub locomotion: Locomotion,
    pub orientation: Orientation,
    /// This tick's displacement, space units per tick; zero when the unit stood still or arrived. Its own move's:
    /// not the soft separation of air units that follows it (`movement::air`).
    pub velocity: Vec2,
    /// MaxSpeed is multiplied by this. The unit's modes set it when they change: 0.5 from the moment its Riot Shield
    /// starts going up until it is all the way down again (`riot_shield`, `factions/gdo/units/peacekeeper.md`).
    pub speed_factor: f32,
    /// The order group of the current goal, or of the last one: the units of one command share it
    /// (`orders::OrderGroup`). A unit that arrived doesn't yield to the members of its group that are still
    /// arriving (`docs/movement.md > 6.6`).
    pub group: Option<u32>,
    /// The waypoints of the current path, from its start to its goal; empty without a path.
    pub path: Vec<Vec2>,
    /// Index into `path` of the waypoint the unit is heading for.
    pub next: u16,
    /// Where the leg the unit is on began, the leg that runs on to `path[next]`: the path's first point when the path
    /// was handed over ([`Mover::follow`]), and where the unit stood each time `next` changed since. The deviation
    /// check measures the unit's distance from that leg (`paths::checks::deviation_check`;
    /// `systems/controls/command_behaviors.md > MovingToLocation > Algorithm`, step 4).
    pub leg_start: Vec2,
    /// The rejoin under way, while the unit heads back to its planned route ([`Rejoin`]). Left out of files and of
    /// the hash while `None` (`mover/hash.rs`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rejoin: Option<Rejoin>,
    pub path_state: PathState,
    /// The version of its owner's path knowledge when the path was planned (`PlayerKnowledge::version`; the sim's
    /// `nav_version` for a unit without an owner): a different one means the obstacles its owner knows of changed,
    /// and the unit checks its path again (`systems/controls/behaviors.md > PathKnowledge`).
    pub nav_version: u32,
    /// The point the path was planned to.
    pub planned_target: Vec2,
    /// Repaths left for this leg (`docs/movement.md > 5.6`).
    pub repaths_left: u8,
    /// The tick of this leg's latest counted repath; before the first, the tick the leg began
    /// (`docs/movement.md > 5.6`).
    pub last_repath: Tick,
    /// Tiles a repath treats as blocked, at most [`MAX_AVOID_TILES`] (`docs/movement.md > 6.5`).
    pub avoid_tiles: Vec<TilePos>,
    /// Shortest remaining path length seen on this leg, space units (`docs/movement.md > 6.5`).
    pub best_remaining: f32,
    /// The tick `best_remaining` last improved, or `best_turn`.
    pub last_progress: Tick,
    /// Where the unit stood when `best_remaining` last improved on this leg: a new path on the leg measures its first
    /// best from here as well, so that walking back to where it had got to is no progress (`movement::stuck`). Left
    /// out of files and of the hash while unset (`mover/hash.rs`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub best_at: Option<Vec2>,
    /// The path asked for is one the deviation check asked for ([`Mover::deviation_repath`]): the path handed over
    /// keeps the stuck clock as it is (`best_remaining`, `last_progress`), so that a unit jammed in a crowd, which
    /// strays and plans again and again, doesn't count its jostles on each new path as progress ([`Mover::follow`]).
    /// Left out of files and of the hash while unset (`mover/hash.rs`).
    #[serde(default, skip_serializing_if = "is_false")]
    pub keeps_clock: bool,
    /// The path the unit follows is one the deviation check asked for ([`Mover::deviation_repath`]): planned again for
    /// straying from its route, not for a way blocked, so an AttackMove keeps its PathReference (`orders::travel`).
    /// Set as the path is handed over ([`Mover::follow`]), cleared with the path. Left out of files and of the hash
    /// while unset (`mover/hash.rs`).
    #[serde(default, skip_serializing_if = "is_false")]
    pub strayed: bool,
    /// The least angle, radians, seen between the unit's heading and the heading its plan gives on a planned turn in
    /// place that ends heading for a waypoint (its index into `path`, kept with it): a tracked unit's spin at rest on
    /// its path, or a creeping turn ([`Mover::creep_end`]). Its heading coming round toward it is progress,
    /// best-so-far (`movement::stuck`, `docs/movement.md > 6.5`). `None` until the first such tick, and with every new
    /// path. Left out of files and of the hash while `None` (`mover/hash.rs`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub best_turn: Option<(u16, f32)>,
    /// Ticks in a row the unit found no way forward (`docs/movement.md > 6.3`, rule 5): it stayed, only closed
    /// up to its blocker, or only stepped sideways (the 90° sidestep).
    pub blocked_ticks: u16,
    /// The side the unit sidesteps to (`docs/movement.md > 6.3`, rule 4).
    pub avoid_side: Side,
    /// `avoid_side` doesn't switch before this tick.
    pub avoid_until: Tick,
    /// Friendly yielding: the sidestep the unit is taking for a blocked unit of its owner.
    /// Only a unit without a goal and without an order has one; an order ends it.
    pub sidestep: Option<Sidestep>,
    /// The producing structure whose exit doorway the unit is still in: it was released there and its box still
    /// overlaps the footprint (`core/entities.md > Structure Type > Exit Doorway`;
    /// `production::ExitDoor`: a side doorway or a portal's energy doorway). While it is set, that footprint's tiles
    /// don't block the unit, which may only come out; phase 5d clears it once the unit is clear of the footprint, for
    /// good. Optional in files.
    #[serde(default)]
    pub exit: Option<ObjectId>,
    /// The velocity a unit with momentum carries into its next tick, space units per tick
    /// (`systems/units.md > DragMovement`, `movement::drag`): its latest displacement, with whatever an obstacle
    /// blocked of it dropped. Always zero for the models that stop within the tick. Unlike
    /// `velocity` it outlives the goal: [`Mover::stop`] and [`Mover::finish`] leave it, and the movement step
    /// brakes the unit to a stop from it (`Locomotion::Stopping`). Left out of files while zero, and of the hash while
    /// zero (`mover/hash.rs`).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub momentum: Vec2,
    /// Its move in its last tick met a tile or a unit, and it restarts from rest pressed against it, at the un-sticking
    /// creep's speed (`systems/units.md > UnitCollision > Collision Response (Un-sticking)`; `movement::creep_speed`).
    /// Set by the move that met it and taken by the unit's next moving tick, so it lasts one tick. Left out of files
    /// and of the hash while unset (`mover/hash.rs`).
    #[serde(default, skip_serializing_if = "is_false")]
    pub pressed: bool,
    /// Where a StrideMovement unit is in its stride cycle, as a share of the cycle, from 0 up to 1
    /// (`systems/units.md > StrideMovement`, `movement::stride`): each tick of walking moves it on, and it is back at
    /// the cycle's start whenever the unit stands. Always zero for the other models. Left out of files and of the
    /// hash while zero (`mover/hash.rs`).
    #[serde(default, skip_serializing_if = "is_zero_share")]
    pub stride: f32,
    /// Where the stride under way stops, trimmed to end on it (`movement::stride`): the goal it is aimed at, the
    /// corner it chose to stop on, or the end of the contact step it takes. Set when a stride begins, kept to its end
    /// or a stop. Left out of files and of the hash while `None` (`mover/hash.rs`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stride_stop: Option<Vec2>,
    /// The share of a cycle a stride that ended within a tick had left over of that tick, carried into the next
    /// stride's first tick (`movement::stride`); lost when the unit stands. Left out of files and of the hash while
    /// zero (`mover/hash.rs`).
    #[serde(default, skip_serializing_if = "is_zero_share")]
    pub stride_carry: f32,
    /// The heading of a unit in a portal's energy doorway (`production::EnergyDoorway`):
    /// the unit vector it moves out along, straight from the portal's centre, chosen when it was released. Set with
    /// `exit` by that release alone and cleared with it; `None` in a side doorway (the Barracks'). Left out of files
    /// and of the hash while `None` (`mover/hash.rs`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit_heading: Option<Vec2>,
    /// The end of a detour round a row of standing units (`movement::round`, [`Mover::go_round`]): the
    /// index into `path` just after its last waypoint, 0 without one. The waypoints before it lead round units,
    /// which are in no grid, so the staggered check doesn't skip them for a later waypoint the tiles let it see
    /// (`paths::checks`). Cleared when the unit is past them, and with every new path. Left out of files and of
    /// the hash while 0 (`mover/hash.rs`), so that states without such a detour are as they were.
    #[serde(default, skip_serializing_if = "is_zero_index")]
    pub detour_end: u16,
    /// The end of the turn a wheeled or tracked unit makes (`movement::turns`): the index into `path` just after the
    /// waypoints along the arc it drives, at a corner in place of the corner's, or onto a leg handed it before the
    /// leg's waypoint ([`Mover::turn_onto`]); 0 without one. It begins no other turn before it, the staggered check
    /// doesn't steer across the arc's waypoints (`paths::checks`), and they count as the one corner they replaced or
    /// as none ([`Mover::planned_left`]). Cleared when the unit is past them, and with every new path, detour and
    /// rejoin. Left out of files and of the hash while 0 (`mover/hash.rs`).
    #[serde(default, skip_serializing_if = "is_zero_index")]
    pub turn_end: u16,
    /// Whether the turn that ends at [`Mover::turn_end`] is the one onto a leg handed the unit, its waypoints standing
    /// in for none of the path's (`movement::turns::first`). Cleared with `turn_end`; left out of files and of the hash
    /// while false.
    #[serde(default, skip_serializing_if = "is_false")]
    pub turn_onto: bool,
    /// The end of the creeping turn a wheeled or tracked unit makes where its leg starts pressed against terrain or a
    /// structure (`movement::creep`): the index into `path` just after the waypoints along what it is pressed against,
    /// the first of its turn's ([`Mover::turn_end`]); 0 without one. On them it steers for the waypoint its turn ends
    /// heading for, and its progress is measured at the creep's pace (`movement::stuck`). Cleared with `turn_end`;
    /// left out of files and of the hash while 0 (`mover/hash.rs`).
    #[serde(default, skip_serializing_if = "is_zero_index")]
    pub creep_end: u16,
    /// The speed a tracked unit gathers on the waypoints of a turn it begins from a stop backing up, on a leg of the
    /// Reverse order (`movement::turns`, `Tracked::arc`): the corner choice's speed its arc was planned at, at which it
    /// passes the arc's waypoints within two steps, and steers past none of them, the last too (`movement::follow`,
    /// `paths::checks`). 0 for every other turn, on which it keeps the speed it has (`Tracked::keeps`). Cleared with
    /// `turn_end`; left out of files and of the hash while 0 (`mover/hash.rs`).
    #[serde(default, skip_serializing_if = "is_zero_speed")]
    pub turn_speed: f32,
    /// The speed plan of a tracked unit's path (`movement::tracked::plan`; `systems/units.md >
    /// SpeedTurnRadiusMovement`, Tracked pathfinding approach): for each waypoint of `path`, the most it may go as it
    /// passes it, the lowest of its own corner's speed and what braking by Deceleration from there brings down to each
    /// corner after it; its top speed where nothing slows it. Built from the waypoint it heads for on, with the path
    /// and in step with each turn spliced into it; emptied with every other new path, detour, rejoin or repath, and
    /// built again in its next step. A waypoint of a manoeuvre the tight-spot check planned has [`Mover::STOP`]
    /// (`movement::tracked::tight`). Empty for every other model. Left out of files and of the hash while empty
    /// (`mover/hash.rs`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub plan: Vec<f32>,
    /// `factions/syndicate/units/agent.md > Gathering > Gathering rules` (waiting at the hatch): this leg is exempt
    /// from MovingToLocation's rule that blocked near the goal counts as arrived: the unit doesn't count as `Arrived`
    /// (`movement::stuck`, rule 1) and keeps pressing toward the hatch, looking for other routes as any stuck unit
    /// does. A property of one leg: the behaviour sets it after [`Mover::go_to`] ([`Mover::press_on`]; only
    /// `orders::gather`'s leg back to a hatch does), and the next leg begins without it. Left out of files and of the
    /// hash while unset (`mover/hash.rs`).
    #[serde(default, skip_serializing_if = "is_false")]
    pub presses_on: bool,
    /// The contact step (`systems/units.md > UnitCollision > Ground Collision`): the step
    /// sideways, by its own width, that the unit began at a blocker and is still taking (`docs/movement.md > 6.3`,
    /// rule 4; `movement::collide::contact`). Until it is made the unit takes no other step. A new
    /// path ends it ([`Mover::follow`], a detour of [`Mover::go_round`]), and so does a new leg or a stop. Left out of
    /// files and of the hash while `None` (`mover/hash.rs`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step_aside: Option<StepAside>,
    /// The point a Glider circles while it has no goal (`movement::glider`; `systems/units.md > GliderMovement`): its
    /// goal's point once it arrived (`systems/controls/command_behaviors.md > MovingToLocation`, GliderMovement
    /// exception: a Move completes there, and with nothing queued the Glider keeps circling there, as when idle), else
    /// the point of the map nearest to where it was when its goal ended or it was stopped
    /// (`factions/cults/units/sparrow.md > Flight rules`: on Stop it circles where it is), which the movement step
    /// notes in its next turn; out of a runway whose building has no rally point, the point past the runway's C end
    /// (`production::Runway::circle_point`). A new leg and a stop clear it. Always `None` for the other models. Left
    /// out of files and of the hash while `None` (`mover/hash.rs`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orbit: Option<Vec2>,
    /// A Glider's strafing run at its goal ([`Strafe`], [`Mover::strafe`]). A new leg and a stop end it. Left
    /// out of files and of the hash while `None` (`mover/hash.rs`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strafe: Option<Strafe>,
    /// A Glider's takeoff run along the runway it appeared on ([`Takeoff`]; `Sim::step_holding`): it flies
    /// straight along it until its centre is past the runway's end, whatever its goal (`movement::glider`), and the
    /// movement step clears it there. Neither a new leg nor a stop ends it. Left out of files and of the hash while
    /// `None` (`mover/hash.rs`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub takeoff: Option<Takeoff>,
    /// A Glider's landing along a runway and its stand on it ([`Touchdown`], `landing::Spot::Runway`): from its
    /// landing's
    /// first frame to its take-off, which turns it into its take-off run (`landing::lift_off`). Neither a new leg nor a
    /// stop ends it. Left out of files and of the hash while `None` (`mover/hash.rs`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub touchdown: Option<Touchdown>,
    /// `systems/controls/command_behaviors.md > ReversingToLocation`: this leg is driven backwards, on the Reverse
    /// order (`orders::OrderKind::Reverse`; `movement::wheeled`). A property of one leg, as `presses_on` is: the
    /// behaviour sets it after [`Mover::go_to`] ([`Mover::reverse`]); a new leg and a stop end it. Only a unit that
    /// takes the order has it (`defs::UnitDef::can_reverse`). Left out of files and of the hash while unset
    /// (`mover/hash.rs`).
    #[serde(default, skip_serializing_if = "is_false")]
    pub reverses: bool,
    /// An aircraft's rise out of a Tier 3 Tunnel's air exit door (`crate::network`): the ticks done of its
    /// `UnitDef::air_door_ticks` frames. It holds still meanwhile, keeping its goal ([`Mover::rises`],
    /// `movement::step`), an air unit on the map that may be hit and may fire, and the movement step clears it in its
    /// last tick, in which the unit moves. Neither a new leg nor a stop ends it, as neither ends a takeoff run
    /// ([`Takeoff`]). Left out of files and of the hash while `None` (`mover/hash.rs`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rise: Option<Progress>,
    /// An aircraft's unfold after its rise out of the air exit door, for a type that unfolds (`UnitDef::unfold_ticks`;
    /// `factions/syndicate/units/prism.md > Launch`): the ticks of it done. Set with the rise, it counts once the rise
    /// is over ([`Mover::rises`]); the unit holds still meanwhile, an air unit that may be hit, and its orders are held
    /// ([`Mover::launching`]). Left out of files and of the hash while `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unfold: Option<Progress>,
    /// A Glider's landing approach ([`Approach`], [`Mover::approach_to`]): it flies at its goal's point to stop
    /// over it (`movement::approach`), then holds still there, in the air, its leg over, until its landing begins
    /// (`Sim::step_landings`). A new leg and a stop end it. Always `None` for the other models. Left out of files and
    /// of the hash while `None` (`mover/hash.rs`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approach: Option<Approach>,
    /// The path is a way to a firing position that its behaviour handed it ([`Mover::follow_way`];
    /// `orders::approach`), planned for the turns the unit makes: it passes each waypoint in turn
    /// (`movement::follow`), and the staggered checks don't cut across it while it gets on (`paths::checks`). Any
    /// other path, a new leg and a stop end it. Left out of files and of the hash while unset (`mover/hash.rs`).
    #[serde(default, skip_serializing_if = "is_false")]
    pub way: bool,
    /// This leg is driven through its end, not braked for it (`movement::follow`): its behaviour sends the unit to a
    /// firing position that it arrives at with its target in Range and arc, and stops it once the target is in Range
    /// and arc there (`orders::engage::drive`; `systems/controls/command_behaviors.md > AttackingObject > Algorithm`),
    /// as every unit stops, so the unit drives on at speed until then. Past its end, the move ends, and the unit
    /// coasts to rest. A property of one leg, as `presses_on` is: the behaviour sets it after [`Mover::go_to`]; a new
    /// leg and a stop end it. Left out of files and of the hash while unset (`mover/hash.rs`).
    #[serde(default, skip_serializing_if = "is_false")]
    pub through: bool,
    /// The start jitter's mark and wait of a StrideMovement unit (`crate::jitter`). Clear unless the game's option
    /// is on; left out of files and of the hash while clear (`mover/hash.rs`).
    #[serde(default, skip_serializing_if = "Jitter::is_clear")]
    pub jitter: Jitter,
    /// A point its behaviour asks the unit to turn toward in place in this tick, standing: the OrientationChannel's
    /// Turning (`systems/controls/action_channels.md > OrientationChannel`). A unit whose turret's arc is less than a
    /// full turn so turns to the heading of its way to a firing position, where that way turns where it stands
    /// (`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4), or toward an Attack Ground's
    /// location; set by `orders::engage::close_in` and `orders::attack_ground` in phase 5a. Phase 5d takes it from
    /// every unit in the same tick, and turns a unit at
    /// rest with no goal (`movement::turn_in_place`), so it is never set between ticks: neither saved nor hashed
    /// (`mover/hash.rs`).
    #[serde(skip)]
    pub turn_to: Option<Vec2>,
    /// Where a unit that turns in place in this tick (`turn_to`) creeps if the tiles cut its spin short
    /// (`movement::turn_in_place`): toward its mark, the centre of the target or location its hull turns to aim at,
    /// whatever heading its way to a firing position turns it to, as `orders::aim::stuck` reckons that creep; `None`:
    /// toward `turn_to`. Set and taken with `turn_to`, so neither saved nor hashed.
    #[serde(skip)]
    pub creep_to: Option<Vec2>,
    /// A point on open ground its order asks the unit to land at in this tick, a Field landing
    /// ([`Mover::land_at`]; `systems/mechanics/aircraft_landing.md > Field landing`), set in phase 5a. The landing step
    /// right after 5a takes it from every unit in the same tick (`Sim::step_landings`), so it is never set between
    /// ticks: neither saved nor hashed (`mover/hash.rs`).
    #[serde(skip)]
    pub field: Option<Vec2>,
    /// Its behaviour has it brake in this tick, its goal and path kept: it steers along its path as in any other tick,
    /// at no more than the speed a tick's braking leaves it (`movement::drag::Terms::brakes`), but a
    /// FixedTurnRadiusMovement unit brakes straight along its facing (`Locomotion::Stopping`: its model's coast), and
    /// at rest it stands: a chaser's Pursuit braking (`orders::engage::close_in`;
    /// `systems/controls/command_behaviors.md > AttackingObject`, step 4). Set in phase 5a and taken by phase 5d in the
    /// same tick, so it is never set between ticks: neither saved nor hashed (`mover/hash.rs`).
    #[serde(skip)]
    pub brake: bool,
}

fn is_zero(v: &Vec2) -> bool {
    *v == Vec2::ZERO
}

fn is_zero_share(share: &f32) -> bool {
    *share == 0.0
}

fn is_zero_speed(speed: &f32) -> bool {
    *speed == 0.0
}

fn is_zero_index(index: &u16) -> bool {
    *index == 0
}

fn is_false(flag: &bool) -> bool {
    !*flag
}

impl Default for Mover {
    /// An idle unit.
    fn default() -> Self {
        let tuning = &rules().tuning.movement;
        Self {
            goal: MoveGoal::None,
            status: MoveStatus::Idle,
            locomotion: Locomotion::Stationary,
            orientation: Orientation::Maintaining,
            velocity: Vec2::ZERO,
            speed_factor: 1.0,
            group: None,
            path: Vec::new(),
            next: 0,
            leg_start: Vec2::ZERO,
            rejoin: None,
            path_state: PathState::None,
            nav_version: 0,
            planned_target: Vec2::ZERO,
            repaths_left: tuning.max_repaths,
            last_repath: 0,
            avoid_tiles: Vec::new(),
            // Finite, like every float in the state (`docs/movement.md > 7`).
            best_remaining: f32::MAX,
            best_at: None,
            last_progress: 0,
            keeps_clock: false,
            strayed: false,
            best_turn: None,
            blocked_ticks: 0,
            avoid_side: Side::Right,
            avoid_until: 0,
            sidestep: None,
            exit: None,
            momentum: Vec2::ZERO,
            pressed: false,
            stride: 0.0,
            stride_stop: None,
            stride_carry: 0.0,
            exit_heading: None,
            detour_end: 0,
            turn_end: 0,
            turn_onto: false,
            creep_end: 0,
            turn_speed: 0.0,
            plan: Vec::new(),
            presses_on: false,
            step_aside: None,
            orbit: None,
            strafe: None,
            takeoff: None,
            touchdown: None,
            reverses: false,
            rise: None,
            unfold: None,
            approach: None,
            way: false,
            through: false,
            turn_to: None,
            creep_to: None,
            brake: false,
            field: None,
            jitter: Jitter::default(),
        }
    }
}

impl Mover {
    /// The cap in [`Mover::plan`] of a waypoint of a manoeuvre a tracked unit's tight-spot check planned
    /// (`movement::tracked::tight`): it comes to rest there, as for a cap of 0, and turns in place onto the next; it
    /// begins no arc there, and the staggered check steers across none of them (`paths::checks`).
    pub const STOP: f32 = -1.0;

    /// Whether the waypoint `path[index]` is a stop of a manoeuvre ([`Mover::STOP`]).
    pub fn stops_at(&self, index: usize) -> bool {
        self.plan.get(index).is_some_and(|&cap| cap == Self::STOP)
    }

    /// A behaviour sends the unit to `goal` (a new leg, `docs/movement.md > 5.6`): it wants a path from tick `tick`
    /// on and stands still until it has one. `group` is the order group, for a shared path field.
    pub fn go_to(&mut self, goal: MoveGoal, group: Option<PathGroup>, tick: Tick) {
        let tuning = &rules().tuning.movement;
        self.goal = goal;
        self.status = MoveStatus::Moving;
        self.group = group.map(|g| g.id);
        self.clear_path();
        self.path_state = PathState::Wanted { since: tick, group };
        self.repaths_left = tuning.max_repaths;
        self.last_repath = tick;
        self.avoid_tiles.clear();
        self.best_remaining = f32::MAX;
        self.best_at = None;
        self.best_turn = None;
        self.last_progress = tick;
        self.keeps_clock = false;
        self.blocked_ticks = 0;
        self.avoid_side = Side::Right;
        self.avoid_until = tick;
        self.sidestep = None;
        self.presses_on = false;
        self.orbit = None;
        self.strafe = None;
        self.reverses = false;
        self.approach = None;
        self.through = false;
        // A new leg stops a stride under way at once (`systems/units.md > StrideMovement > Rules`, Turning only between
        // strides: Stopping mid-stride); a start jitter's wait steps the walk stashed before it (`crate::jitter`).
        self.end_stride();
        // The first leg of an order begun while marked is the unit's set-off (`crate::jitter`).
        if self.jitter.fresh {
            self.jitter.went = true;
        }
    }

    /// The leg that just began ([`Mover::go_to`]) never counts as arrived behind standing units
    /// short of its goal ([`Mover::presses_on`]).
    pub fn press_on(&mut self) {
        self.presses_on = true;
    }

    /// The leg that just began ([`Mover::go_to`]) is driven backwards ([`Mover::reverses`]).
    pub fn reverse(&mut self) {
        self.reverses = true;
    }

    /// No goal: the unit stops where it is (instantly, with infinite deceleration) and stands still. `status`
    /// becomes `Idle`. A sidestep ends too: every order stops or sends the unit, and a unit with an order doesn't
    /// yield. A unit with [`Mover::momentum`] keeps it: from its next turn in phase 5d it
    /// brakes to a stop (`movement::drag`), and only then is at rest. A Glider, which can't stop, circles
    /// where it is from its next turn on (`movement::glider`): its [`Mover::orbit`] and its strafing run end, and
    /// its landing approach ([`Mover::approach`]). A leg driven backwards ([`Mover::reverses`]) ends
    /// with it.
    pub fn stop(&mut self) {
        self.sidestep = None;
        self.orbit = None;
        self.strafe = None;
        self.reverses = false;
        self.approach = None;
        self.through = false;
        self.goal = MoveGoal::None;
        self.status = MoveStatus::Idle;
        self.clear_path();
        self.keeps_clock = false;
        self.velocity = Vec2::ZERO;
        self.locomotion = Locomotion::Stationary;
        self.orientation = Orientation::Maintaining;
        self.end_stride();
        // A stopped unit has nothing to carry on with (`crate::jitter`).
        self.jitter.wait = None;
    }

    /// A StrideMovement unit's stride stops (`movement::stride`): it sets off again at its stride's first step, with
    /// nothing carried and no stop planned.
    pub fn end_stride(&mut self) {
        self.stride = 0.0;
        self.stride_stop = None;
        self.stride_carry = 0.0;
    }

    /// The current goal ends with `status` (`Arrived`, `Failed` or `TargetLost`): no goal, no path, standing still.
    pub fn finish(&mut self, status: MoveStatus) {
        self.stop();
        self.status = status;
    }

    /// Phase 5c hands the unit its path: waypoints from the unit's position to the goal, planned to
    /// `planned_target` on its owner's grids of knowledge version `nav_version`. Progress is measured afresh on the new
    /// path, but the stuck clock (`last_progress`) runs on: a new path alone is no progress (`docs/movement.md > 6.5`).
    /// A path the deviation check asked for measures nothing afresh ([`Mover::keeps_clock`]).
    pub fn follow(&mut self, path: Vec<Vec2>, planned_target: Vec2, nav_version: u32) {
        // Head for the first waypoint after the start, on the leg from the path's first point.
        self.next = u16::from(path.len() > 1);
        self.leg_start = path.first().copied().unwrap_or(Vec2::ZERO);
        self.path = path;
        self.plan.clear();
        self.rejoin = None;
        self.step_aside = None;
        self.detour_end = 0;
        self.end_turn();
        self.path_state = PathState::Ready;
        self.nav_version = nav_version;
        self.planned_target = planned_target;
        self.strayed = std::mem::take(&mut self.keeps_clock);
        if !self.strayed {
            self.best_remaining = f32::MAX;
        }
        // Measured toward a waypoint of the path: afresh on every new one, a first measure being no progress.
        self.best_turn = None;
        self.blocked_ticks = 0;
        self.way = false;
    }

    /// The behaviour hands the unit `path`, its way to a firing position ([`Mover::way`]), as [`Mover::follow`]
    /// does any path: right after [`Mover::go_to`] to its end, `planned_target`.
    pub fn follow_way(&mut self, path: Vec<Vec2>, planned_target: Vec2, nav_version: u32) {
        self.follow(path, planned_target, nav_version);
        self.way = true;
    }

    /// Plans the current goal again from where the unit is now, keeping the leg's repath count: the repaths that
    /// don't count against the cap (the ground changed, a teleport; `docs/movement.md > 5.6`).
    pub fn repath(&mut self, tick: Tick) {
        if self.goal != MoveGoal::None {
            self.clear_path();
            self.path_state = PathState::Wanted {
                since: tick,
                group: None,
            };
        }
    }

    /// Plans the current goal again as [`Mover::repath`] does, for a unit that strayed from its route
    /// (`paths::checks::deviation_check`), and the path handed over keeps the stuck clock as it is
    /// ([`Mover::keeps_clock`]).
    pub fn deviation_repath(&mut self, tick: Tick) {
        self.repath(tick);
        self.keeps_clock = self.goal != MoveGoal::None;
    }

    /// The unit rejoins its route at the point `way` ends on (`paths::checks::deviation_check`), by the waypoints of
    /// `way`, the way back it planned to it. `route` is its planned route from the start of the leg
    /// it left or is on: the part it left on a rejoin under way ([`Rejoin::left`]), or where its leg began, then the
    /// path from `next` on. The point lies on it, before `route[beyond]`, and the unit left it on the leg from
    /// `route[left_from]`. The path from `next` on becomes `way` and the route beyond the point, the route from
    /// `left_from` up to the point is kept aside, and the unit heads for the first waypoint of `way` on a leg from
    /// `from`, where it stands. `left_at` is where it left its route ([`Rejoin::left_at`]).
    pub fn rejoin_at(
        &mut self,
        from: Vec2,
        route: &[Vec2],
        left_from: usize,
        way: &[Vec2],
        beyond: usize,
        left_at: Vec2,
    ) {
        let Some(&point) = way.last() else {
            return;
        };
        let next = usize::from(self.next);
        // The route's points before the path's own, and where in the path they go on.
        let (kept, path_from) = self.planned_route();
        let kept = kept.len();
        // The end of a detour round standing units still ahead moves with the waypoint that ends it; passed over, the
        // detour is done.
        let end = usize::from(self.detour_end);
        if end > next {
            let at = kept + end.max(path_from) - path_from;
            self.detour_end = if at >= beyond {
                (next + way.len() + at - beyond) as u16
            } else {
                0
            };
        }
        self.path.truncate(next);
        self.path.extend_from_slice(way);
        self.path.extend_from_slice(&route[beyond..]);
        self.plan.clear();
        // Each point once: a route may hold one twice in a row (where a leg left earlier ends at the waypoint the path
        // goes on from).
        let mut left = route[left_from..beyond].to_vec();
        left.dedup();
        self.rejoin = Some(Rejoin { point, left, left_at });
        self.leg_start = from;
        // A turn under way ends with the leg it was on: the waypoints of its arc still on the route are waypoints like
        // any other.
        self.end_turn();
    }

    /// The planned route from the start of the leg the unit left, on a rejoin under way, or else of the leg it is on
    /// (`paths::checks::deviation_check`): the part it left ([`Rejoin::left`]) or where its leg began, then the path
    /// from `next` on. Short of the rejoin point, the route goes on after the point: the point lies on it but is not
    /// one of its waypoints (unless it is the route's end), and the waypoints before it, those of its way back to it
    /// and of its turns, are no part of it. Returns the points before the path's own, and the index in `path`
    /// from which it goes on.
    pub fn planned_route(&self) -> (&[Vec2], usize) {
        let next = usize::from(self.next);
        match (&self.rejoin, self.rejoin_ahead()) {
            (Some(rejoin), Some(at)) if at + 1 < self.path.len() => (&rejoin.left, at + 1),
            (Some(rejoin), Some(at)) => (&rejoin.left, at),
            (Some(rejoin), None) => (&rejoin.left, next),
            (None, _) => (std::slice::from_ref(&self.leg_start), next),
        }
    }

    /// Where in `path` the rejoin point of a rejoin under way lies ([`Rejoin::point`]), while the unit is short of it:
    /// its steering waypoint, or one after the waypoints of its way back to it (`paths::checks::WayBack`) and
    /// of its turns (`movement::turns`), wherever it lies from `next` on. `None` without a rejoin, or past its point.
    pub fn rejoin_ahead(&self) -> Option<usize> {
        let rejoin = self.rejoin.as_ref()?;
        let next = usize::from(self.next);
        let ahead = self.path.get(next..)?;
        ahead
            .iter()
            .position(|&point| point == rejoin.point)
            .map(|at| next + at)
    }

    /// `systems/units.md > UnitCollision > Ground Collision > Friendly yielding`: whether the
    /// unit can move at all in its current mode, at `max_speed` space units per tick. Modes that only slow it
    /// (a raised Riot Shield, `speed_factor` 0.5) leave it able to, and it sidesteps at that speed. **The hook for
    /// units that can't move**: a deployed Artillery Rig answers `false` here, its type's top speed 0
    /// (`crate::vehicle_deploy::immobile`), and then it never yields; a deploying one has an order, so it
    /// never yields either (`crate::vehicle_deploy`).
    pub fn can_move(&self, max_speed: f32) -> bool {
        max_speed * self.speed_factor > 0.0
    }

    /// `docs/movement.md > 6.3`: whether the unit counts as stationary for the others: its locomotion is
    /// Stationary, or it found no way forward for `Movement::jammed_ticks`.
    pub fn is_stationary(&self) -> bool {
        let tuning = &rules().tuning.movement;
        self.locomotion == Locomotion::Stationary || self.blocked_ticks >= tuning.jammed_ticks
    }

    /// The point the current path ends on: the goal, or the reachable point nearest to it.
    pub fn path_end(&self) -> Option<Vec2> {
        match self.path_state {
            PathState::Ready => self.path.last().copied(),
            PathState::None | PathState::Wanted { .. } => None,
        }
    }

    /// The waypoints still ahead, from the one the unit is heading for; empty without a path.
    pub fn remaining_path(&self) -> &[Vec2] {
        match self.path_state {
            PathState::Ready => self.path.get(usize::from(self.next)..).unwrap_or(&[]),
            PathState::None | PathState::Wanted { .. } => &[],
        }
    }

    /// How many waypoints are still ahead as the unit planned them, from the one it heads for: those along the arc of a
    /// turn it makes count as the one corner they replaced, or as none on a turn onto a leg handed it
    /// ([`Mover::turn_end`]).
    pub fn planned_left(&self) -> usize {
        let next = usize::from(self.next);
        let turn = usize::from(self.turn_end).saturating_sub(next + usize::from(!self.turn_onto));
        self.path.len().saturating_sub(next).saturating_sub(turn)
    }

    /// Ends the turn under way, if any (`Mover::turn_end`): its waypoints still ahead are waypoints like any other.
    pub fn end_turn(&mut self) {
        self.turn_end = 0;
        self.turn_onto = false;
        self.creep_end = 0;
        self.turn_speed = 0.0;
    }

    fn clear_path(&mut self) {
        self.path.clear();
        self.plan.clear();
        self.rejoin = None;
        self.next = 0;
        self.detour_end = 0;
        self.end_turn();
        self.path_state = PathState::None;
        self.step_aside = None;
        self.way = false;
        self.strayed = false;
    }
}
