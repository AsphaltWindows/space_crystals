//! DragMovement in a game (`systems/units.md > DragMovement`, `> HoverVehicle`, `> UnitCollision > Collision Response
//! (Un-sticking)`): the Drone's speed curve and its equilibrium, braking and exact arrival, a Stop in full flight,
//! Rugged terrain at half speed, a wall met at speed, arrival within reach of a patch, a save in full flight, and the
//! amended invariants I5 and I7 from their wrong side. The model's numbers alone are `movement/drag/tests.rs`.
//! `TestSim` checks the invariants after every tick.
//!
//! One test binary:
//! - `flight`: the speed curve, its top speed within 1.25 s, braking and exact arrival, turning on the
//!   move, a Stop in full flight and its drift, and arrival within reach of a patch;
//! - `terrain`: Rugged terrain at half speed, a wall met at speed, and a wall the Drone only touches;
//! - `momentum`: the momentum as state: a save in full flight, the amended I5 and I7 from their wrong side, and a
//!   teleport;
//! - `machines`: the Robo Portal's three machines: the Drone's start, the Observer's pace and turn beside it, and the
//!   Transporter's speed, turn and drift.

mod flight;
mod machines;
mod momentum;
mod terrain;

use sc_sim::mover::Locomotion;
use sc_sim::orders::state::{Behaviour, GatherPhase};
use sc_sim::testing::invariants::Invariants;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    MoveGoal, MoveStatus, ObjectId, ObjectKind, OrderKind, PlayerId, Sim, SpawnAt, Target, TickInputs, TilePos, Vec2,
};

const P1: PlayerId = PlayerId(1);
const DRONE: ObjectKind = ObjectKind::Drone;
/// How far the Drone reaches from its centre along an axis while it faces along one: its diamond's corner, half the
/// diagonal of its 36 su square (`factions/colonists/units/drone.md > Silhouette`).
const HALF: f32 = sc_sim::Footprint::diamond_half(36.0);
/// `factions/colonists/units/drone.md`: the equilibrium of its thrust and drag, space units per tick (192 su/s).
const TOP: f32 = 6.0;
/// Its scheme from rest (`movement::drag`): what a tick's drag leaves of the velocity, the frame's `1 − DragRatio`
/// (0.85 at 16 frames a second) to the power of 16 / 32, and its whole thrust along its facing, ForwardAcceleration +
/// OmniDirectionalAcceleration scaled so that thrust and drag balance at `TOP`: `TOP × (1 − KEEP)`.
const KEEP: f32 = 0.921_954_45;
const THRUST: f32 = 0.468_273_3;
/// The documented bounds of `movement::drag` (`movement/drag.rs` module docs): from top speed the Drone stops within
/// this many space units and ticks when it is stopped…
const STOPS_WITHIN: f32 = 42.0;
const STOPS_IN: u32 = 19;
/// … and on its way to a goal, where it plans with a reserve, from the step in which it begins to brake: that
/// step, of at most 6, and the 42 su it stops in.
const ARRIVES_WITHIN: f32 = 48.0;
const ARRIVES_IN: u32 = 22;
/// A Drone stopped at top speed comes to rest 65.x su on, after 30 ticks of braking, with two thirds of the thrust and
/// drag (`movement/drag/tests.rs` works it out: 65 to 66 su).
const WEAKER_DRONE_STOPS: (f32, u32) = (65.0, 30);

fn flat(w: usize, h: usize) -> ScenarioBuilder {
    ScenarioBuilder::new(&vec![".".repeat(w); h].join("\n"))
}

fn centre(x: i32, y: i32) -> Vec2 {
    TilePos::new(x, y).center()
}

fn move_to(t: &mut TestSim, tick: u32, to: Vec2) {
    t.order_at(tick, P1, &[ObjectId(1)], OrderKind::Move(Target::Point(to)), false);
}

/// Steps once and returns the Drone's displacement.
fn step(t: &mut TestSim) -> Vec2 {
    let from = t.pos(1);
    t.step().pos(1) - from
}
