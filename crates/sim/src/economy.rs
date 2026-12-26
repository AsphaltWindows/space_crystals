//! The economy: the players' banks, their power and army caps, and the plates that mine —
//! `factions/gdo/overview.md > GDOResources`, `factions/gdo/economy.md > ExtractionPlate`,
//! `factions/colonists/overview.md > ColonistResources`.
//!
//! - **Banks** (`Player::crystals`, `Player::supplies`, and the Colonists' `Player::alloys`, `Player::essence` and
//!   `Player::flux`): stored, hashed and serialized. A spend is refused when the bank is short
//!   (`Player::spend_crystals`), income saturates (`Player::credit_crystals`), and every refund goes through
//!   [`Refund`]. Supplies come in by the Agents' deliveries (`gathering.rs`) and
//!   nothing spends them yet; the refined resources are counters only until refining exists.
//! - **Power** ([`PowerSummary`], `power.rs`) and the **army caps** ([`ArmyCap`], `army.rs`: the
//!   GDO's Unit Control, the Colonists' Beacon Capacity, the Syndicate's Tunnel Space) are derived from
//!   the objects whenever they are needed, never stored, so they can't drift from them: `Sim::power`,
//!   `Sim::army_cap`.
//! - **Mining** (`mining.rs`): a plate on a patch has an [`Extractor`] (`Object::extractor`), linked when the pair
//!   comes into being; it pays its owner in lumps at the end of each cycle, and the removal
//!   path takes a depleted patch away with its plate (`Sim::remove_objects`).
//! - **Gathering** (`gathering.rs`): the Colonists' workers carry what they mine to a drop-off, and
//!   the bank is paid there; the Syndicate's Agents carry Space Crystals and Supplies to their Tunnels' hatches
//!   (`drop_off.rs`), the Supplies from the Supply Delivery Stations (`stations.rs`).
//! - **Defeat** (`defeat.rs`): the last step of the phase. A player who loses their last structure is
//!   defeated, their units become neutral, and the defeat that leaves one side standing ends the game.
//! - **The phase** ([`step`]) runs after phase 5e and before 5f (`docs/architecture/tick-pipeline.md > Tick
//!   pipeline`). The constructors' progress is part of it (`crate::construction`).
//!
//! Everything is integer: rates are fixed point, [`RATIO_ONE`] being 100%.

pub(crate) mod army;
pub mod defeat;
pub mod drop_off;
pub mod gathering;
pub(crate) mod mining;
pub(crate) mod power;
pub mod price;
pub mod stations;
pub(crate) mod supply_run;

use std::collections::BTreeMap;

pub use army::{ArmyCap, ArmyResource};
pub use defeat::Outcome;
pub use gathering::Worker;
pub use mining::Extractor;
pub use power::{PowerSummary, RATIO_ONE};
pub use price::{Price, price};

use crate::events::SimEvent;
use crate::ids::ObjectId;
use crate::object::Object;
use crate::player::Player;

/// The economy phase of one tick, after the deaths of phase 5e: a building destroyed in this tick
/// counts for nothing in it, one placed by this tick's commands counts already (`factions/gdo/overview.md >
/// GDOResources > Power > When a building's Power counts`). In order:
/// 1. every player's power, from the structures present ([`PowerSummary`]);
/// 2. the constructors (`crate::construction::step`), then the producers, each at its speed
///    ([`PowerSummary::speed`]), and the casters' cooldowns (`crate::cooldown::step`), and the abilities'
///    cooldowns, at no Power's speed (`crate::ability_cooldown::step`; the held units' by `Sim::step`, after this),
///    and the Refracts (`crate::refract::step`), and the aircraft down on an Airfield rearm, at its speed
///    (`crate::landing::rearm`);
/// 3. the plates mine (`mining::step`), the plates created this tick from the next one on;
/// 4. the workers' timed work (`gathering::step`): mining takes its load from the
///    patch, a pick-up its Supply from the station, and a drop-off pays the bank. After the plates, so
///    that every bank change of the tick is made here, in one order; then the Supply Choppers down on a
///    spot pick up, drop off and are repaired (`supply_run::step`), after the workers, who claimed their Supplies
///    first;
/// 5. the defeat check, after the producers (`defeat::step`, called by `Sim::step`, which keeps the game's outcome).
///
/// Returns the Space Crystals patches that the workers emptied: they leave the map (`core/map.md >
/// SpaceCrystalsPatch`), which is the caller's to do, through the removal path.
pub(crate) fn step(
    objects: &mut BTreeMap<ObjectId, Object>,
    players: &mut [Player],
    first_new: ObjectId,
    power_free: bool,
    events: &mut Vec<SimEvent>,
) -> Vec<ObjectId> {
    let power = power::summaries(objects.values(), power_free);
    crate::construction::step(objects, &power, first_new, events);
    crate::cooldown::step(objects, &power);
    crate::ability_cooldown::step(objects.values_mut());
    crate::refract::step(objects, events);
    let effects = crate::tech_effects::TechEffects::of(players);
    crate::landing::rearm(objects, &power, &effects);
    mining::step(objects, players, &power, first_new, events);
    let depleted = gathering::step(objects, players, &effects, first_new, events);
    supply_run::step(objects, players, &power, first_new, events);
    depleted
}

/// What cancelling gives back of a Space Crystals cost (one helper for every refund).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Refund {
    /// The whole cost: a construction cancelled while it runs (`factions/gdo/structures/deployment_center.md >
    /// Cancellation`, `factions/gdo/economy.md > ExtractionFacility > Cancellation`), a unit taken off a queue
    /// (`factions/gdo/structures/barracks.md`).
    Full,
    /// A building cancelled once it is ready to place: 75% of the Space Crystals cost, rounded down (the same two
    /// Cancellation sections).
    Ready,
    /// A Tunnel's expansion cancelled while it is built (`sim/expansions.rs`): its share,
    /// [`EXPANSION_CANCEL_REFUND`](crate::tuning::construction::Construction::expansion_cancel_refund), rounded down
    /// (`factions/syndicate/tunnel_menus.md > Expansions under construction`). So is a Cults
    /// building's site (`factions/cults/economy.md > Cancel Construction`;
    /// `construction::site::BuildPrice::cancelled`).
    Expansion,
}

impl Refund {
    /// The Space Crystals given back of `cost`.
    pub fn of(self, cost: u32) -> u32 {
        match self {
            Refund::Full => cost,
            // In 64 bits: no overflow for any cost.
            Refund::Ready => (u64::from(cost) * 3 / 4) as u32,
            Refund::Expansion => {
                let share = u64::from(crate::ruleset::rules().tuning.construction.expansion_cancel_refund);
                (u64::from(cost) * share / 100) as u32
            }
        }
    }

    /// What it gives back of a `price` in several resources: [`Refund::of`] each figure, each rounded down by itself.
    pub fn of_price(self, price: Price) -> Price {
        Price {
            crystals: self.of(price.crystals),
            supplies: self.of(price.supplies),
            flux: self.of(price.flux),
            alloys: self.of(price.alloys),
            essence: self.of(price.essence),
            recruits: self.of(price.recruits),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `factions/gdo/structures/deployment_center.md > Cancellation`, `factions/gdo/economy.md > ExtractionFacility >
    /// Cancellation`: 75% rounded down once ready.
    #[test]
    fn refunds_follow_the_cancellation_rules() {
        assert_eq!([75, 100, 200].map(|cost| Refund::Ready.of(cost)), [56, 75, 150]);
        assert_eq!([75, 100, 200].map(|cost| Refund::Full.of(cost)), [75, 100, 200]);
        // Place a Hideout (200 SC), then cancel: 150 SC come back; a kind costing
        // 150 gives back 112.
        assert_eq!([200, 150, 1].map(|cost| Refund::Expansion.of(cost)), [150, 112, 0]);
        assert_eq!(Refund::Expansion.of(u32::MAX), 3_221_225_471);
        assert_eq!(Refund::Ready.of(u32::MAX), 3_221_225_471);
        assert_eq!((Refund::Ready.of(0), Refund::Ready.of(1)), (0, 0));
        // Each figure by itself: 75% of 75 and of 50, rounded down each, not of their sum.
        let price = Price {
            crystals: 75,
            essence: 50,
            flux: 75,
            ..Price::default()
        };
        let back = Refund::Ready.of_price(price);
        assert_eq!((back.crystals, back.essence, back.flux, back.alloys), (56, 37, 56, 0));
        assert_eq!(Refund::Full.of_price(price), price);
    }
}
