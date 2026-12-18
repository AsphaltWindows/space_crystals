//! The Gunworks' research (`factions/cults/structures/gunworks.md > Research`), the Grease Pit's
//! (`factions/cults/structures/grease_pit.md > Research`) and the Scrap Hangar's
//! (`factions/cults/structures/scrap_hangar.md > Research`), their Verification entries, one test binary:
//! - `staffing`: Recruits ordered into an own Gunworks enter it; Gun Tuning Level 1 progresses faster with more
//!   Recruits inside and pauses with none;
//! - `amounts`: after Level 1 each unit's hit on a 0-armour target is its base Damage plus its amount (the Militant, a
//!   Recruit firing from a Garrison, the Gunner, the Seeker and the Sparrow), the Hand of Heaven's unchanged;
//! - `requires`: Level 2 is refused until a Junkyard is finished, Level 3 until a Grease Pit is;
//! - `barrels`: after Long Barrels a Gunner fires at an enemy 6 grid units off that another unit spots, where it had to
//!   close to 5 before, and 7 from inside a Garrison.
//! - `armour`: Recruits enter an own Grease Pit and research Welded Armor Level 1 there; each level of Welded Armor
//!   and Aircraft Plating adds its amount to each of the six units' armour; Aircraft Plating stops at Level 1 until a
//!   Scrap Hangar is finished, where Welded Armor goes to Level 3.
//! - `hangar`: Recruits enter an own Scrap Hangar and research Second Chance and Reliable Frames there; after
//!   Reliable Frames a full Sparrow is at 70/70, and aircraft made after it are full at their raised MaxHP.
//! - `last_resort`: the Seeker's and the Sparrow's suicide charge after Last Resort.
//! - `blight`: the Hand of Heaven's Blight payload after Blight Payload: the toggle, the patch, who picks it up.
//!
//! Every test runs under the invariants of `TestSim`.

mod amounts;
mod armour;
mod barrels;
mod blight;
mod hangar;
mod last_resort;
mod requires;
mod staffing;
mod temple;

use sc_sim::economy::RATIO_ONE;
use sc_sim::testing::{ScenarioBuilder, TestSim, dangling_references};
use sc_sim::{
    BuildingOrientation, Command, DebugCommand, Faction, HoldCommand, ObjectId, ObjectKind, OrderKind, PlayerCommand,
    PlayerId, ProductionCommand, Reject, SimEvent, SpawnAt, Tech, Tick, TilePos, Vec2,
};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const GUNWORKS: ObjectKind = ObjectKind::Gunworks;
const RECRUIT: ObjectKind = ObjectKind::Recruit;
const GT1: Tech = Tech::GunTuningL1;
const GT2: Tech = Tech::GunTuningL2;
const GT3: Tech = Tech::GunTuningL3;
const BARRELS: Tech = Tech::LongBarrels;

/// `factions/cults/structures/gunworks.md > Costs`: Gun Tuning Level 1's time, at one Recruit.
const GT1_FRAMES: Tick = 1920;
const BANK: u32 = 1000;
/// Player 1's Gunworks in [`base`].
const G1: ObjectId = ObjectId(1);

fn flat(w: usize, h: usize) -> String {
    vec![".".repeat(w); h].join("\n")
}

fn tile(x: i32, y: i32) -> SpawnAt {
    SpawnAt::Tile(TilePos::new(x, y))
}

fn id(n: u32) -> ObjectId {
    ObjectId(n)
}

/// Both players play the Cults.
fn cults(map: &str) -> ScenarioBuilder {
    ScenarioBuilder::new(map)
        .faction(P1, Faction::Cults)
        .faction(P2, Faction::Cults)
}

/// Player 1's Gunworks (1) on a 30 × 22 map, unturned, and a Storage each in a corner (2, 3), which keep both players
/// in the game.
fn base() -> ScenarioBuilder {
    cults(&flat(30, 22))
        .spawn(GUNWORKS, Some(P1), tile(12, 10))
        .spawn(ObjectKind::Storage, Some(P1), tile(2, 2))
        .spawn(ObjectKind::Storage, Some(P2), tile(26, 18))
}

/// `scenario` started, auto-targeting off, with [`BANK`] Space Crystals for player 1, set in tick 1, which has run.
fn started(scenario: ScenarioBuilder) -> TestSim {
    let mut t = scenario.start();
    t.without_auto_targeting();
    t.debug_at(1, crystals(BANK));
    run_checked(&mut t, 1);
    t
}

fn crystals(crystals: u32) -> DebugCommand {
    DebugCommand::SetResources {
        player: P1,
        crystals,
        supplies: 0,
        alloys: 0,
        essence: 0,
        flux: 0,
    }
}

/// The id the next object will have: the objects and the held units have the ids below it.
fn next_id(t: &TestSim) -> u32 {
    let on_map = t.sim().objects().map(|o| o.id.0);
    let held = t.sim().held().map(|held| held.object.id.0);
    on_map.chain(held).max().unwrap_or(0) + 1
}

/// A debug spawn of a `kind` of `owner`'s at `at` in the next tick, unturned, complete, and runs it: its id.
fn spawn(t: &mut TestSim, kind: ObjectKind, owner: PlayerId, at: SpawnAt) -> ObjectId {
    let now = t.sim().tick() + 1;
    let spawned = id(next_id(t));
    let spawn = DebugCommand::Spawn {
        kind,
        owner: Some(owner),
        at,
        orientation: BuildingOrientation::default(),
    };
    t.at(now, owner, Command::Debug(spawn));
    run_checked(t, now);
    spawned
}

fn enter(units: &[ObjectId], target: ObjectId) -> Command {
    Command::Order {
        units: units.to_vec(),
        kind: OrderKind::Enter(target),
        queue: false,
    }
}

fn research(objects: &[ObjectId], tech: Tech) -> Command {
    Command::Production {
        objects: objects.to_vec(),
        command: ProductionCommand::Research(tech),
    }
}

fn eject_all(buildings: &[ObjectId]) -> Command {
    Command::Holding {
        objects: buildings.to_vec(),
        command: HoldCommand::EjectAll,
    }
}

fn validate(t: &TestSim, command: Command) -> Result<(), Reject> {
    t.sim().validate(&PlayerCommand { player: P1, command })
}

/// The units inside `building`, longest inside first.
fn inside(t: &TestSim, building: ObjectId) -> Vec<ObjectId> {
    t.sim().held_in(building).iter().map(|held| held.object.id).collect()
}

/// The progress of `building`'s research in progress, in frames of one Recruit's (a `RATIO_ONE` each).
fn progress(t: &TestSim, building: ObjectId) -> u32 {
    let o = t.sim().object(building).expect("the building");
    o.production.as_ref().expect("a producer").progress / RATIO_ONE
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

/// Each hit on `target` so far, as `(attacker, damage after its armour)`.
fn hits_on(t: &TestSim, target: ObjectId) -> Vec<(ObjectId, f32)> {
    (t.events().iter())
        .filter_map(|(_, e)| match *e {
            SimEvent::Hit {
                attacker,
                target: hit,
                damage,
                ..
            } if hit == target => Some((attacker, damage)),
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

/// [`run_checked`] for `ticks` more ticks.
fn run_for(t: &mut TestSim, ticks: Tick) {
    let until = t.sim().tick() + ticks;
    run_checked(t, until);
}
