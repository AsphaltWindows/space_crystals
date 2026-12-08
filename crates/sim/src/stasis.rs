//! Stasis (`factions/colonists/units/shield_battery.md > Stasis Shield`): a targeted unit cast
//! (`defs::OnUnitEffect::Stasis`, `sim/cast_on.rs`) that holds one unit, its caster's owner's or another player's it
//! sees (`CastTargets::Any`), still and untouchable for its duration (`OnUnitDef::time`).
//!
//! - **Its targets** ([`takes`]): a unit, never a building (the gate's, `sim/cast_on.rs`); not one already in stasis
//!   ([`holds`]), nor one in a Transport's delay (`crate::transport::in_delay`). Refused, nothing is spent.
//! - **A channel breaks** (`factions/colonists/units/shield_battery.md > Stasis Shield`; [`breaks_channel`], at the
//!   cast, `Sim::stasis`): a unit channelling (a Disciple's Shroud) ends its channel as a cancel would, its cloud
//!   lingering as at any channel's end (`crate::shroud`); nothing resumes after, and what it had queued runs then.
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
//! - **Its progress held**: each counter of what it is becoming or buying holds its frame, the step that counts it
//!   skipping it: a transformation (`Sim::step_transforms`), a vehicle deploy (`vehicle_deploy::step`), a Riot Shield
//!   or a Weapon Conversion on its way (`toggle::step_one`) and a purchase (`stock::step`).
//! - **No work by it**: most of its work is its orders', which don't run. The steps that read a worker's order outside
//!   them skip it, its order kept: it works at no spot (`spot_work::at_work`: no frame for a site, no HP for a
//!   repair); the spots' step keeps its claim, but gives it no spot, sends it nowhere and ends nothing of it
//!   (`Sim::step_spots`); and it repairs nothing (`Sim::step_repairs`), mines and delivers nothing
//!   (`gathering::step`), arrives at no site (`Sim::step_deployments`), launches nothing (`Sim::step_launches`) and
//!   relays nothing (`relay::step`).
//! - **No work on it**: a repairer's repair of it restores and costs nothing, the order kept, so that it repairs once
//!   the stasis is over (`Sim::step_repairs`; Placeholder (Q0242 point 1)); a Healing area heals it no more (above).

use crate::object::Object;
use crate::orders::OrderKind;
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

/// `o`'s channel ends as it is put in stasis, as a cancel ends it (module docs): its current order, if a channel (a
/// Shroud), ends, its cloud lingering (`crate::shroud`); what it has queued goes on after the stasis.
pub(crate) fn breaks_channel(o: &mut Object) {
    if let Some(orders) = &mut o.orders
        && (orders.current.as_ref()).is_some_and(|active| active.order.kind == OrderKind::Shroud)
    {
        orders.current = None;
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
