//! The Pilgrim — `factions/cults/units/pilgrim.md`.

use crate::defs::units::{
    CarrierArchetype, CarrierDef, DockSide, LandingDef, MovementAttrs, ParadropDef, Places, UnitBase, UnitDef,
};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::player::Faction;

/// `factions/cults/units/pilgrim.md`: "The Cults' **paratrooper plane**: a big, unarmed **glider**". It flies as the
/// Sparrow does (`movement::glider`) and lands on an own Airstrip's runway (`> On the runway`,
/// `landing::Spot::Runway`).
/// Its numbers are the design's "Placeholder stats". Its carrier part and its recipe at the Airstrip are not here yet.
pub(crate) const PILGRIM: ObjectDef = ObjectDef {
    kind: ObjectKind::Pilgrim,
    name: "Pilgrim",
    faction: Some(Faction::Cults),                         // Faction - TheCults
    category: Category::Unit,                              // Entity Type - Unit
    footprint: Footprint::Silhouette { w: 96.0, h: 96.0 }, // "Silhouette **96x96 su** (fits the 128 su wide runway)"
    selectable: true,                                      // `core/entities.md > Object Type > Selectable - true`
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    groupable: true,     // "Groupable true"
    sight_range: 8.0,    // "SightRange **8 grid units**"
    max_hp: Some(600.0), // "MaxHP **600**"
    armor: Armor {
        point: 2.0, // "PointArmor 2"
        full: 2.0,  // "FullArmor 2"
    },
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::Glider, // UnitBase - Glider (GliderMovement, as the Sparrow)
        // "GliderMovement: IdleSpeed 3 su/frame; MaxSpeed **7 su/frame** (Sparrow: 10); Acceleration 0.3; Deceleration
        // 0.3; MaxCentripetalAcceleration 0.25 su/frame²". Its "Idle circle radius 2 grid units" is every Glider's
        // (`Air::idle_circle_gu`).
        movement: MovementAttrs::Glider {
            idle_speed: 3.0,
            max_speed: 7.0,
            acceleration: Some(0.3),
            deceleration: Some(0.3),
            max_centripetal_acceleration: 0.25,
        },
        rugged_terrain_defense_bonus: None, // only LightInfantry has it
        // AttackAttributes - None (unarmed)
        turret: None,
        attack: None,
        // `> Produced at - Airstrip (consumes **2 Recruits** [...]; Unit Control cost 2, one per Recruit)`.
        unit_control_cost: Some(2),
        // "SeparationRadius **104 su** (Silhouette side + 8)".
        separation_radius: Some(104.0),
        // `> On the runway`: it lands on an own Airstrip's runway, "about **2 s**, 32 frames, placeholder", and "**A
        // new
        // Pilgrim appears landed on the runway**" (`LandingDef::runway`). It takes off on its run along the runway:
        // **Placeholder (not in the design: a take-off straight up, which it never makes)**, as long as its landing.
        landing: Some(LandingDef {
            landing_ticks: 32,
            takeoff_ticks: 32,
            runway: true,
        }),
        // `> Carrying`: "**Capacity: 16 infantry**"; "every Cults infantry type (Recruits, Militants, Gunners,
        // Disciples) and **Disciples' illusions**" (all LightInfantry; an illusion is a Disciple, `crate::mirage`),
        // "Each takes one place"; "**Docked on**: an own **Airstrip**"; "**Unload All** (while landed): along the
        // **side of the runway**", the design's placeholder: "the long side to the left of the takeoff direction".
        carries: Some(CarrierDef {
            capacity: 16,
            places: &[Places {
                base: UnitBase::LightInfantry,
                places: 1,
            }],
            archetype: CarrierArchetype::Docked {
                on: &[ObjectKind::Airstrip],
                side: DockSide::Left,
            },
            // `> Carrying`: "**Drop**": "one passenger every **2 frames** (placeholder [...])", "each falls for **3 s**
            // (48 frames, placeholder)".
            paradrop: Some(ParadropDef { interval: 2, fall: 48 }),
        }),
        ..UnitDef::NONE
    }),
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
            idle_speed: 3.0,
            max_speed: 7.0,
            acceleration: Some(0.3),
            deceleration: Some(0.3),
            max_centripetal_acceleration: 0.25,
        };
        assert_eq!(unit.movement, glider);
        assert_eq!((unit.attack.is_none(), unit.turret.is_none()), (true, true), "unarmed");
        assert_eq!((unit.unit_control_cost, unit.separation_radius), (Some(2), Some(104.0)));
        assert!(104.0 > def.silhouette().unwrap().max_element());
        let landing = unit.landing.expect("it lands");
        assert_eq!((landing.landing_ticks, landing.runway), (32, true));
        assert!(crate::landing::lands_on_runways(ObjectKind::Pilgrim));
        assert!(
            !crate::landing::lands_on_runways(ObjectKind::Sparrow),
            "the Sparrow never lands"
        );
        assert!(!crate::landing::lands_on_runways(ObjectKind::SupplyChopper));
    }
}
