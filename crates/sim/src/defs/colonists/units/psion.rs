//! The Psion — `factions/colonists/units/psion.md`: the Bio Portal's psionic infantry ([`RECIPE`]), a heavy infantryman
//! with a strong ground-only melee attack (`systems/combat.md > Melee`), and three abilities
//! (`factions/colonists/units/psion.md > Abilities`): Disable (`crate::disable`) and Preservation (`crate::stasis`)
//! cost energy (`crate::energy`) with no cooldown, Preservation once researched; Phase Anchor and Phase Shift
//! (`crate::anchor`) are free, on a cooldown (`crate::ability_cooldown`).
//!
//! Not built: the energy-weapon upgrades of the Fusion Core (their research is not in the game).

use crate::defs::structures::Recipe;
use crate::defs::units::{
    AttackAttrs, AttackType, FullyConnectedSubtype, MELEE_CONTACT_GU, MovementAttrs, TargetDomain, TargetType,
    UnitBase, UnitDef,
};
use crate::defs::{
    AnchorDef, Armor, ArmorUpgrade, CastCost, CastTargets, Category, HEAVY_INFANTRY_SILHOUETTE, ObjectDef, ObjectKind,
    OnSelfDef, OnSelfEffect, OnUnitDef, OnUnitEffect, PoolDef, PoolStart, Refill, ResearchLine, SpellDef, Tech,
    WeaponUpgrade,
};
use crate::defs::{DEFAULT_STRIDE_CYCLE, DEFAULT_STRIDE_PATTERN};
use crate::math::PI;
use crate::player::Faction;
use crate::units::{per_sec, secs};

/// `factions/colonists/units/psion.md > Placeholder stats`.
pub(crate) const PSION: ObjectDef = ObjectDef {
    kind: ObjectKind::Psion,
    name: "Psion",
    faction: Some(Faction::Colonists),
    category: Category::Unit,
    footprint: HEAVY_INFANTRY_SILHOUETTE,
    selectable: true,
    destructible: true,
    groupable: false,
    sight_range: 7.0,
    max_hp: Some(90.0),
    max_shields: Some(25.0),
    armor: Armor { point: 0.0 },
    // `factions/colonists/units/psion.md`: Adaptive Suits (`factions/colonists/structures/structural_analyzer.md >
    // Research`).
    armor_upgrade: Some(ArmorUpgrade {
        line: ResearchLine::AdaptiveSuits,
        per_level: Armor { point: 1.0 },
    }),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::HeavyInfantry,
        // UnitBaseAttributes[HeavyInfantry]
        movement: MovementAttrs::Stride {
            max_speed: per_sec(192.0),
            turn_rate: per_sec(8.0 * PI),
            stride_cycle: DEFAULT_STRIDE_CYCLE,
            stride_pattern: DEFAULT_STRIDE_PATTERN,
        },
        rugged_terrain_defense_bonus: None,
        turret: None,
        // `factions/colonists/units/psion.md > AttackAttributes`, with its timings from the placeholder stats.
        attack: Some(AttackAttrs {
            attack_type: AttackType::FullyConnected(FullyConnectedSubtype::Melee),
            target_domain: TargetDomain::Ground,
            target_type: TargetType::SingleTarget,
            damage: 25.0,
            range: MELEE_CONTACT_GU,
            aim_ticks: secs(5.0 / 32.0),
            firing_ticks: secs(4.0 / 32.0),
            cooldown_ticks: secs(10.0 / 32.0),
            reload_ticks: secs(13.0 / 32.0),
            // `factions/colonists/units/psion.md`: Energy Weapons (`factions/colonists/structures/fusion_core.md >
            // Research`).
            upgrade: Some(WeaponUpgrade {
                line: ResearchLine::EnergyWeapons,
                per_level: 4.0,
            }),
            ..AttackAttrs::BASE
        }),
        beacon_capacity_cost: Some(2),
        // `factions/colonists/units/psion.md > Placeholder stats`: R, F (then F again: Phase Shift, with no def of
        // its own), D.
        spells: &[
            SpellDef::OnUnit(OnUnitDef {
                effect: OnUnitEffect::Disable,
                cost: CastCost::Fixed(50.0),
                range: Some(5.0),
                targets: CastTargets::Enemy,
                time: secs(5.0),
                amount: 0.0,
                cooldown: secs(0.0),
                // `systems/mechanics/disable.md`: ground vehicles only.
                gate: None,
                bases: &[
                    UnitBase::WheeledVehicle,
                    UnitBase::TrackedVehicle,
                    UnitBase::HoverVehicle,
                    UnitBase::Mech,
                    UnitBase::DrillUnit,
                ],
                leash: Some(8.0),
                // `systems/mechanics/disable.md > Rules`.
                queueable: true,
            }),
            SpellDef::Anchor(AnchorDef {
                speed: per_sec(256.0),
                max_distance: 8.0,
                cost: CastCost::Free,
                cooldown: secs(15.0),
            }),
            SpellDef::OnSelf(OnSelfDef {
                effect: OnSelfEffect::Stasis,
                gate: Some(Tech::Preservation),
                flying_only: false,
                cost: CastCost::Fixed(75.0),
                time: secs(3.0),
                cooldown: secs(0.0),
            }),
        ],
        ..UnitDef::NONE
    }),
    // `factions/colonists/units/psion.md > Placeholder stats`: MaxEnergy, its start and its regeneration.
    energy: Some(PoolDef {
        max: 200.0,
        start: PoolStart::At(50.0),
        refill: Refill::PerSecond(0.75),
        min: 0.0,
    }),
    ..ObjectDef::NONE
};

/// `factions/colonists/units/psion.md > Placeholder stats`: the Bio Portal's E, once a Psionic Amplifier stands
/// (`factions/colonists/units/psion.md > Unit Prerequisite`).
pub(crate) const RECIPE: Recipe = Recipe {
    kind: ObjectKind::Psion,
    cost: 0,
    frames: secs(15.0),
    requires: &[ObjectKind::PsionicAmplifier],
    supplies: 0,
    flux: 150,
    alloys: 0,
    essence: 50,
};

#[cfg(test)]
mod tests {

    use super::*;

    /// The placeholder stats: a HeavyInfantry, a circle 41 su across, 90 HP and 25 Shields, armour 0/0, sight 7, 2
    /// Beacon Capacity, not groupable; a ground-only melee attack of 30, one hit every 16 frames; Disable and
    /// Preservation on energy, Phase Anchor free on its cooldown.
    #[test]
    fn the_psion_follows_the_design() {
        let def = ObjectKind::Psion.def();
        assert_eq!((def.category, def.faction), (Category::Unit, Some(Faction::Colonists)));
        assert_eq!(def.radius(), Some(20.5));
        assert_eq!(
            (def.max_hp, def.max_shields, def.armor, def.sight_range, def.groupable),
            (Some(90.0), Some(25.0), Armor { point: 0.0 }, 7.0, false)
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
        assert_eq!((attack.target_domain, attack.damage), (TargetDomain::Ground, 25.0));
        assert_eq!(
            (
                attack.aim_ticks,
                attack.firing_ticks,
                attack.cooldown_ticks,
                attack.reload_ticks
            ),
            (5, 4, 10, 13)
        );
        let disable = unit
            .spells
            .iter()
            .find_map(|spell| spell.on_unit(OnUnitEffect::Disable))
            .unwrap();
        assert_eq!(
            (
                disable.cost,
                disable.range,
                disable.targets,
                disable.time,
                disable.cooldown,
                disable.leash
            ),
            (CastCost::Fixed(50.0), Some(5.0), CastTargets::Enemy, 160, 0, Some(8.0))
        );
        assert_eq!((disable.bases.len(), disable.queueable), (5, true));
        assert!(!disable.bases.contains(&UnitBase::HeavyInfantry));
        let anchor = unit.spells.iter().find_map(SpellDef::anchor).unwrap();
        assert_eq!(
            (anchor.speed, anchor.max_distance, anchor.cost, anchor.cooldown),
            (8.0, 8.0, CastCost::Free, 480)
        );
        let preservation = unit
            .spells
            .iter()
            .find_map(|spell| spell.on_self(OnSelfEffect::Stasis))
            .unwrap();
        assert_eq!(
            (
                preservation.cost,
                preservation.time,
                preservation.cooldown,
                preservation.gate
            ),
            (CastCost::Fixed(75.0), 96, 0, Some(Tech::Preservation))
        );
        let energy = def.energy.expect("its pool");
        assert_eq!(
            (energy.max, energy.start, energy.refill),
            (200.0, PoolStart::At(50.0), Refill::PerSecond(0.75))
        );
        assert_eq!(
            (RECIPE.cost, RECIPE.flux, RECIPE.frames, RECIPE.requires),
            (0, 150, 480, &[ObjectKind::PsionicAmplifier][..])
        );
        assert_eq!((RECIPE.supplies, RECIPE.alloys, RECIPE.essence), (0, 0, 50));
    }
}
