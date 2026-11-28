//! The Gunner — `factions/cults/units/gunner.md`.

use crate::defs::units::{
    AttackAttrs, AttackType, Augmentable, MovementAttrs, TargetDomain, TargetType, UnitBase, UnitDef,
};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::math::PI;
use crate::player::Faction;

/// `factions/cults/units/gunner.md`: the Cults' heavier-hitting combat infantry, trained from a Recruit at the Armory,
/// which shares the Militant's physical profile but trades air targeting and attack speed for a longer-range,
/// harder-hitting ground attack that can miss. The first kind with a MinRange: a target nearer than 2 grid units is too
/// close to fire at (`systems/controls/command_behaviors.md > AttackingObject > Target inside MinRange`,
/// `crate::orders`). The Armory trains it of a Recruit for a player who owns a Gunworks (the Armory's recipe requires
/// one).
///
/// Its attack is TailDisjointed (`crate::combat::phases`): the target's position is locked at the end of Aiming and the
/// shot lands there at the end of Firing, so a target that moves during the Firing phase is missed, and whatever unit
/// stands at the spot then is hit instead (any owner). It may attack the ground (`crate::orders::attack_ground`), and
/// keeps firing there until another order.
pub(crate) const GUNNER: ObjectDef = ObjectDef {
    kind: ObjectKind::Gunner,
    name: "Gunner",
    faction: Some(Faction::Cults),                         // Faction - TheCults
    category: Category::Unit,                              // Entity Type - Unit
    footprint: Footprint::Silhouette { w: 24.0, h: 24.0 }, // Silhouette - 24x24 space units (square)
    selectable: true,                                      // `core/entities.md > Object Type > Selectable - true`
    destructible: true,                                    // Destructible - true
    groupable: true,                                       // Groupable - true
    sight_range: 5.0,                                      // SightRange - 5 grid units
    max_hp: Some(40.0),                                    // MaxHP - 40
    armor: Armor {
        point: 0.0, // PointArmor - 0
        full: 0.0,  // FullArmor - 0
    },
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::LightInfantry, // UnitBase - LightInfantry
        // UnitBaseAttributes[LightInfantry]
        movement: MovementAttrs::TurnRate {
            turn_rate: PI,      // TurnRate: 180 degrees/frame
            acceleration: None, // Acceleration: infinite
            deceleration: None, // Deceleration: infinite
            max_speed: 4.0,     // MaxSpeed: 4 space units/frame
        },
        rugged_terrain_defense_bonus: Some(0.5), // RuggedTerrainDefenseBonus: 50%
        turret: None,                            // TurretAttributes - None
        attack: Some(AttackAttrs {
            // AttackType: TailDisjointed (`systems/combat.md > AttackType`): the target's position is locked at the end
            // of Aiming
            // and the shot lands there at the end of Firing. CanTargetGround: true (derived,
            // `crate::combat::can_target_ground`).
            attack_type: AttackType::TailDisjointed,
            target_domain: TargetDomain::Ground,   // TargetDomain: Ground
            target_type: TargetType::SingleTarget, // TargetType: SingleTarget
            damage: 16.0,                          // Damage: 16
            range: 5.0,                            // Range: 5 grid units
            min_range: 2.0,                        // MinRange: 2 (grid units)
            // No projectile: visually still an instant gunshot (`systems/combat.md > AttackType`).
            projectile_speed: None,
            aim_ticks: 4, // AimDuration: 4 frames
            // FiringDuration: 4 frames, long enough for a walking infantry unit to step off the spot.
            firing_ticks: 4,
            // CooldownDuration: 6 frames, so that the rate of fire is the same as with a shorter FiringDuration
            // (designer
            // placeholder).
            cooldown_ticks: 6,
            reload_ticks: 8, // ReloadDuration: 8 frames
            surge: None,
        }),
        // `factions/cults/structures/recruitment_hall.md > Unit Control Tracking`: a trained unit's Unit Control cost
        // equals
        // the number of Recruits consumed to produce it: one, the Recruit an Armory trains it from
        // (`factions/cults/structures/armory.md > Training`).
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

    /// The Militant's body (LightInfantry, 24×24, MaxHP 40, no armour, SightRange 5, MaxSpeed 4) with its gun:
    /// TailDisjointed, so it can target the ground, ground only, single target, 16 damage from 2 to 5 grid units, no
    /// projectile, one shot every 22 frames (Aim 4, Fire 4, Cooldown 6, Reload 8); Unit Control 1.
    #[test]
    fn the_gunner_follows_the_design() {
        let attack = assert_infantry(ObjectKind::Gunner);
        assert_eq!(attack.attack_type, AttackType::TailDisjointed, "design change 0304");
        assert!(can_target_ground(attack.attack_type), "CanTargetGround: true (derived)");
        assert_eq!(
            (attack.target_domain, attack.target_type, attack.damage),
            (TargetDomain::Ground, TargetType::SingleTarget, 16.0)
        );
        assert!(domain_allows(attack.target_domain, Domain::Ground));
        assert!(!domain_allows(attack.target_domain, Domain::Air), "ground only");
        assert_eq!(
            (attack.range, attack.min_range, attack.projectile_speed),
            (5.0, 2.0, None)
        );
        assert_eq!(timings(&attack), ((4, 4, 6, 8), 22), "one shot every 22 frames");
        assert_eq!(ObjectKind::Gunner.def().name, "Gunner");
    }

    /// The Gunner shares the Militant's physical profile: the two are the same unit but for their kind, their name and
    /// their attack.
    #[test]
    fn the_gunner_has_the_militants_body() {
        let (militant, gunner) = (ObjectKind::Militant.def(), ObjectKind::Gunner.def());
        let unit = UnitDef {
            attack: militant.unit.as_ref().unwrap().attack,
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
