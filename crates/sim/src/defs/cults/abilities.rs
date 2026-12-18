//! The Cults' area abilities (`factions/cults/structures/shrine.md > Abilities`): the abilities ([`AreaAbility`]) and
//! each one's numbers ([`AbilityDef`]), data only, as the technologies are (`defs/cults/research.rs`).
//!
//! A structure type lists those it casts (`StructureDef::abilities`), a cast is a `Command::Cast`, and the units it
//! reaches hold its buff (`Object::buffs`, `crate::buffs`).
//!
//! The Prayer-mobile's two are cast by a unit that lists them among its spells (`SpellDef::Cast`), their numbers in
//! its def (`defs::cults::units::prayer_mobile`); what Suppress's status does is `crate::suppress`'s.
//!
//! The GDO's Radar Station casts Scan (`defs::gdo::structures::radar_station`): its numbers are the GDO's rules'
//! (`GdoRules::scan`), not the Cults' table's ([`AreaAbility::CULTS`]), and [`AreaAbility::def`] reads each ability's
//! from its faction's rules. Its effect is sight, not a buff ([`BuffEffect::Sight`], `crate::vision::scans`).

use serde::{Deserialize, Serialize};

use crate::defs::ObjectKind;
use crate::defs::cults::units::prayer_mobile::{INSPIRE, SUPPRESS};
use crate::hash::{StateHash, StateHasher};
use crate::ruleset::{Key, Table};
use crate::units::{Tick, seconds};

/// An area ability (`factions/cults/structures/shrine.md > Abilities`): the two of the Shrine's table, the
/// Prayer-mobile's two, and the Radar Station's Scan. Its numbers are its [`AbilityDef`]
/// ([`AreaAbility::def`]). In files by its name, hashed by its place in the list.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum AreaAbility {
    /// Perseverance: health regeneration (`factions/cults/structures/shrine.md > Abilities`).
    Perseverance,
    /// Empowerment: energy regeneration, once its owner researches Empowerment (`> Abilities`).
    Empowerment,
    /// `factions/cults/units/prayer_mobile.md > Abilities`.
    Inspire,
    /// `factions/cults/units/prayer_mobile.md > Abilities`; its status is `crate::suppress`'s.
    Suppress,
    /// `factions/gdo/structures/radar_station.md > Placeholder stats`: a targeted ability that reveals a circle of the
    /// map for a time, on a cooldown of each Radar Station's own, for no energy (`crate::vision::scans`).
    Scan,
    /// `factions/syndicate/units/grenadier.md > Sonic Grenade (ability)`: a grenade thrown at a point within its
    /// thrower's Range, whose burst slows the infantry round it (`crate::grenades`). Its numbers are the
    /// Syndicate's rules' (`SyndicateRules::sonic_grenade`).
    SonicGrenade,
    /// `factions/syndicate/units/guard.md > EMP Grenade (ability)`: a grenade thrown at a point within its thrower's
    /// Range, whose burst disables the ground vehicles round it (`crate::grenades`). Its numbers are the Syndicate's
    /// rules' (`SyndicateRules::emp_grenade`).
    EmpGrenade,
}

impl AreaAbility {
    /// Every one: the Cults' four ([`AreaAbility::CULTS`]), then the GDO's Scan and the Syndicate's two grenades.
    pub const ALL: [AreaAbility; 7] = [
        AreaAbility::Perseverance,
        AreaAbility::Empowerment,
        AreaAbility::Inspire,
        AreaAbility::Suppress,
        AreaAbility::Scan,
        AreaAbility::SonicGrenade,
        AreaAbility::EmpGrenade,
    ];

    /// The Cults' four, the keys of their table ([`Abilities`]): the Shrine's in the order of its keys, then the
    /// Prayer-mobile's in the order of its.
    pub const CULTS: [AreaAbility; 4] = [
        AreaAbility::Perseverance,
        AreaAbility::Empowerment,
        AreaAbility::Inspire,
        AreaAbility::Suppress,
    ];

    /// Its numbers, in the current rules (`crate::ruleset::rules`): the Cults' table's, Scan's the GDO's rules'
    /// (module docs).
    #[inline]
    pub fn def(self) -> &'static AbilityDef {
        let rules = crate::ruleset::rules();
        match self {
            AreaAbility::Scan => &rules.factions.gdo.scan,
            AreaAbility::SonicGrenade => &rules.factions.syndicate.sonic_grenade,
            AreaAbility::EmpGrenade => &rules.factions.syndicate.emp_grenade,
            AreaAbility::Perseverance | AreaAbility::Empowerment | AreaAbility::Inspire | AreaAbility::Suppress => {
                &rules.factions.cults.abilities[self]
            }
        }
    }

    /// Whether its buff goes to an object of `kind` (the table's "Affects", [`Affects`]), whoever's it is.
    pub fn affects(self, kind: ObjectKind) -> bool {
        self.def().affects.kinds(kind)
    }

    /// How long its buff lasts, in ticks; Scan's sight.
    pub fn duration(self) -> Tick {
        seconds(self.def().duration)
    }

    /// How long its caster waits after a cast before it casts again, in ticks: none but Scan's
    /// ([`AbilityDef::cooldown`]).
    pub fn cooldown(self) -> Tick {
        seconds(self.def().cooldown)
    }
}

/// The Cults' table's keys ([`AreaAbility::CULTS`]): Scan isn't one, its numbers being the GDO's (module docs),
/// so a table that names it is refused (`crate::ruleset::Table`'s files).
impl Key for AreaAbility {
    const ALL: &'static [AreaAbility] = &AreaAbility::CULTS;

    #[inline]
    fn index(self) -> usize {
        self as usize
    }
}

/// The Cults' area abilities' numbers, by ability (`CultsRules::abilities`).
pub type Abilities = Table<AreaAbility, AbilityDef, 4>;

/// The built-in numbers of the Cults' area abilities, in [`AreaAbility::CULTS`]'s order: the Shrine's here, the
/// Prayer-mobile's in its def module.
pub const ABILITIES: Abilities = Abilities::from_static(&[HEALTH_REGENERATION, ENERGY_REGENERATION, INSPIRE, SUPPRESS]);

impl StateHash for AreaAbility {
    fn hash(&self, h: &mut StateHasher) {
        // Fieldless enum: the discriminant is the declaration index.
        (*self as u32).hash(h);
    }
}

/// What an ability's buff does every tick it lasts (`crate::buffs`).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum BuffEffect {
    /// So many HP a second, up to the unit's MaxHP with its Augmentations (`Object::max_hp_with`).
    Health { per_second: f32 },
    /// So many energy points a second, beside the unit's own regeneration, up to its MaxEnergy (`crate::energy`).
    Energy { per_second: f32 },
    /// Inspire's: `speed_percent` faster movement (`Object::movement`), and for an infantry unit a faster attack by as
    /// much, whatever attack it fires (`crate::buffs::attack_speed`), each after its Augmentations'
    /// (`systems/combat.md > AttackSpeed`, `crate::buffs::movement_speed`).
    Inspire { speed_percent: i32 },
    /// Suppress's: the unit starts no attack while it lasts (`crate::suppress`).
    HoldFire,
    /// Scan's: no buff, its [`AbilityDef::affects`] taking in no one; its circle is Visible to its caster's
    /// owner for its duration (`crate::vision::scans`).
    Sight,
    /// The Sonic Grenade's slow, a timed debuff: the unit's movement `movement_percent` faster (slower for a negative
    /// one) and its attack cycle `attack_cycle_percent` percent of its own, each multiplying the other speed effects
    /// (`systems/combat.md > AttackSpeed`; `crate::buffs::movement_speed`, `crate::buffs::attack_speed`).
    Slow {
        movement_percent: i32,
        attack_cycle_percent: i32,
    },
    /// The EMP Grenade's: no buff; each unit it reaches is disabled for its duration, a timed source with no caster
    /// (`crate::disabled`, `Sim::disable_for`).
    Disable,
}

/// Where an ability's area lies as it is cast, its radius its [`AbilityDef::radius`].
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum AbilityArea {
    /// A circle round the point the player casts it at: the Shrine's.
    AtPoint,
    /// A circle round its caster: Inspire's (`factions/cults/units/prayer_mobile.md > Placeholder stats`).
    AroundCaster,
    /// An arc of `arc` radians in all, from its caster's centre out to the radius, centred on the direction from its
    /// caster to the point it is cast at, the point setting the direction only (its caster's facing for a point at its
    /// centre): Suppress's, a targeted direction cast (`systems/mechanics/energy_and_effects.md > Cast archetypes >
    /// Targeted direction cast`).
    Toward { arc: f32 },
    /// A circle round any point of the map the player casts it at, seen or not: Scan's.
    AnyPoint,
    /// A circle round the point a grenade thrown by its caster bursts at, the point within the caster's weapon Range,
    /// which a caster out of range walks into first (`systems/mechanics/energy_and_effects.md > Cast archetypes >
    /// Targeted area cast`): the two grenades' (`crate::grenades`). Its caster may be in it.
    Thrown,
}

/// Whose objects an ability's buff goes to (the table's "Affects").
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Affects {
    /// The caster's owner's units of these types: only the caster's own units are affected (the Shrine's), every own
    /// infantry type (Inspire's).
    Own(#[serde(deserialize_with = "crate::defs::leak::slice")] &'static [ObjectKind]),
    /// Every unit, whoever owns it, in the air too, and no building: Suppress's
    /// (`factions/cults/units/prayer_mobile.md > Abilities`).
    EveryUnit,
    /// Every infantry unit (its type's unit base, `UnitBase::is_infantry`), whoever owns it: the Sonic Grenade's
    /// (`factions/syndicate/units/grenadier.md > Sonic Grenade (ability)`).
    Infantry,
    /// Every unit of a type that can be disabled (`crate::disabled::VEHICLES`), whoever owns it: the EMP Grenade's
    /// (`systems/mechanics/disabled.md > Who can be disabled`); `crate::disabled::can_be` judges each one at the burst.
    Vehicles,
}

impl Affects {
    /// Whether it takes in an object of `kind`, whoever's it is.
    pub fn kinds(self, kind: ObjectKind) -> bool {
        match self {
            Affects::Own(kinds) => kinds.contains(&kind),
            Affects::EveryUnit => kind.def().unit.is_some(),
            Affects::Infantry => (kind.def().unit.as_ref()).is_some_and(|unit| unit.base.is_infantry()),
            Affects::Vehicles => {
                (kind.def().unit.as_ref()).is_some_and(|unit| crate::disabled::VEHICLES.contains(&unit.base))
            }
        }
    }

    /// Whether only the caster's owner's objects are taken in.
    pub fn own_only(self) -> bool {
        matches!(self, Affects::Own(_))
    }
}

/// An area ability's numbers: `factions/cults/structures/shrine.md > Abilities`, a row of its table, and `>
/// Placeholder stats`. Scan's has its cooldown with them; the Cults' have none.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AbilityDef {
    /// Its name, as the table has it ("name TBD").
    #[serde(deserialize_with = "crate::defs::leak::str")]
    pub name: crate::defs::StaticStr,
    /// What it spends of its caster's energy, points: "Energy cost".
    pub cost: f32,
    /// Where its area lies ([`AbilityArea`]): the Shrine's at a point.
    pub area: AbilityArea,
    /// The radius of its circle, grid units. A unit is in it when its centre is. An arc's length.
    pub radius: f32,
    /// The types its buff goes to (the table's "Affects"). Suppress's, every unit ([`Affects`]).
    pub affects: Affects,
    /// What its buff does; Scan's, its sight ([`BuffEffect::Sight`]).
    pub effect: BuffEffect,
    /// How long its buff lasts, seconds: "Duration"; how long Scan sees its circle.
    pub duration: f32,
    /// How long its caster waits after a cast before it casts again, seconds (`Object::cooldown`), its owner's Power
    /// slowing the wait; 0 for none: the Cults' four.
    pub cooldown: f32,
    /// The technology its owner needs to cast it (`core/tech_and_research.md > Tech Gates`), else the gate refuses it
    /// (`Reject::RequiresTech`); none for an ungated one. Optional in files.
    #[serde(default)]
    pub gate: Option<crate::defs::Tech>,
    /// How long its caster's one charge, once spent, takes to be rearmed at a Vault, seconds: a unit that carries
    /// one, held in its owner's Tunnel Network, in one of the Vault's places (`crate::grenades`,
    /// `network::services`); 0 for one that carries none.
    pub rearm: f32,
    /// The structure type its owner must have in operation to use it (`crate::tech::counts`), checked at each command
    /// and at the throw, else refused (`Reject::Requires`): a grenade's Vault (`crate::grenades`); none for the others.
    /// Optional in files.
    #[serde(default)]
    pub requires: Option<ObjectKind>,
    /// A thrown one's grenade's speed, space units a tick (`combat::Projectile::thrown`); 0 for the others. Optional
    /// in files.
    #[serde(default)]
    pub projectile_speed: f32,
}

/// `factions/cults/structures/shrine.md > Abilities`, and `> Placeholder stats`: Perseverance (hotkey Q), a
/// circle of radius 4 grid units that grants +2 HP per second for 15 seconds, for 75 energy.
const HEALTH_REGENERATION: AbilityDef = AbilityDef {
    name: "Perseverance",
    cost: 75.0,
    area: AbilityArea::AtPoint,
    radius: 4.0,
    // Own Cults infantry: `factions/cults/structures/README.md > Cults Infantry`, the four Cults infantry types.
    affects: Affects::Own(&[
        ObjectKind::Recruit,
        ObjectKind::Militant,
        ObjectKind::Gunner,
        ObjectKind::Disciple,
    ]),
    effect: BuffEffect::Health { per_second: 2.0 },
    duration: 15.0,
    // "Cooldowns: none."
    cooldown: 0.0,
    gate: None,
    rearm: 0.0,
    requires: None,
    projectile_speed: 0.0,
};

/// `factions/cults/structures/shrine.md > Abilities`, and `> Placeholder stats`: Empowerment (hotkey W), a circle of
/// radius 4 grid units that adds +1 energy regeneration per second to the affected Disciples and Prayer-mobiles for 20
/// seconds, for 50 energy; gated by its owner's Empowerment (`factions/cults/structures/temple.md > Research
/// (one-offs)`).
const ENERGY_REGENERATION: AbilityDef = AbilityDef {
    name: "Empowerment",
    cost: 50.0,
    area: AbilityArea::AtPoint,
    radius: 4.0,
    affects: Affects::Own(&[ObjectKind::Disciple, ObjectKind::PrayerMobile]),
    effect: BuffEffect::Energy { per_second: 1.0 },
    duration: 20.0,
    // "Cooldowns: none."
    cooldown: 0.0,
    gate: Some(crate::defs::Tech::Empowerment),
    rearm: 0.0,
    requires: None,
    projectile_speed: 0.0,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::energy;

    /// `factions/cults/structures/shrine.md > Abilities` and `> Placeholder stats`: Perseverance for 75 energy,
    /// on own Cults infantry (the four of `factions/cults/structures/README.md > Cults Infantry`), +2 HP a second for
    /// 15 s, 240 ticks of 0.125 HP, 30 HP in all, exactly; Empowerment for 50, on own Disciples, +1 a second
    /// for 20 s, 320 ticks of 4096 units, 20 points; both in a circle of radius 4 grid units round a point.
    /// The Prayer-mobile's after them (`defs::cults::units::prayer_mobile`'s tests): Inspire round it, Suppress ahead.
    #[test]
    fn the_abilities_follow_the_design() {
        let row = |ability: AreaAbility| {
            let def = ability.def();
            (def.name, def.cost, def.radius, def.duration, ability.duration())
        };
        assert_eq!(
            AreaAbility::CULTS.map(row),
            [
                ("Perseverance", 75.0, 4.0, 15.0, 480),
                ("Empowerment", 50.0, 4.0, 20.0, 640),
                ("Inspire", 75.0, 4.0, 10.0, 320),
                ("Suppress", 100.0, 5.0, 4.0, 128),
            ]
        );
        // The Cults' have no cooldowns (Scan's is `defs::gdo::structures::radar_station`'s test's).
        assert!(AreaAbility::CULTS.iter().all(|ability| ability.cooldown() == 0));
        let health = AreaAbility::Perseverance;
        const INFANTRY: [ObjectKind; 4] = [
            ObjectKind::Recruit,
            ObjectKind::Militant,
            ObjectKind::Gunner,
            ObjectKind::Disciple,
        ];
        assert_eq!(health.def().affects, Affects::Own(&INFANTRY));
        assert_eq!(health.def().effect, BuffEffect::Health { per_second: 2.0 });
        assert_eq!(2.0 / 16.0 * 240.0, 30.0, "0.125 a tick, exact in an f32");
        let energy_regeneration = AreaAbility::Empowerment;
        assert_eq!(
            energy_regeneration.def().affects,
            Affects::Own(&[ObjectKind::Disciple, ObjectKind::PrayerMobile])
        );
        assert_eq!(energy_regeneration.def().gate, Some(crate::defs::Tech::Empowerment));
        assert!(!energy_regeneration.affects(ObjectKind::Recruit));
        assert_eq!(energy_regeneration.def().effect, BuffEffect::Energy { per_second: 1.0 });
        assert_eq!(energy::per_tick(1.0), 2048);
        assert_eq!(energy::per_tick(1.0) * 640, energy::units(20.0), "20 points, exactly");
        for shrine in [health, energy_regeneration] {
            assert_eq!(shrine.def().area, AbilityArea::AtPoint, "{shrine:?}");
            assert!(shrine.def().affects.own_only());
        }
        // The costs compare exactly with the pool: the thresholds (10, 50, 75) compare exactly.
        assert_eq!(energy::units(75.0), 75 * energy::ONE);
        assert_eq!(energy::units(50.0), 50 * energy::ONE);
        assert_eq!(energy::units(100.0), 100 * energy::ONE);
    }

    /// Every unit, of any faction, in the air too, is a kind Suppress affects, and no structure nor map
    /// resource is; the Shrine's abilities and Inspire take only their own types.
    #[test]
    fn suppress_affects_every_unit_and_nothing_else() {
        for &kind in ObjectKind::ALL {
            let unit = kind.def().unit.is_some();
            assert_eq!(AreaAbility::Suppress.affects(kind), unit, "{kind:?}");
        }
        assert!(AreaAbility::Suppress.affects(ObjectKind::Sparrow), "in the air");
        assert!(!AreaAbility::Suppress.affects(ObjectKind::Garrison), "a building");
        assert!(!AreaAbility::Suppress.def().affects.own_only(), "enemies and own alike");
        assert!(AreaAbility::Inspire.def().affects.own_only());
    }
}
