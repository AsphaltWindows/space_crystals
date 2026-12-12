//! Stasis in a game (`crate::stasis`): the cast's effect on its target ([`Sim::stasis`]), which `Sim::cast_on`
//! applies once it has paid for it, and the client's query ([`Sim::stasis_of`]). The release is in the economy phase's
//! scan of the falls (`Sim::step_falls`).

use super::Sim;
use crate::ids::ObjectId;
use crate::units::Tick;

impl Sim {
    /// The tick `target`'s stasis ends in, if it is in stasis (`crate::stasis`).
    pub fn stasis_of(&self, target: ObjectId) -> Option<Tick> {
        self.objects.get(&target)?.stasis
    }

    /// `target` is in stasis for `duration` ticks from this one (`crate::stasis`): nothing else of it changes, so that
    /// what it was doing goes on afterwards, but for a channel, which ends ([`crate::stasis::breaks_channel`]), and a
    /// Disable on it, which ends (`crate::disable`). A Disable it cast holds.
    pub(super) fn stasis(&mut self, target: ObjectId, duration: u32) {
        let until = self.tick.saturating_add(duration);
        self.end_disable(target, crate::disable::DisableEnd::Stasis);
        if let Some(t) = self.objects.get_mut(&target) {
            t.stasis = Some(until);
            crate::stasis::breaks_channel(t);
        }
    }
}

#[cfg(test)]
mod tests;
