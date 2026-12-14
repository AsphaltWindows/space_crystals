//! The Cults' research, data only, which the shared table holds (`defs/research.rs`, `Ruleset::techs`): the Temple's
//! four technologies, two levels of each of its two lines (`factions/cults/structures/temple.md > Research (first
//! set)`), whose levels the Augmentations' amounts follow (`augmentation::Levels::of`), and the Gunworks' three levels
//! of Gun Tuning and its Long Barrels (`factions/cults/structures/gunworks.md > Research`), whose levels the guns'
//! damage follows (`WeaponUpgrade`). Each structure offers its own (`StructureDef::research`).

use crate::defs::{Effect, ObjectKind, ResearchLine, Tech, TechDef};

/// Enhanced Constitution Level 1: `factions/cults/structures/temple.md > Research (first set)`, and `factions/cults/structures/temple.md > Placeholder
/// stats`.
pub(crate) const ENHANCED_CONSTITUTION_L1: TechDef = TechDef {
    name: "Enhanced Constitution Level 1",
    line: Some(ResearchLine::EnhancedConstitution),
    level: 1,
    cost: 100,
    supplies: 0,
    frames: 960,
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
    frames: 1440,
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
    frames: 960,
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
    frames: 1440,
    requires: Some(Tech::ImprovedMetabolismL1),
    requires_structures: &[ObjectKind::Cathedral],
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
        frames,
        requires,
        requires_structures,
        requires_tunnel_tier: 0,
        effects: &[],
    }
}

/// Gun Tuning Level 1: `factions/cults/structures/gunworks.md > Gun Tuning`.
pub(crate) const GUN_TUNING_L1: TechDef = gun_tuning("Gun Tuning Level 1", 1, 100, 960, None, &[]);

/// Gun Tuning Level 2; it also needs a Junkyard.
pub(crate) const GUN_TUNING_L2: TechDef = gun_tuning(
    "Gun Tuning Level 2",
    2,
    175,
    1200,
    Some(Tech::GunTuningL1),
    &[ObjectKind::Junkyard],
);

/// Gun Tuning Level 3; it also needs a Grease Pit.
pub(crate) const GUN_TUNING_L3: TechDef = gun_tuning(
    "Gun Tuning Level 3",
    3,
    250,
    1440,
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
    frames: 960,
    requires: None,
    requires_structures: &[],
    requires_tunnel_tier: 0,
    effects: &[Effect::Range {
        kinds: &[ObjectKind::Gunner],
        gu: 1.0, // factions/cults/units/gunner.md > AttackAttributes
    }],
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::augmentation::{Augmentation, Level};

    /// `factions/cults/structures/temple.md > Research (first set)` and `factions/cults/structures/temple.md > Placeholder stats`: the four technologies,
    /// each line's Level 1 for 100 Space Crystals and 960 frames, and its Level 2, behind its Level 1 and a Cathedral,
    /// for 150 and 1440. Each is its line's level, and its line has it at that level.
    #[test]
    fn the_technologies_follow_the_design() {
        let row = |tech: Tech| {
            let def = tech.def();
            (def.name, def.cost, def.frames, def.requires, def.requires_structures)
        };
        let cathedral: &[ObjectKind] = &[ObjectKind::Cathedral];
        assert_eq!(
            [
                Tech::EnhancedConstitutionL1,
                Tech::EnhancedConstitutionL2,
                Tech::ImprovedMetabolismL1,
                Tech::ImprovedMetabolismL2
            ]
            .map(row),
            [
                ("Enhanced Constitution Level 1", 100, 960, None, &[][..]),
                (
                    "Enhanced Constitution Level 2",
                    150,
                    1440,
                    Some(Tech::EnhancedConstitutionL1),
                    cathedral
                ),
                ("Improved Metabolism Level 1", 100, 960, None, &[][..]),
                (
                    "Improved Metabolism Level 2",
                    150,
                    1440,
                    Some(Tech::ImprovedMetabolismL1),
                    cathedral
                ),
            ]
        );
        for line in [ResearchLine::EnhancedConstitution, ResearchLine::ImprovedMetabolism] {
            let &[l1, l2] = line.techs() else {
                panic!("{line:?}: two levels");
            };
            assert_eq!(
                (l1.def().line, Level::of_number(l1.def().level)),
                (Some(line), Level::L1)
            );
            assert_eq!(
                (l2.def().line, Level::of_number(l2.def().level)),
                (Some(line), Level::L2)
            );
            assert_eq!((l1.def().supplies, l2.def().supplies), (0, 0), "no Supplies");
            assert_eq!(l2.def().requires, Some(l1), "each requires the previous level");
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
                ("Gun Tuning Level 1", 100, 960, None, &[][..]),
                (
                    "Gun Tuning Level 2",
                    175,
                    1200,
                    Some(Tech::GunTuningL1),
                    &[ObjectKind::Junkyard][..]
                ),
                (
                    "Gun Tuning Level 3",
                    250,
                    1440,
                    Some(Tech::GunTuningL2),
                    &[ObjectKind::GreasePit][..]
                ),
                ("Long Barrels", 150, 960, None, &[][..]),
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
        assert_eq!(amount(ObjectKind::Gunner), tuning(2.0));
        assert_eq!(amount(ObjectKind::Seeker), tuning(1.0));
        assert_eq!(amount(ObjectKind::Sparrow), tuning(1.0));
        assert_eq!(amount(ObjectKind::HandOfHeaven), None);
        assert_eq!(amount(ObjectKind::Recruit), None);
    }
}
