//! A cast source with a turn rate (`systems/mechanics/energy_and_effects.md > Cast source (like a turret)`): a unit
//! whose type has TurretAttributes and no attack casts its targeted unit casts from that turret ([`attrs_of`]; the
//! Shield Battery's cabin, `factions/colonists/units/shield_battery.md > Energy`). The turret turns toward the target
//! at its TurnRate, as a weapon's does (`combat::turret::turn`), and a cast goes off once its forward line from the
//! caster's centre crosses the target's shape ([`faces`]; the line of fire's test, `combat::targeting::fires_along`).
//! The cast range keeps its own measure, from the caster's centre to the target's nearest point (`Sim::cast_on`), and
//! the energy is paid when the cast goes off. Every other caster aims at once (`Sim::casts_at_once`).
//! - **What it aims at** (`Sim::step_cast_sources`, each tick right after phase 5a): its pending cast's target, else
//!   the target of its current targeted unit cast order (`orders::cast_on::target`), while its owner sees it; a caster
//!   that can't act (`crate::acts::can_act`) turns nothing. With neither, or its target out of sight, it is at rest
//!   and turns back to face the caster's front at its TurnRate ([`rest`]), where a weapon's turret holds its facing.
//! - **A cast made at once** (`Sim::casts_at_once`, `Sim::cast_at_once`), its caster's orders kept, goes off at the
//!   press if the source faces its target, else waits as its pending cast ([`CastSource::pending`]), which a later cast
//!   made at once replaces. The caster drives on meanwhile, and it goes off once the source faces the target; it is
//!   dropped, with a `SimEvent::OrderDropped`, the refusal feedback, once it may not be made (its target gone,
//!   untouchable or out of its owner's sight). Once its target is out of range, whichever moved, it becomes the
//!   caster's cast order (`Sim::give_order`, without Shift), which drops the caster's orders and leaves it standing
//!   after the cast; the source goes on turning toward the target meanwhile. A stasis drops it with the caster's orders
//!   (`crate::stasis::drops_orders`).
//! - **A cast order** (`orders::cast_on`) drives into range, then stands until the source faces its target, and casts
//!   (`Sim::step_casts`); a target that leaves the range meanwhile is closed in on again.
//!
//! A cast source has no state until it first turns or waits: at its default it faces straight ahead with nothing
//! pending, so a unit whose source never turned hashes and loads as one without a source.

use glam::Vec2;
use serde::{Deserialize, Serialize};

use crate::combat::targeting::CENTRED;
use crate::defs::{ObjectKind, OnUnitEffect, TurretAttrs};
use crate::hash::{StateHash, StateHasher};
use crate::ids::ObjectId;
use crate::math;
use crate::object::Object;
use crate::shape::Shape;
use crate::sim::capabilities as cap;

/// A unit's cast source with a turn rate (module docs): its facing and the cast that waits for it.
#[derive(Copy, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CastSource {
    /// Its facing relative to its caster's, radians, clockwise (`math`): 0 straight ahead.
    pub facing: f32,
    /// The cast made at once that waits for it to face its target (module docs); `None` while none waits.
    pub pending: Option<PendingCast>,
}

/// A targeted unit cast made at once that waits for its cast source ([`CastSource::pending`]).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PendingCast {
    pub spell: OnUnitEffect,
    pub target: ObjectId,
}

impl StateHash for CastSource {
    fn hash(&self, h: &mut StateHasher) {
        let CastSource { facing, pending } = self;
        facing.hash(h);
        pending.map(|cast| cast.spell).hash(h);
        pending.map(|cast| cast.target).hash(h);
    }
}

/// The TurretAttributes of a `kind` caster's cast source with a turn rate (module docs): those of a unit type with a
/// turret and no attack.
pub fn attrs_of(kind: ObjectKind) -> Option<TurretAttrs> {
    let unit = kind.def().unit.as_ref()?;
    unit.turret.filter(|_| unit.attack.is_none())
}

/// One tick of a cast source at rest (module docs): its facing turns back toward its caster's front, by at most its
/// TurnRate (`attrs`), the shorter way round; straight ahead lies within any arc.
pub(crate) fn rest(source: &mut CastSource, attrs: &TurretAttrs) {
    math::turn_toward(&mut source.facing, 0.0, attrs.turn_rate);
}

/// The direction the cast source of `o` faces, radians: its own on its caster's facing, wrapped into `(-PI, PI]`; its
/// caster's, as it is, before it first turns.
pub fn facing(o: &Object) -> f32 {
    o.cast_source
        .map_or(o.facing, |source| math::wrap_angle(o.facing + source.facing))
}

/// Whether a cast source on the caster `from` facing `aim` (radians) faces `target` (module docs): its forward line
/// from `from`'s centre crosses `target` (`Shape::ray_entry`), or runs along the line to its centre to within
/// [`CENTRED`], as the line of fire's test counts it (`combat::targeting::fires_along`).
pub(crate) fn faces(from: &Shape, aim: f32, target: &Shape) -> bool {
    let toward = target.centre() - from.centre();
    let centred = toward != Vec2::ZERO && math::wrap_angle(math::vector_angle(toward) - aim).abs() <= CENTRED;
    centred || target.ray_entry(from.centre(), math::facing_vector(aim)).is_some()
}

/// [`crate::object::Object::cast_source`]: hashed only while set. Dropped by a change to a kind without one; its
/// pending cast is forgotten with its target.
pub(crate) struct CastSourceCapability;

impl cap::Capability for CastSourceCapability {
    fn tags(&self) -> &'static [u8] {
        &[54]
    }

    fn hash(&self, o: &cap::Object, h: &mut cap::StateHasher) {
        cap::tagged(h, 54, &o.cast_source);
    }

    fn on_change_kind(&self, o: &mut cap::Object, _fresh: &mut cap::Object, change: &cap::KindChange) {
        if attrs_of(change.to).is_none() {
            o.cast_source = None;
        }
    }

    fn forget(&self, o: &mut cap::Object, gone: &cap::Gone) {
        if let Some(source) = &mut o.cast_source
            && source.pending.is_some_and(|cast| gone.is(cast.target))
        {
            source.pending = None;
        }
    }
}

#[cfg(test)]
mod tests;
