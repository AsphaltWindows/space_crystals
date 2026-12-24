//! The Drone Operator (`factions/gdo/units/drone_operator.md`). Its drone is a kind of its own ([`OPERATOR_DRONE`]),
//! named "Drone" as the design names it, its kind `OperatorDrone` beside the Colonists' `Drone`. The operator's drone
//! stock, which Build Drone fills and Launch Drone spends (`UnitDef::stock`, `crate::stock`), the drone's explosion
//! (its attack) and its leash and battery (`UnitDef::tether`, `crate::tether`), and the operator's Barracks entry
//! ([`RECIPE`]).

use crate::defs::structures::Recipe;
use crate::defs::units::{
    AttackAttrs, AttackType, BlastDomain, FullyConnectedSubtype, MELEE_CONTACT_GU, MovementAttrs, PurchaseRule,
    StockDef, TargetDomain, TargetType, TetherDef, UnitBase, UnitDef,
};
use crate::defs::{Armor, ArmorUpgrade, Category, LIGHT_INFANTRY_SILHOUETTE, ObjectDef, ObjectKind, ResearchLine};
use crate::defs::{DEFAULT_STRIDE_CYCLE, DEFAULT_STRIDE_PATTERN};
use crate::math::PI;
use crate::player::Faction;
use crate::units::{SU_PER_GU, per_sec, per_sec2, secs};

/// `factions/gdo/units/drone_operator.md`: the operator's placeholder stats.
pub(crate) const DRONE_OPERATOR: ObjectDef = ObjectDef {
    kind: ObjectKind::DroneOperator,
    name: "Drone Operator",
    faction: Some(Faction::Gdo),
    category: Category::Unit,
    footprint: LIGHT_INFANTRY_SILHOUETTE,
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 7.0,
    max_hp: Some(45.0),
    armor: Armor { point: 1.0 },
    armor_upgrade: Some(ArmorUpgrade {
        line: ResearchLine::FieldArmor,
        per_level: Armor { point: 1.0 },
    }),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::LightInfantry,
        // UnitBaseAttributes[LightInfantry] (StrideMovement, infinite acceleration and deceleration,
        // RuggedTerrainDefenseBonus 50%), as the Peacekeeper's.
        movement: MovementAttrs::Stride {
            max_speed: per_sec(144.0),
            turn_rate: per_sec(8.0 * PI),
            stride_cycle: DEFAULT_STRIDE_CYCLE,
            stride_pattern: DEFAULT_STRIDE_PATTERN,
        },
        rugged_terrain_defense_bonus: Some(0.5),
        attack: None,
        unit_control_cost: Some(1),
        // `> Drone Stock`.
        stock: Some(StockDef {
            item: ObjectKind::OperatorDrone,
            max: 1,
            start: 1,
            price: 50,
            frames: secs(10.0),
            purchase: PurchaseRule::OnceEnded,
        }),
        ..UnitDef::NONE
    }),
    ..ObjectDef::NONE
};

/// The operator's drone (`factions/gdo/units/drone_operator.md > Placeholder stats`). Its explosion is its attack, used
/// once, and its leash and battery are `> Drone limits — how a drone ends`.
pub(crate) const OPERATOR_DRONE: ObjectDef = ObjectDef {
    kind: ObjectKind::OperatorDrone,
    name: "Drone",
    faction: Some(Faction::Gdo),
    category: Category::Unit,
    footprint: LIGHT_INFANTRY_SILHOUETTE,
    selectable: true,
    // The drone can be shot down.
    destructible: true,
    groupable: true,
    sight_range: 5.0,
    max_hp: Some(30.0),
    armor: Armor::NONE,
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::HoverCraft,
        // DragMovement, as the Supply Chopper's.
        movement: MovementAttrs::Drag {
            forward_acceleration: per_sec2(230.4),
            omni_directional_acceleration: per_sec2(25.6),
            drag_ratio: per_sec(1.6),
            turn_rate: per_sec(160.0 * PI / 180.0),
        },
        // `> Launching and piloting`, Detonation: using the attack destroys the drone (`crate::combat`: the blast is
        // centred on it).
        attack: Some(AttackAttrs {
            attack_type: AttackType::FullyConnected(FullyConnectedSubtype::Melee),
            target_domain: TargetDomain::Ground,
            target_type: TargetType::AoE {
                radius: 48.0 / SU_PER_GU,
                blast: BlastDomain::Attack,
            },
            damage: 150.0,
            range: MELEE_CONTACT_GU,
            // **Placeholder (not in the design: the explosion's timings)**: an Aim of 2 frames, the Recruit's, and its
            // blast at the end of a 1-frame Firing. The drone is gone then, so its Cooldown and Reload never run.
            aim_ticks: secs(0.125),
            firing_ticks: secs(0.0625),
            cooldown_ticks: secs(0.0),
            reload_ticks: secs(0.0),
            ..AttackAttrs::BASE
        }),
        unit_control_cost: Some(0),
        // `factions/gdo/units/drone_operator.md`: a designer placeholder.
        separation_radius: Some(32.0),
        // `> Drone limits — how a drone ends` and `> Placeholder stats`.
        tether: Some(TetherDef {
            leash: 8.0,
            battery: secs(20.0),
        }),
        ..UnitDef::NONE
    }),
    ..ObjectDef::NONE
};

/// `factions/gdo/structures/barracks.md > Produces`, and `> Placeholder stats` of
/// `factions/gdo/units/drone_operator.md`. The
/// Supply cost is paid with the crystals when queued (`Recipe::supplies`, `sim/producers/queuing.rs`).
pub(crate) const RECIPE: Recipe = Recipe {
    kind: ObjectKind::DroneOperator,
    cost: 100,
    frames: secs(10.0),
    requires: &[ObjectKind::CareerCampus],
    supplies: 1,
    flux: 0,
    alloys: 0,
    essence: 0,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::defs::Domain;

    /// The operator's placeholder stats: LightInfantry, 27 su across, MaxHP 45, armour 1/1, SightRange 7, Unit Control
    /// 1; the Peacekeeper's movement; no weapon. Its stock: one drone at the start, one at most, another for 50 Space
    /// Crystals in 160 frames. Its Barracks entry, 100 Space Crystals and 1 Supply in 160 frames behind a Career
    /// Campus, is the Barracks' fourth (`super::super::super::structures::barracks`).
    #[test]
    fn the_drone_operator_follows_the_design() {
        let unit = super::super::assert_stat_block(
            ObjectKind::DroneOperator,
            "Drone Operator",
            (27.0, 27.0),
            UnitBase::LightInfantry,
            45.0,
            1.0,
            7.0,
            1,
        );
        let peacekeeper = ObjectKind::Peacekeeper.def().unit.as_ref().unwrap();
        assert_eq!(
            (unit.movement, unit.rugged_terrain_defense_bonus),
            (peacekeeper.movement, peacekeeper.rugged_terrain_defense_bonus),
            "as the Peacekeeper"
        );
        assert_eq!((unit.attack, unit.turret, unit.tether), (None, None, None));
        let stock = StockDef {
            item: ObjectKind::OperatorDrone,
            max: 1,
            start: 1,
            price: 50,
            frames: 320,
            purchase: PurchaseRule::OnceEnded,
        };
        assert_eq!(unit.stock, Some(stock));
        let recipe = Recipe {
            kind: ObjectKind::DroneOperator,
            cost: 100,
            frames: 320,
            requires: &[ObjectKind::CareerCampus],
            supplies: 1,
            flux: 0,
            alloys: 0,
            essence: 0,
        };
        assert_eq!(RECIPE, recipe);
    }

    /// The drone's: a HoverCraft in the air, a circle 27 su across, named "Drone", MaxHP 30, no armour, SightRange 5,
    /// Groupable, Unit Control 0; DragMovement to a top speed of 10 su a frame, turning 10° a frame, as the Supply
    /// Chopper's; a SeparationRadius of 32 su, more than its Silhouette. Its explosion, a melee attack on the ground of
    /// 150 over 48 su; its leash of 8 GU and its battery of 20 s; no stock of its own.
    #[test]
    fn the_operators_drone_follows_the_design() {
        let unit = super::super::assert_stat_block(
            ObjectKind::OperatorDrone,
            "Drone",
            (27.0, 27.0),
            UnitBase::HoverCraft,
            30.0,
            0.0,
            5.0,
            0,
        );
        assert_eq!(unit.base_def().domain, Domain::Air);
        assert_eq!(
            ObjectKind::OperatorDrone.def().radius(),
            Some(13.5),
            "a circle like infantry"
        );
        assert!((unit.movement.max_speed() - 5.0).abs() < 1e-4, "top speed 10 su/tick");
        let chopper = ObjectKind::SupplyChopper.def().unit.as_ref().unwrap();
        assert_eq!(unit.movement, chopper.movement, "as the Supply Chopper");
        assert_eq!(
            (unit.turret, unit.separation_radius, unit.stock),
            (None, Some(32.0), None)
        );
        let attack = unit.attack.expect("its explosion");
        assert_eq!(
            (attack.attack_type, attack.target_domain, attack.damage),
            (
                AttackType::FullyConnected(FullyConnectedSubtype::Melee),
                TargetDomain::Ground,
                150.0
            )
        );
        let TargetType::AoE { radius, blast } = attack.target_type else {
            panic!("an area attack: {:?}", attack.target_type);
        };
        assert_eq!((radius * SU_PER_GU, blast), (48.0, BlastDomain::Attack));
        assert_eq!(
            unit.tether,
            Some(TetherDef {
                leash: 8.0,
                battery: secs(20.0)
            })
        );
        assert_ne!(
            ObjectKind::OperatorDrone,
            ObjectKind::Drone,
            "the Colonists' Drone is another kind"
        );
    }
}
