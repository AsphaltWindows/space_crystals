//! The Slinger (Missile) — `factions/colonists/units/slinger_missile.md`: the Slinger's anti-air form, the one the Bio
//! Portal trains; it and the Slinger (Rifle) are one unit in two forms
//! (`factions/colonists/units/weapon_conversion.md > Slinger (Missile ↔ Rifle)`).

use super::weapon_conversion::SLINGER_CONVERSION;
use crate::defs::structures::Recipe;
use crate::defs::units::{AttackAttrs, AttackType, MovementAttrs, TargetDomain, TargetType, UnitBase, UnitDef};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::defs::{ArmorUpgrade, ResearchLine, WeaponUpgrade};
use crate::defs::{DEFAULT_STRIDE_CYCLE, DEFAULT_STRIDE_PATTERN};
use crate::math::PI;
use crate::player::Faction;
use crate::units::{per_sec, secs};

/// `factions/colonists/units/slinger_missile.md > Physical profile`, which both Slinger forms share: the Slinger
/// (Rifle) takes it with its own weapon.
pub(crate) const SLINGER_UNIT: UnitDef = UnitDef {
    base: UnitBase::HeavyInfantry,
    // UnitBaseAttributes[HeavyInfantry]
    movement: MovementAttrs::Stride {
        max_speed: per_sec(72.0),
        turn_rate: per_sec(8.0 * PI),
        stride_cycle: DEFAULT_STRIDE_CYCLE,
        stride_pattern: DEFAULT_STRIDE_PATTERN,
    },
    rugged_terrain_defense_bonus: None,
    turret: None,
    attack: None,
    beacon_capacity_cost: Some(2),
    mode_toggle: Some(SLINGER_CONVERSION), // `factions/colonists/units/weapon_conversion.md > Convert Command`
    ..UnitDef::NONE
};

/// `factions/colonists/units/slinger_missile.md > Physical profile`: the stat block both Slinger forms share.
pub(crate) const SLINGER_DEF: ObjectDef = ObjectDef {
    kind: ObjectKind::SlingerMissile,
    name: "Slinger (Missile)",
    faction: Some(Faction::Colonists),
    category: Category::Unit,
    footprint: Footprint::Silhouette { w: 36.0, h: 36.0 },
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 7.0,
    max_hp: Some(80.0),
    max_shields: Some(15.0),
    armor: Armor { point: 0.0, full: 0.0 },
    // `factions/colonists/units/slinger_missile.md`: Adaptive Suits
    // (`factions/colonists/structures/structural_analyzer.md > Research`).
    armor_upgrade: Some(ArmorUpgrade {
        line: ResearchLine::AdaptiveSuits,
        per_level: Armor { point: 1.0, full: 1.0 },
    }),
    needs_flat_ground: false,
    unit: None,
    ..ObjectDef::NONE
};

/// `factions/colonists/units/slinger_missile.md > AttackAttributes`: a salvo of homing missiles at aircraft only.
pub(crate) const MISSILE_SALVO: AttackAttrs = AttackAttrs {
    attack_type: AttackType::HeadDisjointed,
    target_domain: TargetDomain::Air,
    target_type: TargetType::SingleTarget,
    damage: 5.0,
    range: 6.0,
    projectile_speed: Some(per_sec(256.0)),
    aim_ticks: secs(3.0 / 32.0),
    firing_ticks: secs(3.0 / 32.0),
    cooldown_ticks: secs(4.0 / 32.0),
    reload_ticks: secs(22.0 / 32.0),
    hit_count: 3,
    hit_interval: secs(1.0 / 32.0) as u8,
    // `factions/colonists/units/slinger_missile.md`: Antimatter Generators
    // (`factions/colonists/structures/exophysics_engine.md > Research`).
    upgrade: Some(WeaponUpgrade {
        line: ResearchLine::AntimatterGenerators,
        per_level: 1.0,
    }),
    ..AttackAttrs::BASE
};

/// `factions/colonists/units/slinger_missile.md`: the Slinger in its missile form.
pub(crate) const SLINGER_MISSILE: ObjectDef = ObjectDef {
    unit: Some(UnitDef {
        attack: Some(MISSILE_SALVO),
        ..SLINGER_UNIT
    }),
    ..SLINGER_DEF
};

/// `factions/colonists/units/slinger_missile.md > Cost`: the Bio Portal's W; the Exophysics Engine must stand
/// (`factions/colonists/units/slinger_missile.md > Unit Prerequisite`).
pub(crate) const RECIPE: Recipe = Recipe {
    kind: ObjectKind::SlingerMissile,
    cost: 100,
    frames: secs(15.0),
    requires: &[ObjectKind::ExophysicsEngine],
    supplies: 0,
    flux: 0,
};

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec2;

    /// `factions/colonists/units/slinger_missile.md`: the shared profile of both forms, the salvo, the cost and the
    /// prerequisite; the Slinger (Rifle) is the same body with the Legionnaire (Rifle)'s weapon, and the two forms
    /// convert into each other keeping their reloads.
    #[test]
    fn the_slinger_follows_the_design() {
        for kind in [ObjectKind::SlingerMissile, ObjectKind::SlingerRifle] {
            let def = kind.def();
            assert_eq!((def.category, def.faction), (Category::Unit, Some(Faction::Colonists)));
            assert_eq!(def.silhouette(), Some(Vec2::new(36.0, 36.0)), "{kind:?}");
            assert_eq!(
                (def.max_hp, def.max_shields, def.armor, def.sight_range),
                (Some(80.0), Some(15.0), Armor { point: 0.0, full: 0.0 }, 7.0),
                "{kind:?}"
            );
            let unit = def.unit.as_ref().unwrap();
            assert_eq!(
                (unit.base, unit.beacon_capacity_cost),
                (UnitBase::HeavyInfantry, Some(2))
            );
            assert!(matches!(unit.movement, MovementAttrs::Stride { max_speed, .. } if max_speed == 2.25));
            assert_eq!(unit.rugged_terrain_defense_bonus, None, "{kind:?}");
            let toggle = unit.mode_toggle.unwrap();
            assert_eq!(
                (toggle.forms, toggle.ticks, toggle.keeps_reloads),
                ([ObjectKind::SlingerMissile, ObjectKind::SlingerRifle], 8, true)
            );
        }
        let salvo = ObjectKind::SlingerMissile.def().unit.as_ref().unwrap().attack.unwrap();
        assert_eq!(
            (
                salvo.attack_type,
                salvo.target_domain,
                salvo.hit_count,
                salvo.hit_interval
            ),
            (AttackType::HeadDisjointed, TargetDomain::Air, 3, 1)
        );
        assert_eq!(
            (salvo.damage, salvo.range, salvo.projectile_speed),
            (5.0, 6.0, Some(8.0))
        );
        let cycle = salvo.aim_ticks + salvo.firing_ticks + salvo.cooldown_ticks + salvo.reload_ticks;
        assert_eq!(cycle, 32);
        let rifle = ObjectKind::SlingerRifle.def().unit.as_ref().unwrap().attack;
        assert_eq!(rifle, ObjectKind::RifleLegionnaire.def().unit.as_ref().unwrap().attack);
        assert_eq!(
            (RECIPE.cost, RECIPE.frames, RECIPE.requires),
            (100, 480, &[ObjectKind::ExophysicsEngine][..])
        );
    }
}
