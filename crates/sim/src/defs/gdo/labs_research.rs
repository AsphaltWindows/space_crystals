//! The GDO's research at the Propulsion Labs (`factions/gdo/structures/propulsion_labs.md > Research`): the numbers of
//! its five technologies, three levels of its aircraft armour line and two one-offs, data only, which the shared table
//! holds (`defs/research.rs`, `Ruleset::techs`). The Propulsion Labs offers them (`StructureDef::research`); the
//! aircraft whose armour follows the line say so themselves (`ObjectDef::armor_upgrade`), and the one-offs' effects
//! are read through `crate::tech_effects`.

use super::mechanics_research::POWERPLANT;
use super::research::{L1, L2, L3, TOWER, level};
use crate::defs::{Effect, Job, ObjectKind, Ratio, ResearchLine, Tech, TechDef};
use crate::units::secs;

// The prices and times are the Arsenal's lines' (`> Costs`); the buildings beside the Labs, `> Level requirements`.
pub(crate) const REINFORCED_AIRFRAMES_L1: TechDef = level(
    "Reinforced Airframes Level 1",
    ResearchLine::ReinforcedAirframes,
    1,
    L1,
    None,
    &[],
);
pub(crate) const REINFORCED_AIRFRAMES_L2: TechDef = level(
    "Reinforced Airframes Level 2",
    ResearchLine::ReinforcedAirframes,
    2,
    L2,
    Some(Tech::ReinforcedAirframesL1),
    TOWER,
);
pub(crate) const REINFORCED_AIRFRAMES_L3: TechDef = level(
    "Reinforced Airframes Level 3",
    ResearchLine::ReinforcedAirframes,
    3,
    L3,
    Some(Tech::ReinforcedAirframesL2),
    POWERPLANT,
);

/// A one-off technology with `effects`, at its price, behind no other technology or structure
/// (`> Automated Rearming`, `> Expanded Cargo Bay`: their placeholders).
const fn one_off(name: &'static str, effects: &'static [Effect]) -> TechDef {
    TechDef {
        name,
        line: None,
        level: 0,
        cost: 150,
        supplies: 4,
        frames: secs(60.0),
        requires: None,
        requires_structures: &[],
        requires_tunnel_tier: 0,
        effects,
    }
}

/// `> Automated Rearming`'s placeholder (also `factions/gdo/units/{hornet,dragonfly}.md > Research upgrades`).
pub(crate) const AUTOMATED_REARMING: TechDef = one_off(
    "Automated Rearming",
    &[Effect::Work {
        kinds: &[ObjectKind::Hornet, ObjectKind::Dragonfly],
        job: Job::Rearm,
        time: Ratio::new(1, 2),
    }],
);

/// `> Expanded Cargo Bay` (also `factions/gdo/units/supply_chopper.md > Cargo`): a vehicle still fills the hold.
pub(crate) const EXPANDED_CARGO_BAY: TechDef = one_off(
    "Expanded Cargo Bay",
    &[Effect::Places {
        kinds: &[ObjectKind::SupplyChopper],
        places: 4,
    }],
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::defs::Armor;

    /// The Propulsion Labs offers the five technologies.
    fn offered() -> &'static crate::defs::structures::ResearchDef {
        let structure = ObjectKind::PropulsionLabs.def().structure.as_ref().unwrap();
        structure.research.as_ref().unwrap()
    }

    /// `> Automated Rearming` and `> Expanded Cargo Bay`: two one-offs at 150 Space Crystals, 4 Supplies and 960
    /// frames, behind nothing but the Labs, which offers them; the halved rearm times and the eight infantry places.
    #[test]
    fn the_one_offs_follow_the_design() {
        for tech in [Tech::AutomatedRearming, Tech::ExpandedCargoBay] {
            let def = tech.def();
            assert_eq!((def.line, def.level, def.requires), (None, 0, None), "{tech:?}");
            assert_eq!((def.cost, def.supplies, def.frames), (150, 4, 1920), "{tech:?}");
            assert!(def.requires_structures.is_empty(), "{tech:?}");
            assert!(offered().offers(tech), "{tech:?}");
        }
        let &[Effect::Work { kinds, job, time }] = Tech::AutomatedRearming.def().effects else {
            panic!("a rearm time");
        };
        assert_eq!(job, Job::Rearm);
        let rearm = |kind: ObjectKind| kind.def().unit.as_ref().unwrap().ammo.unwrap().rearm_ticks_per_ammo;
        let halved = kinds.iter().map(|&kind| (kind, time.frames(rearm(kind))));
        assert_eq!(
            halved.collect::<Vec<_>>(),
            [(ObjectKind::Hornet, 32), (ObjectKind::Dragonfly, 64)]
        );
        let &[Effect::Places { kinds, places }] = Tech::ExpandedCargoBay.def().effects else {
            panic!("more places");
        };
        let hold = ObjectKind::SupplyChopper
            .def()
            .unit
            .as_ref()
            .unwrap()
            .carries
            .as_ref()
            .unwrap();
        assert_eq!((kinds, hold.capacity + places), (&[ObjectKind::SupplyChopper][..], 8));
    }

    /// `> Costs` and `> Level requirements`: the line's three levels at the Arsenal's prices and times, each behind the
    /// previous one, level 2 behind a Supply Tower and level 3 behind an Industrial Powerplant, offered with the
    /// one-offs (queue 5). `> Reinforced Airframes`: the Hornet's, the Dragonfly's and the Supply Chopper's armour
    /// follows it, by each one's Upgrades per level; the drones' doesn't.
    #[test]
    fn reinforced_airframes_follows_the_design() {
        let line = ResearchLine::ReinforcedAirframes;
        let &[l1, l2, l3] = line.techs() else {
            panic!("three levels");
        };
        let prices = [l1, l2, l3].map(|tech| {
            let def = tech.def();
            assert!(def.name.starts_with(line.name()), "{tech:?}");
            (def.cost, def.supplies, def.frames)
        });
        assert_eq!(prices, [(100, 0, 1920), (175, 4, 2400), (250, 8, 2880)]);
        assert_eq!(
            [l1, l2, l3].map(|tech| tech.def().requires_structures),
            [&[][..], &[ObjectKind::SupplyTower], &[ObjectKind::IndustrialPowerplant]]
        );
        assert_eq!([l1, l2, l3].map(|tech| tech.def().requires), [None, Some(l1), Some(l2)]);
        assert_eq!((offered().techs, offered().queue), (&Tech::ALL[24..29], 5));
        let per_level = |kind: ObjectKind| {
            (kind.def().armor_upgrade)
                .filter(|upgrade| upgrade.line == line)
                .map(|upgrade| upgrade.per_level)
        };
        assert_eq!(per_level(ObjectKind::Hornet), Some(Armor { point: 1.0, full: 2.0 }));
        assert_eq!(per_level(ObjectKind::Dragonfly), Some(Armor { point: 1.0, full: 1.0 }));
        assert_eq!(
            per_level(ObjectKind::SupplyChopper),
            Some(Armor { point: 1.0, full: 1.0 })
        );
        assert_eq!(per_level(ObjectKind::Drone), None);
    }
}
