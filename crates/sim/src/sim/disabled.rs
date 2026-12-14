//! Disabled in a game (`crate::disabled`): a vehicle shut down as a source disables it ([`Sim::shut_down`]), a timed
//! source ([`Sim::disable_for`]), the ends of every source at once ([`Sim::end_disabled`]) and the client's queries
//! ([`Sim::disabled_of`], [`Sim::disabled_left`]). The tether's own are in `sim/disable.rs`.

use glam::Vec2;

use super::Sim;
use crate::combat::AttackPhase;
use crate::disable::DisableEnd;
use crate::disabled::{self, Disabled};
use crate::events::SimEvent;
use crate::ids::ObjectId;
use crate::orders::Behaviour;

impl Sim {
    /// `unit`'s state, if it is disabled (`crate::disabled`): its sources and their ends.
    pub fn disabled_of(&self, unit: ObjectId) -> Option<Disabled> {
        self.objects.get(&unit)?.disabled
    }

    /// The ticks `unit` stays disabled from this one on, this one included, until its last source ends
    /// (`crate::disabled::left`): `None` for a unit not disabled.
    pub fn disabled_left(&self, unit: ObjectId) -> Option<u32> {
        disabled::left(self.objects.get(&unit)?, self.tick)
    }

    /// `target`, just disabled, stops dead where it is and its attack sequence is abandoned, but for a cooldown or a
    /// reload, which run on, as a Transport's freeze does (`Sim::freeze`); its orders, and its mover's goal and path,
    /// are kept for afterwards (`crate::disabled`), an Attack marked to engage its target again
    /// (`AttackOrder::shut_down`).
    pub(super) fn shut_down(&mut self, target: ObjectId) {
        let Some(o) = self.objects.get_mut(&target) else {
            return;
        };
        if let Some(mover) = &mut o.mover {
            mover.sidestep = None;
            mover.velocity = Vec2::ZERO;
            mover.momentum = Vec2::ZERO;
        }
        if let Some(attack) = &mut o.attack {
            attack.engage(None);
            attack.lock(None);
            if !matches!(
                attack.phase,
                None | Some(AttackPhase::Cooldown | AttackPhase::Reloading)
            ) {
                attack.cancel();
            }
        }
        let current = o.orders.as_mut().and_then(|orders| orders.current.as_mut());
        if let Some(Behaviour::Attack(state)) = current.map(|c| &mut c.state) {
            state.shut_down = true;
        }
    }

    /// A timed source with no caster disables `target` for `duration` ticks from this one (`crate::disabled`), with a
    /// `SimEvent::TimedDisable`, if it can be disabled (`crate::disabled::can_be`); whether it did. On a vehicle already
    /// disabled it adds its time, the timed sources' end the latest of theirs; a vehicle not disabled yet is shut down.
    pub(crate) fn disable_for(&mut self, target: ObjectId, duration: u32) -> bool {
        let end = self.tick.saturating_add(duration);
        let Some(o) = self.objects.get_mut(&target).filter(|o| disabled::can_be(o)) else {
            return false;
        };
        let was = o.disabled;
        let tether = was.and_then(|d| d.tether);
        let until = end.max(was.and_then(|d| d.timed).unwrap_or_default());
        o.disabled = Some(Disabled {
            tether,
            timed: Some(until),
        });
        if was.is_none() {
            self.shut_down(target);
        }
        self.events.push(SimEvent::TimedDisable { unit: target, until });
        true
    }

    /// `unit`'s timed sources whose time ends with this tick end (`crate::disabled`), with their
    /// `SimEvent::TimedDisableEnded`: released, it acts from the next tick, unless its tether still holds it.
    pub(super) fn end_timed_disable(&mut self, unit: ObjectId, why: DisableEnd) {
        if let Some(o) = self.objects.get_mut(&unit)
            && let Some(disabled) = o.disabled
            && disabled.timed.is_some()
        {
            o.disabled = disabled.without_timed();
            self.events.push(SimEvent::TimedDisableEnded { unit, why });
        }
    }

    /// Every source disabling `unit` ends for `why` (`crate::disabled`; stasis), each with its event: its tether's,
    /// then its timed sources'.
    pub(super) fn end_disabled(&mut self, unit: ObjectId, why: DisableEnd) {
        self.end_disable(unit, why);
        self.end_timed_disable(unit, why);
    }
}
