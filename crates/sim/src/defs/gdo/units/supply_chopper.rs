//! The Supply Chopper (`factions/gdo/units/supply_chopper.md`). The Supply Tower produces it ([`RECIPE`]); it carries
//! Supplies from the stations to the towers and lands on both (`crate::supply_run`). It is a Landing carrier too
//! (`factions/gdo/units/supply_chopper.md > Unit Transport`, `crate::carry`).

use crate::defs::structures::Recipe;
use crate::defs::units::{CarrierArchetype, CarrierDef, LandingDef, MovementAttrs, Places, UnitBase, UnitDef};
use crate::defs::{Armor, Category, Footprint, HoldDef, ObjectDef, ObjectKind, SupplyChopperDef};
use crate::math::PI;
use crate::player::Faction;
use crate::units::{per_sec, per_sec2, secs};

/// `factions/gdo/units/supply_chopper.md`.
pub(crate) const SUPPLY_CHOPPER: ObjectDef = ObjectDef {
    kind: ObjectKind::SupplyChopper,
    name: "Supply Chopper",
    faction: Some(Faction::Gdo),
    category: Category::Unit,
    footprint: Footprint::Silhouette { w: 60.0, h: 60.0 },
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 5.0,
    max_hp: Some(150.0),
    armor: Armor { point: 1.0 },
    armor_upgrade: super::airframes(1.0),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::HoverCraft,
        // `> UnitBaseAttributes[HoverCraft]`: the DragMovement numbers.
        movement: MovementAttrs::Drag {
            forward_acceleration: per_sec2(230.4),
            omni_directional_acceleration: per_sec2(25.6),
            drag_ratio: per_sec(1.6),
            turn_rate: per_sec(160.0 * PI / 180.0),
        },
        turret: None,
        attack: None,
        // `factions/gdo/units/supply_chopper.md > UnitControlCost`: a designer placeholder.
        unit_control_cost: Some(2),
        // `factions/gdo/units/supply_chopper.md > SeparationRadius`: a designer placeholder.
        separation_radius: Some(68.0),
        // `> Unit Transport`: landing and taking off take as long as at the Airfield (`crate::supply_run`,
        // `crate::landing`).
        landing: Some(LandingDef {
            landing_ticks: secs(1.0),
            takeoff_ticks: secs(1.0),
            runway: false,
        }),
        // `> Cargo` and `> Unit Transport`. A vehicle of any base (`Transit::Vehicles`) takes all 4 places.
        carries: Some(CarrierDef {
            capacity: 4,
            places: &[
                Places {
                    base: UnitBase::LightInfantry,
                    places: 1,
                },
                Places {
                    base: UnitBase::HeavyInfantry,
                    places: 1,
                },
                Places {
                    base: UnitBase::WheeledVehicle,
                    places: 4,
                },
                Places {
                    base: UnitBase::TrackedVehicle,
                    places: 4,
                },
                Places {
                    base: UnitBase::DrillUnit,
                    places: 4,
                },
                Places {
                    base: UnitBase::HoverVehicle,
                    places: 4,
                },
                Places {
                    base: UnitBase::Mech,
                    places: 4,
                },
            ],
            archetype: CarrierArchetype::Landing { load: true },
            ..CarrierDef::NONE
        }),
        supply_chopper: Some(SupplyChopperDef {}),
        ..UnitDef::NONE
    }),
    // Its passengers die with it (`systems/mechanics/carrying.md`).
    hold: Some(HoldDef::CARRIER),
    ..ObjectDef::NONE
};

/// `factions/gdo/economy.md > SupplyTower > Produces`: the Supply Chopper. In the Supply Tower's list
/// (`crate::defs::gdo::structures::supply_tower`).
pub(crate) const RECIPE: Recipe = Recipe {
    kind: ObjectKind::SupplyChopper,
    cost: 100,
    frames: secs(10.0),
    requires: &[],
    supplies: 0,
    flux: 0,
    alloys: 0,
    essence: 0,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::defs::Domain;

    /// The stats: a HoverCraft in the air, 60×60, MaxHP 150, armour 1/1, SightRange 5, Unit Control 2 (a placeholder);
    /// DragMovement to a top speed of 10 su a frame, turning 10° a frame; unarmed, with no turret; a SeparationRadius
    /// of 68 su, more than its Silhouette; it lands and takes off in 16 frames. Its Supply Tower entry is
    /// 100 Space Crystals and 160 frames.
    #[test]
    fn the_supply_chopper_follows_the_design() {
        let unit = super::super::assert_stat_block(
            ObjectKind::SupplyChopper,
            "Supply Chopper",
            (60.0, 60.0),
            UnitBase::HoverCraft,
            150.0,
            1.0,
            5.0,
            2,
        );
        assert_eq!(unit.base_def().domain, Domain::Air);
        assert!((unit.movement.max_speed() - 5.0).abs() < 1e-4);
        assert!((unit.movement.turn_rate().unwrap().to_degrees() - 5.0).abs() < 1e-4);
        assert_eq!(
            (unit.attack, unit.turret, unit.separation_radius),
            (None, None, Some(68.0))
        );
        let recipe = Recipe {
            kind: ObjectKind::SupplyChopper,
            cost: 100,
            frames: 320,
            requires: &[],
            supplies: 0,
            flux: 0,
            alloys: 0,
            essence: 0,
        };
        assert_eq!(RECIPE, recipe);
        assert_eq!(unit.supply_chopper, Some(SupplyChopperDef {}));
        let lands = LandingDef {
            landing_ticks: 32,
            takeoff_ticks: 32,
            runway: false,
        };
        assert_eq!(unit.landing, Some(lands));
    }
}
