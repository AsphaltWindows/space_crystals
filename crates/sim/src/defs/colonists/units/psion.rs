//! The Psion — `factions/colonists/units/psion.md`: the Bio Portal's psionic infantry ([`RECIPE`]), a heavy infantryman
//! with a strong ground-only melee attack (`systems/combat.md > Melee`).
//!
//! Not built: its abilities (Disable, Phase Anchor and Phase Shift, Preserve), and the energy-weapon upgrades of the
//! Fusion Core (their research is not in the game).

use crate::defs::structures::Recipe;
use crate::defs::units::{
    AttackAttrs, AttackType, FullyConnectedSubtype, MELEE_CONTACT_GU, MovementAttrs, TargetDomain, TargetType,
    UnitBase, UnitDef,
};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::math::PI;
use crate::player::Faction;

/// `factions/colonists/units/psion.md > Placeholder stats`.
pub(crate) const PSION: ObjectDef = ObjectDef {
    kind: ObjectKind::Psion,
    name: "Psion",
    faction: Some(Faction::Colonists),
    category: Category::Unit,
    footprint: Footprint::Silhouette { w: 32.0, h: 32.0 },
    selectable: true,
    destructible: true,
    groupable: false,
    sight_range: 7.0,
    max_hp: Some(50.0),
    max_shields: Some(50.0),
    armor: Armor { point: 0.0, full: 0.0 },
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::HeavyInfantry,
        // UnitBaseAttributes[HeavyInfantry]
        movement: MovementAttrs::TurnRate {
            turn_rate: PI,
            acceleration: None,
            deceleration: None,
            max_speed: 5.0,
        },
        rugged_terrain_defense_bonus: None,
        turret: None,
        // `factions/colonists/units/psion.md > AttackAttributes`, with its timings from the placeholder stats.
        attack: Some(AttackAttrs {
            attack_type: AttackType::FullyConnected(FullyConnectedSubtype::Melee),
            target_domain: TargetDomain::Ground,
            target_type: TargetType::SingleTarget,
            damage: 30.0,
            range: MELEE_CONTACT_GU,
            aim_ticks: 4,
            firing_ticks: 4,
            cooldown_ticks: 2,
            reload_ticks: 6,
            ..AttackAttrs::BASE
        }),
        beacon_capacity_cost: Some(2),
        ..UnitDef::NONE
    }),
    ..ObjectDef::NONE
};

/// `factions/colonists/units/psion.md > Placeholder stats`: the Bio Portal's E, once a Psionic Amplifier stands
/// (`factions/colonists/units/psion.md > Unit Prerequisite`).
pub(crate) const RECIPE: Recipe = Recipe {
    kind: ObjectKind::Psion,
    cost: 150,
    frames: 400,
    requires: &[ObjectKind::PsionicAmplifier],
    supplies: 0,
};

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;

    /// The placeholder stats: a HeavyInfantry, 32x32, 50 HP and 50 Shields, armour 0/0, sight 7, 2 Beacon Capacity, not
    /// groupable; a ground-only melee attack of 30, one hit every 16 frames.
    #[test]
    fn the_psion_follows_the_design() {
        let def = ObjectKind::Psion.def();
        assert_eq!((def.category, def.faction), (Category::Unit, Some(Faction::Colonists)));
        assert_eq!(def.silhouette(), Some(Vec2::new(32.0, 32.0)));
        assert_eq!(
            (def.max_hp, def.max_shields, def.armor, def.sight_range, def.groupable),
            (Some(50.0), Some(50.0), Armor { point: 0.0, full: 0.0 }, 7.0, false)
        );
        let unit = def.unit.as_ref().unwrap();
        assert_eq!(
            (unit.base, unit.beacon_capacity_cost),
            (UnitBase::HeavyInfantry, Some(2))
        );
        let attack = unit.attack.as_ref().unwrap();
        assert_eq!(
            attack.attack_type,
            AttackType::FullyConnected(FullyConnectedSubtype::Melee)
        );
        assert_eq!((attack.target_domain, attack.damage), (TargetDomain::Ground, 30.0));
        assert_eq!(
            (
                attack.aim_ticks,
                attack.firing_ticks,
                attack.cooldown_ticks,
                attack.reload_ticks
            ),
            (4, 4, 2, 6)
        );
        assert_eq!(
            (RECIPE.cost, RECIPE.frames, RECIPE.requires),
            (150, 400, &[ObjectKind::PsionicAmplifier][..])
        );
    }
}
