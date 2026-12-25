//! The Bastion — `factions/cults/units/bastion.md`: a Garrison vehicle. Its numbers are the design's placeholder stats
//! (`> Garrisoning > Placeholder stats`).

use crate::defs::structures::OccupantFire;
use crate::defs::units::{CarrierArchetype, CarrierDef, DEFAULT_SPIN_FACTOR, MovementAttrs, Places, UnitBase, UnitDef};
use crate::defs::{
    Armor, ArmorUpgrade, Category, Footprint, HoldDef, ObjectDef, ObjectKind, OnDestroyed, ResearchLine,
};
use crate::player::Faction;
use crate::units::{per_sec, per_sec2};

/// The Silhouette's length in su: its footprint's, and the length its treads turn by (`MovementAttrs::spin_rate`).
const LENGTH: f32 = 160.0;

/// The Silhouette's width in su.
const WIDTH: f32 = 108.0;
/// Half the Silhouette's width, in grid units: the Recruits' range bonus.
const HALF_WIDTH_GU: f32 = WIDTH / 2.0 / crate::units::SU_PER_GU;
/// The Militants' and Gunners' range bonus: the half width plus one grid unit.
const RIFLE_BONUS: f32 = HALF_WIDTH_GU + 1.0;

/// `factions/cults/units/bastion.md`: unarmed itself; its occupants board it as a ground carrier's
/// passengers (`crate::carry`, `UnitDef::carries`), fire out of it while it moves (`HoldDef::fire`,
/// `combat::occupants`), and come out where it stood when it is destroyed (`OnDestroyed::EvacuateWhereStood`).
pub(crate) const BASTION: ObjectDef = ObjectDef {
    kind: ObjectKind::Bastion,
    name: "Bastion",
    faction: Some(Faction::Cults),
    category: Category::Unit,
    // Its length along its facing (`systems/units.md > Silhouette Rotation`).
    footprint: Footprint::Silhouette { w: LENGTH, h: WIDTH },
    selectable: true,
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    groupable: true,
    sight_range: 6.0,
    max_hp: Some(750.0),
    armor: Armor { point: 0.0 },
    // `factions/cults/structures/grease_pit.md > Welded Armor`.
    armor_upgrade: Some(ArmorUpgrade {
        line: ResearchLine::WeldedArmor,
        per_level: Armor { point: 1.0 },
    }),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::TrackedVehicle,
        movement: MovementAttrs::SpeedTurnRadius {
            track_width: 78.0,
            length: LENGTH,
            spin_factor: DEFAULT_SPIN_FACTOR,
            acceleration: Some(per_sec2(106.7)),
            deceleration: Some(per_sec2(320.0)),
            max_speed: per_sec(160.0),
            reverse_max_speed: per_sec(160.0),
        },
        rugged_terrain_defense_bonus: None,
        turret: None,
        attack: None,
        // `> Produced at - Junkyard`: one per Recruit it consumes (its driver).
        unit_control_cost: Some(1),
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
            // `> Garrisoning > Weapons inside`, `Range`: half the Silhouette's width, more for the rifles.
            bonuses: &[
                (ObjectKind::Militant, RIFLE_BONUS),
                (ObjectKind::Gunner, RIFLE_BONUS),
                (ObjectKind::Recruit, HALF_WIDTH_GU),
            ],
            other_bonus_gu: 0.0,
        }),
        // `> Garrisoning > Destroyed`.
        on_destroyed: OnDestroyed::EvacuateWhereStood,
    }),
    detection_radius: 6.0,
    ..ObjectDef::NONE
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::carry;

    #[test]
    fn the_bastion_follows_the_design() {
        assert_eq!(ObjectKind::Bastion.def().detection_radius, 6.0);
        let def = ObjectKind::Bastion.def();
        assert_eq!(
            (def.name, def.faction, def.category),
            ("Bastion", Some(Faction::Cults), Category::Unit)
        );
        assert_eq!(def.silhouette(), Some(glam::Vec2::new(160.0, 108.0)));
        assert_eq!(
            (def.max_hp, def.armor, def.sight_range),
            (Some(750.0), Armor { point: 0.0 }, 6.0)
        );
        let unit = def.unit.as_ref().expect("a unit");
        assert_eq!(
            (unit.base, unit.attack, unit.unit_control_cost),
            (UnitBase::TrackedVehicle, None, Some(1))
        );
        assert!((unit.movement.max_speed() - 5.0).abs() < 1e-4);
        let spin = unit.movement.spin_rate().expect("a tracked spin").to_degrees() * 32.0;
        assert!((spin - 109.0).abs() < 0.5, "about 109° a second: {spin}");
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
                (ObjectKind::Militant, 0.84375),
                (ObjectKind::Militant, 1.84375),
                (ObjectKind::Gunner, 1.84375),
                (ObjectKind::Disciple, 0.0)
            ]
        );
    }
}
