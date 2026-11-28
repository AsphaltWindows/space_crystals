//! The Recruit — `factions/cults/units/recruit.md`.

use crate::defs::units::{
    AttackAttrs, AttackType, Augmentable, DropOffChoice, FullyConnectedSubtype, LoadDef, MELEE_CONTACT_GU,
    MovementAttrs, Nearest, RepairDef, RepairTargets, TargetDomain, TargetType, UnitBase, UnitDef, WorkerDef,
};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::math::PI;
use crate::player::Faction;

/// `factions/cults/units/recruit.md`: the Cults' basic worker unit, automatically produced by Recruitment Halls, with a
/// melee attack for basic self-defense. Its gathering (`> Gathering`) and its building (`> Building`) are in its
/// `worker`; its entering an Armory (`> Armory Entry`).
pub(crate) const RECRUIT: ObjectDef = ObjectDef {
    kind: ObjectKind::Recruit,
    name: "Recruit",
    faction: Some(Faction::Cults),                         // Faction - TheCults
    category: Category::Unit,                              // Entity Type - Unit
    footprint: Footprint::Silhouette { w: 24.0, h: 24.0 }, // Silhouette - 24x24 space units (square)
    selectable: true,                                      // `core/entities.md > Object Type > Selectable - true`
    destructible: true,                                    // Destructible - true
    groupable: true,                                       // Groupable - true (user, 2026-11-24)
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
            // AttackType: FullyConnected (Melee)
            attack_type: AttackType::FullyConnected(FullyConnectedSubtype::Melee),
            target_domain: TargetDomain::Ground,   // TargetDomain: Ground
            target_type: TargetType::SingleTarget, // TargetType: SingleTarget
            damage: 3.0,                           // Damage: 3
            // Range: melee (adjacent contact): a reach of 8 su, a placeholder.
            range: MELEE_CONTACT_GU,
            min_range: 0.0,         // none listed: contact is as near as a target gets
            projectile_speed: None, // FullyConnected: no projectile
            aim_ticks: 2,           // AimDuration: 2 frames
            firing_ticks: 8,        // FiringDuration: 8 frames
            cooldown_ticks: 1,      // CooldownDuration: 1 frame
            reload_ticks: 1,        // ReloadDuration: 1 frame
            surge: None,
        }),
        // Its Unit Control: the one Recruit it is (`factions/cults/overview.md > CultsResources > Unit Control`;
        // `factions/cults/structures/recruitment_hall.md > BaseRecruitProductionTime`): every Cults unit (miners,
        // builders,
        // staff and army) counts against its originating hall's capacity.
        unit_control_cost: Some(1),
        // `> Gathering`: Recruits gather Space Crystals and deliver them to Storage. One Gather job runs every worker;
        // this is
        // the Recruit's data.
        worker: Some(WorkerDef {
            crystals: LoadDef {
                carry_capacity: 2,   // CarryCapacity: 2 Space Crystals per load
                pick_up_ticks: 8,    // MiningDuration: 8 frames
                drop_off_ticks: 2,   // DropOffDuration: 2 frames
                pick_up_reach: 8.0,  // MiningReach: 8 space units (the design's placeholder)
                drop_off_reach: 8.0, // DropOffReach: 8 space units (the design's placeholder)
            },
            supplies: None,
            shares_patches: true, // Patch sharing: any number of Recruits may mine the same patch
            // `> Gathering`, Which Storage: the own completed Storage nearest to the Recruit itself, edge to edge, when
            // it
            // finishes mining, at every return.
            drop_off: DropOffChoice::EachReturn(Nearest::EdgeToEdge),
            // Placeholder (not in the design: the Recruit's sections name no search radius for a patch that runs out;
            // the Drone's
            // and the Agent's are 6 grid units, themselves placeholders).
            search_radius: 6.0,
            // `factions/colonists/units/drone.md > Gathering Drones pass through each other`: Drones only; other
            // factions'
            // workers (e.g. Cults Recruits) keep normal collision while mining.
            pass_through: false,
            // `> Building`: Recruits construct Cults buildings from outside the site and can assist in-progress
            // construction;
            // `> Constructs`, every building the design lists, in the order of their menu. A group shares one build
            // (`factions/cults/economy.md > Build Command`).
            builds: &[
                ObjectKind::RecruitmentHall,
                ObjectKind::Storage,
                ObjectKind::Armory,
                ObjectKind::Altar,
                ObjectKind::Temple,
                ObjectKind::Cathedral,
                ObjectKind::Shrine,
                ObjectKind::Garrison,
                ObjectKind::Gunworks,
                ObjectKind::MachineShop,
                ObjectKind::ScrapHangar,
                ObjectKind::Airstrip,
                ObjectKind::ChopShop,
            ],
            shares_builds: true,
        }),
        // `factions/cults/augmentation.md > Increments`: unarmed units, currently only the Recruit.
        augmentable: Some(Augmentable { unarmed: true }),
        // `> Repair`: Recruits can repair own buildings and vehicles, which costs Space Crystals.
        repairs: Some(RepairDef {
            targets: RepairTargets::OwnBuildingsAndVehicles,
        }),
        ..UnitDef::NONE
    }),
    ..ObjectDef::NONE
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::defs::cults::tests::{assert_infantry, timings};

    /// The Cults' worker: LightInfantry, 24×24, MaxHP 40, no armour, SightRange 5, Groupable, MaxSpeed 4, with its
    /// melee
    /// attack for basic self-defense: FullyConnected Melee, ground only, single target, 3 damage at contact, one blow
    /// every
    /// 12 frames (Aim 2, Fire 8, Cooldown 1, Reload 1); Unit Control 1. `> Gathering`: 2 a load, 8 frames of mining and
    /// 2
    /// of unloading, reaches of 8 su, shared patches, normal collision, no Supplies; the Storage nearest to it at each
    /// return. `> Building`: it builds every Cults building, a group sharing one build.
    #[test]
    fn the_recruit_follows_the_design() {
        let attack = assert_infantry(ObjectKind::Recruit);
        assert_eq!(
            attack.attack_type,
            AttackType::FullyConnected(FullyConnectedSubtype::Melee)
        );
        assert_eq!(
            (attack.target_domain, attack.target_type, attack.damage),
            (TargetDomain::Ground, TargetType::SingleTarget, 3.0)
        );
        assert_eq!(
            (attack.range, attack.min_range, attack.projectile_speed),
            (MELEE_CONTACT_GU, 0.0, None)
        );
        assert_eq!(timings(&attack), ((2, 8, 1, 1), 12), "one blow every 12 frames");
        let def = ObjectKind::Recruit.def();
        assert_eq!(def.name, "Recruit");
        let worker = def.unit.as_ref().unwrap().worker.expect("a worker");
        let crystals = LoadDef {
            carry_capacity: 2,
            pick_up_ticks: 8,
            drop_off_ticks: 2,
            pick_up_reach: 8.0,
            drop_off_reach: 8.0,
        };
        assert_eq!((worker.crystals, worker.supplies), (crystals, None));
        assert!(worker.shares_patches && !worker.pass_through);
        assert_eq!(
            worker.drop_off,
            DropOffChoice::EachReturn(Nearest::EdgeToEdge),
            "design change 0375: the nearest to the Recruit, at every return"
        );
        assert_eq!(worker.search_radius, 6.0, "a placeholder: the other workers' radius");
        // `> Building`, `> Constructs`: every building, as one group's build.
        assert_eq!(
            worker.builds,
            [
                ObjectKind::RecruitmentHall,
                ObjectKind::Storage,
                ObjectKind::Armory,
                ObjectKind::Altar,
                ObjectKind::Temple,
                ObjectKind::Cathedral,
                ObjectKind::Shrine,
                ObjectKind::Garrison,
                ObjectKind::Gunworks,
                ObjectKind::MachineShop,
                ObjectKind::ScrapHangar,
                ObjectKind::Airstrip,
                ObjectKind::ChopShop
            ]
        );
        assert!(worker.shares_builds, "a group shares one build (plan decision T59)");
    }
}
