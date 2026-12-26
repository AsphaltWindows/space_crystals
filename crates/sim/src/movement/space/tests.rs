//! Unit tests of the box geometry, the spatial grid and the collision exceptions of [`blocks`].

use super::*;
use crate::defs::{Footprint, ObjectKind};
use crate::ids::ObjectId;

const REACH: Vec2 = Vec2::splat(24.0);

fn v(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

#[test]
fn a_sweep_finds_the_first_contact_and_its_axis() {
    // 30 su apart in x: 6 su of free travel.
    let hit = sweep(v(0.0, 0.0), v(8.0, 0.0), v(30.0, 0.0), REACH).unwrap();
    assert_eq!((hit.t, hit.axis), (0.75, 0));
    assert_eq!(
        sweep(v(0.0, 0.0), v(6.0, 0.0), v(30.0, 0.0), REACH),
        None,
        "it ends touching"
    );
    // From above, moving down and a little east.
    let hit = sweep(v(0.0, -30.0), v(1.0, 12.0), v(0.0, 0.0), REACH).unwrap();
    assert_eq!((hit.t, hit.axis), (0.5, 1));
}

#[test]
fn touching_boxes_slide_and_part_freely() {
    let (a, b) = (v(0.0, 0.0), v(24.0, 0.0));
    assert_eq!(sweep(a, v(0.0, 5.0), b, REACH), None, "sliding along");
    assert_eq!(sweep(a, v(-5.0, 3.0), b, REACH), None, "leaving");
    assert_eq!(sweep(a, v(5.0, 0.0), b, REACH).map(|c| c.t), Some(0.0), "pushing in");
    assert_eq!(sweep(a, v(0.0, 0.0), b, REACH), None, "standing");
    // Past each other on the other axis.
    assert_eq!(sweep(a, v(50.0, 0.0), v(24.0, 24.0), REACH), None);
}

/// A box touching another's corner and moving in on both axes rests on the axis it moves less along.
#[test]
fn a_corner_contact_keeps_the_larger_motion() {
    let hit = sweep(v(-24.0, 24.0), v(4.0, -0.5), v(0.0, 0.0), REACH).unwrap();
    assert_eq!((hit.t, hit.axis), (0.0, 1));
    let hit = sweep(v(-24.0, 24.0), v(0.5, -4.0), v(0.0, 0.0), REACH).unwrap();
    assert_eq!((hit.t, hit.axis), (0.0, 0));
}

/// The assigned contact never overlaps by the predicate, whatever the rounding.
#[test]
fn resting_positions_never_overlap() {
    let mut rng = crate::rng::Rng::from_seed(5);
    for _ in 0..20_000 {
        let other = rng.next_f32() * 16_384.0;
        for reach in [24.0, 30.0, 36.0, 29.7] {
            for low_side in [true, false] {
                let at = resting(other, reach, low_side);
                assert!((at - other).abs() >= reach, "{at} rests inside {other} ± {reach}");
                assert!((at - other).abs() < reach + 0.01);
            }
        }
    }
}

/// (G) The cell marks never miss a body that lane seeking would count as oncoming: for every pair of
/// directions, a heading against `ahead` by more than the cosine is in one of the sectors of `kinds_against`.
#[test]
fn the_sectors_against_a_direction_hold_every_heading_against_it() {
    let mut rng = crate::rng::Rng::from_seed(11);
    let mut random_direction = || loop {
        let d = Vec2::new(rng.next_f32() * 2.0 - 1.0, rng.next_f32() * 2.0 - 1.0);
        if d.length() > 0.1 && d.length() <= 1.0 {
            break d.normalize();
        }
    };
    let body = |heading: Vec2, yields: bool| Body {
        id: ObjectId(1),
        owner: None,
        pos: Vec2::ZERO,
        half: Vec2::splat(12.0),
        oriented: None,
        radius: None,
        velocity: Vec2::ZERO,
        heading,
        stationary: false,
        progress: None,
        arrived_with: None,
        yields,
        gathers: false,
        leads: true,
        leg_began: None,
        moved: 0,
        crushes: false,
        crushable: false,
    };
    let (mut against, mut others) = (0, 0);
    for _ in 0..20_000 {
        // Headings come in any length.
        let (ahead, heading) = (random_direction(), random_direction() * 37.0);
        let kinds = kinds_against(ahead, -0.5);
        assert_eq!(
            body(heading, false).heads_against(ahead, -0.5),
            heading.normalize().dot(ahead) < -0.5
        );
        if body(heading, false).heads_against(ahead, -0.5) {
            assert_ne!(body(heading, false).kinds() & kinds, 0, "{heading} against {ahead}");
            against += 1;
        } else if body(heading, false).kinds() & kinds == 0 {
            others += 1;
        }
    }
    assert!(
        against > 1000 && others > 1000,
        "the marks also rule most others out: {others}"
    );
    for axis in [Vec2::X, Vec2::Y, -Vec2::X, -Vec2::Y] {
        assert_ne!(body(-axis, false).kinds() & kinds_against(axis, -0.5), 0);
        assert_eq!(body(axis, false).kinds() & kinds_against(axis, -0.5), 0);
    }
    assert_eq!(body(Vec2::ZERO, false).kinds(), 0);
    assert_eq!(body(Vec2::ZERO, true).kinds(), KIND_YIELDS);

    let mut layer = Layer::default();
    layer.reset(4, 4);
    layer.insert(0, v(100.0, 100.0), Vec2::splat(12.0), 0);
    let mut seen = Vec::new();
    assert!(!layer.near_any(v(64.0, 64.0), v(70.0, 70.0), KIND_YIELDS, |i| seen.push(i)));
    layer.mark(v(100.0, 100.0), Vec2::splat(12.0), KIND_YIELDS);
    assert!(layer.near_any(v(64.0, 64.0), v(70.0, 70.0), KIND_YIELDS, |i| seen.push(i)));
    assert_eq!(seen, [0]);
    assert!(!layer.near_any(v(64.0, 64.0), v(70.0, 70.0), 0xff, |i| seen.push(i)));
    assert!(!layer.near_any(v(130.0, 64.0), v(140.0, 70.0), KIND_YIELDS, |i| seen.push(i)));
    layer.reset(4, 4);
    assert!(!layer.near_any(v(0.0, 0.0), v(255.0, 255.0), KIND_YIELDS, |i| seen.push(i)));
    assert_eq!(seen, [0]);
}

#[test]
fn a_layer_lists_a_body_in_every_cell_it_reaches() {
    let mut layer = Layer::default();
    layer.reset(4, 4);
    let half = Vec2::splat(12.0);
    layer.insert(7, v(64.0, 100.0), half, 0); // straddles tiles (0, 1) and (1, 1)
    let mut seen = Vec::new();
    layer.near(v(0.0, 64.0), v(10.0, 70.0), |i| seen.push(i));
    assert_eq!(seen, [7]);
    seen.clear();
    layer.near(v(130.0, 64.0), v(140.0, 70.0), |i| seen.push(i));
    assert!(seen.is_empty());
    layer.remove(7, v(64.0, 100.0), half);
    layer.insert(7, v(200.0, 200.0), half, 0);
    layer.near(v(0.0, 0.0), v(100.0, 127.0), |i| seen.push(i));
    assert!(seen.is_empty());
    layer.reset(4, 4);
    layer.near(v(0.0, 0.0), v(255.0, 255.0), |i| seen.push(i));
    assert!(seen.is_empty());
}

fn body(id: u32, pos: Vec2, half: f32, gathers: bool) -> Body {
    Body {
        id: ObjectId(id),
        owner: None,
        pos,
        half: Vec2::splat(half),
        oriented: None,
        radius: None,
        velocity: Vec2::ZERO,
        heading: Vec2::ZERO,
        stationary: true,
        progress: None,
        arrived_with: None,
        yields: false,
        gathers,
        leads: true,
        leg_began: None,
        moved: 0,
        crushes: false,
        crushable: false,
    }
}

/// `factions/colonists/units/drone.md > Gathering Drones pass through each other`: two Drones on a Gather job don't
/// block each other; a Drone on one and a unit that isn't (an idle Drone, any other unit) do, both ways.
#[test]
fn only_two_gathering_drones_pass_through_each_other() {
    let (a, b) = (v(100.0, 100.0), v(150.0, 100.0));
    for (first, second, passes) in [
        (true, true, true),
        (true, false, false),
        (false, true, false),
        (false, false, false),
    ] {
        let (x, y) = (body(1, a, 18.0, first), body(2, b, 18.0, second));
        assert_eq!(blocks(&x, &y), !passes, "{first} {second}");
        assert_eq!(blocks(&y, &x), !passes, "{second} {first}");
    }
    let me = body(1, a, 18.0, true);
    assert!(!blocks(&me, &me), "never itself");
}

/// `systems/units.md > UnitCollision > Units that already overlap`: two units whose boxes
/// overlap ignore each other, whatever they are, and only until they have separated: touching is apart.
#[test]
fn units_that_already_overlap_ignore_each_other_until_they_are_apart() {
    // A 24 su square box and a 36 su one: they touch 30 su apart.
    let guard = body(2, v(100.0, 100.0), 18.0, false);
    for (distance, ignored) in [
        (0.0, true),
        (12.0, true),
        (29.9, true),
        (30.0, false),
        (31.0, false),
        (200.0, false),
    ] {
        for along in [Vec2::X, Vec2::Y, -Vec2::X, -Vec2::Y] {
            let peacekeeper = body(1, guard.pos + along * distance, 12.0, false);
            assert_eq!(blocks(&peacekeeper, &guard), !ignored, "{distance} {along}");
            assert_eq!(blocks(&guard, &peacekeeper), !ignored, "{distance} {along}");
        }
    }
    // Overlapping on one axis only is apart.
    let beside = body(1, v(100.0, 131.0), 12.0, false);
    assert!(blocks(&beside, &guard) && blocks(&guard, &beside));
}

/// A unit of `kind` at `pos` facing `facing` (radians) as the movement step lists it (`scratch::body_of`): its
/// Silhouette turned as it lies if it turns, a rectangle or a polygon, its box around it.
fn unit(id: u32, kind: ObjectKind, pos: Vec2, facing: f32) -> Body {
    let def = kind.def();
    let half = def.half_extents().expect("a Silhouette");
    let standing = Body {
        half,
        radius: def.radius(),
        ..body(id, pos, 0.0, false)
    };
    if def.silhouette_turns() {
        standing.turned(Oriented::of(def, half, facing))
    } else {
        standing
    }
}

/// The same unit colliding as the rectangle around its polygon, turned as it lies.
fn boxed(unit: &Body) -> Body {
    let lies = unit.oriented.expect("a Silhouette that turns");
    unit.turned(Oriented::facing(lies.half, lies.facing))
}

/// `systems/units.md > Unit > Silhouette`: Assault Bikes collide as their trapezoids, 72 long, 24 wide at the nose and
/// 36 at the rear, each one's half width `15 − x / 12` at `x` along it from its centre. Head on, two meet where their
/// noses do, 36 + 36 apart. 27 su apart sideways, between the noses' 24 and the rears' 36, their boxes would meet
/// nose to nose there too, but the trapezoids pass on: facing each other `d` apart, the half widths of the two across
/// from each other sum to `30 − d / 12` wherever they overlap, so they meet when that is the 27 between them, at
/// `d = 12 × (30 − 27) = 36`, their slanted sides along one line. Side by side, facing the same way, they touch at
/// the rears' width, 36 apart.
#[test]
fn two_bikes_nose_to_nose_meet_where_their_noses_do_and_side_by_side_at_their_rears_width() {
    let bike = |pos: Vec2, facing: f32| unit(1, ObjectKind::AssaultBike, pos, facing);
    let east = bike(v(500.0, 500.0), 0.0);
    // The other drives west 200 su, from 100 su beyond where they touch.
    let meets = |s: f32, touch: f32, boxes: bool| {
        let west = bike(v(500.0 + touch + 100.0, 500.0 + s), math::PI);
        let (mover, standing) = if boxes {
            (boxed(&west), boxed(&east))
        } else {
            (west, east)
        };
        let hit = contact(&mover, mover.pos, v(-200.0, 0.0), &standing).expect("they meet");
        assert!((hit.t - 0.5).abs() < 1e-4, "{s} {touch} {boxes}: {hit:?}");
    };
    meets(0.0, 72.0, false);
    meets(27.0, 36.0, false);
    meets(27.0, 72.0, true);
    for (s, overlap) in [(35.0, true), (35.9, true), (36.0, false), (40.0, false)] {
        let beside = bike(v(500.0, 500.0 + s), 0.0);
        assert_eq!(overlaps(&beside, beside.pos, &east), overlap, "{s}");
        assert_eq!(overlaps(&east, east.pos, &beside), overlap, "{s}");
    }
}

/// `systems/units.md > Unit > Silhouette`: a Lancer turned 45° drives west onto a Bike's nose. Its near-ellipse,
/// 84 × 60, reaches farthest west at its vertex 150° round from its front, `(−42 cos 30°, 30 sin 30°)` in its own
/// frame, `(42 cos 30° + 30 sin 30°) / √2 = 36.33` su west of its centre and 15.11 north, so with its centre 10 su
/// south of the Bike's that vertex meets the Bike's 24 su wide nose, 36 su ahead of its centre, 5.11 su north of its
/// middle: 72.33 su apart. Its turned rectangle would have met it with its corner `(42 + 30) / √2 = 50.91` su west of
/// its centre, 86.91 su apart.
#[test]
fn a_lancer_at_an_angle_meets_a_bike_s_nose_with_its_nearest_vertex() {
    let bike = unit(1, ObjectKind::AssaultBike, v(500.0, 500.0), 0.0);
    let lancer = unit(2, ObjectKind::Lancer, v(700.0, 510.0), math::PI / 4.0);
    let reach = (42.0 * 0.866_025_4 + 30.0 * 0.5) * core::f32::consts::FRAC_1_SQRT_2;
    let hit = contact(&lancer, lancer.pos, v(-200.0, 0.0), &bike).expect("it meets the Bike");
    assert!((hit.t - (200.0 - 36.0 - reach) / 200.0).abs() < 1e-4, "{hit:?}");
    let corner = 72.0 * core::f32::consts::FRAC_1_SQRT_2;
    let hit = contact(&boxed(&lancer), lancer.pos, v(-200.0, 0.0), &bike).expect("its rectangle meets the Bike");
    assert!((hit.t - (200.0 - 36.0 - corner) / 200.0).abs() < 1e-4, "{hit:?}");
}

/// `systems/units.md > Unit > Silhouette`: a Bike driving east past a unit 26 su to its side meets it with its slanted
/// side, `y = 15 − x / 12` from its centre. A 24 su square box there, its near edge 14 su from the Bike's line, is met
/// where the Bike's half width is 14, `x = 12`: its corner 12 su ahead of the Bike's centre, its centre 24 (the 36 su
/// wide box would have met it with its nose, 36 + 12 = 48 ahead). A Peacekeeper there, round, its circle of radius
/// 13.5 (`systems/units.md > Infantry by faction`), is met where its centre is 13.5 from that side's line,
/// `(x + 132) / √145` from it: at `x = 13.5 √145 − 132 = 30.56`.
#[test]
fn a_bike_sweeps_a_rectangle_and_a_circle_with_its_slanted_side() {
    let bike = unit(1, ObjectKind::AssaultBike, v(400.0, 500.0), 0.0);
    let square = body(2, v(600.0, 526.0), 12.0, false);
    let hit = contact(&bike, bike.pos, v(200.0, 0.0), &square).expect("it meets the square");
    assert!((hit.t - (200.0 - 24.0) / 200.0).abs() < 1e-4, "{hit:?}");
    let hit = contact(&boxed(&bike), bike.pos, v(200.0, 0.0), &square).expect("its box meets it");
    assert!((hit.t - (200.0 - 48.0) / 200.0).abs() < 1e-4, "{hit:?}");
    let peacekeeper = unit(2, ObjectKind::Peacekeeper, v(600.0, 526.0), 0.0);
    assert_eq!(peacekeeper.radius, Some(13.5), "a round Silhouette");
    assert_eq!(
        peacekeeper.shape_at(peacekeeper.pos),
        Shape::circle(v(600.0, 526.0), 13.5)
    );
    let hit = contact(&bike, bike.pos, v(200.0, 0.0), &peacekeeper).expect("it meets the Peacekeeper");
    let ahead = 13.5 * 145.0_f32.sqrt() - 132.0;
    assert!((hit.t - (200.0 - ahead) / 200.0).abs() < 1e-4, "{hit:?}");
}

/// `factions/colonists/units/drone.md > Silhouette`: a Drone meets a wall with its diamond, not the box around it.
/// Facing east, its corners 25.46 su from its centre along the axes, it stands 20 su west and 20 south of a Mountain
/// tile's corner: the box around its diamond covers that corner, the diamond doesn't (`|x| + |y| = 40` there), so it
/// is on free tiles, as invariant I2 reads them, and its sweep there from 64 su west is clear. Sent on east, its
/// diamond's side meets the corner where it is 25.46 − 20 su ahead of its centre, 20 su on from where the box would
/// have.
#[test]
fn a_drone_meets_a_wall_with_its_diamond_not_the_box_around_it() {
    // The Mountain tile (6, 1): x 384 to 448, y 64 to 128, its south-west corner (384, 128).
    let mut rows = vec![".".repeat(12); 6];
    rows[1].replace_range(6..7, "M");
    let map = crate::map::Map::from_ascii(&rows.join("\n")).unwrap();
    let grid = crate::nav::NavGrid::build(
        &map,
        crate::nav::NavClass::Ground,
        1,
        &[],
        crate::nav::NavRules::default(),
    );
    let at = v(364.0, 148.0);
    let drone = unit(1, ObjectKind::Drone, at, 0.0);
    let corner = Footprint::diamond_half(36.0);
    assert_eq!(drone.half, Vec2::splat(corner), "the box around its diamond");
    let wall = Shape::tiles(crate::nav::TileRect::new(crate::units::TilePos::new(6, 1), 1, 1));
    assert!(
        Shape::rect(at, drone.half).overlaps(&wall),
        "the box around it covers the corner"
    );
    assert!(
        super::super::collide::on_free_tiles(&grid, &drone, at),
        "its diamond is clear"
    );
    assert!(
        !super::super::collide::on_free_tiles(&grid, &boxed(&drone), at),
        "the box isn't"
    );
    let from = v(300.0, 148.0);
    let shape = drone.shape_at(from);
    assert_eq!(shape.tile_contact(at - from, &grid), None, "clear on its way");
    assert!(
        !crate::nav::los(&grid, drone.half, from, at),
        "the box would meet the tile"
    );
    let met = shape
        .tile_contact(v(120.0, 0.0), &grid)
        .expect("it meets the corner going on");
    assert!((from.x + 120.0 * met - (384.0 - (corner - 20.0))).abs() < 1e-3, "{met}");
}
