//! The Demolisher — `factions/colonists/units/demolisher.md`: the Heavy Portal's semi-siege tracked vehicle
//! ([`RECIPE`]). Its ground-only energy beam is held on one target and ramps (`systems/mechanics/damage_ramp.md`), from
//! a narrow turret arc (`crate::combat::turret`), and out-ranges every static anti-ground defence.
//!
//! Not built: the energy-weapon upgrade at the Fusion Core (its research is not in the game).

use crate::defs::structures::Recipe;
use crate::defs::units::{
    AttackAttrs, AttackType, DEFAULT_SPIN_FACTOR, FullyConnectedSubtype, MovementAttrs, RampDef, TargetDomain,
    TargetType, TurretAttrs, UnitBase, UnitDef,
};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::defs::{ArmorUpgrade, ResearchLine, WeaponUpgrade};
use crate::math::PI;
use crate::player::Faction;
use crate::units::{per_sec, per_sec2, secs};

/// The Silhouette's length in su: its footprint's, and the length its treads turn by (`MovementAttrs::spin_rate`).
const LENGTH: f32 = 80.0;

/// `factions/colonists/units/demolisher.md > Placeholder stats`.
pub(crate) const DEMOLISHER: ObjectDef = ObjectDef {
    kind: ObjectKind::Demolisher,
    name: "Demolisher",
    faction: Some(Faction::Colonists),
    category: Category::Unit,
    footprint: Footprint::Silhouette { w: LENGTH, h: 56.0 },
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 8.0,
    max_hp: Some(400.0),
    max_shields: Some(200.0),
    armor: Armor { point: 3.0 },
    // `factions/colonists/units/demolisher.md`: Adaptive Plating
    // (`factions/colonists/structures/structural_analyzer.md > Research`).
    armor_upgrade: Some(ArmorUpgrade {
        line: ResearchLine::AdaptivePlating,
        per_level: Armor { point: 1.0 },
    }),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::TrackedVehicle,
        movement: MovementAttrs::SpeedTurnRadius {
            track_width: 44.0,
            length: LENGTH,
            spin_factor: DEFAULT_SPIN_FACTOR,
            acceleration: Some(per_sec2(76.8)),
            deceleration: Some(per_sec2(256.0)),
            max_speed: per_sec(160.0),
            reverse_max_speed: per_sec(28.0),
        },
        rugged_terrain_defense_bonus: None,
        // `factions/colonists/units/demolisher.md > TurretAttributes`.
        turret: Some(TurretAttrs {
            turn_angle: PI / 3.0,
            turn_rate: per_sec(64.0 * PI / 180.0),
        }),
        // `factions/colonists/units/demolisher.md > AttackAttributes`, with its ramp from the placeholder stats.
        attack: Some(AttackAttrs {
            attack_type: AttackType::FullyConnected(FullyConnectedSubtype::Ranged),
            target_domain: TargetDomain::Ground,
            target_type: TargetType::SingleTarget,
            damage: 6.0,
            range: 8.0,
            aim_ticks: secs(0.125),
            firing_ticks: secs(0.0625),
            cooldown_ticks: secs(0.0625),
            reload_ticks: secs(0.25),
            // Placeholder (`factions/colonists/units/demolisher.md > Placeholder stats`: its ramp's step and cap are
            // to set).
            ramp: Some(RampDef {
                step: 1.2,
                cap: Some(18.0),
            }),
            // `factions/colonists/units/demolisher.md`: Energy Weapons (`factions/colonists/structures/fusion_core.md >
            // Research`).
            upgrade: Some(WeaponUpgrade {
                line: ResearchLine::EnergyWeapons,
                per_level: 1.0,
            }),
            ..AttackAttrs::BASE
        }),
        beacon_capacity_cost: Some(4),
        ..UnitDef::NONE
    }),
    ..ObjectDef::NONE
};

/// `factions/colonists/units/demolisher.md > Placeholder stats`: the Heavy Portal's R, once a Structural Analyzer stands.
pub(crate) const RECIPE: Recipe = Recipe {
    kind: ObjectKind::Demolisher,
    cost: 100,
    frames: secs(25.0),
    requires: &[ObjectKind::StructuralAnalyzer],
    supplies: 0,
    flux: 0,
    alloys: 150,
    essence: 0,
};

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;

    /// The placeholder stats: a TrackedVehicle, 80x56, 400 HP and 200 Shields, armour 3/3, sight 8, 4 Beacon Capacity;
    /// a 60° turret turning 4° a frame; a ground-only beam of 6 over 8 grid units, one hit every 8 frames, ramping by
    /// 1.2 a hit up to 18.
    #[test]
    fn the_demolisher_follows_the_design() {
        let def = ObjectKind::Demolisher.def();
        assert_eq!((def.category, def.faction), (Category::Unit, Some(Faction::Colonists)));
        assert_eq!(def.silhouette(), Some(Vec2::new(80.0, 56.0)));
        assert_eq!(
            (def.max_hp, def.max_shields, def.armor, def.sight_range),
            (Some(400.0), Some(200.0), Armor { point: 3.0 }, 8.0)
        );
        let unit = def.unit.as_ref().unwrap();
        assert_eq!(
            (unit.base, unit.beacon_capacity_cost),
            (UnitBase::TrackedVehicle, Some(4))
        );
        assert!((unit.movement.max_speed() - 5.0).abs() < 1e-4);
        let turret = unit.turret.expect("its turret");
        assert!((turret.turn_angle.to_degrees() - 60.0).abs() < 1e-4);
        assert!((turret.turn_rate.to_degrees() - 2.0).abs() < 1e-4);
        let attack = unit.attack.expect("its beam");
        assert_eq!(attack.target_domain, TargetDomain::Ground);
        assert_eq!((attack.damage, attack.range, attack.min_range), (6.0, 8.0, 0.0));
        assert_eq!(
            (
                attack.aim_ticks,
                attack.firing_ticks,
                attack.cooldown_ticks,
                attack.reload_ticks
            ),
            (4, 2, 2, 8)
        );
        assert_eq!(
            attack.ramp,
            Some(RampDef {
                step: 1.2,
                cap: Some(18.0)
            })
        );
        let heavy = ObjectKind::HeavyPortal.def().structure.as_ref().unwrap();
        assert_eq!(
            heavy.production.and_then(|p| p.recipe(ObjectKind::Demolisher)),
            Some(&RECIPE)
        );
        // `factions/colonists/units/demolisher.md > Placeholder stats`.
        assert_eq!((RECIPE.cost, RECIPE.alloys, RECIPE.frames), (100, 150, 800));
        assert_eq!((RECIPE.supplies, RECIPE.flux, RECIPE.essence), (0, 0, 0));
    }
}
