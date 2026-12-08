//! The Overcharge's buff on one object (module docs): the raise, a recast and the wear-off's cut.

use glam::Vec2;

use super::*;
use crate::buffs::BuffKind;
use crate::defs::AreaAbility;
use crate::ids::{ObjectId, PlayerId};

/// A Rifle Legionnaire, its Shields at `shields`.
fn legionnaire(shields: f32) -> Object {
    let mut o = Object::new(ObjectId(1), ObjectKind::RifleLegionnaire, Some(PlayerId(1)), Vec2::ZERO);
    o.shields = Some(shields);
    o
}

#[test]
fn the_raise_is_on_the_maximum_while_held_and_a_recast_restarts_it_without_stacking() {
    let base = ObjectKind::RifleLegionnaire.def().max_shields.unwrap();
    let mut o = legionnaire(base);
    assert_eq!(raise(&o), 0.0);
    give(&mut o, 50.0, 320);
    assert_eq!((o.max_shields(), o.shields), (Some(base + 50.0), Some(base + 50.0)));
    o.shields = Some(base);
    give(&mut o, 50.0, 400);
    assert_eq!(o.buffs.len(), 1, "never two");
    assert_eq!(o.buffs[0].until, 400, "restarted");
    assert_eq!((o.max_shields(), o.shields), (Some(base + 50.0), Some(base + 50.0)));
    give(&mut o, 50.0, 500);
    assert_eq!(o.shields, Some(base + 50.0), "up to the raised maximum");
    // Another buff beside it raises nothing.
    crate::buffs::hold(&mut o, AreaAbility::Inspire.into(), 100);
    assert_eq!(raise(&o), 50.0);
    assert_eq!(o.buffs.last().map(|buff| buff.ability), Some(BuffKind::Overcharge));
}

#[test]
fn the_cut_takes_the_shields_down_to_the_maximum_and_leaves_those_below() {
    let base = ObjectKind::RifleLegionnaire.def().max_shields.unwrap();
    let mut o = legionnaire(base + 20.0);
    cut(&mut o);
    assert_eq!(o.shields, Some(base));
    let mut low = legionnaire(base / 2.0);
    cut(&mut low);
    assert_eq!(low.shields, Some(base / 2.0));
}

#[test]
fn units_with_shields_are_its_targets_and_objects_with_them_hold_it() {
    let o = legionnaire(0.0);
    assert!(takes(&o), "with its Shields down");
    assert!(!takes(&Object::new(
        ObjectId(2),
        ObjectKind::Recruit,
        Some(PlayerId(1)),
        Vec2::ZERO
    )));
    assert!(
        holds(ObjectKind::RifleLegionnaire) && !holds(ObjectKind::Beacon),
        "units only"
    );
    assert!(!holds(ObjectKind::Recruit));
    assert_eq!(
        longest(),
        320,
        "the Shield Battery's Overcharge is the longest of any built-in type"
    );
}
