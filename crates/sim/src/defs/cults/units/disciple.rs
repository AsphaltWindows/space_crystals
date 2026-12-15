//! The Disciple — `factions/cults/units/disciple.md`.

use crate::defs::FieldDef;
use crate::defs::units::{Augmentable, MovementAttrs, UnitBase, UnitDef};
use crate::defs::{
    Armor, Category, Footprint, MirageDef, ObjectDef, ObjectKind, PoolDef, PoolStart, Refill, ShroudDef, SpellDef,
};
use crate::defs::{DEFAULT_STRIDE_CYCLE, DEFAULT_STRIDE_PATTERN};
use crate::math::PI;
use crate::player::Faction;
use crate::units::{SU_PER_GU, per_sec};

/// `factions/cults/units/disciple.md`. Its energy (`> Energy`, `crate::energy`) feeds its spells:
/// Shroud (`> Spells > Shroud`, `crate::shroud`) and Mirage (`> Spells > Mirage`, `crate::mirage`).
pub(crate) const DISCIPLE: ObjectDef = ObjectDef {
    kind: ObjectKind::Disciple,
    name: "Disciple",
    faction: Some(Faction::Cults),
    category: Category::Unit,
    footprint: Footprint::Silhouette { w: 24.0, h: 24.0 },
    selectable: true,
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    groupable: false,
    sight_range: 6.0,
    max_hp: Some(45.0),
    armor: Armor { point: 0.0, full: 0.0 },
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::LightInfantry,
        movement: MovementAttrs::Stride {
            max_speed: per_sec(64.0),
            turn_rate: per_sec(8.0 * PI),
            stride_cycle: DEFAULT_STRIDE_CYCLE,
            stride_pattern: DEFAULT_STRIDE_PATTERN,
        },
        rugged_terrain_defense_bonus: Some(0.5),
        turret: None,
        attack: None,
        // `> Trained at - Cathedral`: its Unit Control cost is the Recruits it consumes, here one
        // (`factions/cults/structures/recruitment_hall.md > Unit Control Tracking`).
        unit_control_cost: Some(1),
        // `factions/cults/units/disciple.md > AttackAttributes`.
        augmentable: Some(Augmentable { unarmed: false }),
        spells: &[
            // `> Spells > Shroud`.
            SpellDef::Shroud(ShroudDef {
                drain: 5.0,
                needs: 10.0,
            }),
            // `> Spells > Mirage`: the Disciple creates illusions of itself, which take double damage from all sources,
            // at an energy cost, appearing a grid unit from the Disciple's centre (designer placeholders).
            SpellDef::Mirage(MirageDef {
                cost: 50.0,
                illusions: 4,
                offset: 1.0,
                damage_taken: 2.0,
            }),
        ],
        ..UnitDef::NONE
    }),
    energy: Some(PoolDef {
        max: 200.0,
        start: PoolStart::At(50.0),
        refill: Refill::PerSecond(0.5),
        min: 0.0,
    }),
    ..ObjectDef::NONE
};

/// Shroud's cloud as a ground field (`Ruleset::fields`, `crate::shroud`; `> Placeholder stats > Shroud numbers`, and
/// `> Spells > Shroud` for its linger): each circle's radius round its Disciple, and how long it lingers after its
/// channel ends. A circle has no life of its own (0): it lasts while its channel does.
pub(crate) const CLOUD: FieldDef = FieldDef {
    radius: 3.0 * SU_PER_GU,
    life: 0.0,
    linger: Some(1.5),
    slow: None,
    blocks_sight: false,
};
#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;

    /// The Cults' infantry body (LightInfantry, 24×24, MaxHP 45, no armour, MaxSpeed 4, RuggedTerrainDefenseBonus 50%),
    /// with SightRange 6, not Groupable, and no weapon nor turret; Unit Control 1, the one Recruit it is trained from;
    /// its energy pool (MaxEnergy, its start and its regeneration), its Shroud (radius, drain and the energy needed to
    /// start) and its Mirage (energy, illusions, offset and the damage they take).
    #[test]
    fn the_disciple_follows_the_design() {
        let def = ObjectKind::Disciple.def();
        assert_eq!(
            (def.name, def.category, def.faction),
            ("Disciple", Category::Unit, Some(Faction::Cults))
        );
        assert_eq!(def.silhouette(), Some(Vec2::new(24.0, 24.0)));
        assert_eq!(
            (def.max_hp, def.max_shields, def.armor, def.sight_range),
            (Some(45.0), None, Armor::NONE, 6.0)
        );
        assert_eq!((def.selectable, def.destructible, def.groupable), (true, true, false));
        let unit = def.unit.as_ref().unwrap();
        let militant = ObjectKind::Militant.def().unit.as_ref().unwrap();
        assert_eq!(unit.base, UnitBase::LightInfantry);
        assert_eq!(
            (unit.movement, unit.rugged_terrain_defense_bonus),
            (militant.movement, Some(0.5)),
            "as the Militant"
        );
        assert_eq!((unit.turret, unit.attack, unit.worker), (None, None, None));
        assert_eq!(
            (
                unit.unit_control_cost,
                unit.tunnel_space_cost,
                unit.beacon_capacity_cost
            ),
            (Some(1), None, None)
        );
        assert_eq!(
            def.energy,
            Some(PoolDef {
                max: 200.0,
                start: PoolStart::At(50.0),
                refill: Refill::PerSecond(0.5),
                min: 0.0,
            })
        );
        assert_eq!(
            (CLOUD.radius, CLOUD.linger, crate::shroud::linger()),
            (192.0, Some(1.5), 24)
        );
        let shroud = ShroudDef {
            drain: 5.0,
            needs: 10.0,
        };
        let mirage = MirageDef {
            cost: 50.0,
            illusions: 4,
            offset: 1.0,
            damage_taken: 2.0,
        };
        assert_eq!(
            (unit.spells, unit.shroud(), unit.mirage()),
            (
                &[SpellDef::Shroud(shroud), SpellDef::Mirage(mirage)][..],
                Some(&shroud),
                Some(&mirage)
            )
        );
        assert_eq!(
            unit.spells.iter().map(SpellDef::needs).collect::<Vec<_>>(),
            [10.0, 50.0]
        );
        let casters = (ObjectKind::ALL.iter())
            .filter(|kind| (kind.def().unit.as_ref()).is_some_and(|unit| !unit.spells.is_empty()));
        assert_eq!(
            casters.collect::<Vec<_>>(),
            [
                &ObjectKind::Guard,
                &ObjectKind::Grenadier,
                &ObjectKind::Disciple,
                &ObjectKind::PrayerMobile,
                &ObjectKind::AssaultBike,
                &ObjectKind::Shadebringer,
                &ObjectKind::Phantom,
                &ObjectKind::Specter,
                &ObjectKind::Transporter,
                &ObjectKind::ShieldBattery,
                &ObjectKind::Psion
            ],
            "the casters so far: (M5-N11) the Prayer-mobile's are casts (`SpellDef::Cast`), (M12-F1, M12-F2) the Refracts"
        );
        let channels =
            (ObjectKind::ALL.iter()).filter(|kind| kind.def().unit.as_ref().and_then(|u| u.shroud()).is_some());
        assert_eq!(channels.collect::<Vec<_>>(), [&ObjectKind::Disciple], "the one Shroud");
        let mirages =
            (ObjectKind::ALL.iter()).filter(|kind| kind.def().unit.as_ref().and_then(|u| u.mirage()).is_some());
        assert_eq!(mirages.collect::<Vec<_>>(), [&ObjectKind::Disciple], "the one Mirage");
    }
}
