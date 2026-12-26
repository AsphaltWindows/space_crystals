//! The tracked vehicles' own numbers in a game: each one's top speeds forward and backing up (its doc's
//! SpeedTurnRadiusMovement), the turning law's example, the Artillery Rig
//! (`systems/units.md > SpeedTurnRadiusMovement`), the Prospector's figures (`factions/gdo/units/prospector.md`), the
//! Demolisher's (`factions/colonists/units/demolisher.md`), and the Subterranean Transport's above ground and burrowed
//! (`factions/syndicate/units/subterranean_transport.md`).
//! The law's rates at half speed are `movement/tracked/tests.rs`.

use sc_sim::math::PI;
use sc_sim::units::per_sec;
use sc_sim::{MoveStatus, ObjectId, ObjectKind, OrderKind, SpawnAt, Vec2};

use super::{P1, about, centre, done, facing, flat, move_to, reverse_to, step, turns};

/// Every tracked vehicle, its MaxSpeed and its ReverseMaxSpeed, su a second (each one's doc).
const VEHICLES: [(ObjectKind, f32, f32); 8] = [
    (ObjectKind::ArtilleryRig, 160.0, 160.0),
    (ObjectKind::Prospector, 160.0, 160.0),
    (ObjectKind::Demolisher, 160.0, 160.0),
    (ObjectKind::ShieldBattery, 160.0, 160.0),
    (ObjectKind::Bastion, 160.0, 160.0),
    (ObjectKind::HandOfHeaven, 192.0, 192.0),
    (ObjectKind::LaserBattery, 160.0, 160.0),
    (ObjectKind::SubterraneanTransport, 192.0, 192.0),
];

/// Unit 1 of `kind`, facing east on (3, 3) of an open map 32 tiles long, sent `back` on a Reverse 10 tiles west, or
/// else 24 tiles east: each tick's move and turn until it arrives.
fn straight(kind: ObjectKind, back: bool) -> Vec<(Vec2, f32)> {
    let start = if back { centre(14, 3) } else { centre(3, 3) };
    let mut t = flat(32, 7).spawn(kind, Some(P1), SpawnAt::Point(start)).start();
    if back {
        reverse_to(&mut t, 1, &[1], centre(4, 3));
    } else {
        move_to(&mut t, 1, &[1], centre(27, 3));
    }
    let mut ticks = Vec::new();
    while !done(&t, 1) {
        ticks.push(step(&mut t, 1));
        assert!(t.sim().tick() < 1200, "{kind:?} gets there");
    }
    assert_eq!(t.status(1), MoveStatus::Arrived, "{kind:?}");
    ticks
}

/// The fastest of `ticks`' moves, su a tick.
fn fastest(ticks: &[(Vec2, f32)]) -> f32 {
    ticks.iter().map(|&(moved, _)| moved.length()).fold(0.0, f32::max)
}

/// `systems/units.md > Treaded vehicle relationships`: on a long straight each tracked vehicle tops out at its
/// MaxSpeed, 160 su a second, 192 for the Hand of Heaven and the Subterranean Transport above ground, and on a Reverse
/// at its ReverseMaxSpeed (MaxSpeed but where its doc gives a slower one), driving straight both ways.
#[test]
fn each_tracked_vehicle_tops_out_at_its_max_speed_and_backs_up_at_its_reverse_max_speed() {
    for (kind, forward, backward) in VEHICLES {
        let ahead = straight(kind, false);
        let back = straight(kind, true);
        let (top, reverse) = (fastest(&ahead), fastest(&back));
        println!("{kind:?}: {top} su a tick forward, {reverse} backing up");
        assert!(about(top, per_sec(forward)), "{kind:?}: {top} su a tick");
        assert!(
            about(reverse, per_sec(backward)),
            "{kind:?}: {reverse} su a tick backing up"
        );
        let straight = |ticks: &[(Vec2, f32)]| ticks.iter().all(|&(moved, turned)| turned == 0.0 && moved.y == 0.0);
        assert!(straight(&ahead) && straight(&back), "{kind:?} drives straight");
        assert!(back.iter().all(|&(moved, _)| moved.x <= 0.0), "{kind:?} backs up west");
    }
}

/// Unit 1 of `kind`, standing facing east, sent to a point due west: the ticks it spins in place until it faces west.
fn half_turn(kind: ObjectKind) -> u32 {
    let mut t = flat(16, 9).spawn(kind, Some(P1), SpawnAt::Point(centre(8, 4))).start();
    move_to(&mut t, 1, &[1], centre(2, 4));
    let mut spun = 0;
    while facing(&t, 1).abs() != PI {
        let (moved, turned) = step(&mut t, 1);
        assert_eq!(
            moved,
            Vec2::ZERO,
            "{kind:?}, tick {}: it spins in place",
            t.sim().tick()
        );
        spun += u32::from(turned != 0.0);
        assert!(t.sim().tick() < 100, "{kind:?} turns round");
    }
    spun
}

/// `systems/units.md > SpeedTurnRadiusMovement`: a stopped Artillery Rig turns a full circle in about 3.8 s. Its half
/// turn takes 61 ticks (60.5 at its SpinRate of about 95° a second), so twice that is 3.81 s.
#[test]
fn a_stopped_artillery_rig_turns_a_full_circle_in_about_3_8_s() {
    let spun = half_turn(ObjectKind::ArtilleryRig);
    let circle = 2.0 * spun as f32 / 32.0;
    println!("the Artillery Rig: a half turn in {spun} ticks, a circle in {circle} s");
    assert!((circle - 3.8).abs() < 0.05, "a full circle in {circle} s");
}

/// `factions/gdo/units/prospector.md`: a stopped Prospector turns 180° in place in about 1.3 s, 43 ticks (42.6 at its
/// SpinRate of about 135° a second).
#[test]
fn a_stopped_prospector_turns_round_in_about_1_3_s() {
    let spun = half_turn(ObjectKind::Prospector);
    let secs = spun as f32 / 32.0;
    println!("the Prospector: a half turn in {spun} ticks, {secs} s");
    assert!((secs - 1.3).abs() < 0.05, "180° in {secs} s");
}

/// `factions/colonists/units/demolisher.md > Placeholder stats`: a stopped Demolisher turns 180° in place in about
/// 1.1 s, 36 ticks at its SpinRate of about 160° a second.
#[test]
fn a_stopped_demolisher_turns_round_in_about_1_1_s() {
    let spun = half_turn(ObjectKind::Demolisher);
    let secs = spun as f32 / 32.0;
    println!("the Demolisher: a half turn in {spun} ticks, {secs} s");
    assert!((secs - 1.1).abs() < 0.05, "180° in {secs} s");
}

/// Unit 1 of `kind` driving east at its MaxSpeed on an open map, then sent to a point 640 su due south of where it is:
/// each tick's move and turn from then until it arrives.
fn sent_aside_at_full_speed(kind: ObjectKind) -> (f32, Vec<(Vec2, f32)>) {
    let mut t = flat(48, 24).spawn(kind, Some(P1), SpawnAt::Point(centre(2, 4))).start();
    move_to(&mut t, 1, &[1], centre(46, 4));
    let top = kind.def().unit.as_ref().expect("a unit").movement.max_speed();
    while t.mover(1).momentum.length() < top {
        t.step();
        assert!(t.sim().tick() < 100, "{kind:?} gets up to full speed");
    }
    t.run(4);
    let side = t.pos(1) + Vec2::new(0.0, 640.0);
    let tick = t.sim().tick() + 1;
    move_to(&mut t, tick, &[1], side);
    let mut ticks = Vec::new();
    while !done(&t, 1) {
        ticks.push(step(&mut t, 1));
        assert!(t.sim().tick() < 1200, "{kind:?} gets there");
    }
    assert_eq!((t.status(1), t.pos(1)), (MoveStatus::Arrived, side), "{kind:?}");
    (top, ticks)
}

/// `systems/units.md > SpeedTurnRadiusMovement`: at full speed it holds a straight line. The Artillery Rig and the
/// Prospector at MaxSpeed, sent to a point at their side, don't turn in a tick at that speed: they slow first, then
/// turn, and get there.
#[test]
fn at_full_speed_the_artillery_rig_and_the_prospector_hold_a_straight_line() {
    for kind in [ObjectKind::ArtilleryRig, ObjectKind::Prospector] {
        let (top, ticks) = sent_aside_at_full_speed(kind);
        let first_turn = ticks.iter().position(|&(_, turned)| turns(turned)).expect("it turned");
        assert!(
            ticks[first_turn].0.length() < top - 1e-3,
            "{kind:?} slowed before it turned: {ticks:?}"
        );
        for &(moved, turned) in &ticks {
            assert!(
                !about(moved.length(), top) || !turns(turned),
                "{kind:?} turned at MaxSpeed: {ticks:?}"
            );
        }
    }
}

/// From rest, a `kind` whose top speed both ways is `top` su a second, driving straight, `back` on a Reverse or else
/// forwards: the seconds it takes to reach `top`, having sped up by the same Acceleration each tick and never past it.
fn time_to_top_speed(kind: ObjectKind, top: f32, back: bool) -> f32 {
    let ticks = straight(kind, back);
    let speeds: Vec<f32> = ticks
        .iter()
        .map(|&(moved, _)| moved.length())
        .skip_while(|&v| v == 0.0)
        .collect();
    let reached = speeds
        .iter()
        .position(|&v| about(v, per_sec(top)))
        .expect("it reaches its top speed");
    let accel = speeds[0];
    assert!(
        speeds
            .windows(2)
            .take(reached - 1)
            .all(|pair| (pair[1] - pair[0] - accel).abs() < 1e-3),
        "{kind:?}, backing up {back}: up by {accel} a tick: {speeds:?}"
    );
    assert!(
        speeds[reached] - speeds[reached - 1] <= accel + 1e-3,
        "{kind:?}, backing up {back}: its last rise"
    );
    assert!(fastest(&ticks) < per_sec(top) + 1e-3, "{kind:?}, backing up {back}");
    (reached + 1) as f32 / 32.0
}

/// `factions/gdo/units/prospector.md`: from rest the Prospector reaches 160 su a second in about 1.5 s, by its
/// Acceleration each tick (48 ticks), and on a Reverse it backs up at up to 160 su a second, speeding up as it does
/// forwards.
#[test]
fn the_prospector_reaches_its_top_speed_in_about_1_5_s_both_ways() {
    for back in [false, true] {
        let secs = time_to_top_speed(ObjectKind::Prospector, 160.0, back);
        println!("the Prospector, backing up {back}: its top speed in {secs} s");
        assert!(
            (secs - 1.5).abs() < 0.05,
            "backing up {back}: its top speed in {secs} s"
        );
    }
}

/// `factions/colonists/units/demolisher.md > Placeholder stats`: from rest the Demolisher reaches 160 su a second in
/// about 1.0 s (32 ticks of its Acceleration), and on a Reverse it backs away at up to 160 su a second, speeding up as
/// it does forwards.
#[test]
fn the_demolisher_reaches_its_top_speed_in_about_1_s_both_ways() {
    for back in [false, true] {
        let secs = time_to_top_speed(ObjectKind::Demolisher, 160.0, back);
        println!("the Demolisher, backing up {back}: its top speed in {secs} s");
        assert!(
            (secs - 1.0).abs() < 0.05,
            "backing up {back}: its top speed in {secs} s"
        );
    }
}

/// A `kind` driving east at its top speed of 160 su a second on an open map, given Stop: the seconds and the su it
/// brakes over to rest.
fn stop_from_full_speed(kind: ObjectKind) -> (f32, f32) {
    let mut t = flat(48, 7).spawn(kind, Some(P1), SpawnAt::Point(centre(2, 3))).start();
    move_to(&mut t, 1, &[1], centre(46, 3));
    let top = per_sec(160.0);
    while t.mover(1).momentum.length() < top {
        t.step();
        assert!(t.sim().tick() < 100, "{kind:?} gets up to full speed");
    }
    t.run(4);
    let (from, stop) = (t.pos(1), t.sim().tick() + 1);
    t.order_at(stop, P1, &[ObjectId(1)], OrderKind::Stop, false);
    t.step();
    let mut braking = 0;
    while t.mover(1).momentum.length() > 0.0 {
        t.step();
        braking += 1;
        assert!(braking < 64, "{kind:?} comes to rest");
    }
    (braking as f32 / 32.0, t.pos(1).x - from.x)
}

/// `factions/gdo/units/prospector.md`: from full speed the Prospector stops in about 0.5 s and about 40 su. Driving
/// east at MaxSpeed, it is given Stop, and brakes by its Deceleration to rest: 16 ticks of braking.
#[test]
fn from_full_speed_the_prospector_stops_in_about_half_a_second_and_40_su() {
    let (secs, way) = stop_from_full_speed(ObjectKind::Prospector);
    println!("the Prospector stops from full speed in {secs} s and {way} su");
    assert!((secs - 0.5).abs() < 0.05, "it stops in {secs} s");
    assert!((way - 40.0).abs() < 4.0, "it stops in {way} su");
}

/// `factions/colonists/units/demolisher.md > Placeholder stats`: from full speed the Demolisher stops in about 0.5 s
/// and about 40 su, braking by its Deceleration for 16 ticks.
#[test]
fn from_full_speed_the_demolisher_stops_in_about_half_a_second_and_40_su() {
    let (secs, way) = stop_from_full_speed(ObjectKind::Demolisher);
    println!("the Demolisher stops from full speed in {secs} s and {way} su");
    assert!((secs - 0.5).abs() < 0.05, "it stops in {secs} s");
    assert!((way - 40.0).abs() < 4.0, "it stops in {way} su");
}

/// The Subterranean Transport above ground and burrowed (`factions/syndicate/units/subterranean_transport.md >
/// Placeholder stats`): the same treads, so its turning law at its own top speed in each mode.
const TRANSPORTS: [(ObjectKind, f32); 2] = [
    (ObjectKind::SubterraneanTransport, 192.0),
    (ObjectKind::SubterraneanTransportBurrowed, 160.0),
];

/// `factions/syndicate/units/subterranean_transport.md > Placeholder stats`: stopped, the Transport turns 180° in place
/// in about 1.5 s above ground (47 ticks at about 123° a second) and 1.8 s burrowed (57 at about 102°).
#[test]
fn a_stopped_subterranean_transport_turns_round_in_about_1_5_s_and_burrowed_1_8_s() {
    for ((kind, _), expected) in TRANSPORTS.into_iter().zip([1.5, 1.8]) {
        let spun = half_turn(kind);
        let secs = spun as f32 / 32.0;
        println!("{kind:?}: a half turn in {spun} ticks, {secs} s");
        assert!((secs - expected).abs() < 0.05, "{kind:?}: 180° in {secs} s");
    }
}

/// `factions/syndicate/units/subterranean_transport.md > Placeholder stats`: from rest the Transport reaches its top
/// speed by its Acceleration of 128 su a second², 192 su a second in about 1.5 s above ground and 160 in about 1.25 s
/// burrowed, and never passes it.
#[test]
fn the_subterranean_transport_reaches_its_top_speed_in_1_5_s_and_burrowed_1_25_s() {
    for ((kind, top), expected) in TRANSPORTS.into_iter().zip([1.5, 1.25]) {
        let ticks = straight(kind, false);
        let speeds: Vec<f32> = ticks
            .iter()
            .map(|&(moved, _)| moved.length())
            .skip_while(|&v| v == 0.0)
            .collect();
        let reached = (speeds.iter())
            .position(|&v| about(v, per_sec(top)))
            .expect("it reaches its top speed");
        let secs = (reached + 1) as f32 / 32.0;
        println!("{kind:?}: {top} su a second in {secs} s");
        assert!((secs - expected).abs() < 0.05, "{kind:?}: its top speed in {secs} s");
        assert!(fastest(&ticks) < per_sec(top) + 1e-3, "{kind:?}");
    }
}

/// `factions/syndicate/units/subterranean_transport.md > Placeholder stats`: from its top speed the Transport stops by
/// its Deceleration of 384 su a second², in about 0.5 s and 48 su above ground and about 0.42 s and 33 su burrowed.
/// Driving east at its top speed, it is given Stop.
#[test]
fn from_full_speed_the_subterranean_transport_stops_in_half_a_second_and_burrowed_0_42_s() {
    for ((kind, top), (expected, way)) in TRANSPORTS.into_iter().zip([(0.5, 48.0), (0.42, 33.0)]) {
        let mut t = flat(48, 7).spawn(kind, Some(P1), SpawnAt::Point(centre(2, 3))).start();
        move_to(&mut t, 1, &[1], centre(46, 3));
        while t.mover(1).momentum.length() < per_sec(top) {
            t.step();
            assert!(t.sim().tick() < 100, "{kind:?} gets up to full speed");
        }
        t.run(4);
        let (from, stop) = (t.pos(1), t.sim().tick() + 1);
        t.order_at(stop, P1, &[ObjectId(1)], OrderKind::Stop, false);
        t.step();
        let mut braking = 0;
        while t.mover(1).momentum.length() > 0.0 {
            t.step();
            braking += 1;
            assert!(braking < 64, "{kind:?} comes to rest");
        }
        let (secs, gone) = (braking as f32 / 32.0, t.pos(1).x - from.x);
        println!("{kind:?} stops from full speed in {secs} s and {gone} su");
        assert!((secs - expected).abs() < 0.05, "{kind:?} stops in {secs} s");
        assert!((gone - way).abs() < 5.0, "{kind:?} stops in {gone} su");
    }
}
