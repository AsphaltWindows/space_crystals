//! Casts on itself through the whole sim (`sim/cast_self.rs`), on a Sabre Legionnaire that a test def gives no energy
//! pool and a free self-cast stasis with a cooldown ([`game`]), beside player 2's Rifle Legionnaire and player 1's.

use glam::Vec2;

use super::*;
use crate::command::{Ability, Command, PlayerCommand, TickInputs};
use crate::defs::test_defs::TestDef;
use crate::defs::{CastCost, OnUnitEffect, SpellDef};
use crate::events::SimEvent;
use crate::ids::PlayerId;
use crate::orders::{OrderKind, Target};
use crate::player::Faction;
use crate::scenario::SpawnAt;
use crate::testing::ScenarioBuilder;
use crate::testing::invariants::Invariants;

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
/// Player 1's caster.
const CASTER: ObjectId = ObjectId(1);
/// Player 2's Rifle Legionnaire, within its range of the caster.
const ENEMY: ObjectId = ObjectId(2);
/// Player 1's Rifle Legionnaire, without the cast.
const PLAIN: ObjectId = ObjectId(3);

/// The stasis's time, ticks.
const TIME: u32 = 20;
/// Its Cooldown, ticks.
const COOLDOWN: u32 = 50;

const KEY: SpellKey = SpellKey::OnSelf(OnSelfEffect::Stasis);
const PRESS: Ability = Ability::CastSelf {
    spell: OnSelfEffect::Stasis,
};

fn self_stasis(cost: CastCost, time: u32, cooldown: u32) -> SpellDef {
    SpellDef::OnSelf(OnSelfDef {
        effect: OnSelfEffect::Stasis,
        gate: None,
        flying_only: false,
        cost,
        time,
        cooldown,
    })
}

/// The game of the module docs, its cast's time `time`, one tick in.
fn game_with(time: u32) -> (Vec<TestDef>, Sim) {
    let mut caster = ObjectKind::SabreLegionnaire.def().clone();
    caster.energy = None;
    caster.unit.as_mut().unwrap().spells = Vec::leak(vec![self_stasis(CastCost::Free, time, COOLDOWN)]);
    let defs = vec![TestDef::set(caster)];
    let at = |x: f32, y: f32| SpawnAt::Point(Vec2::new(x, y));
    let builder = ScenarioBuilder::new(&format!("{}\n", ".".repeat(60)).repeat(22))
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Colonists)
        .spawn(ObjectKind::SabreLegionnaire, Some(P1), at(300.0, 700.0))
        .spawn(ObjectKind::RifleLegionnaire, Some(P2), at(420.0, 700.0))
        .spawn(ObjectKind::RifleLegionnaire, Some(P1), at(300.0, 820.0));
    let mut sim = Sim::new(&builder.build());
    step(&mut sim, Vec::new());
    (defs, sim)
}

fn game() -> (Vec<TestDef>, Sim) {
    game_with(TIME)
}

fn press(units: Vec<ObjectId>) -> PlayerCommand {
    PlayerCommand {
        player: P1,
        command: Command::Ability { units, ability: PRESS },
    }
}

fn order(player: PlayerId, unit: ObjectId, kind: OrderKind, queue: bool) -> PlayerCommand {
    PlayerCommand {
        player,
        command: Command::Order {
            units: vec![unit],
            kind,
            queue,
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

fn hits_on(events: &[SimEvent], id: ObjectId) -> usize {
    (events.iter())
        .filter(|e| matches!(e, SimEvent::Hit { target, .. } if *target == id))
        .count()
}

/// Cast in tick `t` while it walks off and its enemy fires at it: it is in stasis from `t` for exactly its time, held
/// where it is, every hit doing nothing; its Move dropped at the press (`SimEvent::OrderDropped`), it is idle when
/// released at the end of its last tick (`factions/colonists/units/psion.md > Preservation`).
#[test]
fn it_is_held_for_exactly_its_time_untouched_and_idle_after() {
    let (_defs, mut sim) = game();
    let away = OrderKind::Move(Target::Point(Vec2::new(300.0, 1300.0)));
    step(
        &mut sim,
        vec![
            order(P1, CASTER, away, false),
            order(P2, ENEMY, OrderKind::Attack(CASTER), false),
        ],
    );
    let events = step(&mut sim, vec![press(vec![CASTER])]);
    let t = sim.tick();
    assert_eq!(sim.stasis_of(CASTER), Some(t + TIME), "in stasis from the cast's tick");
    let o = sim.object(CASTER).unwrap();
    let (pos, hp, shields) = (o.pos, o.hp, o.shields);
    assert!(idle(&sim), "its orders dropped at the press");
    assert_eq!(dropped(&events, CASTER), vec![away], "its Move dropped, with its event");
    let mut hits = 0;
    for k in 1..TIME {
        let events = step(&mut sim, Vec::new());
        hits += hits_on(&events, CASTER);
        let o = sim.object(CASTER).unwrap();
        assert_eq!(o.stasis.is_some(), k < TIME - 1, "tick t + {k}: released at its end");
        assert_eq!((o.pos, o.hp, o.shields), (pos, hp, shields), "tick t + {k}");
    }
    assert_eq!(hits, 0, "a hit does nothing: no Hit");
    assert_eq!(sim.stasis_of(CASTER), None, "released at the end of tick t + time - 1");
    for _ in 0..4 {
        step(&mut sim, Vec::new());
    }
    assert!(idle(&sim), "idle after");
    // Its old goal lies south; idle, it may still close on the enemy Rifle Legionnaire by itself.
    assert!(sim.object(CASTER).unwrap().pos.y <= pos.y + 1.0, "not walking on south");
}

/// The orders of `unit`'s dropped in `events` (`SimEvent::OrderDropped`), in order.
fn dropped(events: &[SimEvent], unit: ObjectId) -> Vec<OrderKind> {
    (events.iter())
        .filter_map(|e| match e {
            SimEvent::OrderDropped { unit: u, order } if *u == unit => Some(*order),
            _ => None,
        })
        .collect()
}

/// Whether the caster has no order, current or queued.
fn idle(sim: &Sim) -> bool {
    (sim.object(CASTER).unwrap().orders.as_ref())
        .is_some_and(|orders| orders.current.is_none() && orders.queue.is_empty())
}

/// A Move given to it in its stasis is refused (`Reject::InStasis`); given to it and another unit, the other moves, and
/// it takes nothing: idle when its stasis ends.
#[test]
fn a_move_given_in_its_stasis_is_refused_and_a_group_leaves_it_out() {
    let (_defs, mut sim) = game();
    step(&mut sim, vec![press(vec![CASTER])]);
    let back = OrderKind::Move(Target::Point(Vec2::new(300.0, 300.0)));
    assert_eq!(
        refused(&sim, &order(P1, CASTER, back, false)),
        Some(Reject::InStasis),
        "alone"
    );
    assert_eq!(
        refused(&sim, &order(P1, CASTER, back, true)),
        Some(Reject::InStasis),
        "alone, with Shift"
    );
    let group = PlayerCommand {
        player: P1,
        command: Command::Order {
            units: vec![CASTER, PLAIN],
            kind: back,
            queue: false,
        },
    };
    assert_eq!(refused(&sim, &group), None, "a group with another unit");
    let (pos, plain) = (sim.object(CASTER).unwrap().pos, sim.object(PLAIN).unwrap().pos);
    step(&mut sim, vec![group]);
    assert!(idle(&sim), "left out");
    while sim.stasis_of(CASTER).is_some() {
        step(&mut sim, Vec::new());
    }
    assert!(sim.object(PLAIN).unwrap().pos.y < plain.y, "the other moves");
    for _ in 0..4 {
        step(&mut sim, Vec::new());
    }
    assert!(idle(&sim), "idle after");
    assert!(sim.object(CASTER).unwrap().pos.y >= pos.y - 1.0, "not walking north");
}

/// Any stasis drops its orders, whatever its source: a Stasis Shield's (`Sim::stasis`) on a walking unit drops its Move
/// with its event, and it stands idle afterwards; a unit with no orders raises no event.
#[test]
fn a_stasis_from_any_source_drops_its_orders() {
    let (_defs, mut sim) = game();
    let away = OrderKind::Move(Target::Point(Vec2::new(300.0, 1300.0)));
    step(&mut sim, vec![order(P1, CASTER, away, false)]);
    let before = sim.events().len();
    sim.stasis(CASTER, TIME);
    sim.stasis(PLAIN, TIME);
    let events = sim.events()[before..].to_vec();
    assert_eq!(dropped(&events, CASTER), vec![away], "its Move dropped, with its event");
    assert_eq!(dropped(&events, PLAIN), Vec::new(), "no orders, no event");
    assert!(idle(&sim), "nothing left");
    let pos = sim.object(CASTER).unwrap().pos;
    while sim.stasis_of(CASTER).is_some() {
        step(&mut sim, Vec::new());
    }
    assert_eq!(sim.object(CASTER).unwrap().pos, pos, "held");
    for _ in 0..4 {
        step(&mut sim, Vec::new());
    }
    assert!(idle(&sim), "idle after");
    assert!(sim.object(CASTER).unwrap().pos.y <= pos.y + 1.0, "not walking on south");
}

/// Refused in its stasis (`Reject::InStasis`), then while its cooldown runs (`Reject::CoolingDown`), its presses
/// casting nothing: its cooldown paused in its own stasis, it is cast again in tick `t + time + cooldown`.
#[test]
fn it_waits_out_its_stasis_and_its_cooldown() {
    let (_defs, mut sim) = game();
    step(&mut sim, vec![press(vec![CASTER])]);
    let t = sim.tick();
    let paused = Some((COOLDOWN, COOLDOWN));
    assert_eq!(
        sim.ability_cooldown(CASTER, KEY),
        paused,
        "started at the cast, paused in its stasis"
    );
    for k in 1..TIME + COOLDOWN {
        let why = if k < TIME {
            Reject::InStasis
        } else {
            Reject::CoolingDown
        };
        assert_eq!(refused(&sim, &press(vec![CASTER])), Some(why), "tick t + {k}");
        step(&mut sim, vec![press(vec![CASTER])]);
        assert_eq!(sim.stasis_of(CASTER).is_some(), k < TIME - 1, "tick t + {k}");
    }
    assert_eq!(sim.ability_cooldown(CASTER, KEY), None);
    assert_eq!(refused(&sim, &press(vec![CASTER])), None);
    step(&mut sim, vec![press(vec![CASTER])]);
    assert_eq!(sim.tick(), t + TIME + COOLDOWN);
    assert_eq!(sim.stasis_of(CASTER), Some(sim.tick() + TIME), "cast again");
}

/// A free cast by a unit without an energy pool is cast, and spends nothing; a unit without the cast is refused, and
/// one of several with it is cast by those that may.
#[test]
fn a_free_cast_needs_no_energy_pool_and_each_unit_casts() {
    let (_defs, mut sim) = game();
    assert_eq!(refused(&sim, &press(vec![PLAIN])), Some(Reject::LacksAbility));
    assert_eq!(sim.object(CASTER).unwrap().energy, None);
    step(&mut sim, vec![press(vec![CASTER, PLAIN])]);
    assert!(sim.stasis_of(CASTER).is_some());
    assert_eq!(sim.stasis_of(PLAIN), None);
    assert_eq!(sim.object(CASTER).unwrap().energy, None);
}

/// A cast that costs energy is refused without it, nothing started, and spends it at the cast.
#[test]
fn a_cast_with_a_cost_spends_it() {
    let (_defs, mut sim) = game();
    let mut caster = ObjectKind::SabreLegionnaire.def().clone();
    caster.energy = Some(crate::defs::PoolDef {
        max: 100.0,
        start: crate::defs::PoolStart::At(30.0),
        refill: crate::defs::Refill::PerSecond(0.0),
        min: 0.0,
    });
    caster.unit.as_mut().unwrap().spells = Vec::leak(vec![self_stasis(CastCost::Fixed(40.0), TIME, COOLDOWN)]);
    let _defs = TestDef::set(caster);
    sim.object_mut(CASTER).unwrap().energy = Some(crate::energy::units(30.0));
    assert_eq!(refused(&sim, &press(vec![CASTER])), Some(Reject::NotEnoughEnergy));
    step(&mut sim, vec![press(vec![CASTER])]);
    assert_eq!(sim.stasis_of(CASTER), None);
    assert_eq!(sim.ability_cooldown(CASTER, KEY), None, "nothing started");
    sim.object_mut(CASTER).unwrap().energy = Some(crate::energy::units(50.0));
    step(&mut sim, vec![press(vec![CASTER])]);
    assert!(sim.stasis_of(CASTER).is_some());
    assert_eq!(sim.object(CASTER).unwrap().energy, Some(crate::energy::units(10.0)));
}

/// A press without Shift while orders are queued is cast at once, and drops them all, each with its event, adding
/// nothing.
#[test]
fn a_press_behind_queued_orders_casts_at_once_and_clears_them() {
    let (_defs, mut sim) = game();
    let to = |y: f32| OrderKind::Move(Target::Point(Vec2::new(300.0, y)));
    step(
        &mut sim,
        vec![
            order(P1, CASTER, to(1000.0), false),
            order(P1, CASTER, to(1200.0), true),
        ],
    );
    let orders = sim.object(CASTER).unwrap().orders.clone();
    assert!(orders.as_ref().is_some_and(|orders| !orders.queue.is_empty()), "queued");
    let events = step(&mut sim, vec![press(vec![CASTER])]);
    assert!(sim.stasis_of(CASTER).is_some(), "at once");
    assert!(idle(&sim), "dropped, nothing queued");
    assert_eq!(
        dropped(&events, CASTER),
        vec![to(1000.0), to(1200.0)],
        "each with its event"
    );
}

/// Move A, Shift Preservation, Shift Move B: at A it enters stasis, and Move B is dropped (`SimEvent::OrderDropped`),
/// so that it is idle when its stasis ends; its cooldown starts at the cast, not at the order.
#[test]
fn a_queued_stasis_at_its_turn_drops_the_orders_behind_it() {
    let (_defs, mut sim) = game();
    let a = Vec2::new(300.0, 900.0);
    let b = OrderKind::Move(Target::Point(Vec2::new(300.0, 1300.0)));
    let queued = OrderKind::CastSelf {
        spell: OnSelfEffect::Stasis,
    };
    step(
        &mut sim,
        vec![
            order(P1, CASTER, OrderKind::Move(Target::Point(a)), false),
            order(P1, CASTER, queued, true),
            order(P1, CASTER, b, true),
        ],
    );
    assert_eq!(
        sim.object(CASTER).unwrap().orders.as_ref().unwrap().queue.len(),
        2,
        "both queued"
    );
    assert_eq!(
        ability_cooldown::left(sim.object(CASTER).unwrap(), KEY),
        None,
        "no cooldown at the order"
    );
    let mut dropped = Vec::new();
    for _ in 0..200 {
        let events = step(&mut sim, Vec::new());
        dropped.extend(events.iter().filter_map(|e| match e {
            SimEvent::OrderDropped { unit, order } if *unit == CASTER => Some(*order),
            _ => None,
        }));
        if sim.stasis_of(CASTER).is_some() {
            break;
        }
    }
    let o = sim.object(CASTER).unwrap();
    assert!(o.stasis.is_some(), "it entered stasis");
    assert!(o.pos.distance(a) < 16.0, "at A: {}", o.pos);
    assert_eq!(dropped, vec![b], "Move B dropped");
    assert!(idle(&sim), "nothing left");
    let pos = o.pos;
    for _ in 0..TIME + 4 {
        step(&mut sim, Vec::new());
    }
    assert_eq!(sim.stasis_of(CASTER), None);
    assert!(idle(&sim), "idle after");
    // Its old goal lies south; idle, it may still close on the enemy Rifle Legionnaire by itself.
    assert!(sim.object(CASTER).unwrap().pos.y <= pos.y + 1.0, "not walking on south");
}

/// A queued stasis whose cooldown isn't ready at its turn is dropped with the refusal feedback, nothing started, and
/// the orders behind it go on.
#[test]
fn a_queued_stasis_cooling_down_at_its_turn_is_dropped() {
    let (_defs, mut sim) = game();
    let queued = OrderKind::CastSelf {
        spell: OnSelfEffect::Stasis,
    };
    step(&mut sim, vec![press(vec![CASTER])]);
    for _ in 0..TIME {
        step(&mut sim, Vec::new());
    }
    assert_eq!(sim.stasis_of(CASTER), None);
    let left = ability_cooldown::left(sim.object(CASTER).unwrap(), KEY).unwrap();
    let away = OrderKind::Move(Target::Point(Vec2::new(300.0, 1300.0)));
    assert_eq!(
        refused(&sim, &order(P1, CASTER, queued, true)),
        None,
        "queued while cooling down"
    );
    let events = step(
        &mut sim,
        vec![order(P1, CASTER, queued, true), order(P1, CASTER, away, true)],
    );
    let drop = SimEvent::OrderDropped {
        unit: CASTER,
        order: queued,
    };
    assert!(events.contains(&drop), "dropped at its turn");
    assert_eq!(sim.stasis_of(CASTER), None, "no stasis");
    assert_eq!(
        ability_cooldown::left(sim.object(CASTER).unwrap(), KEY),
        Some(left - 1),
        "nothing started"
    );
    let y = sim.object(CASTER).unwrap().pos.y;
    for _ in 0..4 {
        step(&mut sim, Vec::new());
    }
    assert!(sim.object(CASTER).unwrap().pos.y > y, "the Move behind it runs");
    assert_eq!(
        refused(&sim, &order(P1, CASTER, queued, false)),
        Some(Reject::CoolingDown),
        "without Shift, judged at the press"
    );
}

/// In stasis and cooling down, it saves and loads equal, its hash the same, and goes on alike.
#[test]
fn it_survives_save_and_load_in_stasis_and_cooling_down() {
    let (_defs, mut sim) = game();
    step(&mut sim, vec![press(vec![CASTER])]);
    step(&mut sim, Vec::new());
    let mut loaded: Sim = serde_json::from_str(&serde_json::to_string(&sim).unwrap()).unwrap();
    assert_eq!(loaded.object(CASTER), sim.object(CASTER));
    assert_eq!(loaded.state_hash(), sim.state_hash());
    for _ in 0..TIME + COOLDOWN {
        step(&mut sim, vec![press(vec![CASTER])]);
        step(&mut loaded, vec![press(vec![CASTER])]);
        assert_eq!(sim.stasis_of(CASTER), loaded.stasis_of(CASTER));
    }
    assert_eq!(loaded.state_hash(), sim.state_hash());
}

/// X1 (`testing::invariants`) bounds a stasis by the longest of every source: a cast on itself longer than any Stasis
/// Shield's passes it, tick by tick.
#[test]
fn a_self_stasis_longer_than_any_stasis_shield_keeps_x1() {
    let shield = (ObjectKind::ShieldBattery.def().unit.as_ref().unwrap().spells.iter())
        .filter_map(|spell| spell.on_unit(OnUnitEffect::Stasis))
        .map(|cast| cast.time)
        .max()
        .unwrap();
    let time = shield + 100;
    let (_defs, mut sim) = game_with(time);
    let mut invariants = Invariants::new(&sim);
    for k in 0..time + 2 {
        let inputs = TickInputs {
            commands: if k == 0 { vec![press(vec![CASTER])] } else { Vec::new() },
        };
        sim.step(&inputs);
        if let Err(violation) = invariants.check(&sim, &inputs) {
            panic!("tick {}: {violation:?}", sim.tick());
        }
    }
    assert_eq!(sim.stasis_of(CASTER), None);
}
