//! The Propulsion Labs' research with the real data (`factions/gdo/structures/propulsion_labs.md > Research`), through
//! the gate, one test binary's module:
//! - `levels`: Reinforced Airframes Level 2 is refused without a Supply Tower and Level 3 without an Industrial
//!   Powerplant; a one-off completes at the Labs in its time;
//! - `armour`: Reinforced Airframes Level 1 raises the Hornet's, the Dragonfly's and the Supply Chopper's armour, each by
//!   its own amounts, and an infantry unit's not at all;
//! - `cargo`: Expanded Cargo Bay lets eight infantry board a Supply Chopper, a ninth staying out, a chopper already
//!   carrying four take four more, and leaves one vehicle filling it alone.
//!
//! Automated Rearming's halved rounds are tested on the Airfield (`airfield/ammo.rs`) and in `landing`'s unit tests.
//! Every test runs under the invariants of `TestSim`; auto-targeting is off, so that only orders fight.

mod armour;
mod cargo;
mod levels;

use sc_sim::testing::{ScenarioBuilder, TestSim, dangling_references};
use sc_sim::{
    Armor, BuildingOrientation, Command, DebugCommand, Faction, ObjectId, ObjectKind, PlayerCommand, PlayerId,
    ProductionCommand, Reject, SimEvent, SpawnAt, Tech, Tick, TilePos, Vec2,
};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const LABS: ObjectKind = ObjectKind::PropulsionLabs;

/// `factions/gdo/structures/propulsion_labs.md > Research > Costs`: a one-off's time.
const ONE_OFF_FRAMES: Tick = sc_sim::units::secs(60.0);

const BANK: u32 = 1000;

fn flat(w: usize, h: usize) -> String {
    vec![".".repeat(w); h].join("\n")
}

fn tile(x: i32, y: i32) -> SpawnAt {
    SpawnAt::Tile(TilePos::new(x, y))
}

/// Player 1, the GDO, on a flat 40 × 30 map: by id from 1, its Deployment Center on tiles (2, 2) to (5, 5) (Power
/// +30), two Generators from tile (8, 2) southwards (+20 each), and its Propulsion Labs (4) on tiles (12, 2) to
/// (13, 3) (−20); then player 2, the Cults, with a Storage far off in the south-east, which keeps them in the game.
fn gdo() -> ScenarioBuilder {
    ScenarioBuilder::new(&flat(40, 30))
        .faction(P1, Faction::Gdo)
        .faction(P2, Faction::Cults)
        .spawn(ObjectKind::DeploymentCenter, Some(P1), tile(2, 2))
        .spawn(ObjectKind::Generator, Some(P1), tile(8, 2))
        .spawn(ObjectKind::Generator, Some(P1), tile(8, 5))
        .spawn(LABS, Some(P1), tile(12, 2))
        .spawn(ObjectKind::Storage, Some(P2), tile(36, 26))
}

/// Player 1's Propulsion Labs in [`gdo`].
const PL: ObjectId = ObjectId(4);

/// `scenario` started, auto-targeting off, with [`BANK`] Space Crystals and 10 Supplies for player 1 set in tick 1,
/// which has run.
fn started(scenario: ScenarioBuilder) -> TestSim {
    let mut t = scenario.start();
    t.without_auto_targeting();
    t.debug_at(
        1,
        DebugCommand::SetResources {
            player: P1,
            crystals: BANK,
            supplies: 10,
            alloys: 0,
            essence: 0,
            flux: 0,
        },
    );
    run_checked(&mut t, 1);
    t
}

/// Player 1's completed technologies, in order.
fn techs(t: &TestSim) -> Vec<Tech> {
    let p = t.sim().player(P1).expect("in the game");
    p.techs.iter().copied().collect()
}

/// Q or W: a research of `tech`.
fn research(objects: &[ObjectId], tech: Tech) -> Command {
    Command::Production {
        objects: objects.to_vec(),
        command: ProductionCommand::Research(tech),
    }
}

fn validate(t: &TestSim, command: Command) -> Result<(), Reject> {
    t.sim().validate(&PlayerCommand { player: P1, command })
}

/// The armour every hit on `id` meets now, its research's included.
fn armor(t: &TestSim, id: ObjectId) -> Armor {
    let o = t.sim().object(id).expect("the object");
    o.armor_with(t.sim().research())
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

/// Queues `tech` at the Labs in the next tick and runs until it completes, within `frames` ticks of it.
fn research_to_completion(t: &mut TestSim, tech: Tech, frames: Tick) {
    let start = t.sim().tick() + 1;
    let before = completed(t).len();
    t.at(start, P1, research(&[PL], tech));
    run_checked(t, start);
    while completed(t).len() == before {
        assert!(t.sim().tick() < start + frames, "{tech:?} not done in {frames} ticks");
        step_checked(t);
    }
    let (_, producer, done) = *completed(t).last().expect("completed");
    assert_eq!((producer, done), (PL, tech));
}

/// Grants player 1 `tech` in the next tick, and runs it.
fn grant(t: &mut TestSim, tech: Tech) {
    let now = t.sim().tick() + 1;
    t.grant_at(now, P1, tech);
    run_checked(t, now);
}

/// A debug spawn of a `kind` of `owner`'s at `at` in the next tick, unturned, complete, and runs it: its id, the newest
/// of its kind.
fn spawn(t: &mut TestSim, kind: ObjectKind, owner: PlayerId, at: SpawnAt) -> ObjectId {
    let now = t.sim().tick() + 1;
    let spawn = DebugCommand::Spawn {
        kind,
        owner: Some(owner),
        at,
        orientation: BuildingOrientation::default(),
    };
    t.at(now, owner, Command::Debug(spawn));
    run_checked(t, now);
    (t.sim().objects())
        .filter(|o| o.kind == kind && o.owner == Some(owner))
        .map(|o| o.id)
        .max()
        .expect("spawned")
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
