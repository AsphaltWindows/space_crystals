//! The Guard — `factions/syndicate/units/guard.md`, and its Sonic Grenade ([`SONIC_GRENADE`], `crate::grenades`).

use crate::defs::units::{
    AttackAttrs, AttackType, FullyConnectedSubtype, MovementAttrs, TargetDomain, TargetType, UnitBase, UnitDef,
};
use crate::defs::{
    AbilityArea, AbilityDef, Affects, AreaAbility, Armor, BuffEffect, Category, Footprint, ObjectDef, ObjectKind,
    SpellDef,
};
use crate::defs::{ArmorUpgrade, ResearchLine, WeaponUpgrade};
use crate::defs::{DEFAULT_STRIDE_CYCLE, DEFAULT_STRIDE_PATTERN};
use crate::math::PI;
use crate::player::Faction;
use crate::units::{per_sec, secs};

/// `factions/syndicate/units/guard.md`.
pub(crate) const GUARD: ObjectDef = ObjectDef {
    kind: ObjectKind::Guard,
    name: "Guard",
    faction: Some(Faction::Syndicate),
    category: Category::Unit,
    footprint: Footprint::Silhouette { w: 36.0, h: 36.0 },
    selectable: true,
    // Not listed for the Guard; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`:
    // destructible types only).
    destructible: true,
    groupable: true,
    sight_range: 7.0,
    max_hp: Some(120.0),
    armor: Armor { point: 1.0 },
    // `factions/syndicate/structures/forge.md > Research`.
    armor_upgrade: Some(ArmorUpgrade {
        line: ResearchLine::CombatSuits,
        per_level: Armor { point: 1.0 },
    }),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::HeavyInfantry,
        // UnitBaseAttributes[HeavyInfantry]
        movement: MovementAttrs::Stride {
            max_speed: per_sec(144.0),
            turn_rate: per_sec(8.0 * PI),
            stride_cycle: DEFAULT_STRIDE_CYCLE,
            stride_pattern: DEFAULT_STRIDE_PATTERN,
        },
        rugged_terrain_defense_bonus: None,
        turret: None,
        // The laser rifle: one shot every 24 ticks, instant hit (`systems/units.md > Infantry relationships > Phase splits`).
        attack: Some(AttackAttrs {
            // FullyConnected (laser; instant hit, cannot miss); its Range of 4 grid units makes it the Ranged subtype
            // (`systems/combat.md > FullyConnected > Melee` is adjacent contact).
            attack_type: AttackType::FullyConnected(FullyConnectedSubtype::Ranged),
            target_domain: TargetDomain::Universal,
            target_type: TargetType::SingleTarget,
            damage: 8.0,
            range: 4.0,
            aim_ticks: secs(3.0 / 32.0),
            firing_ticks: secs(2.0 / 32.0),
            cooldown_ticks: secs(7.0 / 32.0),
            reload_ticks: secs(12.0 / 32.0),
            // `factions/syndicate/structures/optics_lab.md > Research > Laser Weapons`.
            upgrade: Some(WeaponUpgrade {
                line: ResearchLine::LaserWeapons,
                per_level: 2.0,
            }),
            ..AttackAttrs::BASE
        }),
        tunnel_space_cost: Some(1),
        // `> Sonic Grenade (ability)`: one it carries (`crate::grenades`).
        spells: &[SpellDef::Cast(AreaAbility::SonicGrenade)],
        ..UnitDef::NONE
    }),
    ..ObjectDef::NONE
};

/// `> Sonic Grenade (ability)`: its numbers, the burst's circle round the point it is thrown at, within the Guard's
/// Range (`crate::grenades`). All placeholders (`> Sonic Grenade placeholders`, under the unit's cost).
pub(crate) const SONIC_GRENADE: AbilityDef = AbilityDef {
    name: "Sonic Grenade",
    // It carries one instead (`crate::grenades`).
    cost: 0.0,
    area: AbilityArea::Thrown,
    radius: 1.0,
    affects: Affects::Infantry,
    effect: BuffEffect::Slow {
        movement_percent: -40,
        attack_cycle_percent: 150,
    },
    duration: 5.0,
    cooldown: 0.0,
    // No research (`> Sonic Grenade (ability)`): its Tech gate is the Vault, `requires`.
    gate: None,
    // `> Sonic Grenade placeholders`: its Vault rearm.
    rearm: 5.0,
    // `> Sonic Grenade (ability)`; `core/tech_and_research.md > Tech Gates`.
    requires: Some(ObjectKind::Vault),
    // Its attack's grenade, `> AttackAttributes`.
    projectile_speed: per_sec(512.0),
};

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;
    use crate::combat::domain_allows;
    use crate::defs::Domain;
    use crate::defs::syndicate::tests::timings;
    use crate::units::SU_PER_GU;

    /// The M1 unit: a 36×36 HeavyInfantry unit, MaxHP 120, PointArmor 1, StrideMovement
    /// with a MaxSpeed of 5, TunnelSpaceCost 1.
    #[test]
    fn the_guard_follows_the_design() {
        let guard = ObjectKind::Guard.def();
        assert_eq!(guard.half_extents(), Some(Vec2::new(18.0, 18.0)));
        assert_eq!(guard.max_hp, Some(120.0));
        let one = Armor { point: 1.0 };
        assert_eq!(guard.armor, one, "PointArmor - 1");
        assert_eq!(guard.faction, Some(Faction::Syndicate));
        let unit = guard.unit.as_ref().unwrap();
        assert_eq!(unit.base, UnitBase::HeavyInfantry);
        let MovementAttrs::Stride { turn_rate, .. } = unit.movement else {
            panic!("{:?} is not StrideMovement", unit.base);
        };
        assert_eq!(turn_rate, PI / 4.0);
        assert_eq!(unit.movement.max_speed(), 4.5);
        let attack = unit.attack.unwrap();
        assert_eq!((attack.damage, attack.range, attack.reload_ticks), (8.0, 4.0, 12));
        assert_eq!(unit.tunnel_space_cost, Some(1));
    }

    /// `> AttackAttributes`: the Guard's laser rifle hits ground and air (TargetDomain Universal), instantly, for 8
    /// damage, one shot every 24 ticks (Aim 3, Fire 2, Cooldown 7, Reload 12).
    #[test]
    fn the_guards_laser_rifle_hits_ground_and_air_every_24_ticks() {
        let guard = ObjectKind::Guard.def();
        let attack = guard.unit.as_ref().unwrap().attack.unwrap();
        assert_eq!(attack.target_domain, TargetDomain::Universal);
        for domain in [Domain::Ground, Domain::Air] {
            assert!(domain_allows(attack.target_domain, domain), "{domain:?}");
        }
        assert_eq!(
            attack.attack_type,
            AttackType::FullyConnected(FullyConnectedSubtype::Ranged),
            "instant hit: it can't miss"
        );
        assert_eq!(attack.projectile_speed, None);
        assert_eq!((attack.target_type, attack.damage), (TargetType::SingleTarget, 8.0));
        assert_eq!(timings(&attack), ((3, 2, 7, 12), 24), "one shot every 24 ticks");
        assert_eq!((attack.range, attack.min_range), (4.0, 0.0));
        assert_eq!((guard.max_hp, guard.sight_range), (Some(120.0), 7.0));
    }

    /// `> Sonic Grenade (ability)` and `> Sonic Grenade placeholders`: a cast among its spells, thrown at a point
    /// within its Range; a burst of 1 grid unit (64 su) that slows every infantry unit, whoever's, for 5 s
    /// (80 frames): movement ×0.6, attack cycle ×1.5; free, with no cooldown, its Tech gate a Vault.
    #[test]
    fn the_sonic_grenade_follows_the_design() {
        let unit = ObjectKind::Guard.def().unit.as_ref().unwrap();
        assert_eq!(unit.spells, &[SpellDef::Cast(AreaAbility::SonicGrenade)][..]);
        let grenade = AreaAbility::SonicGrenade;
        let def = grenade.def();
        assert_eq!(
            (def.name, def.area, def.radius * SU_PER_GU),
            ("Sonic Grenade", AbilityArea::Thrown, 64.0)
        );
        assert_eq!(
            def.effect,
            BuffEffect::Slow {
                movement_percent: -40,
                attack_cycle_percent: 150
            }
        );
        assert_eq!(
            (grenade.duration(), grenade.cooldown(), def.cost, def.gate),
            (160, 0, 0.0, None)
        );
        assert_eq!((def.requires, def.projectile_speed), (Some(ObjectKind::Vault), 16.0));
        // Its Vault rearm, frames.
        assert_eq!(crate::units::seconds(def.rearm), 160);
        for (kind, slowed) in [
            (ObjectKind::Grenadier, true),
            (ObjectKind::Guard, true),
            (ObjectKind::Recruit, true),
            (ObjectKind::AssaultBike, false),
            (ObjectKind::Specter, false),
            (ObjectKind::Tunnel, false),
        ] {
            assert_eq!(grenade.affects(kind), slowed, "{kind:?}");
        }
        assert!(!def.affects.own_only(), "every owner's");
    }
}
