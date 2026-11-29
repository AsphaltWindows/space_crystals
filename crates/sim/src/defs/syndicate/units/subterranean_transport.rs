//! The Subterranean Transport (`factions/syndicate/units/subterranean_transport.md`) and its two unit types, above
//! ground and burrowed (`SubterraneanTransportBurrowed`, as the Laser Battery's two and the Peacekeeper's are; `>
//! Burrowing and surfacing work like vehicle deploy`).

use crate::defs::units::{CarrierArchetype, CarrierDef, Domain, MovementAttrs, Places, UnitBase, UnitDef};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::player::Faction;

/// `factions/syndicate/units/subterranean_transport.md`, above ground: the Vehicle Assembly trains it behind a Forge,
/// and it carries 4 infantry (`UnitDef::carries`, `crate::carry`). Its DrillUnit base is Underground, so this type has
/// its own Domain, Ground (`UnitDef::domain`), and with it a tracked vehicle's crushing (`UnitDef::crushes`) and
/// standing (`UnitDef::yields`). Burrow and Surface are still to come.
pub(crate) const SUBTERRANEAN_TRANSPORT: ObjectDef = SUBTERRANEAN_TRANSPORT_DEF;

/// `> Burrow (ability)`: the Transport underground, its base's nav class (`NavClass::Underground`). Its handling there
/// is the above-ground type's: a placeholder (not in the design). Its Domain, crushing and yielding are its DrillUnit
/// base's, and it keeps its passengers aboard (`UnitDef::carries`), which board and leave above ground only
/// (`crate::carry::loads`). Nothing makes one yet.
pub(crate) const SUBTERRANEAN_TRANSPORT_BURROWED: ObjectDef = ObjectDef {
    kind: ObjectKind::SubterraneanTransportBurrowed,
    name: "Subterranean Transport (Burrowed)",
    unit: Some(UnitDef {
        movement: MovementAttrs::SpeedTurnRadius {
            track_width: 36.0,
            acceleration: Some(0.4),
            deceleration: Some(1.0),
            max_speed: 3.5, // underground MaxSpeed 3.5
            reverse_max_speed: 2.25,
        },
        domain: None,
        crushes: None,
        yields: None,
        ..SUBTERRANEAN_TRANSPORT_UNIT
    }),
    ..SUBTERRANEAN_TRANSPORT_DEF
};

/// `factions/syndicate/units/subterranean_transport.md`: what both of its types are.
const SUBTERRANEAN_TRANSPORT_DEF: ObjectDef = ObjectDef {
    kind: ObjectKind::SubterraneanTransport,
    name: "Subterranean Transport",
    faction: Some(Faction::Syndicate), // Faction - TheSyndicate
    category: Category::Unit,          // Entity Type - Unit
    // Silhouette 72x48 space units: its length along its facing, turned with the facing, as every vehicle's
    // (`ObjectDef::silhouette_turns`).
    footprint: Footprint::Silhouette { w: 72.0, h: 48.0 },
    selectable: true, // `core/entities.md > Object Type > Selectable - true`
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    // Not listed: true, as for every unit whose commands are used all together, not one unit at a time
    // (`systems/controls/selection.md > SelectionGroup > No smart-casting`).
    groupable: true,
    sight_range: 5.0,    // SightRange 5 grid units
    max_hp: Some(300.0), // MaxHP 300
    armor: Armor {
        point: 3.0, // PointArmor 3
        full: 3.0,  // FullArmor 3
    },
    needs_flat_ground: false,
    unit: Some(SUBTERRANEAN_TRANSPORT_UNIT),
    ..ObjectDef::NONE
};

/// `factions/syndicate/units/subterranean_transport.md`: its unit attributes, above ground.
const SUBTERRANEAN_TRANSPORT_UNIT: UnitDef = UnitDef {
    base: UnitBase::DrillUnit,
    // Above ground as a TrackedVehicle: it has the Laser Battery's handling, a designer placeholder; it spins about
    // 14.3° a frame.
    movement: MovementAttrs::SpeedTurnRadius {
        track_width: 36.0,
        acceleration: Some(0.4),
        deceleration: Some(1.0),
        max_speed: 4.5,
        reverse_max_speed: 2.25,
    },
    rugged_terrain_defense_bonus: None, // only LightInfantry has it
    turret: None,                       // Not listed: it has no attack
    attack: None,
    tunnel_space_cost: Some(3), // TunnelSpaceCost 3
    // Above ground as a TrackedVehicle: a ground unit, which crushes and stands as one.
    domain: Some(Domain::Ground),
    crushes: Some(true),
    yields: Some(false),
    // It carries infantry only: one place each, Light or Heavy; 4 places, of heavy infantry (Syndicate infantry are
    // Heavy Infantry).
    carries: Some(CarrierDef {
        capacity: 4,
        places: &[
            Places {
                base: UnitBase::LightInfantry,
                places: 1,
            },
            Places {
                base: UnitBase::HeavyInfantry,
                places: 1,
            },
        ],
        // `systems/mechanics/carrying.md > Ground carrier`, above ground only (its `> Placeholder stats`).
        archetype: CarrierArchetype::Ground {
            loading_state: Some(Domain::Ground),
        },
        ..CarrierDef::NONE
    }),
    ..UnitDef::NONE
};

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;

    #[test]
    fn the_subterranean_transport_follows_the_design() {
        let def = ObjectKind::SubterraneanTransport.def();
        assert_eq!(
            (def.name, def.category, def.faction),
            ("Subterranean Transport", Category::Unit, Some(Faction::Syndicate))
        );
        assert_eq!(def.silhouette(), Some(Vec2::new(72.0, 48.0)));
        let three = Armor { point: 3.0, full: 3.0 };
        assert_eq!(
            (def.max_hp, def.max_shields, def.armor, def.sight_range),
            (Some(300.0), None, three, 5.0)
        );
        assert_eq!((def.selectable, def.destructible, def.groupable), (true, true, true));
        let unit = def.unit.as_ref().unwrap();
        assert_eq!(unit.base, UnitBase::DrillUnit);
        // Its own domain over its base's: a ground unit, which crushes and stands as a tracked vehicle.
        assert_eq!(
            (unit.base_def().domain, unit.domain()),
            (Domain::Underground, Domain::Ground)
        );
        assert_eq!((unit.crushes(), unit.yields()), (true, false));
        let hold = unit.carries.expect("a carrier");
        assert_eq!(hold.capacity, 4, "Capacity 4 infantry");
        let bases = [
            UnitBase::LightInfantry,
            UnitBase::HeavyInfantry,
            UnitBase::TrackedVehicle,
        ];
        assert_eq!(
            bases.map(|base| hold.places_of(base)),
            [Some(1), Some(1), None],
            "infantry only, one place each"
        );
        let movement = MovementAttrs::SpeedTurnRadius {
            track_width: 36.0,
            acceleration: Some(0.4),
            deceleration: Some(1.0),
            max_speed: 4.5,
            reverse_max_speed: 2.25,
        };
        assert_eq!(unit.movement, movement);
        let spin = unit.movement.spin_rate().expect("a tracked spin").to_degrees();
        assert!((spin - 14.3).abs() < 0.05, "spins about 14.3° a frame: {spin}");
        assert_eq!((unit.turret, unit.attack), (None, None), "AttackAttributes - none");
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

    /// `> Placeholder stats`: the underground MaxSpeed, the above-ground type's in all else.
    #[test]
    fn burrowed_it_drives_at_three_and_a_half() {
        let (surfaced, burrowed) = (
            ObjectKind::SubterraneanTransport.def(),
            ObjectKind::SubterraneanTransportBurrowed.def(),
        );
        assert_eq!(burrowed.name, "Subterranean Transport (Burrowed)");
        assert_eq!(
            ObjectDef {
                kind: surfaced.kind,
                name: surfaced.name,
                unit: surfaced.unit.clone(),
                ..burrowed.clone()
            },
            *surfaced
        );
        let (surfaced, burrowed) = (surfaced.unit.as_ref().unwrap(), burrowed.unit.as_ref().unwrap());
        let underground = MovementAttrs::SpeedTurnRadius {
            track_width: 36.0,
            acceleration: Some(0.4),
            deceleration: Some(1.0),
            max_speed: 3.5,
            reverse_max_speed: 2.25,
        };
        assert_eq!(burrowed.movement, underground);
        // Its base's Domain, crushing and yielding, its hold the surfaced type's.
        assert_eq!(burrowed.domain(), Domain::Underground);
        assert_eq!((burrowed.crushes(), burrowed.yields()), (false, true));
        assert_eq!(
            UnitDef {
                movement: surfaced.movement,
                domain: surfaced.domain,
                crushes: surfaced.crushes,
                yields: surfaced.yields,
                ..burrowed.clone()
            },
            *surfaced
        );
    }
}
