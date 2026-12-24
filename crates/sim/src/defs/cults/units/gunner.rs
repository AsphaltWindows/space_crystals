//! The Gunner — `factions/cults/units/gunner.md`.

use crate::defs::units::{
    AttackAttrs, AttackType, Augmentable, MovementAttrs, TargetDomain, TargetType, UnitBase, UnitDef, WeaponUpgrade,
};
use crate::defs::{Armor, Category, LIGHT_INFANTRY_SILHOUETTE, ObjectDef, ObjectKind, ResearchLine};
use crate::defs::{DEFAULT_STRIDE_CYCLE, DEFAULT_STRIDE_PATTERN};
use crate::math::PI;
use crate::player::Faction;
use crate::units::{per_sec, secs};

/// `factions/cults/units/gunner.md`: its MinRange is the first in the game
/// (`systems/controls/command_behaviors.md > AttackingObject > Target inside MinRange`, `crate::orders`). The Armory's
/// recipe requires a Gunworks. Its attack is TailDisjointed (`crate::combat::phases`) and may target the ground
/// (`crate::orders::attack_ground`).
pub(crate) const GUNNER: ObjectDef = ObjectDef {
    kind: ObjectKind::Gunner,
    name: "Gunner",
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
            max_speed: per_sec(128.0),
            turn_rate: per_sec(8.0 * PI),
            stride_cycle: DEFAULT_STRIDE_CYCLE,
            stride_pattern: DEFAULT_STRIDE_PATTERN,
        },
        rugged_terrain_defense_bonus: Some(0.5),
        turret: None,
        attack: Some(AttackAttrs {
            // AttackType: TailDisjointed (`systems/combat.md > AttackType`): the shot lands where the target was when
            // Aiming ended. CanTargetGround: true (derived, `crate::combat::can_target_ground`).
            attack_type: AttackType::TailDisjointed,
            target_domain: TargetDomain::Ground,
            target_type: TargetType::SingleTarget,
            damage: 14.0,
            range: 5.0,
            min_range: 2.0,
            // No projectile: visually still an instant gunshot (`systems/combat.md > AttackType`).
            projectile_speed: None,
            aim_ticks: secs(18.0 / 32.0),
            firing_ticks: secs(2.0 / 32.0),
            cooldown_ticks: secs(14.0 / 32.0),
            reload_ticks: secs(14.0 / 32.0),
            // `factions/cults/structures/gunworks.md > Gun Tuning`.
            upgrade: Some(WeaponUpgrade {
                line: ResearchLine::GunTuning,
                per_level: 3.0,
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
    use crate::combat::{can_target_ground, domain_allows};
    use crate::defs::Domain;
    use crate::defs::cults::tests::{assert_infantry, timings};

    /// The Militant's body (LightInfantry, 27 su across, MaxHP 45, no armour, SightRange 7, MaxSpeed 4) with its gun:
    /// TailDisjointed, so it can target the ground, ground only, single target, 14 damage from 2 to 5 grid units, no
    /// projectile, one shot every 48 frames (Aim 18, Fire 2, Cooldown 14, Reload 14); Unit Control 1.
    #[test]
    fn the_gunner_follows_the_design() {
        let attack = assert_infantry(ObjectKind::Gunner, 4.0);
        assert_eq!(
            attack.attack_type,
            AttackType::TailDisjointed,
            "`factions/cults/units/gunner.md > AttackAttributes`"
        );
        assert!(can_target_ground(attack.attack_type), "CanTargetGround: true (derived)");
        assert_eq!(
            (attack.target_domain, attack.target_type, attack.damage),
            (TargetDomain::Ground, TargetType::SingleTarget, 14.0)
        );
        assert!(domain_allows(attack.target_domain, Domain::Ground));
        assert!(!domain_allows(attack.target_domain, Domain::Air), "ground only");
        assert_eq!(
            (attack.range, attack.min_range, attack.projectile_speed),
            (5.0, 2.0, None)
        );
        assert_eq!(timings(&attack), ((18, 2, 14, 14), 48), "one shot every 48 frames");
        assert_eq!(ObjectKind::Gunner.def().name, "Gunner");
    }

    /// The Gunner shares the Militant's physical profile: the two are the same unit but for their kind, their name,
    /// their attack and their MaxSpeed (`systems/units.md > Infantry relationships > Base range and speed tiers`).
    #[test]
    fn the_gunner_has_the_militants_body() {
        let (militant, gunner) = (ObjectKind::Militant.def(), ObjectKind::Gunner.def());
        let unit = UnitDef {
            attack: militant.unit.as_ref().unwrap().attack,
            movement: militant.unit.as_ref().unwrap().movement,
            ..gunner.unit.clone().unwrap()
        };
        assert_eq!(militant.unit.as_ref(), Some(&unit), "but for the attack");
        let object = ObjectDef {
            kind: ObjectKind::Militant,
            name: militant.name,
            unit: Some(unit),
            ..gunner.clone()
        };
        // `ObjectDef`'s `PartialEq` compares every field.
        assert_eq!(&object, militant, "but for the kind and the name");
    }
}
