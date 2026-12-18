//! The Pilgrim — `factions/cults/units/pilgrim.md`.

use crate::defs::units::{
    CarrierArchetype, CarrierDef, DockSide, LandingDef, MovementAttrs, ParadropDef, Places, UnitBase, UnitDef,
};
use crate::defs::{Armor, ArmorUpgrade, Category, Footprint, HoldDef, ObjectDef, ObjectKind, ResearchLine};
use crate::player::Faction;
use crate::units::{per_sec, per_sec2, secs};

/// `factions/cults/units/pilgrim.md`: it flies as the Sparrow does (`movement::glider`) and lands on an own Airstrip's
/// runway (`> On the runway`, `landing::Spot::Runway`). The Airstrip builds it (`defs/cults/structures/airstrip.rs`).
pub(crate) const PILGRIM: ObjectDef = ObjectDef {
    kind: ObjectKind::Pilgrim,
    name: "Pilgrim",
    faction: Some(Faction::Cults),
    category: Category::Unit,
    footprint: Footprint::Silhouette { w: 96.0, h: 96.0 },
    selectable: true,
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    groupable: true,
    sight_range: 8.0,
    max_hp: Some(600.0),
    armor: Armor { point: 2.0, full: 2.0 },
    // `factions/cults/structures/grease_pit.md > Aircraft Plating`.
    armor_upgrade: Some(ArmorUpgrade {
        line: ResearchLine::AircraftPlating,
        per_level: Armor { point: 1.0, full: 2.0 },
    }),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::Glider,
        movement: MovementAttrs::Glider {
            idle_speed: per_sec(48.0),
            max_speed: per_sec(112.0),
            acceleration: Some(per_sec2(76.8)),
            deceleration: Some(per_sec2(76.8)),
            max_centripetal_acceleration: per_sec2(64.0),
            idle_circle_gu: None,
        },
        rugged_terrain_defense_bonus: None,
        turret: None,
        attack: None,
        // `> Produced at - Airstrip (consumes **2 Recruits** [...]; Unit Control cost 2, one per Recruit)`.
        unit_control_cost: Some(2),
        // SeparationRadius: the Silhouette side plus 8.
        separation_radius: Some(104.0),
        // `> On the runway` (`LandingDef::runway`). Its take-off takes as long as its landing: a placeholder, since the
        // design has no take-off straight up, which it never makes.
        landing: Some(LandingDef {
            landing_ticks: secs(2.0),
            takeoff_ticks: secs(2.0),
            runway: true,
        }),
        // `> Carrying`. An illusion is a Disciple (`crate::mirage`). Unload All is along the side of the runway, a
        // placeholder.
        carries: Some(CarrierDef {
            capacity: 16,
            places: &[Places {
                base: UnitBase::LightInfantry,
                places: 1,
            }],
            only: &[],
            archetype: CarrierArchetype::Docked {
                on: &[ObjectKind::Airstrip],
                side: DockSide::Left,
            },
            // `> Carrying`: Drop: one passenger every few frames, each falling for a time (placeholders).
            paradrop: Some(ParadropDef {
                interval: secs(0.125),
                fall: secs(3.0),
            }),
        }),
        ..UnitDef::NONE
    }),
    // Its passengers die with it (`systems/mechanics/carrying.md`).
    hold: Some(HoldDef::CARRIER),
    ..ObjectDef::NONE
};

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;
    use crate::defs::Domain;

    /// A 96×96 Glider, in the air, MaxHP 600, armour 2 and 2, SightRange 8, Groupable; GliderMovement from an idle 3 su
    /// a
    /// frame to 7, with a MaxCentripetalAcceleration of 0.25; unarmed; Unit Control 2; a SeparationRadius of 104 su,
    /// more
    /// than its Silhouette; a runway landing of 32 frames, and it appears landed on its runway.
    #[test]
    fn the_pilgrim_follows_the_design() {
        let def = ObjectKind::Pilgrim.def();
        assert_eq!(
            (def.name, def.category, def.faction),
            ("Pilgrim", Category::Unit, Some(Faction::Cults))
        );
        assert_eq!(def.silhouette(), Some(Vec2::new(96.0, 96.0)));
        let armor = Armor { point: 2.0, full: 2.0 };
        assert_eq!(
            (def.max_hp, def.max_shields, def.armor, def.sight_range),
            (Some(600.0), None, armor, 8.0)
        );
        assert_eq!((def.selectable, def.destructible, def.groupable), (true, true, true));
        let unit = def.unit.as_ref().unwrap();
        assert_eq!((unit.base, unit.base_def().domain), (UnitBase::Glider, Domain::Air));
        let glider = MovementAttrs::Glider {
            idle_speed: 1.5,
            max_speed: 3.5,
            acceleration: Some(0.075),
            deceleration: Some(0.075),
            max_centripetal_acceleration: 0.0625,
            idle_circle_gu: None,
        };
        assert_eq!(unit.movement, glider);
        assert_eq!((unit.attack.is_none(), unit.turret.is_none()), (true, true), "unarmed");
        assert_eq!((unit.unit_control_cost, unit.separation_radius), (Some(2), Some(104.0)));
        assert!(104.0 > def.silhouette().unwrap().max_element());
        let landing = unit.landing.expect("it lands");
        assert_eq!((landing.landing_ticks, landing.runway), (64, true));
        assert!(crate::landing::lands_on_runways(ObjectKind::Pilgrim));
        assert!(
            !crate::landing::lands_on_runways(ObjectKind::Sparrow),
            "the Sparrow never lands"
        );
        assert!(!crate::landing::lands_on_runways(ObjectKind::SupplyChopper));
    }
}
