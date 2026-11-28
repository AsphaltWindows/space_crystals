//! The Prism — `factions/syndicate/units/prism.md` (design change 0367's placeholders; slice M6-SK).

use super::laser_battery::LASER;
use crate::defs::units::{
    AttackAttrs, AttackType, FullyConnectedSubtype, MovementAttrs, RelayDef, TargetDomain, TargetType, ThrustDef,
    UnitBase, UnitDef,
};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::math::PI;
use crate::player::Faction;

/// `factions/syndicate/units/prism.md`: "The Syndicate's **satellite**: an unmanned orbital unit whose function, **for
/// now, is only laser relay**", "**Very slow** by default". It drifts by its DragMovement as any HoverCraft flies, and
/// has no attack of its own (an armed Prism attacks with its relaying Batteries' surges, slice M6-SR). The Aerospace
/// Assembly trains it behind an Orbital Command; it launches out of a Tier 3 Tunnel's air exit door and unfolds
/// (`factions/syndicate/units/prism.md > Launch`), has its thrust charges (`crate::thrust`) and never goes back into
/// the network (`factions/syndicate/units/prism.md > One way only`). Its numbers are the design's "Placeholder stats".
pub(crate) const PRISM: ObjectDef = ObjectDef {
    kind: ObjectKind::Prism,
    name: "Prism",
    faction: Some(Faction::Syndicate),                     // Faction - TheSyndicate
    category: Category::Unit,                              // Entity Type - Unit
    footprint: Footprint::Silhouette { w: 40.0, h: 40.0 }, // Silhouette 40x40 space units
    selectable: true,                                      // `core/entities.md > Object Type > Selectable - true`
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    // Not listed: true, as for every unit whose commands are used all together, not one unit at a time
    // (`systems/controls/selection.md > SelectionGroup > No smart-casting`: "Groupable = true for units whose abilities
    // are normally used **all together**").
    groupable: true,
    sight_range: 6.0,    // SightRange 6 grid units
    max_hp: Some(100.0), // MaxHP 100
    armor: Armor {
        point: 0.0, // PointArmor 0
        full: 0.0,  // FullArmor 0
    },
    needs_flat_ground: false,
    unit: Some(UnitDef {
        // UnitBase - HoverCraft (Air domain; `factions/syndicate/structures/aerospace_assembly.md`)
        base: UnitBase::HoverCraft,
        // "Very slow drift: top speed **1 su/frame**. DragMovement (designer placeholder 2026-11-26, Q0154):
        // ForwardAcceleration 0.05; OmniDirectionalAcceleration 0.05; DragRatio 0.1; TurnRate 4°/frame. The thrust
        // charges below are separate bursts, not part of this."
        movement: MovementAttrs::Drag {
            forward_acceleration: 0.05,
            omni_directional_acceleration: 0.05,
            drag_ratio: 0.1,
            turn_rate: 4.0 * PI / 180.0,
        },
        rugged_terrain_defense_bonus: None, // only LightInfantry has it
        turret: None,                       // Not listed
        attack: None,                       // its "function, **for now, is only laser relay**"
        tunnel_space_cost: Some(2),         // TunnelSpaceCost 2
        // `systems/units.md > Air Collision`: "SeparationRadius — per unit type [...] Must be larger than the unit's
        // Silhouette", and the Prism's isn't given: **Placeholder (Q0181)**, its Silhouette's side and 8 su, as each
        // radius the design gives is (the Sparrow's and the Dragonfly's 48 for 40, the Specter's 64 for 56).
        separation_radius: Some(48.0),
        // `factions/syndicate/units/prism.md > Placeholder stats`: its launch is its rise out of the air exit door
        // (`Mover::rise`), its transform the unfold after it (`Mover::unfold`).
        air_door_ticks: 32,
        unfold_ticks: 32,
        satellite: true, // `factions/syndicate/units/prism.md > Manned - no (no Null Chamber buff)`
        one_way: true,   // `factions/syndicate/units/prism.md > One way only`
        thrust: Some(PRISM_THRUST),
        relay: Some(PRISM_RELAY),
        ..UnitDef::NONE
    }),
    ..ObjectDef::NONE
};

/// The Prism's thrusts (`factions/syndicate/units/prism.md > Placeholder stats`): 3 charges, each 3 grid units over 1 s
/// (16 frames, `core/scale.md > SimulationFrame`).
pub(crate) const PRISM_THRUST: ThrustDef = ThrustDef {
    charges: 3,
    distance: 3.0,
    frames: 16,
};

/// The Prism's relay (`crate::relay`; `factions/syndicate/units/laser_battery.md > Relay (ability, deployed only)`):
/// "Prism-to-Prism link range 8 grid units; an armed Prism's attack Range 6 grid units" (`> Placeholder stats` there).
/// Armed, it "targets enemies in its own range at will, **ground or air**", and attacks "at roughly the **Batteries'
/// own attack frequency**": their surge interval and its split, its surges theirs (`crate::relay::Feed`). Its beam
/// is theirs, reflected: FullyConnected, which cannot miss.
pub(crate) const PRISM_RELAY: RelayDef = RelayDef {
    link_range: 8.0,
    attack: AttackAttrs {
        attack_type: AttackType::FullyConnected(FullyConnectedSubtype::Ranged),
        target_domain: TargetDomain::Universal,
        target_type: TargetType::SingleTarget,
        // Each surge deals its relaying units' surges (`crate::relay::Feed`), not a Damage of its own.
        damage: 0.0,
        range: 6.0,
        min_range: 0.0,
        projectile_speed: None,
        // The Battery's attack cycle, its surge interval of 16 frames, phase by phase
        // (`factions/syndicate/units/laser_battery.md > Placeholder stats`): Placeholder (not in the design: an armed
        // Prism's aim, "roughly" the Batteries' frequency).
        aim_ticks: LASER.aim_ticks,
        firing_ticks: LASER.firing_ticks,
        cooldown_ticks: LASER.cooldown_ticks,
        reload_ticks: LASER.reload_ticks,
        surge: None,
    },
};

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;
    use crate::defs::Domain;

    /// A 40×40 HoverCraft, in the air, MaxHP 100, no armour, SightRange 6, Groupable (not listed: a unit used all
    /// together), TunnelSpaceCost 2; DragMovement to a top speed of 1 su a frame, turning 4° a frame (Q0154); no turret
    /// and no attack of its own; its SeparationRadius a placeholder of 48 su, more than its Silhouette (Q0181). A
    /// satellite that never goes back into the network; its launch 32 frames and its unfold 32 more; three thrusts of 3
    /// grid units over 16 frames each.
    #[test]
    fn the_prism_follows_the_design() {
        let def = ObjectKind::Prism.def();
        assert_eq!(
            (def.name, def.category, def.faction),
            ("Prism", Category::Unit, Some(Faction::Syndicate))
        );
        assert_eq!(def.silhouette(), Some(Vec2::new(40.0, 40.0)));
        assert_eq!(
            (def.max_hp, def.max_shields, def.armor, def.sight_range),
            (Some(100.0), None, Armor::NONE, 6.0)
        );
        assert_eq!((def.selectable, def.destructible, def.groupable), (true, true, true));
        let unit = def.unit.as_ref().unwrap();
        assert_eq!((unit.base, unit.base_def().domain), (UnitBase::HoverCraft, Domain::Air));
        let MovementAttrs::Drag {
            forward_acceleration,
            omni_directional_acceleration,
            drag_ratio,
            turn_rate,
        } = unit.movement
        else {
            panic!("{:?} is not DragMovement", unit.movement);
        };
        assert_eq!(
            (forward_acceleration, omni_directional_acceleration, drag_ratio),
            (0.05, 0.05, 0.1)
        );
        assert!((turn_rate.to_degrees() - 4.0).abs() < 1e-4, "4° a frame");
        assert!((unit.movement.max_speed() - 1.0).abs() < 1e-5, "top speed 1 su/frame");
        assert_eq!((unit.turret, unit.attack), (None, None));
        assert_eq!(unit.separation_radius, Some(48.0), "Q0181");
        assert!(48.0 > def.silhouette().unwrap().max_element());
        assert_eq!(
            (
                unit.tunnel_space_cost,
                unit.unit_control_cost,
                unit.beacon_capacity_cost
            ),
            (Some(2), None, None)
        );
        assert_eq!((unit.satellite, unit.one_way), (true, true));
        assert_eq!(
            (unit.air_door_ticks, unit.unfold_ticks),
            (32, 32),
            "launch and transform"
        );
        let thrust = ThrustDef {
            charges: 3,
            distance: 3.0,
            frames: 16,
        };
        assert_eq!((unit.thrust, PRISM_THRUST), (Some(thrust), thrust));
        // Every other type: not a satellite, both ways, no unfold, no thrust.
        for &kind in ObjectKind::ALL.iter().filter(|&&kind| kind != ObjectKind::Prism) {
            let Some(unit) = kind.def().unit.as_ref() else {
                continue;
            };
            let other = (unit.satellite, unit.one_way, unit.unfold_ticks, unit.thrust);
            assert_eq!(other, (false, false, 0, None), "{kind:?}");
        }
    }

    /// The relay: links of 8 grid units, and armed an attack of Range 6 at ground and air, FullyConnected, its cadence
    /// the deployed Laser Battery's.
    #[test]
    fn the_prism_relays_as_the_design_has_it() {
        let relay = ObjectKind::Prism
            .def()
            .unit
            .as_ref()
            .unwrap()
            .relay
            .expect("its relay part");
        assert_eq!(relay.link_range, 8.0, "Prism-to-Prism link range 8 grid units");
        let attack = relay.attack;
        assert_eq!(
            (attack.range, attack.target_domain),
            (6.0, TargetDomain::Universal),
            "Range 6, ground or air"
        );
        assert_eq!(
            attack.attack_type,
            AttackType::FullyConnected(FullyConnectedSubtype::Ranged)
        );
        let battery = ObjectKind::LaserBatteryDeployed
            .def()
            .unit
            .as_ref()
            .unwrap()
            .attack
            .unwrap();
        assert_eq!(
            (
                attack.aim_ticks,
                attack.firing_ticks,
                attack.cooldown_ticks,
                attack.reload_ticks
            ),
            (
                battery.aim_ticks,
                battery.firing_ticks,
                battery.cooldown_ticks,
                battery.reload_ticks
            ),
            "the Batteries' own attack frequency"
        );
        assert_eq!(
            (attack.damage, attack.surge),
            (0.0, None),
            "its surges are its Batteries'"
        );
    }
}
