//! The Talon — `factions/colonists/units/talon.md`: the Star Portal's combat glider ([`RECIPE`]). It flies by its
//! numbers (`crate::movement::glider`), keeps apart from other air units by its SeparationRadius
//! (`crate::movement::air`), and fires plasma bolts that can't miss from a turret arc. It never lands and never
//! rearms. Its energy-weapon upgrade (the Fusion Core's research) isn't in the game.

use crate::defs::structures::Recipe;
use crate::defs::units::{
    AttackAttrs, AttackType, FullyConnectedSubtype, MovementAttrs, TargetDomain, TargetType, TurretAttrs, UnitBase,
    UnitDef,
};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::defs::{ArmorUpgrade, ResearchLine, WeaponUpgrade};
use crate::math::PI;
use crate::player::Faction;
use crate::units::{per_sec, per_sec2, secs};

/// `factions/colonists/units/talon.md > Movement`: its placeholder stats.
pub(crate) const TALON: ObjectDef = ObjectDef {
    kind: ObjectKind::Talon,
    name: "Talon",
    faction: Some(Faction::Colonists),
    category: Category::Unit,
    footprint: Footprint::Silhouette { w: 48.0, h: 40.0 },
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 10.0,
    max_hp: Some(100.0),
    max_shields: Some(60.0),
    armor: Armor { point: 1.0 },
    // `factions/colonists/units/talon.md`: Adaptive Spaceframes
    // (`factions/colonists/structures/structural_analyzer.md > Research`).
    armor_upgrade: Some(ArmorUpgrade {
        line: ResearchLine::AdaptiveSpaceframes,
        per_level: Armor { point: 1.0 },
    }),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::Glider,
        movement: MovementAttrs::Glider {
            idle_speed: per_sec(80.0),
            max_speed: per_sec(176.0),
            acceleration: Some(per_sec2(128.0)),
            deceleration: Some(per_sec2(128.0)),
            max_centripetal_acceleration: per_sec2(102.4),
            idle_circle_gu: Some(1.5),
        },
        rugged_terrain_defense_bonus: None,
        // `> TurretAttributes`.
        turret: Some(TurretAttrs {
            turn_angle: PI / 3.0,
            turn_rate: per_sec(128.0 * PI / 180.0),
        }),
        // `> AttackAttributes`: no ammo, so it never returns to rearm.
        attack: Some(AttackAttrs {
            attack_type: AttackType::FullyConnected(FullyConnectedSubtype::Ranged),
            target_domain: TargetDomain::Universal,
            target_type: TargetType::SingleTarget,
            damage: 8.0,
            range: 5.0,
            aim_ticks: secs(0.125),
            firing_ticks: secs(0.0625),
            cooldown_ticks: secs(0.125),
            reload_ticks: secs(0.3125),
            // `factions/colonists/units/talon.md`: Energy Weapons (`factions/colonists/structures/fusion_core.md >
            // Research`).
            upgrade: Some(WeaponUpgrade {
                line: ResearchLine::EnergyWeapons,
                per_level: 1.0,
            }),
            ..AttackAttrs::BASE
        }),
        beacon_capacity_cost: Some(3),
        separation_radius: Some(56.0),
        ..UnitDef::NONE
    }),
    ..ObjectDef::NONE
};

/// `factions/colonists/units/talon.md > Placeholder stats`: the Star Portal's Q.
pub(crate) const RECIPE: Recipe = Recipe {
    kind: ObjectKind::Talon,
    cost: 100,
    frames: secs(25.0),
    requires: &[],
    supplies: 0,
    flux: 0,
    alloys: 25,
    essence: 50,
};

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;
    use crate::defs::Domain;

    /// The placeholder stats: a 48x40 Glider in the air, 100 HP and 60 Shields, armor 1/1, sight 10, 3 Beacon Capacity,
    /// SeparationRadius 56; GliderMovement of 5 to 11 su a frame; a 60° turret turning 8° a frame; a plasma bolt that
    /// can't miss, at air and ground, 8 damage up to 5 grid units, a bolt every 10 frames.
    #[test]
    fn the_talon_follows_the_design() {
        let def = ObjectKind::Talon.def();
        assert_eq!((def.category, def.faction), (Category::Unit, Some(Faction::Colonists)));
        assert_eq!(def.silhouette(), Some(Vec2::new(48.0, 40.0)));
        assert_eq!(
            (def.max_hp, def.max_shields, def.armor, def.sight_range),
            (Some(100.0), Some(60.0), Armor { point: 1.0 }, 10.0)
        );
        let unit = def.unit.as_ref().unwrap();
        assert_eq!((unit.base, unit.base_def().domain), (UnitBase::Glider, Domain::Air));
        assert_eq!(
            (unit.beacon_capacity_cost, unit.separation_radius),
            (Some(3), Some(56.0))
        );
        assert!((unit.movement.max_speed() - 5.5).abs() < 1e-4);
        let turret = unit.turret.expect("a turret");
        assert!((turret.turn_angle.to_degrees() - 60.0).abs() < 1e-4);
        assert!((turret.turn_rate.to_degrees() - 4.0).abs() < 1e-4);
        let attack = unit.attack.expect("its bolt");
        assert_eq!(
            (attack.attack_type, attack.target_domain, attack.damage, attack.range),
            (
                AttackType::FullyConnected(FullyConnectedSubtype::Ranged),
                TargetDomain::Universal,
                8.0,
                5.0
            )
        );
        assert_eq!(
            (
                attack.aim_ticks,
                attack.firing_ticks,
                attack.cooldown_ticks,
                attack.reload_ticks
            ),
            (4, 2, 4, 10)
        );
        assert_eq!((RECIPE.cost, RECIPE.frames, RECIPE.requires), (100, 800, &[][..]));
        assert_eq!(
            (RECIPE.supplies, RECIPE.flux, RECIPE.alloys, RECIPE.essence),
            (0, 0, 25, 50)
        );
    }
}
