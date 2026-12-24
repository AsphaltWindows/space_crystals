//! Unit tests of the polygon shape (`systems/units.md > Unit > Silhouette`): a polygon on a rectangle's corners
//! answers every query as the rectangle does, at any facing; the trapezoid's and the near-ellipse's own measures.

use super::*;
use crate::defs::test_defs::TestDef;
use crate::nav::{Nav, NavClass, NavRules};

/// A rectangle 56 su long and 32 wide: its corners in its own frame, counter-clockwise from its rear right.
static BOX: [Vec2; 4] = [
    Vec2::new(-28.0, -16.0),
    Vec2::new(28.0, -16.0),
    Vec2::new(28.0, 16.0),
    Vec2::new(-28.0, 16.0),
];

/// Four facings, radians: along the map's `x`, and three turned.
const FACINGS: [f32; 4] = [0.0, 0.6, 2.0, -2.5];

/// The polygon on [`BOX`] and the oriented rectangle it is, around `centre`, facing `facing`.
fn twins(centre: Vec2, facing: f32) -> (Shape, Shape) {
    let axis = math::facing_vector(facing);
    (
        Shape::polygon(centre, &BOX, axis),
        Shape::oriented(centre, Vec2::new(28.0, 16.0), axis),
    )
}

/// Within 1e-3 su: the twins' arithmetic differs by its roundings alone.
fn same(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

fn same_v(a: Vec2, b: Vec2) -> bool {
    same(a.x, b.x) && same(a.y, b.y)
}

fn same_sweep(a: Option<(f32, Vec2)>, b: Option<(f32, Vec2)>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some((t, n)), Some((s, m))) => same(t, s) && same_v(n, m),
        _ => false,
    }
}

/// The shapes the twins meet around `at`, each with what the rectangle meets in its place: an axis-aligned rectangle,
/// a circle, and another polygon on [`BOX`] beside the rectangle it is.
fn others(at: Vec2) -> [(Shape, Shape); 3] {
    let (rect, circle) = (Shape::rect(at, Vec2::new(20.0, 12.0)), Shape::circle(at, 15.0));
    let (polygon, rectangle) = twins(at, 1.1);
    [(rect, rect), (circle, circle), (polygon, rectangle)]
}

/// `Shape::overlaps`, `Shape::gap`, `Shape::nearest_to` and `Shape::sweep`: a polygon on a rectangle's corners meets a
/// rectangle, a circle and another polygon as the rectangle does, at each facing, from both sides, the other at 16
/// bearings round it, overlapping, near and apart, moving toward it and past it.
#[test]
fn a_polygon_on_a_rectangles_corners_meets_shapes_as_the_rectangle() {
    let centre = Vec2::new(500.0, 500.0);
    for facing in FACINGS {
        let (polygon, rectangle) = twins(centre, facing);
        for step in 0..16 {
            for reach in [20.0, 45.0, 70.0] {
                let at = centre + math::facing_vector(step as f32 * 0.41) * reach;
                for (theirs, in_place) in others(at) {
                    let case = format!("facing {facing}, at {at}: {theirs:?}");
                    assert_eq!(polygon.overlaps(&theirs), rectangle.overlaps(&in_place), "{case}");
                    assert_eq!(theirs.overlaps(&polygon), in_place.overlaps(&rectangle), "{case}");
                    assert!(same(polygon.gap(&theirs), rectangle.gap(&in_place)), "{case}");
                    assert!(same(theirs.gap(&polygon), in_place.gap(&rectangle)), "{case}");
                    assert!(
                        same_v(polygon.nearest_to(&theirs), rectangle.nearest_to(&in_place)),
                        "{case}"
                    );
                    assert!(
                        same_v(theirs.nearest_to(&polygon), in_place.nearest_to(&rectangle)),
                        "{case}"
                    );
                    let toward = at - centre;
                    for d in [toward * 1.5, toward.perp() * 0.8 + toward * 0.5] {
                        let (mine, its) = (polygon.sweep(d, &theirs), rectangle.sweep(d, &in_place));
                        assert!(same_sweep(mine, its), "{case}, moving {d}: {mine:?} {its:?}");
                        let (mine, its) = (theirs.sweep(d, &polygon), in_place.sweep(d, &rectangle));
                        assert!(same_sweep(mine, its), "{case}, it moving {d}: {mine:?} {its:?}");
                    }
                }
            }
        }
    }
}

/// `Shape::covers`, `Shape::distance_to`, `Shape::nearest_point`, `Shape::extent_toward` and the box round it: a
/// polygon on a rectangle's corners answers as the rectangle for each point of a grid 4 su apart round it, at each
/// facing. Facing along the map's `x`, the grid's points fall on its edges, which it covers half-open as the rectangle
/// does: 56 / 4 columns of 32 / 4 points.
#[test]
fn a_polygon_on_a_rectangles_corners_covers_and_measures_points_as_the_rectangle() {
    let centre = Vec2::new(500.0, 500.0);
    for facing in FACINGS {
        let (polygon, rectangle) = twins(centre, facing);
        let (bounds, its_bounds) = (polygon.bounds(), rectangle.bounds());
        assert!(
            same_v(bounds.0, its_bounds.0) && same_v(bounds.1, its_bounds.1),
            "facing {facing}"
        );
        assert!(same_v(polygon.bound_half(), rectangle.bound_half()), "facing {facing}");
        let mut covered = 0;
        for x in -12..=12 {
            for y in -12..=12 {
                let point = centre + Vec2::new(x as f32, y as f32) * 4.0;
                let case = format!("facing {facing}, {point}");
                assert_eq!(polygon.covers(point), rectangle.covers(point), "{case}");
                covered += usize::from(polygon.covers(point));
                assert!(same(polygon.distance_to(point), rectangle.distance_to(point)), "{case}");
                assert!(
                    same_v(polygon.nearest_point(point), rectangle.nearest_point(point)),
                    "{case}"
                );
                assert!(
                    same(polygon.extent_toward(point), rectangle.extent_toward(point)),
                    "{case}"
                );
            }
        }
        if facing == 0.0 {
            assert_eq!(covered, (56 / 4) * (32 / 4));
        }
    }
}

/// `Shape::clear_on` and `Shape::tile_contact`: a polygon on a rectangle's corners meets the solid tiles and the map's
/// edge as the rectangle does, at each facing, from places clear of them and beside them, moving each way.
#[test]
fn a_polygon_on_a_rectangles_corners_meets_the_tiles_as_the_rectangle() {
    let map = Map::from_ascii("....\n.M..\n....\n....").unwrap();
    let nav = Nav::build(&map, &[], &[(NavClass::Ground, 1)], NavRules::default());
    let grid = nav.grid(NavClass::Ground, 1).unwrap();
    let moves = [
        Vec2::new(30.0, 30.0),
        Vec2::new(-40.0, 10.0),
        Vec2::new(5.0, -60.0),
        Vec2::new(-20.0, 50.0),
    ];
    for facing in FACINGS {
        for at in [
            Vec2::new(40.0, 40.0),
            Vec2::new(150.0, 60.0),
            Vec2::new(96.0, 170.0),
            Vec2::new(200.0, 200.0),
        ] {
            let (polygon, rectangle) = twins(at, facing);
            assert_eq!(
                polygon.clear_on(grid),
                rectangle.clear_on(grid),
                "facing {facing}, at {at}"
            );
            for d in moves {
                let (mine, its) = (polygon.tile_contact(d, grid), rectangle.tile_contact(d, grid));
                let agree = match (mine, its) {
                    (None, None) => true,
                    (Some(t), Some(s)) => same(t, s),
                    _ => false,
                };
                assert!(agree, "facing {facing}, at {at}, moving {d}: {mine:?} {its:?}");
            }
        }
    }
    // From 40, 40 it is clear at every facing: its corners are 32.2 su from its centre (the half diagonal, √(28² +
    // 16²)), the map's edges 40 away and the tile's corner 33.9 (24 √2).
    assert!(
        FACINGS
            .iter()
            .all(|&facing| twins(Vec2::new(40.0, 40.0), facing).0.clear_on(grid))
    );
}

/// The trapezoid Silhouette ([`Footprint::trapezoid`]) 72 su long, 24 wide at its front and 36 at its rear, on a
/// unit's def (`systems/units.md > Unit > Silhouette`): its def's box is 72 by 36 and turns with it. At every facing
/// its area is its length by its mean width, 72 × (24 + 36) / 2 = 2160 su², and its box centred on its centre. Its
/// side runs from its rear corner, 18 su off its axis, to its front corner, 12 off: half a su inside its box's front
/// corner, at 35.5 along and 17.5 across, it is 18 − 6 × 71.5 / 72 = 12.04 su wide, so it doesn't cover that point,
/// which its box does; at 11.9 across it does.
#[test]
fn a_trapezoid_is_narrower_at_its_front_than_its_box() {
    let mut def = ObjectKind::AssaultBike.def().clone();
    def.footprint = Footprint::trapezoid(72.0, 24.0, 36.0);
    let _def = TestDef::set(def);
    let def = ObjectKind::AssaultBike.def();
    assert_eq!(def.silhouette(), Some(Vec2::new(72.0, 36.0)));
    assert_eq!(def.half_extents(), Some(Vec2::new(36.0, 18.0)));
    assert!(def.silhouette_turns());
    let centre = Vec2::new(500.0, 500.0);
    for facing in FACINGS {
        let trapezoid = Shape::silhouette(ObjectKind::AssaultBike, centre, facing);
        let case = format!("facing {facing}");
        assert!(near(trapezoid.area(), 2160.0), "{case}: {}", trapezoid.area());
        let (u, v) = (math::facing_vector(facing), math::facing_vector(facing).perp());
        let box_round = Shape::oriented(centre, Vec2::new(36.0, 18.0), u);
        let past_corner = centre + u * 35.5 + v * 17.5;
        assert!(
            box_round.covers(past_corner) && !trapezoid.covers(past_corner),
            "{case}"
        );
        assert!(trapezoid.covers(centre + u * 35.5 + v * 11.9), "{case}");
        assert!(!trapezoid.covers(centre - u * 35.5 - v * 18.5), "{case}: past its rear");
        assert!(
            trapezoid.covers(centre - u * 35.5 - v * 17.9),
            "{case}: inside its rear corner"
        );
    }
    let (lo, hi) = Shape::silhouette(ObjectKind::AssaultBike, centre, 0.0).bounds();
    assert_eq!(
        (lo, hi),
        (centre - Vec2::new(36.0, 18.0), centre + Vec2::new(36.0, 18.0))
    );
}

/// The near-ellipse Silhouette ([`Footprint::oval`]) 84 su long and 64 wide (`systems/units.md > Unit > Silhouette`):
/// two of its vertices lie on each of its axes, so at every facing its edge is 42 su from its centre along its facing
/// and 32 across it, 84 long and 64 wide. Its area is the 24-gon's inscribed in the ellipse, 12 sin 15° × 42 × 32 =
/// 4174.2 su², 1.1% short of the ellipse's, π × 42 × 32 = 4222.3.
#[test]
fn a_near_ellipse_is_as_long_and_as_wide_as_its_ellipse() {
    static OVAL: Footprint = Footprint::oval(84.0, 64.0);
    let Footprint::Oval { outline, .. } = &OVAL else {
        unreachable!("an oval");
    };
    for on_axis in [
        Vec2::new(42.0, 0.0),
        Vec2::new(0.0, 32.0),
        Vec2::new(-42.0, 0.0),
        Vec2::new(0.0, -32.0),
    ] {
        assert!(outline.contains(&on_axis), "{on_axis}");
    }
    let centre = Vec2::new(500.0, 500.0);
    for facing in FACINGS {
        let (u, v) = (math::facing_vector(facing), math::facing_vector(facing).perp());
        let oval = Shape::polygon(centre, outline, u);
        let case = format!("facing {facing}");
        let extent = |d: Vec2| oval.extent_toward(centre + d * 100.0);
        assert!(
            near(extent(u) + extent(-u), 84.0),
            "{case}: {} long",
            extent(u) + extent(-u)
        );
        assert!(
            near(extent(v) + extent(-v), 64.0),
            "{case}: {} wide",
            extent(v) + extent(-v)
        );
        let polygon = 12.0 * math::sin(math::degrees_to_radians(15.0)) * 42.0 * 32.0;
        let ellipse = math::PI * 42.0 * 32.0;
        assert!((oval.area() - polygon).abs() < 1e-2, "{case}: {}", oval.area());
        assert!((ellipse - oval.area()) / ellipse < 0.02, "{case}");
    }
}

/// Two Bikes touching, one's front left corner on the other's slanted right side, as the movement step left them: they
/// overlap the same whichever way the test is asked ([`Shape::overlaps`] measures from the shape with the lesser
/// centre).
#[test]
fn touching_polygons_overlap_the_same_whichever_asks() {
    let kind = crate::defs::ObjectKind::AssaultBike;
    let a = Shape::silhouette(kind, Vec2::new(976.8909, 141.3066), -2.720_805_2);
    let b = Shape::silhouette(kind, Vec2::new(926.0, 160.0), -1.570_796_4);
    assert_eq!(a.overlaps(&b), b.overlaps(&a));
}
