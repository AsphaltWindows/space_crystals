//! The Militant — `factions/cults/units/militant.md`.

use crate::defs::units::{
    AttackAttrs, AttackType, Augmentable, FullyConnectedSubtype, MovementAttrs, TargetDomain, TargetType, UnitBase,
    UnitDef, WeaponUpgrade,
};
use crate::defs::{Armor, Category, LIGHT_INFANTRY_SILHOUETTE, ObjectDef, ObjectKind, ResearchLine};
use crate::defs::{DEFAULT_STRIDE_CYCLE, DEFAULT_STRIDE_PATTERN};
use crate::math::PI;
use crate::player::Faction;
use crate::units::{per_sec, secs};

/// `factions/cults/units/militant.md`.
pub(crate) const MILITANT: ObjectDef = ObjectDef {
    kind: ObjectKind::Militant,
    name: "Militant",
    faction: Some(Faction::Cults),
    category: Category::Unit,
    footprint: LIGHT_INFANTRY_SILHOUETTE,
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 7.0,
    max_hp: Some(45.0),
    armor: Armor { point: 0.0 },
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::LightInfantry,
        // UnitBaseAttributes[LightInfantry]
        movement: MovementAttrs::Stride {
            max_speed: per_sec(144.0),
            turn_rate: per_sec(8.0 * PI),
            stride_cycle: DEFAULT_STRIDE_CYCLE,
            stride_pattern: DEFAULT_STRIDE_PATTERN,
        },
        rugged_terrain_defense_bonus: Some(0.5),
        turret: None,
        attack: Some(AttackAttrs {
            // AttackType: FullyConnected; its Range of 3 grid units makes it the Ranged subtype
            // (`systems/combat.md > FullyConnected > Melee` is adjacent contact).
            attack_type: AttackType::FullyConnected(FullyConnectedSubtype::Ranged),
            target_domain: TargetDomain::Universal,
            target_type: TargetType::SingleTarget,
            damage: 4.0,
            range: 3.0,
            aim_ticks: secs(4.0 / 32.0),
            firing_ticks: secs(2.0 / 32.0),
            cooldown_ticks: secs(4.0 / 32.0),
            reload_ticks: secs(10.0 / 32.0),
            // `factions/cults/structures/gunworks.md > Gun Tuning`.
            upgrade: Some(WeaponUpgrade {
                line: ResearchLine::GunTuning,
                per_level: 1e+00,
            }),
            ..AttackAttrs::BASE
        }),
        // `factions/cults/structures/recruitment_hall.md > Unit Control Tracking`: its Unit Control cost is the
        // Recruits it consumes: one, the Recruit an Armory trains it from (`factions/cults/structures/armory.md >
        // Training`).
        unit_control_cost: Some(1),
        // `factions/cults/augmentation.md > Increments`: armed infantry (Militant, Gunner).
        augmentable: Some(Augmentable { unarmed: false }),
        ..UnitDef::NONE
    }),
    ..ObjectDef::NONE
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::domain_allows;
    use crate::defs::Domain;
    use crate::defs::cults::tests::{assert_infantry, timings};

    /// The Militant's body (LightInfantry, 27 su across, MaxHP 45, no armour, SightRange 7, MaxSpeed 4) with its gun:
    /// FullyConnected, ground and air (Universal), single target, 4 damage at up to 3 grid units, no MinRange, one shot
    /// every 8 frames (Aim 2, Fire 2, Cooldown 1, Reload 3); Unit Control 1.
    #[test]
    fn the_militant_follows_the_design() {
        let attack = assert_infantry(ObjectKind::Militant, 4.5);
        assert_eq!(
            attack.attack_type,
            AttackType::FullyConnected(FullyConnectedSubtype::Ranged)
        );
        assert_eq!(
            (attack.target_domain, attack.target_type, attack.damage),
            (TargetDomain::Universal, TargetType::SingleTarget, 4.0)
        );
        for domain in [Domain::Ground, Domain::Air] {
            assert!(domain_allows(attack.target_domain, domain), "{domain:?}");
        }
        assert_eq!(
            (attack.range, attack.min_range, attack.projectile_speed),
            (3.0, 0.0, None)
        );
        assert_eq!(timings(&attack), ((4, 2, 4, 10), 20), "one shot every 20 frames");
        assert_eq!(ObjectKind::Militant.def().name, "Militant");
    }
}
