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
//! - a damage ramp multiplies the raised Damage (`super::ramp`); a surge's hit deals its charge's damage, not its
//!   Damage, and `Ruleset::check` refuses an upgrade on it;
//! - a projectile keeps the damage it was launched with (`super::Projectile::damage`).

use super::Weapons;
use crate::augmentation::LineLevels;
use crate::defs::AttackAttrs;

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

#[cfg(test)]
mod tests;
