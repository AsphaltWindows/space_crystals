//! The Twister's mines (`factions/gdo/units/twister.md > Mines`; `sc_sim::combat::mines`), through the gate. One test
//! binary:
//! - `lay`: Lay Mine (R): the Twister drives to the point, stops for 16 frames and lays the mine there, its stock holding
//!   one less, and its queued orders go on; refused with an empty stock; Buy Mine (F) from none: three presses pay 75
//!   Space Crystals at the presses, and the mines come at 5, 10 and 15 s; V takes the last off, refunded, and the
//!   Twister destroyed refunds the rest; a group's Lay Mine by the magic box: a line clicked ahead lays a line of
//!   mines, one clicked among itself lays each where a Move would stop it, and a Twister with no mine takes no part;
//! - `trigger`: a hover Drone and a burrowed Transport pass over a mine; a Recruit sets it off, and 16 frames later it
//!   blasts, hurting its owner's units and never an air unit; Grenadiers' Attack Ground destroys one with no blast; a
//!   player with only mines is defeated; the owner sees round its mine and the enemy never sees or records it.
//!
//! Auto-targeting is off (`TestSim::without_auto_targeting`), so that only orders fight.

mod lay;
mod trigger;

use sc_sim::stock::Stock;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Ability, Command, DebugCommand, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId, Reject, Sim, SimEvent,
    SpawnAt, Target, Tick, Vec2, VisibilityState,
};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const TWISTER: ObjectKind = ObjectKind::Twister;
const MINE: ObjectKind = ObjectKind::Mine;

/// Where [`field`]'s first object stands: the centre of tile (10, 15).
const HOME: Vec2 = Vec2::new(672.0, 992.0);

fn id(n: u32) -> ObjectId {
    ObjectId(n)
}

fn flat(w: usize, h: usize) -> String {
    vec![".".repeat(w); h].join("\n")
}

/// `HOME` and `dx`, `dy` space units.
fn from_home(dx: f32, dy: f32) -> Vec2 {
    HOME + Vec2::new(dx, dy)
}

/// `first`, player 1's, at [`HOME`] on a flat map of 40 × 30 tiles (object 1), and `more` after it, with 1000 Space
/// Crystals; auto-targeting off. Tick 1 has run.
fn field(first: ObjectKind, more: impl FnOnce(ScenarioBuilder) -> ScenarioBuilder) -> TestSim {
    let builder = ScenarioBuilder::new(&flat(40, 30)).spawn(first, Some(P1), SpawnAt::Point(HOME));
    let mut t = more(builder).start();
    t.without_auto_targeting();
    t.debug_at(
        1,
        DebugCommand::SetResources {
            player: P1,
            crystals: 1000,
            supplies: 0,
            alloys: 0,
            essence: 0,
            flux: 0,
        },
    );
    t.run_until(1);
    t
}

/// What the gate says to `player`'s `command` now (`Sim::validate`).
fn gate(sim: &Sim, player: PlayerId, command: Command) -> Result<(), Reject> {
    sim.validate(&PlayerCommand { player, command })
}

/// `player`'s `command` in the next tick, which runs.
fn next(t: &mut TestSim, player: PlayerId, command: Command) {
    let tick = t.sim().tick() + 1;
    t.at(tick, player, command);
    t.step();
}

fn order(units: &[u32], kind: OrderKind, queue: bool) -> Command {
    Command::Order {
        units: units.iter().copied().map(id).collect(),
        kind,
        queue,
    }
}

/// Lay Mine (R) at `at`.
fn lay(units: &[u32], at: Vec2, queue: bool) -> Command {
    order(units, OrderKind::LayMine(at), queue)
}

/// Buy Mine (F).
fn buy(units: &[u32]) -> Command {
    Command::Ability {
        units: units.iter().copied().map(id).collect(),
        ability: Ability::Buy,
    }
}

/// Cancel Purchase (V).
fn cancel(units: &[u32]) -> Command {
    Command::Ability {
        units: units.iter().copied().map(id).collect(),
        ability: Ability::CancelPurchase,
    }
}

fn move_to(units: &[u32], to: Vec2, queue: bool) -> Command {
    order(units, OrderKind::Move(Target::Point(to)), queue)
}

fn object(sim: &Sim, n: u32) -> &sc_sim::Object {
    sim.object(id(n)).unwrap_or_else(|| panic!("#{n} is on the map"))
}

fn stock(sim: &Sim, n: u32) -> Stock {
    object(sim, n).stock.expect("a stock")
}

fn crystals(sim: &Sim) -> u32 {
    sim.player(P1).expect("in the game").crystals
}

/// The mines in the game: (id, owner, centre).
fn mines(sim: &Sim) -> Vec<(ObjectId, Option<PlayerId>, Vec2)> {
    (sim.objects())
        .filter(|o| o.kind == MINE)
        .map(|o| (o.id, o.owner, o.pos))
        .collect()
}

/// The blasts so far: (tick, centre, radius, attacker).
fn blasts(t: &TestSim) -> Vec<(Tick, Vec2, f32, Option<ObjectId>)> {
    let blast = |(tick, e): &(Tick, SimEvent)| match *e {
        SimEvent::Blast { at, radius, attacker } => Some((*tick, at, radius, attacker)),
        _ => None,
    };
    t.events().iter().filter_map(blast).collect()
}

/// The hits on `n` so far: (tick, attacker, HP damage).
fn hits_on(t: &TestSim, n: u32) -> Vec<(Tick, ObjectId, f32)> {
    let hit = |(tick, e): &(Tick, SimEvent)| match *e {
        SimEvent::Hit {
            attacker,
            target,
            damage,
            ..
        } if target == id(n) => Some((*tick, attacker, damage)),
        _ => None,
    };
    t.events().iter().filter_map(hit).collect()
}

/// The tick `n` died in, if it did.
fn died(t: &TestSim, n: u32) -> Option<Tick> {
    let death =
        |(tick, e): &(Tick, SimEvent)| matches!(*e, SimEvent::Died { id: dead, .. } if dead == id(n)).then_some(*tick);
    t.events().iter().find_map(death)
}
