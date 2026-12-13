//! The Career Campus's research with the real data (`factions/gdo/structures/career_campus.md > Research`), through
//! the gate, one test binary's module:
//! - `shield_training`: Shield Training's price in Space Crystals and Supplies, its time, and X's refund;
//! - `mechanical_expertise`: the Field Engineer's construction and repair, and the Twister's and the Drone
//!   Operator's purchases, at two thirds of their time, the repair at the same spend per second;
//! - `improved_communications`: the Raptor's, the Twister's and the drone's sight, and the drone's leash, farther.
//!
//! Every test runs under the invariants of `TestSim`; auto-targeting is off, so that only orders fight.

mod improved_communications;
mod mechanical_expertise;
mod shield_training;

use sc_sim::stock::Stock;
use sc_sim::testing::{ScenarioBuilder, TestSim, dangling_references};
use sc_sim::{
    Ability, Command, DebugCommand, Faction, Object, ObjectId, ObjectKind, OrderKind, PlayerId, ProductionCommand,
    SimEvent, SpawnAt, Tech, Tick, TilePos, Vec2,
};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);

const BANK: u32 = 1000;

fn flat(w: usize, h: usize) -> String {
    vec![".".repeat(w); h].join("\n")
}

fn tile(x: i32, y: i32) -> SpawnAt {
    SpawnAt::Tile(TilePos::new(x, y))
}

/// Player 1, the GDO, on a flat 40 × 30 map, started, auto-targeting off, with [`BANK`] Space Crystals and
/// `supplies` Supplies set in tick 1, which has run: by id from 1, its Deployment Center on tiles (2, 2) to (5, 5)
/// (Power +30), two Generators from tile (8, 2) southwards (+20 each, so its Power is at full speed) and a Career
/// Campus on tile (12, 2) (−20); then player 2, the Cults, with a Storage far off in the south-east, which keeps them
/// in the game; then `more`, from id 6.
fn gdo(supplies: u32, more: impl FnOnce(ScenarioBuilder) -> ScenarioBuilder) -> TestSim {
    let scenario = ScenarioBuilder::new(&flat(40, 30))
        .faction(P1, Faction::Gdo)
        .faction(P2, Faction::Cults)
        .spawn(ObjectKind::DeploymentCenter, Some(P1), tile(2, 2))
        .spawn(ObjectKind::Generator, Some(P1), tile(8, 2))
        .spawn(ObjectKind::Generator, Some(P1), tile(8, 5))
        .spawn(ObjectKind::CareerCampus, Some(P1), tile(12, 2))
        .spawn(ObjectKind::Storage, Some(P2), tile(36, 26));
    let mut t = more(scenario).start();
    t.without_auto_targeting();
    t.debug_at(1, resources(BANK, supplies));
    run_checked(&mut t, 1);
    t
}

/// [`gdo`] with nothing more, and its Career Campus.
fn campus(supplies: u32) -> (TestSim, ObjectId) {
    (gdo(supplies, |scenario| scenario), id(4))
}

fn id(n: u32) -> ObjectId {
    ObjectId(n)
}

/// The centre of tile `(x, y)`, and `dx` space units east.
fn east_of(x: i32, y: i32, dx: f32) -> Vec2 {
    TilePos::new(x, y).center() + Vec2::new(dx, 0.0)
}

fn resources(crystals: u32, supplies: u32) -> DebugCommand {
    DebugCommand::SetResources {
        player: P1,
        crystals,
        supplies,
        alloys: 0,
        essence: 0,
        flux: 0,
    }
}

/// Player 1's Space Crystals and Supplies.
fn bank(t: &TestSim) -> (u32, u32) {
    let p = t.sim().player(P1).expect("in the game");
    (p.crystals, p.supplies)
}

/// Player 1's completed technologies, in order.
fn techs(t: &TestSim) -> Vec<Tech> {
    let p = t.sim().player(P1).expect("in the game");
    p.techs.iter().copied().collect()
}

/// Q, W or E: a research of `tech`.
fn research(objects: &[ObjectId], tech: Tech) -> Command {
    Command::Production {
        objects: objects.to_vec(),
        command: ProductionCommand::Research(tech),
    }
}

/// X: Cancel Upgrade (the last research).
fn cancel(objects: &[ObjectId]) -> Command {
    Command::Production {
        objects: objects.to_vec(),
        command: ProductionCommand::CancelProduction,
    }
}

/// The technologies in `building`'s queue, in its order: the first in progress.
fn queue(t: &TestSim, building: ObjectId) -> Vec<Tech> {
    let o = t.sim().object(building).expect("the building");
    let production = o.production.as_ref().expect("a producer");
    (production.queue.iter())
        .map(|entry| entry.tech().expect("research"))
        .collect()
}

/// The research completed so far, as `(tick, producer, tech)`.
fn completed(t: &TestSim) -> Vec<(Tick, ObjectId, Tech)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::ResearchCompleted { producer, tech } => Some((*tick, producer, tech)),
            _ => None,
        })
        .collect()
}

fn order(units: &[u32], kind: OrderKind) -> Command {
    Command::Order {
        units: units.iter().copied().map(id).collect(),
        kind,
        queue: false,
    }
}

/// Buy Mine or Build Drone (F).
fn buy(units: &[u32]) -> Command {
    Command::Ability {
        units: units.iter().copied().map(id).collect(),
        ability: Ability::Buy,
    }
}

fn object(t: &TestSim, n: u32) -> &Object {
    t.sim().object(id(n)).unwrap_or_else(|| panic!("#{n} is on the map"))
}

fn stock(t: &TestSim, n: u32) -> Stock {
    object(t, n).stock.expect("a stock")
}

/// The drones launched so far, in order.
fn launched(t: &TestSim) -> Vec<ObjectId> {
    (t.events().iter())
        .filter_map(|(_, e)| match *e {
            SimEvent::DroneLaunched { drone, .. } => Some(drone),
            _ => None,
        })
        .collect()
}

/// One tick, then: nothing names an object that left the map.
fn step_checked(t: &mut TestSim) {
    t.step();
    assert_eq!(dangling_references(t.sim()), [], "tick {}", t.sim().tick());
}

fn run_checked(t: &mut TestSim, until: Tick) {
    while t.sim().tick() < until {
        step_checked(t);
    }
}

/// Steps until `done`, at most `ticks` more ticks.
fn step_until(t: &mut TestSim, ticks: Tick, what: &str, done: impl Fn(&TestSim) -> bool) {
    let end = t.sim().tick() + ticks;
    while !done(t) {
        assert!(t.sim().tick() < end, "{what}: not by tick {end}\n{}", t.ascii(None));
        step_checked(t);
    }
}
