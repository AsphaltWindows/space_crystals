//! Research for every faction (`core/tech_and_research.md > Research`): the technologies ([`Tech`]), the level lines
//! some of them form ([`ResearchLine`]) and each one's numbers ([`TechDef`]), data only. Every faction's technologies
//! are one list and one table (`Ruleset::techs`); each faction's numbers are in its own module
//! (`defs/cults/research.rs`). A structure type offers some (`StructureDef::research`), a player holds the completed
//! ones (`Player::techs`), and what they change follows them where it is read (`augmentation::Levels::of`).

use serde::{Deserialize, Serialize};

use crate::augmentation::Augmentation;
use crate::defs::ObjectKind;
use crate::defs::cults::research as cults;
use crate::hash::{StateHash, StateHasher};

/// A technology (`core/tech_and_research.md > Research`). Its numbers are its [`TechDef`] ([`Tech::def`]). In files by
/// its name, hashed by its place in the list, so the list is append-only: a new technology goes at its end, and none
/// moves or leaves (`saved_names_and_hashes_stay`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Tech {
    EnhancedConstitutionL1,
    EnhancedConstitutionL2,
    ImprovedMetabolismL1,
    ImprovedMetabolismL2,
}

impl Tech {
    /// Every technology, in declaration order.
    pub const ALL: [Tech; 4] = [
        Tech::EnhancedConstitutionL1,
        Tech::EnhancedConstitutionL2,
        Tech::ImprovedMetabolismL1,
        Tech::ImprovedMetabolismL2,
    ];

    /// Its numbers, in the current rules (`crate::ruleset::rules`).
    #[inline]
    pub fn def(self) -> &'static TechDef {
        &crate::ruleset::rules().techs[self]
    }

    /// The technologies of its line, its first level first, or itself alone for a one-off technology: those a
    /// research key steps through (`factions/cults/structures/temple.md > Placeholder stats`).
    pub fn line_techs(self) -> &'static [Tech] {
        match self.def().line {
            Some(line) => line.techs(),
            None => std::slice::from_ref(&EVERY[self as usize]),
        }
    }
}

/// [`Tech::ALL`] in a static, which a one-off's [`Tech::line_techs`] borrows from.
static EVERY: [Tech; Tech::ALL.len()] = Tech::ALL;

impl crate::ruleset::Key for Tech {
    const ALL: &'static [Tech] = &Tech::ALL;

    #[inline]
    fn index(self) -> usize {
        self as usize
    }
}

/// Every technology's numbers, by technology (`Ruleset::techs`).
pub type Techs = crate::ruleset::Table<Tech, TechDef, 4>;

/// The built-in technologies' numbers, in [`Tech::ALL`]'s order, from each faction's module.
pub const TECHS: Techs = Techs::from_static(&[
    cults::ENHANCED_CONSTITUTION_L1,
    cults::ENHANCED_CONSTITUTION_L2,
    cults::IMPROVED_METABOLISM_L1,
    cults::IMPROVED_METABOLISM_L2,
]);

impl StateHash for Tech {
    fn hash(&self, h: &mut StateHasher) {
        // Fieldless enum: the discriminant is the declaration index.
        (*self as u32).hash(h);
    }
}

/// A research line (`core/tech_and_research.md > Research > Shared Rules` 5): a chain of technologies, each a level
/// requiring the previous one. The Cults' two each raise an Augmentation's amounts
/// (`factions/cults/structures/temple.md > Research (first set)`; `factions/cults/augmentation.md > Augmentation
/// Effects`, a row of the table).
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ResearchLine {
    EnhancedConstitution,
    ImprovedMetabolism,
}

impl ResearchLine {
    /// Every line, in declaration order.
    pub const ALL: [ResearchLine; 2] = [ResearchLine::EnhancedConstitution, ResearchLine::ImprovedMetabolism];

    /// Its technologies, Level 1 first: the one at index `i` is its level `i + 1` (`TechDef::level`, which
    /// `Ruleset::check` holds to this).
    pub fn techs(self) -> &'static [Tech] {
        match self {
            ResearchLine::EnhancedConstitution => &[Tech::EnhancedConstitutionL1, Tech::EnhancedConstitutionL2],
            ResearchLine::ImprovedMetabolism => &[Tech::ImprovedMetabolismL1, Tech::ImprovedMetabolismL2],
        }
    }

    /// Whether a unit with `augmentation` has the line's Augmentation: the units whose amounts a level of it changes
    /// (`factions/cults/augmentation.md > Research applies to everyone`).
    pub fn improves(self, augmentation: Augmentation) -> bool {
        match self {
            ResearchLine::EnhancedConstitution => augmentation.constitution,
            ResearchLine::ImprovedMetabolism => augmentation.metabolism,
        }
    }

    /// Its name, its Augmentation's.
    pub fn name(self) -> &'static str {
        match self {
            ResearchLine::EnhancedConstitution => "Enhanced Constitution",
            ResearchLine::ImprovedMetabolism => "Improved Metabolism",
        }
    }
}

/// A technology's numbers (`core/tech_and_research.md > Research > Shared Rules` 2; a row of its faction's table).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TechDef {
    /// Its name, as the table has it.
    #[serde(deserialize_with = "crate::defs::leak::str")]
    pub name: crate::defs::StaticStr,
    /// The line it is a level of; `None` for a one-off technology, of no line.
    pub line: Option<ResearchLine>,
    /// The level of its line it gives once completed, from 1, its place in `ResearchLine::techs`; 0 for a one-off.
    pub level: u8,
    /// Space Crystals, deducted when the technology is queued (`core/tech_and_research.md > Research > Shared Rules`),
    /// refunded in full by a cancel or the structure's destruction.
    pub cost: u32,
    /// Supplies, paid and refunded with its Space Crystals; 0 for none.
    pub supplies: u32,
    /// Its research time in frames: at full speed, or with one Recruit inside for the Cults
    /// (`core/tech_and_research.md > Faction Exceptions > Cults — research is staffed by Recruits`).
    pub frames: u32,
    /// The technology it requires, the previous level of its line (`core/tech_and_research.md > Research > Shared
    /// Rules`), which must have completed before it can be queued (`core/tech_and_research.md > Tech Prerequisites >
    /// Research Prerequisites`). `None` for a Level 1 and a one-off.
    pub requires: Option<Tech>,
    /// The structure types its player must own when it is queued, each at least once (`core/tech_and_research.md > Tech
    /// Prerequisites > Research Prerequisites`; `crate::tech`'s counting rule).
    /// Empty for none.
    #[serde(deserialize_with = "crate::defs::leak::slice")]
    pub requires_structures: &'static [ObjectKind],
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Saves name a technology and the state hash takes its place in the list, so the Cults' four keep their names and
    /// their places 0 to 3, whatever technologies come after them.
    #[test]
    fn saved_names_and_hashes_stay() {
        let cults = [
            (Tech::EnhancedConstitutionL1, 0, "\"EnhancedConstitutionL1\""),
            (Tech::EnhancedConstitutionL2, 1, "\"EnhancedConstitutionL2\""),
            (Tech::ImprovedMetabolismL1, 2, "\"ImprovedMetabolismL1\""),
            (Tech::ImprovedMetabolismL2, 3, "\"ImprovedMetabolismL2\""),
        ];
        for (tech, index, name) in cults {
            assert_eq!(tech as u32, index, "{tech:?}");
            assert_eq!(Tech::ALL[index as usize], tech);
            assert_eq!(serde_json::to_string(&tech).unwrap(), name);
            assert_eq!(serde_json::from_str::<Tech>(name).unwrap(), tech);
        }
        for (i, tech) in Tech::ALL.into_iter().enumerate() {
            assert_eq!(tech as usize, i, "Tech::ALL in declaration order");
        }
    }

    /// Each line's technologies are its levels in order, each requiring the one before it, and a technology's line
    /// lists it.
    #[test]
    fn lines_list_their_levels_in_order() {
        for line in ResearchLine::ALL {
            let mut previous = None;
            for (i, &tech) in line.techs().iter().enumerate() {
                let def = tech.def();
                assert_eq!((def.line, usize::from(def.level)), (Some(line), i + 1), "{tech:?}");
                assert_eq!(def.requires, previous, "{tech:?}");
                assert_eq!(tech.line_techs(), line.techs());
                previous = Some(tech);
            }
        }
        for tech in Tech::ALL {
            match tech.def().line {
                Some(line) => assert!(line.techs().contains(&tech), "{tech:?}"),
                None => assert_eq!(tech.line_techs(), [tech]),
            }
        }
    }
}
