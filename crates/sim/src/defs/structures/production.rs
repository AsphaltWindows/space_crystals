//! The production capability of structure types (`StructureDef::production`): what a producing structure makes
//! ([`ProductionDef`], its [`Recipe`]s and an Altar's [`AugmentRecipe`]s), a Recruitment Hall's recruiting
//! ([`RecruitmentDef`]), and how a structure releases units ([`ExitRule`]). Moved out of `defs/structures.rs` whole
//! (slice M5-N3, plan decision T28), unchanged.

use serde::{Deserialize, Serialize};

use crate::augmentation::AugmentOrder;
use crate::defs::ObjectKind;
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
    /// A Recruitment Hall's automatic production (`factions/cults/structures/recruitment_hall.md`; plan decision T57,
    /// slice M5-C; `crate::recruitment`): it trains nothing on command, and produces its first recipe's unit by
    /// itself, for free, while the units of its lineage use less than its capacity. `None` for a producer that trains
    /// what it is told. Optional in files.
    #[serde(default)]
    pub recruitment: Option<RecruitmentDef>,
    /// (M5-N1b) The augmentation orders it takes of the units inside, the Altar's (`factions/cults/augmentation.md >
    /// Altar > Augmentation Orders`; `QueueEntry::Augment`), in the order of the design's list. Empty for every other
    /// producer. Optional in files.
    #[serde(default, deserialize_with = "crate::defs::leak::slice")]
    pub augment: &'static [AugmentRecipe],
    /// (M5-S8) The RallyPoint it starts with, so many grid units straight out from the middle of its exit side, where
    /// it lies once placed (`crate::production::default_rally`): `core/entities.md > Entrance and exit > Exit
    /// Doorway` point 7, "Every building that releases **wheeled or tracked vehicles** through an exit side (today the
    /// Cults **Chop Shop** and the GDO **Factory**) therefore **starts with a RallyPoint 3 grid units straight out
    /// from the middle of its exit side** (placeholder distance)" (design changes 0446 and 0447, answering Q0175).
    /// Only a type with one exit side (`ExitRule::Side`) has one (`defs_are_consistent`). `None` for every other
    /// producer. Optional in files.
    #[serde(default)]
    pub default_rally: Option<u32>,
}

impl ProductionDef {
    /// The recipe for a unit of `kind`, if the type produces it.
    pub fn recipe(&self, kind: ObjectKind) -> Option<&'static Recipe> {
        self.recipes.iter().find(|recipe| recipe.kind == kind)
    }

    /// (M5-N1b) The recipe for an `order`, if the type takes it.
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
    /// (`factions/cults/structures/recruitment_hall.md > RecruitmentArea`: "A 10x10 grid unit area centered on the 4x4
    /// building").
    pub area: u32,
    /// Its LocalUnitControlCapacity at 100% effectiveness (`factions/cults/structures/recruitment_hall.md >
    /// BaseUnitControlCapacity - 20`).
    pub capacity: u32,
}

impl RecruitmentDef {
    /// "The total number of tiles in Recruitment Area" (`factions/cults/structures/recruitment_hall.md >
    /// Effectiveness`): the area's side squared, "**off-map tiles included**" (design change 0387: "Effectiveness
    /// still divides by the full 100, so off-map tiles count as non-Recruitable").
    pub fn tiles(&self) -> u32 {
        self.area.saturating_mul(self.area)
    }
}

/// How a producing structure releases its units, and through which of its sides (plan decision T19;
/// `core/entities.md > Structure Type > Exit Doorway`; `crate::production::exit`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExitRule {
    /// One exit side, the only one its SymmetryType letters so, with the exit doorway in its middle (design change
    /// 0080): the Barracks' B ("Units exit from one of the short sides (B side ...)",
    /// `factions/gdo/structures/barracks.md`).
    Side(SideLetter),
    /// Several exit sides, every one its SymmetryType letters so, each with an exit doorway in its middle
    /// (`core/entities.md > Structure Type > Exit Doorway`: "Buildings with several exit-eligible sides choose the side
    /// by their own rules; a side whose doorway is occupied counts as blocked, and the building pauses only when every
    /// eligible doorway is occupied"): a unit leaves through the one facing its producer's rally point, the bottom one
    /// without a rally point, or the next free one clockwise from it while that one's doorway is occupied
    /// (`crate::production::Doorway::order`; slice M5-C's rule for the Recruitment Hall's four A sides, which design
    /// change 0342 replaced with one exit side, B). No type has it now: **Placeholder (not in the design: the order of
    /// several exit sides, for a building that will have them)**.
    Sides(SideLetter),
    /// An energy doorway at the centre (design change 0145, `factions/colonists/structures/README.md > Portals > Portal
    /// Exits (energy doorway)`: "Portals don't use exit sides"): a unit materializes at the centre and leaves in any
    /// direction that passes out through a side lettered with one of these, the **open** sides. The portals' A sides;
    /// the Heavy and Star Portals' are TBD.
    Centre(#[serde(deserialize_with = "crate::defs::leak::slice")] &'static [SideLetter]),
    /// Into its owner's Tunnel Network (`factions/syndicate/structures/README.md > Rally Point Behavior`, plan
    /// decision T35; `crate::network`): the unit never appears at the building, which is underground and has no doorway
    /// (`core/entities.md > Exit Doorway`: "units released underground (e.g. Syndicate Tunnels) are not covered by
    /// this rule"). It stays in the network, or comes out of the parent Tunnel's exit path for a rally point on the
    /// surface. The Hideout's.
    Network,
    /// (M5-N2) One door, the only side its SymmetryType letters so, with its doorway in its middle as
    /// [`ExitRule::Side`] has, which is the building's entrance too: the Garrison's B
    /// (`factions/cults/structures/garrison.md`: "SymmetryType AAAB, **the door on side B** (one door, entrance and
    /// exit"). Everyone it lets out leaves **at once** (`factions/cults/structures/garrison.md > Placeholder stats >
    /// Leaving`: "units leave **through the
    /// door**; on **Eject All** they all come out **at once**, ignoring collision with each other until they are clear
    /// of the footprint"; `Sim::step_holding`). Only for a building that holds units and produces none
    /// (`defs_are_consistent`).
    AtOnce(SideLetter),
    /// (M5-N7) A runway (plan decision T71; `crate::production::exit::Runway`): its aircraft use no doorway
    /// (`core/entities.md > Exit Doorway`: "Aircraft and units released underground ... are not covered by this
    /// rule"). Each appears over the `from` end, facing `toward`, the end opposite, and takes off along the runway
    /// toward it, the moment it is finished: it never waits (`Sim::step_holding`). The Airstrip's, B to C
    /// (`factions/cults/structures/airstrip.md > Placeholder stats`: "a finished aircraft is placed **directly on the
    /// runway** and takes off along it toward C"). Only for a building that holds units, whose own exit lets its
    /// ejected and released units out on the ground, at the `toward` end (`defs_are_consistent`).
    Runway {
        from: SideLetter,
        toward: SideLetter,
        /// How many aircraft may be landed on it at a time (`systems/mechanics/aircraft_landing.md > Runway`:
        /// "Occupancy"; `landing::Spot::Runway`): while that many are, a finished aircraft waits inside at 100%, as
        /// behind a blocked exit (`Sim::take_off`). 0 for a runway that no aircraft lands on.
        occupancy: u32,
    },
    /// (M6-GH1) An Airfield's landing slots (plan decision T88; `crate::landing`): its aircraft use no doorway
    /// (`core/entities.md > Structure Type > Exit Doorway`: "Aircraft [...] are not covered by this rule"). (M6-GH2)
    /// Each appears landed on a free slot, facing its building's rally point if it has one, and takes off with the
    /// order the rally point gives, or stays landed (`systems/mechanics/aircraft_landing.md > Assigned base`:
    /// "**New aircraft** [...] appear **landed on a free slot**; they take off for the Airfield's rally point, and with
    /// no rally point they stay landed", design change 0428 point 2; `Sim::release_onto_slot`), waiting inside while no
    /// slot is free. It replaced slice M6-GH1's placeholder (D34), an appearance over the footprint's centre.
    Pad,
}

/// One entry of a producer's `Produces` list: "Peacekeeper: 50 Space Crystals, 80 frames (5 seconds)"; of a
/// constructor's `Constructs` list: "Generator: 100 Space Crystals, 240 frames (15 seconds)"; or of the Beacon's Warp
/// In list: "Egress Node | 75 Space Crystals | 320 frames (20 seconds)".
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recipe {
    pub kind: ObjectKind,
    /// Space Crystals, paid when the unit is queued or the construction starts.
    pub cost: u32,
    /// The production or construction time at full power, or the WarpInTime, ticks.
    pub frames: u32,
    /// The types its player must own, each at least once, before the entry can be queued or started (plan decision
    /// T37, slice M4-K; `crate::tech`): a unit's `Unit Prerequisite` (`core/tech_and_research.md > Tech Prerequisites >
    /// Unit Prerequisites`: "A unit type's production option may also declare a TechPrerequisite"), such as the
    /// Hideout's Guard's Optics Lab, or a constructor's "Requires" clause
    /// (`factions/gdo/structures/deployment_center.md > Constructs`). A building's own TechPrerequisite is its def's
    /// (`StructureDef::requires`), which holds wherever it is built. Empty for none.
    #[serde(deserialize_with = "crate::defs::leak::slice")]
    pub requires: &'static [ObjectKind],
    /// (M6-GK) Supplies, on top of the Space Crystals (`factions/gdo/overview.md > Supplies`, design changes 0435 and
    /// 0441: "Supply costs (first set)", "Paid with the Space Crystals at the moment of queueing (the order needs
    /// enough of both), and refunded with them on cancel"). 0 for none. The GDO's units that cost Supplies and aren't
    /// in the game yet keep their recipes held until their slices make them live (`crate::defs::PLANNED_RECIPES`);
    /// slice M6-GD built the second cost in the production gate, and the Field Engineer's 1 is charged, the
    /// GDO starting with 1 Supply (design change 0436).
    pub supplies: u32,
}

/// (M5-N1b) One of the orders an Altar takes (`ProductionDef::augment`; `factions/cults/augmentation.md > Altar >
/// Augmentation Orders`): "Cost and time per order type".
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AugmentRecipe {
    pub order: AugmentOrder,
    /// Space Crystals, paid when the order is queued ("Queuing an order immediately deducts its Space Crystals cost").
    pub cost: u32,
    /// The time it takes, ticks.
    pub frames: u32,
}
