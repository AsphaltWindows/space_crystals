//! Anchors through the whole sim (`crate::anchor`, `sim/anchor.rs`), on a Sabre Legionnaire that a test def gives no
//! energy pool and a free anchor's launch with a cooldown ([`game`]), the Psion's numbers by default, beside player 2's
//! Rifle Legionnaire and player 1's.

use glam::Vec2;

use super::*;
use crate::command::{Ability, Command, DebugCommand, PlayerCommand, TickInputs};
use crate::defs::test_defs::TestDef;
use crate::defs::{CastCost, CastTargets, ObjectKind, OnUnitDef, OnUnitEffect, SpellDef, SpellKey};
use crate::events::SimEvent;
use crate::ids::{ObjectId, PlayerId};
use crate::orders::{OrderKind, Target};
use crate::player::Faction;
use crate::scenario::SpawnAt;
use crate::sim::{Reject, Sim, SimConfig};
use crate::testing::ScenarioBuilder;

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
/// Player 1's caster.
const CASTER: ObjectId = ObjectId(1);
/// Player 2's Rifle Legionnaire.
const ENEMY: ObjectId = ObjectId(2);
/// Player 1's Hornet, far off, with a Transport.
const HORNET: ObjectId = ObjectId(3);

/// The caster's position.
const FROM: Vec2 = Vec2::new(300.0, 700.0);
/// The anchor's speed, SU a tick, and its MaxDistance, grid units: `factions/colonists/units/psion.md > Placeholder
/// stats`, Phase Anchor.
const SPEED: f32 = 16.0;
const MAX: f32 = 8.0;
/// Its Cooldown, ticks.
const COOLDOWN: u32 = 240;
/// The Hornet's Transport's delay, ticks.
const DELAY: u32 = 20;

const KEY: SpellKey = SpellKey::Anchor;

mod queued;
mod shift;

fn anchor(speed: f32, cooldown: u32) -> AnchorDef {
    AnchorDef {
        speed,
        max_distance: MAX,
        cost: CastCost::Free,
        cooldown,
    }
}

/// The game of the module docs, its anchor `def`, one tick in.
fn game_with(def: AnchorDef) -> (Vec<TestDef>, Sim) {
    game_on(&open_map(), vec![SpellDef::Anchor(def)], |builder| builder)
}

/// 60 × 22 open tiles.
fn open_map() -> String {
    format!("{}\n", ".".repeat(60)).repeat(22)
}

/// The game of the module docs on `map`, its caster's spells `spells`, `more` spawned after the rest, one tick in.
fn game_on(
    map: &str,
    spells: Vec<SpellDef>,
    more: impl FnOnce(ScenarioBuilder) -> ScenarioBuilder,
) -> (Vec<TestDef>, Sim) {
    let mut caster = ObjectKind::SabreLegionnaire.def().clone();
    caster.energy = None;
    caster.unit.as_mut().unwrap().spells = Vec::leak(spells);
    let mut hornet = ObjectKind::Hornet.def().clone();
    hornet.unit.as_mut().unwrap().spells = Vec::leak(vec![SpellDef::OnUnit(OnUnitDef {
        effect: OnUnitEffect::Transport,
        cost: CastCost::Free,
        range: None,
        targets: CastTargets::Own,
        time: DELAY,
        amount: 0.0,
        cooldown: 0,
        bases: &[],
        gate: None,
        leash: None,
        queueable: true,
    })]);
    let defs = vec![TestDef::set(caster), TestDef::set(hornet)];
    let at = |p: Vec2| SpawnAt::Point(p);
    let builder = ScenarioBuilder::new(map)
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Colonists)
        .config(SimConfig::DEBUG)
        .spawn(ObjectKind::SabreLegionnaire, Some(P1), at(FROM))
        .spawn(ObjectKind::RifleLegionnaire, Some(P2), at(Vec2::new(300.0, 1200.0)))
        .spawn(ObjectKind::Hornet, Some(P1), at(Vec2::new(3000.0, 700.0)));
    let mut sim = Sim::new(&more(builder).build());
    step(&mut sim, Vec::new());
    (defs, sim)
}

fn game() -> (Vec<TestDef>, Sim) {
    game_with(anchor(SPEED, COOLDOWN))
}

fn press(at: Vec2) -> PlayerCommand {
    PlayerCommand {
        player: P1,
        command: Command::Ability {
            units: vec![CASTER],
            ability: Ability::PhaseAnchor { at },
        },
    }
}

/// One tick: its events.
fn step(sim: &mut Sim, commands: Vec<PlayerCommand>) -> Vec<SimEvent> {
    sim.step(&TickInputs { commands });
    sim.events().to_vec()
}

fn refused(sim: &Sim, command: &PlayerCommand) -> Option<Reject> {
    sim.validate(command).err()
}

fn fizzles(events: &[SimEvent]) -> Vec<(ObjectId, Vec2)> {
    (events.iter())
        .filter_map(|e| match *e {
            SimEvent::AnchorFizzled { unit, at } => Some((unit, at)),
            _ => None,
        })
        .collect()
}

fn near(a: Vec2, b: Vec2) -> bool {
    a.distance(b) < 1e-3
}

/// Launched in tick `t` toward a point 320 SU off, it flies there in 20 ticks: at its launch's position in `t`, on its
/// line at the elapsed share mid-flight, the launch's event saying so.
#[test]
fn a_launch_within_range_lands_there_after_distance_over_speed() {
    let (_defs, mut sim) = game();
    let point = FROM + Vec2::new(320.0, 0.0);
    let events = step(&mut sim, vec![press(point)]);
    let t = sim.tick();
    let (now, flying) = sim.anchor_of(CASTER).expect("launched");
    assert_eq!(
        (flying.from, flying.to, flying.launched, flying.lands_at),
        (FROM, point, t, t + 20)
    );
    assert_eq!(now, FROM, "at its launch's position in the launch's tick");
    assert!(events.contains(&SimEvent::AnchorLaunched {
        unit: CASTER,
        from: FROM,
        to: point,
        lands_at: t + 20,
    }));
    for _ in 0..5 {
        step(&mut sim, Vec::new());
    }
    assert!(
        near(sim.anchor_of(CASTER).unwrap().0, FROM + Vec2::new(80.0, 0.0)),
        "a quarter of the way"
    );
}

/// Toward a point past its MaxDistance, it flies to the MaxDistance along the line: 512 SU, in 32 ticks.
#[test]
fn a_launch_past_the_max_distance_is_clamped_along_the_line() {
    let (_defs, mut sim) = game();
    let way = Vec2::new(4.0, 3.0) / 5.0;
    step(&mut sim, vec![press(FROM + way * 1000.0)]);
    let t = sim.tick();
    let (_, flying) = sim.anchor_of(CASTER).unwrap();
    assert!(near(flying.to, FROM + way * 512.0), "{:?}", flying.to);
    assert_eq!(flying.lands_at, t + 32);
    for _ in 0..16 {
        step(&mut sim, Vec::new());
    }
    assert!(
        near(sim.anchor_of(CASTER).unwrap().0, FROM + way * 256.0),
        "halfway in 16 ticks"
    );
}

/// It is in flight until its last tick, and fizzles in it with its event, at its end; its cooldown runs on, and the
/// launch is refused while it flies and while the cooldown runs, accepted again once it ends.
#[test]
fn it_fizzles_at_its_end_and_the_cooldown_stays_spent() {
    let (_defs, mut sim) = game();
    let point = FROM + Vec2::new(0.0, 160.0);
    step(&mut sim, vec![press(point)]);
    let t = sim.tick();
    let lands_at = t + 10;
    while sim.tick() + 1 < lands_at {
        assert_eq!(fizzles(&step(&mut sim, Vec::new())), Vec::new());
        assert_eq!(
            refused(&sim, &press(point)),
            Some(Reject::CoolingDown),
            "in flight, cooling down"
        );
    }
    assert!(
        sim.anchor_of(CASTER).is_some(),
        "in flight through the tick before its last"
    );
    let events = step(&mut sim, Vec::new());
    assert_eq!(sim.tick(), lands_at);
    assert_eq!(fizzles(&events), vec![(CASTER, point)]);
    assert_eq!(sim.anchor_of(CASTER), None);
    assert!(sim.ability_cooldown(CASTER, KEY).is_some(), "the cooldown stays spent");
    assert_eq!(refused(&sim, &press(point)), Some(Reject::CoolingDown));
    while sim.tick() + 1 < t + COOLDOWN {
        step(&mut sim, Vec::new());
    }
    assert_eq!(
        refused(&sim, &press(point)),
        None,
        "ready from the tick its Cooldown after the launch"
    );
}

/// A Cooldown shorter than the flight: once it has run, a second launch is refused while the first flies.
#[test]
fn a_second_launch_is_refused_while_one_flies() {
    let (_defs, mut sim) = game_with(anchor(1.0, 5));
    let point = FROM + Vec2::new(100.0, 0.0);
    step(&mut sim, vec![press(point)]);
    assert_eq!(
        refused(&sim, &press(point)),
        Some(Reject::CoolingDown),
        "the cooldown first"
    );
    for _ in 0..10 {
        step(&mut sim, Vec::new());
    }
    assert_eq!(refused(&sim, &press(point)), Some(Reject::AnchorInFlight));
}

/// A unit that can't act launches nothing: in stasis, disabled or in a Transport's delay.
#[test]
fn it_is_refused_while_the_caster_cant_act() {
    let (_defs, mut sim) = game();
    let point = FROM + Vec2::new(100.0, 0.0);
    let until = sim.tick() + 50;
    let refused_with = |change: fn(&mut crate::object::Object, u32)| {
        let (_defs, mut sim) = game();
        change(sim.object_mut(CASTER).unwrap(), until);
        refused(&sim, &press(point))
    };
    assert_eq!(refused_with(|o, until| o.stasis = Some(until)), Some(Reject::InStasis));
    assert_eq!(
        refused_with(|o, until| { o.disabled = Some(crate::disable::Tether { caster: ENEMY, until }.into()) }),
        Some(Reject::Disabled)
    );
    assert_eq!(
        refused_with(|o, arrives| {
            o.transport = Some(crate::transport::Transport {
                caster: HORNET,
                arrives,
            })
        }),
        Some(Reject::LacksAbility)
    );
    assert_eq!(refused(&sim, &press(point)), None);
    step(&mut sim, vec![press(point)]);
    assert!(sim.anchor_of(CASTER).is_some());
}

/// A launch keeps the caster's orders: its move goes on.
#[test]
fn the_caster_s_move_goes_on_after_a_launch() {
    let (_defs, mut sim) = game();
    let away = OrderKind::Move(Target::Point(Vec2::new(900.0, 700.0)));
    let order = PlayerCommand {
        player: P1,
        command: Command::Order {
            units: vec![CASTER],
            kind: away,
            queue: false,
        },
    };
    step(&mut sim, vec![order]);
    step(&mut sim, Vec::new());
    let orders = sim.object(CASTER).unwrap().orders.clone();
    let x = sim.object(CASTER).unwrap().pos.x;
    step(&mut sim, vec![press(FROM + Vec2::new(0.0, 300.0))]);
    assert!(sim.anchor_of(CASTER).is_some());
    assert_eq!(sim.object(CASTER).unwrap().orders, orders, "its orders kept");
    for _ in 0..5 {
        step(&mut sim, Vec::new());
    }
    assert!(sim.object(CASTER).unwrap().pos.x > x, "walking on");
}

/// Its caster removed mid-flight, the anchor goes in that tick, and never fizzles.
#[test]
fn the_caster_removed_takes_its_anchor() {
    let (_defs, mut sim) = game();
    step(&mut sim, vec![press(FROM + Vec2::new(320.0, 0.0))]);
    step(&mut sim, Vec::new());
    let remove = PlayerCommand {
        player: P1,
        command: Command::Debug(DebugCommand::Remove { id: CASTER }),
    };
    step(&mut sim, vec![remove]);
    assert!(sim.object(CASTER).is_none());
    assert_eq!(sim.anchor_of(CASTER), None);
    for _ in 0..30 {
        assert_eq!(fizzles(&step(&mut sim, Vec::new())), Vec::new());
    }
}

/// Its caster Transported mid-flight, the anchor flies on unchanged, through the delay and after the arrival; the
/// caster launches nothing in the delay.
#[test]
fn the_caster_transported_leaves_its_anchor_flying_on() {
    let (_defs, mut sim) = game_with(anchor(4.0, COOLDOWN));
    let point = FROM + Vec2::new(0.0, 400.0);
    step(&mut sim, vec![press(point)]);
    let (_, flying) = sim.anchor_of(CASTER).unwrap();
    assert_eq!(flying.lands_at, flying.launched + 100);
    let transport = PlayerCommand {
        player: P1,
        command: Command::Ability {
            units: vec![HORNET],
            ability: Ability::CastOn {
                spell: OnUnitEffect::Transport,
                target: CASTER,
            },
        },
    };
    step(&mut sim, vec![transport]);
    assert!(sim.transport_of(CASTER).is_some(), "the Transport cast");
    let mut arrived = false;
    for _ in 0..DELAY + 2 {
        let events = step(&mut sim, Vec::new());
        arrived |= (events.iter()).any(|e| matches!(e, SimEvent::Transported { unit: CASTER, .. }));
        assert_eq!(sim.anchor_of(CASTER).map(|(_, a)| a), Some(flying), "unchanged");
    }
    assert!(arrived);
    assert!(sim.object(CASTER).unwrap().pos.distance(FROM) > 1000.0, "moved far off");
    let tick = sim.tick();
    assert_eq!(sim.anchor_of(CASTER).unwrap().0, flying.at(tick), "on its own line");
}

/// Mid-flight, it saves and loads equal, its hash the same, and fizzles alike.
#[test]
fn it_survives_save_and_load_mid_flight() {
    let (_defs, mut sim) = game();
    step(&mut sim, vec![press(FROM + Vec2::new(320.0, 0.0))]);
    for _ in 0..7 {
        step(&mut sim, Vec::new());
    }
    let mut loaded: Sim = serde_json::from_str(&serde_json::to_string(&sim).unwrap()).unwrap();
    assert_eq!(loaded.object(CASTER), sim.object(CASTER));
    assert_eq!(loaded.state_hash(), sim.state_hash());
    for _ in 0..20 {
        let ours = step(&mut sim, Vec::new());
        let theirs = step(&mut loaded, Vec::new());
        assert_eq!(fizzles(&ours), fizzles(&theirs));
        assert_eq!(loaded.anchor_of(CASTER), sim.anchor_of(CASTER));
    }
    assert_eq!(sim.anchor_of(CASTER), None);
    assert_eq!(loaded.state_hash(), sim.state_hash());
}

/// The anchor in flight is hashed: the same game with and without one differs.
#[test]
fn an_anchor_in_flight_is_hashed() {
    let (_defs, mut sim) = game();
    let before = sim.state_hash();
    let a = sim.object_mut(CASTER).unwrap();
    a.anchor = Some(Anchor::launch(&anchor(SPEED, COOLDOWN), FROM, FROM + Vec2::X, 1));
    assert_ne!(sim.state_hash(), before);
}
