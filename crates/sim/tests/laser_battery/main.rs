//! The Laser Battery (`factions/syndicate/units/laser_battery.md`, `factions/syndicate/structures/
//! vehicle_assembly.md`), through the gate, as the real unit. One test binary:
//! - `surges`: each surge from a full battery deals 18 and the charge falls 5 a second while it fires; it is empty
//!   after about 20 s and each surge then deals about 11.3; Amplify, pressed before a surge, makes it deal about 83.5
//!   from full and empties the battery, and pressed between two surges it spends what the battery holds;
//! - `domains`: mobile it takes only ground targets, deployed only air ones;
//! - `deploy`: the switch's 48 frames each way, the battery charging through it, the orders held and dropped, and the
//!   gate's judgement of an order Shift-queued behind a switch;
//! - `amplify`: Amplify neither fires nor drops the orders, and the gate refuses it to a unit without a surge;
//! - `numbers`: its size, armour, HP, movement and Ranges, as the design's checks;
//! - `training`: the Vehicle Assembly's E, behind an Optics Lab, for 250 Space Crystals and 800 frames.
//!
//! Auto-targeting is off but where a test turns it on, so that only orders fight.

mod amplify;
mod capacity;
mod cycle;
mod deploy;
mod domains;
mod numbers;
mod surges;
mod training;

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Ability, Command, Faction, Object, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId, Reject, SimEvent,
    SpawnAt, Target, Tick, TilePos, Vec2, energy, gu,
};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const BATTERY: ObjectKind = ObjectKind::LaserBattery;
const DEPLOYED: ObjectKind = ObjectKind::LaserBatteryDeployed;
/// `factions/syndicate/units/laser_battery.md > Placeholder stats`: Deploy/Undeploy take 48 frames each.
const FRAMES: Tick = 48;
/// [`field`]'s Battery, the first object, and its target, the second.
const UNIT: ObjectId = ObjectId(1);
const TARGET: ObjectId = ObjectId(2);
/// Where [`field`]'s Battery stands, facing east: the centre of tile (10, 15).
const HOME: Vec2 = Vec2::new(672.0, 992.0);
/// A Factory's PointArmor: its surges' damage reads that much less (`systems/combat.md > SingleTargetDamage`).
const ARMOR: f32 = 1.0;
/// A Hornet's PointArmor.
const HORNET_ARMOR: f32 = 1.0;

fn flat(w: usize, h: usize) -> String {
    vec![".".repeat(w); h].join("\n")
}

/// `HOME` and `dx`, `dy` space units.
fn from_home(dx: f32, dy: f32) -> Vec2 {
    HOME + Vec2::new(dx, dy)
}

/// Player 1's `kind` Battery (1) at [`HOME`], facing east, on a flat map of 50 × 30 tiles, and `more` after it (player
/// 2 plays the GDO); auto-targeting off. Tick 1 has run.
fn field(kind: ObjectKind, more: impl FnOnce(ScenarioBuilder) -> ScenarioBuilder) -> TestSim {
    let builder = ScenarioBuilder::new(&flat(50, 30))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Gdo)
        .spawn(kind, Some(P1), SpawnAt::Point(HOME));
    let mut t = more(builder).start();
    t.without_auto_targeting();
    t.run_until(1);
    t
}

/// A Factory of player 2's (2) 5 grid units east of [`HOME`]'s Battery (tiles (16, 14) to (18, 16)), 500 HP, in its
/// Range: [`field`] with it.
fn against_a_factory(kind: ObjectKind) -> TestSim {
    field(kind, |b| {
        b.spawn(ObjectKind::Factory, Some(P2), SpawnAt::Tile(TilePos::new(16, 14)))
    })
}

fn deploy() -> OrderKind {
    OrderKind::VehicleDeploy { into: DEPLOYED }
}

fn undeploy() -> OrderKind {
    OrderKind::VehicleDeploy { into: BATTERY }
}

fn attack(target: ObjectId) -> OrderKind {
    OrderKind::Attack(target)
}

fn move_to(to: Vec2) -> OrderKind {
    OrderKind::Move(Target::Point(to))
}

fn order(kind: OrderKind, queue: bool) -> Command {
    Command::Order {
        units: vec![UNIT],
        kind,
        queue,
    }
}

fn amplify() -> Command {
    Command::Ability {
        units: vec![UNIT],
        ability: Ability::Amplify,
    }
}

/// What the gate says to player 1's `command` now (`Sim::validate`).
fn gate(t: &TestSim, command: Command) -> Result<(), Reject> {
    t.sim().validate(&PlayerCommand { player: P1, command })
}

/// Player 1's `command` in the next tick, which runs, the gate taking it: that tick.
fn give(t: &mut TestSim, command: Command) -> Tick {
    assert_eq!(gate(t, command.clone()), Ok(()), "{command:?}");
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, command);
    t.step();
    tick
}

fn object(t: &TestSim, n: ObjectId) -> &Object {
    t.sim().object(n).unwrap_or_else(|| panic!("#{} is on the map", n.0))
}

/// The Battery's charge, in points.
fn charge(t: &TestSim) -> f32 {
    energy::of(object(t, UNIT)).expect("a battery").0
}

fn current(t: &TestSim) -> Option<OrderKind> {
    let orders = object(t, UNIT).orders.as_ref().expect("a unit");
    orders.current.as_ref().map(|active| active.order.kind)
}

fn queued(t: &TestSim) -> Vec<OrderKind> {
    let orders = object(t, UNIT).orders.as_ref().expect("a unit");
    orders.queue.iter().map(|order| order.kind).collect()
}

/// The surges that hit `target` so far: (tick, damage added to the target's armour `armor`).
fn surges_on(t: &TestSim, target: ObjectId, armor: f32) -> Vec<(Tick, f32)> {
    let hit = |(tick, e): &(Tick, SimEvent)| match *e {
        SimEvent::Hit {
            attacker,
            target: hit,
            damage,
            ..
        } if attacker == UNIT && hit == target => Some((*tick, damage + armor)),
        _ => None,
    };
    t.events().iter().filter_map(hit).collect()
}

/// Runs until the Battery has hit `target` `n` times in all, and returns those surges.
fn until_surges(t: &mut TestSim, target: ObjectId, armor: f32, n: usize) -> Vec<(Tick, f32)> {
    let start = t.sim().tick();
    loop {
        let hits = surges_on(t, target, armor);
        if hits.len() >= n {
            return hits;
        }
        assert!(t.sim().tick() < start + 3000, "only {} surges: {hits:?}", hits.len());
        t.step();
    }
}

fn kind_changes(t: &TestSim) -> Vec<(Tick, ObjectId, ObjectKind)> {
    let change = |(tick, e): &(Tick, SimEvent)| match *e {
        SimEvent::KindChanged { id, to, .. } => Some((*tick, id, to)),
        _ => None,
    };
    t.events().iter().filter_map(change).collect()
}

/// The orders dropped so far: (tick, order).
fn dropped(t: &TestSim) -> Vec<(Tick, OrderKind)> {
    let drop = |(tick, e): &(Tick, SimEvent)| match *e {
        SimEvent::OrderDropped { unit, order } if unit == UNIT => Some((*tick, order)),
        _ => None,
    };
    t.events().iter().filter_map(drop).collect()
}
