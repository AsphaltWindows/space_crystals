//! Speed: from a standstill, full speed after 16 frames; a stop takes 16 frames and about 30–36 su. The speed comes
//! before the move by it (`systems/units.md > UnitCollision > Collision Response`: velocity first, then displacement),
//! so the moves are 0.25, 0.5 … 4 su; a Stop's braking moves 3.75, 3.5 … 0.25 su, 30 su in all, at rest in its 16th tick
//! (`movement/wheeled.rs`). On its way to a goal it brakes where its braking distance is the path that is left, and
//! lands on the goal.

use super::*;

/// From rest, facing its way, the Seeker is at full speed in its 16th tick, holds it, brakes once at the end, by
/// Deceleration a tick, and lands exactly on its goal, at rest, never past it.
#[test]
fn from_rest_a_seeker_is_at_full_speed_in_its_sixteenth_tick_and_brakes_onto_its_goal() {
    let mut t = flat(24, 5)
        .spawn(SEEKER, Some(P1), SpawnAt::Point(centre(1, 2)))
        .start();
    let goal = centre(20, 2); // 1216 su east, the way it faces
    move_to(&mut t, 1, &[1], goal);
    let mut speeds = Vec::new();
    while t.status(1) != MoveStatus::Arrived {
        let (d, turn) = step(&mut t, 1);
        assert!(
            d.y == 0.0 && d.x >= 0.0 && turn == 0.0,
            "tick {}: {d} {turn}",
            t.sim().tick()
        );
        assert!(t.pos(1).x <= goal.x, "tick {}: past its goal", t.sim().tick());
        if d.x > 0.0 || !speeds.is_empty() {
            speeds.push(d.x);
        }
        assert!(speeds.len() < 600, "{}", t.ascii(None));
    }
    assert_eq!(t.pos(1), goal, "exactly on it");
    assert_eq!(t.mover(1).momentum, Vec2::ZERO, "at rest");
    let ramp: Vec<f32> = (1..=RAMP).map(|k| k as f32 * ACCEL).chain([TOP]).collect();
    assert_eq!(&speeds[..=RAMP], ramp);
    let braking = &speeds[speeds.iter().rposition(|&s| s == TOP).expect("it cruised") + 1..];
    assert!(
        braking.windows(2).all(|pair| pair[0] - pair[1] <= ACCEL + 1e-4),
        "{braking:?}"
    );
    assert!(
        braking.len() <= RAMP && braking.iter().sum::<f32>() <= 36.0,
        "{braking:?}"
    );
    for _ in 0..20 {
        assert_eq!(step(&mut t, 1).0, Vec2::ZERO, "it stays there");
    }
}

/// A Stop at full speed: it brakes by Deceleration, 3.75, 3.5 … 0.25 su, 30 su in all, and is at rest in the 16th tick, still
/// facing its way: a vehicle doesn't turn while it stops (`systems/combat.md > LocomotionOrientationConstraints`:
/// Stopping + Turning is invalid).
#[test]
fn a_stop_at_full_speed_takes_sixteen_ticks_and_30_su() {
    let mut t = flat(40, 5)
        .spawn(SEEKER, Some(P1), SpawnAt::Point(centre(1, 2)))
        .start();
    move_to(&mut t, 1, &[1], centre(38, 2));
    t.run_until(40);
    let (d, _) = step(&mut t, 1);
    assert_eq!(d, Vec2::new(TOP, 0.0), "at full speed");
    let tick = t.sim().tick() + 1;
    t.order_at(tick, P1, &[ObjectId(1)], OrderKind::Stop, false);
    let mut moves = Vec::new();
    for _ in 0..20 {
        let (d, turn) = step(&mut t, 1);
        assert!(d.y == 0.0 && turn == 0.0, "{d} {turn}");
        moves.push(d.x);
    }
    let braking: Vec<f32> = (0..RAMP).rev().map(|k| k as f32 * ACCEL).collect();
    assert_eq!(moves[..RAMP], braking);
    assert!(moves[RAMP..].iter().all(|&m| m == 0.0), "{moves:?}");
    assert_eq!(moves.iter().sum::<f32>(), 30.0);
    assert_eq!(t.mover(1).momentum, Vec2::ZERO);
}

/// The Prayer-mobile drives as the Seeker, at ForwardMaxSpeed 3 su a tick (6 at 16 ticks a second) (`factions/cults/units/prayer_mobile.md`).
#[test]
fn a_prayer_mobile_tops_at_three() {
    let mut t = flat(40, 5)
        .spawn(ObjectKind::PrayerMobile, Some(P1), SpawnAt::Point(centre(1, 2)))
        .start();
    move_to(&mut t, 1, &[1], centre(38, 2));
    let moves: Vec<f32> = (0..24).map(|_| step(&mut t, 1).0.x).filter(|&x| x > 0.0).collect();
    let ramp: Vec<f32> = (1..=12).map(|k| k as f32 * ACCEL).chain([per_sec(96.0)]).collect();
    assert_eq!(&moves[..13], ramp);
}
