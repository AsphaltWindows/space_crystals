//! Paradrop (`systems/mechanics/carrying.md > Paradrop (an addition to an aircraft carrier)`): an aircraft carrier's
//! Drop (`OrderKind::Drop`), from its hold's numbers (`CarrierDef::paradrop`), and its passengers' fall.
//!
//! - **The Drop**: the carrier flies to the point (`orders::unload`); once it is there (its glide arrived) and not on
//!   a take-off run, the economy phase's step lets one passenger out per `ParadropDef::interval` frames while it flies
//!   on (`Sim::step_drops`), longest aboard first, then ends the order: with none left it circles where it is. One with
//!   nothing aboard just flies there. **Placeholder (not in the design: a jump with no spot to land on)**: a passenger
//!   with no spot (below) stays aboard, as a crowded unload's does (`systems/mechanics/carrying.md > Unloading`), for a
//!   later Drop.
//! - **The landing spot**: below where it jumped (the carrier's point, on the map); "if that ground isn't walkable for
//!   it, the nearest walkable spot", here the nearest where it fits as every unit put on the map does
//!   (`Sim::check_unit_fits_facing`: those fallen before it in the way), by a Field landing's search
//!   (`landing::field_points`). **Placeholder (not in the design: where a falling unit is while it falls)**: on that
//!   spot from its jump, held still there (`movement`), so that nothing takes it meanwhile.
//! - **The fall** ([`Fall`], `Object::fall`): for `ParadropDef::fall` frames it is an air target
//!   (`combat::object_domain`) with its normal HP and armour, and can't act: its orders are held
//!   (`Object::holds_orders`; `orders::run` runs none) and start the tick after it lands (`Sim::step_falls`).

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
