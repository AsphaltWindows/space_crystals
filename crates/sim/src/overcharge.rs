//! The Overcharge (`factions/colonists/units/shield_battery.md > Overcharge`): a targeted unit cast
//! (`defs::OnUnitEffect::Overcharge`, `sim/cast_on.rs`) whose timed effect (`buffs::BuffKind::Overcharge`;
//! `systems/mechanics/energy_and_effects.md > Timed effects (buffs and debuffs)`) raises one own unit's MaxShields by
//! its amount (`OnUnitDef::amount`) for its duration (`OnUnitDef::time`).
//!
//! - **Its targets** ([`takes`]): its caster's owner's units with Shields (`CastTargets::Own`); a unit without
//!   them is no target, as a structure and another player's unit are none (`sim/cast_on.rs`).
//! - **The cast** ([`give`]): the unit holds the buff from the tick of the cast until that tick and the duration, its
//!   amount in it (`buffs::Buff::max_shields`), and its current Shields rise by the amount, up to the raised maximum. A
//!   recast on a unit that holds it restarts it and raises its Shields again, up to the raised maximum: it never
//!   stacks with itself (`buffs::keep`).
//! - **The maximum** ([`raise`]): while the buff works, `Object::max_shields` is the unit's own maximum and the amount,
//!   so that every reader of the maximum follows it: the regeneration (`crate::shields`, up to the raised maximum),
//!   the hit-points invariant, a change of rules (`sim/rules.rs`), the client's bars and InfoPanel. A transforming
//!   object's own maximum is the interpolated one (`crate::transform`): the raise stays on top of it as it changes,
//!   and a cancel keeps the fraction of the raised maximum. A change of kind keeps it on a unit with Shields
//!   ([`holds`]; `buffs::BuffKind::affects`: a Weapon Conversion keeps the raise and the time left), its Shields
//!   within the new maximum and the amount; a unit that becomes a building loses it at once, its Shields cut down to
//!   the new maximum as at a wear-off (`Sim::change_kind`; `factions/colonists/units/shield_battery.md > Overcharge`).
//! - **The wear-off** ([`cut`]; `buffs::step`, in the tick of its last effect): the maximum drops back and the
//!   Shields are cut down to it; Shields below it stay as they are.
//! - **Its look**: its buff's mark beside the unit's bars (the client's `combat_effects::buffs`).

use crate::buffs::{self, Buff, BuffKind};
use crate::defs::{Category, ObjectKind, OnUnitEffect};
use crate::object::Object;
use crate::units::Tick;

/// Whether an Overcharge may be cast on `t` (module docs): a unit whose type has Shields. The gate has checked that
/// it is a unit of its caster's owner's.
pub fn takes(t: &Object) -> bool {
    t.def().max_shields.is_some_and(|max| max > 0.0)
}

/// Whether an object of `kind` holds an Overcharge: a unit whose type has Shields (module docs); a building never.
pub fn holds(kind: ObjectKind) -> bool {
    let def = kind.def();
    def.category == Category::Unit && def.max_shields.is_some()
}

/// What `o`'s buffs add to its MaxShields now (module docs): its Overcharge's amount, 0 without one.
#[inline]
pub fn raise(o: &Object) -> f32 {
    if o.buffs.is_empty() {
        return 0.0;
    }
    o.buffs.iter().map(|buff| buff.max_shields).sum()
}

/// The longest an Overcharge of any type's lasts, ticks (`OnUnitDef::time`): the bound of a held one's time left
/// (`buffs::BuffKind::duration`).
pub fn longest() -> Tick {
    (ObjectKind::ALL.iter())
        .filter_map(|kind| kind.def().unit.as_ref())
        .flat_map(|unit| unit.spells.iter())
        .filter_map(|spell| spell.on_unit(OnUnitEffect::Overcharge))
        .map(|cast| cast.time)
        .max()
        .unwrap_or(0)
}

/// `o` is Overcharged by `amount` until `until` (module docs): it holds the buff, restarted if it held it, and its
/// Shields rise by `amount`, up to the raised maximum.
pub(crate) fn give(o: &mut Object, amount: f32, until: Tick) {
    let buff = Buff {
        ability: BuffKind::Overcharge,
        until,
        max_shields: amount,
    };
    buffs::keep(o, buff);
    let max = o.max_shields();
    if let (Some(shields), Some(max)) = (&mut o.shields, max) {
        *shields = (*shields + amount).min(max);
    }
}

/// `o`'s Shields cut down to its maximum now (module docs): an Overcharge's wear-off.
pub(crate) fn cut(o: &mut Object) {
    let max = o.max_shields();
    if let (Some(shields), Some(max)) = (&mut o.shields, max) {
        *shields = shields.min(max);
    }
}

#[cfg(test)]
mod tests;
