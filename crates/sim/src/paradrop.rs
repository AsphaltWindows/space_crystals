//! Paradrop (`systems/mechanics/carrying.md > Paradrop (an addition to an aircraft carrier)`): an aircraft carrier's
//! Drop (`OrderKind::Drop`), from its hold's numbers (`CarrierDef::paradrop`), and its passengers' fall.
//!
//! - **The Drop**: the carrier flies to the point (`orders::unload`); once it is there (its glide arrived) and not on
//!   a take-off run, the economy phase's step lets one passenger out per `ParadropDef::interval` frames while it flies
//!   on (`Sim::step_drops`), longest aboard first, then ends the order: with none left it circles where it is. One with
//!   nothing aboard just flies there. A passenger with nowhere on the map to land (below) stays aboard, for a later
//!   Drop: a map the design doesn't have.
//! - **The landing spot**: below where it jumped (the carrier's point, on the map); else the nearest spot where it fits
//!   as every unit put on the map does (`Sim::check_unit_fits_facing`: those fallen before it in the way), wherever on
//!   the map that is (`sim/holding/drops.rs`, `nearest_spot`). **Placeholder (not in the design: where a falling unit
//!   is while it falls)**: on that spot from its jump, held still there (`movement`), so that nothing takes it
//!   meanwhile.
//! - **The fall** ([`Fall`], `Object::fall`): for `ParadropDef::fall` frames it is an air target
//!   (`combat::object_domain`) with its normal HP and armour, and can't act: its orders are held
//!   (`Object::holds_orders`; `orders::run` runs none) and start the tick after it lands (`Sim::step_falls`), and
//!   the gate gives it no ability (`Sim::check_ability`).
//! - **The bail-out** (`factions/cults/structures/scrap_hangar.md > Second Chance`, `Effect::BailOut`): a carrier
//!   destroyed in flight lets every passenger jump at once, falling as above (`Sim::bail_out`).

use crate::sim::capabilities as cap;
use serde::{Deserialize, Serialize};

use crate::economy::RATIO_ONE;
use crate::hash::{StateHash, StateHasher};
use crate::object::Object;
use crate::progress::Progress;

/// A passenger's fall after its jump (module docs): its frames done of the carrier's `ParadropDef::fall`.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fall {
    pub progress: Progress,
}

impl Fall {
    /// A fall of `frames` frames, none done.
    pub fn new(frames: u32) -> Self {
        Self {
            progress: Progress::new(frames),
        }
    }

    /// One frame of it; whether it has landed.
    pub(crate) fn step(&mut self) -> bool {
        self.progress.step(RATIO_ONE)
    }
}

impl StateHash for Fall {
    fn hash(&self, h: &mut StateHasher) {
        self.progress.hash(h);
    }
}

/// Whether `o` is falling (module docs).
#[inline]
pub fn falling(o: &Object) -> bool {
    o.fall.is_some()
}

/// How high `o` still is while it falls, from 1 at its jump to 0 as it lands; `None` once it is down. The client draws
/// its height by it.
pub fn height(o: &Object) -> Option<f32> {
    o.fall.map(|fall| 1.0 - fall.progress.ratio())
}

/// `Object::fall` as a capability (`crate::sim::capabilities`): set only while it falls.
pub(crate) struct FallCapability;

impl cap::Capability for FallCapability {
    fn tags(&self) -> &'static [u8] {
        &[35]
    }

    fn hash(&self, o: &cap::Object, h: &mut cap::StateHasher) {
        cap::tagged(h, 35, &o.fall);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fall_of_three_frames_lands_on_its_third_step() {
        let mut fall = Fall::new(3);
        assert!(!fall.step() && !fall.step());
        assert!(fall.step(), "down after its frames");
    }
}
