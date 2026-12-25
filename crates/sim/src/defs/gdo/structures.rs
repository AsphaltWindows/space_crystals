//! The GDO's structures — `factions/gdo/structures/` (the Deployment Center, the Barracks, the Career Campus, the
//! Arsenal, the Factory, the Airfield, Advanced Mechanics, Propulsion Labs, the Industrial Powerplant, the Radar
//! Station, the Defense System, the Missile Turret, the Outpost, the Bunker and the First Aid Tent) and the economy
//! buildings of `factions/gdo/economy.md` (the Generator, the Extraction Facility, the Extraction Plate and the Supply
//! Tower), one module each.

pub(crate) mod advanced_mechanics;
pub(crate) mod airfield;
pub(crate) mod arsenal;
pub(crate) mod barracks;
pub(crate) mod bunker;
pub(crate) mod career_campus;
pub(crate) mod defense_system;
pub(crate) mod deployment_center;
pub(crate) mod extraction_facility;
pub(crate) mod extraction_plate;
pub(crate) mod factory;
pub(crate) mod first_aid_tent;
pub(crate) mod generator;
pub(crate) mod industrial_powerplant;
pub(crate) mod missile_turret;
pub(crate) mod outpost;
pub(crate) mod propulsion_labs;
pub(crate) mod radar_station;
pub(crate) mod supply_tower;

use crate::defs::{Armor, ArmorUpgrade, ResearchLine};

/// The armour of a GDO building follows Reinforced Structures
/// (`factions/gdo/structures/advanced_mechanics.md > Research > Reinforced Structures`; its amount a level, `> Costs and
/// values`): a level adds 1 to its PointArmor, and so to its FullArmor in proportion (`systems/units.md > FullArmor`).
pub(crate) const fn reinforced() -> Option<ArmorUpgrade> {
    Some(ArmorUpgrade {
        line: ResearchLine::ReinforcedStructures,
        per_level: Armor { point: 1.0 },
    })
}

/// A GDO structure's stat block (`factions/gdo/structures/*.md`, `factions/gdo/economy.md`): size (w × h in the
/// default orientation), SymmetryType, MaxHP, PointArmor, SightRange, Groupable, BuildRadiusExtension
/// and Power. It is a destructible, selectable GDO building on flat ground.
#[cfg(test)]
#[expect(clippy::too_many_arguments, reason = "one argument per line of the stat block")]
fn assert_stat_block(
    kind: crate::defs::ObjectKind,
    size: (u32, u32),
    symmetry: crate::defs::SymmetryType,
    hp: f32,
    armor: f32,
    sight: f32,
    groupable: bool,
    extension: u32,
    power: i32,
) -> &'static crate::defs::StructureDef {
    use crate::defs::{Armor, Category};
    use crate::player::Faction;
    let def = kind.def();
    let structure = def.structure.as_ref().unwrap();
    assert_eq!(
        (def.category, def.faction, def.tile_size(), structure.symmetry),
        (Category::Structure, Some(Faction::Gdo), Some(size), symmetry),
        "{kind:?}"
    );
    assert_eq!(
        (def.max_hp, def.armor, def.sight_range),
        (Some(hp), Armor { point: armor }, sight),
        "{kind:?}"
    );
    assert_eq!(
        (def.destructible, def.groupable, def.selectable),
        (true, groupable, true),
        "{kind:?}"
    );
    assert_eq!(
        (structure.build_radius_extension, structure.power),
        (extension, power),
        "{kind:?}"
    );
    assert!(def.unit.is_none() && def.needs_flat_ground, "{kind:?}");
    structure
}

/// A held entry of `crate::defs::PLANNED_RECIPES` for a building, `kind` at `cost` Space Crystals and `frames` frames:
/// no Requires of its own (a building's TechPrerequisite is its def's) and no Supplies (`factions/gdo/overview.md >
/// Supplies`).
#[cfg(test)]
fn held(kind: crate::defs::ObjectKind, cost: u32, frames: u32) -> crate::defs::Recipe {
    crate::defs::Recipe {
        kind,
        cost,
        frames,
        requires: &[],
        supplies: 0,
        flux: 0,
        alloys: 0,
        essence: 0,
    }
}
