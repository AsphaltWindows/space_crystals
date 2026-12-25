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
/// to the equilibrium of 12 space units/frame (`MovementAttrs::max_speed`), 6 on Rugged terrain, and brakes with its
/// omni-directional thrust. It reaches about 65% of its top speed after 7 frames, close to all of it after 20.
pub(crate) const DRONE: ObjectDef = ObjectDef {
    kind: ObjectKind::Drone,
    name: "Drone",
    faction: Some(Faction::Colonists),
    category: Category::Unit,
    footprint: Footprint::Silhouette { w: 36.0, h: 36.0 },
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 5.0,
    max_hp: Some(20.0),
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

    /// Unarmed, on the HoverVehicle base, with DragMovement attributes whose equilibrium is 8 space units per frame
    /// (`movement::drag`).
    #[test]
    fn the_drone_follows_the_design() {
        let def = ObjectKind::Drone.def();
        assert_eq!((def.category, def.faction), (Category::Unit, Some(Faction::Colonists)));
        assert_eq!(def.silhouette(), Some(Vec2::new(36.0, 36.0)));
        assert_eq!(
            (def.max_hp, def.max_shields, def.armor, def.sight_range),
            (Some(20.0), Some(10.0), Armor { point: 0.0 }, 5.0)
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
