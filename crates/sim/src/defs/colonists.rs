//! The Colonists — `factions/colonists/`: their own rules, and one module per unit (`units/`,
//! `factions/colonists/units/*.md`) and per structure (`structures/`, `factions/colonists/structures/*.md`, the
//! economy buildings in `factions/colonists/economy.md`), with their full stat blocks.
//!
//! What the stat blocks name and other systems read: MaxShields (`crate::shields`), BeaconCapacityCost, the Beacon's
//! Warp In list. The HoverVehicle's DragMovement attributes are the Drone's movement (`movement::drag`). The
//! BeaconCapacity every Colonists building provides is no field: it is a faction rule,
//! [`ColonistsRules::beacon_capacity_per_building`] (`factions/colonists/economy.md > Warp In > Beacon Capacity
//! Retention`).
//!
//! The Colonists have neither Power nor a build area, so both are 0, and a Beacon may be deployed with no range limit
//! from other Colonists buildings (`factions/colonists/economy.md > Beacon Deployment > Placement`).

pub(crate) mod research;
pub(crate) mod structures;
pub(crate) mod units;

crate::tuning::tunables! {
    /// The Colonists' own rules (`crate::ruleset::Ruleset::factions`).
    ColonistsRules;

    /// `factions/colonists/overview.md > ColonistResources > Beacon Capacity`: the cap on the total (`economy::army`).
    beacon_capacity_cap: u32 = 200,

    /// `factions/colonists/economy.md > Beacon > BeaconCapacity provided - 5`, which every Colonists building provides
    /// (`> Warp In > Beacon Capacity Retention`; `economy::army`).
    beacon_capacity_per_building: u32 = 5,

    /// `factions/colonists/overview.md > ColonistResources` (Interim, for testing): while on, every Alloys, Essence and
    /// Flux amount of a cost is charged as as many Space Crystals, where it is paid, checked, refunded and shown
    /// (`economy::Price::charged`); the defs keep the designed costs, which apply once it is off.
    refined_as_crystals: bool = true,
}

#[cfg(test)]
mod tests;
