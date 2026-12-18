//! The Field Engineer — `factions/gdo/units/field_engineer.md`: GDO infantry, trained at the Barracks once its owner
//! has a Career Campus (`factions/gdo/structures/barracks.md > Produces`), that repairs its owner's buildings and
//! vehicles for Space Crystals through the repairers' one mechanism (`crate::hp_restoration::repair`), and carries no weapon. It
//! builds the Bunker and the First Aid Tent (`builds`).

use crate::defs::units::{MovementAttrs, RepairDef, RepairTargets, UnitBase, UnitDef};
use crate::defs::{Armor, ArmorUpgrade, Category, Footprint, ObjectDef, ObjectKind, ResearchLine};
use crate::defs::{DEFAULT_STRIDE_CYCLE, DEFAULT_STRIDE_PATTERN};
use crate::math::PI;
use crate::player::Faction;
use crate::units::per_sec;

/// `factions/gdo/units/field_engineer.md`: its placeholder stats.
pub(crate) const FIELD_ENGINEER: ObjectDef = ObjectDef {
    kind: ObjectKind::FieldEngineer,
    name: "Field Engineer",
    faction: Some(Faction::Gdo),
    category: Category::Unit,
    footprint: Footprint::Silhouette { w: 24.0, h: 24.0 },
    selectable: true,
    destructible: true,
    groupable: false,
    sight_range: 5.0,
    max_hp: Some(50.0),
    armor: Armor { point: 0.0, full: 0.0 },
    armor_upgrade: Some(ArmorUpgrade {
        line: ResearchLine::FieldArmor,
        per_level: Armor { point: 1.0, full: 1.0 },
    }),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::LightInfantry,
        // Movement as the Peacekeeper: UnitBaseAttributes[LightInfantry] (StrideMovement, infinite acceleration,
        // RuggedTerrainDefenseBonus 50%).
        movement: MovementAttrs::Stride {
            max_speed: per_sec(64.0),
            turn_rate: per_sec(8.0 * PI),
            stride_cycle: DEFAULT_STRIDE_CYCLE,
            stride_pattern: DEFAULT_STRIDE_PATTERN,
        },
        rugged_terrain_defense_bonus: Some(0.5),
        attack: None,
        unit_control_cost: Some(1),
        worker: None,
        // `factions/gdo/units/field_engineer.md > Abilities`.
        repairs: Some(RepairDef {
            targets: RepairTargets::OwnBuildingsAndVehicles,
        }),
        // Its two builds (`factions/gdo/units/field_engineer.md > Abilities`), one Engineer to a site, from inside it
        // (`factions/gdo/units/field_engineer.md > Building`).
        builds: &[ObjectKind::Bunker, ObjectKind::FirstAidTent],
        shares_builds: false,
        ..UnitDef::NONE
    }),
    ..ObjectDef::NONE
};

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;

    /// The placeholder stats: LightInfantry, 24×24, MaxHP 50, no armour, SightRange 5, Groupable, Unit Control 1; the
    /// Peacekeeper's movement; no weapon, turret or load; and it repairs its owner's buildings and vehicles, as the
    /// Recruit does.
    #[test]
    fn the_field_engineer_follows_the_design() {
        let def = ObjectKind::FieldEngineer.def();
        assert_eq!(
            (def.name, def.category, def.faction),
            ("Field Engineer", Category::Unit, Some(Faction::Gdo))
        );
        assert_eq!(def.silhouette(), Some(Vec2::new(24.0, 24.0)));
        assert_eq!(
            (def.max_hp, def.max_shields, def.armor, def.sight_range),
            (Some(50.0), None, Armor::NONE, 5.0)
        );
        assert_eq!((def.selectable, def.destructible, def.groupable), (true, true, false));
        let unit = def.unit.as_ref().unwrap();
        let peacekeeper = ObjectKind::Peacekeeper.def().unit.as_ref().unwrap();
        assert_eq!(unit.base, UnitBase::LightInfantry);
        assert_eq!(
            (unit.movement, unit.rugged_terrain_defense_bonus),
            (peacekeeper.movement, peacekeeper.rugged_terrain_defense_bonus),
            "as the Peacekeeper"
        );
        assert_eq!(unit.movement.max_speed(), 2.0);
        assert_eq!((unit.turret, unit.attack, unit.worker), (None, None, None));
        assert_eq!(unit.unit_control_cost, Some(1));
        let recruit = ObjectKind::Recruit.def().unit.as_ref().unwrap();
        assert_eq!(unit.repairs, recruit.repairs, "the Recruit's targets, paid");
        assert_eq!(unit.builds, [ObjectKind::Bunker, ObjectKind::FirstAidTent]);
        assert!(!unit.shares_builds, "one Engineer to a site");
    }
}
