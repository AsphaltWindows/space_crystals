//! The Cults' research, data only, which the shared table holds (`defs/research.rs`, `Ruleset::techs`): the Temple's
//! six technologies, three levels of each of its two lines (`factions/cults/structures/temple.md > Research (first
//! set)`), whose levels the Augmentations' amounts follow (`augmentation::Levels::of`), and the Gunworks' three levels
//! of Gun Tuning and its Long Barrels (`factions/cults/structures/gunworks.md > Research`), whose levels the guns'
//! damage follows (`WeaponUpgrade`), and the Grease Pit's three levels each of Welded Armor and Aircraft Plating
//! (`factions/cults/structures/grease_pit.md > Research`), whose levels the vehicles' and aircraft's armour follows
//! (`ArmorUpgrade`), and the Scrap Hangar's two one-offs, Second Chance and Reliable Frames
//! (`factions/cults/structures/scrap_hangar.md > Research`). Each structure offers its own (`StructureDef::research`).

use crate::defs::{Effect, ObjectKind, PoolUse, ResearchLine, Tech, TechDef};
use crate::units::secs;

/// Enhanced Constitution Level 1: `factions/cults/structures/temple.md > Research (first set)`, and `factions/cults/structures/temple.md > Placeholder
/// stats`.
pub(crate) const ENHANCED_CONSTITUTION_L1: TechDef = TechDef {
    name: "Enhanced Constitution Level 1",
    line: Some(ResearchLine::EnhancedConstitution),
    level: 1,
    cost: 100,
    supplies: 0,
    flux: 0,
    alloys: 0,
    essence: 0,
    frames: secs(60.0),
    requires: None,
    requires_structures: &[],
    requires_tunnel_tier: 0,
    effects: &[],
};

/// Enhanced Constitution Level 2: `factions/cults/structures/temple.md > Research (first set)`, and `factions/cults/structures/temple.md > Placeholder
/// stats`; it also needs a Cathedral.
pub(crate) const ENHANCED_CONSTITUTION_L2: TechDef = TechDef {
    name: "Enhanced Constitution Level 2",
    line: Some(ResearchLine::EnhancedConstitution),
    level: 2,
    cost: 150,
    supplies: 0,
    flux: 0,
    alloys: 0,
    essence: 0,
    frames: secs(90.0),
    requires: Some(Tech::EnhancedConstitutionL1),
    requires_structures: &[ObjectKind::Cathedral],
    requires_tunnel_tier: 0,
    effects: &[],
};

/// Improved Metabolism Level 1: `factions/cults/structures/temple.md > Research (first set)`, and `factions/cults/structures/temple.md > Placeholder
/// stats`.
pub(crate) const IMPROVED_METABOLISM_L1: TechDef = TechDef {
    name: "Improved Metabolism Level 1",
    line: Some(ResearchLine::ImprovedMetabolism),
    level: 1,
    cost: 100,
    supplies: 0,
    flux: 0,
    alloys: 0,
    essence: 0,
    frames: secs(60.0),
    requires: None,
    requires_structures: &[],
    requires_tunnel_tier: 0,
    effects: &[],
};

/// Improved Metabolism Level 2: `factions/cults/structures/temple.md > Research (first set)`, and `factions/cults/structures/temple.md > Placeholder
/// stats`; it also needs a Cathedral.
pub(crate) const IMPROVED_METABOLISM_L2: TechDef = TechDef {
    name: "Improved Metabolism Level 2",
    line: Some(ResearchLine::ImprovedMetabolism),
    level: 2,
    cost: 150,
    supplies: 0,
    flux: 0,
    alloys: 0,
    essence: 0,
    frames: secs(90.0),
    requires: Some(Tech::ImprovedMetabolismL1),
    requires_structures: &[ObjectKind::Cathedral],
    requires_tunnel_tier: 0,
    effects: &[],
};

/// Enhanced Constitution Level 3: `factions/cults/structures/temple.md > Research (first set)`, and
/// `factions/cults/structures/temple.md > Placeholder stats`; it also needs a Shrine.
pub(crate) const ENHANCED_CONSTITUTION_L3: TechDef = TechDef {
    name: "Enhanced Constitution Level 3",
    line: Some(ResearchLine::EnhancedConstitution),
    level: 3,
    cost: 200,
    supplies: 0,
    flux: 0,
    alloys: 0,
    essence: 0,
    frames: secs(120.0),
    requires: Some(Tech::EnhancedConstitutionL2),
    requires_structures: &[ObjectKind::Shrine],
    requires_tunnel_tier: 0,
    effects: &[],
};

/// Improved Metabolism Level 3: `factions/cults/structures/temple.md > Research (first set)`, and
/// `factions/cults/structures/temple.md > Placeholder stats`; it also needs a Shrine.
pub(crate) const IMPROVED_METABOLISM_L3: TechDef = TechDef {
    name: "Improved Metabolism Level 3",
    line: Some(ResearchLine::ImprovedMetabolism),
    level: 3,
    cost: 200,
    supplies: 0,
    flux: 0,
    alloys: 0,
    essence: 0,
    frames: secs(120.0),
    requires: Some(Tech::ImprovedMetabolismL2),
    requires_structures: &[ObjectKind::Shrine],
    requires_tunnel_tier: 0,
    effects: &[],
};

/// A level of Gun Tuning: `factions/cults/structures/gunworks.md > Costs`, its row, and `factions/cults/structures/gunworks.md > Level requirements`.
const fn gun_tuning(
    name: &'static str,
    level: u8,
    cost: u32,
    frames: u32,
    requires: Option<Tech>,
    requires_structures: &'static [ObjectKind],
) -> TechDef {
    TechDef {
        name,
        line: Some(ResearchLine::GunTuning),
        level,
        cost,
        supplies: 0,
        flux: 0,
        alloys: 0,
        essence: 0,
        frames,
        requires,
        requires_structures,
        requires_tunnel_tier: 0,
        effects: &[],
    }
}

/// Gun Tuning Level 1: `factions/cults/structures/gunworks.md > Gun Tuning`.
pub(crate) const GUN_TUNING_L1: TechDef = gun_tuning("Gun Tuning Level 1", 1, 100, secs(60.0), None, &[]);

/// Gun Tuning Level 2; it also needs a Junkyard.
pub(crate) const GUN_TUNING_L2: TechDef = gun_tuning(
    "Gun Tuning Level 2",
    2,
    175,
    secs(75.0),
    Some(Tech::GunTuningL1),
    &[ObjectKind::Junkyard],
);

/// Gun Tuning Level 3; it also needs a Grease Pit.
pub(crate) const GUN_TUNING_L3: TechDef = gun_tuning(
    "Gun Tuning Level 3",
    3,
    250,
    secs(90.0),
    Some(Tech::GunTuningL2),
    &[ObjectKind::GreasePit],
);

/// Long Barrels: `factions/cults/structures/gunworks.md > Long Barrels`, a one-off needing nothing beyond the Gunworks.
pub(crate) const LONG_BARRELS: TechDef = TechDef {
    name: "Long Barrels",
    line: None,
    level: 0,
    cost: 150,
    supplies: 0,
    flux: 0,
    alloys: 0,
    essence: 0,
    frames: secs(60.0),
    requires: None,
    requires_structures: &[],
    requires_tunnel_tier: 0,
    effects: &[Effect::Range {
        kinds: &[ObjectKind::Gunner],
        gu: 1.0, // factions/cults/units/gunner.md > AttackAttributes
    }],
};

/// Blight Payload: `factions/cults/structures/grease_pit.md > Research`, `### Blight Payload`, a one-off needing
/// nothing beyond the Grease Pit. It unlocks the Hand of Heaven's Blight Payload
/// (`factions/cults/units/hand_of_heaven.md > Payloads: Smite and Blight`; `UnitDef::payloads`, `crate::blight`).
pub(crate) const BLIGHT_PAYLOAD: TechDef = TechDef {
    name: "Blight Payload",
    line: None,
    level: 0,
    cost: 150,
    supplies: 0,
    flux: 0,
    alloys: 0,
    essence: 0,
    frames: secs(60.0),
    requires: None,
    requires_structures: &[],
    requires_tunnel_tier: 0,
    effects: &[],
};

/// Last Resort: `factions/cults/structures/grease_pit.md > Research`, `### Last Resort`, a one-off needing nothing
/// beyond the Grease Pit. It unlocks the Seeker's and the Sparrow's suicide charge (`UnitDef::suicide_charge`,
/// `crate::suicide_charge`).
pub(crate) const LAST_RESORT: TechDef = TechDef {
    name: "Last Resort",
    line: None,
    level: 0,
    cost: 150,
    supplies: 0,
    flux: 0,
    alloys: 0,
    essence: 0,
    frames: secs(60.0),
    requires: None,
    requires_structures: &[],
    requires_tunnel_tier: 0,
    effects: &[],
};

/// Fervor: `factions/cults/structures/temple.md > Research (one-offs)`, `### Fervor`, a one-off needing nothing beyond
/// the Temple: the Disciple's, the Prayer-mobile's and the Shrine's energy pools hold more (`crate::energy`).
pub(crate) const FERVOR: TechDef = TechDef {
    name: "Fervor",
    line: None,
    level: 0,
    cost: 150,
    supplies: 0,
    flux: 0,
    alloys: 0,
    essence: 0,
    frames: secs(60.0),
    requires: None,
    requires_structures: &[],
    requires_tunnel_tier: 0,
    effects: &[Effect::Capacity {
        kinds: &[ObjectKind::Disciple, ObjectKind::PrayerMobile, ObjectKind::Shrine],
        pool: PoolUse::Energy,
        points: 50.0, // factions/cults/units/disciple.md > Energy
    }],
};

/// Empowerment: `factions/cults/structures/temple.md > Research (one-offs)`, `### Empowerment`; it needs a finished
/// Shrine, checked as it is queued. It unlocks the Shrine's Empowerment (`AbilityDef::gate`).
pub(crate) const EMPOWERMENT: TechDef = TechDef {
    name: "Empowerment",
    line: None,
    level: 0,
    cost: 150,
    supplies: 0,
    flux: 0,
    alloys: 0,
    essence: 0,
    frames: secs(60.0),
    requires: None,
    requires_structures: &[ObjectKind::Shrine],
    requires_tunnel_tier: 0,
    effects: &[],
};

/// A level of Welded Armor or Aircraft Plating: `factions/cults/structures/grease_pit.md > Costs`, its row, and
/// `factions/cults/structures/grease_pit.md > Level requirements`.
const fn armour_level(
    name: &'static str,
    line: ResearchLine,
    level: u8,
    cost: u32,
    frames: u32,
    requires: Option<Tech>,
    requires_structures: &'static [ObjectKind],
) -> TechDef {
    TechDef {
        name,
        line: Some(line),
        level,
        cost,
        supplies: 0,
        flux: 0,
        alloys: 0,
        essence: 0,
        frames,
        requires,
        requires_structures,
        requires_tunnel_tier: 0,
        effects: &[],
    }
}

/// Welded Armor Level 1: `factions/cults/structures/grease_pit.md > Welded Armor`.
pub(crate) const WELDED_ARMOR_L1: TechDef = armour_level(
    "Welded Armor Level 1",
    ResearchLine::WeldedArmor,
    1,
    100,
    secs(60.0),
    None,
    &[],
);

/// Welded Armor Level 2.
pub(crate) const WELDED_ARMOR_L2: TechDef = armour_level(
    "Welded Armor Level 2",
    ResearchLine::WeldedArmor,
    2,
    175,
    secs(75.0),
    Some(Tech::WeldedArmorL1),
    &[],
);

/// Welded Armor Level 3.
pub(crate) const WELDED_ARMOR_L3: TechDef = armour_level(
    "Welded Armor Level 3",
    ResearchLine::WeldedArmor,
    3,
    250,
    secs(90.0),
    Some(Tech::WeldedArmorL2),
    &[],
);

/// Aircraft Plating Level 1: `factions/cults/structures/grease_pit.md > Aircraft Plating`.
pub(crate) const AIRCRAFT_PLATING_L1: TechDef = armour_level(
    "Aircraft Plating Level 1",
    ResearchLine::AircraftPlating,
    1,
    100,
    secs(60.0),
    None,
    &[],
);

/// Aircraft Plating Level 2; it also needs a Scrap Hangar.
pub(crate) const AIRCRAFT_PLATING_L2: TechDef = armour_level(
    "Aircraft Plating Level 2",
    ResearchLine::AircraftPlating,
    2,
    175,
    secs(75.0),
    Some(Tech::AircraftPlatingL1),
    &[ObjectKind::ScrapHangar],
);

/// Aircraft Plating Level 3; it also needs a Scrap Hangar.
pub(crate) const AIRCRAFT_PLATING_L3: TechDef = armour_level(
    "Aircraft Plating Level 3",
    ResearchLine::AircraftPlating,
    3,
    250,
    secs(90.0),
    Some(Tech::AircraftPlatingL2),
    &[ObjectKind::ScrapHangar],
);

/// Second Chance: `factions/cults/structures/scrap_hangar.md > Second Chance`, a one-off needing nothing beyond the
/// Scrap Hangar: a destroyed Pilgrim's passengers bail out (`factions/cults/units/pilgrim.md > Carrying`,
/// `Effect::BailOut`).
pub(crate) const SECOND_CHANCE: TechDef = TechDef {
    name: "Second Chance",
    line: None,
    level: 0,
    cost: 150,
    supplies: 0,
    flux: 0,
    alloys: 0,
    essence: 0,
    frames: secs(60.0),
    requires: None,
    requires_structures: &[],
    requires_tunnel_tier: 0,
    effects: &[Effect::BailOut {
        kinds: &[ObjectKind::Pilgrim],
    }],
};

/// Reliable Frames: `factions/cults/structures/scrap_hangar.md > Reliable Frames`, a one-off needing nothing beyond the
/// Scrap Hangar, raising the Sparrow's and the Pilgrim's MaxHP (`Effect::MaxHp`).
pub(crate) const RELIABLE_FRAMES: TechDef = TechDef {
    name: "Reliable Frames",
    line: None,
    level: 0,
    cost: 150,
    supplies: 0,
    flux: 0,
    alloys: 0,
    essence: 0,
    frames: secs(60.0),
    requires: None,
    requires_structures: &[],
    requires_tunnel_tier: 0,
    effects: &[
        Effect::MaxHp {
            kinds: &[ObjectKind::Sparrow],
            hp: 20.0, // factions/cults/structures/scrap_hangar.md > Reliable Frames
        },
        Effect::MaxHp {
            kinds: &[ObjectKind::Pilgrim],
            hp: 200.0, // factions/cults/structures/scrap_hangar.md > Reliable Frames
        },
    ],
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::augmentation::{Augmentation, Level};

    /// `factions/cults/structures/temple.md > Research (first set)` and `factions/cults/structures/temple.md >
    /// Placeholder stats`: the six technologies, each line's Level 1 for 100 Space Crystals and 960 frames, its Level
    /// 2, behind its Level 1 and a Cathedral, for 150 and 1440, and its Level 3, behind its Level 2 and a Shrine, for
    /// 200 and 1920. Each is its line's level, and its line has it at that level.
    #[test]
    fn the_technologies_follow_the_design() {
        let row = |tech: Tech| {
            let def = tech.def();
            (def.name, def.cost, def.frames, def.requires, def.requires_structures)
        };
        let cathedral: &[ObjectKind] = &[ObjectKind::Cathedral];
        let shrine: &[ObjectKind] = &[ObjectKind::Shrine];
        assert_eq!(
            [
                Tech::EnhancedConstitutionL1,
                Tech::EnhancedConstitutionL2,
                Tech::ImprovedMetabolismL1,
                Tech::ImprovedMetabolismL2,
                Tech::EnhancedConstitutionL3,
                Tech::ImprovedMetabolismL3,
            ]
            .map(row),
            [
                ("Enhanced Constitution Level 1", 100, 1920, None, &[][..]),
                (
                    "Enhanced Constitution Level 2",
                    150,
                    2880,
                    Some(Tech::EnhancedConstitutionL1),
                    cathedral
                ),
                ("Improved Metabolism Level 1", 100, 1920, None, &[][..]),
                (
                    "Improved Metabolism Level 2",
                    150,
                    2880,
                    Some(Tech::ImprovedMetabolismL1),
                    cathedral
                ),
                (
                    "Enhanced Constitution Level 3",
                    200,
                    3840,
                    Some(Tech::EnhancedConstitutionL2),
                    shrine
                ),
                (
                    "Improved Metabolism Level 3",
                    200,
                    3840,
                    Some(Tech::ImprovedMetabolismL2),
                    shrine
                ),
            ]
        );
        for line in [ResearchLine::EnhancedConstitution, ResearchLine::ImprovedMetabolism] {
            let &[l1, l2, l3] = line.techs() else {
                panic!("{line:?}: three levels");
            };
            assert_eq!(
                (l1.def().line, Level::of_number(l1.def().level)),
                (Some(line), Level::L1)
            );
            assert_eq!(
                (l2.def().line, Level::of_number(l2.def().level)),
                (Some(line), Level::L2)
            );
            assert_eq!(
                (l3.def().line, Level::of_number(l3.def().level)),
                (Some(line), Level::L3)
            );
            assert_eq!(
                (l1.def().supplies, l2.def().supplies, l3.def().supplies),
                (0, 0, 0),
                "no Supplies"
            );
            assert_eq!(
                (l2.def().requires, l3.def().requires),
                (Some(l1), Some(l2)),
                "each requires the previous level"
            );
            assert!(l1.def().name.starts_with(line.name()));
        }
        let constitution = Augmentation::of(crate::augmentation::RecruitKind::Constitution);
        let both = Augmentation::of(crate::augmentation::RecruitKind::Both);
        assert!(ResearchLine::EnhancedConstitution.improves(constitution));
        assert!(!ResearchLine::ImprovedMetabolism.improves(constitution));
        assert!(ResearchLine::ALL[..2].iter().all(|line| line.improves(both)));
        assert!(!ResearchLine::ALL.iter().any(|line| line.improves(Augmentation::NONE)));
    }

    /// `factions/cults/structures/gunworks.md > Costs`, `factions/cults/structures/gunworks.md > Level requirements` and `factions/cults/structures/gunworks.md > Long Barrels`: Gun Tuning's three
    /// levels for 100, 175 and 250 Space Crystals in 960, 1200 and 1440 frames (Level 2 behind Level 1 and a Junkyard,
    /// Level 3 behind Level 2 and a Grease Pit), Long Barrels a one-off for 150 and 960 needing nothing, which adds
    /// 1 grid unit to the Gunner's range. Its units' Gun Tuning amounts (`factions/cults/units/{militant,gunner,seeker,
    /// sparrow,hand_of_heaven}.md`): +1, +2, +1, +1 and none.
    #[test]
    fn gun_tuning_and_long_barrels_follow_the_design() {
        let row = |tech: Tech| {
            let def = tech.def();
            (def.name, def.cost, def.frames, def.requires, def.requires_structures)
        };
        assert_eq!(
            [
                Tech::GunTuningL1,
                Tech::GunTuningL2,
                Tech::GunTuningL3,
                Tech::LongBarrels
            ]
            .map(row),
            [
                ("Gun Tuning Level 1", 100, 1920, None, &[][..]),
                (
                    "Gun Tuning Level 2",
                    175,
                    2400,
                    Some(Tech::GunTuningL1),
                    &[ObjectKind::Junkyard][..]
                ),
                (
                    "Gun Tuning Level 3",
                    250,
                    2880,
                    Some(Tech::GunTuningL2),
                    &[ObjectKind::GreasePit][..]
                ),
                ("Long Barrels", 150, 1920, None, &[][..]),
            ]
        );
        assert_eq!(
            ResearchLine::GunTuning.techs(),
            [Tech::GunTuningL1, Tech::GunTuningL2, Tech::GunTuningL3]
        );
        assert_eq!(Tech::LongBarrels.def().line, None);
        assert!(Tech::LongBarrels.def().requires_structures.is_empty());
        assert_eq!(
            Tech::LongBarrels.def().effects,
            [Effect::Range {
                kinds: &[ObjectKind::Gunner],
                gu: 1.0
            }]
        );
        let amount = |kind: ObjectKind| {
            let attack = kind.def().unit.as_ref()?.attack.as_ref()?;
            attack.upgrade.map(|u| (u.line, u.per_level))
        };
        let tuning = |per_level: f32| Some((ResearchLine::GunTuning, per_level));
        assert_eq!(amount(ObjectKind::Militant), tuning(1.0));
        assert_eq!(amount(ObjectKind::Gunner), tuning(3.0));
        assert_eq!(amount(ObjectKind::Seeker), tuning(1.0));
        assert_eq!(amount(ObjectKind::Sparrow), tuning(1.0));
        assert_eq!(amount(ObjectKind::HandOfHeaven), None);
        assert_eq!(amount(ObjectKind::Recruit), None);
    }

    /// `factions/cults/structures/grease_pit.md > Costs` and `factions/cults/structures/grease_pit.md > Level
    /// requirements`: each line's three levels for 100, 175 and 250 Space Crystals in 1920, 2400 and 2880 frames, each
    /// behind the one before; Aircraft Plating's Levels 2 and 3 also behind a Scrap Hangar. Its units' amounts
    /// (`factions/cults/units/{seeker,hand_of_heaven,prayer_mobile,bastion,sparrow,pilgrim}.md`, Upgrades per level): +1 / +1 for the Seeker, the Hand of Heaven, the
    /// Prayer-mobile and the Sparrow, +1 / +2 for the Bastion and the Pilgrim.
    #[test]
    fn welded_armor_and_aircraft_plating_follow_the_design() {
        let row = |tech: Tech| {
            let def = tech.def();
            (
                def.name,
                def.line,
                def.level,
                def.cost,
                def.frames,
                def.requires,
                def.requires_structures,
            )
        };
        let welded = Some(ResearchLine::WeldedArmor);
        let plating = Some(ResearchLine::AircraftPlating);
        let hangar = &[ObjectKind::ScrapHangar][..];
        assert_eq!(
            [
                Tech::WeldedArmorL1,
                Tech::WeldedArmorL2,
                Tech::WeldedArmorL3,
                Tech::AircraftPlatingL1,
                Tech::AircraftPlatingL2,
                Tech::AircraftPlatingL3,
            ]
            .map(row),
            [
                ("Welded Armor Level 1", welded, 1, 100, 1920, None, &[][..]),
                (
                    "Welded Armor Level 2",
                    welded,
                    2,
                    175,
                    2400,
                    Some(Tech::WeldedArmorL1),
                    &[][..]
                ),
                (
                    "Welded Armor Level 3",
                    welded,
                    3,
                    250,
                    2880,
                    Some(Tech::WeldedArmorL2),
                    &[][..]
                ),
                ("Aircraft Plating Level 1", plating, 1, 100, 1920, None, &[][..]),
                (
                    "Aircraft Plating Level 2",
                    plating,
                    2,
                    175,
                    2400,
                    Some(Tech::AircraftPlatingL1),
                    hangar
                ),
                (
                    "Aircraft Plating Level 3",
                    plating,
                    3,
                    250,
                    2880,
                    Some(Tech::AircraftPlatingL2),
                    hangar
                ),
            ]
        );
        assert_eq!(
            ResearchLine::WeldedArmor.techs(),
            [Tech::WeldedArmorL1, Tech::WeldedArmorL2, Tech::WeldedArmorL3]
        );
        assert_eq!(
            ResearchLine::AircraftPlating.techs(),
            [
                Tech::AircraftPlatingL1,
                Tech::AircraftPlatingL2,
                Tech::AircraftPlatingL3
            ]
        );
        let amount = |kind: ObjectKind| kind.def().armor_upgrade.map(|u| (u.line, u.per_level.point));
        let welded = |point: f32| Some((ResearchLine::WeldedArmor, point));
        let plating = |point: f32| Some((ResearchLine::AircraftPlating, point));
        assert_eq!(amount(ObjectKind::Seeker), welded(1.0));
        assert_eq!(amount(ObjectKind::HandOfHeaven), welded(1.0));
        assert_eq!(amount(ObjectKind::PrayerMobile), welded(1.0));
        assert_eq!(amount(ObjectKind::Bastion), welded(1.0));
        assert_eq!(amount(ObjectKind::Sparrow), plating(1.0));
        assert_eq!(amount(ObjectKind::Pilgrim), plating(1.0));
        assert_eq!(amount(ObjectKind::Recruit), None);
        assert_eq!(amount(ObjectKind::Militant), None);
    }
}
