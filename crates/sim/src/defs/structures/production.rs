//! The production capability of structure types (`StructureDef::production`): what a producing structure makes
//! ([`ProductionDef`], its [`Recipe`]s and an Altar's [`AugmentRecipe`]s), a Recruitment Hall's recruiting
//! ([`RecruitmentDef`]), and how a structure releases units ([`ExitRule`]).

use serde::{Deserialize, Serialize};

use crate::augmentation::AugmentOrder;
use crate::defs::ObjectKind;
use crate::economy::Price;
use crate::sides::SideLetter;

/// A producing structure's recipes and its exits (`factions/gdo/structures/barracks.md > Produces`,
/// `core/entities.md > Structure Type > Exit Doorway`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProductionDef {
    /// Where its units come into the game and which way they leave: by the doorway in the middle of an exit side,
    /// or from an energy doorway at the centre through its open sides, the sides as its SymmetryType letters them
    /// (`crate::sides::sides` says where each faces once the building is placed; `crate::production::exit`).
    pub exits: ExitRule,
    /// What it can produce, in the order of the design's list.
    #[serde(deserialize_with = "crate::defs::leak::slice")]
    pub recipes: &'static [Recipe],
    /// A Recruitment Hall's automatic production (`factions/cults/structures/recruitment_hall.md`;
    /// `crate::recruitment`): it trains nothing on command, and produces its first recipe's unit by itself, for free,
    /// while the units of its lineage use less than its capacity. `None` for a producer that trains what it is told.
    /// Optional in files.
    #[serde(default)]
    pub recruitment: Option<RecruitmentDef>,
    /// The augmentation orders it takes of the units inside, the Altar's (`factions/cults/augmentation.md >
    /// Altar > Augmentation Orders`; `QueueEntry::Augment`), in the order of the design's list. Empty for every other
    /// producer. Optional in files.
    #[serde(default, deserialize_with = "crate::defs::leak::slice")]
    pub augment: &'static [AugmentRecipe],
    /// The RallyPoint it starts with, straight out from its exit side's middle (`crate::production::default_rally`;
    /// `core/entities.md > Entrance and exit > Exit Doorway` point 7). Only a type with one exit side
    /// (`ExitRule::Side`) has one (`defs_are_consistent`). `None` for every other producer. Optional in files.
    #[serde(default)]
    pub default_rally: Option<u32>,
    /// Whether a rally point on an own carrier sends each unit it completes straight aboard, from any distance,
    /// when the carrier lets it in, takes units in now and has room for it; otherwise the unit comes out with the
    /// usual rally (`factions/colonists/units/carrier.md > Rally into the Carrier`;
    /// `Sim::release_aboard`). Only the Star Portal's is true. Optional in files.
    #[serde(default)]
    pub rally_aboard: bool,
}

impl ProductionDef {
    /// The recipe for a unit of `kind`, if the type produces it.
    pub fn recipe(&self, kind: ObjectKind) -> Option<&'static Recipe> {
        self.recipes.iter().find(|recipe| recipe.kind == kind)
    }

    /// The recipe for an `order`, if the type takes it.
    pub fn augment_recipe(&self, order: AugmentOrder) -> Option<&'static AugmentRecipe> {
        self.augment.iter().find(|recipe| recipe.order == order)
    }
}

/// How a Recruitment Hall recruits (`factions/cults/structures/recruitment_hall.md`; `crate::recruitment`): the size of
/// the area it claims tiles in and its capacity at full effectiveness. What it recruits, in how many frames at full
/// effectiveness and at what cost, is its `ProductionDef`'s recipe.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecruitmentDef {
    /// The side of its Recruitment Area, in tiles, centred on its footprint
    /// (`factions/cults/structures/recruitment_hall.md > RecruitmentArea`).
    pub area: u32,
    /// Its LocalUnitControlCapacity at 100% effectiveness (`factions/cults/structures/recruitment_hall.md >
    /// BaseUnitControlCapacity - 20`).
    pub capacity: u32,
}

impl RecruitmentDef {
    /// The total number of tiles in the Recruitment Area (`factions/cults/structures/recruitment_hall.md >
    /// Effectiveness`): the area's side squared, off-map tiles included, which count as non-Recruitable.
    pub fn tiles(&self) -> u32 {
        self.area.saturating_mul(self.area)
    }
}

/// How a producing structure releases its units, and through which of its sides (`core/entities.md > Structure Type >
/// Exit Doorway`; `crate::production::exit`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExitRule {
    /// One exit side, the only one its SymmetryType letters so, with the exit doorway in its middle: the Barracks' B
    /// (`factions/gdo/structures/barracks.md`).
    Side(SideLetter),
    /// Several exit sides, every one its SymmetryType letters so, each with an exit doorway in its middle
    /// (`core/entities.md > Structure Type > Exit Doorway`): a unit leaves through the one facing its producer's rally
    /// point, the bottom one without a rally point, or the next free one clockwise from it while that one's doorway is
    /// occupied (`crate::production::Doorway::order`). No type has it now: **Placeholder (not in the design: the order
    /// of several exit sides, for a building that will have them)**.
    Sides(SideLetter),
    /// An energy doorway at the centre (`factions/colonists/structures/README.md > Portals > Portal Exits (energy
    /// doorway)`): a unit materializes at the centre and leaves in any direction that passes out through a side
    /// lettered with one of these, the open sides. The portals' A sides; the Heavy and Star Portals' are not set yet.
    Centre(#[serde(deserialize_with = "crate::defs::leak::slice")] &'static [SideLetter]),
    /// Into its owner's Tunnel Network (`factions/syndicate/structures/README.md > Rally Point Behavior`;
    /// `crate::network`): the unit never appears at the building, which is underground and has no doorway
    /// (`core/entities.md > Exit Doorway`). It stays in the network, or comes out of the parent Tunnel's exit path for
    /// a rally point on the surface. The Hideout's.
    Network,
    /// One door, which is the building's entrance too: the Garrison's B (`factions/cults/structures/garrison.md`), its
    /// doorway in the middle as [`ExitRule::Side`] has. Everyone it lets out leaves at once
    /// (`factions/cults/structures/garrison.md > Placeholder stats > Leaving`; `Sim::step_holding`). Only for a
    /// building that holds units and produces none (`defs_are_consistent`).
    AtOnce(SideLetter),
    /// A runway (`crate::production::exit::Runway`): its aircraft use no doorway (`core/entities.md > Exit Doorway`).
    /// Each appears over the `from` end, facing `toward`, the end opposite, and takes off along the runway toward it,
    /// the moment it is finished: it never waits (`Sim::step_holding`). The Airstrip's, B to C
    /// (`factions/cults/structures/airstrip.md > Placeholder stats`). Only for a building that holds units, whose own
    /// exit lets its ejected and released units out on the ground, at the `toward` end (`defs_are_consistent`).
    Runway {
        from: SideLetter,
        toward: SideLetter,
        /// How many aircraft may be landed on it at a time (`systems/mechanics/aircraft_landing.md > Runway`:
        /// "Occupancy"; `landing::Spot::Runway`): while that many are, a finished aircraft waits inside at 100%, as
        /// behind a blocked exit (`Sim::take_off`). 0 for a runway that no aircraft lands on.
        occupancy: u32,
    },
    /// An Airfield's landing slots (`crate::landing`): its aircraft use no doorway (`core/entities.md > Structure
    /// Type > Exit Doorway`). Each appears landed on a free slot, facing its building's rally point if it has one, and
    /// takes off with the order the rally point gives, or stays landed (`systems/mechanics/aircraft_landing.md >
    /// Assigned base`; `Sim::release_onto_slot`), waiting inside while no slot is free.
    Pad,
}

/// One entry of a producer's `Produces` list, of a constructor's `Constructs` list, or of the Beacon's Warp In list:
/// the unit or building, its Space Crystals cost and its time.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recipe {
    pub kind: ObjectKind,
    /// Space Crystals, paid when the unit is queued or the construction starts.
    pub cost: u32,
    /// The production or construction time at full power, or the WarpInTime, ticks.
    pub frames: u32,
    /// The types its player must own, each at least once, before the entry can be queued or started (`crate::tech`): a
    /// unit's `Unit Prerequisite` (`core/tech_and_research.md > Tech Prerequisites > Unit Prerequisites`), such as the
    /// Hideout's Guard's Optics Lab, or a constructor's "Requires" clause
    /// (`factions/gdo/structures/deployment_center.md > Constructs`). A building's own TechPrerequisite is its def's
    /// (`StructureDef::requires`), which holds wherever it is built. Empty for none.
    #[serde(deserialize_with = "crate::defs::leak::slice")]
    pub requires: &'static [ObjectKind],
    /// Supplies on top of the Space Crystals (`factions/gdo/overview.md > Supplies`): paid and refunded with them. 0
    /// for none. The GDO's units that cost Supplies and aren't in the game yet keep their recipes held
    /// (`crate::defs::PLANNED_RECIPES`).
    pub supplies: u32,
    /// Flux on top of the Space Crystals (`factions/colonists/overview.md > Flux`), such as the Psion's: paid and
    /// refunded with them, as `supplies` are, when the unit is queued and cancelled (`QueueEntry::flux`), a Warp In
    /// started and cancelled (`Transform::paid`) or a stage upgrade ordered and cancelled (`StageUpgrade::paid`). A
    /// constructor's Constructs list and a deploy don't read it, so a recipe of theirs sets none (`defs::tests`). 0 for
    /// none; optional in files (0).
    #[serde(default)]
    pub flux: u32,
    /// Alloys on top of the Space Crystals (`factions/colonists/overview.md > ColonistResources > Alloys`), such as
    /// the Warden's: paid and refunded with them, as `flux` is (`QueueEntry::alloys`), and read where `flux` is. 0
    /// for none; optional in files (0).
    #[serde(default)]
    pub alloys: u32,
    /// Essence on top of the Space Crystals (`factions/colonists/overview.md > Essence`), such as the Shield
    /// Battery's: paid and refunded with them, as `alloys` are (`QueueEntry::essence`), and read where `flux` is. 0
    /// for none; optional in files (0).
    #[serde(default)]
    pub essence: u32,
}

impl Recipe {
    /// What it costs in every bank: its Space Crystals, Supplies, Flux, Alloys and Essence, paid together.
    pub const fn price(&self) -> Price {
        Price {
            crystals: self.cost,
            supplies: self.supplies,
            flux: self.flux,
            alloys: self.alloys,
            essence: self.essence,
            recruits: 0,
        }
    }
}

/// One of the orders an Altar takes (`ProductionDef::augment`; `factions/cults/augmentation.md > Altar > Augmentation
/// Orders`): the cost and time per order type.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AugmentRecipe {
    pub order: AugmentOrder,
    /// Space Crystals, paid when the order is queued.
    pub cost: u32,
    /// The time it takes, ticks.
    pub frames: u32,
}
