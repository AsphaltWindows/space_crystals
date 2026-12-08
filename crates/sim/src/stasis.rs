//! Stasis (`factions/colonists/units/shield_battery.md > Stasis Shield`): a targeted unit cast
//! (`defs::OnUnitEffect::Stasis`, `sim/cast_on.rs`) that holds one unit, its caster's owner's or another player's it
//! sees (`CastTargets::Any`), still and untouchable for its duration (`OnUnitDef::time`).
//!
//! - **Its targets** ([`takes`]): a unit, never a building (the gate's, `sim/cast_on.rs`); not one already in stasis
//!   ([`holds`]), nor one in a Transport's delay (`crate::transport::in_delay`). Refused, nothing is spent.
//! - **The state** (`Object::stasis`): the unit is in stasis from the tick of the cast until the tick it holds, the
//!   cast's tick and the duration: its last tick in stasis is the one before (`Sim::stasis`). The economy phase's scan
//!   of the falls releases it at the end of that last tick ([`ends`], `Sim::step_falls`): it always runs its full
//!   duration.
//! - **No damage**: a hit on it, single-target or area, lands and does nothing (`combat::damage::apply`): no HP, no
//!   Shields, no `SimEvent::Hit`. It stays a target, so attackers keep firing at it.
//! - **Frozen in place**, and paused rather than stopped, so that what it was doing can go on afterwards: its orders
//!   don't run (`orders::run`), so it acquires nothing; the movement step leaves it and its mover as they are, its
//!   velocity and path kept (`movement::step`), so it neither moves nor turns; phase 5e skips it, its attack sequence
//!   and turret kept as they are (`combat::step`), so it fires at nothing; the gate gives it no ability, a press on it
//!   alone refused with [`crate::sim::Reject::InStasis`] (`Sim::check_ability`).

use crate::object::Object;
use crate::sim::capabilities as cap;
use crate::units::Tick;

/// Whether `o` is in stasis now (module docs).
#[inline]
pub fn holds(o: &Object) -> bool {
    o.stasis.is_some()
}

/// Whether a Stasis may be cast on `t`, a unit (module docs).
pub(crate) fn takes(t: &Object) -> bool {
    !holds(t) && !crate::transport::in_delay(t)
}

/// Whether `o`'s stasis ends with tick `tick`, its last (module docs).
#[inline]
pub(crate) fn ends(o: &Object, tick: Tick) -> bool {
    o.stasis.is_some_and(|until| until <= tick.saturating_add(1))
}

/// `Object::stasis` as a capability (`crate::sim::capabilities`): set only while the unit is in stasis.
pub(crate) struct StasisCapability;

impl cap::Capability for StasisCapability {
    fn tags(&self) -> &'static [u8] {
        &[43]
    }

    fn hash(&self, o: &cap::Object, h: &mut cap::StateHasher) {
        cap::tagged(h, 43, &o.stasis);
    }
}

#[cfg(test)]
mod tests;
