//! Disable through the whole sim (`crate::disable`), cast by Sabre Legionnaires a test def gives a free Disable on its
//! own cooldown, on vehicles only, with a leash, not Shift-queueable ([`caster`]), on player 2's Assault Bike, a
//! turreted vehicle a test def makes hard to kill, which player 1's Rifle Legionnaire and Grenadier attack ([`game`]).

use glam::Vec2;

use super::*;
use crate::combat::AttackPhase;
use crate::command::{Ability, Command, PlayerCommand, TickInputs};
use crate::defs::test_defs::TestDef;
use crate::defs::{CastCost, CastTargets, ObjectKind, OnUnitEffect, SpellDef, SpellKey, UnitBase};
use crate::events::SimEvent;
use crate::ids::PlayerId;
use crate::orders::{OrderKind, Target};
use crate::player::Faction;
use crate::scenario::SpawnAt;
use crate::sim::{Sim, SimConfig};
use crate::testing::ScenarioBuilder;
use crate::testing::invariants::Invariants;
use crate::units::{TilePos, gu, secs};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
/// Player 1's Sabre Legionnaires with the cast.
const CASTER: ObjectId = ObjectId(1);
const SECOND: ObjectId = ObjectId(2);
/// Player 2's Assault Bike within the cast's range.
const BIKE: ObjectId = ObjectId(3);
/// Player 1's Assault Bike, which player 2's Bike may disable.
const OWN_BIKE: ObjectId = ObjectId(6);
const TIME: u32 = secs(5.0);
const COOLDOWN: u32 = secs(20.0);
const DISABLE: SpellKey = SpellKey::OnUnit(OnUnitEffect::Disable);
const A: Vec2 = Vec2::new(600.0, 1100.0);
const B: Vec2 = Vec2::new(1000.0, 700.0);

/// Player 1 of the Colonists and player 2 of the Syndicate, with `units` at their points, their ids from 1 on, and
/// the test defs: [`caster`]'s and the Assault Bike's, hard to kill and with the same Disable. One tick in.
fn game(units: &[(ObjectKind, PlayerId, SpawnAt)]) -> (Vec<TestDef>, Sim) {
    let mut bike = ObjectKind::AssaultBike.def().clone();
    bike.max_hp = Some(5000.0);
    bike.unit.as_mut().unwrap().spells = disable();
    let defs = vec![caster(), TestDef::set(bike)];
    let mut builder = ScenarioBuilder::new(&format!("{}\n", ".".repeat(60)).repeat(22))
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Syndicate)
        .config(SimConfig::DEBUG);
    for &(kind, owner, at) in units {
        builder = builder.spawn(kind, Some(owner), at);
    }
    let mut sim = Sim::new(&builder.build());
    step(&mut sim, Vec::new());
    (defs, sim)
}

fn at(x: f32, y: f32) -> SpawnAt {
    SpawnAt::Point(Vec2::new(x, y))
}

/// The module docs' game: the casters, the Bike, its attackers, player 1's Rifle Legionnaire and Grenadier, and
/// player 1's Bike.
fn bike_game() -> (Vec<TestDef>, Sim) {
    game(&[
        (ObjectKind::SabreLegionnaire, P1, at(300.0, 700.0)),
        (ObjectKind::SabreLegionnaire, P1, at(300.0, 800.0)),
        (ObjectKind::AssaultBike, P2, at(600.0, 700.0)),
        (ObjectKind::RifleLegionnaire, P1, at(750.0, 620.0)),
        (ObjectKind::Grenadier, P1, at(760.0, 780.0)),
        (ObjectKind::AssaultBike, P1, at(780.0, 700.0)),
    ])
}

/// The test Disable: free, on enemy vehicles of five bases, a leash beyond its range, not Shift-queueable.
fn disable() -> &'static [SpellDef] {
    Vec::leak(vec![SpellDef::OnUnit(crate::defs::OnUnitDef {
        effect: OnUnitEffect::Disable,
        cost: CastCost::Free,
        range: Some(7.0),
        targets: CastTargets::Enemy,
        time: TIME,
        amount: 0.0,
        cooldown: COOLDOWN,
        gate: None,
        bases: &[
            UnitBase::WheeledVehicle,
            UnitBase::TrackedVehicle,
            UnitBase::HoverVehicle,
            UnitBase::Mech,
            UnitBase::DrillUnit,
        ],
        leash: Some(10.0),
        queueable: false,
    })])
}

/// The module docs' caster: a Sabre Legionnaire with [`disable`].
fn caster() -> TestDef {
    let mut caster = ObjectKind::SabreLegionnaire.def().clone();
    caster.unit.as_mut().unwrap().spells = disable();
    TestDef::set(caster)
}

/// `caster`'s owner's Disable of `target`, pressed, or Shift-queued as an order.
fn cast(player: PlayerId, caster: ObjectId, target: ObjectId, queue: bool) -> PlayerCommand {
    let spell = OnUnitEffect::Disable;
    let command = match queue {
        false => Command::Ability {
            units: vec![caster],
            ability: Ability::CastOn { spell, target },
        },
        true => Command::Order {
            units: vec![caster],
            kind: OrderKind::CastOn { spell, target },
            queue: true,
        },
    };
    PlayerCommand { player, command }
}

fn move_to(player: PlayerId, unit: ObjectId, to: Vec2) -> PlayerCommand {
    PlayerCommand {
        player,
        command: Command::Order {
            units: vec![unit],
            kind: OrderKind::Move(Target::Point(to)),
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

/// Player 1's `caster` disables `target` in range: at once, for [`TIME`] from this tick, its cooldown started.
fn cast_now(sim: &mut Sim, caster: ObjectId, target: ObjectId) {
    let events = step(sim, vec![cast(P1, caster, target, false)]);
    let until = sim.tick() + TIME;
    assert_eq!(sim.tether_of(target), Some(Tether { caster, until }));
    assert!(events.contains(&SimEvent::Disabled {
        unit: target,
        caster,
        until
    }));
    assert_eq!(sim.ability_cooldown(caster, DISABLE), Some((COOLDOWN - 1, COOLDOWN)));
}

/// Where `id` stands and faces, its turret's facing and its mover's velocity.
fn pose(sim: &Sim, id: ObjectId) -> (Vec2, f32, Option<f32>, Vec2) {
    let o = sim.object(id).unwrap();
    let velocity = o.mover.as_ref().unwrap().velocity;
    (o.pos, o.facing, crate::combat::turret_facing(o), velocity)
}

fn pos(sim: &Sim, id: ObjectId) -> Vec2 {
    sim.object(id).unwrap().pos
}

/// Steps `sim` until `done` holds, at most `limit` ticks, checking the movement invariants after each
/// (`crate::testing::invariants`) and asserting `each` after each.
fn until(sim: &mut Sim, limit: u32, mut done: impl FnMut(&Sim) -> bool, mut each: impl FnMut(&Sim)) {
    let mut invariants = Invariants::new(sim);
    let inputs = TickInputs { commands: Vec::new() };
    for _ in 0..limit {
        if done(sim) {
            return;
        }
        sim.step(&inputs);
        if let Err(violation) = invariants.check(sim, &inputs) {
            panic!("tick {}: {violation:?}", sim.tick());
        }
        each(sim);
    }
    assert!(done(sim), "not within {limit} ticks");
}

/// Whether `id` has carried out its orders, standing within two grid units of `to`: a fast vehicle stops past its
/// goal.
fn arrived(sim: &Sim, id: ObjectId, to: Vec2) -> bool {
    let o = sim.object(id).unwrap();
    let done = (o.orders.as_ref()).is_some_and(|orders| orders.current.is_none() && orders.queue.is_empty());
    done && o.pos.distance(to) < crate::units::gu(2.0)
}

/// Whether `id` attacked in `events`, a shot or a launch.
fn fired(events: &[SimEvent], id: ObjectId) -> bool {
    events.iter().any(|event| match event {
        SimEvent::Attacked { attacker, .. } => *attacker == id,
        SimEvent::ProjectileLaunched { shooter, .. } => *shooter == id,
        _ => false,
    })
}

/// `systems/mechanics/disable.md > Rules`, Which targets: each refused, nothing started; a DrillUnit on the surface
/// taken, then refused to a second Disable.
#[test]
fn a_disable_takes_only_an_enemy_vehicle_of_its_bases_on_the_surface_and_free() {
    const TANK: ObjectId = ObjectId(3);
    const INFANTRY: ObjectId = ObjectId(4);
    const AIRCRAFT: ObjectId = ObjectId(5);
    const OWN: ObjectId = ObjectId(6);
    const BURROWED: ObjectId = ObjectId(7);
    const DRILL: ObjectId = ObjectId(8);
    const BUILDING: ObjectId = ObjectId(9);
    let (_defs, mut sim) = game(&[
        (ObjectKind::SabreLegionnaire, P1, at(300.0, 700.0)),
        (ObjectKind::SabreLegionnaire, P1, at(300.0, 800.0)),
        (ObjectKind::AssaultBike, P2, at(600.0, 700.0)),
        (ObjectKind::RifleLegionnaire, P2, at(500.0, 500.0)),
        (ObjectKind::Hornet, P2, at(400.0, 450.0)),
        (ObjectKind::AssaultBike, P1, at(550.0, 880.0)),
        (ObjectKind::SubterraneanTransportBurrowed, P2, at(600.0, 560.0)),
        (ObjectKind::SubterraneanTransport, P2, at(150.0, 600.0)),
        (ObjectKind::Beacon, P2, SpawnAt::Tile(TilePos::new(2, 17))),
    ]);
    let none = |_: &mut Sim| {};
    let in_stasis = |sim: &mut Sim| sim.object_mut(TANK).unwrap().stasis = Some(sim.tick() + 50);
    let out_of_stasis = |sim: &mut Sim| sim.object_mut(TANK).unwrap().stasis = None;
    type Row = (&'static str, fn(&mut Sim), ObjectId, ObjectId, bool, Result<(), Reject>);
    let rows: [Row; 10] = [
        (
            "infantry",
            none,
            CASTER,
            INFANTRY,
            false,
            Err(Reject::InvalidCastTarget),
        ),
        (
            "an aircraft",
            none,
            CASTER,
            AIRCRAFT,
            false,
            Err(Reject::InvalidCastTarget),
        ),
        (
            "a building",
            none,
            CASTER,
            BUILDING,
            false,
            Err(Reject::InvalidCastTarget),
        ),
        (
            "an own vehicle",
            none,
            CASTER,
            OWN,
            false,
            Err(Reject::InvalidCastTarget),
        ),
        (
            "underground",
            none,
            CASTER,
            BURROWED,
            false,
            Err(Reject::InvalidCastTarget),
        ),
        ("in stasis", in_stasis, CASTER, TANK, false, Err(Reject::TargetInStasis)),
        (
            "Shift-queued",
            out_of_stasis,
            CASTER,
            TANK,
            true,
            Err(Reject::NotQueueable),
        ),
        ("on the surface", none, CASTER, DRILL, false, Ok(())),
        ("a second", none, SECOND, DRILL, false, Err(Reject::TargetDisabled)),
        (
            "the first's caster",
            none,
            CASTER,
            TANK,
            false,
            Err(Reject::CoolingDown),
        ),
    ];
    for (name, setup, caster, target, queue, expected) in rows {
        setup(&mut sim);
        let before = sim.disabled_of(target);
        let cooldown = sim.ability_cooldown(caster, DISABLE);
        let command = cast(P1, caster, target, queue);
        assert_eq!(sim.validate(&command), expected, "{name}");
        step(&mut sim, vec![command]);
        match expected {
            Ok(()) => {
                let until = sim.tick() + TIME;
                assert_eq!(sim.tether_of(target), Some(Tether { caster, until }), "{name}");
                assert_eq!(
                    sim.ability_cooldown(caster, DISABLE),
                    Some((COOLDOWN - 1, COOLDOWN)),
                    "{name}"
                );
            }
            Err(_) => {
                assert_eq!(sim.disabled_of(target), before, "{name}: nothing taken");
                let left = sim.ability_cooldown(caster, DISABLE).map(|(left, _)| left);
                assert_eq!(left, cooldown.map(|(left, _)| left - 1), "{name}: no cooldown started");
            }
        }
    }
    let SpellDef::OnUnit(def) = &disable()[0] else {
        unreachable!()
    };
    for (name, id) in [
        ("infantry", INFANTRY),
        ("an aircraft", AIRCRAFT),
        ("a building", BUILDING),
        ("underground", BURROWED),
    ] {
        let refused = takes(def, sim.object(id).unwrap());
        assert_eq!(refused, Err(Reject::InvalidCastTarget), "{name}, seen or not");
    }
}

/// `systems/mechanics/disable.md > Rules`, Fully shut down: player 2's Bike under way and fighting stops dead at the
/// cast, moves, turns and fires at nothing for exactly its time, and still takes damage; then it takes aim again at
/// once and its own order resumes. Player 1's Bike holds its position east of it, in its arc, the target its turret
/// locks once released (`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 2;
/// `systems/controls/behaviors.md > TurretAutonomousScanning`): left to chase it on its turning circle, player 1's Bike
/// is far off by then, and the round Grenadier, which steps aside for it on its way, stands beyond the arc.
#[test]
fn a_disabled_vehicle_stops_dead_and_fires_at_nothing_for_exactly_its_time_but_takes_damage() {
    let (_defs, mut sim) = bike_game();
    let hold = PlayerCommand {
        player: P1,
        command: Command::Order {
            units: vec![OWN_BIKE],
            kind: OrderKind::Hold,
            queue: false,
        },
    };
    step(&mut sim, vec![move_to(P2, BIKE, A), hold]);
    run(&mut sim, 6);
    assert_ne!(pose(&sim, BIKE).3, Vec2::ZERO, "under way");
    cast_now(&mut sim, CASTER, BIKE);
    let still = pose(&sim, BIKE);
    assert_eq!(still.3, Vec2::ZERO, "stopped dead");
    let mut damage = 0.0;
    // The cast's tick and the time's other ticks but the last.
    for _ in 2..TIME {
        let events = step(&mut sim, Vec::new());
        assert!(!fired(&events, BIKE), "fired, tick {}", sim.tick());
        for event in &events {
            if let SimEvent::Hit {
                target, damage: hit, ..
            } = event
            {
                damage += if *target == BIKE { *hit } else { 0.0 };
            }
        }
        assert_eq!(pose(&sim, BIKE), still, "held, tick {}", sim.tick());
        assert!(sim.disabled_of(BIKE).is_some());
    }
    assert!(damage > 0.0, "it takes damage");
    let events = step(&mut sim, Vec::new());
    assert!(!fired(&events, BIKE));
    assert_eq!(pose(&sim, BIKE), still, "held in its last tick");
    assert_eq!(sim.disabled_of(BIKE), None, "released after its last tick");
    step(&mut sim, Vec::new());
    assert_ne!(pose(&sim, BIKE).0, still.0, "under way again at once");
    let aiming = |sim: &Sim| {
        let phase = sim
            .object(BIKE)
            .unwrap()
            .attack
            .as_ref()
            .and_then(|attack| attack.phase);
        matches!(phase, Some(AttackPhase::Aiming { .. }))
    };
    let mut again = aiming(&sim);
    for _ in 0..32 {
        step(&mut sim, Vec::new());
        again |= aiming(&sim);
    }
    assert!(again, "it takes aim again");
    until(&mut sim, 400, |sim| arrived(sim, BIKE, A), |_| {});
}

/// An order given to it meanwhile is held and runs after it: to `B`, never on towards `A`.
#[test]
fn an_order_given_to_a_disabled_unit_is_held_and_runs_after() {
    // Alone with its caster: a Bike turning on its 160 su circle can't squeeze between the others of [`bike_game`].
    let (_defs, mut sim) = game(&[
        (ObjectKind::SabreLegionnaire, P1, at(300.0, 700.0)),
        (ObjectKind::SabreLegionnaire, P1, at(300.0, 800.0)),
        (ObjectKind::AssaultBike, P2, at(600.0, 700.0)),
    ]);
    step(&mut sim, vec![move_to(P2, BIKE, A)]);
    run(&mut sim, 12);
    cast_now(&mut sim, CASTER, BIKE);
    let still = pos(&sim, BIKE);
    step(&mut sim, vec![move_to(P2, BIKE, B)]);
    run(&mut sim, TIME - 2);
    assert_eq!(sim.disabled_of(BIKE), None);
    assert_eq!(pos(&sim, BIKE), still, "held");
    until(
        &mut sim,
        400,
        |sim| arrived(sim, BIKE, B),
        // But for its turn's arc, at most its turn radius.
        |sim| assert!(pos(sim, BIKE).y <= still.y + 160.0, "not towards A"),
    );
}

/// A disabled unit presses no ability: refused, and named so; once released, it may.
#[test]
fn a_disabled_unit_has_no_ability() {
    let (_defs, mut sim) = bike_game();
    let press = cast(P2, BIKE, OWN_BIKE, false);
    assert_eq!(sim.validate(&press), Ok(()));
    cast_now(&mut sim, CASTER, BIKE);
    assert_eq!(sim.validate(&press), Err(Reject::Disabled));
    step(&mut sim, vec![press.clone()]);
    assert_eq!(sim.disabled_of(OWN_BIKE), None);
    assert_eq!(sim.ability_cooldown(BIKE, DISABLE), None);
    run(&mut sim, TIME - 2);
    assert_eq!(sim.validate(&press), Ok(()), "released");
}

/// `systems/mechanics/disable.md > Rules`, Fully shut down: a disabled vehicle in a friend's way
/// stays, and the friend goes round it: starting a little off the bike's line, near enough to pass it within the
/// spell's Disable (head-on, it stops at the bike for a while before it turns).
#[test]
fn a_disabled_vehicle_in_a_friends_way_stays_and_the_friend_goes_round() {
    let (_defs, mut sim) = game(&[
        (ObjectKind::AssaultBike, P2, at(600.0, 700.0)),
        (ObjectKind::AssaultBike, P2, at(470.0, 715.0)),
    ]);
    let (first, friend) = (ObjectId(1), ObjectId(2));
    let until_tick = sim.tick() + 1 + TIME;
    sim.object_mut(first).unwrap().disabled = Some(
        crate::disable::Tether {
            caster: friend,
            until: until_tick,
        }
        .into(),
    );
    step(&mut sim, Vec::new());
    let still = pos(&sim, first);
    step(&mut sim, vec![move_to(P2, friend, B)]);
    until(
        &mut sim,
        560,
        |sim| pos(sim, friend).x > pos(sim, first).x + gu(2.0),
        |sim| assert_eq!(pos(sim, first), still, "tick {}", sim.tick()),
    );
    assert!(
        sim.disabled_of(first).is_some(),
        "still disabled at tick {} (until {until_tick})",
        sim.tick()
    );
}

/// Saved and loaded mid-Disable: the same state and hash, then and after its end.
#[test]
fn a_disable_under_way_survives_save_and_load() {
    let (_defs, mut sim) = bike_game();
    cast_now(&mut sim, CASTER, BIKE);
    run(&mut sim, 30);
    let mut loaded: Sim = serde_json::from_str(&serde_json::to_string(&sim).unwrap()).unwrap();
    assert_eq!(loaded.disabled_of(BIKE), sim.disabled_of(BIKE));
    assert!(loaded.disabled_of(BIKE).is_some());
    assert_eq!(loaded.state_hash(), sim.state_hash());
    run(&mut loaded, TIME);
    run(&mut sim, TIME);
    assert_eq!(loaded.disabled_of(BIKE), None);
    assert_eq!(loaded.state_hash(), sim.state_hash());
}

/// The caster's cooldown runs through the Disable and past it, refusing a recast, then lets it.
#[test]
fn a_recast_waits_for_the_casters_cooldown() {
    let (_defs, mut sim) = bike_game();
    cast_now(&mut sim, CASTER, BIKE);
    run(&mut sim, TIME);
    assert_eq!(sim.disabled_of(BIKE), None);
    assert_eq!(sim.validate(&cast(P1, CASTER, BIKE, false)), Err(Reject::CoolingDown));
    assert_eq!(
        sim.validate(&cast(P1, SECOND, BIKE, false)),
        Ok(()),
        "another caster's own"
    );
    run(&mut sim, COOLDOWN - TIME - 1);
    assert_eq!(sim.ability_cooldown(CASTER, DISABLE), None);
    assert_eq!(sim.validate(&cast(P1, CASTER, BIKE, false)), Ok(()));
}

/// A test def giving `kind` a free targeted unit cast `effect` on `targets` anywhere on the map, for `time`, in place
/// of its own casts: a Stasis or a Transport.
fn with_cast(kind: ObjectKind, effect: OnUnitEffect, targets: CastTargets, time: u32) -> TestDef {
    let mut def = kind.def().clone();
    def.unit.as_mut().unwrap().spells = Vec::leak(vec![SpellDef::OnUnit(crate::defs::OnUnitDef {
        effect,
        cost: CastCost::Free,
        range: None,
        targets,
        time,
        amount: 0.0,
        cooldown: 0,
        bases: &[],
        gate: None,
        leash: None,
        queueable: true,
    })]);
    TestDef::set(def)
}

fn cast_by(player: PlayerId, caster: ObjectId, spell: OnUnitEffect, target: ObjectId) -> PlayerCommand {
    PlayerCommand {
        player,
        command: Command::Ability {
            units: vec![caster],
            ability: Ability::CastOn { spell, target },
        },
    }
}

fn remove(id: ObjectId) -> PlayerCommand {
    PlayerCommand {
        player: P1,
        command: Command::Debug(crate::command::DebugCommand::Remove { id }),
    }
}

/// The Disables' ends in `events`.
fn ends_in(events: &[SimEvent]) -> Vec<(ObjectId, DisableEnd)> {
    (events.iter())
        .filter_map(|event| match event {
            SimEvent::DisableEnded { unit, why } => Some((*unit, *why)),
            _ => None,
        })
        .collect()
}

/// Steps `sim` until `done` holds after a step, at most `limit` ticks, asserting that [`BIKE`] stays disabled until
/// then, and no Disable ends: that step's events.
fn step_until(sim: &mut Sim, limit: u32, mut done: impl FnMut(&Sim, &[SimEvent]) -> bool) -> Vec<SimEvent> {
    for _ in 0..limit {
        let events = step(sim, Vec::new());
        if done(sim, &events) {
            return events;
        }
        assert!(sim.disabled_of(BIKE).is_some(), "held, tick {}", sim.tick());
        assert_eq!(ends_in(&events), Vec::new(), "tick {}", sim.tick());
    }
    panic!("not within {limit} ticks");
}

/// Its time's end sends its event, once, in its last tick.
#[test]
fn a_disable_ends_at_its_time_with_its_event_once() {
    let (_defs, mut sim) = bike_game();
    cast_now(&mut sim, CASTER, BIKE);
    let events = step_until(&mut sim, TIME, |sim, _| sim.disabled_of(BIKE).is_none());
    assert_eq!(ends_in(&events), vec![(BIKE, DisableEnd::Time)]);
    for _ in 0..10 {
        assert_eq!(ends_in(&step(&mut sim, Vec::new())), Vec::new());
    }
}

/// `systems/combat.md > Range Measurement`: a cast range and a leash keep the nearest-point measure, which an attack's
/// Range leaves for the line to the target's centre. Player 2's Bike, made 600 su long by a test def, lies east of the
/// caster and above it, the caster level with neither its end nor its side: the cast (range 7 grid units) lands at
/// once on a Bike whose nearest corner is about 396 su off, though the line to its centre meets it about 610 su off,
/// and the leash (10 grid units) holds at a corner about 566 su off, the line about 778.
#[test]
fn a_cast_range_and_a_leash_take_the_nearest_point_not_the_line() {
    let _long = TestDef::set(crate::defs::ObjectDef {
        footprint: crate::defs::Footprint::Silhouette { w: 600.0, h: 40.0 },
        ..ObjectKind::AssaultBike.def().clone()
    });
    const LONG_BIKE: ObjectId = ObjectId(2);
    // The Bike's west end at x 1200, its bottom face at y 320.
    let bike_at = Vec2::new(1500.0, 300.0);
    let measures = |sim: &Sim| {
        let shape = |id| crate::shape::Shape::of(sim.object(id).unwrap());
        (
            shape(CASTER).range_to(&shape(LONG_BIKE)),
            shape(CASTER).line_range_to(&shape(LONG_BIKE)),
        )
    };
    let (_defs, mut sim) = game(&[
        (ObjectKind::SabreLegionnaire, P1, at(1200.0 - 280.0, 320.0 + 280.0)),
        (ObjectKind::AssaultBike, P2, SpawnAt::Point(bike_at)),
    ]);
    let (nearest, line) = measures(&sim);
    assert!(nearest <= gu(7.0) && line > gu(7.0), "{nearest} {line}");
    cast_now(&mut sim, CASTER, LONG_BIKE);
    let (_defs, sim) = game(&[
        (ObjectKind::SabreLegionnaire, P1, at(1200.0 - 400.0, 320.0 + 400.0)),
        (ObjectKind::AssaultBike, P2, SpawnAt::Point(bike_at)),
    ]);
    let (nearest, line) = measures(&sim);
    assert!(nearest <= gu(10.0) && line > gu(10.0), "{nearest} {line}");
    let (bike, caster) = (sim.object(LONG_BIKE).unwrap(), sim.object(CASTER).unwrap());
    assert!(!past_leash(bike, caster, sim.map()));
}

/// `systems/mechanics/disable.md > Rules`, Leash: the caster walked away breaks the tether in
/// the tick it passes the leash, edge to edge, not before, and the vehicle acts from the next.
#[test]
fn walking_the_caster_past_the_leash_ends_the_disable_in_that_tick() {
    let (_defs, mut sim) = game(&[
        (ObjectKind::SabreLegionnaire, P1, at(800.0, 700.0)),
        // Player 1's eyes on the Bike, beyond the caster's sight.
        (ObjectKind::SabreLegionnaire, P1, at(1100.0, 850.0)),
        (ObjectKind::AssaultBike, P2, at(1200.0, 700.0)),
    ]);
    let quiet = crate::command::DebugCommand::SetAutoTargeting { on: false };
    step(
        &mut sim,
        vec![PlayerCommand {
            player: P1,
            command: Command::Debug(quiet),
        }],
    );
    let past = |sim: &Sim| {
        let (bike, caster) = (sim.object(BIKE).unwrap(), sim.object(CASTER).unwrap());
        past_leash(bike, caster, sim.map())
    };
    cast_now(&mut sim, CASTER, BIKE);
    let to = Vec2::new(1200.0, 300.0);
    step(&mut sim, vec![move_to(P2, BIKE, to)]);
    let still = pos(&sim, BIKE);
    step(&mut sim, vec![move_to(P1, CASTER, Vec2::new(40.0, 700.0))]);
    let events = step_until(&mut sim, TIME - 3, |sim, _| {
        let ended = sim.disabled_of(BIKE).is_none();
        assert_eq!(
            ended,
            past(sim),
            "judged where the moves left them, tick {}",
            sim.tick()
        );
        assert_eq!(pos(sim, BIKE), still);
        ended
    });
    assert_eq!(ends_in(&events), vec![(BIKE, DisableEnd::Leash)]);
    step(&mut sim, Vec::new());
    assert_ne!(pos(&sim, BIKE), still, "under way from the next tick");
    until(&mut sim, 400, |sim| arrived(sim, BIKE, to), |_| {});
}

/// `systems/mechanics/disable.md > Rules`, Leash: the disabled vehicle's owner may Transport it
/// (the Transport refuses no disabled unit, `crate::transport::takes`), and its arrival far off breaks the tether.
#[test]
fn transporting_the_disabled_vehicle_away_ends_the_disable_at_its_arrival() {
    const DELAY: u32 = 20;
    const HORNET: ObjectId = ObjectId(4);
    let _transport = with_cast(ObjectKind::Hornet, OnUnitEffect::Transport, CastTargets::Own, DELAY);
    let (_defs, mut sim) = game(&[
        (ObjectKind::SabreLegionnaire, P1, at(300.0, 700.0)),
        (ObjectKind::SabreLegionnaire, P1, at(300.0, 800.0)),
        (ObjectKind::AssaultBike, P2, at(600.0, 700.0)),
        (ObjectKind::Hornet, P2, at(3000.0, 700.0)),
    ]);
    cast_now(&mut sim, CASTER, BIKE);
    step(&mut sim, vec![cast_by(P2, HORNET, OnUnitEffect::Transport, BIKE)]);
    assert!(sim.transport_of(BIKE).is_some(), "the Transport cast");
    let events = step_until(&mut sim, DELAY + 2, |_, events| {
        (events.iter()).any(|event| matches!(event, SimEvent::Transported { unit: BIKE, .. }))
    });
    assert_eq!(sim.disabled_of(BIKE), None, "ended at the arrival");
    assert_eq!(ends_in(&events), vec![(BIKE, DisableEnd::Leash)]);
}

/// `systems/mechanics/disable.md > Rules`, Also ends: the caster gone, its Disable ends in that tick, once.
#[test]
fn the_caster_removed_ends_its_disable_at_once() {
    let (_defs, mut sim) = bike_game();
    cast_now(&mut sim, CASTER, BIKE);
    run(&mut sim, 5);
    let events = step(&mut sim, vec![remove(CASTER)]);
    assert!(sim.object(CASTER).is_none());
    assert_eq!(sim.disabled_of(BIKE), None);
    assert_eq!(ends_in(&events), vec![(BIKE, DisableEnd::CasterGone)]);
    for _ in 0..TIME {
        assert_eq!(ends_in(&step(&mut sim, Vec::new())), Vec::new());
    }
}

/// The target removed takes its Disable with it: no event, nothing left naming its caster, through a save.
#[test]
fn the_target_removed_leaves_nothing_behind() {
    let (_defs, mut sim) = bike_game();
    cast_now(&mut sim, CASTER, BIKE);
    let events = step(&mut sim, vec![remove(BIKE)]);
    assert!(sim.object(BIKE).is_none());
    assert_eq!(ends_in(&events), Vec::new());
    assert!(sim.objects().all(|o| o.disabled.is_none()));
    let mut loaded: Sim = serde_json::from_str(&serde_json::to_string(&sim).unwrap()).unwrap();
    assert_eq!(loaded.state_hash(), sim.state_hash());
    assert!(loaded.objects().all(|o| o.disabled.is_none()));
    for _ in 0..TIME + 5 {
        assert_eq!(ends_in(&step(&mut loaded, Vec::new())), Vec::new());
    }
}

/// `systems/mechanics/disable.md > Rules`, Also ends: the target put in stasis has its Disable ended at the cast, and
/// isn't disabled after the stasis.
#[test]
fn the_target_put_in_stasis_has_its_disable_ended_at_the_cast() {
    const RIFLE: ObjectId = ObjectId(4);
    const STASIS: u32 = 30;
    let _stasis = with_cast(
        ObjectKind::RifleLegionnaire,
        OnUnitEffect::Stasis,
        CastTargets::Any,
        STASIS,
    );
    let (_defs, mut sim) = bike_game();
    cast_now(&mut sim, CASTER, BIKE);
    let events = step(&mut sim, vec![cast_by(P1, RIFLE, OnUnitEffect::Stasis, BIKE)]);
    assert!(sim.stasis_of(BIKE).is_some(), "the stasis cast");
    assert_eq!(sim.disabled_of(BIKE), None, "ended at the cast");
    assert_eq!(ends_in(&events), vec![(BIKE, DisableEnd::Stasis)]);
    for _ in 0..STASIS + 2 {
        assert_eq!(ends_in(&step(&mut sim, Vec::new())), Vec::new());
    }
    assert_eq!(sim.stasis_of(BIKE), None);
    assert_eq!(sim.disabled_of(BIKE), None, "not disabled after the stasis");
}

/// `systems/mechanics/disable.md > Rules`, Holds through the caster's stasis: its time runs on, and it ends at its
/// time, the caster still in stasis.
#[test]
fn the_caster_put_in_stasis_keeps_its_disable_to_its_time() {
    const RIFLE: ObjectId = ObjectId(4);
    let _stasis = with_cast(
        ObjectKind::RifleLegionnaire,
        OnUnitEffect::Stasis,
        CastTargets::Any,
        4 * TIME,
    );
    let (_defs, mut sim) = bike_game();
    cast_now(&mut sim, CASTER, BIKE);
    let disabled = sim.disabled_of(BIKE);
    step(&mut sim, vec![cast_by(P1, RIFLE, OnUnitEffect::Stasis, CASTER)]);
    assert!(sim.stasis_of(CASTER).is_some(), "the stasis cast");
    let events = step_until(&mut sim, TIME, |sim, _| {
        if sim.disabled_of(BIKE).is_some() {
            assert_eq!(sim.disabled_of(BIKE), disabled, "its time runs on");
        }
        sim.disabled_of(BIKE).is_none()
    });
    assert!(sim.stasis_of(CASTER).is_some(), "the caster still in stasis");
    assert_eq!(sim.tick() + 1, disabled.unwrap().until(), "at its time");
    assert_eq!(ends_in(&events), vec![(BIKE, DisableEnd::Time)]);
}

mod paused;
mod queued;
mod sources;
