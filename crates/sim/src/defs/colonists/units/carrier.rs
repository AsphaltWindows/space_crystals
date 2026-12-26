//! The Carrier — `factions/colonists/units/carrier.md`: the Star Portal's unarmed hovering support ship for Talons
//! ([`RECIPE`]), a Hangar carrier (`systems/mechanics/carrying.md > Hangar carrier`, `crate::carry`) that takes Talons
//! aboard in flight and throws them out alive when it is destroyed, with a Shield Regeneration Aura for its owner's air
//! units (`crate::regeneration_aura`) and a service aboard that repairs and charges its Talons
//! (`crate::service_aboard`).

use crate::defs::structures::Recipe;
use crate::defs::units::{CarrierArchetype, CarrierDef, MovementAttrs, Places, UnitBase, UnitDef};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind, RegenAuraDef, ServiceAboardDef, TargetDomain};
use crate::defs::{ArmorUpgrade, ResearchLine};
use crate::math::PI;
use crate::player::Faction;
use crate::units::{per_sec, per_sec2, secs};

/// `factions/colonists/units/carrier.md`: a HoverCraft in the air, unarmed, carrying Talons.
pub(crate) const CARRIER: ObjectDef = ObjectDef {
    kind: ObjectKind::Carrier,
    name: "Carrier",
    faction: Some(Faction::Colonists),
    category: Category::Unit,
    // `factions/colonists/units/carrier.md > Placeholder stats`
    footprint: Footprint::Silhouette { w: 112.0, h: 112.0 },
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 9.0,
    max_hp: Some(600.0),
    max_shields: Some(400.0),
    armor: Armor { point: 2.0 },
    // `factions/colonists/units/carrier.md`: Adaptive Spaceframes
    // (`factions/colonists/structures/structural_analyzer.md > Research`).
    armor_upgrade: Some(ArmorUpgrade {
        line: ResearchLine::AdaptiveSpaceframes,
        per_level: Armor { point: 1.0 },
    }),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::HoverCraft,
        // `factions/colonists/units/carrier.md > Placeholder stats`: UnitBaseAttributes[HoverCraft].
        movement: MovementAttrs::Drag {
            forward_acceleration: per_sec2(76.8),
            omni_directional_acceleration: per_sec2(25.6),
            drag_ratio: per_sec(1.6),
            turn_rate: per_sec(64.0 * PI / 180.0),
        },
        turret: None,
        attack: None,
        beacon_capacity_cost: Some(6),
        separation_radius: Some(120.0),
        // `factions/colonists/units/carrier.md > Carrying Talons`, `factions/colonists/units/carrier.md > Destroyed`,
        // `factions/colonists/units/carrier.md > Placeholder stats` (Launch Talons).
        carries: Some(CarrierDef {
            capacity: 6,
            places: &[Places {
                base: UnitBase::Glider,
                places: 1,
            }],
            only: &[ObjectKind::Talon],
            archetype: CarrierArchetype::Hangar {
                launch_interval: secs(0.5),
                passengers_survive: true,
            },
            rear: false,
            paradrop: None,
        }),
        // `factions/colonists/units/carrier.md > Shield Regeneration Aura`, `factions/colonists/units/carrier.md >
        // Placeholder stats` (Aura).
        regeneration_aura: Some(RegenAuraDef {
            radius: 6.0,
            bonus: 2.0,
            affects: TargetDomain::Air,
        }),
        // `factions/colonists/units/carrier.md > Service aboard`, `factions/colonists/units/carrier.md > Placeholder
        // stats` (Repair, Charging).
        service_aboard: Some(ServiceAboardDef {
            repair_per_second: 10.0,
            charge_frames: secs(8.0),
            overcharge: ObjectKind::ShieldBattery,
        }),
        ..UnitDef::NONE
    }),
    ..ObjectDef::NONE
};

/// `factions/colonists/structures/star_portal.md > Produces` and `factions/colonists/units/carrier.md > Unit
/// Prerequisite`: the Star Portal's W; a Navigation Spire must stand.
pub(crate) const RECIPE: Recipe = Recipe {
    kind: ObjectKind::Carrier,
    cost: 0,
    frames: secs(60.0),
    requires: &[ObjectKind::NavigationSpire],
    supplies: 0,
    flux: 150,
    alloys: 250,
    essence: 0,
};

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;
    use crate::defs::Domain;

    /// `factions/colonists/units/carrier.md > Placeholder stats`,
    /// `factions/colonists/units/carrier.md > Carrying Talons`,
    /// `factions/colonists/units/carrier.md > Destroyed`.
    #[test]
    fn the_carrier_follows_the_design() {
        let def = ObjectKind::Carrier.def();
        assert_eq!((def.category, def.faction), (Category::Unit, Some(Faction::Colonists)));
        assert_eq!(def.silhouette(), Some(Vec2::new(112.0, 112.0)));
        assert_eq!(
            (def.max_hp, def.max_shields, def.armor, def.sight_range, def.groupable),
            (Some(600.0), Some(400.0), Armor { point: 2.0 }, 9.0, true)
        );
        let unit = def.unit.as_ref().unwrap();
        assert_eq!((unit.base, unit.domain()), (UnitBase::HoverCraft, Domain::Air));
        assert_eq!(
            (
                unit.attack,
                unit.turret,
                unit.beacon_capacity_cost,
                unit.separation_radius
            ),
            (None, None, Some(6), Some(120.0))
        );
        let MovementAttrs::Drag {
            forward_acceleration,
            omni_directional_acceleration,
            drag_ratio,
            turn_rate,
        } = unit.movement
        else {
            panic!("a HoverCraft's movement");
        };
        assert_eq!(
            (forward_acceleration, omni_directional_acceleration, drag_ratio),
            (0.075, 0.025, 0.05)
        );
        assert!((turn_rate.to_degrees() - 2.0).abs() < 1e-4);
        // Top speed: its two accelerations over its DragRatio (`systems/units.md > DragMovement`).
        assert!(
            (unit.movement.max_speed() - 2.0).abs() < 1e-3,
            "{}",
            unit.movement.max_speed()
        );
        let hold = unit.carries.expect("a hold");
        assert_eq!(
            (hold.capacity, hold.places_of(UnitBase::Glider), hold.only),
            (6, Some(1), &[ObjectKind::Talon][..])
        );
        assert_eq!(
            hold.archetype,
            CarrierArchetype::Hangar {
                launch_interval: 16,
                passengers_survive: true
            }
        );
        assert!(def.hold.is_none(), "no Eject All: the only way out is its Launch");
        assert_eq!(
            unit.regeneration_aura,
            Some(RegenAuraDef {
                radius: 6.0,
                bonus: 2.0,
                affects: TargetDomain::Air
            })
        );
        assert_eq!(
            unit.service_aboard,
            Some(ServiceAboardDef {
                repair_per_second: 10.0,
                charge_frames: 256,
                overcharge: ObjectKind::ShieldBattery
            })
        );
        // The type it names casts an Overcharge: the amount and time a Charged Talon gains on leaving.
        assert!(crate::service_aboard::overcharge(unit.service_aboard.as_ref().unwrap()).is_some());
        assert_eq!(
            (RECIPE.cost, RECIPE.frames, RECIPE.requires),
            (0, 1920, &[ObjectKind::NavigationSpire][..])
        );
        assert_eq!(
            (RECIPE.supplies, RECIPE.flux, RECIPE.alloys, RECIPE.essence),
            (0, 150, 250, 0)
        );
    }
}
