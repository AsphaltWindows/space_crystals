//! The Shield Battery — `factions/colonists/units/shield_battery.md`: the Heavy Portal's unarmed tracked support vehicle
//! ([`RECIPE`]), whose energy feeds two targeted unit casts, Overcharge (`crate::overcharge`) and the Stasis Shield
//! (`crate::stasis`), round which a passive aura, the Regeneration Field, speeds its owner's Shields
//! (`crate::regeneration_aura`).

use crate::defs::structures::Recipe;
use crate::defs::units::{MovementAttrs, UnitBase, UnitDef};
use crate::defs::{
    Armor, ArmorUpgrade, CastCost, CastTargets, Category, Footprint, ObjectDef, ObjectKind, OnUnitDef, OnUnitEffect,
    PoolDef, PoolStart, Refill, RegenAuraDef, ResearchLine, SpellDef, TargetDomain, Tech,
};
use crate::player::Faction;
use crate::units::{per_sec, per_sec2, secs};

/// `factions/colonists/units/shield_battery.md > Placeholder stats`.
pub(crate) const SHIELD_BATTERY: ObjectDef = ObjectDef {
    kind: ObjectKind::ShieldBattery,
    name: "Shield Battery",
    faction: Some(Faction::Colonists),
    category: Category::Unit,
    footprint: Footprint::Silhouette { w: 64.0, h: 48.0 },
    selectable: true,
    destructible: true,
    groupable: false,
    sight_range: 8.0,
    max_hp: Some(200.0),
    max_shields: Some(150.0),
    armor: Armor { point: 2.0, full: 2.0 },
    // `factions/colonists/units/shield_battery.md`: Adaptive Plating
    // (`factions/colonists/structures/structural_analyzer.md > Research`).
    armor_upgrade: Some(ArmorUpgrade {
        line: ResearchLine::AdaptivePlating,
        per_level: Armor { point: 1.0, full: 2.0 },
    }),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::TrackedVehicle,
        movement: MovementAttrs::SpeedTurnRadius {
            track_width: 36.0,
            acceleration: Some(per_sec2(76.8)),
            deceleration: Some(per_sec2(256.0)),
            max_speed: per_sec(64.0),
            reverse_max_speed: per_sec(32.0),
        },
        rugged_terrain_defense_bonus: None,
        turret: None,
        attack: None,
        beacon_capacity_cost: Some(3),
        spells: &[
            // `> Overcharge`: an own unit.
            SpellDef::OnUnit(OnUnitDef {
                effect: OnUnitEffect::Overcharge,
                cost: CastCost::Fixed(50.0),
                range: Some(6.0),
                targets: CastTargets::Own,
                time: secs(20.0),
                amount: 50.0,
                cooldown: secs(0.0),
                bases: &[],
                gate: None,
                leash: None,
                queueable: true,
            }),
            // `> Stasis Shield`: one unit, own or enemy.
            SpellDef::OnUnit(OnUnitDef {
                effect: OnUnitEffect::Stasis,
                cost: CastCost::Fixed(100.0),
                range: Some(7.0),
                targets: CastTargets::Any,
                time: secs(8.0),
                amount: 0.0,
                cooldown: secs(0.0),
                bases: &[],
                gate: Some(Tech::StasisShield), // `factions/colonists/structures/fusion_core.md > Research`
                leash: None,
                queueable: true,
            }),
        ],
        // `> Regeneration Field`.
        regeneration_aura: Some(RegenAuraDef {
            radius: 5.0,
            bonus: 2.0,
            affects: TargetDomain::Ground,
        }),
        ..UnitDef::NONE
    }),
    energy: Some(PoolDef {
        max: 200.0,
        start: PoolStart::At(50.0),
        refill: Refill::PerSecond(0.75),
        min: 0.0,
    }),
    ..ObjectDef::NONE
};

/// `factions/colonists/units/shield_battery.md > Placeholder stats` and `> Unit Prerequisite`: the Heavy Portal's W; a
/// Fusion Core and a Structural Analyzer must stand.
pub(crate) const RECIPE: Recipe = Recipe {
    kind: ObjectKind::ShieldBattery,
    cost: 150,
    frames: secs(30.0),
    requires: &[ObjectKind::FusionCore, ObjectKind::StructuralAnalyzer],
    supplies: 0,
    flux: 0,
};

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;

    /// The placeholder stats: a TrackedVehicle, 64x48, 200 HP and 150 Shields, armour 2/2, sight 8, Beacon Capacity 3,
    /// no attack; its energy; its two spells, its Regeneration Field and its recipe.
    #[test]
    fn the_shield_battery_follows_the_design() {
        let def = ObjectKind::ShieldBattery.def();
        assert_eq!((def.category, def.faction), (Category::Unit, Some(Faction::Colonists)));
        assert_eq!(def.silhouette(), Some(Vec2::new(64.0, 48.0)));
        assert_eq!(
            (def.max_hp, def.max_shields, def.armor, def.sight_range, def.groupable),
            (Some(200.0), Some(150.0), Armor { point: 2.0, full: 2.0 }, 8.0, false)
        );
        let unit = def.unit.as_ref().unwrap();
        assert_eq!(
            (unit.base, unit.beacon_capacity_cost, unit.attack),
            (UnitBase::TrackedVehicle, Some(3), None)
        );
        assert!((unit.movement.max_speed() - 2.0).abs() < 1e-4);
        assert_eq!(def.energy.unwrap().max, 200.0);
        assert_eq!(unit.spells.len(), 2, "Overcharge and the Stasis Shield");
        assert_eq!(
            unit.regeneration_aura,
            Some(RegenAuraDef {
                radius: 5.0,
                bonus: 2.0,
                affects: TargetDomain::Ground,
            })
        );
        let heavy = ObjectKind::HeavyPortal.def().structure.as_ref().unwrap();
        assert_eq!(
            heavy.production.and_then(|p| p.recipe(ObjectKind::ShieldBattery)),
            Some(&RECIPE)
        );
    }
}
