//! The GDO — `factions/gdo/`: its own rules, and one module per unit (`units/`, `factions/gdo/units/*.md`) and per
//! structure (`structures/`, `factions/gdo/structures/*.md`, the economy buildings in `factions/gdo/economy.md`), and
//! the Twister's mine (`mine`, `factions/gdo/units/twister.md > Mines`). Every kind of the GDO's design is in the
//! registry, and the entries that make the ones no player makes yet are held ([`PLANNED_RECIPES`]).

pub(crate) mod mine;
pub(crate) mod structures;
pub(crate) mod units;

use crate::defs::{ObjectKind, Recipe};

crate::tuning::tunables! {
    /// The GDO's own rules (`crate::ruleset::Ruleset::factions`).
    GdoRules;

    /// `factions/gdo/overview.md > GDOResources > Unit Control`: the hard cap. A unit that would take the used Unit
    /// Control past it doesn't start production until there is room (`economy::army`).
    unit_control_cap: u32 = 200,

    /// The Radar Station's Scan's numbers (`defs/gdo/structures/radar_station.rs`), which `AreaAbility::def` reads: an
    /// area ability's, as the Cults' are theirs (`CultsRules::abilities`).
    scan: crate::defs::AbilityDef = structures::radar_station::SCAN,
}

/// The entries that make the GDO's kinds that no player makes yet, each with the kind that will make it, held out of
/// every list a player's command reads until the kind works: no `constructs`, `production`, `builds` or menu entry
/// goes live with the kinds. Each is its kind's module's `RECIPE`, its numbers the design's: the Deployment Center's
/// buildings, in its `Constructs` order (`factions/gdo/structures/deployment_center.md > Constructs`), each behind its
/// own TechPrerequisite (`StructureDef::requires`), except those already live; the Field Engineer's Bunker and First
/// Aid Tent; the Factory's Prospector behind Advanced Mechanics, each with its Unit Prerequisite and its Supplies
/// (`Recipe::supplies`). An entry that goes live moves into its maker's list.
pub const PLANNED_RECIPES: &[(ObjectKind, Recipe)] = &[
    (ObjectKind::FieldEngineer, structures::bunker::RECIPE),
    (ObjectKind::FieldEngineer, structures::first_aid_tent::RECIPE),
    (ObjectKind::Factory, units::prospector::RECIPE),
];

#[cfg(test)]
mod tests;
