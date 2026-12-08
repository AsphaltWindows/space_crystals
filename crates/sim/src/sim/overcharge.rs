//! The Overcharge in a game (`crate::overcharge`): the cast's effect on its target ([`Sim::overcharge`]), which
//! `Sim::cast_on` applies once it has paid for it.

use super::Sim;
use crate::ids::ObjectId;

impl Sim {
    /// `target` is Overcharged by `amount` for `duration` ticks from this one (`crate::overcharge::give`): its buff,
    /// restarted if it holds it, and its Shields raised.
    pub(super) fn overcharge(&mut self, target: ObjectId, amount: f32, duration: u32) {
        let until = self.tick.saturating_add(duration);
        if let Some(t) = self.objects.get_mut(&target) {
            crate::overcharge::give(t, amount, until);
        }
    }
}

#[cfg(test)]
mod tests;
