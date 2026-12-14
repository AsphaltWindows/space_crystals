//! Stasis in a game (`crate::stasis`): the cast's effect on its target ([`Sim::stasis`]), which `Sim::cast_on`
//! applies once it has paid for it, and the client's query ([`Sim::stasis_of`]). The release is in the economy phase's
//! scan of the falls (`Sim::step_falls`).

use super::Sim;
use crate::events::SimEvent;
use crate::ids::ObjectId;
use crate::units::Tick;

impl Sim {
    /// The tick `target`'s stasis ends in, if it is in stasis (`crate::stasis`).
    pub fn stasis_of(&self, target: ObjectId) -> Option<Tick> {
        self.objects.get(&target)?.stasis
    }

    /// `target` is in stasis for `duration` ticks from this one (`crate::stasis`): its orders are dropped, each with a
    /// `SimEvent::OrderDropped`, its move stopped and its attack disengaged ([`crate::stasis::drops_orders`]), and a
    /// Disable on it ends (`crate::disable`). A Disable it cast holds. Nothing else of it changes: its modes, and a
    /// process under way, which pauses and goes on afterwards.
    pub(crate) fn stasis(&mut self, target: ObjectId, duration: u32) {
        let until = self.tick.saturating_add(duration);
        self.end_disabled(target, crate::disable::DisableEnd::Stasis);
        let Some(t) = self.objects.get_mut(&target) else {
            return;
        };
        t.stasis = Some(until);
        for order in crate::stasis::drops_orders(t) {
            self.events.push(SimEvent::OrderDropped { unit: target, order });
        }
    }
}

#[cfg(test)]
mod tests;
