//! The Observer — `factions/colonists/units/observer.md`: the Robo Portal's flying detector, always invisible and
//! unarmed ([`RECIPE`]).

use crate::defs::structures::Recipe;
use crate::defs::units::{MovementAttrs, UnitBase, UnitDef};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::defs::{ArmorUpgrade, ResearchLine};
use crate::math::PI;
use crate::player::Faction;
use crate::units::{per_sec, per_sec2, secs};

/// `factions/colonists/units/observer.md`: a HoverCraft in the air that hides by its type and detects within
/// its DetectionRadius.
pub(crate) const OBSERVER: ObjectDef = ObjectDef {
    kind: ObjectKind::Observer,
    name: "Observer",
    faction: Some(Faction::Colonists),
    category: Category::Unit,
    // `> Placeholder stats`
    footprint: Footprint::diamond(36.0),
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 7.0,
    max_hp: Some(30.0),
    max_shields: Some(10.0),
    armor: Armor { point: 0.0 },
    // `factions/colonists/units/observer.md`: Adaptive Spaceframes
    // (`factions/colonists/structures/structural_analyzer.md > Research`).
    armor_upgrade: Some(ArmorUpgrade {
        line: ResearchLine::AdaptiveSpaceframes,
        per_level: Armor { point: 1.0 },
    }),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::HoverCraft,
        // `> Placeholder stats`: UnitBaseAttributes[HoverCraft].
        movement: MovementAttrs::Drag {
            forward_acceleration: per_sec2(345.6),
            omni_directional_acceleration: per_sec2(115.2),
            drag_ratio: per_sec(2.4),
            turn_rate: per_sec(4.0 * PI),
        },
        turret: None,
        attack: None,
        beacon_capacity_cost: Some(1),
        separation_radius: Some(44.0),
        ..UnitDef::NONE
    }),
    always_invisible: true,
    // `> Stealth and detection`: its DetectionRadius is its SightRange.
    detects_to_sight: true,
    ..ObjectDef::NONE
};

/// `factions/colonists/units/observer.md > Cost` and `> Unit Prerequisite`: the Robo Portal's W; a Relay Array must
/// stand.
pub(crate) const RECIPE: Recipe = Recipe {
    kind: ObjectKind::Observer,
    cost: 50,
    frames: secs(20.0),
    requires: &[ObjectKind::RelayArray],
    supplies: 0,
    flux: 0,
    alloys: 0,
    essence: 50,
};

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec2;

    /// `factions/colonists/units/observer.md > Placeholder stats`.
    #[test]
    fn the_observer_follows_the_design() {
        let def = ObjectKind::Observer.def();
        // A 36 su square turned 45° to the facing, a corner leading: 50.9 su along and across.
        assert_eq!(def.footprint, Footprint::diamond(36.0));
        assert!((def.silhouette().unwrap() - Vec2::splat(50.91)).abs().max_element() < 0.01);
        assert!(def.silhouette_turns());
        assert_eq!(def.area(), 36.0 * 36.0);
        assert_eq!(
            (def.max_hp, def.max_shields, def.armor, def.sight_range),
            (Some(30.0), Some(10.0), Armor { point: 0.0 }, 7.0)
        );
        assert_eq!((def.always_invisible, def.detects_to_sight), (true, true));
        let unit = def.unit.as_ref().unwrap();
        // The Drone's movement in the air: 192 su/s, a half-turn in 0.25 s.
        assert_eq!(unit.movement, ObjectKind::Drone.def().unit.as_ref().unwrap().movement);
        assert!((unit.movement.max_speed() - 6.0).abs() < 1e-5);
        assert_eq!(unit.movement.turn_rate(), Some(PI / 8.0));
        assert_eq!(
            (
                unit.base,
                unit.attack,
                unit.beacon_capacity_cost,
                unit.separation_radius
            ),
            (UnitBase::HoverCraft, None, Some(1), Some(44.0))
        );
        assert_eq!(
            (RECIPE.cost, RECIPE.essence, RECIPE.frames, RECIPE.requires),
            (50, 50, 640, &[ObjectKind::RelayArray][..])
        );
        assert_eq!((RECIPE.supplies, RECIPE.flux, RECIPE.alloys), (0, 0, 0));
    }
}
