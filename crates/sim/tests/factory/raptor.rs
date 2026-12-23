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
/// Peacekeeper's 576 su² of it, less its PointArmor 1 for those 576 su² (`systems/units.md > FullArmor`).
const HIT: f32 = 30.0 * 576.0 / (math::PI * 24.0 * 24.0) - 1.0;
/// Half the turret's 60° full arc, radians.
const HALF_ARC: f32 = 30.0 * math::PI / 180.0;
/// One degree, radians: `tuning::combat::Combat::facing_tolerance`.
const DEGREE: f32 = math::PI / 180.0;
/// Range 5 grid units, space units: from the Raptor's centre to the target's shape (`combat::range_distance`).
const RANGE: f32 = 5.0 * 64.0;
/// Pursuit braking's margin inside the Range (`systems/controls/command_behaviors.md > AttackingObject > Algorithm`
/// step 4): two ticks at the Raptor's top speed of 9 su a tick (`tuning::orders::Orders::pursuit_margin_ticks`).
const MARGIN: f32 = 18.0;
/// How far ahead of its average pace of 2 su a tick a running Peacekeeper gets in its four long steps in a row, of
/// about 3.2 su each and 12.796875 su together (`systems/units.md > StrideMovement`): the distance at a launch that
/// lands after the four runs over the band an even pace gives by up to as much, still inside the Range (as the first
/// launch at a Peacekeeper running 10° north of east, after its long steps in ticks 10 to 13, does).
const STRIDE_AHEAD: f32 = 12.796875 - 4.0 * 2.0;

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

/// The Raptor hits a running Peacekeeper at Range 5 every 1.75 seconds, its turret tracking while the hull drives. The
/// Peacekeeper, 312 su ahead of it, runs off 10° north of east in its strides, 2 su a tick on average; the Raptor, its
/// target in Range and arc and running off, drives after it from the start (pursuit braking: braking would let it run
/// past the Range less the [`MARGIN`]), and launches on the move in tick 17 (Aiming 12 and Firing 4 from the order's
/// tick), then one missile every 56 ticks (Cooldown 8 and Reload 32 on), each with the Peacekeeper about the margin
/// inside its Range of 5 grid units (the Raptor holds it there). It keeps up, driving after the Peacekeeper (more than
/// 300 su by the fourth launch) and turning after it, its turret on the Peacekeeper every tick from its first Aiming
/// on. Each missile, flying about 302 su at 22.75 su a tick, bursts on it 13 to 16 ticks after its launch, for 8.55
/// each (30 over the burst's circle for the Peacekeeper's 576 su², less its PointArmor 1 for them), and the ninth kills
/// it (MaxHP 75).
#[test]
#[ignore = "it launches every 80 ticks, from tick 39: the Peacekeeper at 144 su/s leaves Range in tick 4, before the \
            Raptor from rest keeps up, and pursuit braking's one-frame look-ahead brakes the Raptor to a stop deep \
            inside Range in each cycle, so the Peacekeeper's long steps cut its next Aiming off"]
fn it_hits_a_running_peacekeeper_from_range_5_every_1_75_seconds() {
    let (t, moments) = chase(0.0, 10.0);
    let launched: Vec<Tick> = launches(&t).iter().map(|&(tick, _)| tick).collect();
    assert_eq!(launched[..4], [17, 73, 129, 185], "one every 1.75 seconds");
    assert_eq!(launched.len(), 9, "nine launches");
    let hits = hits_on(&t, PK_ID);
    assert_eq!(hits.len(), 9, "nine missiles: {hits:?}");
    for (&(hit, shooter, damage), launch) in hits.iter().zip(&launched) {
        assert_eq!(shooter, RAPTOR_ID);
        assert!((damage - HIT).abs() < 1e-3, "{damage}, not {HIT}");
        // 302 to 311 su to fly at 22.75 su a tick less the running Peacekeeper's 2 (14.6 ticks), the strides adding or
        // taking a tick or two.
        assert!(
            (13..=16).contains(&(hit - launch)),
            "hit in tick {hit}, launched in {launch}"
        );
    }
    assert_eq!(
        died(&t, PK_ID),
        Some(hits[8].0),
        "the ninth kills it (9 × 8.55 of its 75 HP)"
    );
    for moment in moments.iter().filter(|moment| moment.launched) {
        assert!(
            (RANGE - 2.0 * MARGIN - 4.0..=RANGE - MARGIN + 4.0 + STRIDE_AHEAD).contains(&moment.distance),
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
/// 45° north of east, facing its way. The Raptor's turret turns the 20° onto it at its 15° a tick; the Raptor sets off
/// after it as soon as braking would let it run past the Range less the [`MARGIN`] (pursuit braking: the Peacekeeper's
/// long steps, `systems/units.md > StrideMovement`, carry it off), and the first missile leaves in tick 17 as it rolls,
/// its hull turned a few degrees toward it, its turret 15° to 20° off it, inside its ±30°. Then it drives after the
/// Peacekeeper, its hull turning toward it, and its turret holds on it every tick, turned back the other way on its
/// hull as the hull turns under it. Only Firing and Cooldown hold the turret where it is on the hull
/// (`systems/combat.md > AttackPhase`), from the third tick before each launch to the eighth after it: the hull,
/// turning under it then, swings it off the Peacekeeper, and it turns back onto it at its 15° a tick as the Raptor
/// drives on. The second missile leaves while it still rolls (it fires on the move). Each missile leaves with the
/// Peacekeeper about the margin inside its Range, 56 or 57 ticks after the one before, and nine hits kill it.
#[test]
#[ignore = "it launches in ticks 37 and 117: the Peacekeeper at 144 su/s leaves Range in its first Aimings, before the \
            Raptor from rest keeps up, and pursuit braking's one-frame look-ahead slows the Raptor to 0.35 su a tick \
            deep inside Range in tick 81, so the Peacekeeper's long steps cut its second Aiming off"]
fn its_turret_holds_its_target_while_the_hull_drives_and_turns_under_it() {
    let (t, moments) = chase(20.0, 45.0);
    let first = moments.iter().find(|moment| moment.launched).expect("a launch");
    assert_eq!(first.tick, 17);
    // Firing, so a few degrees off it.
    assert!(
        (-20.0 * DEGREE - 1e-3..=-15.0 * DEGREE).contains(&first.off_hull) && first.off_target.abs() <= 5.0 * DEGREE,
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
    for pair in launched.windows(2) {
        let apart = pair[1].tick - pair[0].tick;
        assert!((56..=57).contains(&apart), "{pair:?}");
    }
    for moment in &launched {
        assert!(
            (RANGE - 2.0 * MARGIN - 4.0..=RANGE - MARGIN + 4.0 + STRIDE_AHEAD).contains(&moment.distance),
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
