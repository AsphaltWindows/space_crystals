//! The Slinger (Missile) — `factions/colonists/units/slinger_missile.md`: the Slinger's anti-air form, the one the Bio
//! Portal trains; it and the Slinger (Rifle) are one unit in two forms (`factions/colonists/units/weapon_conversion.md >
//! Slinger (Missile ↔ Rifle)`).

use super::weapon_conversion::SLINGER_CONVERSION;
use crate::defs::structures::Recipe;
use crate::defs::units::{AttackAttrs, AttackType, MovementAttrs, TargetDomain, TargetType, UnitBase, UnitDef};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::defs::{ArmorUpgrade, ResearchLine, WeaponUpgrade};
use crate::math::PI;
use crate::player::Faction;

/// `factions/colonists/units/slinger_missile.md > Physical profile`, which both Slinger forms share: the Slinger
/// (Rifle) takes it with its own weapon.
pub(crate) const SLINGER_UNIT: UnitDef = UnitDef {
    base: UnitBase::LightInfantry,
    // UnitBaseAttributes[LightInfantry]
    movement: MovementAttrs::TurnRate {
        turn_rate: PI,
        acceleration: None,
        deceleration: None,
        max_speed: 4.5,
    },
    rugged_terrain_defense_bonus: Some(0.5),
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
    footprint: Footprint::Silhouette { w: 28.0, h: 28.0 },
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 5.0,
    max_hp: Some(40.0),
    max_shields: Some(20.0),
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
    damage: 6.0,
    range: 4.0,
    projectile_speed: Some(16.0),
    aim_ticks: 2,
    firing_ticks: 6,
    cooldown_ticks: 2,
    reload_ticks: 14,
    hit_count: 3,
    hit_interval: 2,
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
    cost: 125,
    frames: 192,
    requires: &[ObjectKind::ExophysicsEngine],
    supplies: 0,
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
            assert_eq!(def.silhouette(), Some(Vec2::new(28.0, 28.0)), "{kind:?}");
            assert_eq!(
                (def.max_hp, def.max_shields, def.armor, def.sight_range),
                (Some(40.0), Some(20.0), Armor { point: 0.0, full: 0.0 }, 5.0),
                "{kind:?}"
            );
            let unit = def.unit.as_ref().unwrap();
            assert_eq!(
                (unit.base, unit.beacon_capacity_cost),
                (UnitBase::LightInfantry, Some(2))
            );
            assert!(matches!(unit.movement, MovementAttrs::TurnRate { max_speed, .. } if max_speed == 4.5));
            assert_eq!(unit.rugged_terrain_defense_bonus, Some(0.5), "{kind:?}");
            let toggle = unit.mode_toggle.unwrap();
            assert_eq!(
                (toggle.forms, toggle.ticks, toggle.keeps_reloads),
                ([ObjectKind::SlingerMissile, ObjectKind::SlingerRifle], 4, true)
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
            (AttackType::HeadDisjointed, TargetDomain::Air, 3, 2)
        );
        assert_eq!(
            (salvo.damage, salvo.range, salvo.projectile_speed),
            (6.0, 4.0, Some(16.0))
        );
        let cycle = salvo.aim_ticks + salvo.firing_ticks + salvo.cooldown_ticks + salvo.reload_ticks;
        assert_eq!(cycle, 24);
        let rifle = ObjectKind::SlingerRifle.def().unit.as_ref().unwrap().attack;
        assert_eq!(rifle, ObjectKind::RifleLegionnaire.def().unit.as_ref().unwrap().attack);
        assert_eq!(
            (RECIPE.cost, RECIPE.frames, RECIPE.requires),
            (125, 192, &[ObjectKind::ExophysicsEngine][..])
        );
    }
}
