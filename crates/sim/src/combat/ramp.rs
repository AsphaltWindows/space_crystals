//! The damage ramp (`systems/mechanics/damage_ramp.md`): an attack with a ramp (`AttackAttrs::ramp`) deals more
//! the longer it holds one target.
//!
//! - **State**: [`AttackState::ramp`], the target held and the tick of the attack's first hit on it ([`Ramp`]). Set
//!   by that first hit, which deals ×1 ([`Holding::scale`]).
//! - **Each hit** on the ramp's target multiplies the damage of the shot (`super::phases::Shooter::damage`, after a
//!   falloff and with the weapon's upgrades) by [`multiplier`], before armour (`systems/combat.md > Damage
//!   Calculation`). The time held is counted in ticks, so the attack speed changes how many hits land on the curve,
//!   not the curve.
//! - **Resets**, all through [`AttackState::end_ramp`]:
//!   - each tick of the attack's sequence ([`check`], from `super::phases::run`, where range, vision and arc are
//!     decided): the attack aims at another target (a turret's LockedTarget, else what its behaviour engages), or
//!     its target is gone, out of range, out of its owner's sight or out of the turret's arc;
//!   - an order that engages another target or nothing (`AttackState::engage`, `AttackState::engage_ground`), the
//!     target's removal (`AttackState::forget`), a mode change (`AttackCapability::on_change_kind`, a toggle's
//!     `crate::patches::switch`), and a carrier, which resets the whole attack (`crate::sim::network`,
//!     `crate::sim::tunnels`).
//! - **Cost**: an attack without a ramp under way pays one test of [`AttackState::ramp`] per tick ([`check`]), and
//!   one of `AttackAttrs::ramp` per hit.

use serde::{Deserialize, Serialize};

use super::AttackState;
use super::phases::Shooter;
use super::targeting::Targets;
use crate::defs::RampDef;
use crate::ids::ObjectId;
use crate::units::Tick;

/// A damage ramp under way ([`AttackState::ramp`]).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ramp {
    /// The target the attack holds.
    pub target: ObjectId,
    /// The tick of its first hit on it.
    pub since: Tick,
}

/// The multiplier of a hit `held` ticks after the attack's first hit on its target: from 1 up to the cap, linearly
/// over RampTime (`systems/mechanics/damage_ramp.md > Rules`).
pub fn multiplier(def: &RampDef, held: Tick) -> f32 {
    let share = (held as f32 / def.time as f32).min(1.0);
    1.0 + (def.cap - 1.0) * share
}

/// A ramp's state as a hit lands at tick `tick` (`super::phases`'s deliveries).
pub(super) struct Holding<'a> {
    pub ramp: &'a mut Option<Ramp>,
    pub tick: Tick,
}

impl Holding<'_> {
    /// The multiplier of a hit on `target` by an attack with the ramp `def`, if it has one: the first hit on a
    /// target starts the ramp on it at ×1.
    pub(super) fn scale(&mut self, def: Option<RampDef>, target: ObjectId) -> f32 {
        let Some(def) = def else {
            return 1.0;
        };
        match *self.ramp {
            Some(ramp) if ramp.target == target => multiplier(&def, self.tick.saturating_sub(ramp.since)),
            _ => {
                *self.ramp = Some(Ramp {
                    target,
                    since: self.tick,
                });
                1.0
            }
        }
    }
}

/// One tick's test of a ramp under way, before the sequence runs (`super::phases::run`), its base facing `facing`:
/// the attack still holds the ramp's target (`systems/controls/command_behaviors.md > AttackingObject` 2), the one it
/// aims at, there, in range, seen by its owner and within its turret's arc; else the ramp ends.
pub(super) fn check(state: &mut AttackState, facing: f32, shooter: &Shooter, targets: &Targets) {
    let Some(ramp) = state.ramp else {
        return;
    };
    let holds = shooter.aimed(state) == Some(ramp.target)
        && targets
            .get(ramp.target)
            .is_some_and(|t| shooter.sees(t) && shooter.reaches(t) && shooter.in_arc(facing, &t.shape));
    if !holds {
        state.end_ramp();
    }
}

impl AttackState {
    /// The attack leaves the ramp's target (module docs): its next hit starts again at ×1.
    pub(crate) fn end_ramp(&mut self) {
        self.ramp = None;
    }
}

#[cfg(test)]
mod tests;
