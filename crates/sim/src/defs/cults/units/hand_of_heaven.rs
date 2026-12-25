//! The Hand of Heaven — `factions/cults/units/hand_of_heaven.md`.

use crate::defs::units::{
    AttackAttrs, AttackType, BlastDomain, DEFAULT_SPIN_FACTOR, MovementAttrs, TargetDomain, TargetType, TurretAttrs,
    UnitBase, UnitDef,
};
use crate::defs::{
    Armor, ArmorUpgrade, BlightDef, Category, Footprint, ObjectDef, ObjectKind, PayloadsDef, ResearchLine, Tech,
};
use crate::math::PI;
use crate::player::Faction;
use crate::units::{SU_PER_GU, per_sec, per_sec2, secs};

/// The Silhouette's length in su: its footprint's, and the length its treads turn by (`MovementAttrs::spin_rate`).
const LENGTH: f32 = 64.0;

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
    // Silhouette 64x40 space units (length x width): its length along its facing (`systems/units.md > Silhouette
    // Rotation`), turned with the facing (`ObjectDef::silhouette_turns`).
    footprint: Footprint::Silhouette { w: LENGTH, h: 40.0 },
    selectable: true,
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    groupable: true,
    sight_range: 7.0,
    max_hp: Some(200.0),
    armor: Armor { point: 2.0 },
    // `factions/cults/structures/grease_pit.md > Welded Armor`.
    armor_upgrade: Some(ArmorUpgrade {
        line: ResearchLine::WeldedArmor,
        per_level: Armor { point: 1.0 },
    }),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::TrackedVehicle,
        // SpeedTurnRadiusMovement: it spins about 19° a frame when stopped, and can't turn at full speed.
        movement: MovementAttrs::SpeedTurnRadius {
            track_width: 30.0,
            length: LENGTH,
            spin_factor: DEFAULT_SPIN_FACTOR,
            acceleration: Some(per_sec2(128.0)),
            deceleration: Some(per_sec2(256.0)),
            max_speed: per_sec(192.0),
            reverse_max_speed: per_sec(40.0),
        },
        rugged_terrain_defense_bonus: None,
        turret: Some(TurretAttrs {
            turn_angle: 20.0 * PI / 180.0,
            turn_rate: per_sec(64.0 * PI / 180.0),
        }),
        attack: Some(AttackAttrs {
            // CanTargetGround is derived (`crate::combat::can_target_ground`).
            attack_type: AttackType::DoublyDisjointed,
            target_domain: TargetDomain::Ground,
            target_type: TargetType::AoE {
                radius: 96.0 / SU_PER_GU,
                // Its TargetDomain's, Ground (`systems/combat.md > AoEDamage`): the Rocketman's rule is its own.
                blast: BlastDomain::Attack,
            },
            damage: 600.0,
            range: 14.0,
            min_range: 4.0,
            projectile_speed: Some(per_sec(128.0)),
            aim_ticks: secs(3.0),
            firing_ticks: secs(0.125),
            cooldown_ticks: secs(0.25),
            reload_ticks: secs(6.0),
            ..AttackAttrs::BASE
        }),
        // `> Produced at - Junkyard`: its 3 Recruits are its Unit Control cost.
        unit_control_cost: Some(3),
        deploy: None,
        // `> Payloads: Smite and Blight`; its numbers: `> Placeholder stats`, Blight Payload.
        payloads: Some(PayloadsDef {
            gate: Tech::BlightPayload,
            blight: BlightDef {
                lifetime: secs(12.0),
                damage_per_second: 3.0,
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
        assert_eq!(def.silhouette(), Some(Vec2::new(64.0, 40.0)), "length x width");
        let two = Armor { point: 2.0 };
        assert_eq!(
            (def.max_hp, def.max_shields, def.armor, def.sight_range),
            (Some(200.0), None, two, 7.0)
        );
        assert_eq!((def.selectable, def.destructible, def.groupable), (true, true, true));
        let unit = def.unit.as_ref().unwrap();
        assert_eq!(unit.base, UnitBase::TrackedVehicle);
        let tracked = MovementAttrs::SpeedTurnRadius {
            track_width: 30.0,
            length: 64.0,
            spin_factor: 3.0,
            acceleration: Some(0.125),
            deceleration: Some(0.25),
            max_speed: 6.0,
            reverse_max_speed: 1.25,
        };
        assert_eq!(unit.movement, tracked);
        // Two ticks a frame of the design's 16.
        let frame = unit.movement.spin_rate().unwrap().to_degrees() * 2.0;
        assert!((frame - 19.0).abs() < 0.5, "about 19° a frame: {frame}");
        assert!(
            unit.can_reverse(),
            "a TrackedVehicle has CanReverse, and backs up at its ReverseMaxSpeed"
        );
        let turret = unit.turret.expect("its launcher");
        assert!((turret.turn_angle.to_degrees() - 20.0).abs() < 1e-4, "20° in all");
        assert!((turret.turn_rate.to_degrees() - 2.0).abs() < 1e-4, "4° a tick");
        let attack = unit.attack.expect("its missile");
        assert_eq!(attack.attack_type, AttackType::DoublyDisjointed, "no homing");
        assert!(can_target_ground(attack.attack_type), "CanTargetGround");
        assert_eq!(
            (attack.target_domain, attack.target_type, attack.damage),
            (
                TargetDomain::Ground,
                TargetType::AoE {
                    radius: 1.5,
                    blast: BlastDomain::Attack
                },
                600.0
            )
        );
        assert!(domain_allows(attack.target_domain, Domain::Ground));
        assert!(!domain_allows(attack.target_domain, Domain::Air), "ground only");
        assert_eq!(
            (attack.range, attack.min_range, attack.projectile_speed),
            (14.0, 4.0, Some(4.0))
        );
        assert_eq!(timings(&attack), ((96, 4, 8, 192), 300), "one missile per 150 frames");
        assert_eq!((unit.deploy, unit.worker), (None, None), "it never deploys");
        assert_eq!(
            (
                unit.unit_control_cost,
                unit.tunnel_space_cost,
                unit.beacon_capacity_cost
            ),
            (Some(3), None, None)
        );
    }
}
