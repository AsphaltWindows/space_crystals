//! The attributes of structure types (`core/entities.md > Structure Type`). The faction modules (`defs/gdo.rs`, …)
//! hold the structure types themselves.

use serde::{Deserialize, Serialize};

use crate::defs::{AreaAbility, Armor, AttackAttrs, ObjectKind, Resource, SupplyTowerDef, UnitBase};
use crate::sides::SideLetter;
use crate::units::Tick;

mod occupants;
mod production;
mod research;

pub use occupants::OccupantFire;
pub use production::{AugmentRecipe, ExitRule, ProductionDef, Recipe, RecruitmentDef};
pub use research::ResearchDef;

/// A structure type's own attributes; the attributes every object type has, armour included, are on its
/// `ObjectDef`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StructureDef {
    /// `core/entities.md > Structure Type > SymmetryType`.
    pub symmetry: SymmetryType,
    /// `BuildRadiusExtension`, grid units: how far the type grows its owner's build area around its footprint
    /// (`factions/gdo/structures/README.md > GDOBuildArea`). 0 for none.
    pub build_radius_extension: u32,
    /// `Power`: what the type adds to its owner's power, positive for a generator, negative for a consumer
    /// (`factions/gdo/economy.md`).
    pub power: i32,
    /// Whether the type seeds its owner's build area instead of having to reach it
    /// (`factions/gdo/structures/README.md > GDOBuildArea`; `placement::seeds_build_area`): the Deployment Center.
    pub seeds_build_area: bool,
    /// What the type produces from its queue, and through which side (`crate::production`): the Barracks' units,
    /// `None` for a structure that produces nothing.
    pub production: Option<ProductionDef>,
    /// How the type mines the Space Crystals patch it stands on (`crate::economy::mining`): the Extraction Plate's
    /// rates, `None` for every other structure.
    pub mining: Option<MiningDef>,
    /// The type of object a structure of the type is placed onto, exactly over it, sharing its tiles
    /// (`placement::onto`, `ObjectKind::may_overlap`): the Space Crystals Patch for the Extraction Plate
    /// (`factions/gdo/economy.md > ExtractionPlate`); `None` for the others.
    pub onto: Option<ObjectKind>,
    /// `Constructs`: the buildings the type constructs, one at a time (`crate::construction`), with their costs and
    /// times (`factions/gdo/structures/deployment_center.md > Constructs`, `factions/gdo/economy.md >
    /// ExtractionFacility > Constructs`). A type with any is a constructor (`Object::constructor`); empty for the
    /// others.
    #[serde(deserialize_with = "super::leak::slice")]
    pub constructs: &'static [Recipe],
    /// The Beacon's `Constructs List` (`factions/colonists/economy.md > Warp In > Constructs List`): the buildings a
    /// Beacon transforms into in place, with their costs and WarpInTimes; empty for every other type. Not
    /// [`StructureDef::constructs`], which makes its type a GDO-style constructor: a Warp In turns the Beacon itself
    /// into the building (`crate::transform`).
    #[serde(deserialize_with = "super::leak::slice")]
    pub warp_in: &'static [Recipe],
    /// Whether workers deliver their loads to the type, and where at it: `None` for a type that takes no loads
    /// (`factions/colonists/economy.md > Egress Node > Drop Off`; the Tunnel's `SymmetryType - ABCD` in
    /// `factions/syndicate/tunnels.md`; `crate::economy::gathering`, `crate::economy::drop_off`).
    pub drop_off: Option<DropOff>,
    /// Whether the type is an underground structure (`factions/syndicate/structures/README.md > Tunnel Expansions`):
    /// its footprint blocks no movement (`nav::BlockerKind::UndergroundExpansion`), and while it has an owner it is
    /// hidden from the other players (`vision::hidden_from`). The Syndicate's expansions: the Hideout so far.
    pub underground: bool,
    /// The Tunnel's tier table and its network's rules (`factions/syndicate/tunnels.md > Tunnel > Tiers`,
    /// `factions/syndicate/tunnels.md > Tunnel Network`): an object of a type with one carries its tier
    /// (`Object::tunnel`, `crate::tunnel`). `None` for every other type.
    pub tunnel: Option<TunnelDef>,
    /// How a worker builds the type on its site (`core/entities.md > Placement Validation > Worker-Built Structures`,
    /// `core/entities.md > ConstructionHP Rule`; `crate::construction::site`): what an order to build one costs, how
    /// long its construction takes, the HP it starts at, and where its builder goes as it completes. The units that
    /// build it list it in their unit's def (`UnitDef::builds`). `None` for a type no worker builds; the Drone's
    /// Beacon is a deployment instead (`UnitDef::deploy`). The Tunnel's (an Agent's) and the Cults' buildings (the
    /// Recruits').
    pub site: Option<SiteDef>,
    /// How a Tunnel builds the type in its Tunnel Area, as its one operation
    /// (`factions/syndicate/tunnel_menus.md > Tunnel ObjectInterfaceState > ExpandMenu`,
    /// `factions/syndicate/tunnels.md > Construction and Upgrade Rules`; `crate::construction::site`): its Tier
    /// Requirement, its cost and its build time, and the HP its site starts at. `None` for a type no Tunnel builds. The
    /// ExpandMenu lists the types in its order (`defs::EXPAND_MENU`).
    pub expansion: Option<ExpansionDef>,
    /// Its `TechPrerequisite` (`core/tech_and_research.md > Tech Prerequisites`): the structure types its player must
    /// own, each at least once, before one can be started, by whichever way it is built (a constructor's Construct, a
    /// Warp In, an expansion, a worker's Build; `crate::tech`). Empty for none.
    #[serde(deserialize_with = "super::leak::slice")]
    pub requires: &'static [ObjectKind],
    /// The type's attack, for a structure that attacks (`systems/combat.md > AttackAttributes`): the Laser Turret's
    /// (`factions/syndicate/structures/laser_turret.md`). It fires through the phases and the damage every attack
    /// shares (`crate::combat`), with no turn rate (it fires in any direction), no orders, and a target pick of its own
    /// (`combat::structures`). `None` for every other structure. Optional in files.
    #[serde(default)]
    pub attack: Option<AttackAttrs>,
    /// The type's pop-up form (`factions/syndicate/structures/laser_turret.md > Pop-up turret`): how long it takes to
    /// rise and to retract, how long it stays up with no target, and its armour while underground. Every object of a
    /// type with one is a pop-up, active only inside its Tunnel's area (`crate::popup`). `None` for every other
    /// structure. Optional in files.
    #[serde(default)]
    pub popup: Option<PopUpDef>,
    /// The technologies the type researches (`crate::defs::Tech`; `core/tech_and_research.md > Research`), on its
    /// production queue (`QueueEntry::Research`): the Temple's. `None` for every other structure. Optional in files.
    #[serde(default)]
    pub research: Option<ResearchDef>,
    /// The area abilities the type casts (`crate::defs::AreaAbility`, each with its numbers;
    /// `factions/cults/structures/shrine.md > Abilities`), each paid from its energy (`ObjectDef::energy`) by a
    /// `Command::Cast`: the Shrine's two, in the order of its keys. `None` for every other structure. Optional in
    /// files.
    #[serde(default, deserialize_with = "crate::defs::leak::option_slice")]
    pub abilities: Option<&'static [AreaAbility]>,
    /// The aircraft it supports, for an Airfield (`crate::aircraft`; `factions/gdo/structures/airfield.md > Aircraft
    /// Support`): a landing and reloading zone for the aircraft assigned to it. `None` for every other structure.
    pub airfield: Option<AirfieldDef>,
    /// Its service of its owner's Tunnel Network, for a Null Chamber (`network::services`): the units it buffs at a
    /// time, each one's turn, and the buff they leave the network with. `None` for every other structure.
    pub chamber: Option<ChamberDef>,
    /// Its service of its owner's Tunnel Network, for a Vault (`network::services`): the units it re-arms or recharges
    /// at a time. `None` for every other structure.
    pub vault: Option<VaultDef>,
    /// Its part in the supply loop, for a Supply Tower (`crate::supply_run`): the chopper it comes with and
    /// the spot choppers land on. `None` for every other structure.
    pub supply_tower: Option<SupplyTowerDef>,
    /// Its Healing area or its docked service (`crate::hp_restoration`; `systems/mechanics/hp_restoration.md >
    /// Archetype: Healing area`): the First Aid Tent's area, the Supply Tower's docked repair of its chopper. `None` for
    /// every other structure.
    pub heals: Option<HealDef>,
    /// Its upgrade in place to its next stage (`crate::stage_upgrade`; `factions/colonists/structures/README.md >
    /// Portal Upgrade Line`): the kind it becomes, its cost (Space Crystals and Supplies, paid when ordered), its frames
    /// and the types its player must own. `None` for every structure without one. Optional in files.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upgrade: Option<Recipe>,
}

/// A structure's Healing area, or its docked variant (`StructureDef::heals`, `crate::hp_restoration`;
/// `systems/mechanics/hp_restoration.md > Archetype: Healing area`).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HealDef {
    /// Who it heals.
    pub who: HealWho,
    /// How far from its centre a unit's centre may be, grid units, on the edge too. 0 for a docked service, which
    /// serves what is down on it.
    pub radius: f32,
    /// How fast it heals.
    pub rate: HealRate,
    /// Whether it is the docked variant (`hp_restoration::docked`), which serves the aircraft down on it, rather than
    /// an area (`hp_restoration::healing`).
    pub docked: bool,
}

/// Who a Healing area heals ([`HealDef::who`]), by the structure's owner.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HealWho {
    /// Its owner's and allies' units of an infantry base (`UnitBase::is_infantry`): the First Aid Tent's
    /// (`factions/gdo/structures/first_aid_tent.md > Placeholder stats`).
    OwnAndAlliedInfantry,
    /// The aircraft attached to it, while down on it (`supply_run::attached_to`): the Supply Tower's chopper
    /// (`factions/gdo/economy.md > SupplyTower > Landing and Attachment`).
    AttachedAircraft,
}

/// How fast a Healing area heals ([`HealDef::rate`]).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum HealRate {
    /// This many HP a second (`hp_restoration::regeneration::Rate::Flat`).
    PerSecond(f32),
    /// The repairers' rate, free (`hp_restoration::repair::terms`), at the structure's speed by its owner's Power.
    Repairers,
}

/// A Vault's service of the Tunnel Network (`StructureDef::vault`, `network::services`):
/// `factions/syndicate/structures/vault.md > Placeholder stats`. How fast a unit's tanks refill is each tank's
/// (`PoolDef::refill`); a Specter's re-arming joins it.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultDef {
    /// How many units it serves at a time.
    pub slots: u32,
}

/// A Null Chamber's service of the Tunnel Network (`StructureDef::chamber`, `network::services`):
/// `factions/syndicate/structures/null_chamber.md > Insight (the Null Chamber exit buff)` and `> Placeholder stats`.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChamberDef {
    /// How many units it buffs at a time.
    pub slots: u32,
    /// How long a unit's turn takes inside before it can leave buffed, seconds.
    pub turn: f32,
    /// How long the buff lasts once the unit is out, seconds.
    pub duration: f32,
    /// What the buff adds to the unit's SightRange, grid units.
    pub sight: f32,
    /// The DetectionRadius the buff gives the unit, grid units: it detects with the larger of it and its type's
    /// (`crate::vision::detection`).
    pub detection: f32,
    /// The share of the damage the buff takes off the hits on the unit before armour: damage taken = Attack Damage × (1
    /// − reduction) − armor. Only once its owner has the technology that unlocks it (`InsightGain::Reduction`).
    pub reduction: f32,
    /// What the buff multiplies an infantry unit's MaxSpeed by (`UnitBase::is_infantry`), once its owner has the
    /// technology that unlocks it (`InsightGain::Speed`).
    pub speed: f32,
}

/// An Airfield's support of its aircraft (`StructureDef::airfield`, `crate::aircraft`); its landing slots
/// (`crate::landing`).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AirfieldDef {
    /// The most aircraft assigned to it, those in its production queue counting (`factions/gdo/structures/airfield.md >
    /// Aircraft Support`; `systems/mechanics/aircraft_landing.md > Assigned base`). It has as many landing slots
    /// (`crate::landing::slots`), one per possible assignment, at most the placeholder layout's 4 (`Ruleset::check`).
    pub capacity: u32,
    /// The frames an aircraft takes to land on one of its slots, and to take off from it
    /// (`systems/mechanics/aircraft_landing.md > Assigned base`; `crate::landing`).
    pub landing_ticks: u32,
    /// **Placeholder (Q0189 point 4)**, the designer's (`factions/gdo/structures/airfield.md > Aircraft Support`): the
    /// slots are the centres of the footprint's quarters, each this far from its centre along both axes, space units
    /// (`crate::landing::slots`). 48 su on the 3×3 footprint: a Hornet's 48 × 48 Silhouette inside it on each, 48 su
    /// apart from the next.
    pub slot_offset_su: f32,
}

/// A structure type that holds units inside (`HoldDef::doors`; `crate::holding`): one capability for every such
/// building. The Armory's (`factions/cults/structures/armory.md`); later the Altar, the Temple, the Cathedral, the
/// Shrine, the Garrison, the Junkyard and the Airstrip (`factions/cults/economy.md > Cults Building Mechanics >
/// Evacuation on Destruction`), and the GDO's Bunker.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HoldsDef {
    /// `EntranceSide`, as its SymmetryType letters it: the side the units walk in at
    /// (`factions/cults/structures/armory.md > EntranceSide - one short side (B)`), by the entry path in its middle
    /// (`crate::holding::entry_path`). Of a type whose every side has one letter (AAAA), the first side so lettered
    /// clockwise from the top.
    pub entrance: SideLetter,
    /// How the units come out (`ExitSide`): the one exit vocabulary of a producing structure (`defs_are_consistent`).
    /// The doorway is in the middle of the side (`factions/cults/structures/armory.md > ExitSide - opposite short side
    /// (C)`; `core/entities.md > Structure Type > Exit Doorway`; `production::Doorway`). A type that also produces
    /// releases by the same rule (`ProductionDef::exits`). The Garrison's one door is a rule of its own
    /// (`ExitRule::AtOnce`), on its entrance side (`factions/cults/structures/garrison.md`; `core/entities.md >
    /// Entrance and exit (production and research buildings)`).
    pub exit: ExitRule,
    /// How many units it holds (`factions/cults/structures/armory.md > InternalRecruitCapacity - 10`), those a queued
    /// order reserved and the one in training counted, so that it bounds the queue of a producer that holds units too.
    pub capacity: u32,
    /// The kinds of unit it takes in (`systems/controls/commands.md > Enter`).
    #[serde(deserialize_with = "super::leak::slice")]
    pub accepts: &'static [ObjectKind],
}

/// A structure type's pop-up form (`StructureDef::popup`; `crate::popup`): the Laser Turret's
/// (`factions/syndicate/structures/laser_turret.md`).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PopUpDef {
    /// How long it takes to rise, ticks.
    pub rise_frames: u32,
    /// How long it stays raised with no target before it retracts, ticks.
    pub idle_frames: u32,
    /// How long it takes to retract, ticks.
    pub retract_frames: u32,
    /// Its armour while fully lowered, underground; rising, raised and retracting it has its type's
    /// (`ObjectDef::armor`).
    pub lowered_armor: Armor,
}

/// A Tunnel expansion's construction (`StructureDef::expansion`): a Tunnel builds it in its Tunnel Area, on a site
/// that is the expansion from its first frame (`crate::construction::site`), paid when its ghost is placed
/// (`factions/syndicate/tunnel_menus.md > Expansions under construction`).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ExpansionDef {
    /// `Tier Requirement`: the lowest tier of a Tunnel that builds it (`factions/syndicate/structures/README.md >
    /// Tunnel Expansions > Expansion Requirements`).
    pub tier: u8,
    /// `Cost`, Space Crystals, paid as its ghost is placed.
    pub cost: u32,
    /// `Build Time`, ticks: the site completes at the end of its `frames`-th tick, as a worker's (`SiteDef::frames`).
    pub frames: u32,
    /// `core/entities.md > ConstructionHP Rule`: the share of its MaxHP its site starts at, as a worker's
    /// (`SiteDef::start_hp`).
    pub start_hp: f32,
}

/// A worker-built structure type's construction on its site (`StructureDef::site`).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SiteDef {
    /// What an order to build one costs.
    pub price: SitePrice,
    /// The construction time, ticks: the site completes at the end of its `frames`-th tick.
    pub frames: u32,
    /// `core/entities.md > ConstructionHP Rule`: the share of its MaxHP a site starts at. Its MaxHP grows linearly from
    /// there to the whole as the construction progresses, and the damage it takes stays taken.
    pub start_hp: f32,
    /// Where the builder goes as the construction completes.
    pub builder_goes: BuilderGoes,
}

/// What an order to build a worker-built structure costs (`SiteDef::price`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SitePrice {
    /// Supplies, one for each structure of the type its owner has: those standing, at any tier, those under
    /// construction, and the lingering ghosts of the orders to build one (the Tunnel's:
    /// `factions/syndicate/tunnels.md > Cost Scaling > Construction Cost`). An order that goes without its construction
    /// starting, and a site cancelled, refund the price as it is once they are gone, not counting itself
    /// (`factions/syndicate/tunnels.md > Upgrade Costs`).
    SuppliesPerOwned,
    /// A fixed price in Space Crystals (`factions/cults/economy.md > Cults Building Mechanics`), paid as the order is
    /// given, as an Agent's Tunnel is: an order that goes before its site starts gives back all of the price, which has
    /// no scaling. A cancelled site gives back part of it (`factions/cults/economy.md > Cancel Construction`;
    /// `construction::site::BuildPrice::cancelled`).
    Crystals(u32),
}

/// Where a worker-built structure's builder goes as the construction completes.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BuilderGoes {
    /// Into its owner's Tunnel Network: the Tunnel's Agent (`factions/syndicate/units/agent.md > Building > Tunnel
    /// Construction Flow`), available for redeployment from any Tunnel.
    Network,
    /// Nowhere: its builders build it from outside and stay on the field (`factions/cults/economy.md > Cults Building
    /// Mechanics`). Its site's builder is `construction::site::Builder::Recruits`.
    Outside,
    /// Back onto the map through the structure's door, its `HoldsDef::exit`: the Bunker's Field Engineer
    /// (`factions/gdo/units/field_engineer.md > Building`), let out at once as an ejected occupant is.
    ThroughDoor,
    /// Back onto the map just outside the footprint's edge, on the side nearest where it stood as it went in: the First
    /// Aid Tent's Field Engineer (`factions/gdo/units/field_engineer.md > Building`).
    AtEdge,
}

/// Where a structure type takes workers' loads (`StructureDef::drop_off`): the drop-off rule comes from the target's
/// def.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DropOff {
    /// Anywhere at the structure, any number of workers at once (`factions/colonists/units/drone.md > Gathering`:
    /// DropOffReach is measured to the Egress Node's edge).
    Anywhere,
    /// At a hatch on one of its sides, one for each resource (`factions/syndicate/tunnels.md > Tunnel > SymmetryType -
    /// ABCD`). `crate::economy::drop_off` has the square.
    Hatches {
        /// The side of the Space Crystals' hatch.
        crystals: SideLetter,
        /// The side of the Supplies' hatch.
        supplies: SideLetter,
    },
}

impl DropOff {
    /// The side of the hatch that takes `resource`; `None` for a drop-off that takes loads anywhere.
    pub fn hatch(self, resource: Resource) -> Option<SideLetter> {
        match (self, resource) {
            (DropOff::Anywhere, _) => None,
            (DropOff::Hatches { crystals, .. }, Resource::Crystals) => Some(crystals),
            (DropOff::Hatches { supplies, .. }, Resource::Supplies) => Some(supplies),
        }
    }
}

/// `factions/syndicate/tunnels.md > Tunnel > Tiers`. One Tunnel type with a tier, not a type per tier. The tiers' armor
/// is the same (`ObjectDef::armor`).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TunnelDef {
    /// Tier 1, the base, first: tier `n` is `tiers[n - 1]` ([`TunnelDef::tier`]).
    #[serde(deserialize_with = "super::leak::slice")]
    pub tiers: &'static [TierDef],
    /// `factions/syndicate/tunnels.md > Tunnel Network > Transit delay`: how long after it walks into the network a
    /// unit can first exit, ticks, from any Tunnel; none for a unit produced inside (`network::Held::may_exit`).
    pub transit_delay: Tick,
    /// `factions/syndicate/tunnels.md > Tunnel Network > Regeneration inside`: the fraction of its
    /// MaxHP that a unit inside the network regenerates a second (`network::Held::regenerate`).
    pub regen_per_second: f32,
}

impl TunnelDef {
    /// The row of tier `tier` (1 for the base), if the table has one.
    pub fn tier(&self, tier: u8) -> Option<&'static TierDef> {
        self.tiers.get(usize::from(tier).checked_sub(1)?)
    }
}

/// One column of `factions/syndicate/tunnels.md > Tunnel > Tiers`.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TierDef {
    /// `HP`: the Tunnel's MaxHP at this tier (`Object::max_hp`).
    pub max_hp: f32,
    /// `Tunnel Area Radius`, grid units: how far the Tunnel Area reaches out from the Tunnel's footprint on every side
    /// (`factions/syndicate/tunnel_area_and_space.md > Tunnel Area`).
    pub area_radius: u32,
    /// `Transit`: the classes of unit that may enter and leave the Tunnel Network through a Tunnel of this tier
    /// (`factions/syndicate/tunnels.md > Tunnel Network > Transit Tier Requirements`). Data only until units enter the
    /// network.
    #[serde(deserialize_with = "super::leak::slice")]
    pub transit: &'static [Transit],
    /// How a Tunnel upgrades to this tier from the one below (`factions/syndicate/tunnels.md > Cost Scaling > Upgrade
    /// Costs`): `None` for the base tier, which no upgrade reaches.
    #[serde(default)]
    pub upgrade: Option<UpgradeDef>,
}

/// `factions/syndicate/tunnels.md > Cost Scaling > Upgrade Costs`: a Tunnel's upgrade to a tier ([`TierDef::upgrade`]).
/// Data only: the sim prices it (`Sim::upgrade_price`) and counts its frames (`tunnel::Operation`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpgradeDef {
    /// "**Upgrade duration**": how long it takes at full speed, frames (ticks).
    pub frames: u32,
    /// The price's base, in Supplies.
    pub base: u32,
    /// What each of the owner's other Tunnels at this tier or above adds to the price, one upgrading to it included.
    pub per_tunnel: u32,
}

impl UpgradeDef {
    /// The price with `others` of the owner's other Tunnels counted (`factions/syndicate/tunnels.md > Cost Scaling >
    /// Upgrade Costs`): its base, and as much again per Tunnel for each.
    pub fn price(&self, others: usize) -> u32 {
        let others = u32::try_from(others).unwrap_or(u32::MAX);
        self.base.saturating_add(self.per_tunnel.saturating_mul(others))
    }
}

impl TierDef {
    /// Whether a unit of `base` may pass through a Tunnel of this tier ([`Transit::of`]).
    pub fn admits(&self, base: UnitBase) -> bool {
        self.transit.contains(&Transit::of(base))
    }
}

/// `factions/syndicate/tunnels.md > Tunnel Network > Transit Tier Requirements`: the classes of unit base that a
/// Tunnel's tier lets into and out of the network.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Transit {
    /// Tier 1 and up: infantry.
    Infantry,
    /// Tier 2 and up: vehicles.
    Vehicles,
    /// Tier 3 and up: air units.
    Air,
}

impl Transit {
    /// The class of a unit of `base`, as the requirements list the bases: its base's (`UnitBaseDef::transit`).
    pub fn of(base: UnitBase) -> Transit {
        base.def().transit
    }
}

/// A mining structure's rates (`factions/gdo/economy.md > ExtractionPlate`): it pays its owner a load at the end of
/// each cycle, taken from its patch, and the residual amount once the patch is depleted.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MiningDef {
    /// `MiningRate`: Space Crystals per cycle, while the patch holds that many (the last load takes what is left).
    pub load: u32,
    /// `ResidualMiningRate`: Space Crystals per cycle once the patch is depleted.
    pub residual: u32,
    /// The length of a cycle at full power, ticks.
    pub cycle_ticks: u32,
}

/// `core/entities.md > Structure Type > SymmetryType`: which of a structure's four sides are alike. The letters name
/// the sides clockwise from the top edge, in the default orientation (rotation 0, unflipped): top, right, bottom,
/// left (`core/entities.md > Structure Type > Side lettering convention`). The placed sides are
/// [`crate::sides::sides`]'.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum SymmetryType {
    AAAA,
    AAAB,
    AABB,
    ABAB,
    AABC,
    ABAC,
    ABCD,
}

impl SymmetryType {
    /// The letters of the four sides in the default orientation: top, right, bottom, left.
    pub const fn letters(self) -> [SideLetter; 4] {
        use SideLetter::{A, B, C, D};
        match self {
            SymmetryType::AAAA => [A, A, A, A],
            SymmetryType::AAAB => [A, A, A, B],
            SymmetryType::AABB => [A, A, B, B],
            SymmetryType::ABAB => [A, B, A, B],
            SymmetryType::AABC => [A, A, B, C],
            SymmetryType::ABAC => [A, B, A, C],
            SymmetryType::ABCD => [A, B, C, D],
        }
    }

    /// Whether a type of this symmetry may have a footprint that isn't square: only ABAB, ABAC and ABCD may
    /// (`core/entities.md > Structure Type`); AAAA requires Height and Width to be equal, and so do the others.
    pub const fn allows_oblong(self) -> bool {
        matches!(self, SymmetryType::ABAB | SymmetryType::ABAC | SymmetryType::ABCD)
    }
}
