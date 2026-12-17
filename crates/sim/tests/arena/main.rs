//! The Arena part of a scenario (`core/arena.md > Setup`, `core/arena.md > Vision and energy`): its types and files,
//! the start it gives, what validation says of it, and which structures may be placed.

use sc_sim::scenario::arena;
use sc_sim::testing::TestSim;
use sc_sim::{
    ArenaObject, ArenaSide, ArenaStart, Faction, Object, ObjectId, ObjectKind, PlayerId, Scenario, Sim, SpawnAt,
    TilePos, Vec2,
};

mod placeable;
mod start;
mod types;
mod validation;

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);

/// A fight on the standard ground between sides `one` and `two`.
fn fight(one: ArenaSide, two: ArenaSide) -> Scenario {
    Scenario::arena(arena::ground(), ArenaStart { sides: vec![one, two] })
}

/// A side of `faction` with `objects` placed.
fn side(faction: Faction, objects: Vec<ArenaObject>) -> ArenaSide {
    ArenaSide {
        objects,
        ..ArenaSide::new(faction)
    }
}

fn unit(kind: ObjectKind, x: f32, y: f32) -> ArenaObject {
    ArenaObject::new(kind, SpawnAt::Point(Vec2::new(x, y)))
}

fn structure(kind: ObjectKind, x: i32, y: i32) -> ArenaObject {
    ArenaObject::new(kind, SpawnAt::Tile(TilePos::new(x, y)))
}

/// The first object of `kind` in the game.
fn of_kind(sim: &Sim, kind: ObjectKind) -> &Object {
    sim.objects().find(|o| o.kind == kind).expect("an object of the kind")
}

fn id_of(sim: &Sim, kind: ObjectKind) -> ObjectId {
    of_kind(sim, kind).id
}

fn started(scenario: Scenario) -> TestSim {
    TestSim::new(scenario)
}
