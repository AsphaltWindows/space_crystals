//! The Grenadier — `factions/syndicate/units/grenadier.md`, and its Sonic Grenade ([`SONIC_GRENADE`],
//! `crate::grenades`).

use crate::defs::units::{
    AttackAttrs, AttackType, BlastDomain, MovementAttrs, TargetDomain, TargetType, UnitBase, UnitDef,
};
use crate::defs::{
    AbilityArea, AbilityDef, Affects, AreaAbility, Armor, BuffEffect, Category, Footprint, ObjectDef, ObjectKind,
    SpellDef,
};
use crate::defs::{ArmorUpgrade, ResearchLine, WeaponUpgrade};
use crate::defs::{DEFAULT_STRIDE_CYCLE, DEFAULT_STRIDE_PATTERN};
use crate::math::PI;
use crate::player::Faction;
use crate::units::{SU_PER_GU, per_sec, secs};

/// `factions/syndicate/units/grenadier.md`: produced at the Hideout behind a Chemical Plant (its recipe there,
/// `defs::syndicate::structures::hideout`, with its TechPrerequisite). Its grenade is a DoublyDisjointed area attack
/// (`crate::combat::projectiles`, `crate::combat::area`) and it can Attack Ground
/// (`systems/combat.md > AttackType`). Its Sonic Grenade is a cast among its spells, one it carries
/// (`crate::grenades`).
pub(crate) const GRENADIER: ObjectDef = ObjectDef {
    kind: ObjectKind::Grenadier,
    name: "Grenadier",
    faction: Some(Faction::Syndicate),
    category: Category::Unit,
    footprint: Footprint::Silhouette { w: 36.0, h: 36.0 },
    selectable: true,
    // Not listed for the Grenadier; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    groupable: true,
    sight_range: 7.0,
    max_hp: Some(100.0),
    armor: Armor { point: 0.0, full: 0.0 },
    // `factions/syndicate/structures/forge.md > Research`.
    armor_upgrade: Some(ArmorUpgrade {
        line: ResearchLine::CombatSuits,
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
            attack_type: AttackType::DoublyDisjointed,
            target_domain: TargetDomain::Ground,
            // `systems/combat.md > AoEDamage`.
            target_type: TargetType::AoE {
                radius: 48.0 / SU_PER_GU,
                blast: BlastDomain::Attack,
            },
            damage: 75.0,
            range: 5.0,
            projectile_speed: Some(per_sec(512.0)),
            aim_ticks: secs(4.0 / 32.0),
            firing_ticks: secs(3.0 / 32.0),
            cooldown_ticks: secs(17.0 / 32.0),
            reload_ticks: secs(24.0 / 32.0),
            // `factions/syndicate/structures/chemical_plant.md > Research > Explosive Weapons`.
            upgrade: Some(WeaponUpgrade {
                line: ResearchLine::ExplosiveWeapons,
                per_level: 15.0,
            }),
            ..AttackAttrs::BASE
        }),
        tunnel_space_cost: Some(1),
        spells: &[SpellDef::Cast(AreaAbility::SonicGrenade)],
        ..UnitDef::NONE
    }),
    ..ObjectDef::NONE
};

/// `> Sonic Grenade (ability)`: its numbers, the burst's circle round the point it is thrown at; its Range is the
/// grenade's (`crate::grenades`). All placeholders (`> Sonic Grenade placeholders`, under the unit's cost).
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
    use crate::combat::{can_target_ground, domain_allows, flight_ticks, hits_domain};
    use crate::defs::Domain;
    use crate::defs::syndicate::tests::timings;

    #[test]
    fn the_grenadier_follows_the_design() {
        let def = ObjectKind::Grenadier.def();
        assert_eq!(
            (def.name, def.category, def.faction),
            ("Grenadier", Category::Unit, Some(Faction::Syndicate))
        );
        assert_eq!(def.half_extents(), Some(Vec2::new(18.0, 18.0)), "36x36");
        assert_eq!((def.max_hp, def.max_shields), (Some(100.0), None));
        let one = Armor { point: 0.0, full: 0.0 };
        assert_eq!((def.armor, def.sight_range), (one, 7.0));
        assert_eq!((def.selectable, def.destructible, def.groupable), (true, true, true));
        let unit = def.unit.as_ref().unwrap();
        assert_eq!(unit.base, UnitBase::HeavyInfantry);
        let MovementAttrs::Stride {
            turn_rate, max_speed, ..
        } = unit.movement
        else {
            panic!("{:?} is not StrideMovement", unit.movement);
        };
        assert_eq!(turn_rate, PI / 4.0);
        assert_eq!(max_speed, 2.5);
        assert_eq!((unit.turret, unit.worker), (None, None));
        assert_eq!(
            (
                unit.tunnel_space_cost,
                unit.unit_control_cost,
                unit.beacon_capacity_cost
            ),
            (Some(1), None, None)
        );
    }

    /// `> AttackAttributes`: a DoublyDisjointed Ground attack of Damage 100 over a circle of 40 space units, 0.625 grid
    /// units, at a Range of 5 grid units and no MinRange; its projectile flies 512 space units a second (32 a frame,
    /// `systems/units.md > Infantry relationships > Projectile speeds`), so a 5 GU throw takes 0.625 s (10 frames) and
    /// a 4 GU one 8; one grenade per 48 frames (Aim 4, Firing 3, Cooldown 17, Reload 24). It targets ground units, not
    /// air ones, and its blast hits the ground and the underground objects under it (`systems/combat.md > AoEDamage`),
    /// not the air; and it can target the ground.
    #[test]
    fn its_grenade_is_a_slow_area_attack_that_can_target_the_ground() {
        let attack = ObjectKind::Grenadier.def().unit.as_ref().unwrap().attack.unwrap();
        assert_eq!(attack.attack_type, AttackType::DoublyDisjointed);
        assert_eq!(attack.target_domain, TargetDomain::Ground);
        assert_eq!(
            attack.target_type,
            TargetType::AoE {
                radius: 0.75,
                blast: BlastDomain::Attack
            }
        );
        assert_eq!(0.75 * SU_PER_GU, 48.0, "48 space units");
        assert_eq!((attack.damage, attack.range, attack.min_range), (75.0, 5.0, 0.0));
        assert_eq!(attack.projectile_speed, Some(16.0));
        let four_gu = flight_ticks(Vec2::ZERO, Vec2::new(4.0 * SU_PER_GU, 0.0), attack.projectile_speed);
        assert_eq!(four_gu, 16, "0.5 seconds at 16 frames a second");
        let five_gu = flight_ticks(Vec2::ZERO, Vec2::new(5.0 * SU_PER_GU, 0.0), attack.projectile_speed);
        assert_eq!(five_gu, 20, "0.625 seconds");
        assert_eq!(timings(&attack), ((4, 3, 17, 24), 48), "one grenade per 48 frames");
        assert!(can_target_ground(attack.attack_type));
        let domain = attack.target_domain;
        assert!(domain_allows(domain, Domain::Ground) && !domain_allows(domain, Domain::Air));
        let blast = [Domain::Ground, Domain::Underground, Domain::Air].map(|target| hits_domain(domain, target));
        assert_eq!(blast, [true, true, false]);
    }

    /// `> Sonic Grenade (ability)` and `> Sonic Grenade placeholders`: a cast among its spells, thrown at a point
    /// within its grenade's Range; a burst of 1 grid unit (64 su) that slows every infantry unit, whoever's, for 5 s
    /// (80 frames): movement ×0.6, attack cycle ×1.5; free, with no cooldown, its Tech gate a Vault.
    #[test]
    fn the_sonic_grenade_follows_the_design() {
        let unit = ObjectKind::Grenadier.def().unit.as_ref().unwrap();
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
