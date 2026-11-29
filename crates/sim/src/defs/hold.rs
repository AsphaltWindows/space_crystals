//! What a type that holds units does with them (`ObjectDef::hold`): a building's or a vehicle's alike
//! (`systems/mechanics/garrisoning.md > Archetypes`; `systems/mechanics/carrying.md`).

use serde::{Deserialize, Serialize};

use super::structures::{HoldsDef, OccupantFire};

/// A type that holds units inside (`ObjectDef::hold`; `crate::holding`, `crate::carry`): how they get in and out, how
/// they fire from it, and what becomes of them when it is destroyed. A building's doors are `doors`; a vehicle's
/// boarding and Unload All are its carrier's (`UnitDef::carries`).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HoldDef {
    /// A building's entrance, exit, capacity and the kinds it takes (`crate::holding`). `None` for a vehicle.
    pub doors: Option<HoldsDef>,
    /// How the units inside fire from it (`crate::combat::occupants`; `systems/mechanics/garrisoning.md`): a
    /// garrison's. `None` for a holder whose units only shelter or ride.
    pub fire: Option<OccupantFire>,
    /// What becomes of the units inside when it is destroyed.
    pub on_destroyed: OnDestroyed,
}

/// What becomes of a holder's units when it is destroyed (`HoldDef::on_destroyed`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum OnDestroyed {
    /// They come out alive inside its former footprint (`systems/mechanics/garrisoning.md > Garrison structure`;
    /// `factions/cults/economy.md > Cults Building Mechanics > Evacuation on Destruction`; `sim/holding/evacuation.rs`).
    EvacuateFootprint,
    /// They come out alive over the area it stood on (`systems/mechanics/garrisoning.md > Garrison vehicle`;
    /// `sim/holding/evacuation.rs`).
    EvacuateWhereStood,
    /// They die with it (`factions/syndicate/units/subterranean_transport.md > Destroyed with passengers`).
    Die,
}

impl HoldDef {
    /// A carrier's whose passengers ride and die with it.
    pub const CARRIER: HoldDef = HoldDef {
        doors: None,
        fire: None,
        on_destroyed: OnDestroyed::Die,
    };
}
