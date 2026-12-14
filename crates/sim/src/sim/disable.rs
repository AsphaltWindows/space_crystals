//! Disable in a game (`crate::disable`): the tether's effect on its target ([`Sim::disable`]), which `Sim::cast_on`
//! applies once it may, the ends of the tether and of the timed sources ([`Sim::step_disables`], [`Sim::end_disable`])
//! and the client's query ([`Sim::tether_of`]).

use super::Sim;
use crate::disable::{self, DisableEnd, Tether};
use crate::disabled::Disabled;
use crate::events::SimEvent;
use crate::ids::ObjectId;

impl Sim {
    /// `target`'s tether, if one holds it (`crate::disable`): its caster and the tick it ends in.
    pub fn tether_of(&self, target: ObjectId) -> Option<Tether> {
        disable::tether(self.objects.get(&target)?)
    }

    /// `caster`'s Disable tethers `target`, which no source disables yet (`crate::disable::takes`), for `duration`
    /// ticks from this one: it is shut down (`Sim::shut_down`).
    pub(super) fn disable(&mut self, caster: ObjectId, target: ObjectId, duration: u32) {
        let until = self.tick.saturating_add(duration);
        let Some(o) = self.objects.get_mut(&target) else {
            return;
        };
        o.disabled = Some(Disabled::from(Tether { caster, until }));
        self.shut_down(target);
        self.events.push(SimEvent::Disabled {
            unit: target,
            caster,
            until,
        });
    }

    /// The tethers' and the timed sources' ends but at a removal or a stasis (`crate::disable::end`), in id order:
    /// each tether whose time ends with this tick, or whose caster is past the leash, and each timed source whose time
    /// ends, ends, its target released to act from the next tick once no source holds it. In the economy phase,
    /// after 5d and the Transports' arrivals, so that the leash is judged where this tick's moves and arrivals left
    /// the caster and the target.
    pub(super) fn step_disables(&mut self) {
        let tick = self.tick;
        let last = tick.saturating_add(1);
        let ended: Vec<(ObjectId, Option<DisableEnd>, bool)> = (self.objects.values())
            .filter(|o| crate::disabled::holds(o))
            .filter_map(|o| {
                let caster = disable::tether(o).and_then(|t| self.objects.get(&t.caster));
                let tether = disable::end(o, caster, &self.map, tick);
                let timed = o.disabled.and_then(|d| d.timed).is_some_and(|until| until <= last);
                (tether.is_some() || timed).then_some((o.id, tether, timed))
            })
            .collect();
        for (unit, tether, timed) in ended {
            if let Some(why) = tether {
                self.end_disable(unit, why);
            }
            if timed {
                self.end_timed_disable(unit, DisableEnd::Time);
            }
        }
    }

    /// `unit`'s tether, if one holds it, ends for `why` (`crate::disable`), with its `SimEvent::DisableEnded`; a timed
    /// source still holds it.
    pub(super) fn end_disable(&mut self, unit: ObjectId, why: DisableEnd) {
        if let Some(o) = self.objects.get_mut(&unit)
            && let Some(disabled) = o.disabled
            && disabled.tether.is_some()
        {
            o.disabled = disabled.without_tether();
            self.events.push(SimEvent::DisableEnded { unit, why });
        }
    }

    /// The tethers cast by one of the objects `gone` (sorted by id), which leave the map, end
    /// (`crate::disable::TetherCapability`, which clears them): their events, sent before.
    pub(super) fn casters_gone(&mut self, gone: &[ObjectId]) {
        let ended: Vec<SimEvent> = (self.objects.values())
            .filter(|o| disable::tether(o).is_some_and(|t| gone.binary_search(&t.caster).is_ok()))
            .map(|o| SimEvent::DisableEnded {
                unit: o.id,
                why: DisableEnd::CasterGone,
            })
            .collect();
        self.events.extend(ended);
    }
}
