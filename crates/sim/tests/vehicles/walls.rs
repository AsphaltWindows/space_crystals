//! Walls and Terrain: pressed against a wall at an angle, it creeps along and scrapes free; nose-flat against a wall,
//! its blocked turn pushes it back off the wall, and it turns away along it by itself; reversed tail-first against a
//! wall, the push may take it slightly forwards; Rugged tiles are impassable (`NavClass::Ground`). The rule is
//! `systems/units.md > UnitCollision > Collision Response (Un-sticking)`. The invariants (I2: never into a wall) hold
//! every tick.

use sc_sim::DebugCommand;

use super::scrape::face;
use super::*;

/// The fastest a unit pressed against a wall moves in a tick: from rest, one tick's acceleration, and what it is pushed
/// clear by as it turns, its corners' sweep (`movement/collide/turn.rs`, `World::push_clear`), the Seeker's half
/// diagonal (53.3 su) rounded up.
const CREEP: f32 = CREEP_STEP + CREEP_STEP / RADIUS * 54.0;
/// The un-sticking creep's step (`systems/units.md > UnitCollision > Collision Response (Un-sticking)`): a frame's
/// acceleration at the design's 16 frames a second, so as fast a second at any rate (as `movement_drag/terrain.rs`).
const CREEP_STEP: f32 = ACCEL * sc_sim::units::TICKS_PER_SECOND as f32 / 16.0;
/// How far a heading aimed from a position at a point `d` su away is off by rounding, times `d`: the spacing of f32
/// positions under 1024 su, 2^-14 su. Its last step onto its goal is short, and turns it by up to this over the step.
const AIM_ROUNDING: f32 = 1.0 / 16384.0;

/// Drive a Seeker nose-first into a wall, then order it to a point behind it to the right: it creeps, turns while
/// scraping along the wall, then drives off at normal acceleration. The Seeker stands with its nose on a wall to its
/// east (any turn about its centre would sweep a front corner into it), and is sent to a point behind it to its right:
/// it creeps and turns right, its corner on the wall, its blocked turn pushing it back off the wall
/// (`World::push_clear`), then drives off at full speed and arrives. No tick's move is more than the cap, a creep and
/// its corners' sweep ([`CREEP`]).
#[test]
fn nose_first_against_a_wall_a_seeker_scrapes_round_and_drives_off() {
    // A wall of Mountain at column 8: x from 512 su.
    let row = format!("{}M{}", ".".repeat(8), ".".repeat(3));
    let map = vec![row; 12].join("\n");
    let nose_on_wall = Vec2::new(512.0 - SEEKER_HALF.x, centre(0, 4).y);
    let mut t = ScenarioBuilder::new(&map)
        .spawn(SEEKER, Some(P1), SpawnAt::Point(nose_on_wall))
        .start();
    let goal = nose_on_wall + Vec2::new(-150.0, 300.0);
    move_to(&mut t, 1, &[1], goal);
    let mut moves = Vec::new();
    let mut turned = 0.0;
    while !done(&t, 1) {
        let (d, turn) = step(&mut t, 1);
        let rounding = 1e-4 + AIM_ROUNDING / d.length();
        assert!(turn >= -rounding, "tick {}: it turns right, {turn}", t.sim().tick());
        turned += turn;
        moves.push((d.length(), turned));
        assert!(moves.len() < 800, "{:?}\n{}", t.mover(1), t.ascii(None));
    }
    assert_eq!(t.status(1), MoveStatus::Arrived, "{}", t.ascii(None));
    // It creeps as it scrapes: until it has turned away from the wall, no tick's move is more than a creep.
    let free_from = moves.iter().position(|&(_, turned)| turned > 0.7).expect("it turned");
    assert!(free_from > 20, "it scraped for {free_from} ticks");
    assert!(moves[..free_from].iter().all(|&(d, _)| d <= CREEP), "{moves:?}");
    // Then it drives off at normal acceleration.
    let fastest = moves.iter().map(|&(d, _)| d).fold(0.0, f32::max);
    assert!(fastest >= 3.0, "{moves:?}");
}

/// A Laser Battery (128 × 80 su, SpeedTurnRadiusMovement) parked nose-flat against a wall to its east and ordered
/// along it, to a point 416 su south and its half-length off the wall: no turn about its centre is free, a front
/// corner sweeping into the wall, and its blocked spin pushes it back off the wall as it turns (`systems/units.md >
/// UnitCollision > Collision Response (Un-sticking)`): by
/// at most about 11.5 su, the most its corners stand out, at some 32° of turn. Its spin is free from there, and no
/// push brings it back: parallel to the wall, it stands the 11.5 su farther off it, and drives off along it to its
/// goal. Every pushed tick leaves it at rest, and once free it accelerates at its Acceleration.
#[test]
fn nose_flat_against_a_wall_a_laser_battery_is_pushed_back_off_it_turns_along_it_and_drives_off() {
    // A wall of Mountain at column 8: x from 512 su.
    let row = format!("{}M{}", ".".repeat(8), ".".repeat(3));
    let map = vec![row; 12].join("\n");
    let half = ObjectKind::LaserBattery.def().half_extents().expect("a unit");
    assert_eq!(half, Vec2::new(64.0, 40.0));
    let nose_on_wall = Vec2::new(512.0 - half.x, centre(0, 2).y);
    let mut t = ScenarioBuilder::new(&map)
        .spawn(ObjectKind::LaserBattery, Some(P1), SpawnAt::Point(nose_on_wall))
        .start();
    assert_eq!(facing(&t, 1), 0.0, "facing the wall");
    let goal = Vec2::new(512.0 - half.x, nose_on_wall.y + 416.0);
    move_to(&mut t, 1, &[1], goal);
    // Its Acceleration, 160 su/s², a tick's: 0.15625 su a tick².
    let accel = 0.15625;
    let (mut off, mut pushed, mut last_pushed, mut fastest) = (0.0f32, 0, 0, 0.0f32);
    let (mut speeds, mut parallel_at) = (Vec::new(), None);
    while !done(&t, 1) {
        t.step();
        let mover = t.mover(1);
        off = off.max(512.0 - t.pos(1).x - half.x);
        if parallel_at.is_none() && turn_between(facing(&t, 1), std::f32::consts::FRAC_PI_2).abs() < 0.05 {
            parallel_at = Some(512.0 - t.pos(1).x);
        }
        if mover.pressed {
            assert_eq!(
                mover.momentum,
                Vec2::ZERO,
                "tick {}: at rest once pushed",
                t.sim().tick()
            );
            pushed += 1;
            last_pushed = speeds.len();
        }
        speeds.push(mover.momentum.length());
        fastest = fastest.max(mover.momentum.length());
        assert!(speeds.len() < 1200, "{mover:?}\n{}", t.ascii(None));
    }
    assert_eq!(t.status(1), MoveStatus::Arrived, "{}", t.ascii(None));
    assert!(t.pos(1).distance(goal) <= 0.001, "on its goal: {}", t.pos(1));
    let parallel = turn_between(facing(&t, 1), std::f32::consts::FRAC_PI_2).abs();
    assert!(parallel < 0.05, "parallel to the wall, {parallel} off");
    assert!(pushed > 0, "pushed off the wall");
    assert!(off > 10.0 && off < 12.0, "pushed back off the wall by {off} su at most");
    let parallel_at = parallel_at.expect("parallel to the wall");
    assert!(
        (half.x + 10.0..half.x + 12.0).contains(&parallel_at),
        "parallel {parallel_at} su off the wall"
    );
    // Once free, it gains no more than its Acceleration in a tick, up to its top speed of 5 su a tick.
    let gains = speeds[last_pushed..].windows(2).map(|w| w[1] - w[0]);
    assert!(gains.fold(0.0, f32::max) <= accel + 1e-4, "{speeds:?}");
    assert!(fastest >= 5.0 - 1e-3, "then free at full speed: {fastest}");
}

/// The Seeker above mirrored on a Reverse, forward driving mirrored (`systems/controls/commands.md > Reverse`): facing
/// west, its tail on a wall to its east, reversed to a point behind its travel to its right. No turn of its tail about
/// its centre is free, a rear corner sweeping into the wall, and its blocked turn pushes it clear by the least push in
/// any direction, here forwards, off the wall (`systems/units.md > UnitCollision > Collision Response (Un-sticking)`),
/// by no more in a
/// tick than its reverse creep and its corners' sweep; it backs round and arrives.
#[test]
fn tail_first_against_a_wall_a_seeker_reversed_is_pushed_slightly_forwards_and_backs_round() {
    // A wall of Mountain at column 8: x from 512 su.
    let row = format!("{}M{}", ".".repeat(8), ".".repeat(3));
    let map = vec![row; 12].join("\n");
    let tail_on_wall = Vec2::new(512.0 - SEEKER_HALF.x, centre(0, 4).y);
    let mut t = ScenarioBuilder::new(&map)
        .spawn(SEEKER, Some(P1), SpawnAt::Point(Vec2::new(200.0, tail_on_wall.y)))
        .start();
    let faces = face(&mut t, 1, std::f32::consts::PI);
    assert!(
        turn_between(faces, std::f32::consts::PI).abs() <= 0.03,
        "facing west: {faces}"
    );
    let at = Vec2::new(
        512.0 - SEEKER_HALF.x * math::cos(faces).abs() - SEEKER_HALF.y * math::sin(faces).abs(),
        tail_on_wall.y,
    );
    let tick = t.sim().tick() + 1;
    t.debug_at(
        tick,
        DebugCommand::SetPosition {
            id: ObjectId(1),
            pos: at,
        },
    )
    .step();
    assert_eq!(t.pos(1), at);
    let goal = at + Vec2::new(-150.0, 300.0);
    t.order_at(tick + 1, P1, &[ObjectId(1)], OrderKind::Reverse(goal), false);
    // Its reverse creep's step, a frame's ReverseAcceleration, and its corners' sweep.
    let back = BACK_ACCEL * sc_sim::units::TICKS_PER_SECOND as f32 / 16.0;
    let cap = back + back / RADIUS * 54.0;
    let mut forwards: f32 = 0.0;
    while t.sim().tick() <= tick || !done(&t, 1) {
        let was = ahead(&t, 1);
        let (d, _) = step(&mut t, 1);
        let along = d.dot(was);
        if along > 0.0 {
            assert!(along <= cap, "tick {}: forwards by {along} su", t.sim().tick());
            forwards = forwards.max(along);
        }
        assert!(t.sim().tick() < tick + 1200, "{:?}\n{}", t.mover(1), t.ascii(None));
    }
    assert_eq!(t.status(1), MoveStatus::Arrived, "{}", t.ascii(None));
    assert!(t.pos(1).distance(goal) <= 0.001, "on its goal: {}", t.pos(1));
    assert!(forwards > 0.0, "pushed forwards off the wall");
}

/// Pressed against a wall at an angle: a Seeker that turned about 30° to its right as it set off, and stopped, is put
/// (`DebugCommand::SetPosition`) with its front right corner 0.5 su above a wall that runs east, and sent east along
/// the wall. It drives into the wall at its angle; pressed against it, it creeps along it at single-tick
/// acceleration, turning left as it scrapes, never into it (I2), until it runs along it free and accelerates
/// normally to its goal.
#[test]
fn pressed_against_a_wall_at_an_angle_a_seeker_scrapes_along_it_and_gets_free() {
    // A wall of Mountain along row 9: from y = 576 su.
    let map: Vec<String> = (0..12)
        .map(|y| if y == 9 { "M".repeat(30) } else { ".".repeat(30) })
        .collect();
    let mut t = ScenarioBuilder::new(&map.join("\n"))
        .spawn(SEEKER, Some(P1), SpawnAt::Point(Vec2::new(100.0, 50.0)))
        .start();
    move_to(&mut t, 1, &[1], Vec2::new(800.0, 530.0));
    while facing(&t, 1) < 0.5 {
        t.step();
        assert!(t.sim().tick() < 200, "{:?}", t.mover(1));
    }
    let tick = t.sim().tick() + 1;
    t.order_at(tick, P1, &[ObjectId(1)], OrderKind::Stop, false).run(24);
    assert_eq!(t.mover(1).momentum, Vec2::ZERO);
    let angle = facing(&t, 1);
    // Its lowest point, its front right corner.
    let below = SEEKER_HALF.x * math::sin(angle) + SEEKER_HALF.y * math::cos(angle);
    let at = Vec2::new(400.0, 576.0 - below - 0.5);
    let tick = t.sim().tick() + 1;
    t.debug_at(
        tick,
        DebugCommand::SetPosition {
            id: ObjectId(1),
            pos: at,
        },
    )
    .step();
    assert_eq!(t.pos(1), at);
    // Its side 10 su clear of the wall, facing east.
    let goal = Vec2::new(1500.0, 576.0 - SEEKER_HALF.y - 10.0);
    move_to(&mut t, tick + 1, &[1], goal);
    let mut pressed = Vec::new();
    let mut fastest: f32 = 0.0;
    while t.sim().tick() <= tick || !done(&t, 1) {
        let carried = t.mover(1).momentum;
        let (d, turn) = step(&mut t, 1);
        let tick = t.sim().tick();
        // Left, but for a thousandth of a radian as it settles on its goal's line at its 72 su turn radius.
        assert!(turn <= 1e-3, "tick {tick}: it turns left, along the wall, {turn}");
        if t.mover(1).momentum == Vec2::ZERO && d != Vec2::ZERO && t.status(1) == MoveStatus::Moving {
            // Pressed against the wall: the tick it meets it, at the speed it had; from the next on, from rest.
            assert!(
                carried != Vec2::ZERO || d.length() <= CREEP,
                "tick {tick}: it creeps, {d}"
            );
            assert!(d.x > 0.0, "tick {tick}: along the wall, {d}");
            pressed.push(facing(&t, 1));
        } else if !pressed.is_empty() {
            fastest = fastest.max(d.length());
        }
        assert!(tick < 1200, "{:?}\n{}", t.mover(1), t.ascii(None));
    }
    assert_eq!(t.status(1), MoveStatus::Arrived, "{}", t.ascii(None));
    // Each tick's creep, its length c, turns it c ÷ 72 (its turn radius), which lifts its front right corner by
    // (44 cos θ − 30 sin θ) × c ÷ 72 while the creep lowers it by c sin θ: it runs free once tan θ < 44 ÷ (72 + 30), at
    // 0.41 rad, some 9 ticks on from the 0.47 it meets the wall at, a tick's turn 0.0078 rad.
    assert!(pressed.len() >= 8, "pressed for {} ticks", pressed.len());
    assert!(pressed[0] > 0.3, "at an angle: {pressed:?}");
    assert!(fastest >= TOP - 0.01, "then free at full speed: {fastest}");
}

/// Rugged tiles are impassable: the WheeledVehicle's RuggedTerrain is false (`systems/units.md > WheeledVehicle`), so
/// its grid is `NavClass::Ground`, whose Rugged tiles are blocked. A band of Rugged terrain between the Seeker and its
/// goal, open at its south end: the Seeker drives round through the opening, never onto the band (I2).
#[test]
fn a_seeker_goes_round_rugged_terrain() {
    let map: Vec<String> = (0..12)
        .map(|y| {
            (0..20)
                .map(|x| if (9..11).contains(&x) && y < 9 { 'r' } else { '.' })
                .collect()
        })
        .collect();
    let mut t = ScenarioBuilder::new(&map.join("\n"))
        .spawn(SEEKER, Some(P1), SpawnAt::Point(centre(3, 3)))
        .start();
    let goal = centre(16, 3);
    move_to(&mut t, 1, &[1], goal);
    let mut deepest: f32 = 0.0;
    while !done(&t, 1) {
        t.step();
        if (9.0 * 64.0..11.0 * 64.0).contains(&t.pos(1).x) {
            deepest = deepest.max(t.pos(1).y);
        }
        assert!(t.sim().tick() < 1600, "{:?}\n{}", t.mover(1), t.ascii(None));
    }
    assert_eq!(t.status(1), MoveStatus::Arrived);
    assert!(deepest > 9.0 * 64.0, "it crossed through the opening, at y {deepest}");
}
