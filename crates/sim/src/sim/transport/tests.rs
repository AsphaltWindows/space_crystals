//! The Transport through the whole sim (`crate::transport`), cast by a Hornet a test def gives the Transporter's
//! energy and cast (`factions/colonists/units/transporter.md > Placeholder stats`) ([`game`]).

use glam::Vec2;

use super::*;
use crate::command::{Ability, Command, DebugCommand, PlayerCommand, TickInputs};
use crate::defs::test_defs::TestDef;
use crate::defs::{CastCost, CastTargets, ObjectKind, OnUnitDef, OnUnitEffect, PoolDef, PoolStart, Refill, SpellDef};
use crate::ids::PlayerId;
use crate::orders::{OrderKind, Target};
use crate::player::Faction;
use crate::scenario::SpawnAt;
use crate::sim::Reject;
use crate::testing::ScenarioBuilder;
use crate::testing::invariants::Invariants;
use crate::units::{TilePos, secs};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
/// Player 1's Hornet with the cast.
const CASTER: ObjectId = ObjectId(1);
/// Player 1's Drone far off, of BeaconCapacityCost 1.
const DRONE: ObjectId = ObjectId(2);
/// Player 1's Rifle Legionnaire far off, of BeaconCapacityCost 2.
const RIFLE: ObjectId = ObjectId(3);
/// Player 1's second Hornet with the cast, an aircraft.
const OTHER: ObjectId = ObjectId(4);
const DELAY: u32 = secs(1.0);

/// The game of the module docs, its casters with `energy` points, one tick in.
fn game(energy: f32) -> (Vec<TestDef>, Sim) {
    game_on(&open_map(), energy, |builder| builder)
}

/// [`game`] on the ASCII map `map`, with the spawns `more` adds after its own (their ids from 5 on).
fn game_on(map: &str, energy: f32, more: impl FnOnce(ScenarioBuilder) -> ScenarioBuilder) -> (Vec<TestDef>, Sim) {
    let mut caster = ObjectKind::Hornet.def().clone();
    caster.energy = Some(PoolDef {
        max: 200.0,
        start: PoolStart::At(energy),
        refill: Refill::PerSecond(0.75),
        min: 0.0,
    });
    let unit = caster.unit.as_mut().unwrap();
    unit.beacon_capacity_cost = Some(2);
    unit.spells = Vec::leak(vec![SpellDef::OnUnit(OnUnitDef {
        effect: OnUnitEffect::Transport,
        cost: CastCost::PerCapacity(25.0),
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
    let guards = vec![TestDef::set(caster)];
    let at = |x: f32, y: f32| SpawnAt::Point(Vec2::new(x, y));
    let builder = ScenarioBuilder::new(map)
        .faction(P1, Faction::Colonists)
        .spawn(ObjectKind::Hornet, Some(P1), at(300.0, 700.0))
        .spawn(ObjectKind::Drone, Some(P1), at(1400.0, 700.0))
        .spawn(ObjectKind::RifleLegionnaire, Some(P1), at(1400.0, 900.0))
        .spawn(ObjectKind::Hornet, Some(P1), at(1400.0, 400.0));
    let mut scenario = more(builder).build();
    scenario.setup.config = crate::sim::SimConfig::DEBUG;
    let mut sim = Sim::new(&scenario);
    step(&mut sim, Vec::new());
    (guards, sim)
}

fn command(command: Command) -> PlayerCommand {
    PlayerCommand { player: P1, command }
}

fn cast_by(caster: ObjectId, target: ObjectId) -> PlayerCommand {
    let ability = Ability::CastOn {
        spell: OnUnitEffect::Transport,
        target,
    };
    command(Command::Ability {
        units: vec![caster],
        ability,
    })
}

fn order(unit: ObjectId, kind: OrderKind, queue: bool) -> PlayerCommand {
    command(Command::Order {
        units: vec![unit],
        kind,
        queue,
    })
}

fn move_to(unit: ObjectId, x: f32, y: f32, queue: bool) -> PlayerCommand {
    order(unit, OrderKind::Move(Target::Point(Vec2::new(x, y))), queue)
}

fn queued_cast(target: ObjectId) -> PlayerCommand {
    let kind = OrderKind::CastOn {
        spell: OnUnitEffect::Transport,
        target,
    };
    order(CASTER, kind, true)
}

fn step(sim: &mut Sim, commands: Vec<PlayerCommand>) -> Vec<SimEvent> {
    sim.step(&TickInputs { commands });
    sim.events().to_vec()
}

fn run(sim: &mut Sim, ticks: u32) -> Vec<SimEvent> {
    (0..ticks).flat_map(|_| step(sim, Vec::new())).collect()
}

fn arrivals(events: &[SimEvent]) -> Vec<ObjectId> {
    (events.iter())
        .filter_map(|e| match *e {
            SimEvent::Transported { unit, .. } => Some(unit),
            _ => None,
        })
        .collect()
}

/// Its energy, points.
fn energy_of(sim: &Sim, id: ObjectId) -> f32 {
    sim.object(id).unwrap().energy.unwrap() as f32 / crate::energy::units(1.0) as f32
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.5
}

fn pos(sim: &Sim, id: ObjectId) -> Vec2 {
    sim.object(id).unwrap().pos
}

#[test]
fn a_drone_is_paid_frozen_for_the_delay_then_arrives_below_the_moving_caster() {
    let (_defs, mut sim) = game(50.0);
    let before = energy_of(&sim, CASTER);
    let at = pos(&sim, DRONE);
    let tick = sim.tick();
    step(
        &mut sim,
        vec![cast_by(CASTER, DRONE), move_to(CASTER, 900.0, 300.0, false)],
    );
    assert!(
        near(before - energy_of(&sim, CASTER), 25.0),
        "25 per BeaconCapacityCost"
    );
    let transport = sim.transport_of(DRONE).unwrap();
    assert_eq!((transport.caster, transport.arrives), (CASTER, tick + 1 + DELAY));
    // Ordered during the delay: held, and carried out on arrival.
    step(&mut sim, vec![move_to(DRONE, 1600.0, 300.0, false)]);
    let events = run(&mut sim, DELAY - 2);
    assert!(arrivals(&events).is_empty());
    assert_eq!(pos(&sim, DRONE), at, "frozen");
    assert_ne!(pos(&sim, CASTER), Vec2::new(300.0, 700.0), "the caster isn't held");
    let events = step(&mut sim, Vec::new());
    assert_eq!(arrivals(&events), vec![DRONE]);
    assert!(sim.transport_of(DRONE).is_none());
    assert!(
        pos(&sim, DRONE).distance(pos(&sim, CASTER)) < 40.0,
        "below the caster where it is now"
    );
    let arrived = pos(&sim, DRONE);
    run(&mut sim, 20);
    assert!(pos(&sim, DRONE).distance(Vec2::new(1600.0, 300.0)) < arrived.distance(Vec2::new(1600.0, 300.0)));
}

#[test]
fn the_gate_refuses_the_caster_a_unit_in_a_delay_and_too_little_energy() {
    let (_defs, mut sim) = game(40.0);
    let refused = |sim: &Sim, target| sim.validate(&cast_by(CASTER, target)).err();
    assert_eq!(refused(&sim, CASTER), Some(Reject::InvalidCastTarget));
    assert_eq!(refused(&sim, RIFLE), Some(Reject::NotEnoughEnergy), "50 with 40");
    step(&mut sim, vec![cast_by(CASTER, DRONE)]);
    assert!(near(energy_of(&sim, CASTER), 15.0));
    assert_eq!(
        refused(&sim, DRONE),
        Some(Reject::InvalidCastTarget),
        "already in a delay"
    );
    // Its own abilities wait for its arrival.
    assert!(sim.validate(&cast_by(DRONE, RIFLE)).is_err());
}

#[test]
fn one_caster_transports_another_an_aircraft_beside_it_and_runs_two_side_by_side() {
    let (_defs, mut sim) = game(200.0);
    step(&mut sim, vec![cast_by(CASTER, OTHER)]);
    step(&mut sim, vec![cast_by(CASTER, RIFLE)]);
    assert!(near(energy_of(&sim, CASTER), 100.0));
    let events = run(&mut sim, DELAY + 1);
    assert_eq!(
        arrivals(&events),
        vec![OTHER, RIFLE],
        "each at the end of its own delay"
    );
    let gap = pos(&sim, OTHER).distance(pos(&sim, CASTER));
    assert!(gap > 20.0 && gap < 120.0, "beside the caster: {gap}");
}

#[test]
fn the_caster_removed_the_unit_stays_idle_where_it_is() {
    let (_defs, mut sim) = game(200.0);
    let at = pos(&sim, DRONE);
    step(&mut sim, vec![cast_by(CASTER, DRONE), cast_by(CASTER, RIFLE)]);
    step(&mut sim, vec![move_to(DRONE, 1600.0, 300.0, false)]);
    step(
        &mut sim,
        vec![command(Command::Debug(DebugCommand::Remove { id: CASTER }))],
    );
    assert!(sim.transport_of(DRONE).is_none());
    assert!(sim.object(DRONE).unwrap().orders.as_ref().unwrap().is_idle());
    let events = run(&mut sim, DELAY + 2);
    assert!(arrivals(&events).is_empty());
    assert_eq!(pos(&sim, DRONE), at);
}

/// However its caster leaves the map, even by a way that no reference cleanup follows, the arrivals' check frees the
/// unit in the next tick.
#[test]
fn the_caster_gone_any_way_the_unit_is_freed_in_the_next_tick() {
    let (_defs, mut sim) = game(200.0);
    let at = pos(&sim, DRONE);
    step(&mut sim, vec![cast_by(CASTER, DRONE)]);
    step(&mut sim, vec![move_to(DRONE, 1600.0, 300.0, false)]);
    sim.objects.remove(&CASTER);
    let events = step(&mut sim, Vec::new());
    assert!(sim.transport_of(DRONE).is_none() && arrivals(&events).is_empty());
    assert!(sim.object(DRONE).unwrap().orders.as_ref().unwrap().is_idle());
    run(&mut sim, DELAY);
    assert_eq!(pos(&sim, DRONE), at);
}

/// Steps `sim` until `done`, at most 400 ticks: its events.
fn until(sim: &mut Sim, done: impl Fn(&Sim) -> bool) -> Vec<SimEvent> {
    let mut events = Vec::new();
    for _ in 0..400 {
        if done(sim) {
            break;
        }
        events.extend(step(sim, Vec::new()));
    }
    assert!(done(sim), "not in 400 ticks");
    events
}

fn destination(sim: &Sim, id: ObjectId) -> Option<Vec2> {
    let orders = sim.object(id).unwrap().orders.as_ref().unwrap();
    orders.current.as_ref().and_then(|active| active.order.destination())
}

/// Its first stop, where its queued Transports wait their turns.
const X: Vec2 = Vec2::new(600.0, 700.0);
/// Its last stop.
const Y: Vec2 = Vec2::new(1200.0, 200.0);

#[test]
fn queued_transports_are_paid_at_their_turns_back_to_back_and_the_caster_flies_on() {
    let (_defs, mut sim) = game(100.0);
    let commands = vec![
        move_to(CASTER, X.x, X.y, false),
        queued_cast(DRONE),
        queued_cast(RIFLE),
        move_to(CASTER, Y.x, Y.y, true),
    ];
    step(&mut sim, commands);
    assert!(energy_of(&sim, CASTER) > 99.0, "nothing paid when queued");
    let (mut events, mut before) = (Vec::new(), 0.0);
    for _ in 0..800 {
        if sim.transport_of(DRONE).is_some() {
            break;
        }
        before = energy_of(&sim, CASTER);
        events.extend(step(&mut sim, Vec::new()));
    }
    assert!(
        pos(&sim, CASTER).distance(X) < 64.0,
        "at its turn, there: {}",
        pos(&sim, CASTER)
    );
    events.extend(until(&mut sim, |sim| sim.transport_of(RIFLE).is_some()));
    let (drone, rifle) = (sim.transport_of(DRONE).unwrap(), sim.transport_of(RIFLE).unwrap());
    assert!(rifle.arrives - drone.arrives <= 1, "back to back");
    assert!(
        near(before - energy_of(&sim, CASTER), 75.0),
        "25 and 50, at their turns"
    );
    events.extend(step(&mut sim, Vec::new()));
    assert_eq!(destination(&sim, CASTER), Some(Y), "flying on during the delays");
    events.extend(run(&mut sim, DELAY));
    assert_eq!(arrivals(&events), vec![DRONE, RIFLE]);
    assert!(pos(&sim, CASTER).distance(Y) < X.distance(Y) - 30.0, "it didn't wait");
    assert!(
        pos(&sim, RIFLE).distance(pos(&sim, CASTER)) < 60.0,
        "below the caster where it is now"
    );
}

#[test]
fn a_queued_transport_short_of_energy_or_of_a_dead_target_is_skipped_and_the_queue_goes_on() {
    let (_defs, mut sim) = game(30.0);
    let commands = vec![
        move_to(CASTER, X.x, X.y, false),
        queued_cast(RIFLE),
        queued_cast(OTHER),
        queued_cast(DRONE),
        move_to(CASTER, Y.x, Y.y, true),
    ];
    step(&mut sim, commands);
    let mut events = step(
        &mut sim,
        vec![command(Command::Debug(DebugCommand::Remove { id: OTHER }))],
    );
    events.extend(until(&mut sim, |sim| sim.transport_of(DRONE).is_some()));
    events.extend(run(&mut sim, DELAY + 1));
    let dropped: Vec<ObjectId> = (events.iter())
        .filter_map(|e| match e {
            SimEvent::OrderDropped {
                unit,
                order: OrderKind::CastOn { target, .. },
            } if *unit == CASTER => Some(*target),
            _ => None,
        })
        .collect();
    assert_eq!(
        dropped,
        vec![RIFLE, OTHER],
        "50 with about 30, then a target gone: with the refusal feedback"
    );
    assert_eq!(arrivals(&events), vec![DRONE], "the next one runs");
    assert!(energy_of(&sim, CASTER) < 10.0, "the Drone's 25 only");
    assert_eq!(destination(&sim, CASTER), Some(Y));
}

#[test]
fn a_transport_under_way_survives_save_and_load() {
    let (_defs, mut sim) = game(200.0);
    step(&mut sim, vec![cast_by(CASTER, DRONE)]);
    run(&mut sim, 5);
    let mut loaded: Sim = serde_json::from_str(&serde_json::to_string(&sim).unwrap()).unwrap();
    assert_eq!(loaded.transport_of(DRONE), sim.transport_of(DRONE));
    assert_eq!(loaded.state_hash(), sim.state_hash());
    assert_eq!(arrivals(&run(&mut loaded, DELAY)), arrivals(&run(&mut sim, DELAY)));
    assert_eq!(loaded.state_hash(), sim.state_hash());
}

/// The open map of [`game`].
fn open_map() -> String {
    format!("{}\n", ".".repeat(60)).repeat(22)
}

/// Steps `sim` `ticks` times, checking the movement invariants after each (`crate::testing::invariants`): its events.
fn run_checked(sim: &mut Sim, ticks: u32) -> Vec<SimEvent> {
    let mut invariants = Invariants::new(sim);
    let inputs = TickInputs { commands: Vec::new() };
    let mut events = Vec::new();
    for _ in 0..ticks {
        sim.step(&inputs);
        events.extend(sim.events().iter().cloned());
        if let Err(violation) = invariants.check(sim, &inputs) {
            panic!("tick {}: {violation:?}", sim.tick());
        }
    }
    events
}

#[test]
fn a_ground_unit_brought_over_a_cliff_arrives_at_the_nearest_walkable_spot() {
    // Cliffs on tiles 3..11 × 8..14, the caster above (4, 10): the nearest open ground is to the west.
    let row = |y: usize| match y {
        8..14 => format!("...{}{}\n", "c".repeat(8), ".".repeat(49)),
        _ => format!("{}\n", ".".repeat(60)),
    };
    let map: String = (0..22).map(row).collect();
    let (_defs, mut sim) = game_on(&map, 200.0, |builder| builder);
    step(&mut sim, vec![cast_by(CASTER, DRONE)]);
    let events = run_checked(&mut sim, DELAY);
    assert_eq!(arrivals(&events), vec![DRONE]);
    let (at, caster) = (pos(&sim, DRONE), pos(&sim, CASTER));
    assert!(at.x < 192.0, "west of the cliffs: {at}");
    assert!(at.distance(caster) < 256.0, "{at} from {caster}");
}

#[test]
fn a_ground_unit_brought_into_a_crowd_arrives_at_the_nearest_free_spot() {
    let crowd = [
        (300.0, 700.0),
        (350.0, 700.0),
        (250.0, 700.0),
        (300.0, 750.0),
        (300.0, 650.0),
    ];
    let (_defs, mut sim) = game_on(&open_map(), 200.0, |builder| {
        crowd.iter().fold(builder, |builder, &(x, y)| {
            builder.spawn(ObjectKind::RifleLegionnaire, Some(P1), SpawnAt::Point(Vec2::new(x, y)))
        })
    });
    step(&mut sim, vec![cast_by(CASTER, DRONE)]);
    let mut events = run_checked(&mut sim, DELAY - 1);
    let (below, facing) = (pos(&sim, CASTER), sim.object(DRONE).unwrap().facing);
    assert!(
        sim.check_unit_fits_facing(ObjectKind::Drone, below, facing, Some(DRONE))
            .is_err(),
        "taken"
    );
    events.extend(run_checked(&mut sim, 1));
    assert_eq!(arrivals(&events), vec![DRONE]);
    let at = pos(&sim, DRONE);
    assert!(
        sim.check_unit_fits_facing(ObjectKind::Drone, at, facing, Some(DRONE))
            .is_ok(),
        "free: {at}"
    );
    assert!(at.distance(below) < 100.0, "the nearest: {at} from {below}");
}

/// `systems/units.md > Underground Collision` (Surfacing): a unit is put on the map where its turned Silhouette is
/// clear of the blocking footprints, not only its bounding box. A Transport facing south-east beside the corner of a
/// Factory (tiles (4, 4) to (6, 6), so its corner is at (448, 448)): where its bounding box reaches over the footprint
/// but its outline stays clear it fits; moved on to overlap the corner, it is refused.
#[test]
fn a_turned_silhouette_beside_a_footprints_corner_fits_where_it_is_clear_of_it() {
    use crate::paths::box_overlaps_rect;
    let kind = ObjectKind::SubterraneanTransport;
    let (_defs, sim) = game_on(&open_map(), 200.0, |builder| {
        builder.spawn(ObjectKind::Factory, Some(P2), SpawnAt::Tile(TilePos::new(4, 4)))
    });
    let facing = std::f32::consts::FRAC_PI_4;
    let rect = crate::nav::TileRect::new(TilePos::new(4, 4), 3, 3);
    let half = crate::shape::Shape::silhouette(kind, Vec2::ZERO, facing).bound_half();
    // Along the diagonal off the corner, 20 su apart.
    let at = |along: f32| Vec2::splat(448.0 + along);
    let fits = |along: f32| sim.check_unit_fits_facing(kind, at(along), facing, None).is_ok();
    let over = (0..40)
        .map(|n| n as f32 * 2.0)
        .find(|&along| box_overlaps_rect(at(along), half, rect) && fits(along));
    let along = over.expect("a spot where the box overlaps the footprint and the outline is clear");
    assert!(fits(along), "the outline is clear of the corner: {}", at(along));
    assert!(!fits(0.0), "on the corner it overlaps");
    assert!(!fits(along - 40.0), "inside the footprint");
}

#[test]
fn a_frozen_unit_takes_damage_and_its_death_ends_the_transport() {
    let enemy = |builder: ScenarioBuilder, y: f32| {
        builder.spawn(
            ObjectKind::RifleLegionnaire,
            Some(P2),
            SpawnAt::Point(Vec2::new(1500.0, y)),
        )
    };
    let (_defs, mut sim) = game_on(&open_map(), 200.0, |builder| enemy(enemy(builder, 650.0), 750.0));
    sim.objects.get_mut(&DRONE).unwrap().hp = Some(5.0);
    let attack = PlayerCommand {
        player: P2,
        command: Command::Order {
            units: vec![ObjectId(5), ObjectId(6)],
            kind: OrderKind::Attack(DRONE),
            queue: false,
        },
    };
    step(&mut sim, vec![cast_by(CASTER, DRONE), attack]);
    let events = run(&mut sim, DELAY + 1);
    assert!(
        events.iter().any(|e| matches!(e, SimEvent::Removed(DRONE))),
        "killed during the delay"
    );
    assert!(sim.object(DRONE).is_none());
    assert!(arrivals(&events).is_empty());
}

#[test]
fn a_conversion_under_way_finishes_during_the_delay() {
    let (_defs, mut sim) = game(200.0);
    let convert = command(Command::Ability {
        units: vec![RIFLE],
        ability: Ability::Convert,
    });
    step(&mut sim, vec![convert, cast_by(CASTER, RIFLE)]);
    let form = |sim: &Sim| {
        let o = sim.object(RIFLE).unwrap();
        crate::toggle::form_of(o.kind, o.mode_toggle.as_ref())
    };
    assert_eq!(form(&sim), ObjectKind::RifleLegionnaire, "under way at the cast");
    run(&mut sim, DELAY - 4);
    assert!(sim.transport_of(RIFLE).is_some());
    assert_eq!(form(&sim), ObjectKind::SabreLegionnaire, "finished while frozen");
}

#[test]
fn a_weapon_reloading_at_the_cast_fires_at_once_on_arrival() {
    // A target beside the Rifle and another near the caster, each too tough to die meanwhile.
    let target = |builder: ScenarioBuilder, x: f32, y: f32| {
        builder.spawn(ObjectKind::Drone, Some(P2), SpawnAt::Point(Vec2::new(x, y)))
    };
    let (_defs, mut sim) = game_on(&open_map(), 200.0, |builder| {
        target(target(builder, 1400.0, 1000.0), 300.0, 800.0)
    });
    for id in [ObjectId(5), ObjectId(6)] {
        sim.objects.get_mut(&id).unwrap().hp = Some(10_000.0);
    }
    let phase = |sim: &Sim| sim.object(RIFLE).unwrap().attack.as_ref().unwrap().phase;
    for _ in 0..100 {
        if phase(&sim) == Some(AttackPhase::Reloading) {
            break;
        }
        step(&mut sim, Vec::new());
    }
    assert_eq!(phase(&sim), Some(AttackPhase::Reloading));
    step(&mut sim, vec![cast_by(CASTER, RIFLE)]);
    let events = run(&mut sim, DELAY);
    assert_eq!(arrivals(&events), vec![RIFLE]);
    assert_eq!(phase(&sim), None, "its reload ran out during the delay");
    step(&mut sim, Vec::new());
    let aiming = matches!(
        phase(&sim),
        Some(AttackPhase::Aiming { .. } | AttackPhase::AimingAt { .. })
    );
    assert!(aiming, "at once: {:?}", phase(&sim));
}

#[test]
fn a_drone_that_has_started_deploying_is_refused() {
    let (_defs, mut sim) = game(200.0);
    let deploy = OrderKind::Deploy {
        origin: TilePos::new(21, 10),
    };
    step(&mut sim, vec![order(DRONE, deploy, false)]);
    for _ in 0..200 {
        if sim.object(DRONE).unwrap().kind != ObjectKind::Drone {
            break;
        }
        step(&mut sim, Vec::new());
    }
    assert_eq!(sim.object(DRONE).unwrap().kind, ObjectKind::Beacon);
    assert_eq!(
        sim.validate(&cast_by(CASTER, DRONE)).err(),
        Some(Reject::InvalidCastTarget)
    );
}

/// `systems/mechanics/energy_and_effects.md > Cast archetypes > Targeted unit cast` (Casting and the caster's orders):
/// flying a route, the caster Transports a unit, a cast without a range, and flies on along it.
#[test]
fn a_caster_flying_a_route_transports_a_unit_and_flies_on() {
    let (_defs, mut sim) = game(50.0);
    step(
        &mut sim,
        vec![move_to(CASTER, X.x, X.y, false), move_to(CASTER, Y.x, Y.y, true)],
    );
    run(&mut sim, 5);
    step(&mut sim, vec![cast_by(CASTER, DRONE)]);
    assert!(sim.transport_of(DRONE).is_some(), "cast at once");
    assert_eq!(destination(&sim, CASTER), Some(X), "its route kept");
    until(&mut sim, |sim| destination(sim, CASTER) == Some(Y));
    until(&mut sim, |sim| pos(sim, CASTER).distance(Y) < 20.0);
}
