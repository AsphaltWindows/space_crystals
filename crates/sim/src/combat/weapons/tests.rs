//! The accessors of the weapons in hand, on a unit with one weapon (each gives that weapon, as the reads before them
//! did) and on one without.

use glam::Vec2;

use super::{WeaponSlots, Weapons};
use crate::augmentation::Research;
use crate::combat::{cycling_weapon, weapon_of, weapons, weapons_in_hand, weapons_of};
use crate::defs::{AttackAttrs, AttackType, Domain, ObjectKind, TargetDomain};
use crate::ids::ObjectId;
use crate::object::Object;

const DOMAINS: [Domain; 3] = [Domain::Ground, Domain::Air, Domain::Underground];

fn def(kind: ObjectKind) -> &'static AttackAttrs {
    weapon_of(kind).unwrap_or_else(|| panic!("a {kind:?} attacks"))
}

/// Every accessor of a one-weapon view gives its weapon, whatever it is asked about.
fn gives_its_one(weapons: Weapons, weapon: &AttackAttrs) {
    assert!(weapons.armed());
    assert_eq!(weapons.cycling(), Some(weapon));
    assert_eq!(weapons.farthest(), Some(weapon));
    assert_eq!(weapons.ground(), Some(weapon));
    for domain in DOMAINS {
        assert_eq!(
            weapons.for_target(domain),
            Some(weapon),
            "{domain:?}: its one weapon, even one it can't hit"
        );
        assert_eq!(
            weapons.can_hit(domain),
            crate::combat::can_hit(Some(weapon.target_domain), domain)
        );
    }
    assert_eq!(weapons.threat(), crate::combat::Threat::of(weapon.target_domain));
    assert_eq!(
        weapons.targets_ground(),
        crate::combat::can_target_ground(weapon.attack_type)
    );
    assert_eq!(weapons.iter().collect::<Vec<_>>(), [weapon]);
}

#[test]
fn a_one_weapon_view_gives_its_weapon() {
    let gunner = def(ObjectKind::Gunner);
    assert_eq!(gunner.target_domain, TargetDomain::Ground);
    gives_its_one(Weapons::one(Some(gunner)), gunner);
    assert!(!Weapons::one(Some(gunner)).can_hit(Domain::Air));
    let militant = def(ObjectKind::Militant);
    gives_its_one(Weapons::one(Some(militant)), militant);
    let lobbed = AttackAttrs {
        attack_type: AttackType::TailDisjointed,
        ..*militant
    };
    gives_its_one(Weapons::one(Some(&lobbed)), &lobbed);
    assert!(Weapons::one(Some(&lobbed)).targets_ground());
}

#[test]
fn a_unit_s_weapons_are_its_form_s() {
    for kind in [ObjectKind::Militant, ObjectKind::Gunner] {
        let o = Object::new(ObjectId(1), kind, None, Vec2::ZERO);
        let mut slots = WeaponSlots::default();
        gives_its_one(weapons(&o, Research::NONE, &mut slots), def(kind));
        gives_its_one(weapons_in_hand(&o), def(kind));
        gives_its_one(weapons_of(kind), def(kind));
        assert_eq!(cycling_weapon(&o, Research::NONE), Some(*def(kind)));
    }
}

#[test]
fn an_unarmed_unit_has_none() {
    let o = Object::new(ObjectId(1), ObjectKind::FieldEngineer, None, Vec2::ZERO);
    let mut slots = WeaponSlots::default();
    for view in [
        Weapons::NONE,
        Weapons::one(None),
        weapons(&o, Research::NONE, &mut slots),
        weapons_in_hand(&o),
    ] {
        assert!(!view.armed());
        assert_eq!(
            (view.cycling(), view.farthest(), view.ground(), view.threat()),
            (None, None, None, crate::combat::Threat::NONE)
        );
        for domain in DOMAINS {
            assert_eq!(view.for_target(domain), None);
            assert!(!view.can_hit(domain));
        }
        assert!(!view.targets_ground());
        assert_eq!(view.iter().count(), 0);
    }
    assert_eq!(cycling_weapon(&o, Research::NONE), None);
}

mod two;
