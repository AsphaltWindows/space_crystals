//! The scratch of phase 5d (`docs/movement.md > 3`) and the bodies it is built from: every unit as the others see it
//! this tick ([`Body`], [`body_of`]), the objects the units head for ([`Chased`]), the collision layers, the turn
//! budget phase 5e reads ([`Turns`]) and the tick's crushes. Rebuilt from the objects every tick by
//! `super::step`.

use glam::Vec2;

use super::space::{self, Body, Layer};
use super::{air, collide, crush, stuck, yielding};
use crate::augmentation::Research;
use crate::defs::{Domain, MovementAttrs, MovementModel, UnitDef};
use crate::ids::{ObjectId, PlayerId};
use crate::mover::{MoveGoal, MoveStatus, Mover, PathState};
use crate::object::Object;
use crate::orders::gather;
use crate::production::ExitDoor;
use crate::shape::Shape;

/// The work of one movement phase: output for tests and the perf overlay, never part of the state or its hash
/// (`docs/movement.md > 4`).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct MoveCounters {
    /// Units with a goal and a path that the step moved, or tried to.
    pub steered: u32,
    /// What the deviation checks of this tick's phase 5c, before this step, did (`paths::checks::deviation_check`).
    pub deviations: Deviations,
    /// The turns of their paths that wheeled and tracked units tried in this step (`movement::turns`).
    pub turn_waypoints: TurnWaypoints,
    /// The manoeuvres the tight-spot checks of tracked units' plans searched for in this step
    /// (`movement::tracked::tight`).
    pub tight_spots: TightSpots,
    /// The turns of tracked units cut short by the tiles or a unit in this step, each pushed clear or stopped at
    /// contact (`World::push_clear_turn`; `systems/units.md > UnitCollision > Collision Response (Un-sticking)`).
    pub blocked_turns: u32,
    /// Box sweeps against the units of a layer.
    pub unit_sweeps: u32,
    /// Box-against-box tests inside those sweeps.
    pub pair_tests: u32,
    /// Box sweeps against the tiles.
    pub tile_sweeps: u32,
    /// (G) Oncoming units looked at by lane seeking (`collide::World::lane`).
    pub lane_tests: u32,
}

/// The units that strayed from their route in one tick's phase 5c (`paths::checks::deviation_check`;
/// `docs/movement.md > 5.6`), by movement model, in the order of [`MOVEMENT_MODELS`].
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Deviations {
    /// Those more than `Movement::deviation_repath_gu` off their route, which planned a new path.
    pub repaths_far: [u32; MOVEMENT_MODELS.len()],
    /// Those within it with no way back to their rejoin point close by, or past a rejoin point they passed over with
    /// terrain or a structure across the line to their next waypoint, which planned a new path.
    pub repaths_line_cut: [u32; MOVEMENT_MODELS.len()],
    /// Those that rejoined their route further along it, with no new path.
    pub rejoins: [u32; MOVEMENT_MODELS.len()],
}

impl Deviations {
    /// The new paths, of every movement model and for either cause.
    pub fn repaths(&self) -> u32 {
        self.repaths_far.iter().chain(&self.repaths_line_cut).sum()
    }
}

/// What became of the turns of their paths that wheeled and tracked units tried in one tick's step (`movement::turns`;
/// `systems/controls/command_behaviors.md > MovingToLocation > Algorithm`, step 4), by movement model, in the order of
/// [`MOVEMENT_MODELS`].
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct TurnWaypoints {
    /// Turns at corners given waypoints along their arc where the unit first tried them: a wheeled unit's
    /// `Wheeled::turn_in` before the corner, a tracked unit's at it.
    pub begun: [u32; MOVEMENT_MODELS.len()],
    /// Turns at corners given waypoints from a later point along the leg, their arc from the first point blocked.
    pub later: [u32; MOVEMENT_MODELS.len()],
    /// Turns at corners with no clear arc from any point up to the corner: the corner stays as it is.
    pub blocked: [u32; MOVEMENT_MODELS.len()],
    /// Turns from the way the unit faces onto a leg handed it, given waypoints along their arc.
    pub first: [u32; MOVEMENT_MODELS.len()],
    /// Turns from the way the unit faces onto a leg its steering cut short, from where it stands to a waypoint past
    /// others (`paths::checks::staggered_check`, or past those inside a wheeled unit's turning circle as it sets off,
    /// `movement::follow`), given waypoints along their arc: no leg handed it (`movement::turns::handed`).
    pub cut: [u32; MOVEMENT_MODELS.len()],
    /// Turns onto a leg that begins pressed against terrain or a structure, given the waypoints of a creep round it
    /// before those of the rest of the turn (`movement::creep`).
    pub creep: [u32; MOVEMENT_MODELS.len()],
}

/// The manoeuvre searches of one step's tight-spot checks (`movement::tracked::tight`): of corners whose arc and spin
/// don't fit, and of turns onto a leg from rest whose spin doesn't fit.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct TightSpots {
    /// The searches made.
    pub searched: u32,
    /// Those that found a manoeuvre.
    pub found: u32,
    /// The most poses one of them tried, within `tight::NODE_BUDGET`.
    pub most_nodes: u32,
}

impl TightSpots {
    /// Counts a search that tried `nodes` poses, and found a manoeuvre if `found`.
    pub(super) fn count(&mut self, found: bool, nodes: u32) {
        self.searched += 1;
        self.found += u32::from(found);
        self.most_nodes = self.most_nodes.max(nodes);
    }
}

/// The movement models in the order of [`Deviations`]: each at its index as a number.
pub const MOVEMENT_MODELS: [MovementModel; 6] = [
    MovementModel::TurnRate,
    MovementModel::Stride,
    MovementModel::FixedTurnRadius,
    MovementModel::SpeedTurnRadius,
    MovementModel::Drag,
    MovementModel::Glider,
];

/// The collision layers with hard collision (`docs/movement.md > 6.1`): the ground's alone. Air units have none:
/// they collide with nothing, and keep apart softly after the moves ([`air`]). Underground units have none either
/// (`Domain::hard_collision`; `systems/units.md > UnitCollision > Underground Collision`): they pass through each other
/// and through every surface object, their tiles their grid's alone (`NavClass::Underground`).
pub(super) const LAYERS: usize = 1;

pub(super) fn layer_of(domain: Domain) -> Option<usize> {
    match domain {
        Domain::Ground => Some(0),
        Domain::Underground | Domain::Air => None,
    }
}

/// The layer unit `o`, of type `unit`, is an obstacle in for the others: its type's Domain's ([`layer_of`]), but the
/// ground's for an aircraft down on open ground (`landing::blocks_ground`;
/// `systems/mechanics/aircraft_landing.md > Landed aircraft (every archetype)`), and for an underground unit while it
/// surfaces, its spot reserved (`underground::reserves`). Its own moves keep its type's layer.
pub(super) fn obstacle_layer(o: &Object, unit: &UnitDef) -> Option<usize> {
    if crate::landing::blocks_ground(o) || crate::underground::reserves(o) {
        return layer_of(Domain::Ground);
    }
    layer_of(unit.domain())
}

/// The object a unit heads for (`MoveGoal::Object`), as phase 5d finds it this tick.
#[derive(Copy, Clone, Debug)]
pub(crate) struct Chased {
    pub id: ObjectId,
    /// Its centre: what paths to it are planned to (`Mover::planned_target`).
    pub pos: Vec2,
    /// Reach and the occupied-target rule are measured to its edge.
    pub shape: Shape,
    /// Its displacement in its last move (`Mover::velocity`); zero for an object without a mover.
    pub velocity: Vec2,
    /// Whether it is in the air (`combat::object_domain`): not an aircraft down on its slot or spot.
    pub airborne: bool,
}

/// (G) The one turn budget of a tick (`docs/movement.md > 6.3`): a unit turns at most its [`turn_rate`] per tick in
/// all. Phase 5d notes here the angle it turned each unit, and phase 5e's Aiming turns a unit only by what is left
/// of the budget (`combat::step`). By ascending id; a unit that didn't turn isn't listed, nor one whose model
/// turns it by its speed ([`turn_rate`] 0: a Glider, a FixedTurnRadiusMovement unit), which has no budget to spend.
/// Listed, it would leave its aim a negative budget, which `math::turn_toward` spends as a positive one: the aim of a
/// base would turn it in place by as much again.
///
/// Transient, not state: 5d writes it afresh and 5e reads it within the same tick, so it never outlives the tick. A
/// save between two ticks has none of it to keep, and the state hash nothing to cover: it follows from the state the
/// tick began with and the tick's inputs, which the hash and the replay already fix.
#[derive(Debug, Default)]
pub(crate) struct Turns(pub(super) Vec<(ObjectId, f32)>);

impl Turns {
    /// The angle phase 5d turned unit `id` in this tick, radians.
    pub(crate) fn angle(&self, id: ObjectId) -> f32 {
        self.0
            .binary_search_by_key(&id, |&(id, _)| id)
            .map_or(0.0, |i| self.0[i].1)
    }
}

/// The scratch of phase 5d (`docs/movement.md > 3`): rebuilt from the objects every tick. Kept between ticks only
/// to reuse its allocations, except [`Turns`], which phase 5e of the same tick reads.
#[derive(Debug, Default)]
pub(crate) struct Scratch {
    /// Every unit, in id order.
    pub(super) bodies: Vec<Body>,
    /// For each of `bodies`: the object it heads for, if its goal is one that exists.
    pub(super) chased: Vec<Option<Chased>>,
    /// For each of `bodies`: the exit doorway it is still in.
    pub(super) doors: Vec<Option<ExitDoor>>,
    /// For each of `bodies`: the target its attack engages (`AttackState::target`), for queueing behind attackers
    /// (`stuck`).
    pub(super) engaged: Vec<Option<ObjectId>>,
    pub(super) layers: [Layer; LAYERS],
    /// Units in the way of the unit being moved.
    pub(super) touched: Vec<usize>,
    /// The lanes of the oncoming units ahead of the unit being moved (`collide::World::lane`).
    pub(super) lanes: Vec<collide::Lane>,
    /// The sidesteps asked of idle units this tick (`yielding`), applied when every unit has moved.
    pub(super) requests: Vec<yielding::Request>,
    /// The footprints of the lowered pop-up turrets that want to rise and have a unit over them
    /// (`popup::is_blocked`), each with its owner: their owners' idle units there are asked to step off
    /// (`yielding::make_way`).
    pub(super) rising: Vec<(Option<PlayerId>, Vec2, Vec2)>,
    /// The angle each unit turned in this tick's phase 5d, for 5e.
    pub(super) turns: Turns,
    pub(super) counters: MoveCounters,
    /// The air units' separation ([`air`]).
    pub(super) air: air::Scratch,
    /// This tick's crushes, in the order they came ([`crush`]).
    pub(super) crushed: Vec<crush::Crush>,
}

impl Scratch {
    pub(crate) fn counters(&self) -> MoveCounters {
        self.counters
    }

    /// What the deviation checks of this tick's phase 5c, which runs before the step (`paths::serve`), did
    /// ([`MoveCounters::deviations`]).
    pub(crate) fn note_deviations(&mut self, deviations: Deviations) {
        self.counters.deviations = deviations;
    }

    pub(crate) fn turns(&self) -> &Turns {
        &self.turns
    }
}

/// `Body::heading`: the way to the unit's steering waypoint, if it has a path to follow.
fn heading_of(pos: Vec2, mover: &Mover) -> Vec2 {
    if mover.goal == MoveGoal::None || mover.path_state != PathState::Ready {
        return Vec2::ZERO;
    }
    let target = mover.path.get(usize::from(mover.next));
    target.map_or(Vec2::ZERO, |&target| target - pos)
}

/// How unit `o`'s Silhouette, of half extents `half`, lies if it turns with the facing
/// (`defs::ObjectDef::silhouette_turns`): along its facing. `None` for a square one.
pub(super) fn oriented_of(o: &Object, half: Vec2) -> Option<space::Oriented> {
    (o.def().silhouette_turns()).then(|| space::Oriented::of(o.def(), half, o.facing))
}

/// A unit as the others see it this tick; `movement`, its movement numbers (`Object::movement`); `half`, half its
/// Silhouette. One that turns with the facing lies along it ([`oriented_of`]), its box the bounding box of
/// that. One in stasis (`crate::stasis`) or disabled (`crate::disable`) is an idle vehicle that doesn't yield,
/// whatever its mover keeps for afterwards: it stands, on no way, and no crusher goes through it.
pub(super) fn body_of(o: &Object, mover: &Mover, movement: &MovementAttrs, half: Vec2) -> Body {
    let frozen = crate::stasis::holds(o) || crate::disabled::holds(o);
    // Also while it waits for a path: a unit that just planned again is still on its way.
    let on_its_way = mover.goal != MoveGoal::None && !frozen;
    let oriented = oriented_of(o, half);
    Body {
        id: o.id,
        owner: o.owner,
        // A unit driving into or out of the ground stands on its drive's surface end (`underground::surface_pos`).
        pos: crate::underground::surface_pos(o),
        half: oriented.map_or(half, |oriented| oriented.bound_half()),
        oriented,
        radius: o.def().radius(),
        velocity: if frozen { Vec2::ZERO } else { mover.velocity },
        heading: if frozen { Vec2::ZERO } else { heading_of(o.pos, mover) },
        stationary: frozen || mover.is_stationary(),
        progress: on_its_way.then_some(mover.last_progress),
        arrived_with: mover.group.filter(|_| mover.status == MoveStatus::Arrived && !frozen),
        yields: yielding::can_yield(o, mover, movement),
        gathers: gather::on_gather_job(o),
        leads: stuck::leads(mover) && !frozen,
        leg_began: stuck::leg_began(mover),
        moved: mover.last_progress,
        // Set for the unit's own turn alone (`super::crush::drives`).
        crushes: false,
        crushable: !frozen && o.def().unit.as_ref().is_some_and(|unit| unit.base_def().crushable),
    }
}

/// A unit that takes part in movement: its definition, its movement numbers as its Augmentations make them
/// at its owner's levels in `research` (`Object::movement_ref`: its kind's own, or made in `slot`), and its half
/// extents.
pub(super) fn unit_of<'a>(
    o: &Object,
    research: Research,
    slot: &'a mut Option<MovementAttrs>,
) -> Option<(&'static UnitDef, &'a MovementAttrs, Vec2)> {
    let def = o.kind.def();
    o.mover.as_ref()?;
    Some((def.unit.as_ref()?, o.movement_ref(research, slot)?, def.half_extents()?))
}
