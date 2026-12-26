//! The Drone and the ground: Rugged terrain at half speed, a wall met at speed that takes
//! all its velocity, and a wall it only touches, which is no obstacle to a move along it.

use sc_sim::Shape;

use super::*;

/// Rugged: a Drone crosses a Rugged patch at roughly half speed and speeds back up on leaving it. Its path leads
/// straight through the strip (Rugged is no obstacle for a hover unit); the drag is doubled while the tile under its
/// centre is Rugged, so it settles at 3 there.
#[test]
fn a_drone_crosses_rugged_terrain_at_half_speed() {
    // Tiles 10 to 21 of the row are Rugged: 768 su.
    let row = format!("{}{}{}", ".".repeat(10), "r".repeat(12), ".".repeat(12));
    let mut t = ScenarioBuilder::new(&vec![row; 5].join("\n"))
        .spawn(DRONE, Some(P1), SpawnAt::Point(centre(1, 2)))
        .start();
    let goal = centre(32, 2);
    move_to(&mut t, 1, goal);
    let (mut before, mut inside, mut after) = (Vec::new(), Vec::new(), Vec::new());
    while t.status(1) != MoveStatus::Arrived {
        let d = step(&mut t);
        assert_eq!(d.y, 0.0, "straight through");
        let tile = TilePos::containing(t.pos(1)).x;
        match tile {
            ..10 => before.push(d.x),
            10..22 => inside.push(d.x),
            _ => after.push(d.x),
        }
        assert!(t.sim().tick() < 1000, "{}", t.ascii(None));
    }
    assert_eq!(t.pos(1), goal);
    let fastest = |speeds: &[f32]| speeds.iter().copied().fold(0.0, f32::max);
    assert!(
        fastest(&before) > 5.925,
        "up to speed before the strip: {}",
        fastest(&before)
    );
    // It comes in at 6 and is braked by the drag: within 1 % of 3 from a third of the strip on.
    let settled = &inside[inside.len() / 3..];
    assert!(settled.iter().all(|&s| (2.97..=3.03).contains(&s)), "{inside:?}");
    assert!(
        inside.windows(2).all(|pair| pair[1] <= pair[0] + 1e-3),
        "it only slows in there"
    );
    // And back up to speed beyond it.
    assert!(fastest(&after) > 5.925, "{}", fastest(&after));
    assert!(after[..20].windows(2).all(|pair| pair[1] > pair[0]), "{after:?}");
    // Rugged terrain doubles drag, the frame's 0.3, and a tick keeps its square root, 0.8367. In its first tick with
    // its centre on the strip the drag takes what is left of its 6 su, and its omni-directional thrust, scaled as the
    // drag's change scales it (`0.1125 × (1 − 0.8367) / 0.15` = 0.1225), brakes more, as it wants no more than the
    // strip's 3: 4.896, then the same again from there, 3.974, as the braking is that thrust a tick. Off it, the drag
    // is the normal 0.922 again: from 3, 3.234.
    let doubled = |v: f32| v * 0.836_66 - 0.1225;
    assert!((inside[1] - doubled(inside[0])).abs() < 1e-3, "{inside:?}");
    assert!((inside[2] - doubled(inside[1])).abs() < 1e-3, "{inside:?}");
    assert!((after[1] - (3.0 * KEEP + THRUST)).abs() < 1e-3, "{after:?}");
}

/// Collision: if the movement hits an obstacle, the blocked portion is dropped (no overlap) and velocity set to 0. A
/// Drone flying east at speed is sent round a corner to the north. Its momentum carries it into the wall beyond the
/// corner. It goes as far as the wall and never into it (I2, every tick), and all its velocity is gone, what it had
/// along the wall too: it starts north again from rest, at single-tick acceleration, and accelerates normally from
/// there.
#[test]
fn a_drone_that_meets_a_wall_at_speed_loses_all_its_velocity() {
    // An L-shaped passage: east along row 6, then north along column 14. The wall east of column 14 is Mountain.
    let map = [
        "MMMMMMMMMMMMMM.M",
        "MMMMMMMMMMMMMM.M",
        "MMMMMMMMMMMMMM.M",
        "MMMMMMMMMMMMMM.M",
        "MMMMMMMMMMMMMM.M",
        "MMMMMMMMMMMMMM.M",
        "...............M",
        "MMMMMMMMMMMMMMMM",
    ];
    let mut t = ScenarioBuilder::new(&map.join("\n"))
        .spawn(DRONE, Some(P1), SpawnAt::Point(centre(1, 6)))
        .start();
    let goal = centre(14, 1);
    move_to(&mut t, 1, goal);
    // The east wall begins at x = 15 × 64: the Drone's diamond, turned as it lies, goes up to it.
    let wall = 15.0 * 64.0;
    let east = |t: &TestSim| Shape::of(t.sim().object(ObjectId(1)).unwrap()).bounds().1.x;
    let (mut came_at, mut after) = (Vec2::ZERO, Vec::new());
    while t.status(1) != MoveStatus::Arrived {
        let before = t.mover(1).momentum;
        let d = step(&mut t);
        assert!(east(&t) <= wall + 1e-3, "tick {}: in the wall", t.sim().tick());
        // Contact keeps a hundredth of a space unit's skin.
        if came_at == Vec2::ZERO && (east(&t) - wall).abs() < 0.02 {
            // The tick it met the wall: it went as far as the wall, and has no velocity left.
            came_at = before;
            assert!(
                d.x > 0.0 && d.x < before.x * KEEP,
                "the blocked part is dropped: {d} of {before}"
            );
            assert_eq!(t.mover(1).momentum, Vec2::ZERO, "tick {}", t.sim().tick());
        } else if came_at != Vec2::ZERO {
            after.push(d);
        }
        assert!(t.sim().tick() < 800, "{}", t.ascii(None));
    }
    // Measured: 5.2 su a tick east and 0.4 north (the Drone turns as it meets the wall).
    assert!(
        came_at.x > 2.0 && came_at.y < 0.0,
        "it came at speed, turning north: {came_at}"
    );
    // From rest: the un-sticking creep north in the first tick (a unit's acceleration as a frame of 16 a second has
    // it, so as fast a second at any rate), however fast it was going north already, its diamond pushed off the wall
    // as it turns north; from its third step on, faster north every tick.
    let creep = THRUST * sc_sim::units::TICKS_PER_SECOND as f32 / 16.0;
    assert!(after[0].y.abs() <= creep + 1e-3, "{:?}", &after[..4]);
    assert!(
        after[2..20].windows(2).all(|pair| pair[1].y < pair[0].y),
        "{:?}",
        &after[..20]
    );
    assert_eq!(t.pos(1), goal);
}

/// A wall the Drone only touches is no obstacle to a move along it (touching is free): at rest against a wall
/// and ordered along it, it accelerates as in the open. Every step is at most what one tick's thrust adds to what
/// the drag left of the last. (The creep of a Drone whose way leads into the wall is
/// `movement/follow/tests.rs`.)
#[test]
fn a_drone_pressed_against_a_wall_creeps_away_along_it() {
    let map = ["......", "......", "MMMMMM", "MMMMMM"];
    // Its box rests on the wall to the south.
    let start = Vec2::new(96.0, 2.0 * 64.0 - HALF);
    let mut t = ScenarioBuilder::new(&map.join("\n"))
        .spawn(DRONE, Some(P1), SpawnAt::Point(start))
        .start();
    let goal = Vec2::new(320.0, start.y);
    move_to(&mut t, 1, goal);
    let mut last = 0.0_f32;
    while t.status(1) != MoveStatus::Arrived {
        let d = step(&mut t);
        assert_eq!(d.y, 0.0, "along the wall");
        assert!(
            d.x <= last * KEEP + THRUST + 1e-3,
            "tick {}: {d} after {last}",
            t.sim().tick()
        );
        last = d.x;
        assert!(t.sim().tick() < 400, "{}", t.ascii(None));
    }
    assert_eq!(t.pos(1), goal);
}
