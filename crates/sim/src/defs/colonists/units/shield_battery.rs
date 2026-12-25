//! The Shield Battery — `factions/colonists/units/shield_battery.md`: the Heavy Portal's unarmed tracked support vehicle
//! ([`RECIPE`]), whose energy feeds two targeted unit casts, Overcharge (`crate::overcharge`) and the Stasis Shield
//! (`crate::stasis`), round which a passive aura, the Regeneration Field, speeds its owner's Shields
//! (`crate::regeneration_aura`).

use crate::defs::structures::Recipe;
use crate::defs::units::{DEFAULT_SPIN_FACTOR, MovementAttrs, UnitBase, UnitDef};
use crate::defs::{
    Armor, ArmorUpgrade, CastCost, CastTargets, Category, Footprint, ObjectDef, ObjectKind, OnUnitDef, OnUnitEffect,
    PoolDef, PoolStart, Refill, RegenAuraDef, ResearchLine, SpellDef, TargetDomain, Tech,
};
use crate::player::Faction;
use crate::units::{per_sec, per_sec2, secs};

/// The Silhouette's length in su: its footprint's, and the length its treads turn by (`MovementAttrs::spin_rate`).
const LENGTH: f32 = 96.0;

/// `factions/colonists/units/shield_battery.md > Placeholder stats`.
pub(crate) const SHIELD_BATTERY: ObjectDef = ObjectDef {
    kind: ObjectKind::ShieldBattery,
    name: "Shield Battery",
    faction: Some(Faction::Colonists),
    category: Category::Unit,
    footprint: Footprint::Silhouette { w: LENGTH, h: 60.0 },
    selectable: true,
    destructible: true,
    groupable: false,
    sight_range: 6.0,
    max_hp: Some(150.0),
    max_shields: Some(20.0),
    armor: Armor { point: 1.0 },
    // `factions/colonists/units/shield_battery.md`: Adaptive Plating
    // (`factions/colonists/structures/structural_analyzer.md > Research`).
    armor_upgrade: Some(ArmorUpgrade {
        line: ResearchLine::AdaptivePlating,
        per_level: Armor { point: 1.0 },
    }),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::TrackedVehicle,
        movement: MovementAttrs::SpeedTurnRadius {
            track_width: 48.0,
            length: LENGTH,
            spin_factor: DEFAULT_SPIN_FACTOR,
            acceleration: Some(per_sec2(160.0)),
            deceleration: Some(per_sec2(320.0)),
            max_speed: per_sec(160.0),
            reverse_max_speed: per_sec(160.0),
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
                time: secs(25.0),
                amount: 30.0,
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
                range: Some(6.0),
                targets: CastTargets::Any,
                time: secs(15.0),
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
            radius: 7.0,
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
    cost: 100,
    frames: secs(20.0),
    requires: &[ObjectKind::FusionCore, ObjectKind::StructuralAnalyzer],
    supplies: 0,
    flux: 0,
    alloys: 0,
    essence: 100,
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
        assert_eq!(def.silhouette(), Some(Vec2::new(96.0, 60.0)));
        assert_eq!(
            (def.max_hp, def.max_shields, def.armor, def.sight_range, def.groupable),
            (Some(150.0), Some(20.0), Armor { point: 1.0 }, 6.0, false)
        );
        let unit = def.unit.as_ref().unwrap();
        assert_eq!(
            (unit.base, unit.beacon_capacity_cost, unit.attack),
            (UnitBase::TrackedVehicle, Some(3), None)
        );
        assert!((unit.movement.max_speed() - 5.0).abs() < 1e-4);
        let spin = unit.movement.spin_rate().expect("a tracked spin").to_degrees() * 32.0;
        assert!((spin - 191.0).abs() < 0.5, "about 191° a second: {spin}");
        assert_eq!(def.energy.unwrap().max, 200.0);
        assert_eq!(unit.spells.len(), 2, "Overcharge and the Stasis Shield");
        assert_eq!(
            unit.regeneration_aura,
            Some(RegenAuraDef {
                radius: 7.0,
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
