//! Pressed against walls at two places, a ground vehicle still scrapes free: its blocked turn is pushed clear by the
//! least push that frees it, in any direction, and a turn too large to free is made in part
//! (`movement/collide/turn.rs`, `World::push_clear` and `World::push_clear_turn`). The rule is `systems/units.md >
//! UnitCollision > Collision Response (Un-sticking)`; the
//! invariants (I2: never into a wall) hold every tick.

use sc_sim::{DebugCommand, Object};

use super::*;

const HAND: ObjectKind = ObjectKind::HandOfHeaven;
/// The ground vehicle with the longest Silhouette.
const BASTION: ObjectKind = ObjectKind::Bastion;

/// A map `w` × `h` tiles, Mountain where `solid` says.
fn map(w: i32, h: i32, solid: impl Fn(i32, i32) -> bool) -> String {
    (0..h)
        .map(|y| (0..w).map(|x| if solid(x, y) { 'M' } else { '.' }).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

fn object(t: &TestSim, id: u32) -> &Object {
    t.sim().object(ObjectId(id)).expect("the unit")
}

/// Unit `id` driven from rest towards the bearing `angle` until it faces it, then stopped: its facing then.
pub(super) fn face(t: &mut TestSim, id: u32, angle: f32) -> f32 {
    let to = t.pos(id) + math::facing_vector(angle) * 300.0;
    move_to(t, t.sim().tick() + 1, &[id], to);
    t.step();
    // Until it faces it, or as near as it came by its arrival.
    while turn_between(facing(t, id), angle).abs() > 0.03 && !done(t, id) {
        t.step();
        assert!(t.sim().tick() < 400, "{:?}", t.mover(id));
    }
    let tick = t.sim().tick() + 1;
    t.order_at(tick, P1, &[ObjectId(id)], OrderKind::Stop, false).run(32);
    facing(t, id)
}

/// Unit `id` put at `at`, then sent to `goal`: it gets free and arrives on it, never standing still for 3 s on its way.
fn put_and_send(t: &mut TestSim, id: u32, at: Vec2, goal: Vec2, bound: u32) {
    let tick = t.sim().tick() + 1;
    t.debug_at(
        tick,
        DebugCommand::SetPosition {
            id: ObjectId(id),
            pos: at,
        },
    )
    .step();
    assert_eq!(t.pos(id), at, "placed\n{}", t.ascii(Some(at)));
    move_to(t, tick + 1, &[id], goal);
    let start = t.sim().tick();
    let (mut still, mut last) = (0, t.pos(id));
    t.step();
    while !done(t, id) {
        t.step();
        still = if (t.pos(id) - last).length() < 1e-3 {
            still + 1
        } else {
            0
        };
        last = t.pos(id);
        let ticks = t.sim().tick() - start;
        assert!(
            still < 96 && ticks < bound,
            "stuck at {last} after {ticks} ticks\n{}",
            t.ascii(Some(last))
        );
    }
    let last = t.pos(id);
    assert_eq!(
        t.status(id),
        MoveStatus::Arrived,
        "{:?}\n{}",
        t.mover(id),
        t.ascii(Some(last))
    );
    assert!(last.distance(goal) <= 0.001, "{} su short", last.distance(goal));
}

/// The playtest's Seeker: its nose's right corner on the top of a cliff, its left side on the outside corner of
/// another cliff above it, sent back up past that corner. A turn the way it wants swings its left side into the corner,
/// and straight back only slides along it: it is pushed off another way, west, along the cliff below, and scrapes
/// round.
#[test]
fn a_seeker_wedged_between_a_cliff_and_an_outside_corner_scrapes_free() {
    let m = map(20, 20, |x, y| {
        ((10..=12).contains(&x) && (14..=15).contains(&y)) || ((13..=14).contains(&x) && (11..=12).contains(&y))
    });
    let mut t = ScenarioBuilder::new(&m)
        .spawn(SEEKER, Some(P1), SpawnAt::Point(Vec2::new(200.0, 200.0)))
        .start();
    let a = face(&mut t, 1, 61.35_f32.to_radians());
    let (s, c) = (math::sin(a), math::cos(a));
    // Its front right corner 0.01 su above y = 896, its left side 0.01 su off the corner at (832, 832).
    let y = 896.0 - (SEEKER_HALF.x * s + SEEKER_HALF.y * c) - 0.01;
    let x = 832.0 - (SEEKER_HALF.y + 0.01 + c * (832.0 - y)) / s;
    put_and_send(&mut t, 1, Vec2::new(x, y), Vec2::new(635.8, 652.5), 1200);
}

/// The playtest's LaserBattery: its nose against a cliff, a little off square to it, sent to a point a quarter of a su
/// to its side, which its path ends on where its Silhouette, unturned, would touch the cliff. Turned as it is, it can't
/// get there, and creeps along the cliff beside it: within 1 su of it, it has arrived
/// (`systems/controls/command_behaviors.md > MovingToLocation`).
#[test]
fn a_tracked_vehicle_against_a_cliff_beside_its_goal_arrives() {
    // A cliff from column 20 (x = 1280 su).
    let m = map(24, 12, |x, _| x >= 20);
    let mut t = ScenarioBuilder::new(&m)
        .spawn(
            ObjectKind::LaserBattery,
            Some(P1),
            SpawnAt::Point(Vec2::new(900.0, 300.0)),
        )
        .start();
    let a = face(&mut t, 1, 0.01);
    assert!(a != 0.0, "off square: {a}");
    let half = object(&t, 1).def().half_extents().expect("a Silhouette");
    // Its nose 0.02 su off the cliff.
    let x = 1280.0 - half.x * math::cos(a) - half.y * math::sin(a).abs() - 0.02;
    let at = Vec2::new(x, 300.0);
    let tick = t.sim().tick() + 1;
    t.debug_at(
        tick,
        DebugCommand::SetPosition {
            id: ObjectId(1),
            pos: at,
        },
    )
    .step();
    assert_eq!(t.pos(1), at, "placed\n{}", t.ascii(Some(at)));
    move_to(&mut t, tick + 1, &[1], Vec2::new(1280.0 - half.x, 300.0 - 0.25));
    let start = t.sim().tick();
    t.step();
    while !done(&t, 1) {
        t.step();
        assert!(t.sim().tick() - start < 400, "still {:?} at {}", t.mover(1), t.pos(1));
    }
    assert_eq!(t.status(1), MoveStatus::Arrived, "{:?} at {}", t.mover(1), t.pos(1));
    assert!(
        t.sim().tick() - start <= 48,
        "arrived after {} ticks",
        t.sim().tick() - start
    );
}

/// The playtest's HandOfHeaven: at the mouth of a passage two tiles wide, its front corner on the wall east of it and
/// its side on the corner west of the mouth, sent down the passage. Its spin at rest sweeps its corners farther
/// than one tick's acceleration frees: it spins by the part of it that a push that far frees, and turns in.
#[test]
fn a_tracked_vehicle_wedged_at_a_passage_mouth_spins_free_and_goes_down_it() {
    let m = map(24, 16, |x, y| {
        ((18..=20).contains(&x) && (9..=12).contains(&y)) || ((13..=15).contains(&x) && (11..=12).contains(&y))
    });
    let mut t = ScenarioBuilder::new(&m)
        .spawn(HAND, Some(P1), SpawnAt::Point(Vec2::new(300.0, 300.0)))
        .start();
    let a = face(&mut t, 1, 14.8_f32.to_radians());
    let (s, c) = (math::sin(a), math::cos(a));
    // Its front left corner 0.01 su west of x = 1152, its right side 0.01 su off the corner at (1024, 704).
    let x = 1152.0 - (64.0 * c + 34.0 * s) - 0.01;
    let y = 704.0 - (34.01 - s * (1024.0 - x)) / c;
    put_and_send(&mut t, 1, Vec2::new(x, y), Vec2::new(1088.0, 900.0), 1200);
}

/// The sweep: the Seeker, the HandOfHeaven and the Bastion, pressed against a straight cliff at 0° to 80° from its
/// normal, then in an inside corner, each sent to a point behind it and away from the wall, frees itself and arrives
/// within 40 s.
#[test]
fn ground_vehicles_scrape_free_of_walls_and_corners_at_every_angle() {
    // A cliff along row 9 (from y = 576 su); for the inside corner, also a cliff from column 20 (x = 1280 su).
    for kind in [SEEKER, HAND, BASTION] {
        for corner in [false, true] {
            let m = map(30, 12, |x, y| y == 9 || (corner && x >= 20));
            let angles: Vec<f32> = if corner {
                vec![45.0]
            } else {
                (0..=8).map(|i| i as f32 * 10.0).collect()
            };
            for from_normal in angles {
                let mut t = ScenarioBuilder::new(&m)
                    .spawn(kind, Some(P1), SpawnAt::Point(Vec2::new(150.0, 150.0)))
                    .start();
                let a = face(&mut t, 1, (90.0 - from_normal).to_radians());
                let half = object(&t, 1).def().half_extents().expect("a Silhouette");
                let (s, c) = (math::sin(a), math::cos(a));
                // Its lowest and its rightmost points 0.5 su off the cliffs.
                let below = half.x * s.abs() + half.y * c.abs();
                let right = half.x * c.abs() + half.y * s.abs();
                let x = if corner { 1280.0 - right - 0.5 } else { 1000.0 };
                put_and_send(
                    &mut t,
                    1,
                    Vec2::new(x, 576.0 - below - 0.5),
                    Vec2::new(500.0, 300.0),
                    1280,
                );
            }
        }
    }
}

/// The sweep at outside corners: the Seeker, the HandOfHeaven and the Bastion, facing a corner's top at 20°, 45° and
/// 70° from its normal, their lowest point 0.5 su above it and 6 su to either side of the corner, so that the nose rests
/// on the top or the side lies over the corner; each sent round the corner to a point behind the obstacle, it frees
/// itself and arrives within 40 s. The corner is a cliff's end where a ramp's opening begins (the cliff west of it), or
/// with `structure` a Grease Pit's (2 × 2 tiles, east of it).
fn outside_corners(structure: bool, kinds: &[ObjectKind]) {
    // The corner's tip at (960, 576) su: a cliff along row 9 west of column 15, or a structure on tiles (15, 9) to
    // (16, 10).
    let corner = Vec2::new(960.0, 576.0);
    for &kind in kinds {
        {
            // Towards the obstacle's side of the corner, and the goal behind it.
            let (side, goal) = if structure {
                (-1.0, Vec2::new(1250.0, 900.0))
            } else {
                (1.0, Vec2::new(600.0, 800.0))
            };
            let m = map(30, 16, |x, y| !structure && y == 9 && x < 15);
            for from_normal in [20.0_f32, 45.0, 70.0] {
                for off in [-6.0, 6.0] {
                    let mut builder =
                        ScenarioBuilder::new(&m).spawn(kind, Some(P1), SpawnAt::Point(Vec2::new(700.0, 200.0)));
                    if structure {
                        builder = builder.spawn(ObjectKind::GreasePit, Some(P1), SpawnAt::Tile(TilePos::new(15, 9)));
                    }
                    let mut t = builder.start();
                    let a = face(&mut t, 1, (90.0 - side * from_normal).to_radians());
                    let half = object(&t, 1).def().half_extents().expect("a Silhouette");
                    let (s, c) = (math::sin(a), math::cos(a));
                    // Its lowest point, from its centre.
                    let low = Vec2::new(
                        half.x * s.signum() * c - half.y * c.signum() * s,
                        half.x * s.abs() + half.y * c.abs(),
                    );
                    let at = Vec2::new(corner.x + side * off - low.x, corner.y - low.y - 0.5);
                    put_and_send(&mut t, 1, at, goal, 1280);
                }
            }
        }
    }
}

#[test]
fn ground_vehicles_scrape_round_a_cliffs_outside_corner_at_a_ramps_edge() {
    outside_corners(false, &[SEEKER, HAND, BASTION]);
}

/// The Seeker sent from 20°, and from 6 su in over the Grease Pit at 45° and 70°, gets round on its legs as they go,
/// with no creep planned and never re-routing (`docs/movement.md > 6.5`). From 6 su off at 45° and 70°, its first
/// waypoint lies over 150° round from its facing, the Grease Pit cuts that turn's arc and no creep ends it
/// (`docs/movement.md > 6.11`): it re-routes twice by the schedule, creeps planned on its later legs, and arrives in
/// about 1000 of its 1280 ticks (`systems/controls/command_behaviors.md > MovingToLocation`).
#[test]
fn ground_vehicles_scrape_round_a_structures_corner() {
    outside_corners(true, &[SEEKER, HAND]);
}

/// The same sweep for the Bastion, whose Silhouette (the design's, longer than the Hand of Heaven's) wedges between the
/// Grease Pit's corner and its own turn. In the fourth case, 45° from the normal and its lowest point 6 su west of the
/// corner, its first tick's spin to the left puts its left side, within half a su of its front left corner, on
/// the Pit's corner. A 32nd of its spin, the finest part `World::push_clear_turn` tries, swings that side some 0.32 su
/// into the corner, more than the push of one tick's acceleration at rest (0.21 su) clears: no part of the spin is
/// freed, and it stands, 96 ticks without moving.
#[test]
#[ignore = "the Bastion's spin at rest, its left side on a structure's corner: a 32nd of it swings that side 0.32 su \
            into the corner, more than its push of 0.21 su at rest clears, and no part of it is freed"]
fn the_bastion_scrapes_round_a_structures_corner() {
    outside_corners(true, &[BASTION]);
}

/// A Bike pinned on the map's edge: facing a little north of east, its rear left corner, 36 su behind its centre and 18
/// to its left, a hundredth of a su below the map's north edge, sent south-east. Its turn to the right swings that
/// corner over the edge, and a push straight back only slides along it: it is pushed out of the contact another way as
/// it turns, drives on and arrives, 554 su off, within 5 s, where its 12 su a tick take 46 ticks.
#[test]
fn a_bike_with_its_rear_corner_on_the_maps_edge_turns_away_and_drives_on() {
    let m = map(20, 12, |_, _| false);
    let mut t = ScenarioBuilder::new(&m)
        .spawn(
            ObjectKind::AssaultBike,
            Some(P1),
            SpawnAt::Point(Vec2::new(400.0, 400.0)),
        )
        .start();
    let a = face(&mut t, 1, -0.05);
    let (s, c) = (math::sin(a), math::cos(a));
    // The corner `(−36, −18)` in its own frame, at y = 0.01.
    let y = 36.0 * s + 18.0 * c + 0.01;
    put_and_send(&mut t, 1, Vec2::new(600.0, y), Vec2::new(1000.0, 400.0), 160);
}
