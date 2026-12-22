//! The Arena part of a scenario (`core/arena.md > Setup`, `core/arena.md > Vision and energy`): its types and files,
//! the start it gives, what validation says of it, and which structures may be placed.

use sc_sim::scenario::arena;
use sc_sim::testing::TestSim;
use sc_sim::{
    ArenaObject, ArenaSide, ArenaStart, Faction, Object, ObjectId, ObjectKind, PlayerId, Scenario, Sim, SimConfig,
    SpawnAt, TilePos, Vec2,
};

mod free_purchases;
mod full_vision;
mod nothing_left;
mod placeable;
mod power_free;
mod preview;
mod prices;
mod start;
mod tunnels;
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

/// The scenario started with its own rules (the Arena's three flags on), debug commands allowed.
fn started(scenario: Scenario) -> TestSim {
    let config = SimConfig {
        debug: true,
        ..scenario.setup.config
    };
    TestSim::with_config(scenario, config)
}

/// The scenario started with its own rules, then `change` applied to the config (a flag turned off).
fn started_without(scenario: Scenario, change: impl FnOnce(&mut SimConfig)) -> TestSim {
    let mut config = SimConfig {
        debug: true,
        ..scenario.setup.config
    };
    change(&mut config);
    TestSim::with_config(scenario, config)
}
