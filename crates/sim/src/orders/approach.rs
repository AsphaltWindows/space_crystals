//! Where a unit whose turret's arc is less than a full turn goes to fire, and how it faces there
//! (`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4): the soonest it can stand with its target
//! in Range and beyond MinRange, measured from its centre to the target's shape
//! (`systems/combat.md > Range Measurement`), with part of the target within its arc
//! (`systems/units.md > TurretAttributes`), the end heading part of the plan. [`plan`] gives it; where there is none,
//! the caller falls back on a spot
//! (`systems/controls/command_behaviors.md > AttackingObject > Can't aim from where it stands`).
//!
//! A plan is the sooner of two kinds of candidate, its cost the time until the unit can fire, ticks, a turn at rest in
//! whole ones, as phase 5d turns it (`movement::turn_in_place`), the tick it is made in the least:
//! - **Turning where it stands**, its target in Range and beyond MinRange from there: the turn at its TurnRate
//!   (`movement::turn_rate`) from its facing to the nearest heading with part of the target in its arc
//!   ([`turret::turn_into_arc`]; none if part of it is already). A unit that is moving stops first, braking at its own
//!   deceleration ([`Base::stopping`]): the ticks its stop takes, the one it brakes to rest in among them, come before
//!   the turn (a HoverVehicle turns as it slides on, its turn alongside its stop, and fires on the move, Pursuit
//!   braking: it is priced from the first tick of its unbroken run to its rest with the target in its Range and arc,
//!   its slide rolled out as phase 5d turns and coasts it, `movement::braking_step`, as a tile's and a chase's end
//!   are, and where that run doesn't last to its rest, at the longer of its stop and its turn),
//!   "there" is where its stop takes it, and the target is judged where it will be when the turn ends, so that one
//!   that would lose Range while it stops drives nearer first. It has this candidate only with its target in Range
//!   from where it stands already: one short of its Range drives on, as a stop that slides it in would bring the
//!   target into Range later than driving does, and step 3 stops it once the target is in Range and arc
//!   (`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 3; a HoverVehicle slides on past its
//!   Range, `factions/colonists/units/lancer.md > How close it fights`). One at rest pays the turn alone. A base that
//!   can't turn in place (`UnitBaseDef::can_turn_in_place`) has this candidate only if it needs no turn.
//! - **Driving to a tile of the Range band**: a tile it can stand on, reachable from its own, within its leash
//!   ([`Leash`]), from whose centre (`NavGrid::center`) the target is in Range and beyond MinRange: the drive, then the
//!   turn there from the heading it arrives with (its last step's direction) to the nearest with part of the target in
//!   its arc, at its TurnRate. The drive is priced as the mover drives it ([`Drive`]): the path's length over its
//!   MaxSpeed, the ticks it loses getting up to that speed from the speed it sets off with (none at it; rolled out by
//!   `movement::drive_open`, each tick the share of its MaxSpeed it falls short by), and, where the way ends in a
//!   turn, its stop at the way's end (its ticks braking from its MaxSpeed, less its drift over that speed), so that a
//!   way is no faster than the unit drives it, at full speed the length alone. A way that arrives with part of the
//!   target in its arc isn't braked for its end: the unit drives on until the target is in Range and arc, and step 3
//!   stops it (`systems/controls/command_behaviors.md > AttackingObject > Algorithm`;
//!   `factions/colonists/units/lancer.md > How close it fights`), so its stop is no part of its price, and its tile
//!   counts only where that stop keeps the target, the requirement being a firing position: judged at the tile's
//!   centre, where the mover, driving through, ends its move and coasts, a unit that brakes into its arc
//!   (`super::engage::brakes_into_arc`) comes to rest along the heading it arrives with, from the speed its drive has
//!   there (the speeds it gets up to, rolled out as above: [`Drive::speed_after`]), its coast as a chase's end reckons
//!   it (`super::engage::coast`), with the target still in its arc, in Range and beyond MinRange from there; every
//!   other unit stops where it stands. (A target that comes into Range and arc earlier on a straight last leg is an
//!   earlier tile's, judged first with about the same rest.) Its first step goes from where it stands to a neighbour's
//!   centre (not from its tile's centre, so that its way doesn't first swing back toward a centre it isn't on), the
//!   turn from its facing to that step's direction at its TurnRate. A unit that is moving sheds its momentum once,
//!   whichever way it goes: along its motion (its first step within half an eighth of the way its stop takes it) it
//!   drives on from the speed it has, and stopping at its way's end, a way shorter than its stop's drift costs its
//!   stop's ticks and the drift past the way's end; any other way it stops first, then turns to its first step (as it
//!   slides on, for a HoverVehicle) and drives from rest from where its stop takes it. A base that can't turn in place
//!   turns as it drives instead, every turn of its way priced (below), its drive from where it stands from the speed
//!   it has, and only the tiles it arrives at with part of the target in its arc already count.
//!
//! One search finds both: Dijkstra from the unit's tile over the grid it plans on (`World::plan_grid`), 8-connected, a
//! diagonal step only past two free orthogonal ones, at the path step costs (`tuning::paths::Paths`), as `nav::Search`
//! searches, a first step costing its drive from where the unit stands (getting up to speed with it) and its start
//! turn, as the path the unit would drive in that time (to the nearest whole unit): of two band
//! tiles the same path away, the one ahead is the sooner. Each tile it expands is a candidate if it is on the band. It
//! stops once the cheapest tile left to expand takes longer to drive to than the best candidate takes in all: no tile
//! beyond can beat it (till it has expanded the tile of the way the unit is on, below, [`KEEP_TICKS`] longer). It
//! reaches no tile farther to drive to than its caller's bound, the most it will pay (as `nav::Search::astar_within`),
//! so a band out of reach costs the tiles within the bound, not the map. No candidate within the bound: `None`.
//!
//! **A base that can't turn in place** ([`headings`]) turns only as it drives, on the radius it turns on at its
//! MaxSpeed (its MaxSpeed over [`turn_rate_driving`]), so its search runs over a tile, a heading, one of eight (its
//! last step's direction), and the turn it carries, at the same step costs. A step earns the turn that radius makes
//! over the step's length, its length over the radius, radians (an orthogonal step is 64 su, a diagonal one 90.5); it
//! may change the heading by an eighth, or by more, as far as what it carries and what it earns cover, and carries the
//! rest on. It carries half an eighth at most: its heading on the grid is the one it drives to the nearest eighth, so
//! that on a straight stretch it drives the middle of its eighth, half an eighth from the next; carrying more, it would
//! turn tighter than its radius, a U-turn under twice its radius across. The turn is counted in eighths of an eighth,
//! rounded down, so that a node carries one of five values: forty nodes a tile. It starts from where it stands, its
//! facing as it is, carrying none, as if it had just turned (one at rest drives the arc of its first turn), so that a
//! U-turn is about twice its radius across. A first step goes from there to a neighbour's centre as the mover drives a
//! way it is handed (`movement::follow`, [`first_step`]): an arc at full lock toward that centre's side, then straight
//! on, until it passes within half a tile of the centre, as the mover passes a waypoint, so that a centre ahead within
//! half a tile across (as every neighbour's is, from the edge of its tile) is driven straight at; its length is the
//! arc's and the straight's, its turn the arc's. A centre deeper than half a tile inside its turning circle, which the
//! mover would circle, is no first step. A tile it comes to first is judged at the heading it comes with; its node
//! heads either eighth beside that heading, the turn from it to the eighth charged on top, as no rounding gives it a
//! turn it doesn't make (a Bike heading 25° off an eighth would otherwise turn the remaining 20° for nothing, and price
//! a way it can't drive); where the step earns too little for that, the nearer eighth, carrying none, the step's own
//! turn made whatever the step earns, as it is driven. It arrives with its last heading, a band tile counting only if
//! part of the target is in its arc from there; its time is the way's drive ([`Drive`]), the way's turns all in its
//! length. The way's tiles go with the plan ([`Way`]) for the mover to drive, as its own path would ignore the heading
//! it arrives with, handed as they were priced ([`Way::path`]): its first waypoint, where the way goes on past it, is
//! the point its first step passes that tile at, not the tile's centre, which the mover would turn further to drive
//! at. Its arrays span the tiles within its bound, not the map.
//!
//! **A target that moves** is planned for where it will be
//! (`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4, Moving targets): each firing position is
//! judged at its own time, against the target gone on by the velocity it keeps up ([`Target::motion`]) till the unit
//! can fire there, its drive and its turn there done, at the elevation it stands at now; its turn is reckoned against
//! the target where it will be when the unit gets there. Turning where it stands is judged so too, its stop its drive,
//! and the way the unit is on, its end. Each is a stop, approached together with Pursuit braking
//! (`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4, Pursuit braking), which brakes only for a
//! target that stays within Range less its margin ([`Base::margin`]): so the target must be within Range less that
//! margin when the turn there ends, or the unit, stopped, would set off after it again at once. The search expands
//! tiles in the order of their drive, so the first firing position whose drive and turn no tile left can beat is the
//! soonest; a tile reached before the target comes into its Range from there is none. A target standing still is judged
//! where it stands. Once the target is in Range and arc, the caller's Pursuit braking follows it (`super::engage`).
//!
//! **A chase**: no stop holds a target that pulls away faster than the unit sets off again, so beside the stops, the
//! target is weighed for a chase ([`Plan::chase`]): the unit drives at it, as its behaviour moves it at an object,
//! turning toward where the target will be, every tick, as its movement turns on the move, until the target is in Range
//! and part of it in its arc. It is priced by a roll-out tick by tick over its movement model's own tick with nothing
//! in its way (`movement::drive_open`: a tracked unit slows for a turn, and turns slower the faster it goes; a base
//! that can't turn in place turns on its radius; a HoverVehicle turns as it slides). It counts where its stop keeps the
//! target, by the rules its following stops it by
//! (`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4: a firing position; Pursuit braking): a
//! unit that stops where it stands is done at the first tick the target is in Range itself, not less the margin, as it
//! doesn't stop there and Pursuit braking takes over; one that brakes into its arc (`super::engage::brakes_into_arc`),
//! its stop carrying it on along its facing, drives on as Pursuit braking drives it until its stop keeps the target:
//! its coast leaves the target in its arc (`super::engage::rests_in_arc`), and a tick's braking keeps it within Range
//! less the margin. Each tick's point is on a tile it can stand on and beyond MinRange (inside it the back-off would
//! start), or there is no chase; from where it comes to rest, the target is in Range and beyond MinRange, in its sight
//! and on a clear line to it (`nav::los`), or there is none: checked at every tick, a unit setting off from rest after
//! a target that pulls away while it gathers speed would never chase it. It is priced from the first tick of its
//! unbroken run in Range and arc, where its aim starts. Sight is checked where the unit would fire: at a tile's centre
//! where the search judges it a firing position, and where a chase comes to rest; one out of its sight is none, as a
//! target lost from its owner's vision ends the Attack
//! (`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 6). Not along the way: a base that can't turn
//! in place swings out to turn, a step or two farther off than it stands, and a bound along the way would leave it no
//! way; a location, which no vision loses, not at all. It is weighed against the stops by its ticks, the way the unit
//! is on kept as any other's; as soon as one of them, it loses to it ([`CHASE_TILE`]). A target standing still is
//! weighed for one too, its chase the move its behaviour makes at it without a plan: the tiles and eight headings can't
//! match the curve a base that can't turn in place drives at full lock, which has the target in Range and arc between
//! tile centres, so that where the chase is open, the plan is never slower than driving at the target
//! (`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4: the fastest way to a firing position).
//! A location is a target standing still, and is chased alike
//! (`systems/controls/command_behaviors.md > AttackingLocation`): its chase is the move its behaviour makes to it
//! without a plan (`orders::attack_ground`), the way the unit is on while that move goes ([`On::ChasingLocation`]).
//!
//! **Steady plans**: planned afresh each tick, the way the unit is on ([`Base::on`]: standing, its move to a tile, or
//! its chase, [`On::Chasing`], [`On::ChasingLocation`]) is kept while it is no slower than the soonest by more than
//! [`KEEP_TICKS`], a tick. A target that moves shifts the band under the unit, so that plans made a tick apart would
//! flip between tiles about as soon as each other, the unit dithering. Once the mover has its path, the way it is on is
//! priced as the mover drives it, for every base: the rest of its path's drive ([`Base::rest`], [`Drive`]), arriving
//! with the heading of the path's last stretch, then the turn there. Re-priced by the search from where the unit
//! stands, its first step going only to a neighbour's centre, a unit just across a tile's edge would find its own way
//! dearer than one beside it, and flip between them; the search's ways, to that tile too, are other ways. Before the
//! mover has its path, the search prices it. Once the unit is in the tile it drives to, which the search starts from
//! and so never reaches, that way is also the rest of its drive from where it stands to the tile's centre, then the
//! turn there; a chase is rolled out afresh from where it stands. Ties: the way it is on first, then turning where it
//! stands, then the lower tile index, a chase last.
//!
//! A base that can't turn in place, once the mover has its path, keeps the way it is on while its end is still a
//! firing position: the target in Range and beyond MinRange, and part of it in its arc, from that tile with the
//! heading the path's last stretch arrives with ([`Base::rest`]; its price the rest of the path's drive, [`Drive`]). It
//! plans again only once that end no longer fires or its move has ended. Priced against the soonest instead, the way
//! it is on flips tick by tick even so: the search starts mid-curve from its facing's nearest eighth, as if it had
//! just turned, and the mover's path, cut short by the radius it turns on, isn't the way it drives; the Assault Bike
//! circled its target. A way planned again is a new one, to the same tile too, and the mover is handed it ([`Way`]).
//!
//! Its cost: the tiles it expands, each up to eight neighbour checks, a tile of the band also a range and an arc
//! check. Expanding stops at the first band tile's drive plus its turn, or at the bound, so a unit some way off the
//! band expands about the tiles within that drive of it. Measured (the tests' `the_planner_s_cost`, on an open map 100
//! tiles square): a Lancer 10, 20 and 40 tiles from its target expands about 110, 740 and 3,700 tiles, and 1,100, 2,200
//! and 6,400 behind a wall 21 tiles long 2 tiles before it; a Laser Battery and a Hand of Heaven fewer (40 tiles off:
//! 3,000 and 2,000, behind the wall 5,400 and 3,900); with its band beyond a bound of 20 tiles' drive, any of them
//! 1,120, the tiles within it.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use glam::Vec2;

use super::aim::Leash;
use super::world::{Unit, World};
use crate::combat::{inside_min_range, max_range, range_distance, reaches, turret};
use crate::defs::{AttackAttrs, MovementAttrs, ObjectKind, TurretAttrs, UnitDef};
use crate::elevation::{Elevation, sight_range};
use crate::ids::ObjectId;
use crate::map::Map;
use crate::math;
use crate::movement;
use crate::mover::{MoveGoal, MoveStatus, Mover};
use crate::nav::{self, NEIGHBOURS, NavGrid};
use crate::ruleset::rules;
use crate::shape::Shape;
use crate::units::{SU_PER_GU, TilePos, gu, secs};

/// The unit that plans, as [`plan`] reads it: its type, where it stands and faces, and how it moves.
#[derive(Copy, Clone, Debug)]
pub(super) struct Base {
    pub(super) kind: ObjectKind,
    pub(super) pos: Vec2,
    /// Its hull's facing, radians.
    pub(super) facing: f32,
    /// Its movement numbers with its Augmentations' ([`Unit::movement`]).
    pub(super) moves_by: MovementAttrs,
    /// Its momentum (`Mover::momentum`), su a tick, and its speed factor (`Mover::speed_factor`): a chase sets off
    /// with them (module docs).
    pub(super) momentum: Vec2,
    pub(super) speed_factor: f32,
    /// The way it is on ([`On`]). A plan keeps it while it is no slower than the soonest by more than [`KEEP_TICKS`]
    /// (module docs).
    pub(super) on: On,
    /// The rest of the path the mover drives on its move to a point, once it has one: its length from where the unit
    /// stands, su, and its last stretch's heading, radians, the one it arrives with, from the path's last two
    /// waypoints. Every base prices the way it is on by it (module docs).
    pub(super) rest: Option<(f32, f32)>,
    /// Its stop if it braked from now (`movement::stopping`). A turn where it stands waits for it, or runs alongside it
    /// for one that turns as it slides on (module docs).
    pub(super) stopping: movement::Stop,
    /// Pursuit braking's margin (`super::engage::margin`), su: a stop against a target that moves is taken only with
    /// the target within Range less it (module docs).
    pub(super) margin: f32,
}

/// The way a unit is on ([`Base::on`]), as a [`Plan`] gives it.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(super) enum On {
    /// Standing: at rest, or its move ended.
    Standing,
    /// On its move to the point.
    To(Vec2),
    /// Chasing the object: on its move at it.
    Chasing(ObjectId),
    /// Chasing the location: on its move to it, the fallback's own (`orders::attack_ground`).
    ChasingLocation,
    /// On a move to anything else.
    Other,
}

impl Base {
    /// `unit` where it stands on `map`; `None` for one without movement numbers.
    pub(super) fn of(unit: &Unit, map: &Map) -> Option<Self> {
        let (def, moves_by) = (unit.unit_def()?, *unit.movement()?);
        let stopping = movement::stopping(def, &moves_by, unit.mover, unit.pos, unit.facing, map);
        let moving = unit.mover.status == MoveStatus::Moving;
        let on = match unit.mover.goal {
            MoveGoal::Point(to) if moving => On::To(to),
            MoveGoal::Object { id, .. } if moving => On::Chasing(id),
            _ if moving => On::Other,
            _ => On::Standing,
        };
        // The waypoints ahead (none till the path is ready), after where it stands.
        let ahead = matches!(unit.mover.goal, MoveGoal::Point(_))
            .then(|| unit.mover.remaining_path())
            .filter(|_| moving)
            .unwrap_or_default();
        let rest = ahead.last().map(|&end| {
            let points = || std::iter::once(unit.pos).chain(ahead.iter().copied());
            let length = points().zip(points().skip(1)).map(|(a, b)| a.distance(b)).sum();
            // From the path's own last two waypoints, wherever the unit stands: off the stretch's line, as it is
            // coming out of a turn, a heading from where it stands would swing as it drives, and the way's end with it.
            let path = &unit.mover.path;
            let from = path.len().checked_sub(2).map_or(unit.pos, |i| path[i]);
            let heading = if end == from {
                unit.facing
            } else {
                math::vector_angle(end - from)
            };
            (length, heading)
        });
        Some(Self {
            kind: unit.kind,
            pos: unit.pos,
            facing: unit.facing,
            moves_by,
            momentum: unit.mover.momentum,
            speed_factor: unit.mover.speed_factor,
            on,
            rest,
            stopping,
            margin: super::engage::margin(unit),
        })
    }
}

/// What the unit aims at, as [`plan`] reads it: its shape (an Attack Ground's location: `Shape::point`), the
/// elevation it stands at, and the velocity it keeps up (`super::world::View::pace`: a walker's stride's mean), su a
/// tick: zero for one standing still.
#[derive(Copy, Clone, Debug)]
pub(super) struct Target {
    /// The object, which a chase drives at (module docs); `None` for a location.
    pub(super) id: Option<ObjectId>,
    pub(super) shape: Shape,
    pub(super) elevation: Elevation,
    pub(super) motion: Vec2,
}

impl Target {
    /// Where it will be `ticks` from now, going on by its step a tick, at the elevation it stands at now.
    fn ahead(&self, ticks: f32) -> Self {
        if self.motion == Vec2::ZERO || ticks == 0.0 {
            return *self;
        }
        Self {
            shape: self.shape.at(self.shape.centre() + self.motion * ticks),
            ..*self
        }
    }
}

/// A way to a firing position ([`plan`]).
#[derive(Copy, Clone, Debug, PartialEq)]
pub(super) struct Plan {
    /// Where it fires from: `None` where it stands, turning in place; else the centre of the tile it drives to.
    pub(super) to: Option<Vec2>,
    /// The heading it fires from, radians: part of the target is in its arc there.
    pub(super) heading: f32,
    /// The turn it makes to that heading, radians, signed: from its facing where it stands, or from the heading it
    /// arrives with.
    pub(super) turn: f32,
    /// The time until it can fire, ticks: the drive's and the turn's.
    pub(super) ticks: f32,
    /// Whether it is a chase (module docs): it drives at the target, as its behaviour moves it at an object or to a
    /// location; `to` is where its roll-out comes to rest, `heading` the facing it has there, `turn` none, and `ticks`
    /// the first tick of its unbroken run in Range and arc.
    pub(super) chase: bool,
}

/// A [`Plan`] and the tiles its drive goes through, from the unit's own to the one it fires from, for a base that
/// can't turn in place ([`headings`]): the mover drives them ([`Way::path`]), as its own path would ignore the heading
/// it arrives with. Empty for any other base, where it stands, and for the way it is on, which the mover drives on.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Way {
    pub(super) plan: Plan,
    pub(super) tiles: Vec<TilePos>,
    /// Where its first step passes the tile after the unit's own, as it was priced ([`first_step`]), where the way
    /// goes on past that tile; `None` where it ends there or has no tiles, and the mover drives to the tile's centre.
    pub(super) first: Option<Vec2>,
}

impl Way {
    /// The path the mover drives from `from`, where the unit stands, over `grid`: the centres of its tiles past the
    /// unit's own, with the point its first step passes the first of them at ([`Way::first`]) in place of that one's
    /// centre, so that the mover drives the way that was priced; empty where it has no tile past the unit's own.
    pub(super) fn path(&self, grid: &NavGrid, from: Vec2) -> Vec<Vec2> {
        let [_, ahead @ ..] = self.tiles.as_slice() else {
            return Vec::new();
        };
        if ahead.is_empty() {
            return Vec::new();
        }
        let centres = ahead.iter().map(|&tile| grid.center(tile));
        std::iter::once(from)
            .chain(
                self.first
                    .into_iter()
                    .chain(centres.skip(usize::from(self.first.is_some()))),
            )
            .collect()
    }
}

/// The way of the unit `base` to a firing position on `target` (module docs), attacking with `attack` from a turret
/// of `turret`, within `leash`, over `grid`, the grid it plans on, its elevations from `map`, driving at most `within`
/// ticks, the most its caller will pay, and the way's tiles ([`Way`]); `None` if it has none within that. A target
/// that moves is planned for where it will be once the unit can fire (module docs).
#[expect(
    clippy::too_many_arguments,
    reason = "the unit, its weapon, its target, the ground and the bounds it plans within"
)]
pub(super) fn plan(
    base: &Base,
    attack: &AttackAttrs,
    turret: &TurretAttrs,
    target: &Target,
    map: &Map,
    grid: &NavGrid,
    leash: Leash,
    within: f32,
) -> Option<Way> {
    search(base, attack, turret, target, map, grid, leash, within, true).0
}

/// Whether a unit of `unit`'s type plans its way to a firing position (module docs): it fights from a turret whose arc
/// is less than a full turn (`turret::full_turn`), and doesn't glide (a Glider flies its strafing runs:
/// `systems/controls/command_behaviors.md > AttackingObject > GliderMovement exception`).
pub(super) fn plans(unit: &UnitDef) -> bool {
    unit.turret.is_some_and(|attrs| !turret::full_turn(&attrs)) && !unit.glides()
}

/// The way of `unit` to a firing position on `target`, attacking with `attack`, within `leash` ([`plan`]), as its
/// behaviour asks for it each tick it can't fire from where it stands (`super::engage::close_in`): for a unit that
/// [`plans`], once its centre is within its Range plus `Orders::approach_reach_gu` of the target's shape, driving at
/// most the time it takes to drive twice that at its MaxSpeed, so that a way round a short wall counts. `None` farther
/// out, for a unit that doesn't plan, or with no way within that.
pub(super) fn way(unit: &Unit, attack: &AttackAttrs, target: &Target, leash: Leash, world: &World) -> Option<Way> {
    let def = unit.unit_def().filter(|def| plans(def))?;
    let reach = gu(rules().tuning.orders.approach_reach_gu);
    let range = max_range(attack, world.elevation(unit), target.elevation);
    if range_distance(attack, &unit.shape(), &target.shape) > range + reach {
        return None;
    }
    let mut base = Base::of(unit, world.map)?;
    // A location's chase is the move to the location itself.
    if target.id.is_none() && base.on == On::To(target.shape.centre()) {
        base.on = On::ChasingLocation;
    }
    let within = 2.0 * reach / base.moves_by.max_speed();
    let grid = world.plan_grid(unit)?;
    plan(&base, attack, &def.turret?, target, world.map, grid, leash, within)
}

/// The most the way the unit is on ([`Base::on`]) may be slower than the soonest and still be kept, ticks: plans made
/// a tick apart don't flip between two ways as soon as each other, the unit dithering (module docs).
const KEEP_TICKS: f32 = 1.0;

/// The most ticks a chase is rolled out for, 64 s (module docs), whatever its caller's bound: an Attack's own is far
/// less ([`way`]). A technical number: it bounds the roll-out's work for a caller whose bound is larger, never what an
/// Attack plans.
const CHASE_TICKS: f32 = secs(64.0) as f32;

/// A chase's tile index ([`Candidate`]), past every tile's: as soon as another candidate, it loses to it. A technical
/// number: it orders ties, never what a plan takes.
const CHASE_TILE: u32 = u32::MAX;

/// A firing position found: its plan, its tile's index (`None` where the unit stands; [`CHASE_TILE`] for a chase),
/// which breaks ties, and whether it is the way the unit is on ([`Base::on`]).
#[derive(Copy, Clone)]
struct Candidate {
    plan: Plan,
    tile: Option<u32>,
    kept: bool,
}

impl Candidate {
    /// Its plan, with no tiles to drive ([`Way`]).
    fn way(self) -> Way {
        Way {
            plan: self.plan,
            tiles: Vec::new(),
            first: None,
        }
    }

    /// Its time, ticks, less [`KEEP_TICKS`] if it is the way the unit is on.
    fn score(&self) -> f32 {
        self.plan.ticks - if self.kept { KEEP_TICKS } else { 0.0 }
    }

    /// Whether it beats `other`: sooner by [`Self::score`]; as soon, the way the unit is on, then where the unit
    /// stands, then the lower tile index.
    fn beats(&self, other: &Candidate) -> bool {
        let (mine, theirs) = (self.score(), other.score());
        if mine != theirs {
            return mine < theirs;
        }
        if self.kept != other.kept {
            return self.kept;
        }
        self.tile < other.tile
    }
}

/// What a way's drive takes beyond its length at the unit's MaxSpeed, ticks, as the mover drives it (module docs):
/// getting up to that speed, and its stop at the way's end where it stops there; and its speed along the way.
#[derive(Clone, Debug, Default)]
struct Drive {
    /// Getting up to its MaxSpeed from rest.
    from_rest: f32,
    /// Getting up to its MaxSpeed from the speed it has (none at it), going on along its motion.
    going_on: f32,
    /// Its stop at the way's end, braking from its MaxSpeed (`movement::stopping`): its ticks, less its drift at that
    /// speed.
    stop: f32,
    /// Its speed going on along its motion, su a tick: the speed it has, then after each tick till it settles.
    speeds: Vec<f32>,
}

impl Drive {
    /// Of `base`, a unit of the type `unit`, on `map`. It gets up to speed as its movement drives it with nothing in
    /// its way (`movement::drive_open`), straight on at a point [`DRIVE_FAR`] off on the ground it stands on, till its
    /// speed settles ([`DRIVE_TICKS`] at most): each tick costs the share of its MaxSpeed it falls short by. Nothing
    /// for a unit that doesn't move.
    fn of(base: &Base, unit: &UnitDef, map: &Map) -> Self {
        let top = base.moves_by.max_speed();
        if top <= 0.0 {
            return Self::default();
        }
        let roll = |from: f32| {
            let (mut facing, mut momentum, mut lag) = (0.0, Vec2::new(from, 0.0), 0.0);
            let mut speeds = vec![from];
            for _ in 0..DRIVE_TICKS {
                let was = momentum.length();
                let far = base.pos + Vec2::new(DRIVE_FAR, 0.0);
                momentum = movement::drive_open(
                    unit,
                    &base.moves_by,
                    base.speed_factor,
                    base.pos,
                    &mut facing,
                    momentum,
                    far,
                    map,
                );
                let speed = momentum.length();
                speeds.push(speed);
                lag += 1.0 - speed / top;
                if speed <= was {
                    break;
                }
            }
            (f32::max(lag, 0.0), speeds)
        };
        let mover = Mover {
            speed_factor: base.speed_factor,
            momentum: Vec2::new(top, 0.0),
            ..Mover::default()
        };
        let stop = movement::stopping(unit, &base.moves_by, &mover, base.pos, 0.0, map);
        let (going_on, speeds) = roll(base.momentum.length());
        Self {
            from_rest: roll(0.0).0,
            going_on,
            stop: stop.ticks as f32 - stop.drift.length() / top,
            speeds,
        }
    }

    /// Its speed after a drive of `drive` ticks going on along its motion, su a tick: past where it settles, the speed
    /// it settles at.
    fn speed_after(&self, drive: f32) -> f32 {
        let last = self.speeds.len().saturating_sub(1);
        self.speeds
            .get((drive.max(0.0).round() as usize).min(last))
            .copied()
            .unwrap_or(0.0)
    }
}

/// The most ticks [`Drive`] follows a unit getting up to speed for, 4 s: every unit gets there well within it. A
/// technical number: it bounds the roll-out's work, never what a plan takes.
const DRIVE_TICKS: u32 = secs(4.0);

/// How far off the point [`Drive`] drives a unit at is, su: farther than any unit slides braking from its MaxSpeed, so
/// that it never brakes for it. A technical number, never what a plan takes.
const DRIVE_FAR: f32 = SU_PER_GU * 1024.0;

/// A tile's state in the search: not reached yet, reached, expanded.
const UNSEEN: u8 = 0;
const OPEN: u8 = 1;
const CLOSED: u8 = 2;

/// [`plan`], a chase weighed beside the tiles if `chases` (a test of the tiles alone weighs none), and how many tiles
/// its search expanded.
#[expect(
    clippy::too_many_arguments,
    reason = "the unit, its weapon, its target, the ground and the bounds it plans within"
)]
fn search(
    base: &Base,
    attack: &AttackAttrs,
    turret: &TurretAttrs,
    target: &Target,
    map: &Map,
    grid: &NavGrid,
    leash: Leash,
    within: f32,
    chases: bool,
) -> (Option<Way>, u32) {
    let Some(unit) = base.kind.def().unit.as_ref() else {
        return (None, 0);
    };
    let rate = movement::turn_rate(&base.moves_by);
    let turns_in_place = unit.base_def().can_turn_in_place && rate > 0.0;
    // The time a turn takes, ticks, whole ones as phase 5d turns it (`movement::turn_in_place`), the tick it is made
    // in the least; `None` for a turn it can't make.
    let turning = |turn: f32| {
        if turn == 0.0 {
            Some(0.0)
        } else {
            turns_in_place.then(|| (turn.abs() / rate).ceil().max(1.0))
        }
    };
    // In Range and beyond MinRange from `at`, facing `heading`; a target that moves within Range less Pursuit braking's
    // margin ([`Base::margin`]), so that the stop there keeps it (module docs).
    let in_range = |target: &Target, at: Vec2, heading: f32| {
        let attacker = Shape::silhouette(base.kind, at, heading);
        let source = Elevation::of(map, base.kind, at);
        let margin = if target.motion == Vec2::ZERO { 0.0 } else { base.margin };
        reaches(attack, &attacker, source, &target.shape, target.elevation)
            && range_distance(attack, &attacker, &target.shape) <= max_range(attack, source, target.elevation) - margin
    };
    // A firing position keeps its target in its own sight, or no farther off than it stands (another's sight may be
    // all its owner has of it): a target lost from its owner's vision ends the Attack
    // (`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 6), so one out of its sight is none.
    // Checked at `at`, where the unit would fire (a tile's centre, a chase's end), not along its way there: a base
    // that can't turn in place swings out to turn, a step or two farther off than it stands, and a bound along the way
    // would leave it no way. Measured from there to the target's centre, as vision measures from an eye to a tile's
    // sight point (`vision::sight`), less a tile: the sight point of the target's own tile, and the unit off a tile's
    // centre, to the target where it will be then, `ticks` from now. Its type's SightRange, its research left out. A
    // location, which no vision loses (`systems/controls/command_behaviors.md > AttackingLocation > Algorithm`), has
    // no such bound. Placeholder (not in the design: a way to a firing position that takes the unit out of its own
    // sight of its target).
    let (sight, stands) = (base.kind.def().sight_range, base.pos.distance(target.shape.centre()));
    let sees_from = |at: Vec2, ticks: f32| {
        let sight = gu(sight_range(sight, Elevation::of(map, base.kind, at), target.elevation)) - SU_PER_GU;
        let far = at.distance(target.ahead(ticks).shape.centre());
        target.id.is_none() || far <= sight || far <= stands
    };
    // The way it is on: standing, or the index of the tile it drives to.
    let kept_tile = match base.on {
        On::To(to) => grid.index(grid.tile_of(to)),
        _ => None,
    };
    // The firing position at `at`, arriving facing `heading`, after a drive of `drive` ticks, at rest after `rest`.
    let candidate = |target: &Target, at: Vec2, heading: f32, drive: f32, rest: f32, tile: Option<u32>| {
        let turn = turret::turn_into_arc(turret, heading, at, &target.shape);
        turning(turn).map(|turning| Candidate {
            plan: Plan {
                to: tile.map(|_| at),
                heading: math::wrap_angle(heading + turn),
                turn,
                ticks: (drive + turning).max(rest),
                chase: false,
            },
            tile,
            kept: if tile.is_some() {
                tile == kept_tile
            } else {
                base.on == On::Standing
            },
        })
    };
    let drives = Drive::of(base, unit, map);
    let brakes = super::engage::brakes_into_arc(unit);
    // Whether a tile's stop keeps the target `then`, the unit arriving at `at` facing `heading` after a drive of
    // `drive` ticks and driving through its end (module docs): one that brakes into its arc
    // (`super::engage::brakes_into_arc`) coasts on along its heading from the speed its drive has there
    // ([`Drive::speed_after`]), as a chase's end is judged (`super::engage::coast`), and from its rest the target is
    // still in its arc, in Range and beyond MinRange. Every other unit stops where it stands.
    let keeps = |at: Vec2, heading: f32, drive: f32, then: &Target| {
        let Some((decel, _)) = brakes else {
            return true;
        };
        let momentum = math::facing_vector(heading) * drives.speed_after(drive);
        let rest = at + super::engage::coast(momentum, heading, decel);
        let rested = Shape::silhouette(base.kind, rest, heading);
        turret::in_arc(turret, heading, rest, &then.shape)
            && reaches(
                attack,
                &rested,
                Elevation::of(map, base.kind, rest),
                &then.shape,
                then.elevation,
            )
    };
    // The firing position at `at`, arriving facing `heading` after a drive of `drive` ticks, at rest after `rest`
    // (a stop its turn runs alongside), judged at its own time: against the target where it will be once the unit can
    // fire there, its drive, its turn there and its stop done (module docs). Its turn is reckoned against the target
    // where it will be when the unit gets there. A way that arrives with the target in its arc is driven through its
    // end, unbraked; one that ends in a turn stops there first, `stop` ticks more. A tile keeps its target in sight
    // there (`sees_from`), and, driven through, where its stop takes it (`keeps`).
    let judged = |at: Vec2, heading: f32, drive: f32, stop: f32, rest: f32, tile: Option<u32>| {
        let turn = turret::turn_into_arc(turret, heading, at, &target.ahead(drive).shape);
        let drive = if turn == 0.0 { drive } else { drive + stop };
        let fires = (drive + turning(turn)?).max(rest);
        let then = target.ahead(fires);
        let holds = tile.is_none() || (sees_from(at, fires) && (turn != 0.0 || keeps(at, heading, drive, &then)));
        (in_range(&then, at, heading) && holds)
            .then(|| candidate(&then, at, heading, drive, rest, tile))
            .flatten()
    };
    // Turning where it stands from where its stop takes it: once it has stopped, or as it slides on (module docs).
    let stop = base.stopping;
    let (wait, rest) = if stop.turns_sliding {
        (0.0, stop.ticks as f32)
    } else {
        (stop.ticks as f32, 0.0)
    };
    // One that turns as it slides on fires on the move: its stop, rolled out tick by tick as phase 5d turns it and then
    // coasts it (`movement::braking_step`), is priced from the first tick of its unbroken run to its rest with the
    // target in its Range and arc, as a tile's and a chase's end are; its rest is judged already (module docs).
    let slid = |found: Candidate| {
        let mut mover = Mover {
            speed_factor: base.speed_factor,
            momentum: base.momentum,
            ..Mover::default()
        };
        let (mut pos, mut facing, mut run) = (base.pos, base.facing, None);
        for k in 1..=found.plan.ticks as u32 {
            math::turn_toward(&mut facing, found.plan.heading, rate);
            mover.momentum = movement::braking_step(unit, &base.moves_by, &mover, pos, facing, map);
            pos += mover.momentum;
            let then = target.ahead(k as f32);
            let holds = in_range(&then, pos, facing) && turret::in_arc(turret, facing, pos, &then.shape);
            run = holds.then(|| run.unwrap_or(k));
        }
        match run {
            Some(first) => Candidate {
                plan: Plan {
                    ticks: first as f32,
                    ..found.plan
                },
                ..found
            },
            None => found,
        }
    };
    // One that is moving stops only with its target in Range from where it stands already: short of it, it drives on.
    let mut best = (stop.ticks == 0 || in_range(target, base.pos, base.facing))
        .then(|| judged(base.pos + stop.drift, base.facing, wait, 0.0, rest, None))
        .flatten()
        .map(|found| {
            if stop.turns_sliding && stop.ticks > 0 {
                slid(found)
            } else {
                found
            }
        });

    let speed = base.moves_by.max_speed();
    let start = grid.tile_of(base.pos);
    let Some(start_index) = grid.index(start).filter(|_| !grid.is_blocked(start) && speed > 0.0) else {
        return (best.map(Candidate::way), 0);
    };
    let (step, diagonal) = (rules().tuning.paths.step_cost, rules().tuning.paths.diagonal_cost);
    // Ticks per unit of path cost: an orthogonal step crosses a tile.
    let per_cost = SU_PER_GU / (step as f32 * speed);
    // The turn from its facing to a first step's direction, as path cost: what it would drive in that time.
    let start_rate = if turns_in_place {
        rate
    } else {
        turn_rate_driving(&base.moves_by)
    };
    // A chase at the target, moving or standing still, a location too (module docs), rolled out tick by tick as its
    // movement drives it with nothing in its way (`movement::drive_open`): tick `k` steers at where the target is when
    // it is made, `k - 1` ticks from now, and checks the target where it is `k` ticks from now. Each tick's point is on
    // a tile it can stand on and beyond MinRange (inside it the back-off would start), or there is no chase. It is done
    // where its stop keeps the target: at once in Range and part of it in its arc, for a unit that stops where it
    // stands; for one that brakes into its arc, once its coast leaves the target in its arc and a tick's braking keeps
    // it within Range less the margin, as Pursuit braking brakes it (`super::engage::close_in`). From its rest the
    // target is in Range and beyond MinRange, in its sight, on a clear line to it and within the leash, or there is
    // none. It is priced from the first tick of its unbroken run in Range and arc, where its aim starts (module docs).
    let half = base
        .kind
        .def()
        .silhouette()
        .map_or(Vec2::ZERO, |silhouette| silhouette / 2.0);
    let chase = chases
        .then(|| target.id.map_or(On::ChasingLocation, On::Chasing))
        .and_then(|chasing| {
            let kept = base.on == chasing;
            let (mut pos, mut facing, mut momentum) = (base.pos, base.facing, base.momentum);
            // The first tick of its unbroken run in Range and arc, if it is in one.
            let mut run = None;
            for k in 1..=within.min(CHASE_TICKS) as u32 {
                let ticks = k as f32;
                // Slower than the best so far already: it can't beat it.
                let price = run.unwrap_or(ticks);
                if best.is_some_and(|best| price - if kept { KEEP_TICKS } else { 0.0 } > best.score()) {
                    return None;
                }
                let goal = target.ahead(ticks - 1.0).shape.centre();
                let speed_factor = base.speed_factor;
                momentum = movement::drive_open(
                    unit,
                    &base.moves_by,
                    speed_factor,
                    pos,
                    &mut facing,
                    momentum,
                    goal,
                    map,
                );
                pos += momentum;
                let (tile, then) = (grid.tile_of(pos), target.ahead(ticks));
                if grid.index(tile).is_none() || grid.is_blocked(tile) {
                    return None;
                }
                let attacker = Shape::silhouette(base.kind, pos, facing);
                let source = Elevation::of(map, base.kind, pos);
                if inside_min_range(attack, range_distance(attack, &attacker, &then.shape)) {
                    return None;
                }
                if !(reaches(attack, &attacker, source, &then.shape, then.elevation)
                    && turret::in_arc(turret, facing, pos, &then.shape))
                {
                    run = None;
                    continue;
                }
                let aims = *run.get_or_insert(ticks);
                let rest = match brakes {
                    None => pos,
                    Some((decel, _)) => {
                        let rest = pos + super::engage::coast(momentum, facing, decel);
                        let mover = Mover {
                            speed_factor: base.speed_factor,
                            momentum,
                            ..Mover::default()
                        };
                        let step = movement::braking_step(unit, &base.moves_by, &mover, pos, facing, map);
                        let braked = Shape::silhouette(base.kind, pos + step, facing);
                        let keeps = turret::in_arc(turret, facing, rest, &then.shape)
                            && range_distance(attack, &braked, &target.ahead(ticks + 1.0).shape)
                                <= max_range(attack, source, then.elevation) - base.margin;
                        if !keeps {
                            continue;
                        }
                        rest
                    }
                };
                let rested = Shape::silhouette(base.kind, rest, facing);
                let fires = reaches(
                    attack,
                    &rested,
                    Elevation::of(map, base.kind, rest),
                    &then.shape,
                    then.elevation,
                ) && sees_from(rest, ticks)
                    && nav::los(grid, half, rest, then.shape.centre())
                    && leash.allows(rest);
                return fires.then_some(Candidate {
                    plan: Plan {
                        to: Some(rest),
                        heading: facing,
                        turn: 0.0,
                        ticks: aims,
                        chase: true,
                    },
                    tile: Some(CHASE_TILE),
                    kept,
                });
            }
            None
        });
    if let Some(found) = chase.filter(|found| best.is_none_or(|best| found.beats(&best))) {
        best = Some(found);
    }
    // Its drive from where it stands to `to`, its first waypoint, the leg at its MaxSpeed, with getting up to that
    // speed ([`Drive`]): the ticks, the heading it drives the leg with, and the ticks its stop at its way's end adds
    // where it stops there (`judged`). At rest: the turn to the leg, then the leg. Moving, its momentum is shed
    // whichever way it goes, once (module docs): along its motion, within half an eighth of the way its stop takes it,
    // it drives on from the speed it has, and stopping at its way's end, overshoots a leg shorter than its stop's
    // drift, its stop's ticks and the drift past the leg; any other way it stops first, its turn after its stop or
    // alongside it (`movement::Stop::turns_sliding`), then drives from rest from where its stop takes it. A base that
    // can't turn in place turns as it drives ([`headings`]): its drives are priced from where it stands, from the speed
    // it has.
    let moving = stop.ticks > 0 && turns_in_place;
    let setting_off = |to: Vec2| {
        let turned = |from: Vec2| {
            let leg = to - from;
            let heading = if leg == Vec2::ZERO {
                base.facing
            } else {
                math::vector_angle(leg)
            };
            let turn = math::wrap_angle(heading - base.facing).abs();
            (heading, if start_rate > 0.0 { turn / start_rate } else { 0.0 })
        };
        let (ticks, leg) = (stop.ticks as f32, to - base.pos);
        let drift = stop.drift.length();
        let along = drift > 0.0
            && leg != Vec2::ZERO
            && math::wrap_angle(math::vector_angle(leg) - math::vector_angle(stop.drift)).abs()
                <= std::f32::consts::FRAC_PI_8;
        if !moving || along {
            let (heading, turn) = turned(base.pos);
            let length = leg.length();
            let drive = length / speed + drives.going_on;
            let stops = if moving && length < drift {
                (ticks + (drift - length) / speed - drive).max(0.0)
            } else {
                drives.stop
            };
            return (turn + drive, heading, stops);
        }
        let rest = base.pos + stop.drift;
        let (heading, turn) = turned(rest);
        let stopped = if stop.turns_sliding {
            ticks.max(turn)
        } else {
            ticks + turn
        };
        (
            stopped + to.distance(rest) / speed + drives.from_rest,
            heading,
            drives.stop,
        )
    };
    // The way it is on, into the tile it stands on: the rest of its drive, from where it stands to the tile's centre
    // (the search's tiles are candidates only past its own).
    if kept_tile == Some(start_index) {
        let at = grid.center(start);
        let (drive, heading, stops) = setting_off(at);
        let found = leash
            .allows(at)
            .then(|| judged(at, heading, drive, stops, 0.0, Some(start_index)))
            .flatten();
        if let Some(found) = found.filter(|found| best.is_none_or(|best| found.beats(&best))) {
            best = Some(found);
        }
    }
    // The firing position at `tile`'s centre, arriving with `arrival` after a drive of `drive` ticks, its stop there
    // taking `stops` ticks more where it ends in a turn.
    let found = |tile: TilePos, index: u32, arrival: f32, drive: f32, stops: f32| {
        let at = grid.center(tile);
        leash
            .allows(at)
            .then(|| judged(at, arrival, drive, stops, 0.0, Some(index)))
            .flatten()
    };
    // The way it is on, priced as the mover drives it ([`Base::rest`]), for every base: the rest of its path at its
    // MaxSpeed, from the speed it has, and the stop at its end where it ends in a turn ([`Drive`]), arriving with its
    // last stretch's heading. Kept while its end is still a firing position, against the target where it will be when
    // the unit gets there (module docs); else the search's ways, to that tile too, are other ways.
    let rest = kept_tile.zip(base.rest);
    let on = rest.and_then(|(index, (length, heading))| {
        let drive = length / speed + drives.going_on;
        found(grid.tile(index), index, heading, drive, drives.stop)
    });
    let others = |tile: TilePos, index: u32, arrival: f32, drive: f32, stops: f32| {
        found(tile, index, arrival, drive, stops).map(|other| Candidate {
            kept: other.kept && rest.is_none(),
            ..other
        })
    };
    let kept_tile = kept_tile.filter(|_| rest.is_none());
    if !turns_in_place {
        if let Some(on) = on {
            let kept = best.filter(|best| best.beats(&on)).unwrap_or(on);
            return (Some(kept.way()), 0);
        }
        let radius = speed / turn_rate_driving(&base.moves_by);
        return headings(
            grid,
            (start, base.pos),
            base.facing,
            radius,
            (per_cost, drives.going_on),
            within,
            kept_tile,
            best,
            |tile, index, arrival, drive| others(tile, index, arrival, drive, drives.stop),
        );
    }
    if let Some(on) = on.filter(|on| best.is_none_or(|best| on.beats(&best))) {
        best = Some(on);
    }
    let tiles = (grid.width() * grid.height()) as usize;
    let (mut state, mut cost, mut parent) = (vec![UNSEEN; tiles], vec![0_u32; tiles], vec![0_u32; tiles]);
    let mut heap = BinaryHeap::new();
    state[start_index as usize] = OPEN;
    heap.push(Reverse((0_u32, start_index)));
    let mut expanded = 0;
    while let Some(Reverse((g, index))) = heap.pop() {
        let i = index as usize;
        // A stale entry: the tile was expanded already, or reached again at a lower cost.
        if state[i] == CLOSED || g != cost[i] {
            continue;
        }
        let drive = g as f32 * per_cost;
        // The tile of the way it is on, not expanded yet, may still win by up to `KEEP_TICKS` more.
        let slack = if kept_tile.is_some_and(|kept| state[kept as usize] != CLOSED) {
            KEEP_TICKS
        } else {
            0.0
        };
        if best.is_some_and(|best| drive > best.plan.ticks + slack) {
            break;
        }
        state[i] = CLOSED;
        expanded += 1;
        let tile = grid.tile(index);
        if index != start_index {
            let at = grid.center(tile);
            // A first step's heading is the one it drives from where it stands, and its stop the one from there.
            let (arrival, stops) = if parent[i] == start_index {
                let (_, heading, stops) = setting_off(at);
                (heading, stops)
            } else {
                (math::vector_angle(at - grid.center(grid.tile(parent[i]))), drives.stop)
            };
            let found = others(tile, index, arrival, drive, stops);
            if let Some(found) = found.filter(|found| best.is_none_or(|best| found.beats(&best))) {
                best = Some(found);
            }
        }
        let mut free = [false; 4];
        for (n, &(dx, dy, orthogonal)) in NEIGHBOURS.iter().enumerate() {
            let next = TilePos::new(tile.x + dx, tile.y + dy);
            let Some(j) = grid.index(next).filter(|_| !grid.is_blocked(next)) else {
                continue;
            };
            let step_cost = if n < 4 {
                free[n] = true;
                step
            } else if free[orthogonal[0]] && free[orthogonal[1]] {
                diagonal
            } else {
                // No corner cutting, as `nav::Search`.
                continue;
            };
            // A first step goes from where it stands, not its tile's centre: its turn, its drive and a moving start
            // all measured from there (`setting_off`).
            let next_g = if index != start_index {
                g + step_cost
            } else {
                (setting_off(grid.center(next)).0 / per_cost).round() as u32
            };
            let j = j as usize;
            // Past the bound: never reached, so a band out of reach costs the tiles within it, not the map.
            if next_g as f32 * per_cost > within || state[j] == CLOSED || (state[j] == OPEN && next_g >= cost[j]) {
                continue;
            }
            (state[j], cost[j], parent[j]) = (OPEN, next_g, index);
            heap.push(Reverse((next_g, j as u32)));
        }
    }
    (best.map(Candidate::way), expanded)
}

/// The eighth of a turn from east each of `NEIGHBOURS`' steps heads at, angles growing as `math::vector_angle`'s do.
const EIGHTHS: [u32; 8] = [0, 2, 4, 6, 1, 3, 5, 7];

/// The quanta of turn in an eighth of a turn, as [`headings`] counts the turn a step earns and a node carries.
const QUANTA: u32 = 8;

/// The most turn a node of [`headings`] carries, quanta: half an eighth (module docs).
const MAX_CARRIED: u32 = QUANTA / 2;

/// [`search`]'s search for a base that can't turn in place (module docs): Dijkstra over a tile, a heading and the turn
/// it carries, from `start`, the unit's tile and where in it the unit stands, facing `facing`, on a turning radius of
/// `radius`, su, at `per_cost` ticks per unit of path cost, its drive taking `setting` ticks more than its length at
/// that rate ([`Drive`]: getting up to speed from the speed it has), at most `within` ticks.
/// `found` is the firing position at a tile (and its index) it arrives at with a heading after a drive, ticks, if that
/// is one; `best` the best before the search, `kept_tile` the tile of the way the unit is on. The best, with its way's
/// tiles, and the nodes expanded.
#[expect(
    clippy::too_many_arguments,
    reason = "the unit, its turning radius, the bounds it plans within and what it found before"
)]
fn headings(
    grid: &NavGrid,
    (start, from): (TilePos, Vec2),
    facing: f32,
    radius: f32,
    (per_cost, setting): (f32, f32),
    within: f32,
    kept_tile: Option<u32>,
    mut best: Option<Candidate>,
    found: impl Fn(TilePos, u32, f32, f32) -> Option<Candidate>,
) -> (Option<Way>, u32) {
    let (step, diagonal) = (rules().tuning.paths.step_cost, rules().tuning.paths.diagonal_cost);
    // The turn a step earns, its length over the radius, in whole quanta, rounded down (a U-turn's at most): an
    // orthogonal step's and a diagonal one's. Rounding each step's down is rounding the turn carried down, as it is
    // whole quanta.
    let quantum = std::f32::consts::FRAC_PI_4 / QUANTA as f32;
    let earns = |length: f32| (length / radius / quantum).min((4 * QUANTA) as f32) as u32;
    let earned = [earns(SU_PER_GU), earns(SU_PER_GU * diagonal as f32 / step as f32)];
    // The values of the turn carried a node tells apart.
    let levels = MAX_CARRIED + 1;
    // The tiles within its bound: a step goes a tile at most each way, for an orthogonal step's cost at least.
    let reach = (within / (per_cost * step as f32)).min((grid.width() + grid.height()) as f32) as i32;
    let (x0, y0) = ((start.x - reach).max(0), (start.y - reach).max(0));
    let (x1, y1) = (
        (start.x + reach).min(grid.width() as i32 - 1),
        (start.y + reach).min(grid.height() as i32 - 1),
    );
    let span = (x1 - x0 + 1) as u32;
    let per_tile = 8 * levels;
    let node = |tile: TilePos, eighth: u32, carried: u32| {
        (((tile.y - y0) as u32 * span + (tile.x - x0) as u32) * 8 + eighth) * levels + carried
    };
    let tile_of = |node: u32| {
        let at = node / per_tile;
        TilePos::new(x0 + (at % span) as i32, y0 + (at / span) as i32)
    };
    let mut angle = [0.0; 8];
    for (n, &(dx, dy, _)) in NEIGHBOURS.iter().enumerate() {
        angle[EIGHTHS[n] as usize] = math::vector_angle(Vec2::new(dx as f32, dy as f32));
    }
    let eighth_of =
        |heading: f32| ((math::wrap_angle(heading) / std::f32::consts::FRAC_PI_4).round() as i32).rem_euclid(8) as u32;
    // A first step, from where the unit stands to `next`, its tile's neighbour, as the mover drives it ([`first_step`],
    // passing within half a tile of that neighbour's centre): its length, its turn and the heading it comes with.
    let first = |next: TilePos| {
        first_step(from, facing, grid.center(next), radius, SU_PER_GU / 2.0)
            .map(|(length, turn, _)| (length, turn.abs(), math::wrap_angle(facing + turn)))
    };

    let nodes = (span * (y1 - y0 + 1) as u32 * per_tile) as usize;
    let (mut cost, mut parent, mut closed) = (vec![u32::MAX; nodes], vec![0_u32; nodes], vec![false; nodes]);
    let start_node = node(start, eighth_of(facing), 0);
    cost[start_node as usize] = 0;
    let mut heap = BinaryHeap::new();
    heap.push(Reverse((0_u32, start_node)));
    let (mut expanded, mut best_node, mut kept_found) = (0, None, false);
    while let Some(Reverse((g, at))) = heap.pop() {
        let i = at as usize;
        // A stale entry: the node was expanded already, or reached again at a lower cost.
        if closed[i] || g != cost[i] {
            continue;
        }
        let drive = g as f32 * per_cost;
        // The tile of the way it is on, no candidate there yet, may still win by up to `KEEP_TICKS` more.
        let slack = if kept_tile.is_some() && !kept_found {
            KEEP_TICKS
        } else {
            0.0
        };
        if best.is_some_and(|best| drive > best.plan.ticks + slack) {
            break;
        }
        closed[i] = true;
        expanded += 1;
        let tile = tile_of(at);
        let (eighth, carried) = ((at / levels) % 8, at % levels);
        // A first step's heading is the one it comes with from where the unit stands.
        if at != start_node
            && let Some(index) = grid.index(tile)
            && let arrival = if parent[i] == start_node {
                first(tile).map_or(angle[eighth as usize], |(_, _, heading)| heading)
            } else {
                angle[eighth as usize]
            }
            && let Some(here) = found(tile, index, arrival, drive)
        {
            kept_found |= here.kept;
            if best.is_none_or(|best| here.beats(&best)) {
                (best, best_node) = (Some(here), Some(at));
            }
        }
        let mut free = [false; 4];
        for (n, &(dx, dy, orthogonal)) in NEIGHBOURS.iter().enumerate() {
            let next = TilePos::new(tile.x + dx, tile.y + dy);
            if next.x < x0 || next.x > x1 || next.y < y0 || next.y > y1 || grid.is_blocked(next) {
                continue;
            }
            let step_cost = if n < 4 {
                free[n] = true;
                step
            } else if free[orthogonal[0]] && free[orthogonal[1]] {
                diagonal
            } else {
                // No corner cutting, as `nav::Search`.
                continue;
            };
            // The turn it must make, quanta, the turn it may make (what it carries and what the step earns; it carries
            // the rest on), the heading it comes with and the step's cost. A first step, from where the unit stands
            // (`first_step`), heads either eighth beside the heading it comes with, the turn from that heading to the
            // eighth charged on top (module docs); the nearer, where the step earns too little for that, carrying none,
            // the step's own turn made whatever it earns, as it is driven; none to a neighbour whose centre the mover
            // would circle. Its cost carries the way's `setting`, once for the way.
            let options = if at == start_node {
                let Some((length, least, heading)) = first(next) else {
                    continue;
                };
                let (may, nearest) = (earns(length), eighth_of(heading));
                let cost = (length / SU_PER_GU * step as f32 + setting / per_cost).round() as u32;
                let below = (math::wrap_angle(heading) / std::f32::consts::FRAC_PI_4).floor() as i32;
                [below, below + 1].map(|e| {
                    let eighth = e.rem_euclid(8) as u32;
                    let off = math::wrap_angle(angle[eighth as usize] - heading).abs();
                    let turn = ((least + off) / quantum).ceil() as u32;
                    if eighth == nearest {
                        let may = may.max((least / quantum).ceil() as u32);
                        Some((turn.min(may), may, eighth, cost))
                    } else {
                        Some((turn, may, eighth, cost))
                    }
                })
            } else {
                let heading = EIGHTHS[n];
                let turn = (heading + 8 - eighth) % 8;
                let may = carried + earned[usize::from(n >= 4)];
                [Some((turn.min(8 - turn) * QUANTA, may, heading, step_cost)), None]
            };
            for (turn, may, heading, step_cost) in options.into_iter().flatten() {
                if turn > may {
                    continue;
                }
                let (j, next_g) = (node(next, heading, (may - turn).min(MAX_CARRIED)), g + step_cost);
                // Past the bound: never reached.
                if next_g as f32 * per_cost > within || closed[j as usize] || next_g >= cost[j as usize] {
                    continue;
                }
                (cost[j as usize], parent[j as usize]) = (next_g, at);
                heap.push(Reverse((next_g, j)));
            }
        }
    }
    let mut tiles = Vec::new();
    if let Some(mut at) = best_node {
        tiles.push(tile_of(at));
        while at != start_node {
            at = parent[at as usize];
            tiles.push(tile_of(at));
        }
        tiles.reverse();
    }
    // Where its first step passes the tile after its own, as it was priced, where the way goes on past that tile.
    let passes = (tiles.len() > 2)
        .then(|| first_step(from, facing, grid.center(tiles[1]), radius, SU_PER_GU / 2.0))
        .flatten()
        .map(|(_, _, point)| point);
    (
        best.map(|best| Way {
            plan: best.plan,
            tiles,
            first: passes,
        }),
        expanded,
    )
}

/// A first step of a base that can't turn in place ([`headings`]) as the mover drives one to a waypoint it is handed
/// (`movement::follow`): from `from`, facing `facing`, an arc at full lock on `radius` toward the side `centre` lies
/// on, then straight on, until it passes within `slack` of `centre`; straight on from the start where `centre` lies
/// ahead within `slack` across. Its length, su, its turn, radians (signed as angles grow, less than a full turn), and
/// the point it passes `centre` at, nearest it; `None` where `centre` lies deeper than `slack` inside its turning
/// circle, which the mover would circle.
fn first_step(from: Vec2, facing: f32, centre: Vec2, radius: f32, slack: f32) -> Option<(f32, f32, Vec2)> {
    let ahead = math::facing_vector(facing);
    let leg = centre - from;
    let (along, across) = (leg.dot(ahead), ahead.perp_dot(leg));
    if along > 0.0 && across.abs() <= slack {
        return Some((along, 0.0, from + ahead * along));
    }
    // Turned to the side `centre` lies on, the turning circle's centre at (0, radius): `centre`'s angle and distance
    // from it, ψ and d. The straight leaves the circle where it passes `centre` at `slack` on the circle's side:
    // the turn ψ + asin((radius - slack) / d), the straight's length the root.
    let side = if across < 0.0 { -1.0 } else { 1.0 };
    let (x, y) = (along, across.abs() - radius);
    let (distance, inner) = (math::sqrt(x * x + y * y), radius - slack);
    if distance < inner {
        return None;
    }
    let turn = (math::atan2(y, x) + math::asin(inner / distance)).rem_euclid(std::f32::consts::TAU);
    let straight = math::sqrt((distance * distance - inner * inner).max(0.0));
    let heading = math::facing_vector(facing + side * turn);
    Some((
        radius * turn + straight,
        side * turn,
        centre - heading.perp() * (side * slack),
    ))
}

/// The rate a base that can't turn in place turns at as it drives, radians a tick: its MaxSpeed over its
/// MinimumTurnRadius (`systems/units.md > FixedTurnRadiusMovement`), a Glider's over the radius it turns on at that
/// speed (`systems/units.md > GliderMovement`, as `movement::glider` turns it); 0 for any other.
fn turn_rate_driving(movement: &MovementAttrs) -> f32 {
    match *movement {
        MovementAttrs::FixedTurnRadius {
            minimum_turn_radius,
            forward_max_speed,
            ..
        } => forward_max_speed / minimum_turn_radius,
        MovementAttrs::Glider {
            max_speed,
            max_centripetal_acceleration,
            ..
        } => max_centripetal_acceleration / max_speed,
        _ => 0.0,
    }
}

#[cfg(test)]
mod tests;
