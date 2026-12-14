//! The Cults' research (`factions/cults/structures/temple.md > Research (first set)`): the numbers of their four
//! technologies, two levels of each of their two lines, data only, which the shared table holds
//! (`defs/research.rs`, `Ruleset::techs`). The Temple offers them (`StructureDef::research`), and the Augmentations'
//! amounts follow them (`augmentation::Levels::of`).

use crate::defs::{ObjectKind, ResearchLine, Tech, TechDef};

/// Enhanced Constitution Level 1: `factions/cults/structures/temple.md > Research (first set)`, and `> Placeholder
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

/// Enhanced Constitution Level 2: `factions/cults/structures/temple.md > Research (first set)`, and `> Placeholder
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

/// Improved Metabolism Level 1: `factions/cults/structures/temple.md > Research (first set)`, and `> Placeholder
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

/// Improved Metabolism Level 2: `factions/cults/structures/temple.md > Research (first set)`, and `> Placeholder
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::augmentation::{Augmentation, Level};

    /// `factions/cults/structures/temple.md > Research (first set)` and `> Placeholder stats`: the four technologies,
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
}
