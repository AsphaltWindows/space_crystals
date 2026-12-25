//! The Artillery Rig (`factions/gdo/units/artillery_rig.md > Modes`): two unit kinds, a kind each ([`ARTILLERY_RIG`],
//! [`ARTILLERY_RIG_DEPLOYED`]), as the Peacekeeper's two. The deployed kind is immobile by its def: the mobile kind's
//! SpeedTurnRadiusMovement with MaxSpeed and ReverseMaxSpeed 0, so it neither drives nor turns its hull, and aims with
//! its turret. Deploying and undeploying are the vehicle deploy model's (`crate::vehicle_deploy`), from a row on each
//! type (`UnitDef::vehicle_deploy`): the mobile Rig's Deploy leads into the deployed one, whose Undeploy leads back.
//! The Factory trains it ([`RECIPE`]).

use crate::defs::structures::Recipe;
use crate::defs::units::{
    AttackAttrs, AttackType, BlastDomain, DEFAULT_SPIN_FACTOR, MovementAttrs, TargetDomain, TargetType, TurretAttrs,
    UnitBase, UnitDef, VehicleDeploy,
};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::defs::{ResearchLine, WeaponUpgrade};
use crate::math::PI;
use crate::player::Faction;
use crate::units::{SU_PER_GU, per_sec, per_sec2, secs};

/// The Silhouette's length in su: its footprint's, and the length its treads turn by (`MovementAttrs::spin_rate`).
const LENGTH: f32 = 184.0;

/// `factions/gdo/units/artillery_rig.md`, mobile: it moves normally and has no attack.
pub(crate) const ARTILLERY_RIG: ObjectDef = ObjectDef {
    kind: ObjectKind::ArtilleryRig,
    name: "Artillery Rig",
    faction: Some(Faction::Gdo),
    category: Category::Unit,
    // Silhouette 184x120 space units: its length along its facing (`systems/units.md > Silhouette Rotation`), turned
    // with the facing (`ObjectDef::silhouette_turns`).
    footprint: Footprint::Silhouette { w: LENGTH, h: 120.0 },
    selectable: true,
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    groupable: true,
    sight_range: 8.0,
    max_hp: Some(500.0),
    armor: Armor { point: 2.0 },
    armor_upgrade: super::plating(1.0),
    needs_flat_ground: false,
    unit: Some(ARTILLERY_RIG_UNIT),
    ..ObjectDef::NONE
};

/// The mobile Rig's unit attributes, which the deployed one's are made from.
const ARTILLERY_RIG_UNIT: UnitDef = UnitDef {
    base: UnitBase::TrackedVehicle,
    // SpeedTurnRadiusMovement: it spins by its length and TrackWidth when stopped (`MovementAttrs::spin_rate`).
    movement: MovementAttrs::SpeedTurnRadius {
        track_width: 90.0,
        length: LENGTH,
        spin_factor: DEFAULT_SPIN_FACTOR,
        acceleration: Some(per_sec2(160.0 / 1.5)),
        deceleration: Some(per_sec2(320.0)),
        max_speed: per_sec(160.0),
        reverse_max_speed: per_sec(160.0),
    },
    attack: None,
    turret: None,
    unit_control_cost: Some(6),
    // `> Modes`, `> Placeholder stats`: the unit becomes Artillery Rig (Deployed) (type and SelectionGroup) when
    // deploying finishes.
    vehicle_deploy: Some(VehicleDeploy {
        into: ObjectKind::ArtilleryRigDeployed,
        frames: secs(3.0),
        targeted: false,
        advances: false,
    }),
    ..UnitDef::NONE
};

/// `factions/gdo/units/artillery_rig.md > Modes`: the Rig's type once deploying has finished: it cannot move and fires
/// its artillery attack; the mobile kind but for its movement, its turret and its attack.
pub(crate) const ARTILLERY_RIG_DEPLOYED: ObjectDef = ObjectDef {
    kind: ObjectKind::ArtilleryRigDeployed,
    name: "Artillery Rig (Deployed)",
    unit: Some(UnitDef {
        // Cannot move: the mobile kind's movement at a standstill, MaxSpeed and ReverseMaxSpeed 0 (so its SpinRate is 0
        // too: its hull doesn't turn).
        movement: MovementAttrs::SpeedTurnRadius {
            track_width: 90.0,
            length: LENGTH,
            spin_factor: DEFAULT_SPIN_FACTOR,
            acceleration: Some(per_sec2(160.0 / 1.5)),
            deceleration: Some(per_sec2(320.0)),
            max_speed: per_sec(0.0),
            reverse_max_speed: per_sec(0.0),
        },
        // `> TurretAttributes`: a full rotation when deployed.
        turret: Some(TurretAttrs {
            turn_angle: 2.0 * PI,
            turn_rate: per_sec(135.0 * PI / 180.0),
        }),
        attack: Some(AttackAttrs {
            attack_type: AttackType::TailDisjointed,
            target_domain: TargetDomain::Ground,
            // `systems/combat.md > AoEDamage`; as the Hand of Heaven's.
            target_type: TargetType::AoE {
                radius: 96.0 / SU_PER_GU,
                blast: BlastDomain::Attack,
            },
            // The damage is a total over the circle (AoEDamage).
            damage: 750.0,
            range: 12.0,
            min_range: 3.0,
            aim_ticks: secs(0.5),
            firing_ticks: secs(0.5),
            cooldown_ticks: secs(1.5),
            reload_ticks: secs(1.5),
            // `factions/gdo/structures/arsenal.md > Research`: Barrel Weapons.
            upgrade: Some(WeaponUpgrade {
                line: ResearchLine::BarrelWeapons,
                per_level: 50.0,
            }),
            ..AttackAttrs::BASE
        }),
        // `> Modes`, `> Placeholder stats`: undeploying likewise always completes, and Deploy is available again only
        // once it has.
        vehicle_deploy: Some(VehicleDeploy {
            into: ObjectKind::ArtilleryRig,
            frames: secs(3.0),
            targeted: false,
            advances: false,
        }),
        ..ARTILLERY_RIG_UNIT
    }),
    ..ARTILLERY_RIG
};

/// `factions/gdo/structures/factory.md > Produces` and `factions/gdo/units/artillery_rig.md > Placeholder stats`: the
/// Artillery Rig behind Advanced Mechanics, its Unit Prerequisite, with its Supplies. In the Factory's production,
/// after the Twister's.
pub(crate) const RECIPE: Recipe = Recipe {
    kind: ObjectKind::ArtilleryRig,
    cost: 350,
    frames: secs(30.0),
    requires: &[ObjectKind::AdvancedMechanics],
    supplies: 5,
    flux: 0,
    alloys: 0,
    essence: 0,
};

#[cfg(test)]
mod tests {
    use super::super::cycle;
    use super::*;

    /// The placeholder stats, both types: a TrackedVehicle, 184×120, MaxHP 500, armour 2/2, SightRange 8, Unit Control
    /// 6. Mobile, 5 su a tick both ways, spinning about 95° a second when stopped (`> Placeholder stats`, to its
    /// rounding), with no attack and no turret. Deployed, it doesn't move (MaxSpeed,
    /// ReverseMaxSpeed and SpinRate 0), turns a full turret about 4.2° a frame, and fires a TailDisjointed shell at
    /// the ground, 750 over 1.5 GU, from 3 to 12 grid units, one every 128 frames. Each deploys into the other in 96
    /// frames. Its Factory entry: 350 Space Crystals and 5 Supplies in 960 frames behind Advanced Mechanics.
    #[test]
    fn the_artillery_rig_follows_the_design() {
        let mobile = super::super::assert_stat_block(
            ObjectKind::ArtilleryRig,
            "Artillery Rig",
            (184.0, 120.0),
            UnitBase::TrackedVehicle,
            500.0,
            2.0,
            8.0,
            6,
        );
        assert_eq!(mobile.movement.max_speed(), 5.0);
        assert_eq!(
            mobile.movement.reverse_speed().map(|reverse| reverse.max_speed),
            Some(5.0)
        );
        let spin = mobile.movement.spin_rate().expect("a tracked spin").to_degrees() * 32.0;
        assert!((spin - 95.0).abs() < 0.5, "about 95° a second: {spin}");
        assert_eq!((mobile.attack, mobile.turret), (None, None));
        let deployed = super::super::assert_stat_block(
            ObjectKind::ArtilleryRigDeployed,
            "Artillery Rig (Deployed)",
            (184.0, 120.0),
            UnitBase::TrackedVehicle,
            500.0,
            2.0,
            8.0,
            6,
        );
        let still = (deployed.movement.max_speed(), deployed.movement.spin_rate());
        let back = deployed.movement.reverse_speed().map(|reverse| reverse.max_speed);
        assert_eq!((still, back), ((0.0, Some(0.0)), Some(0.0)), "it cannot move");
        let turret = deployed.turret.expect("its gun");
        assert_eq!(turret.turn_angle, 2.0 * PI);
        assert!((turret.turn_rate.to_degrees() - 135.0 / 32.0).abs() < 1e-4);
        let attack = deployed.attack.expect("its shell");
        let area = TargetType::AoE {
            radius: 1.5,
            blast: BlastDomain::Attack,
        };
        assert_eq!(
            (attack.attack_type, attack.target_domain, attack.target_type),
            (AttackType::TailDisjointed, TargetDomain::Ground, area)
        );
        assert_eq!((attack.damage, attack.range, attack.min_range), (750.0, 12.0, 3.0));
        assert_eq!(
            (attack.projectile_speed, cycle(&attack)),
            (None, ((16, 16, 48, 48), 128))
        );
        let recipe = Recipe {
            kind: ObjectKind::ArtilleryRig,
            cost: 350,
            frames: 960,
            requires: &[ObjectKind::AdvancedMechanics],
            supplies: 5,
            flux: 0,
            alloys: 0,
            essence: 0,
        };
        assert_eq!(RECIPE, recipe);
        let deploy = |into| {
            Some(VehicleDeploy {
                into,
                frames: 96,
                targeted: false,
                advances: false,
            })
        };
        assert_eq!(mobile.vehicle_deploy, deploy(ObjectKind::ArtilleryRigDeployed));
        assert_eq!(deployed.vehicle_deploy, deploy(ObjectKind::ArtilleryRig));
    }
}
