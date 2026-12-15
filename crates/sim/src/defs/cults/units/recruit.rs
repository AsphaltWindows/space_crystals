//! The Recruit — `factions/cults/units/recruit.md`.

use crate::defs::units::{
    AttackAttrs, AttackType, Augmentable, DropOffChoice, FullyConnectedSubtype, LoadDef, MELEE_CONTACT_GU,
    MovementAttrs, Nearest, RepairDef, RepairTargets, TargetDomain, TargetType, UnitBase, UnitDef, WorkerDef,
};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::defs::{DEFAULT_STRIDE_CYCLE, DEFAULT_STRIDE_PATTERN};
use crate::math::PI;
use crate::player::Faction;
use crate::units::{per_sec, secs};

/// `factions/cults/units/recruit.md`: the Cults' worker, made by Recruitment Halls, with a melee attack to defend
/// itself. Its gathering (`> Gathering`) and its building (`> Building`) are in its `worker`; its entering an Armory
/// (`> Armory Entry`).
pub(crate) const RECRUIT: ObjectDef = ObjectDef {
    kind: ObjectKind::Recruit,
    name: "Recruit",
    faction: Some(Faction::Cults),
    category: Category::Unit,
    footprint: Footprint::Silhouette { w: 24.0, h: 24.0 },
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 5.0,
    max_hp: Some(45.0),
    armor: Armor { point: 0.0, full: 0.0 },
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::LightInfantry,
        // UnitBaseAttributes[LightInfantry]
        movement: MovementAttrs::Stride {
            max_speed: per_sec(64.0),
            turn_rate: per_sec(8.0 * PI),
            stride_cycle: DEFAULT_STRIDE_CYCLE,
            stride_pattern: DEFAULT_STRIDE_PATTERN,
        },
        rugged_terrain_defense_bonus: Some(0.5),
        turret: None,
        attack: Some(AttackAttrs {
            attack_type: AttackType::FullyConnected(FullyConnectedSubtype::Melee),
            target_domain: TargetDomain::Ground,
            target_type: TargetType::SingleTarget,
            damage: 3.0,
            range: MELEE_CONTACT_GU,
            aim_ticks: secs(0.125),
            firing_ticks: secs(0.5),
            cooldown_ticks: secs(0.0625),
            reload_ticks: secs(0.0625),
            ..AttackAttrs::BASE
        }),
        // `factions/cults/overview.md > CultsResources > Unit Control`: every Cults unit counts against its originating
        // hall's capacity.
        unit_control_cost: Some(1),
        // `> Gathering`. One Gather job runs every worker; this is the Recruit's data.
        worker: Some(WorkerDef {
            crystals: LoadDef {
                carry_capacity: 2,
                pick_up_ticks: secs(0.5),
                drop_off_ticks: secs(0.125),
                pick_up_reach: 8.0,
                drop_off_reach: 8.0,
                per_resource: false,
            },
            supplies: None,
            shares_patches: true,
            // `> Gathering`, Which Storage.
            drop_off: DropOffChoice::EachReturn(Nearest::EdgeToEdge),
            // Placeholder (not in the design: the Recruit's sections name no search radius for a patch that runs out;
            // the Drone's and the Agent's are 6 grid units, themselves placeholders).
            search_radius: 6.0,
            // `factions/colonists/units/drone.md > Gathering Drones pass through each other`: Drones only.
            pass_through: false,
        }),
        // `factions/cults/augmentation.md > Increments`: unarmed units, currently only the Recruit.
        augmentable: Some(Augmentable { unarmed: true }),
        // `> Repair`: Recruits can repair own buildings and vehicles, which costs Space Crystals.
        repairs: Some(RepairDef {
            targets: RepairTargets::OwnBuildingsAndVehicles,
        }),
        // `> Building` and `> Constructs`, in the order of their menu. A group shares one build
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
            ObjectKind::GreasePit,
            ObjectKind::ScrapHangar,
            ObjectKind::Airstrip,
            ObjectKind::Junkyard,
        ],
        shares_builds: true,
        ..UnitDef::NONE
    }),
    ..ObjectDef::NONE
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::defs::cults::tests::{assert_infantry, timings};

    /// The Cults' worker: LightInfantry, 24×24, MaxHP 45, no armour, SightRange 5, Groupable, MaxSpeed 4, with its
    /// melee attack for basic self-defense: FullyConnected Melee, ground only, single target, 3 damage at contact, one
    /// blow every 12 frames (Aim 2, Fire 8, Cooldown 1, Reload 1); Unit Control 1. `> Gathering`: 2 a load, 8 frames of
    /// mining and 2 of unloading, reaches of 8 su, shared patches, normal collision, no Supplies; the Storage nearest
    /// to it at each return. `> Building`: it builds every Cults building, a group sharing one build.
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
            per_resource: false,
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
            def.unit.as_ref().unwrap().builds,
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
                ObjectKind::GreasePit,
                ObjectKind::ScrapHangar,
                ObjectKind::Airstrip,
                ObjectKind::Junkyard
            ]
        );
        assert!(
            def.unit.as_ref().unwrap().shares_builds,
            "a group shares one build (plan decision T59)"
        );
    }
}
