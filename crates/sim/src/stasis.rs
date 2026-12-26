//! Stasis (`systems/mechanics/stasis.md`): one unit held still and untouchable for a duration. Its sources:
//! - the Stasis Shield (`factions/colonists/units/shield_battery.md > Stasis Shield`), a targeted unit cast
//!   (`defs::OnUnitEffect::Stasis`, `sim/cast_on.rs`) on a unit of its caster's owner's or another player's it sees
//!   (`CastTargets::Any`), for its `OnUnitDef::time`;
//! - a cast on itself (`factions/colonists/units/psion.md > Preservation`; `defs::OnSelfEffect::Stasis`,
//!   `sim/cast_self.rs`), its caster in stasis for its `OnSelfDef::time`, by the same rules: its cooldown of that cast
//!   pauses in it as any.
//!
//! - **Its targets** ([`takes`]): a unit, never a building (the gate's, `sim/cast_on.rs`); not one already in stasis
//!   ([`holds`]), nor one in a Transport's delay (`crate::transport::in_delay`). Refused, nothing is spent.
//! - **Its orders dropped** (`systems/mechanics/stasis.md > Rules`; [`drops_orders`], at the cast, `Sim::stasis`): its
//!   current order and its queue, each with a `SimEvent::OrderDropped`, the refusal feedback; its move stops and its
//!   attack disengages, an attack sequence under way abandoned with them, so that it is idle when the stasis ends. A
//!   channel (a Disciple's Shroud) ends with its order, its cloud lingering as at any channel's end (`crate::shroud`).
//!   What is kept is no order: its modes (a raised Riot Shield), a drain toggle (below), and a process under way,
//!   which pauses (below): a vehicle deploy under way, its current order, is kept as such.
//! - **No order taken**: an order given to it is refused with [`crate::sim::Reject::InStasis`], or, given to a group,
//!   the units in stasis left out, the others obeying (`Sim::check_order`); so is a cast of an area ability by it
//!   (`Sim::can_cast`).
//! - **A Disable on it ends** at the cast (`crate::disable`, `Sim::stasis`); one it cast holds.
//! - **The state** (`Object::stasis`): the unit is in stasis from the tick of the cast until the tick it holds, the
//!   cast's tick and the duration: its last tick in stasis is the one before (`Sim::stasis`). The economy phase's scan
//!   of the falls releases it at the end of that last tick ([`ends`], `Sim::step_falls`): it always runs its full
//!   duration.
//! - **No damage**: a hit on it, single-target or area, lands and does nothing (`combat::damage::apply`): no HP, no
//!   Shields, no `SimEvent::Hit`. It stays a target, so attackers keep firing at it.
//! - **Frozen in place**: its orders don't run (`orders::run`), so it acquires nothing; the movement step leaves it
//!   and its mover as they are (`movement::step`), so it neither moves nor turns; phase 5e skips it, its attack
//!   sequence and turret kept as they are (`combat::step`), so it fires at nothing; the gate gives it no ability, a press on it
//!   alone refused with [`crate::sim::Reject::InStasis`] (`Sim::check_ability`).
//! - **Frozen in time** (`systems/mechanics/stasis.md > Rules`): nothing regenerates, its Shields
//!   (`shields::step`), its HP in a Healing area (`hp_restoration::healing::step`; a Health buff's is paused with the
//!   buff) nor its energy (`energy::step`). A drain toggle on stays on, paused: a tank's toggles drain and lay nothing
//!   (`patches::lay`). Its passive auras stop: a Shield Regeneration Aura gives nothing (`crate::regeneration_aura`). No sludge slows it (`patches::slow`), so that
//!   none restarts its paused slow. Each drains and works again from the tick after its stasis.
//! - **Its clocks paused** ([`pause`], in `buffs::step` in place of its buffs' tick): its timed effects and the
//!   absolute ticks it keeps move on a tick in each tick of its stasis, by its duration over the stasis, so that each
//!   resumes with the time it had left: each buff's end (`Buff::until`), each kept reload's (`KeptReload::ready_at`)
//!   and a drone's battery (`Tether::battery_until`). A counter, as the attack sequence's `elapsed` or the damage
//!   ramp's hits (`Ramp::hits`), stands still where the step that runs it skips it.
//! - **Its progress held**: each counter of what it is becoming or buying holds its frame, the step that counts it
//!   skipping it: a transformation (`Sim::step_transforms`), a vehicle deploy (`vehicle_deploy::step`), a Riot Shield
//!   or a Weapon Conversion on its way (`toggle::step_one`), a purchase (`stock::step`) and its abilities' cooldowns
//!   (`ability_cooldown::step`).
//! - **No work by it**: its work is its orders', which are dropped. The steps that read a worker's order outside
//!   them skip it: it works at no spot (`spot_work::at_work`: no frame for a site, no HP for a
//!   repair); the spots' step keeps its claim, but gives it no spot, sends it nowhere and ends nothing of it
//!   (`Sim::step_spots`); and it repairs nothing (`Sim::step_repairs`), mines and delivers nothing
//!   (`gathering::step`), arrives at no site (`Sim::step_deployments`), launches nothing (`Sim::step_launches`) and
//!   relays nothing (`relay::step`).
//! - **No part in a relay** (`factions/syndicate/units/laser_battery.md > Relay (ability, deployed only) > A Prism in
//!   stasis`): a Prism in stasis is no link and no target of one (`crate::relay`).
//! - **No work on it**: a repairer's repair of it restores and costs nothing, the repairer's order kept, so that it
//!   repairs once the stasis is over (`Sim::step_repairs`; Placeholder (not in the design)); a Healing area heals it no
//!   more (above).
//!   No new timed effect reaches it: an area buff passes it by (`buffs::give`), and every targeted unit cast on it, a
//!   Stasis, a Transport or an Overcharge, is refused ([`untouched`], `Sim::may_cast_on`: `Reject::TargetInStasis`); a
//!   queued one whose target is in stasis at its turn is dropped, nothing spent (`Sim::step_casts`).
//! - **Nothing moves it** (`systems/mechanics/stasis.md > Rules`): a carrier's Load of it is
//!   refused ([`untouched`], `Sim::check_load`), or dropped while its unit isn't sent yet (`Sim::step_loads`); it
//!   boards and enters nothing (`Sim::step_entries`). In movement its body is an idle vehicle's that doesn't yield
//!   (`movement::scratch::body_of`, `movement::yielding::can_yield`): no push, no sidestep, and not crushable, so a
//!   crusher is blocked by it. Air separation pushes others off it, never it (`movement::air`): an aircraft or a glider
//!   holds its place in the air.
//! - **A carrier or an aircraft in stasis**: a carrier loads and unloads nothing (`Sim::step_unloads`); an aircraft
//!   flies to land nowhere, its landing holding its frame (`Sim::step_landings`), and rearms nothing
//!   (`landing::rearm`); a supply chopper's run waits (`supply_run::step`). A Transporter in stasis casts nothing (the
//!   gate's), but a Transport it cast still lands its unit at its delay's end, beside it where it is frozen
//!   (`Sim::step_transports`).

use glam::Vec2;

use crate::combat::AttackPhase;
use crate::object::Object;
use crate::orders::{Auto, OrderKind};
use crate::sim::Reject;
use crate::sim::capabilities as cap;
use crate::units::Tick;

/// Whether `o` is in stasis now (module docs).
#[inline]
pub fn holds(o: &Object) -> bool {
    o.stasis.is_some()
}

/// Whether a Stasis may be cast on `t`, a unit not in stasis ([`untouched`]), or why not (module docs).
pub(crate) fn takes(t: &Object) -> Result<(), Reject> {
    match crate::transport::in_delay(t) {
        true => Err(Reject::TargetBeingTransported),
        false => Ok(()),
    }
}

/// Whether another's act may affect or move `t`, a targeted unit cast on it or a carrier's Load of it, or why not:
/// not while it is in stasis (module docs).
#[inline]
pub(crate) fn untouched(t: &Object) -> Result<(), Reject> {
    match holds(t) {
        true => Err(Reject::TargetInStasis),
        false => Ok(()),
    }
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
    if let Some(tether) = &mut o.tether {
        tether.battery_until = tether.battery_until.saturating_add(1);
    }
}

/// `o`'s orders as it is put in stasis (module docs): its current order and its queue are dropped, their kinds returned
/// in order for their `SimEvent::OrderDropped`s; its move stops and its attack disengages, its idle engagement
/// forgotten, so that it is idle when the stasis ends. A channel (a Shroud) ends with its order, its cloud lingering
/// (`crate::shroud`). A vehicle deploy under way (`Orders::deploying`) is a process, not an order to drop: it is kept,
/// and goes on after the stasis. A cast that waits for its cast source is dropped first (`crate::cast_source`).
pub(crate) fn drops_orders(o: &mut Object) -> Vec<OrderKind> {
    let mut dropped = Vec::new();
    if let Some(cast) = o.cast_source.as_mut().and_then(|source| source.pending.take()) {
        dropped.push(OrderKind::CastOn {
            spell: cast.spell,
            target: cast.target,
        });
    }
    if let Some(attack) = &mut o.attack {
        attack.engage(None);
        // The sequence under way is abandoned too (`systems/mechanics/stasis.md > Rules`, Frozen in time), with or
        // without orders: Firing, which no order interrupts, and a turret's Aiming, which `engage` keeps.
        let under_way = matches!(
            attack.phase,
            Some(
                AttackPhase::Aiming { .. }
                    | AttackPhase::AimingAt { .. }
                    | AttackPhase::Firing { .. }
                    | AttackPhase::FiringAt { .. }
            )
        );
        if under_way {
            attack.cancel();
        }
    }
    let Some(orders) = o.orders.as_mut() else {
        return dropped;
    };
    if !orders.deploying() {
        dropped.extend(orders.current.take().map(|active| active.order.kind));
        if let Some(mover) = &mut o.mover {
            mover.stop();
            mover.momentum = Vec2::ZERO;
        }
    }
    dropped.extend(orders.queue.drain(..).map(|order| order.kind));
    orders.auto = Auto::default();
    dropped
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
