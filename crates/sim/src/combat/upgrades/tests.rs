//! A weapon's Damage at its owner's line levels (`super`), on test weapons and test levels: no weapon of the game
//! follows a line yet.

use glam::Vec2;

use super::raised;
use crate::augmentation::{Augmentation, LineLevels, Research};
use crate::combat::{WeaponSlots, falloff_damage, weapons};
use crate::defs::test_defs::TestDef;
use crate::defs::{AttackAttrs, Falloff, ObjectKind, ResearchLine, TargetType, WeaponUpgrade};
use crate::economy::defeat::keeps_research;
use crate::ids::{ObjectId, PlayerId};
use crate::object::Object;
use crate::player::Player;
use crate::units::gu;

/// The test weapons' line.
const LINE: ResearchLine = ResearchLine::ImprovedMetabolism;
/// A kind that isn't augmented here, armed with the test weapon ([`armed`]).
const KIND: ObjectKind = ObjectKind::Guard;

/// A single-target gun of Damage 14 that gains 2 a level of [`LINE`].
const GUN: AttackAttrs = AttackAttrs {
    damage: 14.0,
    range: 6.0,
    aim_ticks: 4,
    firing_ticks: 2,
    cooldown_ticks: 16,
    upgrade: Some(WeaponUpgrade {
        line: LINE,
        per_level: 2.0,
    }),
    ..AttackAttrs::BASE
};

/// [`LINE`] at `level`, the other lines at none.
fn at(level: u8) -> LineLevels {
    LineLevels::NONE.with(LINE, level)
}

/// While the guard lives, [`KIND`] fires `weapon`.
fn armed(weapon: AttackAttrs) -> TestDef {
    TestDef::unit(KIND, |unit| {
        unit.attack = Some(weapon);
        unit.second_attack = None;
    })
}

/// The Damage of the weapon `o` fires, read as phase 5e reads it ([`weapons`]).
fn damage(o: &Object, research: Research) -> f32 {
    let mut slots = WeaponSlots::default();
    weapons(o, research, &mut slots).cycling().expect("it is armed").damage
}

fn unit(owner: Option<PlayerId>) -> Object {
    Object::new(ObjectId(1), KIND, owner, Vec2::ZERO)
}

/// A single-target weapon deals its Damage plus `per_level` per completed level: 14, 16, 18, 20 at levels 0 to 3.
#[test]
fn a_single_target_weapon_gains_per_level_times_the_level() {
    let _def = armed(GUN);
    let o = unit(Some(PlayerId(1)));
    let damages = [0, 1, 2, 3].map(|level| damage(&o, Research::at_lines(at(level))));
    assert_eq!(damages, [14.0, 16.0, 18.0, 20.0]);
}

/// An area weapon's Damage is its total over the circle (`super::super::area`): the bonus raises the total, 40 to 48 at
/// Level 2 of +4, its radius unchanged.
#[test]
fn an_area_weapon_s_bonus_raises_its_total() {
    let blast = AttackAttrs {
        damage: 40.0,
        target_type: TargetType::AoE {
            radius: 1.5,
            blast: crate::defs::BlastDomain::Attack,
        },
        upgrade: Some(WeaponUpgrade {
            line: LINE,
            per_level: 4.0,
        }),
        ..GUN
    };
    let _def = armed(blast);
    let o = unit(Some(PlayerId(1)));
    let mut slots = WeaponSlots::default();
    let raised = *weapons(&o, Research::at_lines(at(2)), &mut slots).cycling().unwrap();
    assert_eq!(raised.damage, 48.0);
    assert_eq!(raised.target_type, blast.target_type);
}

/// Damage by distance takes the bonus after its falloff (`systems/mechanics/damage_by_distance.md`): +3 at point blank
/// (20 to 23), at its base Range and beyond (8 to 11), and between, where it rounds down as before (14 to 17 at half
/// the Range).
#[test]
fn a_falloff_weapon_takes_its_bonus_after_the_falloff() {
    let lancer = AttackAttrs {
        damage: 20.0,
        falloff: Some(Falloff { min_damage: 8.0 }),
        upgrade: Some(WeaponUpgrade {
            line: LINE,
            per_level: 1.0,
        }),
        ..GUN
    };
    let up = raised(lancer, at(3));
    let falloff = |attrs: &AttackAttrs, gap: f32| falloff_damage(attrs, attrs.falloff.unwrap(), 0.0, gap);
    let range = gu(lancer.range);
    for (gap, before) in [(0.0, 20.0), (range / 2.0, 14.0), (range, 8.0), (range * 2.0, 8.0)] {
        assert_eq!(falloff(&lancer, gap), before, "at {gap} su, without research");
        assert_eq!(falloff(&up, gap), before + 3.0, "at {gap} su, at Level 3");
    }
}

/// A weapon that follows no line is the def's own at every level: by reference, no copy made.
#[test]
fn a_weapon_without_an_upgrade_is_unchanged() {
    let plain = AttackAttrs { upgrade: None, ..GUN };
    let _def = armed(plain);
    let o = unit(Some(PlayerId(1)));
    let mut slots = WeaponSlots::default();
    let held = weapons(&o, Research::at_lines(at(3)), &mut slots);
    let def = crate::combat::weapon_of(KIND).unwrap();
    assert!(std::ptr::eq(held.cycling().unwrap(), def), "the def's own");
    assert_eq!(raised(plain, at(3)), plain);
}

/// A unit whose owner has no level in its weapon's line deals the def's Damage: an owner with a level in another
/// line, one without research, no owner at all; another player's level counts for none of them.
#[test]
fn a_unit_whose_owner_has_no_level_is_unchanged() {
    let _def = armed(GUN);
    let other_line = Research::at_lines(LineLevels::NONE.with(ResearchLine::EnhancedConstitution, 2));
    assert_eq!(damage(&unit(Some(PlayerId(1))), other_line), 14.0);
    let mut researched = Player::starting(PlayerId(1), "P1".into(), crate::player::Faction::Cults);
    researched.techs.insert(crate::defs::Tech::ImprovedMetabolismL1);
    let without = Player::starting(PlayerId(2), "P2".into(), crate::player::Faction::Cults);
    let players = [researched, without];
    let research = Research::new(&players);
    assert_eq!(
        damage(&unit(Some(PlayerId(1))), research),
        16.0,
        "the researching player's"
    );
    assert_eq!(damage(&unit(Some(PlayerId(2))), research), 14.0);
    assert_eq!(damage(&unit(None), research), 14.0);
}

/// A unit turning neutral keeps its owner's research (`economy::defeat::keeps_research`) when its weapon follows a
/// line in which the owner has a level, or it has an Augmentation; not when the owner has no level in its weapon's
/// line, nor when its weapon follows none.
#[test]
fn a_neutral_unit_keeps_research_its_weapon_follows() {
    let _def = armed(GUN);
    let o = unit(Some(PlayerId(1)));
    assert!(keeps_research(&o, at(1)));
    assert!(!keeps_research(&o, LineLevels::NONE));
    assert!(!keeps_research(
        &o,
        LineLevels::NONE.with(ResearchLine::EnhancedConstitution, 2)
    ));
    let mut augmented = o.clone();
    augmented.augmentation = Augmentation {
        constitution: true,
        metabolism: false,
    };
    assert!(keeps_research(&augmented, LineLevels::NONE));
    drop(_def);
    let _plain = armed(AttackAttrs { upgrade: None, ..GUN });
    assert!(!keeps_research(&o, at(1)));
}

mod armor;
