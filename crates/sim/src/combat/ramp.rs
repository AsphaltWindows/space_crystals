//! The damage ramp (`systems/mechanics/damage_ramp.md`): an attack with a ramp (`AttackAttrs::ramp`) deals more
//! with each hit on the one target it holds.
//!
//! - **State**: [`AttackState::ramp`], the target held and the attack's hits on it so far ([`Ramp`]). Set by the
//!   first hit, which deals the damage of the shot ([`Holding::damage`]).
//! - **Each hit** on the ramp's target counts, and deals the damage of the shot (`super::phases::Shooter::damage`,
//!   with the weapon's upgrades, so they start the ramp higher) plus one step for each hit before it, up to the cap
//!   ([`ramped`]), before armour (`systems/combat.md > DamageCalculation`). The attack speed changes how soon the
//!   hits land, so how soon the cap comes, not what each deals.
//! - **Resets**, all through [`AttackState::end_ramp`]:
//!   - each tick of the attack's sequence ([`check`], from `super::phases::run`, where range, vision and arc are
//!     decided): the attack aims at another target (a turret's LockedTarget, else what its behaviour engages), or
//!     its target is gone, out of its owner's sight, or off its line of fire within Range;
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

/// A damage ramp under way ([`AttackState::ramp`]).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ramp {
    /// The target the attack holds.
    pub target: ObjectId,
    /// Its hits on it so far, the first, which started the ramp, included.
    pub hits: u32,
}

/// The damage of the attack's `hits`th hit on its target, counted from 1, its first dealing `damage`: one step more
/// for each hit before it, up to the cap where the ramp has one (`systems/mechanics/damage_ramp.md > Rules`).
pub fn ramped(def: &RampDef, damage: f32, hits: u32) -> f32 {
    let damage = damage + def.step * hits.saturating_sub(1) as f32;
    def.cap.map_or(damage, |cap| damage.min(cap))
}

/// A ramp's state as a hit lands (`super::phases`'s deliveries).
pub(super) struct Holding<'a> {
    pub ramp: &'a mut Option<Ramp>,
}

impl Holding<'_> {
    /// The damage of a hit of `damage` on `target` by an attack with the ramp `def`, if it has one ([`ramped`]),
    /// counted: the first hit on a target starts the ramp on it, and deals `damage`.
    pub(super) fn damage(&mut self, def: Option<RampDef>, target: ObjectId, damage: f32) -> f32 {
        let Some(def) = def else {
            return damage;
        };
        let hits = match self.ramp.as_mut() {
            Some(ramp) if ramp.target == target => {
                ramp.hits = ramp.hits.saturating_add(1);
                ramp.hits
            }
            _ => {
                *self.ramp = Some(Ramp { target, hits: 1 });
                1
            }
        };
        ramped(&def, damage, hits)
    }
}

/// One tick's test of a ramp under way, before the sequence runs (`super::phases::run`), its base facing `facing`:
/// the attack still holds the ramp's target (`systems/controls/command_behaviors.md > AttackingObject` 2), the one it
/// aims at, there, seen by its owner, and its line of fire, the turret's or for a TurnAngle of 0 the hull's, still
/// crosses the target's shape within Range ([`Shooter::fires_at`]; `systems/mechanics/damage_ramp.md > Rules`); else
/// the ramp ends.
pub(super) fn check(state: &mut AttackState, facing: f32, shooter: &Shooter, targets: &Targets) {
    let Some(ramp) = state.ramp else {
        return;
    };
    let holds = shooter.aimed(state) == Some(ramp.target)
        && targets
            .get(ramp.target)
            .is_some_and(|t| shooter.sees(t) && shooter.fires_at(facing, state.turret, t));
    if !holds {
        state.end_ramp();
    }
}

impl AttackState {
    /// The attack leaves the ramp's target (module docs): its next hit starts again from the damage of the shot.
    pub(crate) fn end_ramp(&mut self) {
        self.ramp = None;
    }
}

#[cfg(test)]
mod tests;
