//! What the movement step holds of a unit: [`Body`], and how its Silhouette lies if it turns with its facing
//! ([`Oriented`]) — `docs/movement.md > 6.1`, `docs/movement.md > 3`. The two types alone, split out of `super`; their
//! code is in `super`, with the grid's and the geometry's.

use glam::Vec2;

use crate::ids::{ObjectId, PlayerId};
use crate::units::Tick;

/// A unit as the collision step sees it: a copy, so the step needs no second borrow of the object map
/// (`docs/movement.md > 4`). Units already moved this tick are listed at their new position, the rest at their old
/// one.
#[derive(Copy, Clone, Debug)]
pub(crate) struct Body {
    pub id: ObjectId,
    /// For friendly yielding (`super::yielding`) and the exceptions of [`blocks`](super::blocks) (crushing spares own and allied
    /// units).
    pub owner: Option<PlayerId>,
    pub pos: Vec2,
    /// The half extents of its box: half its Silhouette, or for one that turns with its facing
    /// ([`Body::oriented`]) of the bounding box of the turned Silhouette (`Oriented::bound_half`); a round one's
    /// radius, both ways.
    pub half: Vec2,
    /// For a unit whose Silhouette turns with its facing (`defs::ObjectDef::silhouette_turns`): how it lies, a
    /// rectangle or a polygon. `None` for a square one, whose shape is its box, `half`, and for a round one.
    pub oriented: Option<Oriented>,
    /// For a round unit (`defs::ObjectDef::radius`): its radius. Its shape is that circle, the same at every facing
    /// (`systems/units.md > UnitCollision > Silhouette Rotation`), and `half` is the square around it.
    pub radius: Option<f32>,
    /// Its latest displacement: this tick's if it already moved, else last tick's.
    pub velocity: Vec2,
    /// (G) Where it is heading: the vector from it to its steering waypoint (any length), zero for a unit without
    /// a goal or waiting for its path. Unlike `velocity` it doesn't turn with a step around a blocker, so it tells
    /// an oncoming unit from one that only steps aside (`super::collide::World::lane`, [`Body::heads_against`]).
    pub heading: Vec2,
    /// `Mover::is_stationary`.
    pub stationary: bool,
    /// For a unit on its way (it has a goal): the tick of its latest progress, `Mover::last_progress`. Units
    /// waiting behind it share it (`docs/movement.md > 6.5`).
    pub progress: Option<Tick>,
    /// For a unit whose latest move ended `Arrived`: that move's order group (`Mover::group`).
    pub arrived_with: Option<u32>,
    /// Whether it steps aside for a blocked unit of its owner.
    pub yields: bool,
    /// Whether it is a Drone on a Gather job: two such bodies don't collide ([`blocks`](super::blocks)).
    pub gathers: bool,
    /// Whether those waiting behind it share its `progress` (`super::stuck::leads`): it has got on since
    /// its leg began.
    pub leads: bool,
    /// The tick its leg began, while it has made no counted repath on it (`super::stuck::leg_began`): those waiting
    /// behind it share its `progress` only if their own legs began no later.
    pub leg_began: Option<Tick>,
    /// `Mover::last_progress`, whether or not the unit is on its way: for one that stands, about when it
    /// got there (its last leg's latest progress, or the tick that leg began). A unit queueing behind it reads
    /// from it whether it came to stand in its way since its last attempt at a way round (`super::stuck`).
    pub moved: Tick,
    /// Whether its move this tick crushes (`super::crush::drives`): set on the moving unit's own body for its
    /// turn alone, false on every other body, as [`blocks`](super::blocks) reads only the mover's.
    pub crushes: bool,
    /// `UnitBaseDef::crushable`: a crusher's move goes through it if it is an enemy's ([`blocks`](super::blocks)).
    pub crushable: bool,
}

/// How a Silhouette that turns with its unit's facing lies (`systems/units.md > UnitCollision > Silhouette
/// Rotation`): its length along the facing. A rectangle, or a polygon (`outline`) within that rectangle.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(crate) struct Oriented {
    /// Half its length and half its width (`defs::ObjectDef::half_extents`): a polygon's box in its own frame.
    pub half: Vec2,
    /// A polygon Silhouette's vertices in its own frame (`defs::ObjectDef::outline`), which it collides as
    /// (`shape::Shape::polygon`); `None` for a rectangle.
    pub outline: Option<&'static [Vec2]>,
    /// The facing it lies at, radians.
    pub facing: f32,
    /// That facing as a unit vector (`math::facing_vector`): the direction of its length.
    pub axis: Vec2,
    /// Whether it is a square that goes corner first, a diamond (`defs::ObjectDef::corner_first`): it has no length
    /// to keep off its heading, and it goes round a standing unit on the side it is on across its move, as a round
    /// body does (`collide::contact`).
    pub corner_first: bool,
}
