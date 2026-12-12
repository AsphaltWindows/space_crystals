//! Disable in a game (`crate::disable`): the cast's effect on its target ([`Sim::disable`]), which `Sim::cast_on`
//! applies once it may, the release ([`Sim::step_disables`]) and the client's query ([`Sim::disabled_of`]).

use glam::Vec2;

use super::Sim;
use crate::combat::AttackPhase;
use crate::disable::{self, Disabled};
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

    /// The Disables' ends (`crate::disable`), in id order: each unit whose Disable ends with this tick is released, to
    /// act from the next.
    pub(super) fn step_disables(&mut self) {
        let tick = self.tick;
        let ended: Vec<ObjectId> = (self.objects.values())
            .filter(|o| disable::ends(o, tick))
            .map(|o| o.id)
            .collect();
        for id in ended {
            if let Some(o) = self.objects.get_mut(&id) {
                o.disabled = None;
            }
        }
    }
}
