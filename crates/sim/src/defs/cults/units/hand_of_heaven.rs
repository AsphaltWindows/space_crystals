//! The Hand of Heaven — `factions/cults/units/hand_of_heaven.md`.

use crate::defs::units::{
    AttackAttrs, AttackType, BlastDomain, DEFAULT_SPIN_FACTOR, MovementAttrs, TargetDomain, TargetType, TurretAttrs,
    UnitBase, UnitDef,
};
use crate::defs::{
    Armor, ArmorUpgrade, BlightDef, Category, Footprint, ObjectDef, ObjectKind, PayloadsDef, PoisonPulse, ResearchLine,
    Tech,
};
use crate::math::PI;
use crate::player::Faction;
use crate::units::{SU_PER_GU, per_sec, per_sec2, secs};

/// The Silhouette's length in su: its footprint's, and the length its treads turn by (`MovementAttrs::spin_rate`).
const LENGTH: f32 = 128.0;

/// `factions/cults/units/hand_of_heaven.md` (`crate::defs::cults::structures::junkyard`). It aims by its hull too: its
/// launcher's arc is less than a full turn, so for a target outside it, it goes the soonest way to a firing position,
/// driving to one or turning where it stands, phase 5d spinning its hull (`crate::orders::approach`,
/// `crate::orders::engage`, `crate::movement`; `systems/controls/command_behaviors.md > AttackingObject > Algorithm`
/// 4). Its base is free all
/// through its attack sequence, as every turret unit's is (`crate::combat::base_is_free`). Its missile is an area
/// attack, as the Grenadier's grenade is (`crate::combat::projectiles`, `crate::combat::area`); no attack targets a
/// projectile, so nothing shoots it down. On Hold its launcher keeps to its arc
/// (`systems/controls/command_behaviors.md > HoldingPosition` 2).
pub(crate) const HAND_OF_HEAVEN: ObjectDef = ObjectDef {
    kind: ObjectKind::HandOfHeaven,
    name: "Hand of Heaven",
    faction: Some(Faction::Cults),
    category: Category::Unit,
    // Its Silhouette's length lies along its facing (`systems/units.md > Silhouette Rotation`), turned with the
    // facing (`ObjectDef::silhouette_turns`).
    footprint: Footprint::Silhouette { w: LENGTH, h: 68.0 },
    selectable: true,
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    groupable: true,
    sight_range: 7.0,
    max_hp: Some(240.0),
    armor: Armor { point: 0.0 },
    // `factions/cults/structures/grease_pit.md > Welded Armor`.
    armor_upgrade: Some(ArmorUpgrade {
        line: ResearchLine::WeldedArmor,
        per_level: Armor { point: 1.0 },
    }),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::TrackedVehicle,
        // SpeedTurnRadiusMovement: it spins in place when stopped (`MovementAttrs::spin_rate`), and can't turn at full
        // speed.
        movement: MovementAttrs::SpeedTurnRadius {
            track_width: 56.0,
            length: LENGTH,
            spin_factor: DEFAULT_SPIN_FACTOR,
            acceleration: Some(per_sec2(192.0)),
            deceleration: Some(per_sec2(384.0)),
            max_speed: per_sec(192.0),
            reverse_max_speed: per_sec(192.0),
        },
        rugged_terrain_defense_bonus: None,
        turret: Some(TurretAttrs {
            turn_angle: 20.0 * PI / 180.0,
            turn_rate: per_sec(180.0 * PI / 180.0),
        }),
        attack: Some(AttackAttrs {
            // CanTargetGround is derived (`crate::combat::can_target_ground`).
            attack_type: AttackType::DoublyDisjointed,
            target_domain: TargetDomain::Ground,
            target_type: TargetType::AoE {
                radius: 48.0 / SU_PER_GU,
                // Its TargetDomain's, Ground (`systems/combat.md > AoEDamage`): the Rocketman's rule is its own.
                blast: BlastDomain::Attack,
            },
            damage: 250.0,
            range: 11.0,
            min_range: 3.0,
            // A fixed flight in place of a ProjectileSpeed (`systems/combat.md > ProjectileSpeed`).
            projectile_speed: None,
            fall_ticks: Some(secs(3.0)),
            aim_ticks: secs(2.0),
            firing_ticks: secs(0.125),
            cooldown_ticks: secs(0.25),
            reload_ticks: secs(2.625),
            ..AttackAttrs::BASE
        }),
        // `> Produced at - Junkyard`: its 3 Recruits are its Unit Control cost.
        unit_control_cost: Some(3),
        deploy: None,
        // `> Payloads: Smite and Blight`; its numbers: `> Placeholder stats`, Blight Payload.
        payloads: Some(PayloadsDef {
            gate: Tech::BlightPayload,
            blight: BlightDef {
                radius: 96.0 / SU_PER_GU,
                lifetime: secs(12.0),
                pulse: PoisonPulse {
                    damage: 3.0,
                    every: secs(0.75),
                },
            },
        }),
        ..UnitDef::NONE
    }),
    ..ObjectDef::NONE
};

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;
    use crate::combat::{can_target_ground, domain_allows};
    use crate::defs::Domain;
    use crate::defs::cults::tests::timings;

    #[test]
    fn the_hand_of_heaven_follows_the_design() {
        let def = ObjectKind::HandOfHeaven.def();
        assert_eq!(
            (def.name, def.category, def.faction),
            ("Hand of Heaven", Category::Unit, Some(Faction::Cults))
        );
        assert_eq!(def.silhouette(), Some(Vec2::new(128.0, 68.0)), "length x width");
        let none = Armor { point: 0.0 };
        assert_eq!(
            (def.max_hp, def.max_shields, def.armor, def.sight_range),
            (Some(240.0), None, none, 7.0)
        );
        let full = crate::combat::full_armor(def.armor.point, def.area());
        assert_eq!(full, 0.0, "FullArmor 0 by the area rule");
        assert_eq!((def.selectable, def.destructible, def.groupable), (true, true, true));
        let unit = def.unit.as_ref().unwrap();
        assert_eq!(unit.base, UnitBase::TrackedVehicle);
        let tracked = MovementAttrs::SpeedTurnRadius {
            track_width: 56.0,
            length: 128.0,
            spin_factor: 3.0,
            acceleration: Some(0.1875),
            deceleration: Some(0.375),
            max_speed: 6.0,
            reverse_max_speed: 6.0,
        };
        assert_eq!(unit.movement, tracked);
        let spin = unit.movement.spin_rate().unwrap();
        let per_second = spin.to_degrees() * 32.0;
        assert!(
            (per_second - 123.0).abs() < 0.5,
            "about 123° a second at rest: {per_second}"
        );
        let half_turn = PI / spin / 32.0;
        assert!(
            (half_turn - 1.5).abs() < 0.05,
            "180° in place in about 1.5 s: {half_turn}"
        );
        assert!(
            unit.can_reverse(),
            "a TrackedVehicle has CanReverse, and backs up at its ReverseMaxSpeed"
        );
        let turret = unit.turret.expect("its launcher");
        assert!((turret.turn_angle.to_degrees() - 20.0).abs() < 1e-4, "20° in all");
        assert!(
            (turret.turn_rate.to_degrees() * 32.0 - 180.0).abs() < 1e-3,
            "180° a second"
        );
        let attack = unit.attack.expect("its missile");
        assert_eq!(attack.attack_type, AttackType::DoublyDisjointed, "no homing");
        assert!(can_target_ground(attack.attack_type), "CanTargetGround");
        assert_eq!(
            (attack.target_domain, attack.target_type, attack.damage),
            (
                TargetDomain::Ground,
                TargetType::AoE {
                    radius: 0.75,
                    blast: BlastDomain::Attack
                },
                250.0
            )
        );
        assert!(domain_allows(attack.target_domain, Domain::Ground));
        assert!(!domain_allows(attack.target_domain, Domain::Air), "ground only");
        assert_eq!((attack.range, attack.min_range), (11.0, 3.0));
        assert_eq!(
            (attack.projectile_speed, attack.fall_ticks),
            (None, Some(96)),
            "a fixed 3 s flight in place of a ProjectileSpeed"
        );
        assert_eq!(timings(&attack), ((64, 4, 8, 84), 160), "one missile per 5 s");
        assert_eq!((unit.deploy, unit.worker), (None, None), "it never deploys");
        assert_eq!(
            (
                unit.unit_control_cost,
                unit.tunnel_space_cost,
                unit.beacon_capacity_cost
            ),
            (Some(3), None, None)
        );
        let payloads = unit.payloads.expect("its payloads");
        assert_eq!(
            payloads.blight,
            BlightDef {
                radius: 1.5,
                lifetime: 384,
                pulse: PoisonPulse { damage: 3.0, every: 24 },
            },
            "a patch of 96 su, its own, for 12 s; 3 HP every 0.75 s"
        );
    }
}
