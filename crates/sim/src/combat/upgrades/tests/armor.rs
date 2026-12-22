//! An object's armour at the line levels that apply to it (`Object::armor_with`, `crate::combat::upgrades`), on test
//! types and test levels: no type of the game follows a line yet.

use std::collections::BTreeMap;

use glam::Vec2;

use crate::augmentation::{LineLevels, Research};
use crate::combat::area::{Blast, full_armor, strike};
use crate::combat::damage::hit_damage;
use crate::combat::targeting::Targets;
use crate::defs::test_defs::TestDef;
use crate::defs::{Armor, ArmorUpgrade, ObjectDef, ObjectKind, ResearchLine, TargetDomain, Tech};
use crate::economy::defeat::keeps_research;
use crate::ids::{ObjectId, PlayerId};
use crate::map::Map;
use crate::object::Object;
use crate::player::{Faction, Player};
use crate::popup::PopUp;
use crate::progress::Progress;
use crate::vision::Vision;

/// The test armour's line.
const LINE: ResearchLine = ResearchLine::EnhancedConstitution;
/// A unit kind of PointArmor 1, given the test armour ([`armoured`]).
const KIND: ObjectKind = ObjectKind::Guard;
/// What each level of [`LINE`] adds: unlike the plain armour, so that each test sees which armour it meets.
const PER_LEVEL: Armor = Armor { point: 2.0 };
/// [`KIND`]'s armour without research, and at [`LINE`]'s first level.
const PLAIN: Armor = Armor { point: 1.0 };
const AT_ONE: Armor = Armor { point: 3.0 };

/// [`LINE`] at `level`, the other lines at none.
fn at(level: u8) -> LineLevels {
    LineLevels::NONE.with(LINE, level)
}

/// While the guard lives, `kind`'s armour follows [`LINE`] by [`PER_LEVEL`].
fn armoured(kind: ObjectKind) -> TestDef {
    TestDef::set(ObjectDef {
        armor_upgrade: Some(ArmorUpgrade {
            line: LINE,
            per_level: PER_LEVEL,
        }),
        ..kind.builtin_def().clone()
    })
}

fn unit(owner: Option<PlayerId>) -> Object {
    Object::new(ObjectId(1), KIND, owner, Vec2::new(300.0, 300.0))
}

/// Player 1 with [`LINE`]'s first level, player 2 without research.
fn players() -> [Player; 2] {
    let mut researched = Player::starting(PlayerId(1), "P1".into(), Faction::Cults);
    researched.techs.insert(Tech::EnhancedConstitutionL1);
    [researched, Player::starting(PlayerId(2), "P2".into(), Faction::Cults)]
}

/// The targets phase 5e sees, `o` alone among them, at `research`, on an open map.
fn snapshot(o: &Object, research: Research) -> Targets {
    let map = Map::new(16, 16);
    let objects = BTreeMap::from([(o.id, o.clone())]);
    Targets::snapshot(&map, &objects, &Vision::new(&map, []), research)
}

/// A single-target hit meets the PointArmor its target's owner's research raised: 10 Damage on PointArmor 1 deals 9,
/// then `per_level.point` less a level.
#[test]
fn a_single_target_hit_takes_per_level_less_a_level() {
    let _def = armoured(KIND);
    assert_eq!(KIND.builtin_def().armor, PLAIN);
    let o = unit(Some(PlayerId(1)));
    for level in 0..=3u8 {
        let targets = snapshot(&o, Research::at_lines(at(level)));
        let view = targets.get(o.id).expect("a target");
        let level = f32::from(level);
        assert_eq!(view.point_armor, PLAIN.point + PER_LEVEL.point * level, "level {level}");
        assert_eq!(
            hit_damage(10.0, 1.0, view.point_armor, 1.0),
            9.0 - PER_LEVEL.point * level
        );
    }
}

/// An area hit meets the FullArmor of the raised PointArmor (`systems/units.md > FullArmor`): the guard wholly inside
/// the blast meets all of it, its PointArmor at level 2 for each light infantry area of its Silhouette.
#[test]
fn an_area_hit_meets_the_raised_full_armor() {
    let _def = armoured(KIND);
    let blast = Blast {
        attacker: ObjectId(99),
        at: Vec2::new(305.0, 290.0),
        radius: 40.0,
        damage: 100.0,
        domain: TargetDomain::Ground,
    };
    let targets = snapshot(&unit(Some(PlayerId(1))), Research::at_lines(at(2)));
    let mut hits = Vec::new();
    strike(&blast, &targets, &mut hits);
    let [hit] = hits[..] else {
        panic!("one hit: {hits:?}");
    };
    let silhouette = KIND.def().silhouette().expect("a Silhouette");
    assert_eq!(
        hit.armor,
        full_armor(PLAIN.point + 2.0 * PER_LEVEL.point, silhouette.x * silhouette.y)
    );
}

/// A type whose armour follows no line keeps its def's, whatever the levels.
#[test]
fn a_type_without_an_upgrade_is_unchanged() {
    // The Guard follows Combat Suits as the design has it: the test's copy of it follows none.
    let _def = TestDef::set(ObjectDef {
        armor_upgrade: None,
        ..KIND.builtin_def().clone()
    });
    let o = unit(Some(PlayerId(1)));
    assert_eq!(o.def().armor_upgrade, None);
    assert_eq!(o.armor_with(Research::at_lines(at(3))), PLAIN);
}

/// A unit whose owner has no level in its armour's line meets hits with its def's armour: an owner with a level in
/// another line, one without research, no owner at all; another player's level counts for none of them.
#[test]
fn a_unit_whose_owner_has_no_level_is_unchanged() {
    let _def = armoured(KIND);
    let other_line = Research::at_lines(LineLevels::NONE.with(ResearchLine::ImprovedMetabolism, 2));
    assert_eq!(unit(Some(PlayerId(1))).armor_with(other_line), PLAIN);
    let players = players();
    let research = Research::new(&players);
    assert_eq!(
        unit(Some(PlayerId(1))).armor_with(research),
        AT_ONE,
        "the researching player's"
    );
    assert_eq!(unit(Some(PlayerId(2))).armor_with(research), PLAIN);
    assert_eq!(unit(None).armor_with(research), PLAIN);
}

/// A fully lowered pop-up turret meets hits with its underground armour, whatever the levels; rising, with its type's,
/// raised.
#[test]
fn a_lowered_pop_up_keeps_its_own_armor() {
    let kind = ObjectKind::LaserTurret;
    let _def = armoured(kind);
    let lowered = crate::popup::def_of(kind).expect("a pop-up").lowered_armor;
    let mut turret = Object::new(ObjectId(1), kind, Some(PlayerId(1)), Vec2::ZERO);
    turret.popup = Some(PopUp::LOWERED);
    assert_eq!(turret.armor_with(Research::at_lines(at(3))), lowered);
    turret.popup = Some(PopUp::Rising(Progress::new(10)));
    let armor = kind.builtin_def().armor;
    assert_eq!(
        turret.armor_with(Research::at_lines(at(1))),
        Armor {
            point: armor.point + PER_LEVEL.point,
        }
    );
}

/// A unit turning neutral keeps its owner's research (`economy::defeat::keeps_research`) when its armour follows a
/// line in which the owner has a level, and keeps the armour that research gave it; not when the owner has no level
/// in that line.
#[test]
fn a_neutral_unit_keeps_the_armor_its_research_gave_it() {
    let _def = armoured(KIND);
    let owned = unit(Some(PlayerId(1)));
    assert!(keeps_research(&owned, at(1)));
    assert!(!keeps_research(&owned, LineLevels::NONE));
    assert!(!keeps_research(
        &owned,
        LineLevels::NONE.with(ResearchLine::ImprovedMetabolism, 2)
    ));
    let players = players();
    let research = Research::new(&players);
    let mut neutral = unit(None);
    neutral.kept_research = Some(PlayerId(1));
    assert_eq!(neutral.armor_with(research), AT_ONE);
    neutral.kept_research = None;
    assert_eq!(neutral.armor_with(research), PLAIN);
}
