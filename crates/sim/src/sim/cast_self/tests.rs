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
/// where it is, every hit doing nothing; released at the end of its last tick, it walks on with the order it had.
#[test]
fn it_is_held_for_exactly_its_time_untouched_and_walks_on_after() {
    let (_defs, mut sim) = game();
    let away = OrderKind::Move(Target::Point(Vec2::new(300.0, 1300.0)));
    step(
        &mut sim,
        vec![
            order(P1, CASTER, away, false),
            order(P2, ENEMY, OrderKind::Attack(CASTER), false),
        ],
    );
    step(&mut sim, vec![press(vec![CASTER])]);
    let t = sim.tick();
    assert_eq!(sim.stasis_of(CASTER), Some(t + TIME), "in stasis from the cast's tick");
    let o = sim.object(CASTER).unwrap();
    let (pos, hp, shields, orders) = (o.pos, o.hp, o.shields, o.orders.clone());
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
    assert_eq!(sim.object(CASTER).unwrap().orders, orders, "its orders kept");
    for _ in 0..4 {
        step(&mut sim, Vec::new());
    }
    assert!(sim.object(CASTER).unwrap().pos.y > pos.y, "walks on");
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

/// Not queueable (`systems/mechanics/energy_and_effects.md > Queueing`): no order carries it, so a press while orders
/// are queued with Shift is cast at once and adds nothing to them.
#[test]
fn a_press_behind_queued_orders_casts_at_once_and_queues_nothing() {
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
    step(&mut sim, vec![press(vec![CASTER])]);
    assert!(sim.stasis_of(CASTER).is_some(), "at once");
    assert_eq!(sim.object(CASTER).unwrap().orders, orders, "nothing queued");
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
