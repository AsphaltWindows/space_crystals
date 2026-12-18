//! The Specter — `factions/syndicate/units/specter.md`.

use crate::defs::units::{
    AmmoDef, AttackAttrs, AttackType, BlastDomain, MovementAttrs, Rearm, TargetDomain, TargetType, UnitBase, UnitDef,
};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::defs::{ArmorUpgrade, ResearchLine, WeaponUpgrade};
use crate::defs::{CastCost, OnSelfDef, OnSelfEffect, SpellDef, Tech};
use crate::player::Faction;
use crate::units::{SU_PER_GU, per_sec, per_sec2, secs};

/// `factions/syndicate/units/specter.md`: it flies by its GliderMovement, circling when idle, and drops its one bomb
/// from its base, with no turret, as any DoublyDisjointed attack lands, after its fixed fall
/// (`AttackAttrs::fall_ticks`). It rearms by `systems/mechanics/aircraft_landing.md > Network base`
/// (`Rearm::Network`, a Vault's service), and goes in and out of a Tier 3 Tunnel's air doors as a Glider with vertical
/// landing (`systems/mechanics/aircraft_landing.md > Vertical`; `UnitDef::air_door_ticks`, an air target meanwhile).
/// The Aerospace Assembly trains it (`super::super::structures::aerospace_assembly`).
pub(crate) const SPECTER: ObjectDef = ObjectDef {
    kind: ObjectKind::Specter,
    name: "Specter",
    faction: Some(Faction::Syndicate),
    category: Category::Unit,
    footprint: Footprint::Silhouette { w: 56.0, h: 56.0 },
    selectable: true,
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    // Not listed: true, as for every unit whose commands are used all together, not one unit at a time
    // (`systems/controls/selection.md > SelectionGroup > No smart-casting`).
    groupable: true,
    sight_range: 6.0,
    max_hp: Some(140.0),
    armor: Armor { point: 1.0, full: 1.0 },
    // `factions/syndicate/structures/forge.md > Research`.
    armor_upgrade: Some(ArmorUpgrade {
        line: ResearchLine::HardenedFuselages,
        per_level: Armor { point: 1.0, full: 2.0 },
    }),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::Glider,
        movement: MovementAttrs::Glider {
            idle_speed: per_sec(96.0),
            max_speed: per_sec(176.0),
            acceleration: Some(per_sec2(128.0)),
            deceleration: Some(per_sec2(128.0)),
            max_centripetal_acceleration: per_sec2(128.0),
            idle_circle_gu: None,
        },
        rugged_terrain_defense_bonus: None,
        turret: None,
        attack: Some(AttackAttrs {
            // DoublyDisjointed is assumed. It can Attack Ground (`crate::combat::can_target_ground`).
            attack_type: AttackType::DoublyDisjointed,
            target_domain: TargetDomain::Ground,
            // AoE damage, its blast its TargetDomain's (`systems/combat.md > AoEDamage`).
            target_type: TargetType::AoE {
                radius: 80.0 / SU_PER_GU,
                blast: BlastDomain::Attack,
            },
            damage: 400.0,
            range: 1.0,
            aim_ticks: secs(0.125),
            firing_ticks: secs(0.125),
            cooldown_ticks: secs(0.25),
            // Its one bomb comes back by rearming (`UnitDef::ammo`), not by a reload.
            reload_ticks: 0,
            fall_ticks: Some(secs(1.5)),
            // `factions/syndicate/structures/chemical_plant.md > Research > Explosive Weapons`.
            upgrade: Some(WeaponUpgrade {
                line: ResearchLine::ExplosiveWeapons,
                per_level: 40.0,
            }),
            ..AttackAttrs::BASE
        }),
        // Refract (`factions/syndicate/units/specter.md > Refract (ability)`; `crate::refract`), its numbers
        // placeholders (`factions/syndicate/units/specter.md > Refract (ability)`).
        spells: &[SpellDef::OnSelf(OnSelfDef {
            effect: OnSelfEffect::Refract,
            cost: CastCost::Free,
            time: secs(5.0),
            cooldown: secs(30.0),
            gate: Some(Tech::Refract),
            // `factions/syndicate/units/specter.md > Refract (ability)`.
            flying_only: true,
        })],
        tunnel_space_cost: Some(3),
        // SeparationRadius 64 su: it must exceed the 56 su Silhouette.
        separation_radius: Some(64.0),
        air_door_ticks: secs(1.5),
        ammo: Some(AmmoDef {
            max: 1,
            rearm_ticks_per_ammo: secs(10.0),
            rearm: Rearm::Network {
                service: ObjectKind::Vault,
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
    use crate::combat::{can_target_ground, flight_of};
    use crate::defs::Domain;
    use crate::defs::syndicate::tests::timings;

    #[test]
    fn the_specter_follows_the_design() {
        let def = ObjectKind::Specter.def();
        assert_eq!(
            (def.name, def.category, def.faction),
            ("Specter", Category::Unit, Some(Faction::Syndicate))
        );
        assert_eq!(def.silhouette(), Some(Vec2::new(56.0, 56.0)));
        let one = Armor { point: 1.0, full: 1.0 };
        assert_eq!(
            (def.max_hp, def.max_shields, def.armor, def.sight_range),
            (Some(140.0), None, one, 6.0)
        );
        assert_eq!((def.selectable, def.destructible, def.groupable), (true, true, true));
        let unit = def.unit.as_ref().unwrap();
        assert_eq!((unit.base, unit.base_def().domain), (UnitBase::Glider, Domain::Air));
        let glider = MovementAttrs::Glider {
            idle_speed: 3.0,
            max_speed: 5.5,
            acceleration: Some(0.125),
            deceleration: Some(0.125),
            max_centripetal_acceleration: 0.125,
            idle_circle_gu: None,
        };
        assert_eq!(unit.movement, glider);
        assert_eq!(unit.turret, None, "it drops from its base");
        let attack = unit.attack.expect("its bomb");
        assert_eq!(
            (attack.attack_type, attack.target_domain),
            (AttackType::DoublyDisjointed, TargetDomain::Ground)
        );
        let blast = TargetType::AoE {
            radius: 1.25,
            blast: BlastDomain::Attack,
        };
        assert_eq!((attack.target_type, attack.damage), (blast, 400.0));
        assert_eq!(1.25 * SU_PER_GU, 80.0, "80 space units");
        assert_eq!((attack.range, attack.min_range), (1.0, 0.0));
        assert_eq!((attack.projectile_speed, attack.fall_ticks), (None, Some(48)));
        for to in [Vec2::new(SU_PER_GU, 0.0), Vec2::new(SU_PER_GU / 2.0, 0.0), Vec2::ZERO] {
            assert_eq!(flight_of(&attack, Vec2::ZERO, to), 48, "a 48-frame fall to {to}");
        }
        assert!(can_target_ground(attack.attack_type));
        assert_eq!(timings(&attack).0, (4, 4, 8, 0));
        let ammo = AmmoDef {
            max: 1,
            rearm_ticks_per_ammo: 320,
            rearm: Rearm::Network {
                service: ObjectKind::Vault,
            },
        };
        assert_eq!((unit.ammo, unit.air_door_ticks), (Some(ammo), 48));
        assert_eq!(unit.separation_radius, Some(64.0));
        assert!(64.0 > def.silhouette().unwrap().max_element());
        assert_eq!(
            (
                unit.tunnel_space_cost,
                unit.unit_control_cost,
                unit.beacon_capacity_cost
            ),
            (Some(3), None, None)
        );
    }
}
