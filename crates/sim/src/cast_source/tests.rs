use glam::Vec2;

use super::*;
use crate::math::PI;

/// The Shield Battery casts from its cabin; the other casters, unarmed (the Transporter, the Prayer-mobile) or armed
/// with a turret (the Seeker), have no cast source that turns.
#[test]
fn only_a_turret_with_no_attack_is_a_cast_source() {
    assert!(attrs_of(ObjectKind::ShieldBattery).is_some());
    for kind in [ObjectKind::Transporter, ObjectKind::PrayerMobile, ObjectKind::Seeker] {
        assert_eq!(attrs_of(kind), None, "{kind:?}");
    }
}

/// A unit 300 su east of the caster, 40 su across: the line east crosses it, so does a line 3° off its centre,
/// which still meets its edge, but not one 5° off nor one facing south or west.
#[test]
fn it_faces_a_shape_its_line_crosses() {
    let from = Shape::circle(Vec2::ZERO, 20.0);
    let target = Shape::rect(Vec2::new(300.0, 0.0), Vec2::splat(20.0));
    assert!(faces(&from, 0.0, &target));
    assert!(faces(&from, 3f32.to_radians(), &target));
    assert!(!faces(&from, 5f32.to_radians(), &target));
    assert!(!faces(&from, PI, &target));
    assert!(!faces(&from, PI / 2.0, &target));
}

/// Its facing is its own on the caster's, wrapped; the caster's as it is before it first turns.
#[test]
fn its_facing_is_its_own_on_the_casters() {
    let mut o = Object::new(ObjectId(1), ObjectKind::ShieldBattery, None, Vec2::ZERO);
    o.facing = 3.0;
    assert_eq!(facing(&o), 3.0);
    o.cast_source = Some(CastSource {
        facing: 1.0,
        pending: None,
    });
    assert!((facing(&o) - math::wrap_angle(4.0)).abs() < 1e-6);
}
