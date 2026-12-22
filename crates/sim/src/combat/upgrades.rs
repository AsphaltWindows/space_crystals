//! Research on a weapon's Damage (`factions/gdo/structures/arsenal.md > Research`; `core/tech_and_research.md >
//! Research > Shared Rules` 1): a weapon that follows a line (`AttackAttrs::upgrade`) deals `per_level` more per
//! completed level of it, read from its unit's owner's research as its weapons are ([`super::weapons`]), so units
//! that exist when a level completes and those made later follow alike, and nothing is stored on them.
//!
//! The bonus goes into the weapon's copy, as a flat amount on its Damage:
//! - an area attack's Damage is its total over the circle (`super::area`), so the bonus raises the total
//!   (`systems/combat.md > AoEDamage`);
//! - damage by distance takes it on both its MaxDamage and its MinDamage, so that it lands after the falloff and
//!   before armour (`systems/mechanics/damage_by_distance.md`): the falloff rounds down, so a whole bonus comes out
//!   whole at every gap (`super::falloff_damage`);
//! - a damage ramp starts from the raised Damage, and adds its steps to it (`super::ramp`); a surge's Damage is its
//!   base damage, from which each surge is worked out by the charge it uses, so every surge rises in proportion
//!   (`crate::surge`);
//! - a projectile keeps the damage it was launched with (`super::Projectile::damage`).
//!
//! An object type's armour follows a line the same way (`ObjectDef::armor_upgrade`;
//! `factions/gdo/structures/arsenal.md > Research > Field Armor`): each completed level adds its `per_level` to the
//! PointArmor that single-target hits meet, and so to the FullArmor that area damage meets, in proportion
//! (`systems/units.md > FullArmor`; `systems/combat.md > SingleTargetDamage`, `systems/combat.md > AoEDamage`), read
//! where a hit meets the armour (`Object::armor_with`, from `super::targeting::Targets::snapshot`).

use super::Weapons;
use crate::augmentation::LineLevels;
use crate::defs::{Armor, AttackAttrs, ObjectDef};

/// Whether one of `held` follows a line: where [`super::weapons`] looks up its unit's line levels at all.
#[inline]
pub(crate) fn follows_a_line(held: Weapons) -> bool {
    held.iter().any(|attrs| attrs.upgrade.is_some())
}

/// Whether one of `held` deals more at `lines` than as its def has it.
pub(crate) fn raises(held: Weapons, lines: LineLevels) -> bool {
    held.iter().any(|attrs| bonus(attrs, lines) != 0.0)
}

/// The Damage `attrs` gains at `lines` (module docs): its line's level times its `per_level`, 0 for an attack that
/// follows no line.
#[inline]
pub(crate) fn bonus(attrs: &AttackAttrs, lines: LineLevels) -> f32 {
    attrs
        .upgrade
        .map_or(0.0, |upgrade| upgrade.per_level * f32::from(lines.level(upgrade.line)))
}

/// `attrs` at `lines` (module docs): its Damage raised by its [`bonus`], its falloff's MinDamage by the same.
pub(crate) fn raised(mut attrs: AttackAttrs, lines: LineLevels) -> AttackAttrs {
    let bonus = bonus(&attrs, lines);
    if bonus != 0.0 {
        attrs.damage += bonus;
        if let Some(falloff) = &mut attrs.falloff {
            falloff.min_damage += bonus;
        }
    }
    attrs
}

/// The armour `def`'s type gains at `lines` (module docs): its line's level times its `per_level`, on PointArmor, and
/// so on FullArmor in proportion (`systems/units.md > FullArmor`); none for a type whose armour follows no line.
#[inline]
pub(crate) fn armor_bonus(def: &ObjectDef, lines: LineLevels) -> Armor {
    def.armor_upgrade.map_or(Armor::NONE, |upgrade| {
        let level = f32::from(lines.level(upgrade.line));
        Armor {
            point: upgrade.per_level.point * level,
        }
    })
}

/// Whether `def`'s armour is more at `lines` than as its def has it.
pub(crate) fn raises_armor(def: &ObjectDef, lines: LineLevels) -> bool {
    armor_bonus(def, lines) != Armor::NONE
}

/// `armor`, the armour of an object of `def`'s type, raised by its [`armor_bonus`] at `lines`.
pub(crate) fn raised_armor(armor: Armor, def: &ObjectDef, lines: LineLevels) -> Armor {
    let bonus = armor_bonus(def, lines);
    Armor {
        point: armor.point + bonus.point,
    }
}

#[cfg(test)]
mod tests;
