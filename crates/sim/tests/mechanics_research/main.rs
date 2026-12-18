//! Advanced Mechanics' research with the real data (`factions/gdo/structures/advanced_mechanics.md > Research`), through
//! the gate, one test binary's module:
//! - `reinforced`: Reinforced Structures Level 1 raises a building's armour by 1 PointArmor and 1 FullArmor per grid
//!   square, a site's too;
//! - `plating`: Vehicle Plating Level 1 raises a vehicle's armour by 1 / 1, an infantry unit's not at all, and a
//!   defeated player's neutral vehicle keeps it;
//! - `levels`: Level 2 is refused without a Supply Tower and Level 3 without an Industrial Powerplant;
//! - `barrels`: Reinforced Barrels lengthens the Peacekeeper's, the Twister's machine gun's and the deployed Artillery
//!   Rig's Range for units already on the map, and the acquisition reach with it, and leaves the Rig's MinRange;
//! - `minelaying`: Advanced Minelaying raises a laid mine's armour to 16 / 16, which a defeated player's neutral mine
//!   keeps, and shortens the Twister's stop to lay by 8 ticks.
//!
//! Every test runs under the invariants of `TestSim`; auto-targeting is off, so that only orders fight.

mod barrels;
mod levels;
mod minelaying;
mod plating;
mod reinforced;

use sc_sim::testing::{ScenarioBuilder, TestSim, dangling_references};
use sc_sim::{
    Armor, BuildingOrientation, Command, DebugCommand, Faction, ObjectId, ObjectKind, PlayerCommand, PlayerId,
    ProductionCommand, Reject, SimEvent, SpawnAt, Tech, Tick, TilePos, Vec2,
};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const MECHANICS: ObjectKind = ObjectKind::AdvancedMechanics;

/// `factions/gdo/structures/advanced_mechanics.md > Research > Costs and values`: Level 1's time.
const L1_FRAMES: Tick = sc_sim::units::secs(60.0);

const BANK: u32 = 1000;

fn flat(w: usize, h: usize) -> String {
    vec![".".repeat(w); h].join("\n")
}

fn tile(x: i32, y: i32) -> SpawnAt {
    SpawnAt::Tile(TilePos::new(x, y))
}

/// Player 1, the GDO, on a flat 40 × 30 map: by id from 1, its Deployment Center on tiles (2, 2) to (5, 5) (Power
/// +30), two Generators from tile (8, 2) southwards (+20 each), and its Advanced Mechanics (4) on tiles (12, 2) to
/// (13, 3) (−20); then player 2, the Cults, with a Storage far off in the south-east, which keeps them in the game.
fn gdo() -> ScenarioBuilder {
    ScenarioBuilder::new(&flat(40, 30))
        .faction(P1, Faction::Gdo)
        .faction(P2, Faction::Cults)
        .spawn(ObjectKind::DeploymentCenter, Some(P1), tile(2, 2))
        .spawn(ObjectKind::Generator, Some(P1), tile(8, 2))
        .spawn(ObjectKind::Generator, Some(P1), tile(8, 5))
        .spawn(MECHANICS, Some(P1), tile(12, 2))
        .spawn(ObjectKind::Storage, Some(P2), tile(36, 26))
}

/// Player 1's Advanced Mechanics in [`gdo`].
const AM: ObjectId = ObjectId(4);

/// `scenario` started, auto-targeting off, with [`BANK`] Space Crystals and 10 Supplies for player 1 set in tick 1,
/// which has run.
fn started(scenario: ScenarioBuilder) -> TestSim {
    let mut t = scenario.start();
    t.without_auto_targeting();
    t.debug_at(1, resources(BANK, 10));
    run_checked(&mut t, 1);
    t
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

/// Queues `tech` at Advanced Mechanics in the next tick and runs until it completes, within `frames` ticks of it.
fn research_to_completion(t: &mut TestSim, tech: Tech, frames: Tick) {
    let start = t.sim().tick() + 1;
    let before = completed(t).len();
    t.at(start, P1, research(&[AM], tech));
    run_checked(t, start);
    while completed(t).len() == before {
        assert!(t.sim().tick() < start + frames, "{tech:?} not done in {frames} ticks");
        step_checked(t);
    }
    let (_, producer, done) = *completed(t).last().expect("completed");
    assert_eq!((producer, done), (AM, tech));
}

/// A debug spawn of a `kind` of `owner`'s at `at` in the next tick, unturned, complete, and runs it: its id, the newest
/// of its kind.
fn spawn(t: &mut TestSim, kind: ObjectKind, owner: PlayerId, at: SpawnAt) -> ObjectId {
    let now = t.sim().tick() + 1;
    // The debug command comes from `owner`: those of player 1 are refused once player 1 is defeated.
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

/// The damage of each hit on `target` so far: what its HP lost, after its armour.
fn hits_on(t: &TestSim, target: ObjectId) -> Vec<f32> {
    (t.events().iter())
        .filter_map(|(_, e)| match *e {
            SimEvent::Hit {
                target: hit, damage, ..
            } if hit == target => Some(damage),
            _ => None,
        })
        .collect()
}

/// Player 2's `attacker` kind, spawned 300 su west of `victim`, is ordered to attack it; runs until it has hit it once
/// more, within 400 ticks, and removes the attacker: the damage of that hit.
fn next_hit(t: &mut TestSim, attacker: ObjectKind, victim: ObjectId) -> f32 {
    let seen = hits_on(t, victim).len();
    let at = t.sim().object(victim).expect("the victim").pos;
    let shooter = spawn(t, attacker, P2, SpawnAt::Point(Vec2::new(at.x - 300.0, at.y)));
    let now = t.sim().tick() + 1;
    t.order_at(now, P2, &[shooter], sc_sim::OrderKind::Attack(victim), false);
    run_checked(t, now);
    while hits_on(t, victim).len() == seen {
        assert!(t.sim().tick() < now + 400, "{attacker:?} never hit {victim:?}");
        step_checked(t);
    }
    let damage = hits_on(t, victim)[seen];
    let now = t.sim().tick() + 1;
    t.at(now, P2, Command::Debug(DebugCommand::Remove { id: shooter }));
    run_checked(t, now);
    // Let what it launched land, so that the next call counts its own hit.
    run_for(t, 120);
    damage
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
