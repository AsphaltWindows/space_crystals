//! The Assault Bike's rockets (`factions/syndicate/units/assault_bike.md > AttackAttributes`; `systems/combat.md >
//! DoublyDisjointed`, `systems/combat.md > AoEDamage`): unguided, fired to where the target stood at the end of Aiming,
//! so a target that moves on is missed; a burst of 40 su keeps the domain of what it was fired at. Units are spawned
//! directly, with auto-targeting off, so that nobody fights but on orders.

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{Faction, ObjectId, ObjectKind, OrderKind, PlayerId, SU_PER_GU, SimEvent, SpawnAt, Target, Tick, Vec2};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const BIKE: ObjectId = ObjectId(1);

fn field() -> ScenarioBuilder {
    ScenarioBuilder::new(&vec![".".repeat(40); 24].join("\n"))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Cults)
}

fn at(x: f32, y: f32) -> SpawnAt {
    SpawnAt::Point(Vec2::new(x, y))
}

/// The Bike's first launch, once it comes (bounded): its tick, its aim point and the tick it lands.
fn launch(t: &mut TestSim) -> (Tick, Vec2, Tick) {
    for _ in 0..300 {
        t.step();
        let found = (t.events().iter()).find_map(|(tick, e)| match *e {
            SimEvent::ProjectileLaunched {
                shooter, to, lands_at, ..
            } if shooter == BIKE => Some((*tick, to, lands_at)),
            _ => None,
        });
        if let Some(found) = found {
            return found;
        }
    }
    panic!("the Bike never fired\n{}", t.ascii(None));
}

/// Every object the Bike's bursts hit so far.
fn hit(t: &TestSim) -> Vec<ObjectId> {
    (t.events().iter())
        .filter_map(|(_, e)| match *e {
            SimEvent::Hit { attacker, target, .. } if attacker == BIKE => Some(target),
            _ => None,
        })
        .collect()
}

/// The Bike's bursts so far: centre and radius.
fn blasts(t: &TestSim) -> Vec<(Vec2, f32)> {
    (t.events().iter())
        .filter_map(|(_, e)| match *e {
            SimEvent::Blast {
                at,
                radius,
                attacker: Some(attacker),
            } if attacker == BIKE => Some((at, radius)),
            _ => None,
        })
        .collect()
}

fn move_to(t: &mut TestSim, tick: Tick, units: &[u32], x: f32, y: f32) {
    let units: Vec<ObjectId> = units.iter().copied().map(ObjectId).collect();
    t.order_at(tick, P2, &units, OrderKind::Move(Target::Point(Vec2::new(x, y))), false);
}

/// A rocket at a Sparrow that flies on bursts where it was, in the air, 40 su wide: the Sparrow is not hit, and a
/// Drone on the ground under that spot, spawned as the rocket flies, is not either (the burst keeps the air's domain).
#[test]
fn a_rocket_at_an_aircraft_that_flies_on_misses_it_and_spares_the_ground_beneath() {
    let mut t = field()
        .spawn(ObjectKind::AssaultBike, Some(P1), at(600.0, 640.0))
        .spawn(ObjectKind::Sparrow, Some(P2), at(880.0, 420.0))
        .start();
    t.without_auto_targeting();
    move_to(&mut t, 2, &[2], 880.0, 1400.0);
    t.order_at(2, P1, &[BIKE], OrderKind::Attack(ObjectId(2)), false);
    let (tick, spot, lands_at) = launch(&mut t);
    t.spawn_unit_at(tick + 1, ObjectKind::Drone, P2, spot)
        .run_until(lands_at);
    assert_eq!(blasts(&t), [(spot, 40.0)], "one burst of 40 su on the aim point");
    let sparrow = t.sim().object(ObjectId(2)).expect("flying on");
    assert!(sparrow.pos.distance(spot) > 60.0, "long gone: {}", sparrow.pos);
    assert_eq!(hit(&t), [], "nothing is hit, the Drone beneath included");
}

/// A walker that leaves the aim point dodges: a fast enemy Bike, driving across the Bike's line, is far from
/// where it was at the end of Aiming when the rocket lands.
#[test]
fn a_rocket_at_a_walker_that_leaves_the_aim_point_misses_it() {
    let mut t = field()
        .spawn(ObjectKind::AssaultBike, Some(P1), at(600.0, 640.0))
        .spawn(ObjectKind::AssaultBike, Some(P2), at(880.0, 450.0))
        .start();
    t.without_auto_targeting();
    move_to(&mut t, 2, &[2], 880.0, 1400.0);
    t.order_at(2, P1, &[BIKE], OrderKind::Attack(ObjectId(2)), false);
    let (_, spot, lands_at) = launch(&mut t);
    t.run_until(lands_at);
    let target = t.sim().object(ObjectId(2)).expect("driving on");
    assert!(
        target.pos.distance(spot) > 60.0,
        "it left the aim point: {}",
        target.pos
    );
    assert_eq!(blasts(&t).len(), 1, "the burst came");
    assert_eq!(hit(&t), [], "and missed");
}

/// A rocket at a Sparrow in a tight flight of five, in a column 44 su apart flying along it, misses its target, which
/// has flown on, and hits a neighbour flying through the burst's 40 su; the Drone on the ground below is spared.
#[test]
fn a_rocket_at_an_aircraft_in_a_tight_flight_hits_a_neighbour() {
    let mut scenario = field().spawn(ObjectKind::AssaultBike, Some(P1), at(600.0, 640.0));
    for k in 0..5 {
        scenario = scenario.spawn(ObjectKind::Sparrow, Some(P2), at(880.0, 300.0 + 44.0 * k as f32));
    }
    let mut t = scenario.start();
    t.without_auto_targeting();
    move_to(&mut t, 2, &[2, 3, 4, 5, 6], 880.0, 1400.0);
    t.order_at(2, P1, &[BIKE], OrderKind::Attack(ObjectId(4)), false);
    let (tick, spot, lands_at) = launch(&mut t);
    t.spawn_unit_at(tick + 1, ObjectKind::Drone, P2, spot)
        .run_until(lands_at);
    let struck = hit(&t);
    assert!(!struck.contains(&ObjectId(4)), "the target flew on: {struck:?}");
    assert!(!struck.is_empty(), "a neighbour flew into the burst: {struck:?}");
    assert!(
        struck.iter().all(|n| (2..=6).contains(&n.0)),
        "only aircraft, not the Drone: {struck:?}"
    );
}

/// At 6 grid units a Bike's rocket (896 su a second) lands a little sooner than a Rocketman's missile (832 su a
/// second), each flight time its distance over its def's speed.
#[test]
fn a_bike_s_rocket_lands_a_little_sooner_than_a_rocketman_s_missile() {
    let speed = |kind: ObjectKind| {
        let unit = kind.def().unit.as_ref().expect("a unit");
        unit.attack.expect("an attack").projectile_speed.expect("a projectile")
    };
    let distance = 6.0 * SU_PER_GU;
    let bike = distance / speed(ObjectKind::AssaultBike);
    let rocketman = distance / speed(ObjectKind::Rocketman);
    assert!(bike < rocketman, "{bike} ticks against {rocketman}");
    assert!(
        rocketman - bike < 2.0,
        "a little sooner: {bike} against {rocketman} ticks"
    );
}
