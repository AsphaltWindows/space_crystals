//! The light vehicles' numbers in play (`systems/units.md > Light vehicle relationships`): the Seeker's bullets and
//! their rate, the Raptor's burst and its rate, the Assault Bike's shell, the vehicles' speeds from a standstill and
//! their turns, and the gaps a Bike's Silhouette fits through. Open ground, auto-targeting off, one fight or one drive
//! a test.

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{Faction, ObjectId, ObjectKind, OrderKind, PlayerId, Shape, SimEvent, Target, Tick, Vec2};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
/// A light infantry unit's area as a share of a circle of AoERadius 24 su (the Raptor's burst), and of one of 48 su
/// (the Bike's blast): `systems/combat.md > AoEDamage`.
const RAPTOR_SHARE: f32 = sc_sim::combat::LIGHT_INFANTRY_AREA / (std::f32::consts::PI * 24.0 * 24.0);
const BIKE_SHARE: f32 = sc_sim::combat::LIGHT_INFANTRY_AREA / (std::f32::consts::PI * 48.0 * 48.0);
/// A Guard's radius: its Silhouette is round (`systems/units.md > Unit > Silhouette`).
const GUARD_RADIUS: f32 = sc_sim::defs::HEAVY_INFANTRY_DIAMETER / 2.0;

fn flat(w: usize, h: usize) -> String {
    vec![".".repeat(w); h].join("\n")
}

/// An open 40 × 30 field, player 1 of `p1`, player 2 of `p2`, auto-targeting off.
fn field(p1: Faction, p2: Faction) -> TestSim {
    let mut t = ScenarioBuilder::new(&flat(40, 30))
        .faction(P1, p1)
        .faction(P2, p2)
        .start();
    t.without_auto_targeting();
    t
}

fn id(n: u32) -> ObjectId {
    ObjectId(n)
}

fn hits_on(t: &TestSim, target: u32) -> Vec<(Tick, f32)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::Hit {
                target: hit, damage, ..
            } if hit == id(target) => Some((*tick, damage)),
            _ => None,
        })
        .collect()
}

/// The launches so far: (tick, shooter, from, to, lands_at).
fn launches(t: &TestSim) -> Vec<(Tick, ObjectId, Vec2, Vec2, Tick)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::ProjectileLaunched {
                shooter,
                from,
                to,
                lands_at,
                ..
            } => Some((*tick, shooter, from, to, lands_at)),
            _ => None,
        })
        .collect()
}

fn attack(t: &mut TestSim, player: PlayerId, unit: u32, target: u32) {
    t.order_at(2, player, &[id(unit)], OrderKind::Attack(id(target)), false);
}

/// A Seeker's bullet does 5 (`factions/cults/units/seeker.md`): 4 to a target of PointArmor 1, the full 5 to an Assault
/// Bike (PointArmor 0), which it hits from the side (the multiplier of a vehicle's front is 0.75, of its side 1).
#[test]
fn a_seeker_s_bullet_does_5_less_the_armour_it_meets() {
    // The Peacekeeper (PointArmor 1) holds, 200 su east of the Seeker.
    let mut t = field(Faction::Cults, Faction::Gdo);
    t.spawn_unit_at(1, ObjectKind::Seeker, P1, Vec2::new(400.0, 640.0))
        .spawn_unit_at(1, ObjectKind::Peacekeeper, P2, Vec2::new(600.0, 640.0));
    attack(&mut t, P1, 1, 2);
    t.run_until(60);
    let hits = hits_on(&t, 2);
    assert!(hits.len() >= 3, "{hits:?}");
    assert!(
        hits.iter().all(|&(_, damage)| damage == 4.0),
        "5 less PointArmor 1: {hits:?}"
    );
    // The Bike faces east; the Seeker stands to its north, so the bullet meets its side.
    let mut t = field(Faction::Cults, Faction::Syndicate);
    t.spawn_unit_at(1, ObjectKind::Seeker, P1, Vec2::new(600.0, 440.0))
        .spawn_unit_at(1, ObjectKind::AssaultBike, P2, Vec2::new(600.0, 640.0));
    attack(&mut t, P1, 1, 2);
    t.run_until(60);
    let hits = hits_on(&t, 2);
    assert!(hits.len() >= 3, "{hits:?}");
    assert!(hits.iter().all(|&(_, damage)| damage == 5.0), "the full 5: {hits:?}");
}

/// A Seeker fires exactly 2 shots a second: its cycle is Aim 4, Firing 2, Cooldown 4 and Reload 6 ticks, 16 in all
/// (half a second at 32 ticks a second), so a run of 10 cycles, 160 ticks, holds 10 shots, each 16 ticks after the one
/// before.
#[test]
fn a_seeker_fires_2_shots_a_second() {
    let mut t = field(Faction::Cults, Faction::Gdo);
    t.spawn_unit_at(1, ObjectKind::Seeker, P1, Vec2::new(400.0, 640.0))
        .spawn_unit_at(1, ObjectKind::Peacekeeper, P2, Vec2::new(600.0, 640.0));
    attack(&mut t, P1, 1, 2);
    t.run_until(2 + 16 * 10 + 8);
    let ticks: Vec<Tick> = hits_on(&t, 2).iter().map(|&(tick, _)| tick).collect();
    assert!(ticks.len() >= 11, "{ticks:?}");
    assert!(ticks.windows(2).all(|pair| pair[1] - pair[0] == 16), "{ticks:?}");
    assert_eq!(ticks[10] - ticks[0], 160, "10 cycles hold 10 shots, 2 a second");
}

/// A Raptor's missile bursts on its target for Damage 30 over a circle of 24 su (`factions/gdo/units/raptor.md`): a
/// lone light infantry unit hit squarely takes 30 × its area ÷ (π × 24²), about 9.5; its neighbours within 24 su of the
/// burst take their share too, a unit farther off nothing.
#[test]
fn a_raptor_s_burst_hits_the_neighbours_within_24_su_and_a_lone_target_takes_about_9_5() {
    let target = Vec2::new(700.0, 640.0);
    // Alone.
    let mut t = field(Faction::Gdo, Faction::Cults);
    t.spawn_unit_at(1, ObjectKind::Raptor, P1, Vec2::new(420.0, 640.0))
        .spawn_unit_at(1, ObjectKind::Recruit, P2, target);
    attack(&mut t, P1, 1, 2);
    t.run_until(100);
    let first = hits_on(&t, 2)[0].1;
    assert!((first - 30.0 * RAPTOR_SHARE).abs() < 1e-3, "{first}");
    assert!((first - 9.5).abs() < 0.1, "about 9.5: {first}");
    // In a tight clump: a Recruit 29 su east of the target and one 29 su south, their near edges 15.5 su from the
    // burst's centre; another 200 su off.
    let mut t = field(Faction::Gdo, Faction::Cults);
    t.spawn_unit_at(1, ObjectKind::Raptor, P1, Vec2::new(420.0, 640.0))
        .spawn_unit_at(1, ObjectKind::Recruit, P2, target)
        .spawn_unit_at(1, ObjectKind::Recruit, P2, target + Vec2::new(29.0, 0.0))
        .spawn_unit_at(1, ObjectKind::Recruit, P2, target + Vec2::new(0.0, 29.0))
        .spawn_unit_at(1, ObjectKind::Recruit, P2, target + Vec2::new(0.0, -200.0));
    attack(&mut t, P1, 1, 2);
    t.run_until(100);
    for neighbour in [3, 4] {
        let hit = hits_on(&t, neighbour);
        assert!(
            !hit.is_empty() && hit[0].1 > 0.0 && hit[0].1 < first,
            "{neighbour}: {hit:?}"
        );
    }
    assert_eq!(hits_on(&t, 5), [], "the one 200 su off is untouched");
}

/// A Raptor attacking on fires one missile every 1.75 s: Aim 12, Firing 4, Cooldown 8 and Reload 32 ticks, 56 in all.
#[test]
fn a_raptor_fires_one_missile_every_1_75_seconds() {
    let mut t = field(Faction::Gdo, Faction::Cults);
    t.spawn_unit_at(1, ObjectKind::Raptor, P1, Vec2::new(420.0, 640.0))
        .spawn_unit_at(1, ObjectKind::Peacekeeper, P2, Vec2::new(700.0, 640.0));
    attack(&mut t, P1, 1, 2);
    t.run_until(2 + 56 * 4);
    let ticks: Vec<Tick> = launches(&t).iter().map(|launch| launch.0).collect();
    assert!(ticks.len() >= 4, "{ticks:?}");
    assert!(ticks.windows(2).all(|pair| pair[1] - pair[0] == 56), "{ticks:?}");
}

/// A Raptor's missile at an aircraft bursts in the aircraft's domain: the ground units under the burst are spared.
#[test]
fn a_raptor_s_missile_at_an_aircraft_spares_the_ground_units_under_its_burst() {
    let mut t = field(Faction::Gdo, Faction::Cults);
    let spot = Vec2::new(700.0, 640.0);
    t.spawn_unit_at(1, ObjectKind::Raptor, P1, Vec2::new(420.0, 640.0))
        .spawn_unit_at(1, ObjectKind::Sparrow, P2, spot)
        .spawn_unit_at(1, ObjectKind::Recruit, P2, spot + Vec2::new(0.0, 30.0));
    attack(&mut t, P1, 1, 2);
    t.run_until(120);
    assert!(!hits_on(&t, 2).is_empty(), "the aircraft is hit");
    assert_eq!(hits_on(&t, 3), [], "the Recruit under it is not");
}

/// A Raptor's missile, homing at 22.75 su a tick, catches an Assault Bike driving off at its top speed of 12.
#[test]
fn a_raptor_s_missile_fired_at_a_fleeing_assault_bike_catches_it() {
    let mut t = field(Faction::Gdo, Faction::Syndicate);
    t.spawn_unit_at(1, ObjectKind::Raptor, P1, Vec2::new(420.0, 640.0))
        .spawn_unit_at(1, ObjectKind::AssaultBike, P2, Vec2::new(600.0, 640.0));
    attack(&mut t, P1, 1, 2);
    t.order_at(
        2,
        P2,
        &[id(2)],
        OrderKind::Move(Target::Point(Vec2::new(2400.0, 640.0))),
        false,
    );
    t.run_until(160);
    assert!(!launches(&t).is_empty(), "it fired");
    let hits = hits_on(&t, 2);
    assert!(!hits.is_empty(), "the missile caught it: {hits:?}");
}

/// An Assault Bike fires one shell every 2 s (Aim 4, Firing 4, Cooldown 8 and Reload 48 ticks: 64), its Aim lasting
/// 0.125 s (4 ticks), and its shell leaving in the last tick of the Firing after it, 7 ticks after it starts aiming at
/// a fresh target; at 6 grid units the shell lands 20 ticks (0.625 s) after it
/// leaves, its 384 su at 20 su a tick; a light infantry unit wholly inside the blast takes 80 × 576 ÷ (π × 48²), about
/// 6.4.
#[test]
fn an_assault_bike_fires_one_shell_every_2_seconds_and_a_light_unit_in_the_blast_takes_about_6_4() {
    let mut t = field(Faction::Syndicate, Faction::Cults);
    let from = Vec2::new(200.0, 640.0);
    t.spawn_unit_at(1, ObjectKind::AssaultBike, P1, from).spawn_unit_at(
        1,
        ObjectKind::Recruit,
        P2,
        from + Vec2::new(384.0, 0.0),
    );
    attack(&mut t, P1, 1, 2);
    let mut aiming = None;
    for tick in 2..2 + 64 * 3 {
        t.run_until(tick);
        let phase = t
            .sim()
            .object(id(1))
            .and_then(|o| o.attack.as_ref().and_then(|a| a.phase));
        if aiming.is_none() && matches!(phase, Some(sc_sim::combat::AttackPhase::Aiming { .. })) {
            aiming = Some(tick);
        }
    }
    let shells = launches(&t);
    assert!(shells.len() >= 3, "{shells:?}");
    assert!(shells.windows(2).all(|pair| pair[1].0 - pair[0].0 == 64), "{shells:?}");
    let (tick, _, _, to, lands_at) = shells[0];
    assert_eq!(to.x - from.x, 384.0, "6 grid units");
    assert_eq!(lands_at - tick, 20, "384 su at 20 su a tick");
    // Its Aim lasts 4 ticks and a projectile spawns at the end of its Firing, 4 more
    // (`systems/mechanics/multi_hit_attacks.md`).
    assert_eq!(tick - aiming.expect("it aimed"), 7, "{aiming:?}, {tick}");
    let hit = hits_on(&t, 2)[0].1;
    assert!((hit - 80.0 * BIKE_SHARE).abs() < 1e-3, "{hit}");
    assert!((hit - 6.4).abs() < 0.1, "about 6.4: {hit}");
}

/// The ticks from its order until `id`'s speed first reaches `at` su a tick, on open ground.
fn ticks_to_speed(t: &mut TestSim, id: u32, from: Tick, at: f32) -> Tick {
    for tick in from..from + 200 {
        t.run_until(tick);
        if t.mover(id).momentum.length() >= at - 1e-3 {
            return tick - from + 1;
        }
    }
    panic!("never at {at} su a tick");
}

/// From a standstill on open ground, in ticks from the speed over the acceleration: a Bike reaches 384 su/s (12 su a
/// tick, at 0.9375 su a tick² of 960 su/s²: 12.8, so 13 ticks, 0.4 s) and stops from it in 0.2 s (at 1.875: 6.4, so 7
/// ticks); a Raptor reaches 288 su/s at 0.3515625 (25.6, so 26 ticks, 0.8 s); a Seeker reaches 288 su/s at 0.28125 (32
/// ticks, 1.0 s) and reverses at 256 su/s (8 su a tick at 0.375: 21.3, so 22 ticks).
#[test]
fn the_wheeled_vehicles_reach_their_speeds_from_a_standstill_in_the_ticks_their_acceleration_gives() {
    let east = OrderKind::Move(Target::Point(Vec2::new(2400.0, 640.0)));
    for (kind, faction, speed, ticks) in [
        (ObjectKind::AssaultBike, Faction::Syndicate, 12.0, 13),
        (ObjectKind::Raptor, Faction::Gdo, 9.0, 26),
        (ObjectKind::Seeker, Faction::Cults, 9.0, 32),
    ] {
        let mut t = field(faction, Faction::Gdo);
        t.spawn_unit_at(1, kind, P1, Vec2::new(200.0, 640.0));
        t.order_at(2, P1, &[id(1)], east, false);
        assert_eq!(ticks_to_speed(&mut t, 1, 2, speed), ticks, "{kind:?}");
        if kind == ObjectKind::AssaultBike {
            let stop = t.sim().tick() + 1;
            t.order_at(stop, P1, &[id(1)], OrderKind::Stop, false);
            let mut stopped = 0;
            for tick in stop..stop + 20 {
                t.run_until(tick);
                if t.mover(1).momentum.length() == 0.0 {
                    stopped = tick - stop + 1;
                    break;
                }
            }
            assert_eq!(stopped, 7, "it stops from 12 su a tick at 1.875: 6.4 ticks");
        }
    }
    let mut t = field(Faction::Cults, Faction::Gdo);
    t.spawn_unit_at(1, ObjectKind::Seeker, P1, Vec2::new(1800.0, 640.0));
    t.order_at(2, P1, &[id(1)], OrderKind::Reverse(Vec2::new(200.0, 640.0)), false);
    assert_eq!(ticks_to_speed(&mut t, 1, 2, 8.0), 22, "reversing at 256 su/s");
}

/// At its top speed, a vehicle turning follows a circle of its minimum turn radius, so a full circle is as wide as
/// twice that: a Bike's 160 su, 5 grid units across, a Raptor's 112 su, 3.5, a Seeker's 72 su, 2.25. Driving east, it
/// is sent to a point 1200 su north of it and a radius east, on the map: on the line north from where a quarter turn
/// on that circle ends, so that it turns at full lock for the quarter.
#[test]
fn at_top_speed_a_bike_a_raptor_and_a_seeker_turn_on_circles_5_3_5_and_2_25_grid_units_across() {
    for (kind, faction, radius, across) in [
        (ObjectKind::AssaultBike, Faction::Syndicate, 160.0_f32, 5.0_f32),
        (ObjectKind::Raptor, Faction::Gdo, 112.0, 3.5),
        (ObjectKind::Seeker, Faction::Cults, 72.0, 2.25),
    ] {
        assert_eq!(2.0 * radius / 64.0, across, "{kind:?}");
        let mut t = field(faction, Faction::Gdo);
        t.spawn_unit_at(1, kind, P1, Vec2::new(200.0, 1400.0));
        t.order_at(
            2,
            P1,
            &[id(1)],
            OrderKind::Move(Target::Point(Vec2::new(2400.0, 1400.0))),
            false,
        );
        t.run_until(60);
        let top = t.mover(1).momentum.length();
        let at = t.pos(1);
        let centre = at + Vec2::new(0.0, -radius);
        t.order_at(
            61,
            P1,
            &[id(1)],
            OrderKind::Move(Target::Point(at + Vec2::new(radius, -1200.0))),
            false,
        );
        let mut turned = 0.0_f32;
        for tick in 62..120 {
            let was = t.sim().object(id(1)).unwrap().facing;
            t.run_until(tick);
            turned += sc_sim::math::wrap_angle(t.sim().object(id(1)).unwrap().facing - was);
            let off = (t.pos(1).distance(centre) - radius).abs();
            assert!(off <= 2.5, "{kind:?}, tick {tick}: {off} su off its circle");
            if turned < -core::f32::consts::FRAC_PI_2 + 1e-3 {
                break;
            }
        }
        assert!(top > 8.0, "{kind:?} at top speed: {top}");
        assert!(turned < -1.5, "{kind:?} turned a quarter: {turned}");
    }
}

/// A Lancer driving forward from a standstill reaches about 305 su/s after 2 s: with thrust 448 + 32 su/s² a tick-share
/// (480 ÷ 1024) and a drag of 1.5 a second (a share of 0.046875 a tick, `movement::drag::Drag::of`), its speed after n
/// ticks is 10 × (1 − 0.953125ⁿ) su a tick: 9.53 after 64 (305 su/s).
#[test]
fn a_lancer_driving_forward_reaches_about_305_su_a_second_after_2_seconds() {
    let mut t = field(Faction::Colonists, Faction::Gdo);
    t.spawn_unit_at(1, ObjectKind::Lancer, P1, Vec2::new(200.0, 640.0));
    t.order_at(
        2,
        P1,
        &[id(1)],
        OrderKind::Move(Target::Point(Vec2::new(2400.0, 640.0))),
        false,
    );
    t.run_until(2 + 64);
    let want = 10.0 * (1.0 - (0..64).fold(1.0_f32, |keep, _| keep * 0.953125));
    let speed = t.mover(1).momentum.length();
    assert!((speed - want).abs() < 0.06, "{speed} su a tick, {want} by the law");
    assert!((speed * 32.0 - 305.0).abs() < 3.0, "about 305 su/s: {}", speed * 32.0);
}

/// A Bike told to drive east through the gap, `gap` su wide, between two of its owner's Guards (round) on Hold
/// Position 400 su ahead, one either side of its way (`systems/controls/command_behaviors.md > HoldingPosition`:
/// neither steps aside): the least gap between its Silhouette and either Guard's (`Shape::gap`) until its rear has
/// cleared them, and whether it cleared them between them, within 10 s.
fn through_gap(gap: f32) -> (f32, bool) {
    let mut t = field(Faction::Syndicate, Faction::Gdo);
    let (x, y) = (800.0, 640.0);
    t.spawn_unit_at(1, ObjectKind::AssaultBike, P1, Vec2::new(400.0, y))
        .spawn_unit_at(1, ObjectKind::Guard, P1, Vec2::new(x, y - gap / 2.0 - GUARD_RADIUS))
        .spawn_unit_at(1, ObjectKind::Guard, P1, Vec2::new(x, y + gap / 2.0 + GUARD_RADIUS));
    t.order_at(2, P1, &[id(2), id(3)], OrderKind::Hold, false);
    let east = OrderKind::Move(Target::Point(Vec2::new(1400.0, y)));
    t.order_at(2, P1, &[id(1)], east, false);
    let shape = |t: &TestSim, n: u32| Shape::of(t.sim().object(id(n)).expect("on the field"));
    let mut least = f32::INFINITY;
    for tick in 2..2 + 10 * 32 {
        t.run_until(tick);
        let bike = t.sim().object(id(1)).expect("the Bike").pos;
        if bike.x - 36.0 >= x + GUARD_RADIUS {
            return (least, (bike.y - y).abs() < gap / 2.0);
        }
        least = least.min(shape(&t, 1).gap(&shape(&t, 2)).min(shape(&t, 1).gap(&shape(&t, 3))));
    }
    (least, false)
}

/// `factions/syndicate/units/assault_bike.md > Placeholder stats`: the Bike's trapezoid, 36 su wide at its rear, fits
/// through gaps wider than that. Through 40 su between two units on Hold Position it drives on untouched, 2 su clear of
/// either; into 34 it touches one, and doesn't get through.
#[test]
fn a_bike_drives_through_a_40_su_gap_untouched_and_not_through_a_34_su_one() {
    let (least, through) = through_gap(40.0);
    assert!(
        through && least > 0.0,
        "40 su: {least} su from a Guard at the least, through: {through}"
    );
    let (least, through) = through_gap(34.0);
    assert!(
        least < 0.5 && !through,
        "34 su: {least} su from a Guard at the least, through: {through}"
    );
}
