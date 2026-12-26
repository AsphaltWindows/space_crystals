//! The Lancer — `factions/colonists/units/lancer.md`: the Heavy Portal's fast hover vehicle ([`RECIPE`]). It slides on
//! DragMovement (`crate::movement::drag`), fires a ramping beam (`systems/mechanics/damage_ramp.md`) from a narrow
//! turret arc, so it stops with its target in Range and turns its hull to it (`crate::combat::turret`).

use crate::defs::structures::Recipe;
use crate::defs::units::{
    AttackAttrs, AttackType, FullyConnectedSubtype, MovementAttrs, RampDef, TargetDomain, TargetType, TurretAttrs,
    UnitBase, UnitDef,
};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::defs::{ArmorUpgrade, ResearchLine, WeaponUpgrade};
use crate::math::PI;
use crate::player::Faction;
use crate::units::{per_sec, per_sec2, secs};

/// `factions/colonists/units/lancer.md > Placeholder stats`.
pub(crate) const LANCER: ObjectDef = ObjectDef {
    kind: ObjectKind::Lancer,
    name: "Lancer",
    faction: Some(Faction::Colonists),
    category: Category::Unit,
    // A near-ellipse: its length along its facing, its width across it (`Footprint::oval`), turned with the facing
    // (`ObjectDef::silhouette_turns`).
    footprint: Footprint::oval(84.0, 60.0),
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 6.0,
    max_hp: Some(80.0),
    max_shields: Some(20.0),
    armor: Armor { point: 0.0 },
    // `factions/colonists/units/lancer.md`: Adaptive Plating (`factions/colonists/structures/structural_analyzer.md >
    // Research`).
    armor_upgrade: Some(ArmorUpgrade {
        line: ResearchLine::AdaptivePlating,
        per_level: Armor { point: 1.0 },
    }),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::HoverVehicle,
        // UnitBaseAttributes[HoverVehicle], the three DragMovement numbers.
        movement: MovementAttrs::Drag {
            forward_acceleration: per_sec2(448.0),
            omni_directional_acceleration: per_sec2(32.0),
            drag_ratio: per_sec(1.5),
            turn_rate: per_sec(240.0 * PI / 180.0),
        },
        rugged_terrain_defense_bonus: None,
        // `factions/colonists/units/lancer.md > TurretAttributes`.
        turret: Some(TurretAttrs {
            turn_angle: PI / 6.0,
            turn_rate: per_sec(480.0 * PI / 180.0),
        }),
        // `factions/colonists/units/lancer.md > AttackAttributes`.
        attack: Some(AttackAttrs {
            attack_type: AttackType::FullyConnected(FullyConnectedSubtype::Ranged),
            target_domain: TargetDomain::Ground,
            target_type: TargetType::SingleTarget,
            damage: 1.0,
            range: 2.0,
            aim_ticks: secs(0.0625),
            firing_ticks: secs(0.0625),
            cooldown_ticks: secs(0.0625),
            reload_ticks: secs(0.5625),
            ramp: Some(RampDef { step: 1.0, cap: None }),
            // `factions/colonists/units/lancer.md`: Energy Weapons (`factions/colonists/structures/fusion_core.md >
            // Research`).
            upgrade: Some(WeaponUpgrade {
                line: ResearchLine::EnergyWeapons,
                per_level: 1.0,
            }),
            ..AttackAttrs::BASE
        }),
        beacon_capacity_cost: Some(2),
        ..UnitDef::NONE
    }),
    ..ObjectDef::NONE
};

/// `factions/colonists/units/lancer.md > Placeholder stats`: the Heavy Portal's Q.
pub(crate) const RECIPE: Recipe = Recipe {
    kind: ObjectKind::Lancer,
    cost: 175,
    frames: secs(15.0),
    requires: &[],
    supplies: 0,
    flux: 0,
    alloys: 0,
    essence: 0,
};

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;
    use crate::defs::MovementModel;

    /// The placeholder stats: a HoverVehicle, an 84x60 oval, 80 HP and 20 Shields, armour 0/0, sight 6, 2 Beacon
    /// Capacity; DragMovement of equilibrium 10 su a tick (320 su/s); a hull turning 7.5° a tick; a 30° turret turning
    /// 15° a tick; a ground-only beam over 2 grid units, ramping from 1 by 1 a hit without a cap, one hit every 12
    /// frames. Its Heavy Portal entry is the first of its list.
    #[test]
    fn the_lancer_follows_the_design() {
        let def = ObjectKind::Lancer.def();
        assert_eq!((def.category, def.faction), (Category::Unit, Some(Faction::Colonists)));
        assert_eq!(def.footprint, Footprint::oval(84.0, 60.0), "length, width");
        assert_eq!(def.silhouette(), Some(Vec2::new(84.0, 60.0)));
        // Its polygon's vertices at its front and its side lie on the ellipse's axes: 42 along the facing, 30 across.
        let outline = def.outline().expect("a near-ellipse");
        assert_eq!((outline[0], outline[6]), (Vec2::new(42.0, 0.0), Vec2::new(0.0, 30.0)));
        // Its polygon is its 24-gon on the ellipse, 12 sin 15° × 42 × 30 su² (about 3913); its area for its FullArmor
        // is the ellipse's own, π × 42 × 30 (about 3958). At PointArmor 1, one level of Adaptive Plating, its FullArmor
        // is that over the light infantry circle's π × 13.5² (`systems/units.md > FullArmor`,
        // `combat::LIGHT_INFANTRY_AREA`): 42 × 30 / 13.5², about 6.914, the design's about-figure.
        let polygon = crate::shape::Shape::polygon(Vec2::ZERO, outline, Vec2::X).area();
        assert!(
            (polygon - 12.0 * crate::math::sin(15f32.to_radians()) * 42.0 * 30.0).abs() < 0.5,
            "{polygon}"
        );
        assert_eq!(def.area(), crate::math::PI * 42.0 * 30.0);
        let plating = def.armor_upgrade.expect("Adaptive Plating").per_level.point;
        assert_eq!(def.armor.point + plating, 1.0);
        assert!((crate::combat::full_armor(def.armor.point + plating, def.area()) - 6.914).abs() < 1e-3);
        assert_eq!(
            (def.max_hp, def.max_shields, def.armor, def.sight_range),
            (Some(80.0), Some(20.0), Armor { point: 0.0 }, 6.0)
        );
        assert_eq!((def.destructible, def.groupable, def.selectable), (true, true, true));
        let unit = def.unit.as_ref().unwrap();
        assert_eq!(
            (unit.base, unit.beacon_capacity_cost),
            (UnitBase::HoverVehicle, Some(2))
        );
        assert_eq!(unit.movement.model(), MovementModel::Drag);
        assert!((unit.movement.max_speed() - 10.0).abs() < 1e-4);
        assert_eq!(unit.movement.turn_rate(), Some(PI / 24.0));
        // Its hull turns 180° in 24 ticks, 0.75 s.
        assert!((PI / unit.movement.turn_rate().unwrap() - 24.0).abs() < 1e-3);
        let turret = unit.turret.expect("its beam's turret");
        assert!((turret.turn_angle.to_degrees() - 30.0).abs() < 1e-4);
        assert!((turret.turn_rate.to_degrees() - 15.0).abs() < 1e-4);
        let attack = unit.attack.expect("its beam");
        assert_eq!(
            (attack.attack_type, attack.target_domain, attack.target_type),
            (
                AttackType::FullyConnected(FullyConnectedSubtype::Ranged),
                TargetDomain::Ground,
                TargetType::SingleTarget
            )
        );
        assert_eq!(
            (
                attack.damage,
                attack.ramp,
                attack.falloff,
                attack.range,
                attack.min_range
            ),
            (1.0, Some(RampDef { step: 1.0, cap: None }), None, 2.0, 0.0)
        );
        assert_eq!(
            (
                attack.aim_ticks,
                attack.firing_ticks,
                attack.cooldown_ticks,
                attack.reload_ticks
            ),
            (2, 2, 2, 18)
        );
        let heavy = ObjectKind::HeavyPortal.def().structure.as_ref().unwrap();
        assert_eq!(
            heavy.production.and_then(|p| p.recipe(ObjectKind::Lancer)),
            Some(&RECIPE)
        );
    }
}
