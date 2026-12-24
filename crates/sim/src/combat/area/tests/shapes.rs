//! Unit tests of the blast's overlap with each shape as it lies ([`covered`], `systems/combat.md > AoEDamage`): a
//! turned rectangle, a circle and a polygon, exactly, as an axis-aligned rectangle.

use super::*;
use crate::augmentation::{LineLevels, Research};
use crate::defs::Footprint;
use crate::units::SU_PER_GU;

/// A rectangle 56 su long and 32 wide: its corners in its own frame, counter-clockwise from its rear right.
static BOX: [Vec2; 4] = [
    Vec2::new(-28.0, -16.0),
    Vec2::new(28.0, -16.0),
    Vec2::new(28.0, 16.0),
    Vec2::new(-28.0, 16.0),
];

/// Four facings, radians: along the map's `x`, and three turned.
const FACINGS: [f32; 4] = [0.0, 0.6, 2.0, -2.5];

/// Within 0.01 su², or a ten-thousandth of the area: the sums of signed triangles round off a little.
fn close(a: f32, b: f32) -> bool {
    (a - b).abs() <= 0.01 + 1e-4 * a.abs().max(b.abs())
}

/// The segment a chord `x` su from the centre cuts off the circle of radius `r`: `r² acos(x / r) − x √(r² − x²)`, its
/// `acos` from `crate::math`'s `asin`.
fn segment(r: f32, x: f32) -> f32 {
    r * r * (PI / 2.0 - math::asin(x / r)) - x * (r * r - x * x).sqrt()
}

/// [`covered`]: a polygon on a rectangle's corners is measured as the rectangle, at each facing, by blasts of three
/// radii on a grid round it; facing along the map's `x`, as the axis-aligned rectangle is, by its strips
/// ([`overlap`]). At every facing a blast round it all covers its whole area, 56 × 32 = 1792 su², and a blast of radius
/// 20 on its centre crosses its long sides, 16 su off it, and neither end, 28 off: the circle less two segments,
/// π 20² − 2 (20² acos(16 / 20) − 16 √(20² − 16²)) = 1125.84 su².
#[test]
fn a_polygon_on_a_rectangles_corners_is_measured_as_the_rectangle() {
    let centre = Vec2::new(500.0, 500.0);
    let (lo, hi) = (centre - Vec2::new(28.0, 16.0), centre + Vec2::new(28.0, 16.0));
    for facing in FACINGS {
        let axis = math::facing_vector(facing);
        let polygon = Shape::polygon(centre, &BOX, axis);
        let rectangle = Shape::oriented(centre, Vec2::new(28.0, 16.0), axis);
        for x in -10..=10 {
            for y in -10..=10 {
                let at = centre + Vec2::new(x as f32, y as f32) * 7.0;
                for radius in [12.0, 40.0, 70.0] {
                    let (mine, its) = (covered(at, radius, &polygon), covered(at, radius, &rectangle));
                    let case = format!("facing {facing}, at {at}, radius {radius}: {mine:?} {its:?}");
                    assert!(close(mine.0, its.0) && close(mine.1, its.1), "{case}");
                    if facing == 0.0 {
                        assert!(close(mine.0, overlap(at, radius, lo, hi)), "{case}");
                    }
                }
            }
        }
        assert_eq!(covered(centre, 40.0, &polygon), (1792.0, 1792.0), "facing {facing}");
        let crossed = PI * 20.0 * 20.0 - 2.0 * segment(20.0, 16.0);
        assert!(close(covered(centre, 20.0, &polygon).0, crossed), "facing {facing}");
    }
}

/// [`covered`]: a round shape is measured by the lens the two circles share. Two circles of radius 12, each centre on
/// the other's edge, share two segments cut off by their chord 6 su from each centre, 2 (12² acos(6 / 12) − 6 √(12² −
/// 6²)) = 12² (2π/3 − √3/2) = 176.89 su². A blast round the whole circle covers its π 12², a blast inside it its own
/// circle, one apart none.
#[test]
fn a_round_shape_is_measured_by_the_lens_of_the_two_circles() {
    let round = Shape::circle(Vec2::new(500.0, 500.0), 12.0);
    let area = PI * 12.0 * 12.0;
    let (inside, total) = covered(Vec2::new(512.0, 500.0), 12.0, &round);
    assert!(close(inside, 2.0 * segment(12.0, 6.0)), "{inside}");
    assert!(
        close(inside, 144.0 * (2.0 * PI / 3.0 - 3.0_f32.sqrt() / 2.0)),
        "{inside}"
    );
    assert_eq!(total, area);
    assert_eq!(covered(Vec2::new(503.0, 504.0), 40.0, &round), (area, area));
    assert_eq!(covered(Vec2::new(503.0, 504.0), 5.0, &round).0, PI * 5.0 * 5.0);
    assert_eq!(covered(Vec2::new(553.0, 500.0), 40.0, &round).0, 0.0);
}

/// [`covered`]: the trapezoid 72 su long, 24 wide at its front and 36 at its rear ([`Footprint::trapezoid`]), at each
/// facing. A blast round it all covers its whole area, 72 × (24 + 36) / 2 = 2160 su², the fraction 1. A blast of
/// radius 20 on its centre crosses its two slanted sides and neither end: each side's line, from 18 su off its axis 36
/// behind its centre to 12 off 36 ahead, is 1080 / √(6² + 72²) = 14.95 su from its centre, so the circle less two
/// segments, π 20² − 2 (20² acos(14.95 / 20) − 14.95 √(20² − 14.95²)) = 1072.56 su².
#[test]
fn a_trapezoid_is_measured_by_its_slanted_sides() {
    static TRAPEZOID: Footprint = Footprint::trapezoid(72.0, 24.0, 36.0);
    let Footprint::Trapezoid { outline, .. } = &TRAPEZOID else {
        unreachable!("a trapezoid");
    };
    let centre = Vec2::new(500.0, 500.0);
    let side = 1080.0 / (6.0_f32 * 6.0 + 72.0 * 72.0).sqrt();
    for facing in FACINGS {
        let trapezoid = Shape::polygon(centre, outline, math::facing_vector(facing));
        assert_eq!(
            covered(centre + Vec2::new(3.0, -2.0), 50.0, &trapezoid),
            (2160.0, 2160.0),
            "facing {facing}"
        );
        let (inside, total) = covered(centre, 20.0, &trapezoid);
        let crossed = PI * 20.0 * 20.0 - 2.0 * segment(20.0, side);
        assert!(close(inside, crossed) && total == 2160.0, "facing {facing}: {inside}");
    }
}

/// `systems/combat.md > AoEDamage`: a blast meets a turned vehicle where it lies, not its box. A Twister (104 by 60 su)
/// facing 45° reaches 30 su square to its facing, and its box's corner there 82 (its box is (52 + 30) / √2 each way
/// from its centre). A grenade (radius 40) 72 su from its centre that way is 42 from its side: it misses the Twister,
/// though its centre is inside its box. One 68 su away covers the segment its side cuts off, 40² acos(38 / 40) −
/// 38 √(40² − 38²) = 33.48 su², its chord 12.5 su either way along the side, well within its 52 su half length: its
/// share 100 × 33.48 / (π 40²), its armour 1 × 33.48 / 572.6 (π 13.5², [`LIGHT_INFANTRY_AREA`]).
#[test]
fn a_blast_meets_a_turned_vehicle_where_it_lies() {
    let centre = Vec2::new(300.0, 300.0);
    let mut seeker = object(1, ObjectKind::Twister, Some(PlayerId(1)), centre);
    seeker.facing = PI / 4.0;
    let across = -math::facing_vector(PI / 4.0).perp();
    let seekers = objects([seeker]);
    let hits = strike_on(&seekers, &grenade(centre + across * 72.0, TargetDomain::Ground));
    assert!(hits.is_empty(), "{hits:?}");
    let hits = strike_on(&seekers, &grenade(centre + across * 68.0, TargetDomain::Ground));
    let [hit] = hits[..] else {
        panic!("one hit: {hits:?}");
    };
    let inside = segment(40.0, 38.0);
    assert!(close(hit.damage * PI * 40.0 * 40.0 / 100.0, inside), "{}", hit.damage);
    assert!(close(hit.armor * LIGHT_INFANTRY_AREA, inside), "{}", hit.armor);
}

/// The blast of `kind`'s attack, its Damage over its AoERadius (`defs::TargetType::AoE`), bursting at `at`.
fn blast_of(kind: ObjectKind, at: Vec2) -> Blast {
    let attack = (kind.def().unit.as_ref())
        .and_then(|unit| unit.attack)
        .expect("an attack");
    let TargetType::AoE { radius, .. } = attack.target_type else {
        panic!("{kind:?}'s attack is no area attack");
    };
    Blast {
        attacker: ObjectId(99),
        at,
        radius: radius * SU_PER_GU,
        damage: attack.damage,
        domain: TargetDomain::Ground,
    }
}

/// `systems/combat.md > AoEDamage`: a Rocketman's missile, 100 over its 32 su AoERadius, and a Grenadier's grenade, 75
/// over 48 su, burst on the centre of each light vehicle facing east: its share is the part of the circle inside its
/// Silhouette, exactly ([`covered`]), within 2% of the design's figures (the Assault Bike's, the Seeker's and the
/// Raptor's placeholder stats). A circle on a rectangle's centre loses the segments its sides cut off where they are
/// nearer than its radius ([`segment`]): the Seeker's, 30 su off, from both circles, its ends, 44 off, from the
/// grenade's too; the Raptor's, 26 off, from both, its ends, 48 off, touching the grenade's. The Bike's slanted sides
/// are `1080 / √(6² + 72²) = 14.95` su off its centre, each cutting its segment off the missile's circle between its
/// ends, 36 off; the grenade's circle holds the whole Bike, 72 × (24 + 36) / 2 = 2160 su², its corners 40.2 su off.
#[test]
fn a_centred_missile_and_grenade_take_each_light_vehicle_s_share_of_its_overlap() {
    let at = Vec2::new(300.0, 300.0);
    let (missile, grenade) = (PI * 32.0 * 32.0, PI * 48.0 * 48.0);
    let slant = 1080.0 / (6.0_f32 * 6.0 + 72.0 * 72.0).sqrt();
    let seeker_grenade = grenade - 2.0 * segment(48.0, 30.0) - 2.0 * segment(48.0, 44.0);
    for (kind, attacker, inside, design) in [
        (
            ObjectKind::AssaultBike,
            ObjectKind::Rocketman,
            missile - 2.0 * segment(32.0, slant),
            57.0,
        ),
        (
            ObjectKind::Seeker,
            ObjectKind::Rocketman,
            missile - 2.0 * segment(32.0, 30.0),
            98.0,
        ),
        (
            ObjectKind::Raptor,
            ObjectKind::Rocketman,
            missile - 2.0 * segment(32.0, 26.0),
            91.0,
        ),
        (ObjectKind::AssaultBike, ObjectKind::Grenadier, 2160.0, 22.0),
        (ObjectKind::Seeker, ObjectKind::Grenadier, seeker_grenade, 53.0),
        (
            ObjectKind::Raptor,
            ObjectKind::Grenadier,
            grenade - 2.0 * segment(48.0, 26.0),
            49.0,
        ),
    ] {
        let blast = blast_of(attacker, at);
        let hits = strike_on(&objects([object(1, kind, Some(PlayerId(1)), at)]), &blast);
        let [hit] = hits[..] else {
            panic!("{kind:?}: one hit: {hits:?}");
        };
        let circle = PI * blast.radius * blast.radius;
        assert!(
            close(hit.damage * circle / blast.damage, inside),
            "{kind:?} {attacker:?}: {}",
            hit.damage
        );
        assert!(
            (hit.damage / design - 1.0).abs() < 0.02,
            "{kind:?} {attacker:?}: {} for {design}",
            hit.damage
        );
    }
}

/// `systems/units.md > FullArmor`: a blast over the whole of a light vehicle meets its PointArmor for each 572.6 su² of
/// its Silhouette ([`LIGHT_INFANTRY_AREA`], the light infantry circle's own area, π 13.5²; the design's about-figures
/// are within 1% of these). A Twister's 104 × 60 meets `6240 / 572.6 = 10.90` of its PointArmor 1; a Raptor's 96 × 52,
/// with one level of Vehicle Plating, `2 × 4992 / 572.6 = 17.44` of its PointArmor 2 (its corners are 54.6 su off its
/// centre, inside the blast's 64).
#[test]
fn a_blast_over_a_whole_twister_or_plated_raptor_meets_its_full_armor() {
    let at = Vec2::new(300.0, 300.0);
    let blast = Blast {
        attacker: ObjectId(99),
        at,
        radius: 64.0,
        damage: 100.0,
        domain: TargetDomain::Ground,
    };
    let plating = ObjectKind::Raptor.def().armor_upgrade.expect("Vehicle Plating");
    let plated = Research::at_lines(LineLevels::NONE.with(plating.line, 1));
    for (kind, research, armor, design) in [
        (ObjectKind::Twister, Research::NONE, 6240.0 / LIGHT_INFANTRY_AREA, 10.9),
        (ObjectKind::Raptor, plated, 2.0 * 4992.0 / LIGHT_INFANTRY_AREA, 17.4),
    ] {
        let map = Map::new(16, 16);
        let units = objects([object(1, kind, Some(PlayerId(1)), at)]);
        let targets = Targets::snapshot(&map, &units, &crate::vision::Vision::new(&map, []), research);
        let mut hits = Vec::new();
        strike(&blast, &targets, &mut hits);
        let [hit] = hits[..] else {
            panic!("{kind:?}: one hit: {hits:?}");
        };
        assert!((hit.armor - armor).abs() < 1e-3, "{kind:?}: {}", hit.armor);
        assert!(
            (hit.armor / design - 1.0).abs() < 0.01,
            "{kind:?}: {} for {design}",
            hit.armor
        );
    }
}
