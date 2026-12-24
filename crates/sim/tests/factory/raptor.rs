//! The Raptor in a fight (`factions/gdo/units/raptor.md`), on a WheeledVehicle's FixedTurnRadiusMovement. On an open
//! field, auto-targeting off: player 1's Raptor attacks player 2's Peacekeeper (`factions/gdo/units/peacekeeper.md`),
//! which a missile hits for 13, six killing it. The cases of a unit that can't aim from where it stands, the Assault
//! Bike's (`tests/vehicle_assembly/mortar.rs`), are pinned for the Raptor too, the second wheeled vehicle with a narrow
//! turret (`orders::engage`'s `rests_in_arc`), apart in [`close_range`].

mod close_range;

use sc_sim::combat::turret_facing;
use sc_sim::math;

use super::*;

/// The Raptor and the Peacekeeper of [`field`].
const RAPTOR_ID: ObjectId = ObjectId(3);
const PK_ID: ObjectId = ObjectId(4);
/// A missile's hit on a Peacekeeper wholly inside its burst: its Damage 30 over the burst's circle of π × 24² su², the
/// Peacekeeper's area of it, less its PointArmor 1 for each light infantry area (`systems/units.md > FullArmor`).
const HIT: f32 = 30.0 * sc_sim::combat::LIGHT_INFANTRY_AREA / (math::PI * 24.0 * 24.0) - 1.0;
/// Half the turret's 60° full arc, radians.
const HALF_ARC: f32 = 30.0 * math::PI / 180.0;
/// One degree, radians: `tuning::combat::Combat::facing_tolerance`.
const DEGREE: f32 = math::PI / 180.0;
/// Range 5 grid units, space units: from the Raptor's centre to the target's shape (`combat::range_distance`).
const RANGE: f32 = 5.0 * 64.0;
/// Pursuit braking's margin inside the Range (`systems/controls/command_behaviors.md > AttackingObject > Algorithm`
/// step 4): two ticks at the Raptor's top speed of 9 su a tick (`tuning::orders::Orders::pursuit_margin_ticks`).
const MARGIN: f32 = 18.0;
/// How far ahead of its average pace of 4.5 su a tick (144 su/s) a running Peacekeeper gets in its four long steps in a
/// row, of 1.6 times the pace each (7.2 su, 28.8 su together: `systems/units.md > StrideMovement`): the distance at a
/// launch that lands after the four runs over the band an even pace gives by up to as much, still inside the Range.
const STRIDE_AHEAD: f32 = 1.6 * 4.0 * 4.5 - 4.0 * 4.5;
/// The nearest to the Peacekeeper a launch is, a measure: the Raptor brakes to a stop (pursuit braking) once the
/// Peacekeeper has stopped at the end of its run: 264.3 su off in the first test, 291.4 su in the second.
const NEAREST: f32 = 260.0;

/// Both players' Deployment Centers far off on a flat 40 × 30 map; player 1's Raptor ([`RAPTOR_ID`]), standing and
/// facing east at `raptor`, and player 2's Peacekeeper ([`PK_ID`]) at `pk`, spawned in tick 1, which has run;
/// auto-targeting off.
fn field(raptor: Vec2, pk: Vec2) -> TestSim {
    let mut t = ScenarioBuilder::new(&flat(40, 30))
        .faction(P1, Faction::Gdo)
        .faction(P2, Faction::Gdo)
        .spawn(ObjectKind::DeploymentCenter, Some(P1), tile(2, 2))
        .spawn(ObjectKind::DeploymentCenter, Some(P2), tile(34, 2))
        .start();
    t.without_auto_targeting();
    t.spawn_unit_at(1, RAPTOR, P1, raptor).spawn_unit_at(1, PK, P2, pk);
    t.run_until(1);
    assert_eq!(object(&t, RAPTOR_ID).facing, 0.0, "facing east");
    t
}

/// The missiles launched so far: (tick, shooter).
fn launches(t: &TestSim) -> Vec<(Tick, ObjectId)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::ProjectileLaunched { shooter, .. } => Some((*tick, shooter)),
            _ => None,
        })
        .collect()
}

/// The tick `id` died in, if it did.
fn died(t: &TestSim, id: ObjectId) -> Option<Tick> {
    (t.events().iter()).find_map(|(tick, e)| match *e {
        SimEvent::Died { id: dead, .. } if dead == id => Some(*tick),
        _ => None,
    })
}

/// One tick of a [`chase`]: what the Raptor did in it.
#[derive(Debug)]
struct Moment {
    tick: Tick,
    launched: bool,
    speed: f32,
    /// Its turret's angle off its hull's facing and off the bearing to the Peacekeeper, radians in `(-PI, PI]`.
    off_hull: f32,
    off_target: f32,
    /// Its Range's measure to the Peacekeeper: from its centre to the Peacekeeper's shape.
    distance: f32,
}

impl Moment {
    fn of(t: &TestSim, launched: bool) -> Moment {
        let (raptor, pk) = (object(t, RAPTOR_ID), object(t, PK_ID));
        let turret = turret_facing(raptor).expect("a turret");
        let bearing = math::vector_angle(pk.pos - raptor.pos);
        Moment {
            tick: t.sim().tick(),
            launched,
            speed: t.mover(RAPTOR_ID.0).momentum.length(),
            off_hull: math::wrap_angle(turret - raptor.facing),
            off_target: math::wrap_angle(turret - bearing),
            distance: shape(t, RAPTOR_ID).range_to(&shape(t, PK_ID)),
        }
    }
}

/// [`field`] with the Raptor at (300, 1400) and the Peacekeeper `start` degrees north of its facing, in its Range (from
/// its centre, `systems/combat.md > Range Measurement`) and sight: 336 su off less 24 su for the line's run along its
/// facing and 16 for its run across it (24 su straight ahead, about 28 at 20° off its facing), some 296 su from its
/// centre to the Peacekeeper's edge.
/// In tick 2 the Peacekeeper, turned that way first ([`TestSim::face`]), runs off `run` degrees north
/// of east and the Raptor attacks it. Runs until the Peacekeeper dies, within 600 ticks; returns the game and each
/// tick of the chase.
fn chase(start: f32, run: f32) -> (TestSim, Vec<Moment>) {
    let from = Vec2::new(300.0, 1400.0);
    let line = math::facing_vector(-start.to_radians());
    // 24 su for the line's run along its facing (east), 16 for its run across it.
    let extent = 24.0 * line.x.abs() + 16.0 * line.y.abs();
    let pk = from + line * (336.0 - extent);
    let mut t = field(from, pk);
    t.face(PK_ID.0, -run.to_radians());
    let to = pk + math::facing_vector(-run.to_radians()) * 1600.0;
    t.at(2, P2, order(&[PK_ID], OrderKind::Move(at(to))));
    t.at(2, P1, order(&[RAPTOR_ID], OrderKind::Attack(PK_ID)));
    let mut moments = Vec::new();
    while died(&t, PK_ID).is_none() {
        assert!(t.sim().tick() < 600, "the Peacekeeper killed\n{}", t.ascii(None));
        let before = launches(&t).len();
        t.step();
        if t.sim().object(PK_ID).is_some() {
            moments.push(Moment::of(&t, launches(&t).len() > before));
        }
    }
    (t, moments)
}

/// The Raptor hits a Peacekeeper that flees at its own 144 su/s (4.5 su a tick) from Range 5, its turret tracking while
/// the hull drives, and launches about every 2.5 seconds while it chases: pursuit braking's stop-start is accepted
/// (`systems/controls/command_behaviors.md > AttackingObject > Algorithm`, Pursuit braking). The Peacekeeper, 312 su
/// ahead of it, runs off 10° north of east in its strides, 1600 su in all, 355 ticks; the Raptor from rest, its target
/// in Range and arc and running off, drives after it from the start, and brakes to a stop well inside the Range as it
/// gets near it again (the Range less the [`MARGIN`], two ticks of its top speed of 9 su a tick); while it speeds up
/// again the Peacekeeper slips out of Range during the reload, which cuts the next aim, so that a launch comes 16 ticks
/// (Aiming 12, Firing 4) after the Peacekeeper is back in Range for good, 71 to 81 ticks apart (56 of the cycle: Aiming
/// 12, Firing 4, Cooldown 8 and Reload 32), as measured: in ticks 39, 110, 190, 271 and 351. Range is measured to the
/// Peacekeeper's edge, a radius from its centre every way. The Peacekeeper then stands at the end of its run, and the
/// Raptor, at rest 299.6 su from its edge, launches once a cycle, every 56 ticks: 407, 463, 519 and 575. Each missile
/// flies about 302 su at 22.75 su a tick: while the Peacekeeper runs it closes 22.75 - 4.5 = 18.25 su a tick, 15 to 17
/// ticks to the burst; at rest 14 ticks. It bursts for [`HIT`] (30 over the burst's circle for the round Peacekeeper's
/// area, less its PointArmor 1 for it), and the ninth kills it (MaxHP 75), in tick 589.
#[test]
fn its_pursuit_braking_stops_and_starts_after_a_fleeing_peacekeeper() {
    let (t, moments) = chase(0.0, 10.0);
    let launched: Vec<Tick> = launches(&t).iter().map(|&(tick, _)| tick).collect();
    assert_eq!(
        launched,
        [39, 110, 190, 271, 351, 407, 463, 519, 575],
        "71 to 81 ticks apart while it chases, then 56"
    );
    let hits = hits_on(&t, PK_ID);
    assert_eq!(hits.len(), 9, "nine missiles: {hits:?}");
    for (&(hit, shooter, damage), launch) in hits.iter().zip(&launched) {
        assert_eq!(shooter, RAPTOR_ID);
        assert!((damage - HIT).abs() < 1e-3, "{damage}, not {HIT}");
        // About 300 su to fly at 22.75 su a tick less the running Peacekeeper's 4.5 (up to 17 ticks), 14 at rest.
        assert!(
            (13..=17).contains(&(hit - launch)),
            "hit in tick {hit}, launched in {launch}"
        );
    }
    assert_eq!(
        died(&t, PK_ID),
        Some(hits[8].0),
        "the ninth kills it (9 × 8.49 of its 75 HP)"
    );
    for moment in moments.iter().filter(|moment| moment.launched) {
        assert!(
            (NEAREST..=RANGE - MARGIN + 4.0 + STRIDE_AHEAD).contains(&moment.distance),
            "tick {}: launched {} su off",
            moment.tick,
            moment.distance
        );
    }
    let raptor = object(&t, RAPTOR_ID);
    assert!(raptor.pos.x > 300.0 + 300.0, "it drove after it: {}", raptor.pos);
    assert!(
        raptor.facing < -4.0 * DEGREE,
        "and turned after it: {}",
        raptor.facing.to_degrees()
    );
    for moment in &moments[1..] {
        assert!(
            moment.off_target.abs() <= DEGREE,
            "tick {}: its turret {}° off the Peacekeeper",
            moment.tick,
            moment.off_target.to_degrees()
        );
    }
    assert!(moments.iter().any(|moment| moment.speed >= 2.5), "it drove");
}

/// Its turret, tracking while the hull drives: the Peacekeeper 20° north of the Raptor's facing, 308 su off, runs off
/// 45° north of east at its own 144 su/s, facing its way. The Raptor's turret turns the 20° onto it at its 15° a tick;
/// the Raptor sets off after it as soon as braking would let it run past the Range less the [`MARGIN`] (pursuit
/// braking), and its hull turns toward it, so that the first missile leaves in tick 37 (the Aiming waits on the turn)
/// with the hull on it: the turret within a degree of the hull's facing. Then it drives after the Peacekeeper, its hull
/// turning toward it, and its turret holds on it every tick, turned back the other way on its hull as the hull turns
/// under it. Only Firing and Cooldown hold the turret where it is on the hull (`systems/combat.md > AttackPhase`),
/// from the third tick before each launch to the eighth after it: the hull, turning under it then, swings it off the
/// Peacekeeper, and it turns back onto it at its 15° a tick as the Raptor drives on. The second missile leaves in tick
/// 117, 80 ticks after the first: the Peacekeeper slipped out of Range in the reload and cut the next aim (pursuit
/// braking's stop-start is accepted: `systems/controls/command_behaviors.md > AttackingObject > Algorithm`), and it
/// fires on the move. Then a launch every 56 ticks (Aiming 12, Firing 4, Cooldown 8, Reload 32), each with the
/// Peacekeeper inside its Range, but that the Peacekeeper slips out of Range in the reload twice more: the fifth and
/// sixth leave in ticks 302 and 373, 73 and 71 ticks after the one before, as measured. Range is measured to the
/// Peacekeeper's edge, a radius from its centre every way. Nine hits kill it.
#[test]
fn its_turret_holds_its_target_while_the_hull_drives_and_turns_under_it() {
    let (t, moments) = chase(20.0, 45.0);
    let first = moments.iter().find(|moment| moment.launched).expect("a launch");
    assert_eq!(first.tick, 37);
    // The hull has turned onto it by then: the turret within a degree of the hull's facing and of the Peacekeeper.
    assert!(
        first.off_hull.abs() <= DEGREE && first.off_target.abs() <= DEGREE,
        "its turret {}° off its hull",
        first.off_hull.to_degrees()
    );
    let launch_ticks: Vec<Tick> = (moments.iter())
        .filter(|moment| moment.launched)
        .map(|moment| moment.tick)
        .collect();
    // Firing 4 and Cooldown 8: the phases that hold the turret, the third tick before a launch to the eighth after it.
    let held = |tick: Tick| {
        launch_ticks
            .iter()
            .any(|&launch| (launch - 3..=launch + 8).contains(&tick))
    };
    for pair in moments.windows(2) {
        let (before, moment) = (&pair[0], &pair[1]);
        if held(moment.tick) {
            assert!(
                near(moment.off_hull, before.off_hull, 1e-4),
                "tick {}: its turret held on its hull: {pair:?}",
                moment.tick
            );
        } else if moment.tick <= 3 {
            // Turning onto it from 20° off at its 15° a tick, in ticks 2 and 3.
            assert!(
                moment.off_target.abs() < before.off_target.abs(),
                "tick {}: its turret turns onto the Peacekeeper: {pair:?}",
                moment.tick
            );
        } else if (0..=2).any(|back| held(before.tick - back)) {
            // At its 15° a tick, the turn back takes a tick or two.
            assert!(
                moment.off_target.abs() < before.off_target.abs().max(DEGREE),
                "tick {}: its turret turns back onto the Peacekeeper: {pair:?}",
                moment.tick
            );
        } else {
            assert!(
                moment.off_target.abs() <= DEGREE,
                "tick {}: its turret {}° off the Peacekeeper",
                moment.tick,
                moment.off_target.to_degrees()
            );
        }
        assert!(
            moment.off_hull.abs() <= HALF_ARC + DEGREE,
            "tick {}: in its arc",
            moment.tick
        );
    }
    let tracking = |moment: &Moment| {
        moment.speed >= sc_sim::units::per_sec(48.0)
            && moment.off_hull.abs() >= 2.0 * DEGREE
            && moment.off_target.abs() <= DEGREE
    };
    assert!(moments.iter().any(tracking), "{moments:#?}");
    let launched: Vec<&Moment> = moments.iter().filter(|moment| moment.launched).collect();
    assert!(launched[1].speed > 0.0, "the second on the move: {:?}", launched[1]);
    let apart: Vec<Tick> = launched.windows(2).map(|pair| pair[1].tick - pair[0].tick).collect();
    assert_eq!(apart, [80, 56, 56, 73, 71, 56, 56, 56], "{launched:?}");
    for moment in &launched {
        assert!(
            (NEAREST..=RANGE - MARGIN + 4.0 + STRIDE_AHEAD).contains(&moment.distance),
            "{moment:?}"
        );
    }
    assert_eq!(hits_on(&t, PK_ID).len(), 9);
    let facing = object(&t, RAPTOR_ID).facing;
    assert!(facing < -30.0 * DEGREE, "its hull turned: {}", facing.to_degrees());
}

/// A Raptor opens fire at 5 grid units and not beyond (`factions/gdo/units/raptor.md > AttackAttributes`; Range 5):
/// ordered onto a standing Peacekeeper whose shape is within 320 su of its centre it launches from where it stands, in
/// tick 17; onto one beyond 320 su it first drives toward it, and has left its place by tick 10.
#[test]
fn it_opens_fire_at_5_grid_units_and_not_beyond() {
    let from = Vec2::new(300.0, 1400.0);
    for (centres, in_range) in [(300.0, true), (370.0, false)] {
        let mut t = field(from, from + Vec2::new(centres, 0.0));
        let apart = shape(&t, RAPTOR_ID).range_to(&shape(&t, PK_ID));
        assert_eq!(
            apart <= RANGE,
            in_range,
            "{apart} su from its centre to the Peacekeeper's shape"
        );
        t.at(2, P1, order(&[RAPTOR_ID], OrderKind::Attack(PK_ID)));
        t.run_until(10);
        let moved = object(&t, RAPTOR_ID).pos.distance(from) > 0.5;
        assert_eq!(moved, !in_range, "{centres} su off");
        if in_range {
            t.run_until(18);
            assert_eq!(launches(&t), [(17, RAPTOR_ID)], "a launch from where it stood");
        }
    }
}

/// A Raptor attacks and hits an aircraft with its homing missiles (`factions/gdo/units/raptor.md > AttackAttributes`:
/// ground and air): given an Attack on a Sparrow 4 grid units off, it launches at it and hits it.
#[test]
fn it_attacks_and_hits_an_aircraft_with_its_homing_missiles() {
    let sparrow = ObjectId(5);
    let from = Vec2::new(300.0, 1400.0);
    let mut t = field(from, Vec2::new(1800.0, 1400.0));
    t.spawn_unit_at(2, ObjectKind::Sparrow, P2, from + Vec2::new(256.0, 0.0));
    t.run_until(2);
    assert_eq!(object(&t, sparrow).kind, ObjectKind::Sparrow);
    t.at(3, P1, order(&[RAPTOR_ID], OrderKind::Attack(sparrow)));
    t.run_until(120);
    assert!(
        launches(&t).iter().any(|&(_, shooter)| shooter == RAPTOR_ID),
        "it launched"
    );
    let hits = hits_on(&t, sparrow);
    assert!(!hits.is_empty(), "it hit the aircraft");
    assert!(
        hits.iter()
            .all(|&(_, shooter, damage)| shooter == RAPTOR_ID && damage > 0.0),
        "{hits:?}"
    );
}
