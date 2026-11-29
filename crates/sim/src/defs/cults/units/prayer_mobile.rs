//! The Prayer-mobile — `factions/cults/units/prayer_mobile.md`: its numbers, and
//! those of its two abilities, Inspire ([`INSPIRE`]) and Suppress ([`SUPPRESS`]), which `AreaAbility::def`
//! reads.

use crate::defs::cults::abilities::{AbilityArea, AbilityDef, Affects, BuffEffect};
use crate::defs::units::{MovementAttrs, UnitBase, UnitDef};
use crate::defs::{AreaAbility, Armor, Category, EnergyDef, EnergyRegen, Footprint, ObjectDef, ObjectKind, SpellDef};
use crate::math::PI;
use crate::player::Faction;

/// `factions/cults/units/prayer_mobile.md`: a pure caster. Its energy (`> Energy`, `crate::energy`) feeds its two
/// abilities (`> Abilities`, each cast at once by a `Command::Cast`, `crate::buffs`); its TechPrerequisite is its
/// recipe's at the Chop Shop (`> TechPrerequisite`, `Recipe::requires`).
pub(crate) const PRAYER_MOBILE: ObjectDef = ObjectDef {
    kind: ObjectKind::PrayerMobile,
    name: "Prayer-mobile",
    faction: Some(Faction::Cults), // Faction - TheCults
    category: Category::Unit,      // Entity Type - Unit
    // Silhouette 56x40 space units, the Seeker's, its length along its facing (`systems/units.md > Silhouette
    // Rotation`), turned with the facing (`ObjectDef::silhouette_turns`).
    footprint: Footprint::Silhouette { w: 56.0, h: 40.0 },
    selectable: true, // `core/entities.md > Object Type > Selectable - true`
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    // Not groupable, as the Disciple.
    groupable: false,
    sight_range: 7.0,    // SightRange 7 grid units
    max_hp: Some(150.0), // MaxHP 150
    armor: Armor {
        point: 1.0, // PointArmor 1
        full: 1.0,  // FullArmor 1
    },
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::WheeledVehicle, // UnitBase - WheeledVehicle
        // FixedTurnRadiusMovement as the Seeker, but with a lower ForwardMaxSpeed (`factions/cults/units/seeker.md`).
        movement: MovementAttrs::FixedTurnRadius {
            minimum_turn_radius: 64.0,
            forward_acceleration: Some(1.0),
            forward_max_speed: 6.0,
            reverse_acceleration: Some(0.5),
            reverse_max_speed: 3.0,
            deceleration: Some(1.0),
        },
        rugged_terrain_defense_bonus: None, // only LightInfantry has it
        turret: None,                       // a pure caster: nothing to turn
        attack: None,                       // AttackAttributes - None (pure caster)
        // `> Produced at - Chop Shop`: its 2 Recruits are its Unit Control cost.
        unit_control_cost: Some(2),
        // `> Placeholder stats`: Inspire and Suppress, each cast at once with no target, from where the vehicle stands
        // (`Command::Cast`).
        spells: &[
            SpellDef::Cast(AreaAbility::Inspire),
            SpellDef::Cast(AreaAbility::Suppress),
        ],
        ..UnitDef::NONE
    }),
    // `> Energy`: MaxEnergy, its start and its regeneration.
    energy: Some(EnergyDef {
        max: 200.0,
        start: 50.0,
        regen: EnergyRegen::PerSecond(0.5),
    }),
    ..ObjectDef::NONE
};

/// `> Placeholder stats` and `> Abilities`: Inspire. Stacking and recasting are `crate::buffs`'s.
pub(crate) const INSPIRE: AbilityDef = AbilityDef {
    name: "Inspire",
    cost: 75.0,
    area: AbilityArea::AroundCaster,
    radius: 4.0,
    affects: Affects::Own(&[
        ObjectKind::Recruit,
        ObjectKind::Militant,
        ObjectKind::Gunner,
        ObjectKind::Disciple,
    ]),
    effect: BuffEffect::Inspire {
        max_speed: 1.5,
        attack_cycle: 0.75,
        faster_attacks: &[ObjectKind::Recruit],
    },
    duration: 10.0,
    // None: `> Placeholder stats` gives none.
    cooldown: 0.0,
};

/// `> Placeholder stats` and `> Abilities`: Suppress (`crate::suppress`).
pub(crate) const SUPPRESS: AbilityDef = AbilityDef {
    name: "Suppress",
    cost: 100.0,
    area: AbilityArea::Ahead { arc: PI / 2.0 },
    radius: 5.0,
    affects: Affects::EveryUnit,
    effect: BuffEffect::HoldFire,
    duration: 4.0,
    // None, as Inspire.
    cooldown: 0.0,
};

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;

    #[test]
    fn the_prayer_mobile_follows_the_design() {
        let def = ObjectKind::PrayerMobile.def();
        assert_eq!(
            (def.name, def.category, def.faction),
            ("Prayer-mobile", Category::Unit, Some(Faction::Cults))
        );
        assert_eq!(def.silhouette(), Some(Vec2::new(56.0, 40.0)));
        let one = Armor { point: 1.0, full: 1.0 };
        assert_eq!(
            (def.max_hp, def.max_shields, def.armor, def.sight_range),
            (Some(150.0), None, one, 7.0)
        );
        assert_eq!((def.selectable, def.destructible, def.groupable), (true, true, false));
        let unit = def.unit.as_ref().unwrap();
        assert_eq!(unit.base, UnitBase::WheeledVehicle);
        // The Seeker's FixedTurnRadiusMovement, with a ForwardMaxSpeed of 6.
        let seekers = match ObjectKind::Seeker.def().unit.as_ref().unwrap().movement {
            MovementAttrs::FixedTurnRadius {
                minimum_turn_radius,
                forward_acceleration,
                reverse_acceleration,
                reverse_max_speed,
                deceleration,
                ..
            } => MovementAttrs::FixedTurnRadius {
                minimum_turn_radius,
                forward_acceleration,
                forward_max_speed: 6.0,
                reverse_acceleration,
                reverse_max_speed,
                deceleration,
            },
            other => panic!("the Seeker's is {other:?}"),
        };
        assert_eq!(unit.movement, seekers, "as the Seeker, but ForwardMaxSpeed 6");
        assert_eq!((unit.turret, unit.attack, unit.worker), (None, None, None));
        assert_eq!(
            (
                unit.unit_control_cost,
                unit.tunnel_space_cost,
                unit.beacon_capacity_cost
            ),
            (Some(2), None, None)
        );
        let energy = def.energy.expect("its pool");
        assert_eq!(
            (energy.max, energy.start, energy.regen),
            (200.0, 50.0, EnergyRegen::PerSecond(0.5))
        );
        assert_eq!(
            unit.spells,
            [
                SpellDef::Cast(AreaAbility::Inspire),
                SpellDef::Cast(AreaAbility::Suppress)
            ]
        );
        assert_eq!(
            unit.spells.iter().map(SpellDef::needs).collect::<Vec<_>>(),
            [75.0, 100.0]
        );
    }

    /// Inspire: 75 energy, round the vehicle, 4 grid units, own infantry, +1.5 su a tick and the Recruits'
    /// attack cycle × 0.75, for 10 s; Suppress: 100 energy, 90° ahead, 5 grid units long, every unit, 4 s.
    #[test]
    fn its_abilities_follow_the_design() {
        let inspire = AreaAbility::Inspire.def();
        assert_eq!(
            (
                inspire.name,
                inspire.cost,
                inspire.area,
                inspire.radius,
                inspire.duration
            ),
            ("Inspire", 75.0, AbilityArea::AroundCaster, 4.0, 10.0)
        );
        const INFANTRY: [ObjectKind; 4] = [
            ObjectKind::Recruit,
            ObjectKind::Militant,
            ObjectKind::Gunner,
            ObjectKind::Disciple,
        ];
        assert_eq!(inspire.affects, Affects::Own(&INFANTRY));
        assert_eq!(
            inspire.effect,
            BuffEffect::Inspire {
                max_speed: 1.5,
                attack_cycle: 0.75,
                faster_attacks: &[ObjectKind::Recruit],
            }
        );
        let suppress = AreaAbility::Suppress.def();
        assert_eq!(
            (suppress.name, suppress.cost, suppress.radius, suppress.duration),
            ("Suppress", 100.0, 5.0, 4.0)
        );
        assert_eq!(suppress.area, AbilityArea::Ahead { arc: PI / 2.0 }, "90° in all");
        assert_eq!(
            (suppress.affects, suppress.effect),
            (Affects::EveryUnit, BuffEffect::HoldFire)
        );
    }
}
