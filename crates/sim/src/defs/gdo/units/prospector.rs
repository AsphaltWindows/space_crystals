//! The Prospector (`factions/gdo/units/prospector.md`). Its deploy (`> Deploy into Outpost (ability)`) follows the
//! vehicle deploy model, in its targeted form: it drives to a site and becomes the Outpost there. The Factory trains
//! it by [`RECIPE`].

use crate::defs::structures::Recipe;
use crate::defs::units::{MovementAttrs, UnitBase, UnitDef};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind, VehicleDeploy};
use crate::player::Faction;
use crate::units::{per_sec, per_sec2, secs};

/// `factions/gdo/units/prospector.md`: its placeholder stats.
pub(crate) const PROSPECTOR: ObjectDef = ObjectDef {
    kind: ObjectKind::Prospector,
    name: "Prospector",
    faction: Some(Faction::Gdo),
    category: Category::Unit,
    // Silhouette 64x48 space units: its length along its facing (`systems/units.md > Silhouette Rotation`), turned with
    // the facing (`ObjectDef::silhouette_turns`).
    footprint: Footprint::Silhouette { w: 64.0, h: 48.0 },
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
        // SpeedTurnRadiusMovement: it spins about 12.7° a frame.
        movement: MovementAttrs::SpeedTurnRadius {
            track_width: 36.0,
            acceleration: Some(per_sec2(102.4)),
            deceleration: Some(per_sec2(256.0)),
            max_speed: per_sec(64.0),
            reverse_max_speed: per_sec(32.0),
        },
        attack: None,
        unit_control_cost: Some(2),
        // `factions/gdo/units/prospector.md > Deploy into Outpost (ability)`: the targeted form.
        vehicle_deploy: Some(VehicleDeploy {
            into: ObjectKind::Outpost,
            frames: secs(4.0),
            targeted: true,
        }),
        ..UnitDef::NONE
    }),
    ..ObjectDef::NONE
};

/// `factions/gdo/structures/factory.md > Produces` and `> Placeholder stats` of `factions/gdo/units/prospector.md`: the
/// Prospector behind Advanced Mechanics, its Unit Prerequisite, with its Supplies. In the Factory's list.
pub(crate) const RECIPE: Recipe = Recipe {
    kind: ObjectKind::Prospector,
    cost: 300,
    frames: secs(30.0),
    requires: &[ObjectKind::AdvancedMechanics],
    supplies: 8,
    flux: 0,
    alloys: 0,
    essence: 0,
};

#[cfg(test)]
mod tests {
    use super::*;

    /// The placeholder stats: a TrackedVehicle, 64×48, MaxHP 300, armour 2/2, SightRange 6, Unit Control 2; up to 4 su
    /// a frame, spinning about 12.7° a frame at rest; no weapon, no turret; it deploys into the Outpost at a site of its
    /// choosing in 64 frames. Its Factory entry is 300 Space Crystals and 8 Supplies in 480 frames behind Advanced
    /// Mechanics.
    #[test]
    fn the_prospector_follows_the_design() {
        let unit = super::super::assert_stat_block(
            ObjectKind::Prospector,
            "Prospector",
            (64.0, 48.0),
            UnitBase::TrackedVehicle,
            300.0,
            2.0,
            6.0,
            2,
        );
        assert_eq!(unit.movement.max_speed(), 2.0);
        assert!((unit.movement.spin_rate().unwrap().to_degrees() - 6.35).abs() < 0.05);
        assert_eq!((unit.attack, unit.turret, unit.deploy), (None, None, None));
        let row = VehicleDeploy {
            into: ObjectKind::Outpost,
            frames: 128,
            targeted: true,
        };
        assert_eq!(unit.vehicle_deploy, Some(row));
        let recipe = Recipe {
            kind: ObjectKind::Prospector,
            cost: 300,
            frames: 960,
            requires: &[ObjectKind::AdvancedMechanics],
            supplies: 8,
            flux: 0,
            alloys: 0,
            essence: 0,
        };
        assert_eq!(RECIPE, recipe);
    }
}
