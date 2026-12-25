//! The Supply Tower (`factions/gdo/economy.md > SupplyTower`). The Deployment Center constructs it ([`RECIPE`]); it
//! produces Supply Choppers (`> Produces`), comes with one, attached, and takes their Supplies (`crate::supply_run`).

use crate::defs::gdo::units::supply_chopper;
use crate::defs::structures::{
    ExitRule, HealDef, HealRate, HealWho, ProductionDef, Recipe, StructureDef, SymmetryType,
};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind, SupplyTowerDef};
use crate::player::Faction;
use crate::units::secs;

/// `factions/gdo/economy.md > SupplyTower`.
pub(crate) const SUPPLY_TOWER: ObjectDef = ObjectDef {
    kind: ObjectKind::SupplyTower,
    name: "Supply Tower",
    faction: Some(Faction::Gdo),
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 3, h: 3 },
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 4.0,
    max_hp: Some(400.0),
    armor: Armor { point: 1.0 },
    armor_upgrade: super::reinforced(),
    needs_flat_ground: true,
    structure: Some(StructureDef {
        symmetry: SymmetryType::AAAA,
        build_radius_extension: 1,
        power: -15,
        // Counted by `crate::tech`, wherever the Radar Station is constructed.
        requires: &[ObjectKind::RadarStation],
        // `> Produces`: the Supply Chopper. **Placeholder (not in the design: where a new chopper appears)**: in the
        // air over the tower's centre (`ExitRule::Pad` with no Airfield's slots, `Sim::release_onto_slot`), its spot
        // being its attached chopper's.
        production: Some(ProductionDef {
            exits: ExitRule::Pad,
            recipes: &[supply_chopper::RECIPE],
            recruitment: None,
            augment: &[],
            default_rally: None,
            rally_aboard: false,
        }),
        // `> On Placement` and `> Landing and Attachment` (`crate::supply_run`).
        supply_tower: Some(SUPPLY_LOOP),
        // `> Landing and Attachment`: its attached chopper, at no cost, at the repairers' rate.
        heals: Some(HealDef {
            who: HealWho::AttachedAircraft,
            radius: 0.0,
            rate: HealRate::Repairers,
            docked: true,
        }),
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

/// Its part in the supply loop (`SupplyTowerDef`; `> On Placement`). Its one landing spot, at its centre, is a
/// placeholder: the design doesn't say where on the tower a chopper lands.
pub(crate) const SUPPLY_LOOP: SupplyTowerDef = SupplyTowerDef {
    chopper: ObjectKind::SupplyChopper,
    spot_offset_su: [0.0, 0.0],
};

/// `factions/gdo/structures/deployment_center.md > Constructs`: the Supply Tower, behind a Radar Station (its own
/// TechPrerequisite), in the Deployment Center's list (`super::deployment_center`).
pub(crate) const RECIPE: Recipe = Recipe {
    kind: ObjectKind::SupplyTower,
    cost: 150,
    frames: secs(20.0),
    requires: &[],
    supplies: 0,
    flux: 0,
    alloys: 0,
    essence: 0,
};

#[cfg(test)]
mod tests {
    use super::*;

    /// The stat block, and its TechPrerequisite: a Radar Station. It produces the Supply Chopper, 100 Space
    /// Crystals and 160 frames, released over its centre, and comes with one (`SupplyTowerDef`), landing on its centre;
    /// it takes no worker's drop-off. Its Deployment Center entry is 150 Space Crystals and 320 frames.
    #[test]
    fn the_supply_tower_follows_the_design() {
        let structure = super::super::assert_stat_block(
            ObjectKind::SupplyTower,
            (3, 3),
            SymmetryType::AAAA,
            400.0,
            1.0,
            4.0,
            true,
            1,
            -15,
        );
        assert_eq!(structure.requires, [ObjectKind::RadarStation]);
        let production = structure.production.as_ref().expect("it produces");
        assert_eq!(production.exits, ExitRule::Pad);
        assert_eq!(production.recipes, [supply_chopper::RECIPE]);
        assert!(structure.drop_off.is_none() && structure.airfield.is_none());
        assert_eq!(
            structure.supply_tower,
            Some(SupplyTowerDef {
                chopper: ObjectKind::SupplyChopper,
                spot_offset_su: [0.0, 0.0],
            })
        );
        assert_eq!(RECIPE, super::super::held(ObjectKind::SupplyTower, 150, 640));
    }
}
