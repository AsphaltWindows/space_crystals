//! The Rocketman (`factions/gdo/units/rocketman.md`). Its normal attack is DoublyDisjointed
//! (`systems/combat.md > DoublyDisjointed`, `crate::combat::projectiles`), with a MinRange whose rules are the
//! behaviours' (`systems/controls/command_behaviors.md > AttackingObject > Target inside MinRange`,
//! `systems/controls/behaviors.md > BaseAutoTargeting > Targets inside MinRange`). Its missiles, normal and locked,
//! burst as area damage (`crate::combat::area`) in the domain of what they were fired at.

use crate::defs::units::{
    AttackAttrs, AttackType, BlastDomain, MovementAttrs, TargetDomain, TargetLockDef, TargetType, UnitBase, UnitDef,
};
use crate::defs::{Armor, Category, LIGHT_INFANTRY_SILHOUETTE, ObjectDef, ObjectKind};
use crate::defs::{ArmorUpgrade, ResearchLine, WeaponUpgrade};
use crate::defs::{DEFAULT_STRIDE_CYCLE, DEFAULT_STRIDE_PATTERN};
use crate::math::PI;
use crate::player::Faction;
use crate::units::{SU_PER_GU, per_sec, secs};

/// `factions/gdo/units/rocketman.md`: its placeholder stats.
pub(crate) const ROCKETMAN: ObjectDef = ObjectDef {
    kind: ObjectKind::Rocketman,
    name: "Rocketman",
    faction: Some(Faction::Gdo),
    category: Category::Unit,
    footprint: LIGHT_INFANTRY_SILHOUETTE,
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 7.0,
    max_hp: Some(55.0),
    armor: Armor { point: 0.0 },
    armor_upgrade: Some(ArmorUpgrade {
        line: ResearchLine::FieldArmor,
        per_level: Armor { point: 1.0 },
    }),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::LightInfantry,
        // Movement as the Peacekeeper, but slower (heavier kit): UnitBaseAttributes[LightInfantry] (StrideMovement,
        // infinite acceleration and deceleration, RuggedTerrainDefenseBonus 50%).
        movement: MovementAttrs::Stride {
            max_speed: per_sec(128.0),
            turn_rate: per_sec(8.0 * PI),
            stride_cycle: DEFAULT_STRIDE_CYCLE,
            stride_pattern: DEFAULT_STRIDE_PATTERN,
        },
        rugged_terrain_defense_bonus: Some(0.5),
        attack: Some(AttackAttrs {
            attack_type: AttackType::DoublyDisjointed,
            target_domain: TargetDomain::Universal,
            // `systems/combat.md > AoEDamage`. The blast keeps the domain of what the missile was fired at.
            target_type: TargetType::AoE {
                radius: 32.0 / SU_PER_GU,
                blast: BlastDomain::Target,
            },
            // The damage is a total over the AoERadius (designer placeholder).
            damage: 100.0,
            range: 7.0,
            min_range: 2.0,
            projectile_speed: Some(per_sec(832.0)),
            aim_ticks: secs(8.0 / 32.0),
            firing_ticks: secs(3.0 / 32.0),
            cooldown_ticks: secs(8.0 / 32.0),
            reload_ticks: secs(61.0 / 32.0),
            // `factions/gdo/structures/arsenal.md > Research`: Missile Weapons.
            upgrade: Some(WeaponUpgrade {
                line: ResearchLine::MissileWeapons,
                per_level: 20.0,
            }),
            ..AttackAttrs::BASE
        }),
        unit_control_cost: Some(1),
        // Locked missiles are area damage too (`crate::combat::target_lock::attrs`: its weapon's, homing).
        target_lock: Some(TargetLockDef {
            lock_on_ticks: secs(3.0),
            lock_range: 7.0,
        }),
        ..UnitDef::NONE
    }),
    ..ObjectDef::NONE
};

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;

    #[test]
    fn the_rocketman_follows_the_design() {
        let def = ObjectKind::Rocketman.def();
        assert_eq!(
            (def.name, def.category, def.faction),
            ("Rocketman", Category::Unit, Some(Faction::Gdo))
        );
        assert_eq!(def.radius(), Some(13.5));
        assert_eq!(
            (def.max_hp, def.armor, def.sight_range),
            (Some(55.0), Armor { point: 0.0 }, 7.0)
        );
        assert_eq!((def.selectable, def.destructible, def.groupable), (true, true, true));
        let unit = def.unit.as_ref().unwrap();
        let peacekeeper = ObjectKind::Peacekeeper.def().unit.as_ref().unwrap();
        assert_eq!(unit.base, UnitBase::LightInfantry);
        assert_eq!(
            (unit.movement.turn_rate(), unit.rugged_terrain_defense_bonus),
            (
                peacekeeper.movement.turn_rate(),
                peacekeeper.rugged_terrain_defense_bonus
            ),
            "as the Peacekeeper"
        );
        assert_eq!(unit.movement.max_speed(), 4.0, "heavier kit");
        assert_eq!(unit.unit_control_cost, Some(1));
        let attack = unit.attack.unwrap();
        assert_eq!(
            (attack.attack_type, attack.target_domain, attack.target_type),
            (
                AttackType::DoublyDisjointed,
                TargetDomain::Universal,
                TargetType::AoE {
                    radius: 0.5,
                    blast: BlastDomain::Target
                }
            )
        );
        assert_eq!(0.5 * SU_PER_GU, 32.0, "an AoERadius of 32 su");
        assert_eq!(
            (attack.damage, attack.range, attack.min_range, attack.projectile_speed),
            (100.0, 7.0, 2.0, Some(26.0))
        );
        let cycle = attack.aim_ticks + attack.firing_ticks + attack.cooldown_ticks + attack.reload_ticks;
        assert_eq!(cycle, 80, "one missile every 80 frames");
        // `systems/units.md > Infantry relationships > Projectile speeds`: 832 su/s, 52 su a frame.
        let flight =
            |gu: f32| crate::combat::flight_ticks(Vec2::ZERO, Vec2::new(gu * SU_PER_GU, 0.0), attack.projectile_speed);
        assert_eq!(flight(attack.range), 18, "a missile over its Range of 7 grid units");
        let lock = unit.target_lock.unwrap();
        assert_eq!(
            flight(lock.lock_range),
            18,
            "a Target Lock missile over its LockRange of 7"
        );
        assert!(
            crate::combat::can_target_ground(attack.attack_type),
            "can also be fired at the ground"
        );
    }

    /// `factions/gdo/units/rocketman.md > Target Lock`: its LockRange is its Range. The lock's attack is the normal
    /// one's, homing (`crate::combat::target_lock::attrs`).
    #[test]
    fn the_rocketmans_target_lock_follows_the_design() {
        let unit = ObjectKind::Rocketman.def().unit.as_ref().unwrap();
        let lock = unit.target_lock.expect("a Target Lock");
        assert_eq!((lock.lock_on_ticks, lock.lock_range), (96, 7.0));
        let normal = unit.attack.unwrap();
        assert_eq!(lock.lock_range, normal.range, "its LockRange is its Range");
        let locked = crate::combat::target_lock::attrs(&normal, &lock);
        assert_eq!(locked.attack_type, AttackType::HeadDisjointed, "homing");
        assert_eq!(
            (locked.target_type, locked.damage, locked.projectile_speed),
            (normal.target_type, normal.damage, normal.projectile_speed),
            "the same Damage and radius, a burst"
        );
        let timings = |a: &AttackAttrs| (a.aim_ticks, a.firing_ticks, a.cooldown_ticks, a.reload_ticks);
        assert_eq!(timings(&locked), timings(&normal), "the same timings");
    }

    /// The area damage shares by the area code's exact overlap (`crate::combat::overlap`; `systems/combat.md >
    /// AoEDamage`) of a burst on the centre of each: 17.8 to the Rocketman's own circle 27 su across, wholly inside,
    /// its own area; 49.7 to the Sparrow's 40 × 40 (its corners 28.3 su out), 74.0 to the Hand of Heaven's 64 × 40,
    /// whose ends the circle just touches.
    #[test]
    fn a_burst_deals_the_designs_shares_before_armour() {
        let attack = ObjectKind::Rocketman.def().unit.as_ref().unwrap().attack.unwrap();
        let TargetType::AoE { radius, .. } = attack.target_type else {
            panic!("an area attack");
        };
        let r = radius * SU_PER_GU;
        let share = |kind: ObjectKind| {
            let half = kind.def().silhouette().expect("a unit") / 2.0;
            attack.damage * crate::combat::overlap(Vec2::ZERO, r, -half, half) / (PI * r * r)
        };
        let near = |share: f32, expected: f32| (share - expected).abs() < 0.05;
        let infantry = attack.damage * ObjectKind::Rocketman.def().area() / (PI * r * r);
        assert!(near(infantry, 17.8), "about 18 to a 27 su infantry circle: {infantry}");
        let sparrow = share(ObjectKind::Sparrow);
        assert!(near(sparrow, 49.73), "about 50 to a 40x40 Sparrow: {sparrow}");
        let vehicle = share(ObjectKind::HandOfHeaven);
        assert!(near(vehicle, 74.03), "about 74 to a 64x40 vehicle square-on: {vehicle}");
    }

    /// The Rocketman is the one type with a Target Lock, and its own missiles fire at the location locked: a Firing at
    /// an object is then always a locked missile's (`crate::combat::target_lock`).
    #[test]
    fn only_the_rocketman_locks_and_its_own_missiles_fire_at_a_location() {
        let locking: Vec<ObjectKind> = (ObjectKind::ALL.iter().copied())
            .filter(|kind| kind.def().unit.as_ref().is_some_and(|unit| unit.target_lock.is_some()))
            .collect();
        assert_eq!(locking, [ObjectKind::Rocketman]);
        let attack = ObjectKind::Rocketman.def().unit.as_ref().unwrap().attack.unwrap();
        assert!(matches!(
            attack.attack_type,
            AttackType::DoublyDisjointed | AttackType::TailDisjointed
        ));
    }
}
