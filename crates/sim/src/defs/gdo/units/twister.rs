//! The Twister (`factions/gdo/units/twister.md > Mines`). The Factory trains it ([`RECIPE`], the second of the
//! Factory's `production`), for its Space Crystals and a Supply (the gate's `Reject::InsufficientSupplies` without it).
//! Its machine gun hits air units only (`systems/combat.md > ValidTarget` 3). The mine is a kind of its own
//! (`ObjectKind::Mine`), which it carries in its stock (`crate::stock`) and lays (`OrderKind::LayMine`).

use crate::defs::structures::Recipe;
use crate::defs::units::{
    AttackAttrs, AttackType, FullyConnectedSubtype, MovementAttrs, PurchaseRule, StockDef, TargetDomain, TargetType,
    TurretAttrs, UnitBase, UnitDef,
};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::defs::{ResearchLine, WeaponUpgrade};
use crate::math::PI;
use crate::player::Faction;
use crate::units::{per_sec, per_sec2, secs};

/// `factions/gdo/units/twister.md`: its placeholder stats.
pub(crate) const TWISTER: ObjectDef = ObjectDef {
    kind: ObjectKind::Twister,
    name: "Twister",
    faction: Some(Faction::Gdo),
    category: Category::Unit,
    // Silhouette 104x60 space units: its length along its facing (`systems/units.md > Silhouette Rotation`), turned
    // with the facing (`ObjectDef::silhouette_turns`).
    footprint: Footprint::Silhouette { w: 104.0, h: 60.0 },
    selectable: true,
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    groupable: true,
    sight_range: 6.0,
    max_hp: Some(175.0),
    armor: Armor { point: 1.0 },
    armor_upgrade: super::plating(1.0),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::WheeledVehicle,
        movement: MovementAttrs::FixedTurnRadius {
            minimum_turn_radius: 128.0,
            forward_acceleration: Some(per_sec2(240.0)),
            forward_max_speed: per_sec(240.0),
            reverse_acceleration: Some(per_sec2(384.0)),
            reverse_max_speed: per_sec(192.0),
            deceleration: Some(per_sec2(480.0)),
        },
        turret: Some(TurretAttrs {
            turn_angle: 2.0 * PI,
            turn_rate: per_sec(240.0 * PI / 180.0),
        }),
        attack: Some(AttackAttrs {
            // AttackType FullyConnected (Ranged): a machine-gun type weapon.
            attack_type: AttackType::FullyConnected(FullyConnectedSubtype::Ranged),
            target_domain: TargetDomain::Air,
            // `factions/gdo/units/twister.md > AttackAttributes`.
            target_type: TargetType::SingleTarget,
            // A multi-barrelled gun: each shot is one hit, one shot every 0.625 s.
            damage: 12.0,
            range: 6.0,
            aim_ticks: secs(0.125),
            firing_ticks: secs(0.0625),
            cooldown_ticks: secs(0.21875),
            reload_ticks: secs(0.21875),
            // `factions/gdo/structures/arsenal.md > Research`: Barrel Weapons.
            upgrade: Some(WeaponUpgrade {
                line: ResearchLine::BarrelWeapons,
                per_level: 1e+00,
            }),
            ..AttackAttrs::BASE
        }),
        unit_control_cost: Some(3),
        // `factions/gdo/units/twister.md > Mines`.
        stock: Some(StockDef {
            item: ObjectKind::Mine,
            max: 3,
            start: 3,
            price: 15,
            frames: secs(5.0),
            purchase: PurchaseRule::Queued,
        }),
        ..UnitDef::NONE
    }),
    ..ObjectDef::NONE
};

/// `factions/gdo/structures/factory.md > Produces` and `factions/gdo/units/twister.md > Placeholder stats`: the
/// Twister, with its Supply. In the Factory's `production`, its W.
pub(crate) const RECIPE: Recipe = Recipe {
    kind: ObjectKind::Twister,
    cost: 150,
    frames: secs(15.0),
    requires: &[],
    supplies: 1,
    flux: 0,
    alloys: 0,
    essence: 0,
};

#[cfg(test)]
mod tests {
    use super::super::cycle;
    use super::*;

    /// The placeholder stats: a WheeledVehicle, 104×60, MaxHP 175, PointArmor 1, SightRange 6, Unit Control 3; up to
    /// 240 su a second, slower than the Raptor, on a turn radius of 128 su; a full turret turning 240° a second; a gun
    /// at air only, 12 damage up to 6 grid units, a shot every 0.625 s. Its Factory entry, 150 Space Crystals and 1
    /// Supply in 15 s, is live. Its stock of mines.
    #[test]
    fn the_twister_follows_the_design() {
        let unit = super::super::assert_stat_block(
            ObjectKind::Twister,
            "Twister",
            (104.0, 60.0),
            UnitBase::WheeledVehicle,
            175.0,
            1.0,
            6.0,
            3,
        );
        let raptor = ObjectKind::Raptor.def().unit.as_ref().unwrap();
        assert!(unit.movement.max_speed() == 7.5 && unit.movement.max_speed() < raptor.movement.max_speed());
        let turret = unit.turret.expect("its machine gun's turret");
        assert_eq!(turret.turn_angle, 2.0 * PI);
        assert!((turret.turn_rate.to_degrees() - 7.5).abs() < 1e-4);
        let attack = unit.attack.expect("its machine gun");
        assert_eq!(
            (attack.attack_type, attack.target_domain, attack.target_type),
            (
                AttackType::FullyConnected(FullyConnectedSubtype::Ranged),
                TargetDomain::Air,
                TargetType::SingleTarget
            )
        );
        assert_eq!(
            (attack.damage, attack.range, cycle(&attack)),
            (12.0, 6.0, ((4, 2, 7, 7), 20))
        );
        let stock = StockDef {
            item: ObjectKind::Mine,
            max: 3,
            start: 3,
            price: 15,
            frames: 160,
            purchase: PurchaseRule::Queued,
        };
        assert_eq!(
            unit.stock,
            Some(stock),
            "3 mines, the first 3 free, 15 SC and 160 frames each, queued"
        );
        let recipe = Recipe {
            kind: ObjectKind::Twister,
            cost: 150,
            frames: 480,
            requires: &[],
            supplies: 1,
            flux: 0,
            alloys: 0,
            essence: 0,
        };
        assert_eq!(RECIPE, recipe);
        let factory = ObjectKind::Factory.def().structure.as_ref().unwrap();
        assert_eq!(
            factory.production.and_then(|p| p.recipe(ObjectKind::Twister)),
            Some(&RECIPE)
        );
    }
}
