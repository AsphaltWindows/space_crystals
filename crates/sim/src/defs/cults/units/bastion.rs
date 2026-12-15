//! The Bastion — `factions/cults/units/bastion.md`: a Garrison vehicle. Its numbers are the design's placeholder stats
//! (`> Garrisoning > Placeholder stats`).

use crate::defs::structures::OccupantFire;
use crate::defs::units::{CarrierArchetype, CarrierDef, MovementAttrs, Places, UnitBase, UnitDef};
use crate::defs::{
    Armor, ArmorUpgrade, Category, Footprint, HoldDef, ObjectDef, ObjectKind, OnDestroyed, ResearchLine,
};
use crate::player::Faction;
use crate::units::{per_sec, per_sec2};

/// `factions/cults/units/bastion.md`: unarmed itself; its occupants board it as a ground carrier's
/// passengers (`crate::carry`, `UnitDef::carries`), fire out of it while it moves (`HoldDef::fire`,
/// `combat::occupants`), and come out where it stood when it is destroyed (`OnDestroyed::EvacuateWhereStood`).
pub(crate) const BASTION: ObjectDef = ObjectDef {
    kind: ObjectKind::Bastion,
    name: "Bastion",
    faction: Some(Faction::Cults),
    category: Category::Unit,
    // Its length along its facing (`systems/units.md > Silhouette Rotation`).
    footprint: Footprint::Silhouette { w: 72.0, h: 56.0 },
    selectable: true,
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    groupable: true,
    sight_range: 6.0,
    max_hp: Some(600.0),
    armor: Armor { point: 3.0, full: 3.0 },
    // `factions/cults/structures/grease_pit.md > Welded Armor`.
    armor_upgrade: Some(ArmorUpgrade {
        line: ResearchLine::WeldedArmor,
        per_level: Armor { point: 1.0, full: 2.0 },
    }),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::TrackedVehicle,
        movement: MovementAttrs::SpeedTurnRadius {
            track_width: 40.0,
            acceleration: Some(per_sec2(76.8)),
            deceleration: Some(per_sec2(256.0)),
            max_speed: per_sec(56.0),
            reverse_max_speed: per_sec(28.0),
        },
        rugged_terrain_defense_bonus: None,
        turret: None,
        attack: None,
        // `> Produced at - Junkyard`: one per Recruit it consumes.
        unit_control_cost: Some(4),
        // `> Garrisoning > Entering`: any own light infantry, which of the Cults' are the Garrison's four kinds.
        carries: Some(CarrierDef {
            capacity: 4,
            places: &[Places {
                base: UnitBase::LightInfantry,
                places: 1,
            }],
            // `systems/mechanics/carrying.md > Ground carrier`: it takes them in and lets them out moving or not.
            archetype: CarrierArchetype::Ground { loading_state: None },
            ..CarrierDef::NONE
        }),
        ..UnitDef::NONE
    }),
    hold: Some(HoldDef {
        doors: None,
        // `> Garrisoning > Weapons inside`.
        fire: Some(OccupantFire {
            stand_in: &[(ObjectKind::Recruit, ObjectKind::Militant)],
            // `> Garrisoning > Weapons inside`, `Range`: 92 su for Militants and Gunners, 28 su for Recruits.
            bonuses: &[
                (ObjectKind::Militant, 1.4375),
                (ObjectKind::Gunner, 1.4375),
                (ObjectKind::Recruit, 0.4375),
            ],
            other_bonus_gu: 0.0,
        }),
        // `> Garrisoning > Destroyed`.
        on_destroyed: OnDestroyed::EvacuateWhereStood,
    }),
    detection_radius: 5.0,
    ..ObjectDef::NONE
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::carry;

    #[test]
    fn the_bastion_follows_the_design() {
        assert_eq!(ObjectKind::Bastion.def().detection_radius, 5.0);
        let def = ObjectKind::Bastion.def();
        assert_eq!(
            (def.name, def.faction, def.category),
            ("Bastion", Some(Faction::Cults), Category::Unit)
        );
        assert_eq!(def.silhouette(), Some(glam::Vec2::new(72.0, 56.0)));
        assert_eq!(
            (def.max_hp, def.armor, def.sight_range),
            (Some(600.0), Armor { point: 3.0, full: 3.0 }, 6.0)
        );
        let unit = def.unit.as_ref().expect("a unit");
        assert_eq!(
            (unit.base, unit.attack, unit.unit_control_cost),
            (UnitBase::TrackedVehicle, None, Some(4))
        );
        let carrier = carry::def_of_kind(ObjectKind::Bastion).expect("infantry board it");
        assert_eq!(carrier.capacity, 4);
        for kind in [
            ObjectKind::Recruit,
            ObjectKind::Militant,
            ObjectKind::Gunner,
            ObjectKind::Disciple,
        ] {
            assert!(carry::takes(carrier, kind), "{kind:?} boards it");
        }
        assert!(!carry::takes(carrier, ObjectKind::Seeker), "a vehicle doesn't");
        let hold = def.hold.expect("a holder");
        assert_eq!((hold.doors, hold.on_destroyed), (None, OnDestroyed::EvacuateWhereStood));
        let fire = def.occupants_fire().expect("its occupants fire");
        let weapons = [
            ObjectKind::Recruit,
            ObjectKind::Militant,
            ObjectKind::Gunner,
            ObjectKind::Disciple,
        ]
        .map(|kind| (fire.weapon_kind(kind), fire.range_bonus(kind)));
        assert_eq!(
            weapons,
            [
                (ObjectKind::Militant, 0.4375),
                (ObjectKind::Militant, 1.4375),
                (ObjectKind::Gunner, 1.4375),
                (ObjectKind::Disciple, 0.0)
            ]
        );
    }
}
