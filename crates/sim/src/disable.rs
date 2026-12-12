//! Disable (`systems/mechanics/disable.md`): one enemy unit shut down and held in place for a duration, by a caster
//! that must stay near it. Its source: a targeted unit cast (`defs::OnUnitEffect::Disable`, `sim/cast_on.rs`) on
//! another player's unit its caster's owner sees (`CastTargets::Enemy`), for its `OnUnitDef::time`.
//!
//! - **Its targets** ([`takes`]; `systems/mechanics/disable.md > Rules`, Which targets): a unit, never a building (the
//!   gate's, `sim/cast_on.rs`), of one of the cast's unit bases (`OnUnitDef::bases`), not underground
//!   (`crate::underground::is_underground`), not in stasis (`crate::stasis::untouched`), and not disabled already,
//!   else `Reject::TargetDisabled`. Refused, nothing is spent and no cooldown starts.
//! - **The state** (`Object::disabled`, [`Disabled`]): its caster, and the tick it is released in, the cast's tick and
//!   the duration; its last tick disabled is the one before (`Sim::disable`).
//! - **Stopped dead** at the cast (`Sim::disable`; `systems/mechanics/disable.md > Rules`, Fully shut down): its
//!   velocity and momentum gone where it is, its attack sequence abandoned but for a cooldown or a reload, which run
//!   on, as a Transport's freeze does (`Sim::freeze`). **Its orders are kept**, and its mover's goal and path with
//!   them, for afterwards.
//! - **It can't act** ([`crate::acts::can_act`]): its orders don't run (`orders::run`), so it acquires nothing; the
//!   movement step holds it where it is, waiting, its goal and path kept (`movement::step`), so it neither moves nor
//!   turns; phase 5e drops what its attack engages and locks (`combat::step`), so it fires at nothing and its turret,
//!   with nothing to aim at, holds its facing (`combat::turret`); the gate gives it no ability, a press on it alone
//!   refused with `Reject::Disabled` (`Sim::check_ability`). An order given meanwhile is given as usual and held
//!   (`Object::holds_orders`), and runs from its release.
//! - **Held** (`systems/mechanics/disable.md > Rules`, Fully shut down; it can't be pushed): in movement its body is an
//!   idle vehicle's that doesn't yield, as one in stasis is (`movement::scratch::body_of`,
//!   `movement::yielding::can_yield`): no push, no sidestep, not crushable; the others path around it.
//! - **Not in stasis** (`systems/mechanics/disable.md > Rules`): it takes damage, is attacked and cast on, its clocks
//!   run (its Shields regenerate, its cooldowns and reloads count down).
//! - **Its end** ([`ends`], `Sim::step_disables`, in the economy phase): released at the end of its last tick, so that
//!   it acts again from the next; its orders resume where they were.

use serde::{Deserialize, Serialize};

use crate::defs::OnUnitDef;
use crate::hash::{StateHash, StateHasher};
use crate::ids::ObjectId;
use crate::object::Object;
use crate::sim::Reject;
use crate::sim::capabilities as cap;
use crate::units::Tick;

/// A unit disabled (module docs): who cast it, and the tick it is released in.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Disabled {
    pub caster: ObjectId,
    pub until: Tick,
}

impl StateHash for Disabled {
    fn hash(&self, h: &mut StateHasher) {
        self.caster.hash(h);
        self.until.hash(h);
    }
}

/// Whether `o` is disabled now (module docs).
#[inline]
pub fn holds(o: &Object) -> bool {
    o.disabled.is_some()
}

/// Whether the Disable `def` may be cast on `t`, a unit its caster may target, not in stasis, or why not (module
/// docs): one of its bases, on the surface, not disabled already.
pub(crate) fn takes(def: &OnUnitDef, t: &Object) -> Result<(), Reject> {
    let listed = (t.def().unit.as_ref()).is_some_and(|unit| def.bases.is_empty() || def.bases.contains(&unit.base));
    if !listed || crate::underground::is_underground(t.kind) {
        return Err(Reject::InvalidCastTarget);
    }
    match holds(t) {
        true => Err(Reject::TargetDisabled),
        false => Ok(()),
    }
}

/// Whether `o`'s Disable ends with tick `tick`, its last (module docs).
#[inline]
pub(crate) fn ends(o: &Object, tick: Tick) -> bool {
    o.disabled
        .is_some_and(|disabled| disabled.until <= tick.saturating_add(1))
}

/// `Object::disabled` as a capability (`crate::sim::capabilities`): set only while the unit is disabled.
pub(crate) struct DisabledCapability;

impl cap::Capability for DisabledCapability {
    fn tags(&self) -> &'static [u8] {
        &[45]
    }

    fn hash(&self, o: &cap::Object, h: &mut cap::StateHasher) {
        cap::tagged(h, 45, &o.disabled);
    }
}

#[cfg(test)]
mod tests;
