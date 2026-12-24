//! The Agent — `factions/syndicate/units/agent.md`.

use crate::defs::units::{
    AttackAttrs, AttackType, DropOffChoice, FullyConnectedSubtype, LoadDef, MovementAttrs, Nearest, RepairDef,
    RepairPayment, RepairTargets, TargetDomain, TargetType, UnitBase, UnitDef, WorkerDef,
};
use crate::defs::{Armor, Category, HEAVY_INFANTRY_SILHOUETTE, ObjectDef, ObjectKind};
use crate::defs::{ArmorUpgrade, ResearchLine};
use crate::defs::{DEFAULT_STRIDE_CYCLE, DEFAULT_STRIDE_PATTERN};
use crate::math::PI;
use crate::player::Faction;
use crate::units::{per_sec, secs};

/// `factions/syndicate/units/agent.md`: the Syndicate's worker, with its pistol and its gathering of Space Crystals and
/// Supplies (`> Gathering`: its `worker`), and its Tunnels (`> Building`: its `builds`).
pub(crate) const AGENT: ObjectDef = ObjectDef {
    kind: ObjectKind::Agent,
    name: "Agent",
    faction: Some(Faction::Syndicate),
    category: Category::Unit,
    footprint: HEAVY_INFANTRY_SILHOUETTE,
    selectable: true,
    // Not listed for the Agent; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    groupable: false,
    sight_range: 7.0,
    max_hp: Some(100.0),
    armor: Armor { point: 0.0 },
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
            max_speed: per_sec(192.0),
            turn_rate: per_sec(8.0 * PI),
            stride_cycle: DEFAULT_STRIDE_CYCLE,
            stride_pattern: DEFAULT_STRIDE_PATTERN,
        },
        rugged_terrain_defense_bonus: None,
        turret: None,
        // The pistol: one shot every 28 frames (`systems/units.md > Infantry relationships > Phase splits`).
        attack: Some(AttackAttrs {
            attack_type: AttackType::FullyConnected(FullyConnectedSubtype::Ranged),
            target_domain: TargetDomain::Ground,
            target_type: TargetType::SingleTarget,
            damage: 5.0,
            range: 2.0,
            aim_ticks: secs(3.0 / 32.0),
            firing_ticks: secs(2.0 / 32.0),
            cooldown_ticks: secs(2.0 / 32.0),
            reload_ticks: secs(21.0 / 32.0),
            ..AttackAttrs::BASE
        }),
        tunnel_space_cost: Some(1),
        // `> Gathering`: the Drone's job rules apply to Agents.
        worker: Some(WorkerDef {
            // `> Gathering > Space Crystals`
            crystals: LoadDef {
                carry_capacity: 50,
                pick_up_ticks: secs(4.0),
                drop_off_ticks: secs(4.0),
                pick_up_reach: 8.0,
                // `> Gathering > Space Crystals`, DropOffReach: a round Agent reaches the hatch from the corner beside
                // a patch flush against it.
                drop_off_reach: 9.0,
                per_resource: false,
            },
            // `> Gathering > Supplies`, and the rules at a station.
            supplies: Some(LoadDef {
                carry_capacity: 1,
                pick_up_ticks: secs(3.0),
                drop_off_ticks: secs(3.0),
                // The reaches for pick-up at a station and for drop-off at the Supplies hatch, placeholders as the
                // crystals' are; the drop-off's as the crystals', for a station flush against the hatch.
                pick_up_reach: 8.0,
                drop_off_reach: 9.0,
                per_resource: false,
            }),
            shares_patches: true,
            // `> Gathering rules`, Which Tunnel.
            drop_off: DropOffChoice::EachReturn(Nearest::StraightLine),
            // `> Gathering rules > Search radius`: the Drone's value (placeholder).
            search_radius: 6.0,
            // `factions/colonists/units/drone.md > Gathering Drones pass through each other`; `> Gathering > Space
            // Crystals > Close patches and traffic`.
            pass_through: false,
        }),
        // `> Repair`.
        repairs: Some(RepairDef {
            targets: RepairTargets::Kinds(&[
                (ObjectKind::Tunnel, RepairPayment::Free),
                (ObjectKind::LaserTurret, RepairPayment::Paid),
            ]),
        }),
        // `> Building > Tunnel Construction Flow`: the Tunnel alone
        // (`factions/syndicate/structures/laser_turret.md >
        // Construction`).
        builds: &[ObjectKind::Tunnel],
        // `> Tunnel Construction Flow`.
        shares_builds: false,
        ..UnitDef::NONE
    }),
    ..ObjectDef::NONE
};

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;
    use crate::combat::domain_allows;
    use crate::defs::Domain;
    use crate::defs::syndicate::tests::timings;

    #[test]
    fn the_agent_follows_the_design() {
        let agent = ObjectKind::Agent.def();
        assert_eq!(
            (agent.category, agent.faction, agent.silhouette()),
            (Category::Unit, Some(Faction::Syndicate), Some(Vec2::splat(41.0)))
        );
        let one = Armor { point: 0.0 };
        assert_eq!(
            (agent.max_hp, agent.max_shields, agent.armor, agent.sight_range),
            (Some(100.0), None, one, 7.0)
        );
        assert_eq!(
            (
                agent.selectable,
                agent.destructible,
                agent.groupable,
                agent.needs_flat_ground
            ),
            (true, true, false, false)
        );
        let unit = agent.unit.as_ref().unwrap();
        assert_eq!(unit.base, UnitBase::HeavyInfantry);
        let movement = MovementAttrs::Stride {
            max_speed: 6.0,
            turn_rate: PI / 4.0,
            stride_cycle: crate::defs::DEFAULT_STRIDE_CYCLE,
            stride_pattern: crate::defs::DEFAULT_STRIDE_PATTERN,
        };
        assert_eq!(unit.movement, movement);
        assert_eq!(
            (unit.turret.is_none(), unit.tunnel_space_cost, unit.worker.is_some()),
            (true, Some(1), true),
            "its gathering: `economy::gathering`'s tests have the numbers"
        );
        let attack = unit.attack.unwrap();
        assert_eq!(
            attack.attack_type,
            AttackType::FullyConnected(FullyConnectedSubtype::Ranged)
        );
        assert_eq!(
            (attack.target_domain, attack.target_type, attack.damage),
            (TargetDomain::Ground, TargetType::SingleTarget, 5.0)
        );
        assert!(domain_allows(attack.target_domain, Domain::Ground));
        assert!(!domain_allows(attack.target_domain, Domain::Air), "ground only");
        assert_eq!(
            (attack.range, attack.min_range, attack.projectile_speed),
            (2.0, 0.0, None)
        );
        assert_eq!(timings(&attack), ((3, 2, 2, 21), 28), "one shot every 28 frames");
    }
}
