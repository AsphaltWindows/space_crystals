//! Disable (`systems/mechanics/disable.md`): one enemy unit shut down and held in place for a duration, by a caster
//! that must stay near it. Its source: a targeted unit cast (`defs::OnUnitEffect::Disable`, `sim/cast_on.rs`) on
//! another player's unit its caster's owner sees (`CastTargets::Enemy`), for its `OnUnitDef::time`.
//!
//! - **Its targets** ([`takes`]; `systems/mechanics/disable.md > Rules`, Which targets): a unit, never a building (the
//!   gate's, `sim/cast_on.rs`), of one of the cast's unit bases (`OnUnitDef::bases`), not below ground
//!   (`crate::underground::below_ground`: a DrillUnit surfacing is on the surface), not in stasis (`crate::stasis::untouched`), and not disabled already,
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
//! - **Its process under way paused** ([`crate::acts::held`]; `systems/mechanics/disable.md > Rules`, A process under
//!   way pauses), as in stasis, but for its clocks: a vehicle deploy, undeploy, burrow or surface
//!   (`vehicle_deploy::step`) and a transformation (`Sim::step_transforms`) hold their frames; as a carrier it takes
//!   no one in, the unit waiting beside it (`Sim::board`), sends for no one (`Sim::step_loads`) and lets no one out
//!   (`Sim::step_unloads`); it relays nothing, its lock dropped and its Relay kept (`relay::step`); on an Enter it goes
//!   in nowhere (`Sim::step_entries`); a Load of it waits to send for it. Each goes on from where it was once it is
//!   released. The cast is never refused for a process under way, a DrillUnit's surfacing included.
//! - **Its passive auras stop** (`systems/mechanics/disable.md > Rules`, Its passive auras stop): a Regeneration Field
//!   gives nothing while it is disabled, and gives again once it is released (`crate::regeneration_aura::gives`).
//! - **Its ends** ([`end`], [`DisableEnd`]; `systems/mechanics/disable.md > Rules`, Leash, Also ends, Holds through
//!   the caster's stasis), each with a `SimEvent::DisableEnded` naming it, once; released, it acts again from the next
//!   tick, its orders resuming where they were:
//!   - **its time**: released at the end of its last tick (`Sim::step_disables`, in the economy phase);
//!   - **the leash** ([`past_leash`]): its caster and it farther apart than its caster's Disable's leash
//!     (`OnUnitDef::leash`), edge to edge as the cast range, judged in the same step, after movement and the
//!     Transports' arrivals, so that the caster walking away and the target Transported away both break it in their
//!     tick;
//!   - **its caster gone**: removed from the game or taken off the map, at its removal (`Sim::forget_references`);
//!   - **stasis**: the target put in stasis, at the cast (`Sim::stasis`). The caster's stasis changes nothing: its
//!     Disable holds, its time runs on and the leash still binds.
//!
//!   A target removed takes its Disable with it (its `Removed` is all).

use serde::{Deserialize, Serialize};

use crate::defs::{OnUnitDef, OnUnitEffect};
use crate::hash::{StateHash, StateHasher};
use crate::ids::ObjectId;
use crate::map::Map;
use crate::object::Object;
use crate::shape::Shape;
use crate::sim::Reject;
use crate::sim::capabilities as cap;
use crate::units::{Tick, gu};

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
    if !listed || crate::underground::below_ground(t) {
        return Err(Reject::InvalidCastTarget);
    }
    match holds(t) {
        true => Err(Reject::TargetDisabled),
        false => Ok(()),
    }
}

/// Why a Disable ended (module docs, `SimEvent::DisableEnded`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DisableEnd {
    /// Its time ran out.
    Time,
    /// Its caster and its target got farther apart than its leash.
    Leash,
    /// Its caster left the game or the map.
    CasterGone,
    /// Its target was put in stasis.
    Stasis,
}

/// Whether and why `o`'s Disable ends with tick `tick` (module docs): its time, else its caster `caster` gone (`None`)
/// or past the leash. `None` for a unit not disabled, or whose Disable holds.
pub(crate) fn end(o: &Object, caster: Option<&Object>, map: &Map, tick: Tick) -> Option<DisableEnd> {
    let disabled = o.disabled?;
    if disabled.until <= tick.saturating_add(1) {
        return Some(DisableEnd::Time);
    }
    match caster {
        None => Some(DisableEnd::CasterGone),
        Some(caster) => past_leash(o, caster, map).then_some(DisableEnd::Leash),
    }
}

/// Whether `target` is beyond `caster`'s Disable's leash from it (module docs): the gap between their shapes where they
/// count as being on `map` (`Shape::on_map`, as the cast range) longer than the leash. A caster of a type without the
/// cast or without a leash (a hand-edited save's) holds it on no leash.
pub fn past_leash(target: &Object, caster: &Object, map: &Map) -> bool {
    let leash = crate::sim::cast_on::def_of(caster.kind, OnUnitEffect::Disable).and_then(|def| def.leash);
    leash.is_some_and(|leash| Shape::on_map(target, map).gap(&Shape::on_map(caster, map)) > gu(leash))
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

    /// A Disable whose caster is gone ends (module docs), its event sent by `Sim::forget_references`.
    fn forget(&self, o: &mut Object, gone: &cap::Gone) {
        if o.disabled.is_some_and(|disabled| gone.is(disabled.caster)) {
            o.disabled = None;
        }
    }
}

#[cfg(test)]
mod tests;

/// For a test that sets a Disable on a unit by hand: a Disable of `time` ticks, of any base and with no leash, to
/// give its caster's type (`crate::defs::test_defs::TestDef`), so that the Disable keeps V3 (`crate::testing::invariants`).
#[cfg(test)]
pub(crate) fn any_disable(time: Tick) -> &'static [crate::defs::SpellDef] {
    use crate::defs::{CastCost, CastTargets, SpellDef};
    Vec::leak(vec![SpellDef::OnUnit(OnUnitDef {
        effect: OnUnitEffect::Disable,
        cost: CastCost::Free,
        range: Some(7.0),
        targets: CastTargets::Enemy,
        time,
        amount: 0.0,
        cooldown: time,
        bases: &[],
        leash: None,
        queueable: false,
    })])
}
