//! The Laser Battery — `factions/syndicate/units/laser_battery.md` — and its two unit types, mobile and deployed (`>
//! Deploy (ability)`: two unit types, with separate SelectionGroups), deploying and undeploying on the vehicle deploy
//! model (`crate::vehicle_deploy`, from a row on each type); the Vehicle Assembly trains it.

use crate::defs::units::{
    AttackAttrs, AttackType, DEFAULT_SPIN_FACTOR, FullyConnectedSubtype, MovementAttrs, RelayingDef, SurgeDef,
    TargetDomain, TargetType, TurretAttrs, UnitBase, UnitDef, VehicleDeploy, WeaponUpgrade,
};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind, PoolDef, PoolStart, Refill};
use crate::defs::{ArmorUpgrade, ResearchLine};
use crate::math::PI;
use crate::player::Faction;
use crate::units::{per_sec, per_sec2, secs};

/// The Silhouette's length in su: its footprint's, and the length its treads turn by (`MovementAttrs::spin_rate`).
const LENGTH: f32 = 128.0;

/// `factions/syndicate/units/laser_battery.md`: it drives by its SpeedTurnRadiusMovement and fires from its turret as
/// any tracked unit does. Its battery, its surges' damage by the charge they use and Amplify are in `crate::surge` and
/// `crate::energy`; the Vehicle Assembly trains it behind an Optics Lab (`LASER_BATTERY_RECIPE`).
pub(crate) const LASER_BATTERY: ObjectDef = LASER_BATTERY_DEF;

/// `> Deploy (ability)`: the deployed type cannot move, its turret gets 360° rotation, and it can only target air
/// units; the mobile type's in all else. Immobile by its def: its MaxSpeed and ReverseMaxSpeed are 0, so it can't move
/// (`Mover::can_move`), turns nothing (its SpinRate, in proportion to its MaxSpeed, is 0) and never yields. The mobile
/// type's Deploy leads into it, and its Undeploy back (the vehicle deploy model).
pub(crate) const LASER_BATTERY_DEPLOYED: ObjectDef = ObjectDef {
    kind: ObjectKind::LaserBatteryDeployed,
    name: "Laser Battery (Deployed)",
    unit: Some(UnitDef {
        movement: MovementAttrs::SpeedTurnRadius {
            track_width: 64.0,
            length: LENGTH,
            spin_factor: DEFAULT_SPIN_FACTOR,
            acceleration: Some(per_sec2(160.0)),
            deceleration: Some(per_sec2(320.0)),
            max_speed: 0.0,
            reverse_max_speed: 0.0,
        },
        turret: Some(TurretAttrs {
            turn_angle: 2.0 * PI,
            turn_rate: per_sec(180.0 * PI / 180.0),
        }),
        attack: Some(AttackAttrs {
            target_domain: TargetDomain::Air,
            // `> Placeholder stats`: the deployed weapon's own Range, which is also the Relay's reach.
            range: 7.0,
            ..LASER
        }),
        // `> Placeholder stats`: Deploy and Undeploy take the same time.
        vehicle_deploy: Some(VehicleDeploy {
            into: ObjectKind::LaserBattery,
            frames: secs(1.5),
            targeted: false,
            advances: false,
        }),
        // `> Relay (ability, deployed only)`: only a deployed Laser Battery can relay (`crate::relay`), as far as its
        // weapon's Range (`> The relay`).
        relaying: Some(RelayingDef {}),
        ..LASER_BATTERY_UNIT
    }),
    ..LASER_BATTERY_DEF
};

/// The base damage, a normal surge's (`> Attack: constant beam with surges`, `> Placeholder stats`): [`SURGE`]'s of
/// its draw (`crate::surge::damage`), from which each surge is worked out by the charge it uses (`crate::surge`).
const SURGE_DAMAGE: f32 = 18.0;

/// `> Placeholder stats`: a normal surge uses 10 charge (twice one interval's charge), and its damage is a constant ×
/// charge^(2/3) (`crate::surge`), the constant that makes a normal surge [`SURGE_DAMAGE`]: that over 10^(2/3).
const SURGE: SurgeDef = SurgeDef {
    draw: 10.0,
    constant: 3.877_982_4,
};

/// `> Battery`, its battery charge, is its energy pool (`crate::energy`), which charges every tick, attacking or not,
/// in both modes, through the change of kind between them and inside the Tunnel Network (`> Placeholder stats`).
/// Placeholder (not in the design: its start, full, as a unit's Shields).
const BATTERY: PoolDef = PoolDef {
    max: 100.0,
    start: PoolStart::Full,
    refill: Refill::PerSecond(5.0),
    min: 0.0,
};

/// `factions/syndicate/units/laser_battery.md`: its laser, mobile, at the ground.
pub(crate) const LASER: AttackAttrs = AttackAttrs {
    attack_type: AttackType::FullyConnected(FullyConnectedSubtype::Ranged),
    target_domain: TargetDomain::Ground,
    target_type: TargetType::SingleTarget,
    damage: SURGE_DAMAGE,
    range: 6.0,
    // The attack cycle is the surge interval, with a designer placeholder phase split (`> Attack: constant beam with
    // surges`). The armed Prism's attack takes the same four (`super::prism`).
    aim_ticks: secs(0.125),
    firing_ticks: secs(0.125),
    cooldown_ticks: secs(0.125),
    reload_ticks: secs(0.625),
    surge: Some(SURGE),
    // `factions/syndicate/structures/optics_lab.md > Research > Laser Weapons`: on the base damage, and every surge in
    // proportion (`crate::surge`).
    upgrade: Some(WeaponUpgrade {
        line: ResearchLine::LaserWeapons,
        per_level: 3.0,
    }),
    ..AttackAttrs::BASE
};

/// `factions/syndicate/units/laser_battery.md`: what both of its types are.
const LASER_BATTERY_DEF: ObjectDef = ObjectDef {
    kind: ObjectKind::LaserBattery,
    name: "Laser Battery",
    faction: Some(Faction::Syndicate),
    category: Category::Unit,
    // `> Placeholder stats`: a rectangle, its length along its facing, turned with the facing, as every vehicle's
    // (`ObjectDef::silhouette_turns`).
    footprint: Footprint::Silhouette { w: LENGTH, h: 80.0 },
    selectable: true,
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    groupable: true,
    sight_range: 7.0,
    max_hp: Some(250.0),
    armor: Armor { point: 1.0 },
    // `factions/syndicate/structures/forge.md > Research`.
    armor_upgrade: Some(ArmorUpgrade {
        line: ResearchLine::ArmoredChassis,
        per_level: Armor { point: 1.0 },
    }),
    needs_flat_ground: false,
    energy: Some(BATTERY),
    unit: Some(LASER_BATTERY_UNIT),
    ..ObjectDef::NONE
};

/// `factions/syndicate/units/laser_battery.md`: its unit attributes, mobile.
const LASER_BATTERY_UNIT: UnitDef = UnitDef {
    base: UnitBase::TrackedVehicle,
    // `> Placeholder stats`: SpeedTurnRadiusMovement, its treads flush with its sides.
    movement: MovementAttrs::SpeedTurnRadius {
        track_width: 64.0,
        length: LENGTH,
        spin_factor: DEFAULT_SPIN_FACTOR,
        acceleration: Some(per_sec2(160.0)),
        deceleration: Some(per_sec2(320.0)),
        max_speed: per_sec(160.0),
        reverse_max_speed: per_sec(160.0),
    },
    rugged_terrain_defense_bonus: None,
    turret: Some(TurretAttrs {
        turn_angle: 30.0 * PI / 180.0,
        turn_rate: per_sec(120.0 * PI / 180.0),
    }),
    attack: Some(LASER),
    tunnel_space_cost: Some(3),
    deploy: None,
    vehicle_deploy: Some(VehicleDeploy {
        into: ObjectKind::LaserBatteryDeployed,
        frames: secs(1.5),
        targeted: false,
        advances: false,
    }),
    ..UnitDef::NONE
};

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;
    use crate::defs::syndicate::tests::timings;

    #[test]
    fn the_laser_battery_follows_the_design() {
        let def = ObjectKind::LaserBattery.def();
        assert_eq!(
            (def.name, def.category, def.faction),
            ("Laser Battery", Category::Unit, Some(Faction::Syndicate))
        );
        assert_eq!(def.silhouette(), Some(Vec2::new(128.0, 80.0)));
        let one = Armor { point: 1.0 };
        assert_eq!(
            (def.max_hp, def.max_shields, def.armor, def.sight_range),
            (Some(250.0), None, one, 7.0)
        );
        assert_eq!((def.selectable, def.destructible, def.groupable), (true, true, true));
        let unit = def.unit.as_ref().unwrap();
        assert_eq!(unit.base, UnitBase::TrackedVehicle);
        let movement = MovementAttrs::SpeedTurnRadius {
            track_width: 64.0,
            length: 128.0,
            spin_factor: 3.0,
            acceleration: Some(0.15625),
            deceleration: Some(0.3125),
            max_speed: 5.0,
            reverse_max_speed: 5.0,
        };
        assert_eq!(unit.movement, movement);
        let spin = unit.movement.spin_rate().expect("a tracked spin").to_degrees() * 32.0;
        assert!((spin - 143.0).abs() < 0.5, "about 143° a second: {spin}");
        let turret = unit.turret.expect("a turret");
        assert!((turret.turn_angle.to_degrees() - 30.0).abs() < 1e-4, "a 30° cone");
        assert!((turret.turn_rate.to_degrees() - 3.75).abs() < 1e-4, "120° a second");
        let attack = unit.attack.expect("its laser");
        assert_eq!(
            attack.attack_type,
            AttackType::FullyConnected(FullyConnectedSubtype::Ranged)
        );
        assert_eq!(
            (attack.target_domain, attack.target_type),
            (TargetDomain::Ground, TargetType::SingleTarget)
        );
        assert_eq!(attack.damage, 18.0, "a normal surge's");
        assert_eq!(
            (attack.range, attack.min_range, attack.projectile_speed),
            (6.0, 0.0, None)
        );
        let surge = attack.surge.expect("its surges");
        assert_eq!(surge.draw, 10.0, "a normal surge uses 10");
        let worked = crate::surge::damage(&surge, crate::energy::units(10.0));
        assert!(
            (attack.damage - worked).abs() < 1e-4,
            "the constant gives a normal surge's damage: {worked}"
        );
        let battery = PoolDef {
            max: 100.0,
            start: PoolStart::Full,
            refill: Refill::PerSecond(5.0),
            min: 0.0,
        };
        assert_eq!(def.energy, Some(battery), "capacity 100; charge rate 5 per second");
        let ((aim, firing, cooldown, reload), _) = timings(&attack);
        assert_eq!(
            (aim, firing, cooldown, reload),
            (4, 4, 4, 20),
            "one second: Aim 0.125, Firing 0.125, Cooldown 0.125, Reload 0.625"
        );
        assert_eq!(
            (
                unit.tunnel_space_cost,
                unit.unit_control_cost,
                unit.beacon_capacity_cost
            ),
            (Some(3), None, None)
        );
        assert_eq!((unit.worker, unit.deploy, unit.separation_radius), (None, None, None));
    }

    /// `> Deploy (ability)`: the deployed type is the mobile one's, but it cannot move (a MaxSpeed and a
    /// ReverseMaxSpeed of 0, so no spin either: the immobile def), its turret turns all the way round, and its laser
    /// targets only air units.
    #[test]
    fn deployed_it_cannot_move_turns_its_turret_round_and_targets_air() {
        let (mobile, deployed) = (ObjectKind::LaserBattery.def(), ObjectKind::LaserBatteryDeployed.def());
        assert_eq!(deployed.name, "Laser Battery (Deployed)");
        assert_eq!(
            ObjectDef {
                kind: mobile.kind,
                name: mobile.name,
                unit: mobile.unit.clone(),
                ..deployed.clone()
            },
            *mobile,
            "the mobile type's in all but its unit attributes"
        );
        let (mobile, deployed) = (mobile.unit.as_ref().unwrap(), deployed.unit.as_ref().unwrap());
        let MovementAttrs::SpeedTurnRadius {
            max_speed,
            reverse_max_speed,
            ..
        } = deployed.movement
        else {
            panic!("{:?}", deployed.movement);
        };
        assert_eq!((max_speed, reverse_max_speed), (0.0, 0.0), "cannot move");
        assert_eq!(deployed.movement.spin_rate(), Some(0.0), "nor turn its hull");
        let turret = deployed.turret.expect("a turret");
        assert!((turret.turn_angle.to_degrees() - 360.0).abs() < 1e-3, "360° rotation");
        assert!((turret.turn_rate.to_degrees() - 5.625).abs() < 1e-4, "180° a second");
        let attack = deployed.attack.expect("its laser");
        assert_eq!(attack.target_domain, TargetDomain::Air, "only air units");
        assert_eq!(deployed.relaying, Some(RelayingDef {}), "it relays");
        assert_eq!(mobile.relaying, None, "only a deployed Laser Battery can relay");
        assert_eq!(attack.range, 7.0, "its own Range, at the air");
        assert_eq!(
            AttackAttrs {
                target_domain: TargetDomain::Ground,
                range: 6.0,
                ..attack
            },
            mobile.attack.unwrap()
        );
        assert_eq!(
            UnitDef {
                movement: mobile.movement,
                turret: mobile.turret,
                attack: mobile.attack,
                vehicle_deploy: mobile.vehicle_deploy,
                relaying: None,
                ..deployed.clone()
            },
            *mobile
        );
    }
}
