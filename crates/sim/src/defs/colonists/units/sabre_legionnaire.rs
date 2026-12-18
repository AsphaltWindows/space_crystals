//! The Sabre Legionnaire — `factions/colonists/units/legionnaire_sabre.md`: the melee form of the Legionnaire
//! (`factions/colonists/units/weapon_conversion.md`).

use super::weapon_conversion::LEGIONNAIRE_CONVERSION;
use crate::defs::units::{
    AttackAttrs, AttackType, FullyConnectedSubtype, MELEE_CONTACT_GU, MovementAttrs, TargetDomain, TargetType,
    UnitBase, UnitDef,
};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::defs::{ArmorUpgrade, ResearchLine, WeaponUpgrade};
use crate::defs::{DEFAULT_STRIDE_CYCLE, DEFAULT_STRIDE_PATTERN};
use crate::math::PI;
use crate::player::Faction;
use crate::units::{per_sec, secs};

/// `factions/colonists/units/legionnaire_sabre.md`: the melee form of the Legionnaire.
/// `factions/colonists/units/weapon_conversion.md`: it shares the Rifle Legionnaire's physical profile and differs
/// only in its AttackAttributes (a test keeps the two stat blocks so).
pub(crate) const SABRE_LEGIONNAIRE: ObjectDef = ObjectDef {
    kind: ObjectKind::SabreLegionnaire,
    name: "Legionnaire (Sabre)",
    faction: Some(Faction::Colonists),
    category: Category::Unit,
    footprint: Footprint::Silhouette { w: 36.0, h: 36.0 },
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 7.0,
    max_hp: Some(80.0),
    max_shields: Some(15.0),
    armor: Armor { point: 0.0, full: 0.0 },
    // `factions/colonists/units/legionnaire_sabre.md`: Adaptive Suits
    // (`factions/colonists/structures/structural_analyzer.md > Research`).
    armor_upgrade: Some(ArmorUpgrade {
        line: ResearchLine::AdaptiveSuits,
        per_level: Armor { point: 1.0, full: 1.0 },
    }),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::HeavyInfantry,
        // UnitBaseAttributes[HeavyInfantry]
        movement: MovementAttrs::Stride {
            max_speed: per_sec(80.0),
            turn_rate: per_sec(8.0 * PI),
            stride_cycle: DEFAULT_STRIDE_CYCLE,
            stride_pattern: DEFAULT_STRIDE_PATTERN,
        },
        rugged_terrain_defense_bonus: None,
        turret: None,
        attack: Some(AttackAttrs {
            attack_type: AttackType::FullyConnected(FullyConnectedSubtype::Melee),
            target_domain: TargetDomain::Ground,
            target_type: TargetType::SingleTarget,
            damage: 12.0,
            range: MELEE_CONTACT_GU,
            aim_ticks: secs(5.0 / 32.0),
            firing_ticks: secs(4.0 / 32.0),
            cooldown_ticks: secs(14.0 / 32.0),
            reload_ticks: secs(5.0 / 32.0),
            // `factions/colonists/units/legionnaire_sabre.md`: Energy Weapons
            // (`factions/colonists/structures/fusion_core.md > Research`).
            upgrade: Some(WeaponUpgrade {
                line: ResearchLine::EnergyWeapons,
                per_level: 2.0,
            }),
            ..AttackAttrs::BASE
        }),
        beacon_capacity_cost: Some(2),
        mode_toggle: Some(LEGIONNAIRE_CONVERSION), // `factions/colonists/units/weapon_conversion.md > Convert Command`
        ..UnitDef::NONE
    }),
    ..ObjectDef::NONE
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::units::gu;

    /// The Legionnaire's melee form, whose range is the placeholder reach of 8 su.
    #[test]
    fn the_sabre_legionnaire_follows_the_design() {
        let attack = crate::defs::colonists::tests::assert_legionnaire(ObjectKind::SabreLegionnaire);
        assert_eq!(
            attack,
            AttackAttrs {
                attack_type: AttackType::FullyConnected(FullyConnectedSubtype::Melee),
                target_domain: TargetDomain::Ground,
                target_type: TargetType::SingleTarget,
                damage: 12.0,
                range: MELEE_CONTACT_GU,
                aim_ticks: 5,
                firing_ticks: 4,
                cooldown_ticks: 14,
                reload_ticks: 5,
                // `factions/colonists/units/legionnaire_sabre.md`: Energy Weapons
                // (`factions/colonists/structures/fusion_core.md > Research`).
                upgrade: Some(WeaponUpgrade {
                    line: ResearchLine::EnergyWeapons,
                    per_level: 2.0,
                }),
                ..AttackAttrs::BASE
            }
        );
        assert_eq!(gu(attack.range), 8.0, "8 space units, edge to edge");
    }
}
