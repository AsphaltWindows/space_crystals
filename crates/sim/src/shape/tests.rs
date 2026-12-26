//! Unit tests of the shapes: the axis-aligned rectangles of the square Silhouettes and the footprints, and the
//! oriented Silhouettes, in rotated pairs touching, corner to edge and edge to edge.

use super::*;
use crate::defs::Footprint;
use crate::units::{TilePos, gu};

mod polygon;

fn unit(kind: ObjectKind, x: f32, y: f32) -> Shape {
    Shape::silhouette(kind, Vec2::new(x, y), 0.0)
}

/// The axis-aligned square box `side` su across centred on `(x, y)`, as a square Silhouette lies.
fn square(side: f32, x: f32, y: f32) -> Shape {
    Shape::rect(Vec2::new(x, y), Vec2::splat(side / 2.0))
}

#[test]
fn the_gap_runs_between_the_nearest_edges() {
    // A 24 su square and a 36 su square, centres 100 su apart: 100 − 12 − 18.
    let (small, big) = (square(24.0, 0.0, 0.0), square(36.0, 100.0, 0.0));
    assert_eq!(small.gap(&big), 70.0);
    assert_eq!(big.gap(&small), 70.0, "the same from both sides");
    // Past each other's corners: 3-4-5 between the corners.
    let diagonal = square(36.0, 30.0 + 30.0, 30.0 + 40.0);
    assert_eq!(small.gap(&diagonal), 50.0);
    // Overlapping on one axis, the other alone counts.
    assert_eq!(small.gap(&square(36.0, 5.0, 50.0)), 20.0);
    // Touching and overlapping shapes have no gap.
    assert_eq!(small.gap(&square(36.0, 30.0, 0.0)), 0.0);
    assert_eq!(small.gap(&square(36.0, 10.0, 3.0)), 0.0);
}

/// A unit attacking a 4x4 structure stops 5 tiles from its wall, not from its centre, and a big
/// attacker's own body doesn't eat into its range. No structure can be attacked yet, so this checks the measure on a
/// 4x4 footprint.
#[test]
fn a_footprint_is_measured_from_its_wall() {
    let big = Shape::footprint(&Placement::new(TilePos::new(10, 10), Footprint::Tiles { w: 4, h: 4 }));
    assert_eq!(big.centre(), Vec2::new(gu(12.0), gu(12.0)));
    assert_eq!(big.bounds(), (Vec2::splat(gu(10.0)), Vec2::splat(gu(14.0))));
    // A Peacekeeper, round, of radius 13.5, whose east edge is 5 tiles west of the west wall.
    let pk = unit(ObjectKind::Peacekeeper, gu(5.0) - 13.5, gu(12.0));
    assert_eq!(pk.gap(&big), gu(5.0));
    assert_eq!(
        big.gap(&pk),
        gu(5.0),
        "and the big shape reaches as far from its own wall"
    );
    // Along the wall the gap stays the same; past its corner it grows.
    assert_eq!(
        unit(ObjectKind::Peacekeeper, gu(5.0) - 13.5, gu(10.5)).gap(&big),
        gu(5.0)
    );
    assert!(unit(ObjectKind::Peacekeeper, gu(5.0) - 13.5, gu(9.0)).gap(&big) > gu(5.0));
    // Melee is a gap of about 0: touching the wall.
    assert_eq!(unit(ObjectKind::Peacekeeper, gu(10.0) - 13.5, gu(11.0)).gap(&big), 0.0);
}

/// A 36 su square box: a point inside it or on its edge is 0 from it, one beyond a side its distance from that side,
/// one beyond a corner its distance from the corner (3-4-5).
#[test]
fn a_point_is_measured_from_the_shapes_edge() {
    let box_36 = square(36.0, 100.0, 100.0);
    assert_eq!(box_36.distance_to(Vec2::new(100.0, 100.0)), 0.0, "inside");
    assert_eq!(box_36.distance_to(Vec2::new(118.0, 90.0)), 0.0, "on its edge");
    assert_eq!(box_36.distance_to(Vec2::new(168.0, 100.0)), 50.0);
    assert_eq!(
        box_36.distance_to(Vec2::new(100.0 - 18.0 - 3.0, 100.0 - 18.0 - 4.0)),
        5.0
    );
}

#[test]
fn an_objects_shape_is_its_footprint_or_its_silhouette() {
    let patch = Placement::new(TilePos::new(2, 3), Footprint::Tiles { w: 1, h: 1 });
    assert_eq!(
        Shape::footprint(&patch).bounds(),
        (Vec2::new(128.0, 192.0), Vec2::new(192.0, 256.0))
    );
    // A Peacekeeper's Silhouette is its circle, 27 su across: the box around it reaches 13.5 su each way.
    let pk = unit(ObjectKind::Peacekeeper, 50.0, 60.0);
    assert_eq!(pk.round(), Some(13.5));
    assert_eq!(pk.bounds(), (Vec2::new(36.5, 46.5), Vec2::new(63.5, 73.5)));
}

/// A 56x40 Silhouette (a Prayer Mobile given that size, for the geometry's numbers) at `centre`, facing `degrees`.
fn prayer_mobile(centre: Vec2, degrees: f32) -> Shape {
    let _size = crate::defs::test_defs::TestDef::set(crate::defs::ObjectDef {
        footprint: Footprint::Silhouette { w: 56.0, h: 40.0 },
        ..ObjectKind::PrayerMobile.def().clone()
    });
    Shape::silhouette(ObjectKind::PrayerMobile, centre, math::degrees_to_radians(degrees))
}

/// Its facing's direction and the direction across it (its Right), for a shape built by [`prayer_mobile`].
fn frame(degrees: f32) -> (Vec2, Vec2) {
    let u = math::facing_vector(math::degrees_to_radians(degrees));
    (u, Vec2::new(-u.y, u.x))
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

/// `systems/units.md > UnitCollision > Silhouette Rotation`: only a Silhouette that isn't square turns with the
/// facing, its length along it. A square one (the Observer's, 32 su) is the same box whatever its facing, and a round
/// one (the Peacekeeper's, `systems/units.md > Infantry by faction`) the same circle.
#[test]
fn only_a_silhouette_that_isnt_square_turns_with_the_facing() {
    let at = Vec2::new(500.0, 500.0);
    let observer = Shape::silhouette(ObjectKind::Observer, at, 1.0);
    assert_eq!(observer, Shape::rect(at, Vec2::splat(16.0)), "square: never turned");
    assert!(!ObjectKind::Observer.def().silhouette_turns());
    let pk = Shape::silhouette(ObjectKind::Peacekeeper, at, 1.0);
    assert_eq!(pk, Shape::circle(at, 13.5), "round: the same at every facing");
    assert!(!ObjectKind::Peacekeeper.def().silhouette_turns());
    for kind in [ObjectKind::Seeker, ObjectKind::PrayerMobile, ObjectKind::HandOfHeaven] {
        assert!(kind.def().silhouette_turns(), "{kind:?}");
    }
    // Facing east the Prayer Mobile is wide and flat, facing south tall and narrow; at 45° its box is 67.9 su square.
    assert_eq!(
        prayer_mobile(at, 0.0).bounds(),
        (at - Vec2::new(28.0, 20.0), at + Vec2::new(28.0, 20.0))
    );
    assert_eq!(prayer_mobile(at, 0.0).bound_half(), Vec2::new(28.0, 20.0));
    let south = prayer_mobile(at, 90.0).bound_half();
    assert!(near(south.x, 20.0) && near(south.y, 28.0), "{south}");
    let diagonal = prayer_mobile(at, 45.0).bound_half();
    assert!(near(diagonal.x, 48.0 * core::f32::consts::FRAC_1_SQRT_2) && near(diagonal.x, diagonal.y));
    assert!(near(diagonal.x, 33.941));
}

/// The geometry on rotated pairs, **edge to edge**: two Prayer Mobiles side by side at 30°, their long sides facing
/// each other, are as far apart as their centres across the length less their widths; touching, they have no gap and
/// don't overlap, and a hundredth of a space unit nearer they do.
#[test]
fn two_turned_shapes_edge_to_edge() {
    let at = Vec2::new(500.0, 500.0);
    let (along, across) = frame(30.0);
    let a = prayer_mobile(at, 30.0);
    // 50 su apart across, and 10 su along: the long sides overlap over 46 su of their length, 10 su apart.
    let b = prayer_mobile(at + across * 50.0 + along * 10.0, 30.0);
    assert!(near(a.gap(&b), 10.0), "{}", a.gap(&b));
    assert!(near(b.gap(&a), 10.0), "the same from both sides");
    assert!(!a.overlaps(&b) && !b.overlaps(&a));
    // Touching along the whole side: 40 su apart across.
    let touching = prayer_mobile(at + across * 40.0, 30.0);
    assert!(a.gap(&touching) < 1e-3);
    assert!(
        !a.overlaps(&prayer_mobile(at + across * 40.01, 30.0)),
        "touching is free"
    );
    assert!(a.overlaps(&prayer_mobile(at + across * 39.99, 30.0)));
    assert_eq!(a.gap(&prayer_mobile(at + across * 39.99, 30.0)), 0.0);
    // End to end along the length: 56 su apart.
    assert!(near(a.gap(&prayer_mobile(at + along * 66.0, 30.0)), 10.0));
}

/// The geometry, **corner to edge**: a Prayer Mobile at 45° whose corner points at a 36 su square box's flat side, and
/// such a box whose corner points at the Prayer Mobile's front edge. The gap is the corner's distance to the edge;
/// touching, it is none.
#[test]
fn a_turned_shapes_corner_to_an_edge() {
    let at = Vec2::new(500.0, 500.0);
    let a = prayer_mobile(at, 45.0);
    let (along, across) = frame(45.0);
    // The Prayer Mobile's corner farthest east: its front corner on its left (`along × 28 − across × 20`).
    let corner = at + along * 28.0 - across * 20.0;
    assert!(near(corner.x - at.x, 33.941) && near(corner.y - at.y, 5.657));
    let box_at = |gap: f32| square(36.0, corner.x + gap + 18.0, corner.y);
    assert!(near(a.gap(&box_at(10.0)), 10.0), "{}", a.gap(&box_at(10.0)));
    assert!(near(box_at(10.0).gap(&a), 10.0));
    assert!(a.gap(&box_at(0.0)) < 1e-3, "touching");
    assert!(!a.overlaps(&box_at(0.01)) && a.overlaps(&box_at(-0.01)));
    assert!(!box_at(0.01).overlaps(&a) && box_at(-0.01).overlaps(&a));
    // The box's corner 10 su in front of the middle of the Prayer Mobile's front edge, on its normal.
    let front = at + along * (28.0 + 10.0);
    let box_36 = square(36.0, front.x + 18.0, front.y + 18.0);
    assert!(near(a.gap(&box_36), 10.0), "{}", a.gap(&box_36));
    assert!(near(a.distance_to(front), 10.0));
}

/// Two long shapes crossed like a plus sign overlap although neither has a corner inside the other: the least corner
/// distance alone would see a gap. The separating-axis test sees no axis between them.
#[test]
fn crossed_shapes_overlap_with_no_corner_inside() {
    let at = Vec2::new(500.0, 500.0);
    let half = Vec2::new(32.0, 20.0);
    let a = Shape::oriented(at, half, math::facing_vector(math::degrees_to_radians(30.0)));
    let b = Shape::oriented(at, half, math::facing_vector(math::degrees_to_radians(120.0)));
    assert!(a.corners().all(|c| b.distance_to(c) > 0.0));
    assert!(b.corners().all(|c| a.distance_to(c) > 0.0));
    assert!(a.overlaps(&b) && b.overlaps(&a));
    assert_eq!(a.gap(&b), 0.0);
}

/// A point is measured from a turned shape's edge in the shape's own frame: in front of it, beside it, and off its
/// corner (3-4-5).
#[test]
fn a_point_is_measured_from_a_turned_shapes_edge() {
    let at = Vec2::new(500.0, 500.0);
    let a = prayer_mobile(at, 30.0);
    let (along, across) = frame(30.0);
    assert_eq!(a.distance_to(at + along * 10.0), 0.0, "inside");
    assert!(near(a.distance_to(at + along * 33.0), 5.0), "in front");
    assert!(near(a.distance_to(at - across * 25.0), 5.0), "beside");
    assert!(
        near(a.distance_to(at + along * 31.0 + across * 24.0), 5.0),
        "off the corner"
    );
}

/// Range from a turned target (`systems/combat.md > AttackAttributes > Range Measurement`, edge to edge): a Prayer
/// Mobile facing south is 40 su wide and 56 su long, so a footprint 256 su east of its long side and one 256 su north
/// of its short side are both 4 grid units from it, which they wouldn't be from the box it has facing east.
#[test]
fn a_turned_target_is_measured_from_its_long_side_and_its_short_side() {
    let at = Vec2::new(gu(20.0), gu(20.0));
    let south = Shape::oriented(at, Vec2::new(28.0, 20.0), Vec2::Y);
    let east_of = Shape::rect(Vec2::new(at.x + 20.0 + gu(4.0) + 32.0, at.y), Vec2::splat(32.0));
    let north_of = Shape::rect(Vec2::new(at.x, at.y - 28.0 - gu(4.0) - 32.0), Vec2::splat(32.0));
    assert_eq!(south.gap(&east_of), gu(4.0));
    assert_eq!(south.gap(&north_of), gu(4.0));
    let east = Shape::rect(at, Vec2::new(28.0, 20.0));
    assert_eq!(east.gap(&east_of), gu(4.0) - 8.0);
    assert_eq!(east.gap(&north_of), gu(4.0) + 8.0);
}

/// The sweep of a turned shape (`Shape::sweep`): it meets a standing box where the gap closes, not before; sliding
/// along it, or leaving it, isn't contact; pushing into it meets it at once. A Prayer Mobile facing south (exactly, so
/// that touching is exact) and one at 30°.
#[test]
fn a_turned_shape_sweeps_into_a_box_where_the_gap_closes() {
    let at = Vec2::new(500.0, 500.0);
    let south = Shape::oriented(at, Vec2::new(28.0, 20.0), Vec2::Y);
    let box_36 = |x: f32| square(36.0, at.x + 20.0 + x + 18.0, at.y);
    let (t, n) = south.sweep(Vec2::new(10.0, 0.0), &box_36(5.0)).unwrap();
    assert_eq!(t, 0.5);
    assert_eq!(n.abs(), Vec2::X, "on the box's west face");
    assert_eq!(south.sweep(Vec2::new(4.0, 0.0), &box_36(5.0)), None, "short of it");
    assert_eq!(south.sweep(Vec2::new(0.0, 10.0), &box_36(0.0)), None, "sliding along");
    assert_eq!(south.sweep(Vec2::new(-10.0, 3.0), &box_36(0.0)), None, "leaving");
    assert_eq!(
        south.sweep(Vec2::new(10.0, 0.0), &box_36(0.0)).map(|(t, _)| t),
        Some(0.0),
        "pushing in"
    );
    assert_eq!(south.sweep(Vec2::ZERO, &box_36(0.0)), None, "standing");
    // At 30° its farthest corner east reaches 28 cos 30° + 20 sin 30° = 34.25 su: it meets a 36 su square box 5 su
    // beyond.
    let turned = prayer_mobile(at, 30.0);
    let reach = turned.bound_half().x;
    assert!(near(reach, 34.249));
    let box_36 = square(36.0, at.x + reach + 5.0 + 18.0, at.y);
    let (t, _) = turned.sweep(Vec2::new(10.0, 0.0), &box_36).unwrap();
    assert!(near(t, 0.5), "{t}");
    let met = turned.at(at + Vec2::new(10.0 * t, 0.0));
    assert!(met.gap(&box_36) < 1e-3);
    assert!(!turned.at(at + Vec2::new(10.0 * t - 0.01, 0.0)).overlaps(&box_36));
}

/// A turned Silhouette against the tiles is tested as it lies, not by its bounding box (`Shape::clear_on`,
/// `Shape::tile_contact`): a Prayer Mobile at 45° (facing south-east) whose front edge passes a solid tile's corner is
/// clear of it, though its box (67.9 su square) overlaps the tile, and 6 su further along its facing the corner is
/// inside it. Its move meets the tile where the front edge reaches the corner, and the map's edge where its rear corner
/// does: off the map is solid too.
#[test]
fn a_turned_shape_is_tested_against_the_tiles_as_it_lies() {
    use crate::nav::{Nav, NavClass, NavRules};
    let map = Map::from_ascii("....\n.M..\n....\n....").unwrap();
    let nav = Nav::build(&map, &[], &[(NavClass::Ground, 1)], NavRules::default());
    let grid = nav.grid(NavClass::Ground, 1).unwrap();
    // Tile (1, 1) is x 64..128 and y 64..128; its corner (64, 64) is 33.9 su along the facing from (40, 40), past
    // the front edge at 28.
    let shape = prayer_mobile(Vec2::new(40.0, 40.0), 45.0);
    assert!(
        !nav::box_clear(grid, shape.bound_half(), shape.centre()),
        "its box overlaps the tile"
    );
    assert!(shape.clear_on(grid));
    assert!(!shape.at(Vec2::new(46.0, 46.0)).clear_on(grid));
    // Along its facing the front edge closes the 5.94 su to the corner at 0.525 of an 11.3 su move.
    let t = shape.tile_contact(Vec2::new(8.0, 8.0), grid).unwrap();
    assert!(near(t, (33.941 - 28.0) / 11.314), "{t}");
    // Backing off, its rear corner, at y 6.06, leaves the map at 0.757 of the move.
    let t = shape.tile_contact(Vec2::new(-8.0, -8.0), grid).unwrap();
    assert!(near(t, 6.059 / 8.0), "{t}");
    // Across its facing it meets nothing.
    assert_eq!(shape.tile_contact(Vec2::new(4.0, -4.0), grid), None);
    // A square Silhouette, 36 su, is its box.
    let box_36 = square(36.0, 40.0, 40.0);
    assert!(box_36.clear_on(grid) && nav::box_clear(grid, box_36.bound_half(), box_36.centre()));
    assert!(!box_36.at(Vec2::new(50.0, 50.0)).clear_on(grid));
}

#[test]
fn the_nearest_point_lies_on_the_edge_facing_the_other_shape() {
    // A 2x2 footprint's wall, x from 0 to 128, and a 36 su square box east of it, its centre level with y = 40.
    let wall = Shape::rect(Vec2::splat(64.0), Vec2::splat(64.0));
    let box_36 = square(36.0, 150.0, 40.0);
    // Facing edges along a stretch: its middle.
    assert_eq!(wall.nearest_to(&box_36), Vec2::new(128.0, 40.0));
    // Past the wall's corner, the corner.
    assert_eq!(wall.nearest_to(&square(36.0, 160.0, 170.0)), Vec2::new(128.0, 128.0));
    // The box's own nearest point faces the wall.
    assert_eq!(box_36.nearest_to(&wall), Vec2::new(132.0, 40.0));
    // Overlapping, the point nearest to the other's centre; inside, that centre.
    assert_eq!(wall.nearest_to(&square(36.0, 140.0, 40.0)), Vec2::new(128.0, 40.0));
    assert_eq!(wall.nearest_point(Vec2::new(10.0, 20.0)), Vec2::new(10.0, 20.0));
    // A turned Prayer Mobile's nearest corner, against the wall's edge.
    let turned = Shape::oriented(Vec2::new(180.0, 64.0), Vec2::new(28.0, 20.0), Vec2::new(0.6, 0.8));
    let near = wall.nearest_to(&turned);
    assert!(near.x == 128.0 && (0.0..=128.0).contains(&near.y), "{near}");
    assert!((turned.distance_to(near) - turned.gap(&wall)).abs() < 1e-3);
}

/// `systems/mechanics/damage_by_distance.md > Point-blank`: a 48x32 rectangle's extent from its centre
/// toward a point is half its length straight ahead or behind, half its width straight out of a side, the nearer edge's
/// crossing between, its half diagonal toward a corner; at its centre, half its shorter side.
#[test]
fn the_extent_toward_a_point_runs_from_the_centre_to_the_edge_on_the_line_to_it() {
    let c = Vec2::new(100.0, 100.0);
    let a = Shape::rect(c, Vec2::new(24.0, 16.0));
    assert_eq!(a.extent_toward(c + Vec2::new(100.0, 0.0)), 24.0, "straight ahead");
    assert_eq!(a.extent_toward(c - Vec2::new(80.0, 0.0)), 24.0, "straight behind");
    assert_eq!(
        a.extent_toward(c - Vec2::new(0.0, 50.0)),
        16.0,
        "straight out of a side"
    );
    // At 45°, the line leaves through the long side, 16 su across: 16√2 from the centre.
    let diagonal = a.extent_toward(c + Vec2::new(30.0, 30.0));
    assert!(near(diagonal, 16.0 * std::f32::consts::SQRT_2), "at 45°: {diagonal}");
    let corner = a.extent_toward(c + Vec2::new(72.0, -48.0));
    assert!(
        near(corner, Vec2::new(24.0, 16.0).length()),
        "toward a corner: {corner}"
    );
    assert_eq!(a.extent_toward(c), 16.0, "at its centre");
    // A point on the line inside it is measured the same as one beyond it.
    assert_eq!(a.extent_toward(c + Vec2::new(5.0, 0.0)), 24.0, "a point inside it");
}

/// The same for a turned 56x40 rectangle (the Prayer Mobile's Silhouette facing 30°), measured in its own frame: 28 su
/// along its facing, 20 su across it, 20√2 at 45° between, its half diagonal toward a corner, 20 at its centre. The
/// edge lies on the line at that extent: the shape reaches that point and no farther.
#[test]
fn a_turned_shapes_extent_is_measured_along_its_facing_and_across_it() {
    let at = Vec2::new(500.0, 500.0);
    let a = prayer_mobile(at, 30.0);
    let (along, across) = frame(30.0);
    let corner = Vec2::new(28.0, 20.0).length();
    for (point, expected, what) in [
        (at + along * 100.0, 28.0, "straight ahead"),
        (at - along * 60.0, 28.0, "straight behind"),
        (at + across * 100.0, 20.0, "straight out of its right"),
        (at - across * 40.0, 20.0, "straight out of its left"),
        (at + (along + across) * 50.0, 20.0 * std::f32::consts::SQRT_2, "at 45°"),
        (at + (along * 28.0 - across * 20.0) * 2.0, corner, "toward a corner"),
    ] {
        let extent = a.extent_toward(point);
        assert!(near(extent, expected), "{what}: {extent}, not {expected}");
        let line = (point - at).normalize();
        assert!(a.distance_to(at + line * extent) < 1e-3, "{what}: its edge at {extent}");
        assert!(a.distance_to(at + line * (extent + 1.0)) > 0.5, "{what}: past its edge");
    }
    assert_eq!(a.extent_toward(at), 20.0, "at its centre");
}

/// The radii of the round infantry Silhouettes, a LightInfantry's and a HeavyInfantry's (`systems/units.md > Infantry
/// by faction`).
const LIGHT: f32 = 13.5;
const HEAVY: f32 = 20.5;

/// Within 1e-4: the circles' hand-worked numbers.
fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

fn close_v(a: Vec2, b: Vec2) -> bool {
    close(a.x, b.x) && close(a.y, b.y)
}

/// Whether the unit vector `n` lies along `line`, either way.
fn along_line(n: Vec2, line: Vec2) -> bool {
    close(n.dot(line.normalize()).abs(), 1.0)
}

/// `Shape::sweep`: two circles head-on meet where their centres are the sum of their radii apart, on the line between
/// them, signed as the map's axes are, whichever of the two moves and whichever side it comes from.
#[test]
fn two_circles_head_on_meet_at_the_sum_of_their_radii() {
    let light = Shape::circle(Vec2::new(500.0, 500.0), LIGHT);
    let heavy = Shape::circle(Vec2::new(544.0, 500.0), HEAVY);
    // 44 su apart, 34 at contact: 10 su of a 20 su move.
    assert_eq!(light.sweep(Vec2::new(20.0, 0.0), &heavy), Some((0.5, Vec2::X)));
    assert_eq!(heavy.sweep(Vec2::new(-20.0, 0.0), &light), Some((0.5, Vec2::X)));
    let beyond = light.at(Vec2::new(588.0, 500.0));
    assert_eq!(beyond.sweep(Vec2::new(-20.0, 0.0), &heavy), Some((0.5, Vec2::X)));
}

/// `Shape::sweep`: a circle passing another with its edge only touching it passes; a su nearer, it meets it.
#[test]
fn a_circle_grazing_another_passes_it() {
    let light = Shape::circle(Vec2::new(500.0, 500.0), LIGHT);
    let d = Vec2::new(100.0, 0.0);
    // 34 su apart across the move, the sum of the radii.
    assert_eq!(light.sweep(d, &Shape::circle(Vec2::new(550.0, 534.0), HEAVY)), None);
    // 33 apart: the centres come 34 apart √(34² − 33²) = √67 su short of level, 41.81 su along the move.
    let (t, n) = light.sweep(d, &Shape::circle(Vec2::new(550.0, 533.0), HEAVY)).unwrap();
    assert!(close(t, 0.41815), "{t}");
    assert!(close_v(n, Vec2::new(67.0_f32.sqrt(), 33.0) / 34.0), "{n}");
}

/// `Shape::sweep`: a circle meets a rectangle's corner where the corner comes its radius from its centre, on the line
/// between them, and the rectangle moving back meets it the same.
#[test]
fn a_circle_meets_a_corner_on_the_line_to_its_centre() {
    // A 36 su square whose corner nearest the circle is (568, 568).
    let square = Shape::rect(Vec2::new(586.0, 586.0), Vec2::splat(18.0));
    let heavy = Shape::circle(Vec2::new(568.0, 568.0) - Vec2::new(13.5, 60.0), HEAVY);
    // Halfway, the corner is (4.5, 20) from its centre: 20.5 su.
    let d = Vec2::new(18.0, 80.0);
    let normal = Vec2::new(9.0, 40.0) / 41.0;
    let (t, n) = heavy.sweep(d, &square).unwrap();
    assert!(close(t, 0.5) && close_v(n, normal), "{t} {n}");
    let (t, n) = square.sweep(-d, &heavy).unwrap();
    assert!(close(t, 0.5) && close_v(n, normal), "{t} {n}");
}

/// `Shape::clear_on` and `Shape::tile_contact`: the blocked tiles test a circle as it lies, past its bounding square.
/// Tile (1, 1) is x 64..128 and y 64..128, and off the map is solid too.
#[test]
fn a_circle_is_tested_against_the_tiles_as_it_lies() {
    use crate::nav::{Nav, NavClass, NavRules};
    let map = Map::from_ascii("....\n.M..\n....\n....").unwrap();
    let nav = Nav::build(&map, &[], &[(NavClass::Ground, 1)], NavRules::default());
    let grid = nav.grid(NavClass::Ground, 1).unwrap();
    // The tile's corner (64, 64) is √(20² + 8.5²) = 21.7 su from its centre, though its square overlaps the tile; 4 su
    // on, it is 20.5 su away.
    let heavy = Shape::circle(Vec2::new(44.0, 55.5), HEAVY);
    assert!(
        !nav::box_clear(grid, heavy.bound_half(), heavy.centre()),
        "its square overlaps the tile"
    );
    assert!(heavy.clear_on(grid));
    assert_eq!(heavy.tile_contact(Vec2::new(0.0, 8.0), grid), Some(0.5));
    assert!(!heavy.at(Vec2::new(44.0, 60.0)).clear_on(grid));
    // Its edge meets the tile's face 20.5 su on, and the map's edge 16.5 su back.
    let light = Shape::circle(Vec2::new(30.0, 96.0), LIGHT);
    assert!(light.clear_on(grid));
    assert_eq!(light.tile_contact(Vec2::new(41.0, 0.0), grid), Some(0.5));
    assert_eq!(light.tile_contact(Vec2::new(-33.0, 0.0), grid), Some(0.5));
}

/// `docs/movement.md > 3`: touching is free for a circle, against a circle, a rectangle's face or its corner: they
/// don't overlap and the gap is 0, either way round. Sliding along or leaving isn't contact; moving in meets at 0.
#[test]
fn a_circle_touching_another_shape_is_free() {
    let light = Shape::circle(Vec2::new(500.0, 500.0), LIGHT);
    let heavy = Shape::circle(Vec2::new(534.0, 500.0), HEAVY);
    // Its face at x 513.5, its corner (513.5, 482).
    let square = Shape::rect(Vec2::new(531.5, 500.0), Vec2::splat(18.0));
    // 5 su from the corner, (−3, −4) off it.
    let small = Shape::circle(Vec2::new(510.5, 478.0), 5.0);
    for (a, b, what) in [
        (light, heavy, "two circles"),
        (light, square, "a face"),
        (small, square, "a corner"),
    ] {
        for (a, b) in [(a, b), (b, a)] {
            assert!(!a.overlaps(&b), "{what}");
            assert_eq!(a.gap(&b), 0.0, "{what}");
        }
    }
    let t = |d: Vec2, other: &Shape| light.sweep(d, other).map(|(t, _)| t);
    assert_eq!(t(Vec2::new(0.0, 10.0), &heavy), None, "sliding along a circle");
    assert_eq!(t(Vec2::new(-10.0, 0.0), &heavy), None, "leaving a circle");
    assert_eq!(t(Vec2::new(10.0, 0.0), &heavy), Some(0.0), "moving into a circle");
    assert_eq!(t(Vec2::new(0.0, 10.0), &square), None, "sliding along a face");
    assert_eq!(t(Vec2::new(10.0, 0.0), &square), Some(0.0), "moving into a face");
}

/// `systems/combat.md > AttackAttributes > Range Measurement` and `systems/controls/command_behaviors.md >
/// Proximity`, with a circle: the gap to a rectangle and to a circle, either way round, the distance to a point, a
/// Range either way, what it covers and the nearest points.
#[test]
fn a_circle_measures_from_its_edge() {
    let at = Vec2::new(500.0, 500.0);
    let light = Shape::circle(at, LIGHT);
    // x 582..618, y 482..518.
    let square = Shape::rect(Vec2::new(600.0, 500.0), Vec2::splat(18.0));
    let heavy = Shape::circle(Vec2::new(500.0, 600.0), HEAVY);
    assert_eq!(light.bounds(), (Vec2::splat(486.5), Vec2::splat(513.5)));
    // 582 − 500 − 13.5, and 100 − 13.5 − 20.5.
    assert_eq!((light.gap(&square), square.gap(&light)), (68.5, 68.5));
    assert_eq!((light.gap(&heavy), heavy.gap(&light)), (66.0, 66.0));
    // A point (30, 40) off: 50 su less its radius; inside it, 0.
    assert_eq!(light.distance_to(at + Vec2::new(30.0, 40.0)), 36.5);
    assert_eq!(light.distance_to(at + Vec2::new(5.0, 0.0)), 0.0);
    // From the attacker's centre to the target's edge, whatever the attacker's own size.
    assert_eq!(light.range_to(&square), 82.0);
    assert_eq!(square.range_to(&light), 86.5);
    assert_eq!(light.range_to(&heavy), 79.5);
    assert_eq!(heavy.range_to(&light), 86.5);
    // What is nearer its centre than its radius, its edge left out.
    assert!(light.covers(at) && light.covers(at + Vec2::new(8.0, 6.0)));
    assert!(!light.covers(at + Vec2::new(LIGHT, 0.0)) && !light.covers(at + Vec2::new(12.0, 9.0)));
    // Its point nearest a point outside it lies on the line to it, its radius out; inside, the point itself.
    assert!(close_v(
        light.nearest_point(at + Vec2::new(30.0, 40.0)) - at,
        Vec2::new(8.1, 10.8)
    ));
    assert_eq!(light.nearest_point(at + Vec2::new(5.0, 0.0)), at + Vec2::new(5.0, 0.0));
    for (nearest, expected) in [
        (light.nearest_to(&square), Vec2::new(513.5, 500.0)),
        (square.nearest_to(&light), Vec2::new(582.0, 500.0)),
        (light.nearest_to(&heavy), Vec2::new(500.0, 513.5)),
        (heavy.nearest_to(&light), Vec2::new(500.0, 579.5)),
    ] {
        assert!(close_v(nearest - at, expected - at), "{nearest}, not {expected}");
    }
}

/// A circle has no corners, and asking for them is a bug.
#[test]
#[should_panic(expected = "a circle has no corners")]
fn a_circle_has_no_corners() {
    let _ = Shape::circle(Vec2::new(500.0, 500.0), LIGHT).corners();
}

/// A scene turned about a circle, by the angles of a 3-4-5 triangle, meets and measures the same: a light circle, a
/// turned rectangle's face and a turned square's corner, each by its gap, and by when and on which line the circle
/// moving toward it meets it.
#[test]
fn a_scene_turned_about_a_circle_changes_nothing() {
    let at = Vec2::new(100.0, 100.0);
    let heavy = Shape::circle(at, HEAVY);
    // The other shape's centre off `at` and its half extents (none: a light circle), the circle's move, and the gap,
    // the part of the move and the line they meet on, unturned. The corner (13.5, 60) is 61.5 su off.
    let scene = [
        (Vec2::new(50.0, 0.0), None, Vec2::new(20.0, 0.0), 16.0, 0.8, Vec2::X),
        (
            Vec2::new(0.0, 70.0),
            Some(Vec2::new(28.0, 20.0)),
            Vec2::new(0.0, 59.0),
            29.5,
            0.5,
            Vec2::Y,
        ),
        (
            Vec2::new(31.5, 78.0),
            Some(Vec2::splat(18.0)),
            Vec2::new(18.0, 80.0),
            41.0,
            0.5,
            Vec2::new(9.0, 40.0),
        ),
    ];
    for turn in [(1.0, 0.0), (0.6, 0.8), (-0.8, 0.6), (-0.6, -0.8), (0.8, -0.6)].map(Vec2::from) {
        for (off, half, d, gap, t, line) in scene {
            let centre = at + turn.rotate(off);
            let other = half.map_or(Shape::circle(centre, LIGHT), |half| Shape::oriented(centre, half, turn));
            assert!(!heavy.overlaps(&other) && close(heavy.gap(&other), gap), "{turn} {off}");
            let (met, n) = heavy.sweep(turn.rotate(d), &other).unwrap();
            assert!(
                close(met, t) && along_line(n, turn.rotate(line)),
                "{turn} {off}: {met} {n}"
            );
        }
    }
}

/// `systems/units.md > UnitCollision > Silhouette Rotation`: a circle is the same shape at every facing. Whichever
/// way a point or another circle lies from it, it measures, reaches and meets the same.
#[test]
fn a_circle_is_the_same_at_every_facing() {
    let at = Vec2::new(40.0, 40.0);
    let light = Shape::circle(at, LIGHT);
    assert_eq!(light.bound_half(), Vec2::splat(LIGHT));
    assert_eq!(light.extent_toward(at), LIGHT, "at its centre");
    for degrees in (0..24).map(|i| i as f32 * 15.0) {
        let way = math::facing_vector(math::degrees_to_radians(degrees));
        assert_eq!(light.radius(way), LIGHT);
        let point = at + way * 50.0;
        assert_eq!(light.extent_toward(point), LIGHT, "{degrees}°");
        assert!(close(light.distance_to(point), 50.0 - LIGHT), "{degrees}°");
        assert!(close_v(light.nearest_point(point), at + way * LIGHT), "{degrees}°");
        // Another light circle just apart, just overlapping, and coming in from 60 su off.
        let other = |gap: f32| Shape::circle(at + way * (2.0 * LIGHT + gap), LIGHT);
        assert!(
            !light.overlaps(&other(0.01)) && close(light.gap(&other(0.01)), 0.01),
            "{degrees}°"
        );
        assert!(
            light.overlaps(&other(-0.01)) && light.gap(&other(-0.01)) == 0.0,
            "{degrees}°"
        );
        let (t, n) = other(33.0).sweep(way * -40.0, &light).unwrap();
        assert!(close(t, 33.0 / 40.0) && along_line(n, way), "{degrees}°: {t} {n}");
    }
}

/// `systems/combat.md > Range Measurement`, Firing: a ray meets each kind of shape where it first enters it, from
/// inside it at once, and misses one it passes beside; the line between centres meets a round target where the
/// nearest point is, and a long one seen at an angle farther than its nearest corner.
#[test]
fn a_ray_meets_a_shape_where_it_first_enters_it() {
    // A circle of radius 10, 100 su east: entered at 90, head on; a ray 6 su off its centre line at 100 − 8.
    let circle = Shape::circle(Vec2::new(100.0, 0.0), 10.0);
    assert!(close(circle.ray_entry(Vec2::ZERO, Vec2::X).unwrap(), 90.0));
    assert!(close(
        circle.ray_entry(Vec2::new(0.0, 6.0), Vec2::X * 5.0).unwrap(),
        92.0
    ));
    assert_eq!(circle.ray_entry(Vec2::ZERO, Vec2::Y), None, "beside it");
    assert_eq!(circle.ray_entry(Vec2::ZERO, -Vec2::X), None, "behind the ray");
    assert_eq!(
        circle.ray_entry(Vec2::new(100.0, 4.0), Vec2::Y),
        Some(0.0),
        "from inside"
    );
    // A 40 su square: its near face; a ray at 45° that crosses its corner region enters on the face it meets first.
    let square = square(40.0, 100.0, 0.0);
    assert!(close(square.ray_entry(Vec2::ZERO, Vec2::X).unwrap(), 80.0));
    assert!(close(
        square.ray_entry(Vec2::new(70.0, -40.0), Vec2::ONE).unwrap(),
        20.0 * 2f32.sqrt()
    ));
    assert_eq!(square.ray_entry(Vec2::ZERO, Vec2::new(1.0, 1.0)), None);
    // The same square turned 90° as an oriented rectangle, and a polygon on its corners, enter alike.
    let turned = Shape::oriented(Vec2::new(100.0, 0.0), Vec2::splat(20.0), Vec2::Y);
    assert!(close(turned.ray_entry(Vec2::ZERO, Vec2::X).unwrap(), 80.0));
    static CORNERS: [Vec2; 4] = [
        Vec2::new(-20.0, -20.0),
        Vec2::new(20.0, -20.0),
        Vec2::new(20.0, 20.0),
        Vec2::new(-20.0, 20.0),
    ];
    let polygon = Shape::polygon(Vec2::new(100.0, 0.0), &CORNERS, math::facing_vector(0.6));
    let (ray_from, ray) = (Vec2::new(10.0, 30.0), Vec2::new(1.0, -0.3));
    let as_rect = Shape::oriented(Vec2::new(100.0, 0.0), Vec2::splat(20.0), math::facing_vector(0.6));
    assert!(close(
        polygon.ray_entry(ray_from, ray).unwrap(),
        as_rect.ray_entry(ray_from, ray).unwrap()
    ));
    assert_eq!(polygon.ray_entry(ray_from, -ray), None);
}

/// `systems/combat.md > Range Measurement`, Firing: from an attacker's centre along the line to a target's centre,
/// the same as the nearest point for a round target and head on, farther for a long target seen at an angle.
#[test]
fn the_line_between_centres_meets_a_long_target_farther_than_its_nearest_corner() {
    let attacker = Shape::circle(Vec2::ZERO, 8.0);
    let round = Shape::circle(Vec2::new(300.0, 400.0), 20.0);
    assert!(close(attacker.line_range_to(&round), attacker.range_to(&round)));
    assert!(close(attacker.line_range_to(&round), 480.0));
    // A building 192 su long and 64 deep, 500 su east: head on, the same.
    let building = Shape::rect(Vec2::new(500.0, 0.0), Vec2::new(32.0, 96.0));
    assert!(close(attacker.line_range_to(&building), 468.0));
    // Seen from up its long side's line, the line to its centre enters its end farther in than its nearest corner.
    let from = Shape::circle(Vec2::new(100.0, 300.0), 8.0);
    let (line, nearest) = (from.line_range_to(&building), from.range_to(&building));
    assert!(line > nearest + 1.0, "{line} {nearest}");
    // Inside it, 0.
    assert_eq!(Shape::circle(Vec2::new(500.0, 10.0), 8.0).line_range_to(&building), 0.0);
}
