//! The Drone — `factions/colonists/units/drone.md`.

use crate::defs::units::{DropOffChoice, LoadDef, MovementAttrs, UnitBase, UnitDef, WorkerDef};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind, Recipe};
use crate::defs::{ArmorUpgrade, ResearchLine};
use crate::math::PI;
use crate::player::Faction;
use crate::units::{per_sec, per_sec2, secs};

/// `factions/colonists/economy.md > Beacon Deployment` (`factions/colonists/units/drone.md > Deploying`): the Drone
/// deploys into a Beacon, in place, as a transformation's recipe (`crate::deploy`, `crate::Transform::new`), for no
/// Space Crystals (the design names no cost: the Drone itself is used up).
pub const BEACON_DEPLOYMENT: Recipe = Recipe {
    kind: ObjectKind::Beacon,
    cost: 0,
    frames: secs(3.0), // `factions/colonists/economy.md > Deployment Duration`
    requires: &[],
    supplies: 0,
    flux: 0,
    alloys: 0,
    essence: 0,
};

/// `factions/colonists/units/drone.md`: the worker, unarmed. It moves by DragMovement (`movement::drag`): it thrusts up
/// to the equilibrium of 192 space units a second (`MovementAttrs::max_speed`), 96 on Rugged terrain, and brakes with
/// its omni-directional thrust. It passes 90% of its top speed in about 0.9 s, close to all of it after a second, and
/// turns at 720° a second.
pub(crate) const DRONE: ObjectDef = ObjectDef {
    kind: ObjectKind::Drone,
    name: "Drone",
    faction: Some(Faction::Colonists),
    category: Category::Unit,
    footprint: Footprint::diamond(36.0),
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 6.0,
    max_hp: Some(30.0),
    max_shields: Some(10.0),
    armor: Armor { point: 0.0 },
    // `factions/colonists/units/drone.md`: Adaptive Plating (`factions/colonists/structures/structural_analyzer.md >
    // Research`).
    armor_upgrade: Some(ArmorUpgrade {
        line: ResearchLine::AdaptivePlating,
        per_level: Armor { point: 1.0 },
    }),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::HoverVehicle,
        // UnitBaseAttributes[HoverVehicle], the three DragMovement numbers.
        movement: MovementAttrs::Drag {
            forward_acceleration: per_sec2(345.6),
            omni_directional_acceleration: per_sec2(115.2),
            drag_ratio: per_sec(2.4),
            turn_rate: per_sec(16.0 * PI / 4.0),
        },
        rugged_terrain_defense_bonus: None,
        turret: None,
        attack: None,
        beacon_capacity_cost: Some(1),
        deploy: Some(BEACON_DEPLOYMENT),
        // `> Gathering`
        worker: Some(WorkerDef {
            crystals: LoadDef {
                carry_capacity: 8,
                pick_up_ticks: secs(2.0),
                drop_off_ticks: secs(0.125),
                pick_up_reach: 8.0,
                drop_off_reach: 8.0,
                per_resource: true,
            },
            supplies: None,
            shares_patches: false,
            drop_off: DropOffChoice::Assigned,
            search_radius: 6.0,
            pass_through: true,
        }),
        // It repairs nothing: no Colonists repair is in the design.
        repairs: None,
        ..UnitDef::NONE
    }),
    ..ObjectDef::NONE
};

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;
    use crate::defs::MovementModel;

    /// Unarmed, on the HoverVehicle base, with DragMovement attributes whose equilibrium is 192 space units a second,
    /// 6 a tick (`movement::drag`).
    #[test]
    fn the_drone_follows_the_design() {
        let def = ObjectKind::Drone.def();
        assert_eq!((def.category, def.faction), (Category::Unit, Some(Faction::Colonists)));
        // A 36 su square turned 45° to the facing, a corner leading: 50.9 su along and across.
        assert_eq!(def.footprint, Footprint::diamond(36.0));
        assert!((def.silhouette().unwrap() - Vec2::splat(50.91)).abs().max_element() < 0.01);
        assert!(def.silhouette_turns());
        assert_eq!(def.area(), 36.0 * 36.0);
        assert_eq!(
            (def.max_hp, def.max_shields, def.armor, def.sight_range),
            (Some(30.0), Some(10.0), Armor { point: 0.0 }, 6.0)
        );
        assert_eq!((def.destructible, def.groupable, def.selectable), (true, true, true));
        let unit = def.unit.as_ref().unwrap();
        assert_eq!(
            (unit.base, unit.beacon_capacity_cost),
            (UnitBase::HoverVehicle, Some(1))
        );
        assert_eq!(
            unit.movement,
            MovementAttrs::Drag {
                forward_acceleration: 0.3375,
                omni_directional_acceleration: 0.1125,
                drag_ratio: 0.075,
                turn_rate: PI / 8.0,
            }
        );
        assert_eq!(unit.movement.model(), MovementModel::Drag);
        assert!((unit.movement.max_speed() - 6.0).abs() < 1e-5);
        assert_eq!(unit.movement.turn_rate(), Some(PI / 8.0));
        assert_eq!((unit.turret, unit.attack), (None, None));
        assert!(def.structure.is_none());
    }
}
