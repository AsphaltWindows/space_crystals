//! The Overcharge through the whole sim (`crate::overcharge`), cast by a Sabre Legionnaire a test def gives the Shield
//! Battery's energy and cast (`factions/colonists/units/shield_battery.md > Placeholder stats`), on Rifle Legionnaires
//! a test def gives 40 MaxShields ([`game`]).

use glam::Vec2;

use super::*;
use crate::combat::{Hit, resolve};
use crate::command::{Ability, Command, PlayerCommand, TickInputs};
use crate::defs::test_defs::TestDef;
use crate::defs::{CastCost, CastTargets, ObjectKind, OnUnitDef, OnUnitEffect, PoolDef, PoolStart, Refill, SpellDef};
use crate::events::SimEvent;
use crate::ids::PlayerId;
use crate::orders::OrderKind;
use crate::player::Faction;
use crate::scenario::SpawnAt;
use crate::shape::Shape;
use crate::sim::Reject;
use crate::testing::ScenarioBuilder;
use crate::units::{SU_PER_GU, TilePos, secs};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
/// Player 1's Sabre Legionnaire with the cast.
const CASTER: ObjectId = ObjectId(1);
/// Player 1's Rifle Legionnaire within the cast's range.
const TARGET: ObjectId = ObjectId(2);
/// Player 1's Hornet, without Shields, within the range.
const BARE: ObjectId = ObjectId(3);
/// Player 1's Beacon, a structure with Shields.
const BEACON: ObjectId = ObjectId(4);
/// Player 1's Rifle Legionnaire out of the range.
const FAR: ObjectId = ObjectId(5);
/// Player 1's Drone within the range.
const DRONE: ObjectId = ObjectId(6);
/// Player 2's Rifle Legionnaire far off.
const ENEMY: ObjectId = ObjectId(7);
const BASE: f32 = 40.0;
const AMOUNT: f32 = 50.0;
const TIME: u32 = secs(20.0);

/// The game of the module docs, its caster with `energy` points, one tick in.
fn game(energy: f32) -> (Vec<TestDef>, Sim) {
    let mut caster = ObjectKind::SabreLegionnaire.def().clone();
    caster.energy = Some(PoolDef {
        max: 200.0,
        start: PoolStart::At(energy),
        refill: Refill::PerSecond(0.75),
        min: 0.0,
    });
    caster.unit.as_mut().unwrap().spells = Vec::leak(vec![SpellDef::OnUnit(OnUnitDef {
        effect: OnUnitEffect::Overcharge,
        cost: CastCost::Fixed(50.0),
        range: Some(6.0),
        targets: CastTargets::Own,
        time: TIME,
        amount: AMOUNT,
        cooldown: 0,
        bases: &[],
        gate: None,
        leash: None,
        queueable: true,
    })]);
    let mut rifle = ObjectKind::RifleLegionnaire.def().clone();
    rifle.max_shields = Some(BASE);
    let guards = vec![TestDef::set(caster), TestDef::set(rifle)];
    let at = |x: f32, y: f32| SpawnAt::Point(Vec2::new(x, y));
    let scenario = ScenarioBuilder::new(&format!("{}\n", ".".repeat(60)).repeat(22))
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Colonists)
        .spawn(ObjectKind::SabreLegionnaire, Some(P1), at(300.0, 700.0))
        .spawn(ObjectKind::RifleLegionnaire, Some(P1), at(420.0, 700.0))
        .spawn(ObjectKind::Hornet, Some(P1), at(420.0, 820.0))
        .spawn(ObjectKind::Beacon, Some(P1), SpawnAt::Tile(TilePos::new(2, 17)))
        .spawn(ObjectKind::RifleLegionnaire, Some(P1), at(1400.0, 700.0))
        .spawn(ObjectKind::Drone, Some(P1), at(560.0, 900.0))
        .spawn(ObjectKind::RifleLegionnaire, Some(P2), at(3500.0, 1300.0))
        .build();
    let mut sim = Sim::new(&scenario);
    step(&mut sim, Vec::new());
    (guards, sim)
}

fn command(command: Command) -> PlayerCommand {
    PlayerCommand { player: P1, command }
}

fn cast(target: ObjectId) -> PlayerCommand {
    let ability = Ability::CastOn {
        spell: OnUnitEffect::Overcharge,
        target,
    };
    command(Command::Ability {
        units: vec![CASTER],
        ability,
    })
}

fn step(sim: &mut Sim, commands: Vec<PlayerCommand>) -> Vec<SimEvent> {
    sim.step(&TickInputs { commands });
    sim.events().to_vec()
}

fn run(sim: &mut Sim, ticks: u32) {
    for _ in 0..ticks {
        step(sim, Vec::new());
    }
}

/// `id`'s Shields and MaxShields now.
fn shields(sim: &Sim, id: ObjectId) -> (f32, f32) {
    let o = sim.object(id).unwrap();
    (o.shields.unwrap(), o.max_shields().unwrap())
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

/// Its energy, points.
fn energy_of(sim: &Sim, id: ObjectId) -> f32 {
    sim.object(id).unwrap().energy.unwrap() as f32 / crate::energy::units(1.0) as f32
}

/// A single-target hit of `damage` on `id`, without modifiers (`combat::resolve`): the Shields take it first.
fn hit(sim: &mut Sim, id: ObjectId, damage: f32) {
    let o = sim.objects.get_mut(&id).unwrap();
    let taken = resolve(&Hit::single(CASTER, id, damage, 1.0, 0.0, 1.0), o.shields);
    o.shields = o.shields.map(|shields| shields - taken.shields);
    o.hp = o.hp.map(|hp| hp - taken.hp);
}

/// Casts on `target` in range: paid, and its buff at once.
fn cast_now(sim: &mut Sim, target: ObjectId) {
    let before = energy_of(sim, CASTER);
    step(sim, vec![cast(target)]);
    assert!(energy_of(sim, CASTER) < before - 49.0, "paid");
    assert_eq!(crate::overcharge::raise(sim.object(target).unwrap()), AMOUNT);
}

/// `factions/colonists/units/shield_battery.md > Overcharge`'s case: 40/40 to 90/90; a hit of 60 to 30/90,
/// regenerating toward 90; 20 seconds after the cast, 40 at most of 40.
#[test]
fn shields_rise_to_the_raised_maximum_regenerate_to_it_and_are_cut_at_the_wear_off() {
    let (_defs, mut sim) = game(50.0);
    assert_eq!(shields(&sim, TARGET), (BASE, BASE));
    cast_now(&mut sim, TARGET);
    assert_eq!(shields(&sim, TARGET), (90.0, 90.0));
    hit(&mut sim, TARGET, 60.0);
    assert_eq!(shields(&sim, TARGET), (30.0, 90.0));
    run(&mut sim, 80);
    assert!(
        near(shields(&sim, TARGET).0, 40.0),
        "0.125 a tick: {:?}",
        shields(&sim, TARGET)
    );
    run(&mut sim, 400);
    assert_eq!(shields(&sim, TARGET), (90.0, 90.0), "regenerated to the raised maximum");
    // The cast's frame and 318 more: still raised; the 320th, worn off.
    run(&mut sim, TIME - 2 - 480);
    assert_eq!(shields(&sim, TARGET), (90.0, 90.0));
    run(&mut sim, 1);
    assert_eq!(shields(&sim, TARGET), (BASE, BASE));
    assert!(sim.object(TARGET).unwrap().buffs.is_empty());
    run(&mut sim, 10);
    assert_eq!(shields(&sim, TARGET), (BASE, BASE));
}

/// A recast restarts the time and raises the Shields by the amount again, up to the raised maximum: never two.
#[test]
fn a_recast_restarts_the_time_and_raises_the_shields_again_up_to_the_maximum() {
    let (_defs, mut sim) = game(200.0);
    cast_now(&mut sim, TARGET);
    run(&mut sim, 200);
    hit(&mut sim, TARGET, 60.0);
    cast_now(&mut sim, TARGET);
    assert!(
        near(shields(&sim, TARGET).0, 80.125),
        "30, 50 and the tick's 0.125: {:?}",
        shields(&sim, TARGET)
    );
    cast_now(&mut sim, TARGET);
    assert_eq!(shields(&sim, TARGET), (90.0, 90.0), "never above it");
    assert_eq!(sim.object(TARGET).unwrap().buffs.len(), 1, "never two");
    // 320 frames from the last cast, not the first.
    run(&mut sim, TIME - 2);
    assert_eq!(shields(&sim, TARGET), (90.0, 90.0));
    run(&mut sim, 1);
    assert_eq!(shields(&sim, TARGET), (BASE, BASE));
}

/// At the wear-off, Shields below the base maximum stay as they are.
#[test]
fn a_wear_off_leaves_shields_below_the_base_maximum() {
    let (_defs, mut sim) = game(50.0);
    cast_now(&mut sim, TARGET);
    run(&mut sim, TIME - 10);
    hit(&mut sim, TARGET, 85.0);
    run(&mut sim, 9);
    let (left, max) = shields(&sim, TARGET);
    assert_eq!(max, BASE);
    assert!(near(left, 5.0 + 0.125 * 9.0), "{left}");
}

/// The gate refuses a caster short of energy, an enemy, an own unit without Shields and a structure; out of range,
/// the caster closes in and casts.
#[test]
fn the_gate_refuses_what_it_does_not_take_and_out_of_range_the_caster_closes_in() {
    let (_defs, sim) = game(49.0);
    let refused = |sim: &Sim, target| sim.validate(&cast(target)).err();
    assert_eq!(refused(&sim, TARGET), Some(Reject::NotEnoughEnergy), "50 of 49");
    drop(_defs);
    let (_defs, mut sim) = game(200.0);
    let refused = |sim: &Sim, target| sim.validate(&cast(target)).err();
    assert_eq!(refused(&sim, ENEMY), Some(Reject::InvalidCastTarget), "an enemy");
    assert_eq!(refused(&sim, BARE), Some(Reject::InvalidCastTarget), "without Shields");
    assert_eq!(refused(&sim, BEACON), Some(Reject::InvalidCastTarget), "a structure");
    assert_eq!(refused(&sim, TARGET), None);
    let before = energy_of(&sim, CASTER);
    step(&mut sim, vec![cast(FAR)]);
    assert!(sim.object(FAR).unwrap().buffs.is_empty(), "out of range");
    assert!(energy_of(&sim, CASTER) >= before, "not paid yet");
    let start = sim.object(CASTER).unwrap().pos;
    for _ in 0..2000 {
        if !sim.object(FAR).unwrap().buffs.is_empty() {
            break;
        }
        step(&mut sim, Vec::new());
    }
    assert_eq!(shields(&sim, FAR), (90.0, 90.0));
    let shape = |id| Shape::on_map(sim.object(id).unwrap(), &sim.map);
    assert!(shape(CASTER).gap(&shape(FAR)) <= 6.0 * SU_PER_GU);
    assert!(sim.object(CASTER).unwrap().pos.distance(start) > 500.0, "it closed in");
}

/// A Legionnaire converting its weapon under it keeps it (`overcharge::holds`): the new form has the raised maximum
/// and the time left, and it wears off on schedule.
#[test]
fn a_unit_converting_its_weapon_keeps_it() {
    let (_defs, mut sim) = game(50.0);
    cast_now(&mut sim, TARGET);
    let until = sim.object(TARGET).unwrap().buffs[0].until;
    run(&mut sim, 100);
    let convert = command(Command::Ability {
        units: vec![TARGET],
        ability: Ability::Convert,
    });
    step(&mut sim, vec![convert]);
    let o = sim.object(TARGET).unwrap();
    assert_eq!(o.kind, ObjectKind::SabreLegionnaire);
    assert_eq!(o.buffs[0].until, until, "the time left");
    let base = ObjectKind::SabreLegionnaire.def().max_shields.unwrap();
    assert_eq!(shields(&sim, TARGET), (base + AMOUNT, base + AMOUNT));
    // As uninterrupted: the cast's frame and 318 more, still raised (100 frames and the conversion's already passed).
    run(&mut sim, TIME - 2 - 101);
    assert_eq!(shields(&sim, TARGET).1, base + AMOUNT, "not yet");
    run(&mut sim, 1);
    assert_eq!(shields(&sim, TARGET), (base, base), "worn off");
}

/// A Drone deploying into a Beacon under it loses it as it becomes the Beacon (`overcharge::holds`): its Shields no
/// higher than the Beacon's maximum at that moment.
#[test]
fn a_drone_deploying_into_a_beacon_loses_it() {
    let (_defs, mut sim) = game(50.0);
    let base = ObjectKind::Drone.def().max_shields.unwrap();
    cast_now(&mut sim, DRONE);
    assert_eq!(shields(&sim, DRONE), (base + AMOUNT, base + AMOUNT));
    let deploy = OrderKind::Deploy {
        origin: TilePos::new(8, 14),
    };
    let order = command(Command::Order {
        units: vec![DRONE],
        kind: deploy,
        queue: false,
    });
    step(&mut sim, vec![order]);
    let mut frames = 2;
    while sim.object(DRONE).unwrap().kind != ObjectKind::Beacon {
        assert_eq!(crate::overcharge::raise(sim.object(DRONE).unwrap()), AMOUNT);
        assert!(frames < TIME, "deployed under it");
        step(&mut sim, Vec::new());
        frames += 1;
    }
    let o = sim.object(DRONE).unwrap();
    assert!(o.buffs.is_empty(), "ended");
    let beacon = o.max_shields().unwrap();
    assert!(beacon <= ObjectKind::Beacon.def().max_shields.unwrap());
    assert!(o.shields.unwrap() <= beacon);
}

/// Saved and loaded mid-buff: the same state and hash, then and at the wear-off.
#[test]
fn an_overcharge_under_way_survives_save_and_load() {
    let (_defs, mut sim) = game(50.0);
    cast_now(&mut sim, TARGET);
    run(&mut sim, 100);
    hit(&mut sim, TARGET, 60.0);
    let mut loaded: Sim = serde_json::from_str(&serde_json::to_string(&sim).unwrap()).unwrap();
    assert_eq!(loaded.object(TARGET).unwrap().buffs, sim.object(TARGET).unwrap().buffs);
    assert_eq!(shields(&loaded, TARGET), (30.0, 90.0));
    assert_eq!(loaded.state_hash(), sim.state_hash());
    run(&mut loaded, TIME);
    run(&mut sim, TIME);
    assert_eq!(shields(&loaded, TARGET), (BASE, BASE));
    assert_eq!(loaded.state_hash(), sim.state_hash());
}

fn move_to(x: f32, y: f32) -> PlayerCommand {
    command(Command::Order {
        units: vec![CASTER],
        kind: OrderKind::Move(crate::orders::Target::Point(Vec2::new(x, y))),
        queue: false,
    })
}

/// The kind of `CASTER`'s current order, if any.
fn current(sim: &Sim) -> Option<OrderKind> {
    let orders = sim.object(CASTER).unwrap().orders.as_ref()?;
    orders.current.as_ref().map(|active| active.order.kind)
}

/// `systems/mechanics/energy_and_effects.md > Cast archetypes > Targeted unit cast` (Casting and the caster's orders):
/// driving across the map, the caster overcharges a unit within range at once and drives on to its destination.
#[test]
fn a_cast_in_range_keeps_the_casters_orders() {
    let (_defs, mut sim) = game(200.0);
    let to = Vec2::new(2400.0, 1100.0);
    step(&mut sim, vec![move_to(to.x, to.y)]);
    run(&mut sim, 3);
    cast_now(&mut sim, TARGET);
    assert!(matches!(current(&sim), Some(OrderKind::Move(_))), "its Move kept");
    let at_cast = sim.object(CASTER).unwrap().pos;
    run(&mut sim, 1200);
    let pos = sim.object(CASTER).unwrap().pos;
    assert!(pos.distance(to) < 100.0, "it drove on: {pos}");
    assert!(pos.distance(at_cast) > 1500.0);
}

/// Out of range, the cast replaces the caster's orders: off its route, it drives until in range, casts and stays there.
#[test]
fn a_cast_out_of_range_replaces_the_orders_and_the_caster_stays_after() {
    let (_defs, mut sim) = game(200.0);
    step(&mut sim, vec![move_to(300.0, 1300.0)]);
    run(&mut sim, 3);
    step(&mut sim, vec![cast(FAR)]);
    assert!(
        matches!(current(&sim), Some(OrderKind::CastOn { .. })),
        "the approach replaced its Move"
    );
    for _ in 0..2000 {
        if !sim.object(FAR).unwrap().buffs.is_empty() {
            break;
        }
        step(&mut sim, Vec::new());
    }
    assert_eq!(shields(&sim, FAR), (90.0, 90.0));
    assert_eq!(current(&sim), None, "no orders left");
    let orders = sim.object(CASTER).unwrap().orders.as_ref();
    assert!(orders.is_none_or(|orders| orders.queue.is_empty()));
    let at_cast = sim.object(CASTER).unwrap().pos;
    run(&mut sim, 60);
    assert!(sim.object(CASTER).unwrap().pos.distance(at_cast) < 1.0, "it stays");
}

/// On its way to a far target, given a cast on a unit within range: it casts that at once and stops, the far cast
/// dropped.
#[test]
fn a_cast_in_range_replaces_a_cast_approach_and_the_caster_stops() {
    let (_defs, mut sim) = game(200.0);
    step(&mut sim, vec![cast(FAR)]);
    run(&mut sim, 5);
    assert!(matches!(current(&sim), Some(OrderKind::CastOn { .. })), "on its way");
    let before = energy_of(&sim, CASTER);
    let events = step(&mut sim, vec![cast(TARGET)]);
    let casts = (events.iter()).filter(|e| matches!(e, SimEvent::CastOn { .. }));
    assert_eq!(casts.count(), 1, "at once");
    assert_eq!(crate::overcharge::raise(sim.object(TARGET).unwrap()), AMOUNT);
    assert!(energy_of(&sim, CASTER) < before - 49.0, "paid");
    assert_eq!(current(&sim), None, "the far cast dropped");
    run(&mut sim, 10);
    let at = sim.object(CASTER).unwrap().pos;
    run(&mut sim, TIME - 20);
    assert!(sim.object(CASTER).unwrap().pos.distance(at) < 1.0, "it stopped");
    assert!(
        sim.object(FAR).unwrap().buffs.is_empty(),
        "the far unit isn't overcharged"
    );
}
