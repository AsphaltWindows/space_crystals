//! Refract (`systems/mechanics/refract.md`): a unit's short invisibility, a cast on itself
//! (`defs::OnSelfEffect::Refract`, `sim/cast_self.rs`), free, on a cooldown (`crate::ability_cooldown`), gated by its
//! technology (`defs::OnSelfDef::gate`). The state is the ticks left of it (`Object::refract`).
//!
//! - **The cast** ([`start`]): the unit refracts at once for the cast's time, its orders kept, and its toggles on go
//!   off (`systems/mechanics/refract.md > Rules`; `patches::Tank::switch_off`), with `SimEvent::Refracted`. The gate
//!   refuses it in stasis and while disabled, as every ability (`crate::acts::can_act`).
//! - **Hidden** (`crate::vision::hidden`, `Hiding::own`): from every other player, while it lasts, by its state: so
//!   untargetable, revealed by their detectors, still hit by area damage (`systems/mechanics/stealth_and_detection.md >
//!   Hidden`). Its owner sees it.
//! - **The time** ([`step`]): every tick's economy phase, the cast's included, takes a tick off, and ends it when none
//!   is left ([`RefractEnd::Time`]): a cast in tick `t` of time `n` hides the unit through tick `t + n - 1`'s economy
//!   phase. Paused in stasis (`systems/mechanics/stasis.md`), as the cooldown; running on while the unit is disabled
//!   (`systems/mechanics/disabled.md`; `systems/mechanics/refract.md > Rules`).
//! - **Its early end** ([`end`]): its attack reaching Firing ([`RefractEnd::Fired`]; `combat::phases`, the step from
//!   Aiming, `combat::step` ending it), or another ability used ([`RefractEnd::Ability`]): a press of any other but a
//!   toggle switched off (`Sim::use_ability`), or another cast as a step of the queue (`Sim::cast_queued`), or its
//!   going off the map, into the Tunnel Network among others ([`RefractEnd::Entered`]; `Sim::take_off_map`), so it
//!   comes out visible (`systems/mechanics/refract.md > Rules`). Each with `SimEvent::RefractEnded`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::events::SimEvent;
use crate::ids::ObjectId;
use crate::object::Object;
use crate::sim::capabilities as cap;
use crate::units::Tick;

/// Why a Refract ended (module docs, `SimEvent::RefractEnded`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RefractEnd {
    /// Its time ran out.
    Time,
    /// Its attack reached Firing.
    Fired,
    /// It used another ability.
    Ability,
    /// It went off the map (`Sim::take_off_map`): into the Tunnel Network (`systems/mechanics/refract.md > Rules`), or
    /// any other place that holds a unit.
    Entered,
}

/// Whether `o` is refracted now (module docs).
pub fn holds(o: &Object) -> bool {
    o.refract.is_some()
}

/// The ticks left of `o`'s Refract, this tick's economy phase included, if it is refracted.
pub fn left(o: &Object) -> Option<Tick> {
    o.refract
}

/// `o` refracts for `ticks` (module docs): its toggles on go off. None for 0.
pub(crate) fn start(o: &mut Object, ticks: Tick, events: &mut Vec<SimEvent>) {
    if ticks == 0 {
        return;
    }
    if let Some(tank) = &mut o.tanks {
        tank.switch_off();
    }
    o.refract = Some(ticks);
    events.push(SimEvent::Refracted { unit: o.id });
}

/// `o`'s Refract ends for `why`, if it is refracted (module docs).
pub(crate) fn end(o: &mut Object, why: RefractEnd, events: &mut Vec<SimEvent>) {
    if o.refract.take().is_some() {
        events.push(SimEvent::RefractEnded { unit: o.id, why });
    }
}

/// The economy phase (module docs): each Refract a tick on, but a unit's in stasis.
pub(crate) fn step(objects: &mut BTreeMap<ObjectId, Object>, events: &mut Vec<SimEvent>) {
    for o in objects.values_mut() {
        let Some(left) = o.refract else {
            continue;
        };
        if crate::stasis::holds(o) {
            continue;
        }
        match left {
            0 | 1 => end(o, RefractEnd::Time, events),
            _ => o.refract = Some(left - 1),
        }
    }
}

/// `Object::refract` as a capability (`crate::sim::capabilities`), hashed only while it runs.
pub(crate) struct RefractCapability;

impl cap::Capability for RefractCapability {
    fn tags(&self) -> &'static [u8] {
        &[49]
    }

    fn hash(&self, o: &cap::Object, h: &mut cap::StateHasher) {
        cap::tagged(h, 49, &o.refract);
    }
}

#[cfg(test)]
mod tests;
