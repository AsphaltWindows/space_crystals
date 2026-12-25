//! The Prospector (`factions/gdo/units/prospector.md`). Its deploy (`> Deploy into Outpost (ability)`) follows the
//! vehicle deploy model, in its targeted form: it drives to a site and becomes the Outpost there. The Factory trains
//! it by [`RECIPE`].

use crate::defs::structures::Recipe;
use crate::defs::units::{DEFAULT_SPIN_FACTOR, MovementAttrs, UnitBase, UnitDef};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind, VehicleDeploy};
use crate::player::Faction;
use crate::units::{per_sec, per_sec2, secs};

/// The Silhouette's length in su: its footprint's, and the length its treads turn by (`MovementAttrs::spin_rate`).
const LENGTH: f32 = 160.0;

/// `factions/gdo/units/prospector.md`: its placeholder stats.
pub(crate) const PROSPECTOR: ObjectDef = ObjectDef {
    kind: ObjectKind::Prospector,
    name: "Prospector",
    faction: Some(Faction::Gdo),
    category: Category::Unit,
    // Its length along its facing (`systems/units.md > Silhouette Rotation`), turned with the facing
    // (`ObjectDef::silhouette_turns`).
    footprint: Footprint::Silhouette { w: LENGTH, h: 104.0 },
    selectable: true,
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    groupable: true,
    sight_range: 6.0,
    max_hp: Some(300.0),
    armor: Armor { point: 2.0 },
    armor_upgrade: super::plating(1.0),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::TrackedVehicle,
        // SpeedTurnRadiusMovement: its spin is its length's (`MovementAttrs::spin_rate`).
        movement: MovementAttrs::SpeedTurnRadius {
            track_width: 88.0,
            length: LENGTH,
            spin_factor: DEFAULT_SPIN_FACTOR,
            acceleration: Some(per_sec2(106.7)),
            deceleration: Some(per_sec2(320.0)),
            max_speed: per_sec(160.0),
            reverse_max_speed: per_sec(160.0),
        },
        attack: None,
        unit_control_cost: Some(3),
        // `factions/gdo/units/prospector.md > Deploy into Outpost (ability)`: the targeted form.
        vehicle_deploy: Some(VehicleDeploy {
            into: ObjectKind::Outpost,
            frames: secs(5.0),
            targeted: true,
            advances: false,
        }),
        ..UnitDef::NONE
    }),
    ..ObjectDef::NONE
};

/// `factions/gdo/structures/factory.md > Produces` and `> Placeholder stats` of `factions/gdo/units/prospector.md`: the
/// Prospector behind Advanced Mechanics, its Unit Prerequisite, with its Supplies. In the Factory's list.
pub(crate) const RECIPE: Recipe = Recipe {
    kind: ObjectKind::Prospector,
    cost: 200,
    frames: secs(25.0),
    requires: &[ObjectKind::AdvancedMechanics],
    supplies: 8,
    flux: 0,
    alloys: 0,
    essence: 0,
};

#[cfg(test)]
mod tests {
    use super::*;

    /// The placeholder stats: a TrackedVehicle, 160×104 (planned two tiles wide), MaxHP 300, PointArmor 2 and its
    /// FullArmor by the area rule (about 58.1), SightRange 6, Unit Control 3; up to 5 su a tick both ways, spinning
    /// about 135° a second at rest; no weapon, no turret; it deploys into the Outpost at a site of its choosing in 160
    /// frames. Its Factory entry is 200 Space Crystals and 8 Supplies in 800 frames behind Advanced Mechanics.
    #[test]
    fn the_prospector_follows_the_design() {
        let unit = super::super::assert_stat_block(
            ObjectKind::Prospector,
            "Prospector",
            (160.0, 104.0),
            UnitBase::TrackedVehicle,
            300.0,
            2.0,
            6.0,
            3,
        );
        let def = ObjectKind::Prospector.def();
        let full = crate::combat::full_armor(def.armor.point, def.area());
        assert!((full - 58.1).abs() < 0.05, "FullArmor about 58.1: {full}");
        assert_eq!(unit.movement.max_speed(), 5.0);
        assert_eq!(
            unit.movement.reverse_speed().map(|reverse| reverse.max_speed),
            Some(5.0)
        );
        let spin = unit.movement.spin_rate().expect("a tracked spin").to_degrees() * 32.0;
        assert!((spin - 135.0).abs() < 0.5, "about 135° a second: {spin}");
        let silhouette = ObjectKind::Prospector.def().silhouette().expect("a Silhouette");
        assert_eq!(crate::nav::size_class(silhouette), 2, "too wide for one-tile gaps");
        assert_eq!((unit.attack, unit.turret, unit.deploy), (None, None, None));
        let row = VehicleDeploy {
            into: ObjectKind::Outpost,
            frames: 160,
            targeted: true,
            advances: false,
        };
        assert_eq!(unit.vehicle_deploy, Some(row));
        let recipe = Recipe {
            kind: ObjectKind::Prospector,
            cost: 200,
            frames: 800,
            requires: &[ObjectKind::AdvancedMechanics],
            supplies: 8,
            flux: 0,
            alloys: 0,
            essence: 0,
        };
        assert_eq!(RECIPE, recipe);
    }
}
