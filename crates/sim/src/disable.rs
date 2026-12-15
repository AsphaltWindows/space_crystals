//! Disable (`systems/mechanics/disable.md`): a tether by which a caster that must stay near it holds one enemy vehicle
//! Disabled (`crate::disabled`, the state) for a duration: one of the state's sources. Its source: a targeted unit cast
//! (`defs::OnUnitEffect::Disable`, `sim/cast_on.rs`) on another player's unit its caster's owner sees
//! (`CastTargets::Enemy`), for its `OnUnitDef::time`.
//!
//! - **Its targets** ([`takes`]; `systems/mechanics/disable.md > Rules`, Which targets): a unit, never a building (the
//!   gate's, `sim/cast_on.rs`), of one of the cast's unit bases (`OnUnitDef::bases`), not below ground
//!   (`crate::underground::below_ground`: a DrillUnit surfacing is on the surface), not in stasis
//!   (`crate::stasis::untouched`), and not disabled already by any source (`systems/mechanics/disable.md > Rules`,
//!   Fixed duration), else `Reject::TargetDisabled`. Refused, nothing is spent and no cooldown starts.
//! - **The tether** (`Disabled::tether`, [`Tether`]): its caster, and the tick it ends in, the cast's tick and the
//!   duration; its last tick is the one before (`Sim::disable`). Its target is shut down as the state says
//!   (`crate::disabled`).
//! - **Its ends** ([`end`], [`DisableEnd`]; `systems/mechanics/disable.md > Rules`, Leash, Also ends, Holds through
//!   the caster's stasis), each with a `SimEvent::DisableEnded` naming it, once. Each ends the tether only: its target
//!   is released, to act again from the next tick, its orders resuming where they were, unless another source still
//!   holds it (`crate::disabled`):
//!   - **its time**: at the end of its last tick (`Sim::step_disables`, in the economy phase);
//!   - **the leash** ([`past_leash`]): its caster and its target farther apart than its caster's Disable's leash
//!     (`OnUnitDef::leash`), from the caster's centre as the cast range, judged in the same step, after movement and
//!     the Transports' arrivals, so that the caster walking away and the target Transported away both break it in their
//!     tick;
//!   - **its caster gone**: removed from the game or taken off the map, at its removal (`Sim::forget_references`);
//!   - **stasis**: the target put in stasis, at the cast (`Sim::stasis`), which ends every source. The caster's
//!     stasis changes nothing: its tether holds, its time runs on and the leash still binds.
//!
//!   A target removed takes its tether with it (its `Removed` is all).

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

/// A tether holding a vehicle disabled (module docs): who cast it, and the tick it ends in.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tether {
    pub caster: ObjectId,
    pub until: Tick,
}

impl StateHash for Tether {
    fn hash(&self, h: &mut StateHasher) {
        self.caster.hash(h);
        self.until.hash(h);
    }
}

/// `o`'s tether, if one holds it (module docs).
#[inline]
pub fn tether(o: &Object) -> Option<Tether> {
    o.disabled?.tether
}

/// Whether the Disable `def` may be cast on `t`, a unit its caster may target, not in stasis, or why not (module
/// docs): one of its bases, on the surface, not disabled already by any source.
pub(crate) fn takes(def: &OnUnitDef, t: &Object) -> Result<(), Reject> {
    let listed = (t.def().unit.as_ref()).is_some_and(|unit| def.bases.is_empty() || def.bases.contains(&unit.base));
    if !listed || crate::underground::below_ground(t) {
        return Err(Reject::InvalidCastTarget);
    }
    match crate::disabled::holds(t) {
        true => Err(Reject::TargetDisabled),
        false => Ok(()),
    }
}

/// Why a Disable's tether, or a timed source of the state, ended (module docs, `SimEvent::DisableEnded`,
/// `SimEvent::TimedDisableEnded`).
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

/// Whether and why `o`'s tether ends with tick `tick` (module docs): its time, else its caster `caster` gone (`None`)
/// or past the leash. `None` for a unit not tethered, or whose tether holds.
pub(crate) fn end(o: &Object, caster: Option<&Object>, map: &Map, tick: Tick) -> Option<DisableEnd> {
    let tether = tether(o)?;
    if tether.until <= tick.saturating_add(1) {
        return Some(DisableEnd::Time);
    }
    match caster {
        None => Some(DisableEnd::CasterGone),
        Some(caster) => past_leash(o, caster, map).then_some(DisableEnd::Leash),
    }
}

/// Whether `target` is beyond `caster`'s Disable's leash from it (module docs): from the caster's centre to the
/// target's shape where they count as being on `map` (`Shape::on_map`, `Shape::range_to`, as the cast range) longer
/// than the leash. A caster of a type without the cast or without a leash (a hand-edited save's) holds it on no leash.
pub fn past_leash(target: &Object, caster: &Object, map: &Map) -> bool {
    let leash = crate::sim::cast_on::def_of(caster.kind, OnUnitEffect::Disable).and_then(|def| def.leash);
    leash.is_some_and(|leash| Shape::on_map(caster, map).range_to(&Shape::on_map(target, map)) > gu(leash))
}

/// `Disabled::tether` as a capability (`crate::sim::capabilities`), hashed only while a tether holds, as the whole
/// state was before it had other sources; the timed sources' is `crate::disabled::TimedDisabledCapability`.
pub(crate) struct TetherCapability;

impl cap::Capability for TetherCapability {
    fn tags(&self) -> &'static [u8] {
        &[45]
    }

    fn hash(&self, o: &cap::Object, h: &mut cap::StateHasher) {
        cap::tagged(h, 45, &tether(o));
    }

    /// A tether whose caster is gone ends (module docs), its event sent by `Sim::forget_references`; a timed source
    /// still holds its target.
    fn forget(&self, o: &mut Object, gone: &cap::Gone) {
        if let Some(disabled) = o.disabled
            && disabled.tether.is_some_and(|tether| gone.is(tether.caster))
        {
            o.disabled = disabled.without_tether();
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
        gate: None,
        leash: None,
        queueable: false,
    })])
}
