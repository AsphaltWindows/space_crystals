//! The Cults — `factions/cults/`: its own rules, and one module per unit (`units/`, `factions/cults/units/*.md`) and
//! per structure (`structures/`: the buildings of `factions/cults/structures/*.md`, and the Altar of
//! `factions/cults/augmentation.md`).
//!
//! Every kind the design has is in the game's model with its numbers, each structure's site and TechPrerequisite, and
//! the pool buildings' capacities. A building joins the Recruits' builds, and its Construct menu entry becomes its
//! kind, once it works, and a unit is made once its building gives it a recipe. Each system adds its own field to
//! their defs: the Recruit's gathering and building, the Hall's production, the Armory's pool and training, and every
//! structure's site. A Cults unit's Unit Control cost is the Recruits consumed to make it
//! (`factions/cults/structures/recruitment_hall.md > Unit Control Tracking`), kept in `UnitDef::unit_control_cost`;
//! each point of it counts against the Hall its Recruit came from (`Object::lineage`). The faction's own rules: the
//! Recruits' two Construct menus ([`CONSTRUCT_MENU`]), which the client's panel reads, and its numbers in the ruleset
//! ([`CultsRules`]): the augmentation table, the technologies' and the area abilities'.

pub(crate) mod abilities;
pub(crate) mod augmentation;
pub(crate) mod research;
pub(crate) mod structures;
pub(crate) mod units;

#[cfg(test)]
mod tests;

use crate::defs::ObjectKind;

crate::tuning::tunables! {
    /// The Cults' own rules (`crate::ruleset::Ruleset::factions`).
    CultsRules;

    /// What one increment does and each Augmentation's increments by research level
    /// (`defs/cults/augmentation.rs`).
    augmentation: augmentation::AugmentationTable = augmentation::AUGMENTATION,

    /// Each technology's numbers (`defs/cults/research.rs`), which `Tech::def` reads.
    techs: research::Techs = research::TECHS,

    /// Each area ability's numbers (`defs/cults/abilities.rs`), which `AreaAbility::def` reads.
    abilities: abilities::Abilities = abilities::ABILITIES,
}

/// One of the Recruits' two build menus (`factions/cults/units/recruit.md > Recruit ObjectInterfaceState >
/// DefaultState commands`): BuildMenu[Basic], which Basic Construct (A) enters, and BuildMenu[Advanced], which
/// Advanced Construct (W) enters.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ConstructMenu {
    Basic,
    Advanced,
}

/// An entry of a Construct menu ([`CONSTRUCT_MENU`]): a building the Recruits build, or one not in the game yet, which
/// holds its slot.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ConstructEntry {
    /// A type the Recruits build (their `WorkerDef::builds`).
    Kind(ObjectKind),
    /// A building of `factions/cults/structures/README.md > Tech Tree Overview` that the Recruits don't build yet, by
    /// its name, its type's. It holds its slot, greyed. The building's entry turns into its `Kind` once the Recruits
    /// build
    /// it.
    Planned(&'static str),
}

impl ConstructEntry {
    /// Its name: its type's, or the design's.
    pub fn name(self) -> &'static str {
        match self {
            ConstructEntry::Kind(kind) => kind.def().name,
            ConstructEntry::Planned(name) => name,
        }
    }

    /// The type it builds, if the Recruits build it.
    pub fn kind(self) -> Option<ObjectKind> {
        match self {
            ConstructEntry::Kind(kind) => Some(kind),
            ConstructEntry::Planned(_) => None,
        }
    }
}

/// A slot of a Construct menu: the menu, the entry, and where the entry stands on the panel's grid of 3 rows of 4
/// (`systems/controls/interface.md > CommandPanel`): the Q W E R row is row 0, the A S D F row 1 and the
/// Z X C V row 2, each from column 0.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConstructSlot {
    pub menu: ConstructMenu,
    pub row: u8,
    pub column: u8,
    pub entry: ConstructEntry,
}

const fn slot(menu: ConstructMenu, row: u8, column: u8, entry: ConstructEntry) -> ConstructSlot {
    ConstructSlot {
        menu,
        row,
        column,
        entry,
    }
}

/// `factions/cults/units/recruit.md > Recruit ObjectInterfaceState > DefaultState commands`: the slots of the two
/// Construct menus, the one table of them (the client's menus read it). Every building keeps its key and is greyed
/// until its TechPrerequisite is met, so no hotkey ever moves. A building the Recruits don't build yet is a
/// [`ConstructEntry::Planned`]; none is now. Tests check it against the design's lines, and that it lists every type
/// the Recruits build, once.
pub const CONSTRUCT_MENU: &[ConstructSlot] = {
    use ConstructEntry::Kind;
    use ConstructMenu::{Advanced, Basic};
    &[
        slot(Basic, 0, 0, Kind(ObjectKind::RecruitmentHall)), // Q
        slot(Basic, 0, 1, Kind(ObjectKind::Storage)),         // W
        slot(Basic, 1, 0, Kind(ObjectKind::Armory)),          // A
        slot(Basic, 1, 1, Kind(ObjectKind::Gunworks)),        // S
        slot(Basic, 1, 2, Kind(ObjectKind::Garrison)),        // D
        slot(Basic, 2, 1, Kind(ObjectKind::Altar)),           // X
        slot(Advanced, 1, 0, Kind(ObjectKind::ChopShop)),     // A
        slot(Advanced, 1, 1, Kind(ObjectKind::MachineShop)),  // S
        slot(Advanced, 1, 2, Kind(ObjectKind::Airstrip)),     // D
        slot(Advanced, 1, 3, Kind(ObjectKind::ScrapHangar)),  // F
        slot(Advanced, 2, 1, Kind(ObjectKind::Temple)),       // X
        slot(Advanced, 2, 2, Kind(ObjectKind::Cathedral)),    // C
        slot(Advanced, 2, 3, Kind(ObjectKind::Shrine)),       // V
    ]
};
