//! The Subterranean Transport (`factions/syndicate/units/subterranean_transport.md`) and its two unit types, above
//! ground and burrowed (`SubterraneanTransportBurrowed`, as the Laser Battery's two and the Peacekeeper's are; `>
//! Burrowing and surfacing work like vehicle deploy`): Burrow is the surfaced type's vehicle deploy into the burrowed
//! one, and Surface the burrowed one's back (`UnitDef::vehicle_deploy`, `crate::vehicle_deploy`), the underground
//! layer's rules `crate::underground`'s.

use crate::defs::units::{
    CarrierArchetype, CarrierDef, DEFAULT_SPIN_FACTOR, Domain, MovementAttrs, Places, UnitBase, UnitDef, VehicleDeploy,
};
use crate::defs::{Armor, Category, Footprint, HoldDef, ObjectDef, ObjectKind};
use crate::defs::{ArmorUpgrade, ResearchLine};
use crate::player::Faction;
use crate::units::{per_sec, per_sec2, secs};

/// The Silhouette's length in su: its footprint's, and the length its treads turn by (`MovementAttrs::spin_rate`).
const LENGTH: f32 = 72.0;

/// `factions/syndicate/units/subterranean_transport.md`, above ground: the Vehicle Assembly trains it behind a Forge,
/// and it carries 4 infantry (`UnitDef::carries`, `crate::carry`). Its DrillUnit base is Underground, so this type has
/// its own Domain, Ground (`UnitDef::domain`), and with it a tracked vehicle's crushing (`UnitDef::crushes`) and
/// standing (`UnitDef::yields`). Its Burrow is its vehicle deploy into the burrowed type (`UnitDef::vehicle_deploy`).
pub(crate) const SUBTERRANEAN_TRANSPORT: ObjectDef = SUBTERRANEAN_TRANSPORT_DEF;

/// `> Burrow (ability)`: the Transport underground, its base's nav class (`NavClass::Underground`). Its handling there
/// is the above-ground type's: a placeholder (not in the design). Its Domain, crushing and yielding are its DrillUnit
/// base's, and it keeps its passengers aboard (`UnitDef::carries`), which board and leave above ground only
/// (`crate::carry::loads`). The surfaced type's Burrow makes one, and its Surface, a vehicle deploy back, is checked
/// on the tile (`crate::underground`).
pub(crate) const SUBTERRANEAN_TRANSPORT_BURROWED: ObjectDef = ObjectDef {
    kind: ObjectKind::SubterraneanTransportBurrowed,
    name: "Subterranean Transport (Burrowed)",
    unit: Some(UnitDef {
        movement: MovementAttrs::SpeedTurnRadius {
            track_width: 36.0,
            length: LENGTH,
            spin_factor: DEFAULT_SPIN_FACTOR,
            acceleration: Some(per_sec2(102.4)),
            deceleration: Some(per_sec2(256.0)),
            max_speed: per_sec(56.0),
            reverse_max_speed: per_sec(36.0),
        },
        domain: None,
        crushes: None,
        yields: None,
        // `> Placeholder stats`: Burrow and Surface take the same time.
        vehicle_deploy: Some(VehicleDeploy {
            into: ObjectKind::SubterraneanTransport,
            frames: secs(3.0),
            targeted: false,
        }),
        ..SUBTERRANEAN_TRANSPORT_UNIT
    }),
    ..SUBTERRANEAN_TRANSPORT_DEF
};

/// `factions/syndicate/units/subterranean_transport.md`: what both of its types are.
const SUBTERRANEAN_TRANSPORT_DEF: ObjectDef = ObjectDef {
    kind: ObjectKind::SubterraneanTransport,
    name: "Subterranean Transport",
    faction: Some(Faction::Syndicate),
    category: Category::Unit,
    // Silhouette 72x48 space units: its length along its facing, turned with the facing, as every vehicle's
    // (`ObjectDef::silhouette_turns`).
    footprint: Footprint::Silhouette { w: LENGTH, h: 48.0 },
    selectable: true,
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    // Not listed: true, as for every unit whose commands are used all together, not one unit at a time
    // (`systems/controls/selection.md > SelectionGroup > No smart-casting`).
    groupable: true,
    sight_range: 5.0,
    max_hp: Some(300.0),
    armor: Armor { point: 3.0 },
    // `factions/syndicate/structures/forge.md > Research`.
    armor_upgrade: Some(ArmorUpgrade {
        line: ResearchLine::ArmoredChassis,
        per_level: Armor { point: 1.0 },
    }),
    needs_flat_ground: false,
    unit: Some(SUBTERRANEAN_TRANSPORT_UNIT),
    // Its passengers die with it (`systems/mechanics/carrying.md`).
    hold: Some(HoldDef::CARRIER),
    ..ObjectDef::NONE
};

/// `factions/syndicate/units/subterranean_transport.md`: its unit attributes, above ground.
const SUBTERRANEAN_TRANSPORT_UNIT: UnitDef = UnitDef {
    base: UnitBase::DrillUnit,
    // Above ground as a TrackedVehicle: it has the Laser Battery's handling, a designer placeholder.
    movement: MovementAttrs::SpeedTurnRadius {
        track_width: 36.0,
        length: LENGTH,
        spin_factor: DEFAULT_SPIN_FACTOR,
        acceleration: Some(per_sec2(102.4)),
        deceleration: Some(per_sec2(256.0)),
        max_speed: per_sec(192.0),
        reverse_max_speed: per_sec(36.0),
    },
    rugged_terrain_defense_bonus: None,
    turret: None,
    attack: None,
    tunnel_space_cost: Some(3),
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
    vehicle_deploy: Some(VehicleDeploy {
        into: ObjectKind::SubterraneanTransportBurrowed,
        frames: secs(3.0),
        targeted: false,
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
        let three = Armor { point: 3.0 };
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
            length: 72.0,
            spin_factor: 3.0,
            acceleration: Some(0.1),
            deceleration: Some(0.25),
            max_speed: 6.0,
            reverse_max_speed: 1.125,
        };
        assert_eq!(unit.movement, movement);
        let spin = unit.movement.spin_rate().expect("a tracked spin").to_degrees();
        assert!((spin - 9.55).abs() < 0.05, "spins about 9.55° a tick: {spin}");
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
        let burrow = VehicleDeploy {
            into: ObjectKind::SubterraneanTransportBurrowed,
            frames: 96,
            targeted: false,
        };
        assert_eq!(unit.vehicle_deploy, Some(burrow), "Burrow: 96 frames");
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
            length: 72.0,
            spin_factor: 3.0,
            acceleration: Some(0.1),
            deceleration: Some(0.25),
            max_speed: 1.75,
            reverse_max_speed: 1.125,
        };
        assert_eq!(burrowed.movement, underground);
        // Its base's Domain, crushing and yielding, its hold the surfaced type's.
        assert_eq!(burrowed.domain(), Domain::Underground);
        assert_eq!((burrowed.crushes(), burrowed.yields()), (false, true));
        let surface = VehicleDeploy {
            into: ObjectKind::SubterraneanTransport,
            frames: 96,
            targeted: false,
        };
        assert_eq!(burrowed.vehicle_deploy, Some(surface), "Surface: 96 frames");
        assert_eq!(
            UnitDef {
                movement: surfaced.movement,
                domain: surfaced.domain,
                crushes: surfaced.crushes,
                yields: surfaced.yields,
                vehicle_deploy: surfaced.vehicle_deploy,
                ..burrowed.clone()
            },
            *surfaced
        );
    }
}
