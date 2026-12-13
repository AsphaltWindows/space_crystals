//! Stasis through the whole sim (`crate::stasis`), cast by two Sabre Legionnaires a test def gives the Shield
//! Battery's energy and Stasis Shield (`factions/colonists/units/shield_battery.md > Placeholder stats`), their energy
//! full, on player 2's Assault Bike, a turreted vehicle a test def makes hard to kill, which a Rifle Legionnaire and a
//! Grenadier of player 1's attack ([`game`]).

use glam::Vec2;

use super::*;
use crate::command::{Ability, Command, PlayerCommand, TickInputs};
use crate::defs::test_defs::TestDef;
use crate::defs::{CastCost, CastTargets, ObjectKind, OnUnitDef, OnUnitEffect, PoolDef, PoolStart, Refill, SpellDef};
use crate::events::SimEvent;
use crate::ids::PlayerId;
use crate::orders::{Auto, OrderKind, Target};
use crate::player::Faction;
use crate::scenario::SpawnAt;
use crate::sim::Reject;
use crate::testing::ScenarioBuilder;
use crate::transport::Transport;
use crate::units::TilePos;

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
/// Player 1's Sabre Legionnaires with the cast.
const CASTER: ObjectId = ObjectId(1);
const SECOND: ObjectId = ObjectId(2);
/// Player 2's Assault Bike within the cast's range.
const BIKE: ObjectId = ObjectId(3);
/// Player 1's Rifle Legionnaire, a single-target attacker, and Grenadier, an area one, in range of the Bike.
const RIFLE: ObjectId = ObjectId(4);
const GRENADIER: ObjectId = ObjectId(5);
/// Player 1's Beacon.
const BEACON: ObjectId = ObjectId(6);
/// Player 2's Rifle Legionnaire far out of sight.
const FAR_ENEMY: ObjectId = ObjectId(7);
/// Player 1's Rifle Legionnaire within the range.
const OWN: ObjectId = ObjectId(8);
const TIME: u32 = 128;

/// The game of the module docs, one tick in.
fn game() -> (Vec<TestDef>, Sim) {
    let mut bike = ObjectKind::AssaultBike.def().clone();
    bike.max_hp = Some(5000.0);
    let defs = vec![caster(), TestDef::set(bike)];
    let at = |x: f32, y: f32| SpawnAt::Point(Vec2::new(x, y));
    let scenario = ScenarioBuilder::new(&format!("{}\n", ".".repeat(60)).repeat(22))
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Syndicate)
        .spawn(ObjectKind::SabreLegionnaire, Some(P1), at(300.0, 700.0))
        .spawn(ObjectKind::SabreLegionnaire, Some(P1), at(300.0, 800.0))
        .spawn(ObjectKind::AssaultBike, Some(P2), at(600.0, 700.0))
        .spawn(ObjectKind::RifleLegionnaire, Some(P1), at(750.0, 620.0))
        .spawn(ObjectKind::Grenadier, Some(P1), at(760.0, 780.0))
        .spawn(ObjectKind::Beacon, Some(P1), SpawnAt::Tile(TilePos::new(2, 17)))
        .spawn(ObjectKind::RifleLegionnaire, Some(P2), at(3500.0, 1300.0))
        .spawn(ObjectKind::RifleLegionnaire, Some(P1), at(420.0, 900.0))
        .build();
    let mut sim = Sim::new(&scenario);
    step(&mut sim, Vec::new());
    (defs, sim)
}

/// The module docs' caster: a Sabre Legionnaire with the Shield Battery's energy, full and not regenerating, and its
/// Stasis Shield.
fn caster() -> TestDef {
    let mut caster = ObjectKind::SabreLegionnaire.def().clone();
    caster.energy = Some(PoolDef {
        max: 200.0,
        start: PoolStart::At(200.0),
        refill: Refill::PerSecond(0.0),
        min: 0.0,
    });
    caster.unit.as_mut().unwrap().spells = Vec::leak(vec![SpellDef::OnUnit(OnUnitDef {
        effect: OnUnitEffect::Stasis,
        cost: CastCost::Fixed(100.0),
        range: Some(7.0),
        targets: CastTargets::Any,
        time: TIME,
        amount: 0.0,
        cooldown: 0,
        bases: &[],
        leash: None,
        queueable: true,
    })]);
    TestDef::set(caster)
}

fn cast_by(caster: ObjectId, target: ObjectId) -> PlayerCommand {
    let ability = Ability::CastOn {
        spell: OnUnitEffect::Stasis,
        target,
    };
    PlayerCommand {
        player: P1,
        command: Command::Ability {
            units: vec![caster],
            ability,
        },
    }
}

fn order(player: PlayerId, units: Vec<ObjectId>, kind: OrderKind) -> PlayerCommand {
    PlayerCommand {
        player,
        command: Command::Order {
            units,
            kind,
            queue: false,
        },
    }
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

/// Its energy, points.
fn energy_of(sim: &Sim, id: ObjectId) -> f32 {
    sim.object(id).unwrap().energy.unwrap() as f32 / crate::energy::units(1.0) as f32
}

/// Casts on `target` in range: paid, and in stasis at once.
fn cast_now(sim: &mut Sim, caster: ObjectId, target: ObjectId) {
    let before = energy_of(sim, caster);
    step(sim, vec![cast_by(caster, target)]);
    assert_eq!(energy_of(sim, caster), before - 100.0, "paid");
    assert_eq!(sim.stasis_of(target), Some(sim.tick + TIME));
}

/// Where `id` stands and faces, its turret's facing and its mover's velocity.
fn pose(sim: &Sim, id: ObjectId) -> (Vec2, f32, Option<f32>, Vec2) {
    let o = sim.object(id).unwrap();
    let velocity = o.mover.as_ref().unwrap().velocity;
    (o.pos, o.facing, crate::combat::turret_facing(o), velocity)
}

fn hp(sim: &Sim, id: ObjectId) -> f32 {
    sim.object(id).unwrap().hp.unwrap()
}

/// `factions/colonists/units/shield_battery.md > Stasis Shield`'s case: an enemy vehicle under way in stasis stops
/// where it is; the units attacking it keep firing, single-target and area, and it takes nothing for its 128 frames,
/// nor fires itself; after them it takes damage again.
#[test]
fn an_enemy_vehicle_in_stasis_stops_and_takes_no_damage_for_its_full_duration() {
    let (_defs, mut sim) = game();
    step(
        &mut sim,
        vec![order(
            P2,
            vec![BIKE],
            OrderKind::Move(Target::Point(Vec2::new(600.0, 1100.0))),
        )],
    );
    run(&mut sim, 6);
    assert_ne!(pose(&sim, BIKE).3, Vec2::ZERO, "under way");
    let attack = order(P1, vec![RIFLE, GRENADIER], OrderKind::Attack(BIKE));
    step(&mut sim, vec![attack, cast_by(CASTER, BIKE)]);
    assert_eq!(sim.stasis_of(BIKE), Some(sim.tick + TIME), "cast in the commands phase");
    let still = pose(&sim, BIKE);
    let full = hp(&sim, BIKE);
    let (mut shots, mut grenades, mut blasts) = (0, 0, 0);
    // The cast's tick and 127 more.
    for _ in 1..TIME {
        for event in step(&mut sim, Vec::new()) {
            match event {
                SimEvent::Hit { target, .. } => assert_ne!(target, BIKE, "hit in stasis, tick {}", sim.tick),
                SimEvent::Attacked { attacker, target, .. } => {
                    assert_ne!(attacker, BIKE, "it fires at nothing");
                    shots += usize::from(attacker == RIFLE && target == BIKE);
                }
                SimEvent::ProjectileLaunched { shooter, .. } => {
                    assert_ne!(shooter, BIKE, "it fires at nothing");
                    grenades += usize::from(shooter == GRENADIER);
                }
                SimEvent::Blast { at, .. } => blasts += usize::from(at.distance(still.0) < 40.0),
                _ => {}
            }
        }
        assert_eq!(pose(&sim, BIKE), still, "frozen, tick {}", sim.tick);
        assert_eq!(hp(&sim, BIKE), full);
    }
    assert!(
        shots >= 2 && grenades >= 2 && blasts >= 2,
        "{shots} shots, {grenades} grenades, {blasts} blasts"
    );
    assert_eq!(sim.stasis_of(BIKE), None, "released after its last tick");
    let mut taken = false;
    for _ in 0..200 {
        taken |= (step(&mut sim, Vec::new()).iter())
            .any(|event| matches!(event, SimEvent::Hit { target, damage, .. } if *target == BIKE && *damage > 0.0));
        if taken {
            break;
        }
    }
    assert!(taken, "hit again after it");
    assert!(hp(&sim, BIKE) < full);
}

/// A second Stasis on a unit in stasis is refused, and a Stasis on a building: nothing spent.
#[test]
fn a_unit_in_stasis_and_a_building_are_no_targets() {
    let (_defs, mut sim) = game();
    cast_now(&mut sim, CASTER, BIKE);
    assert_eq!(
        sim.validate(&cast_by(SECOND, BIKE)),
        Err(Reject::TargetInStasis),
        "in stasis"
    );
    assert_eq!(
        sim.validate(&cast_by(SECOND, BEACON)),
        Err(Reject::InvalidCastTarget),
        "a building"
    );
    step(&mut sim, vec![cast_by(SECOND, BIKE), cast_by(SECOND, BEACON)]);
    assert_eq!(energy_of(&sim, SECOND), 200.0);
    assert_eq!(sim.stasis_of(BEACON), None);
}

/// A unit in a Transport's delay and an enemy out of sight are no targets.
#[test]
fn a_unit_in_a_transports_delay_and_an_unseen_enemy_are_no_targets() {
    let (_defs, mut sim) = game();
    assert_eq!(
        sim.validate(&cast_by(CASTER, FAR_ENEMY)),
        Err(Reject::InvalidCastTarget),
        "unseen"
    );
    assert_eq!(sim.validate(&cast_by(CASTER, OWN)), Ok(()));
    let arrives = sim.tick + 100;
    sim.objects.get_mut(&OWN).unwrap().transport = Some(Transport {
        caster: SECOND,
        arrives,
    });
    assert_eq!(
        sim.validate(&cast_by(CASTER, OWN)),
        Err(Reject::TargetBeingTransported),
        "in a delay"
    );
}

/// A unit in stasis presses no ability: refused, and named so; once it ends, it may.
#[test]
fn a_unit_in_stasis_has_no_ability() {
    let (_defs, mut sim) = game();
    cast_now(&mut sim, SECOND, CASTER);
    assert_eq!(sim.validate(&cast_by(CASTER, BIKE)), Err(Reject::InStasis));
    step(&mut sim, vec![cast_by(CASTER, BIKE)]);
    assert_eq!((energy_of(&sim, CASTER), sim.stasis_of(BIKE)), (200.0, None));
    run(&mut sim, TIME - 2);
    assert_eq!(sim.validate(&cast_by(CASTER, BIKE)), Ok(()), "released");
}

/// `systems/mechanics/stasis.md > Rules`: a Stasis Shield on an enemy vehicle attack-moving drops its attack-move, with
/// its `SimEvent::OrderDropped`: released, it has no order and stands idle, yet engages an enemy in range as an idle
/// unit does.
#[test]
fn a_stasis_shield_on_an_enemy_attack_moving_leaves_it_idle_still_auto_targeting() {
    let (_defs, mut sim) = game();
    let away = OrderKind::AttackMove(Vec2::new(600.0, 1300.0));
    let attack_move = PlayerCommand {
        player: P2,
        command: Command::Order {
            units: vec![BIKE],
            kind: away,
            queue: false,
        },
    };
    step(&mut sim, vec![attack_move]);
    run(&mut sim, 2);
    let events = step(&mut sim, vec![cast_by(CASTER, BIKE)]);
    assert!(sim.stasis_of(BIKE).is_some(), "in stasis");
    let dropped = |events: &[SimEvent]| {
        (events.iter())
            .filter(|e| matches!(e, SimEvent::OrderDropped { unit, .. } if *unit == BIKE))
            .cloned()
            .collect::<Vec<_>>()
    };
    assert_eq!(
        dropped(&events),
        vec![SimEvent::OrderDropped {
            unit: BIKE,
            order: away
        }],
        "its attack-move dropped"
    );
    while sim.stasis_of(BIKE).is_some() {
        assert_eq!(dropped(&step(&mut sim, Vec::new())), Vec::new(), "dropped once");
    }
    let orders = sim.object(BIKE).unwrap().orders.clone().unwrap();
    assert!(orders.current.is_none() && orders.queue.is_empty(), "no order left");
    let mut engaged = false;
    for _ in 0..40 {
        step(&mut sim, Vec::new());
        let orders = sim.object(BIKE).unwrap().orders.clone().unwrap();
        assert!(orders.current.is_none() && orders.queue.is_empty(), "idle");
        engaged |= matches!(orders.auto, Auto::Engaging { .. });
    }
    assert!(engaged, "auto-targets an enemy in range as an idle unit");
}

/// Saved and loaded mid-stasis: the same state and hash, then and at its end.
#[test]
fn a_stasis_under_way_survives_save_and_load() {
    let (_defs, mut sim) = game();
    cast_now(&mut sim, CASTER, BIKE);
    run(&mut sim, 50);
    let mut loaded: Sim = serde_json::from_str(&serde_json::to_string(&sim).unwrap()).unwrap();
    assert_eq!(loaded.stasis_of(BIKE), sim.stasis_of(BIKE));
    assert!(loaded.stasis_of(BIKE).is_some());
    assert_eq!(loaded.state_hash(), sim.state_hash());
    run(&mut loaded, TIME);
    run(&mut sim, TIME);
    assert_eq!(loaded.stasis_of(BIKE), None);
    assert_eq!(loaded.state_hash(), sim.state_hash());
}

/// Frozen in time, in a game of its own.
mod frozen;
mod paused;
mod untouched;
