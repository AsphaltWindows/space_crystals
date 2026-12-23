//! The Arsenal's research with the real data (`factions/gdo/structures/arsenal.md > Research`,
//! `core/tech_and_research.md > Research`), through the gate, one test binary's module:
//! - `weapons`: Missile Weapons Level 1 completes in its 960 frames at full power, and then a Raptor that existed
//!   before it hits an unarmoured target for 34 instead of 30 (its blast's share), and so does a Raptor made after it;
//! - `levels`: Level 2 is refused without a Supply Tower and then while the Supplies are short; with both it queues,
//!   paid in Space Crystals and Supplies, which X refunds, and so does the Arsenal's destruction;
//! - `power`: under low Power the research runs at the speed ratio (`factions/gdo/overview.md > Power`).
//!
//! Every test runs under the invariants of `TestSim`; auto-targeting is off, so that only orders fight.

mod armour;
mod levels;
mod power;
mod weapon_lines;
mod weapons;

use sc_sim::economy::RATIO_ONE;
use sc_sim::testing::{ScenarioBuilder, TestSim, dangling_references};
use sc_sim::{
    BuildingOrientation, Command, DebugCommand, Faction, ObjectId, ObjectKind, PlayerCommand, PlayerId,
    ProductionCommand, Reject, SimEvent, SpawnAt, Tech, Tick, TilePos, Vec2,
};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const ARSENAL: ObjectKind = ObjectKind::Arsenal;

const MW1: Tech = Tech::MissileWeaponsL1;
const MW2: Tech = Tech::MissileWeaponsL2;

/// `factions/gdo/structures/arsenal.md > Research > Costs`: levels 1 and 2.
const L1_PRICE: u32 = 100;
const L1_FRAMES: Tick = 1920;
const L2_PRICE: u32 = 175;
const L2_SUPPLIES: u32 = 4;

const BANK: u32 = 1000;

fn flat(w: usize, h: usize) -> String {
    vec![".".repeat(w); h].join("\n")
}

fn tile(x: i32, y: i32) -> SpawnAt {
    SpawnAt::Tile(TilePos::new(x, y))
}

/// Player 1, the GDO, on a flat 40 × 30 map: by id from 1, its Deployment Center on tiles (2, 2) to (5, 5) (Power
/// +30), `generators` Generators from tile (8, 2) southwards (+20 each) and `arsenals` Arsenals from tile (12, 2)
/// eastwards (−20 each); then player 2, the Cults, with a Storage far off in the south-east, which keeps them in the
/// game. Player 1's Arsenals, by id.
fn gdo(generators: usize, arsenals: usize) -> (ScenarioBuilder, Vec<ObjectId>) {
    let mut scenario = ScenarioBuilder::new(&flat(40, 30))
        .faction(P1, Faction::Gdo)
        .faction(P2, Faction::Cults)
        .spawn(ObjectKind::DeploymentCenter, Some(P1), tile(2, 2));
    for i in 0..generators {
        scenario = scenario.spawn(ObjectKind::Generator, Some(P1), tile(8, 2 + 3 * i as i32));
    }
    let first = 2 + generators as u32;
    for i in 0..arsenals {
        scenario = scenario.spawn(ARSENAL, Some(P1), tile(12 + 3 * i as i32, 2));
    }
    let scenario = scenario.spawn(ObjectKind::Storage, Some(P2), tile(36, 26));
    (scenario, (0..arsenals as u32).map(|i| ObjectId(first + i)).collect())
}

/// [`gdo`] with two Generators (player 1's Power at full speed) and one Arsenal, started, auto-targeting off, with
/// [`BANK`] Space Crystals and `supplies` Supplies for player 1 set in tick 1, which has run; and the Arsenal.
fn powered(supplies: u32) -> (TestSim, ObjectId) {
    let (scenario, arsenals) = gdo(2, 1);
    let mut t = scenario.start();
    t.without_auto_targeting();
    t.debug_at(1, resources(BANK, supplies));
    run_checked(&mut t, 1);
    (t, arsenals[0])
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

fn validate(t: &TestSim, command: Command) -> Result<(), Reject> {
    t.sim().validate(&PlayerCommand { player: P1, command })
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

/// A debug spawn of a `kind` structure of player 1's at `at` at `tick`, unturned, complete.
fn spawn_structure(t: &mut TestSim, tick: Tick, kind: ObjectKind, at: SpawnAt) {
    t.debug_at(
        tick,
        DebugCommand::Spawn {
            kind,
            owner: Some(P1),
            at,
            orientation: BuildingOrientation::default(),
        },
    );
}

/// Queues `tech` at `arsenal` in the next tick and runs until it completes, within `frames` ticks of it: the ticks it
/// took, from the tick it was queued to the tick it completed, both counted.
fn research_to_completion(t: &mut TestSim, arsenal: ObjectId, tech: Tech, frames: Tick) -> Tick {
    let start = t.sim().tick() + 1;
    let before = completed(t).len();
    t.at(start, P1, research(&[arsenal], tech));
    run_checked(t, start);
    assert_eq!(queue(t, arsenal), [tech], "queued");
    while completed(t).len() == before {
        assert!(t.sim().tick() < start + frames, "{tech:?} not done in {frames} ticks");
        step_checked(t);
    }
    let (done, producer, done_tech) = *completed(t).last().expect("completed");
    assert_eq!((producer, done_tech), (arsenal, tech));
    done - start + 1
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

/// [`run_checked`] for `ticks` more ticks.
fn run_for(t: &mut TestSim, ticks: Tick) {
    let until = t.sim().tick() + ticks;
    run_checked(t, until);
}
