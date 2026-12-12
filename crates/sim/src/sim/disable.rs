//! Disable in a game (`crate::disable`): the cast's effect on its target ([`Sim::disable`]), which `Sim::cast_on`
//! applies once it may, its ends ([`Sim::step_disables`], [`Sim::end_disable`]) and the client's query ([`Sim::disabled_of`]).

use glam::Vec2;

use super::Sim;
use crate::combat::AttackPhase;
use crate::disable::{self, DisableEnd, Disabled};
use crate::events::SimEvent;
use crate::ids::ObjectId;

impl Sim {
    /// `target`'s Disable, if it is disabled (`crate::disable`): its caster and the tick it is released in.
    pub fn disabled_of(&self, target: ObjectId) -> Option<Disabled> {
        self.objects.get(&target)?.disabled
    }

    /// `caster`'s Disable shuts `target` down for `duration` ticks from this one (`crate::disable`): it stops dead
    /// where it is and its attack sequence is abandoned, but for a cooldown or a reload, which run on, as a Transport's
    /// freeze does (`Sim::freeze`); its orders, and its mover's goal and path, are kept for afterwards.
    pub(super) fn disable(&mut self, caster: ObjectId, target: ObjectId, duration: u32) {
        let until = self.tick.saturating_add(duration);
        let Some(o) = self.objects.get_mut(&target) else {
            return;
        };
        o.disabled = Some(Disabled { caster, until });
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
        self.events.push(SimEvent::Disabled {
            unit: target,
            caster,
            until,
        });
    }

    /// The Disables' ends but at a removal or a stasis (`crate::disable::end`), in id order: each unit whose time ends
    /// with this tick, or whose caster is past the leash, is released, to act from the next. In the economy phase,
    /// after 5d and the Transports' arrivals, so that the leash is judged where this tick's moves and arrivals left
    /// the caster and the target.
    pub(super) fn step_disables(&mut self) {
        let tick = self.tick;
        let ended: Vec<(ObjectId, DisableEnd)> = (self.objects.values())
            .filter(|o| disable::holds(o))
            .filter_map(|o| {
                let caster = o.disabled.and_then(|d| self.objects.get(&d.caster));
                Some((o.id, disable::end(o, caster, &self.map, tick)?))
            })
            .collect();
        for (unit, why) in ended {
            self.end_disable(unit, why);
        }
    }

    /// `unit`'s Disable, if it is disabled, ends for `why` (`crate::disable`), with its `SimEvent::DisableEnded`.
    pub(super) fn end_disable(&mut self, unit: ObjectId, why: DisableEnd) {
        if let Some(o) = self.objects.get_mut(&unit)
            && o.disabled.take().is_some()
        {
            self.events.push(SimEvent::DisableEnded { unit, why });
        }
    }

    /// The Disables cast by one of the objects `gone` (sorted by id), which leave the map, end
    /// (`crate::disable::DisabledCapability`, which clears them): their events, sent before.
    pub(super) fn casters_gone(&mut self, gone: &[ObjectId]) {
        let ended: Vec<SimEvent> = (self.objects.values())
            .filter(|o| o.disabled.is_some_and(|d| gone.binary_search(&d.caster).is_ok()))
            .map(|o| SimEvent::DisableEnded {
                unit: o.id,
                why: DisableEnd::CasterGone,
            })
            .collect();
        self.events.extend(ended);
    }
}
