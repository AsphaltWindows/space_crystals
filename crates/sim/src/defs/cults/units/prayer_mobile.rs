//! The Prayer-mobile — `factions/cults/units/prayer_mobile.md`: its numbers, and
//! those of its two abilities, Inspire ([`INSPIRE`]) and Suppress ([`SUPPRESS`]), which `AreaAbility::def`
//! reads.

use crate::defs::cults::abilities::{AbilityArea, AbilityDef, Affects, BuffEffect};
use crate::defs::units::{MovementAttrs, UnitBase, UnitDef};
use crate::defs::{
    AreaAbility, Armor, ArmorUpgrade, Category, Footprint, ObjectDef, ObjectKind, PoolDef, PoolStart, Refill,
    ResearchLine, SpellDef,
};
use crate::math::PI;
use crate::player::Faction;
use crate::units::{per_sec, per_sec2};

/// `factions/cults/units/prayer_mobile.md`: a pure caster. Its energy (`> Energy`, `crate::energy`) feeds its two
/// abilities (`> Abilities`, each cast by a `Command::Cast`, `crate::buffs`); its TechPrerequisite is its
/// recipe's at the Junkyard (`> TechPrerequisite`, `Recipe::requires`).
pub(crate) const PRAYER_MOBILE: ObjectDef = ObjectDef {
    kind: ObjectKind::PrayerMobile,
    name: "Prayer-mobile",
    faction: Some(Faction::Cults),
    category: Category::Unit,
    // Silhouette 56x40 space units, the Seeker's, its length along its facing (`systems/units.md > Silhouette
    // Rotation`), turned with the facing (`ObjectDef::silhouette_turns`).
    footprint: Footprint::Silhouette { w: 56.0, h: 40.0 },
    selectable: true,
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    // Not groupable, as the Disciple.
    groupable: false,
    sight_range: 7.0,
    max_hp: Some(150.0),
    armor: Armor { point: 1.0, full: 1.0 },
    // `factions/cults/structures/grease_pit.md > Welded Armor`.
    armor_upgrade: Some(ArmorUpgrade {
        line: ResearchLine::WeldedArmor,
        per_level: Armor { point: 1.0, full: 1.0 },
    }),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::WheeledVehicle,
        // FixedTurnRadiusMovement as the Seeker, but with a lower ForwardMaxSpeed (`factions/cults/units/seeker.md`).
        movement: MovementAttrs::FixedTurnRadius {
            minimum_turn_radius: 64.0,
            forward_acceleration: Some(per_sec2(256.0)),
            forward_max_speed: per_sec(96.0),
            reverse_acceleration: Some(per_sec2(128.0)),
            reverse_max_speed: per_sec(48.0),
            deceleration: Some(per_sec2(256.0)),
        },
        rugged_terrain_defense_bonus: None,
        turret: None,
        attack: None,
        // `> Produced at - Junkyard`: its 2 Recruits are its Unit Control cost.
        unit_control_cost: Some(2),
        // `> Placeholder stats`: Inspire, cast round the vehicle, and Suppress, aimed at a point (`Command::Cast`).
        spells: &[
            SpellDef::Cast(AreaAbility::Inspire),
            SpellDef::Cast(AreaAbility::Suppress),
        ],
        ..UnitDef::NONE
    }),
    // `> Energy`: MaxEnergy, its start and its regeneration.
    energy: Some(PoolDef {
        max: 200.0,
        start: PoolStart::At(50.0),
        refill: Refill::PerSecond(0.5),
        min: 0.0,
    }),
    // Placeholder (`> Placeholder stats`).
    cast_arc: PI / 2.0,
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
    effect: BuffEffect::Inspire { speed_percent: 25 },
    duration: 10.0,
    cooldown: 0.0,
    gate: None,
    rearm: 0.0,
    requires: None,
    projectile_speed: 0.0,
};

/// `> Placeholder stats` and `> Abilities`: Suppress (`crate::suppress`).
pub(crate) const SUPPRESS: AbilityDef = AbilityDef {
    name: "Suppress",
    cost: 100.0,
    area: AbilityArea::Toward { arc: PI / 2.0 },
    radius: 5.0,
    affects: Affects::EveryUnit,
    effect: BuffEffect::HoldFire,
    duration: 4.0,
    // None, as Inspire.
    cooldown: 0.0,
    gate: None,
    rearm: 0.0,
    requires: None,
    projectile_speed: 0.0,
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
                forward_max_speed: 3.0,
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
            (energy.max, energy.start, energy.refill),
            (200.0, PoolStart::At(50.0), Refill::PerSecond(0.5))
        );
        assert_eq!(def.cast_arc, PI / 2.0, "its CastArc, 90° in all");
        assert_eq!(
            ObjectKind::Shrine.def().cast_arc,
            crate::math::TAU,
            "a full turn by default"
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
        assert_eq!(inspire.effect, BuffEffect::Inspire { speed_percent: 25 });
        let suppress = AreaAbility::Suppress.def();
        assert_eq!(
            (suppress.name, suppress.cost, suppress.radius, suppress.duration),
            ("Suppress", 100.0, 5.0, 4.0)
        );
        assert_eq!(suppress.area, AbilityArea::Toward { arc: PI / 2.0 }, "90° in all");
        assert_eq!(
            (suppress.affects, suppress.effect),
            (Affects::EveryUnit, BuffEffect::HoldFire)
        );
    }
}
