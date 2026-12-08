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
//! - **Frozen in time** (`factions/colonists/units/shield_battery.md > Stasis Shield`): nothing regenerates, its Shields
//!   (`shields::step`), its HP in a Healing area (`hp_restoration::healing::step`; a Health buff's is paused with the
//!   buff) nor its energy (`energy::step`). A drain toggle on stays on, paused: a Regeneration Field drains nothing
//!   (`energy::step`) and gives no aura (`regeneration_field::Fields::on` leaves it out but keeps it among the
//!   `Casters`); a tank's toggles drain and lay nothing (`patches::lay`). No sludge slows it (`patches::slow`), so that
//!   none restarts its paused slow. Each drains and works again from the tick after its stasis.
//! - **Its clocks paused** ([`pause`], in `buffs::step` in place of its buffs' tick): its timed effects and the
//!   absolute ticks it keeps move on a tick in each tick of its stasis, by its duration over the stasis, so that each
//!   resumes with the time it had left: each buff's end (`Buff::until`), each kept reload's (`KeptReload::ready_at`),
//!   the damage ramp's start (`Ramp::since`) and a drone's battery (`Tether::battery_until`). A counter, as the attack
//!   sequence's `elapsed`, stands still where the step that runs it skips it.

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

/// A tick of `o`'s in stasis, in the buffs' step in place of its buffs' own (`buffs::step`; module docs): each of its
/// absolute clocks moves on a tick, so that over the stasis it moves on by its duration and resumes with the time it
/// had left.
pub(crate) fn pause(o: &mut Object) {
    for buff in &mut o.buffs {
        buff.until = buff.until.saturating_add(1);
    }
    for kept in &mut o.kept_reloads {
        kept.ready_at = kept.ready_at.saturating_add(1);
    }
    if let Some(ramp) = o.attack.as_mut().and_then(|attack| attack.ramp.as_mut()) {
        ramp.since = ramp.since.saturating_add(1);
    }
    if let Some(tether) = &mut o.tether {
        tether.battery_until = tether.battery_until.saturating_add(1);
    }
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
