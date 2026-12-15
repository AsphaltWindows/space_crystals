//! Surges: an attack whose hits spend from its object's energy pool (`crate::energy`), and Amplify
//! (`factions/syndicate/units/laser_battery.md > Battery`, `> Attack: constant beam with surges`, `> Amplify
//! (ability)`). Shaped by the def: an attack with a [`SurgeDef`] (`AttackAttrs::surge`) on a type with an energy pool;
//! nothing here names a type.
//!
//! - **A surge** is the attack's hit at the end of its Firing (`combat::phases`, a FullyConnected one); a multi-hit
//!   attack's cycle spends one surge's charge, with its first delivery, and each delivery deals the surge that would
//!   fire then. It uses the def's draw if the pool holds it, else whatever is left, or the whole pool once Amplify marked it ([`used`]), and
//!   deals `constant × used^(2/3)` ([`damage`]). Its charge is spent with the tick's hits (`combat::step`), before the
//!   energy step regenerates the pool, so the pool charges every tick, attacking or not.
//! - **The base damage** (`> Attack: constant beam with surges`) is a normal surge's, the attack's Damage
//!   (`AttackAttrs::damage`), which research raises as any weapon's (`AttackAttrs::upgrade`, `combat::upgrades`; the
//!   line is in the type's def). Every surge is worked out from it, `base × (used ÷ draw)^(2/3)`: [`damage`]'s at the
//!   type's Damage, scaled by the raised base's ratio to it ([`next`]), so every surge rises in proportion. The relay
//!   reads each unit's base the same way, at its own owner's research (`crate::relay`).
//! - **The surge interval** is the attack's cycle (`> Attack: constant beam with surges`): Aim + Firing + Cooldown +
//!   Reload, each surge aiming again (`combat::phases`), its Aiming interruptible as every weapon's. A new target is
//!   aimed at as any attack's is, so its first surge comes one cycle after the last at the old one, plus any turn. So
//!   an empty pool fires just as often, each surge using what regenerated since the last (`> Battery`).
//! - **Amplify** (`Ability::Amplify`): marks the unit's next surge to use the whole pool (`Object::amplified`); it
//!   does not fire at once. An ability, so not queueable, its orders kept; the gate gives it to the units whose attack
//!   has surges ([`has`]), in either mode. A change of kind keeps the mark while the new type's attack has surges
//!   (`Sim::change_kind`).

use crate::defs::{ObjectKind, SurgeDef};
use crate::object::Object;
use crate::sim::capabilities as cap;
use crate::{energy, math};

/// The surges of `kind`'s attack, if it has them.
pub fn of_kind(kind: ObjectKind) -> Option<SurgeDef> {
    kind.def().unit.as_ref()?.attack?.surge
}

/// Whether `o` has Amplify: its attack has surges (the gate's `Reject::LacksAbility` otherwise).
pub fn has(o: &Object) -> bool {
    of_kind(o.kind).is_some()
}

/// What a surge of `def` uses of `energy` (`Object::energy`'s units): its draw if the pool holds it, else whatever is
/// left; the whole pool if Amplify marked it (`amplified`).
pub fn used(def: &SurgeDef, energy: u32, amplified: bool) -> u32 {
    if amplified {
        energy
    } else {
        energy.min(energy::units(def.draw))
    }
}

/// The damage of a surge of `def` that uses `used` (`Object::energy`'s units): `constant × used^(2/3)`, `used` in
/// points,
/// as the square of its cube root through `math::cbrt`, the same bits on every platform.
pub fn damage(def: &SurgeDef, used: u32) -> f32 {
    let root = math::cbrt(energy::points(used));
    def.constant * root * root
}

/// A surge `o` would fire now: what it uses and deals (`combat::phases::Shooter`).
#[derive(Copy, Clone, Debug, PartialEq)]
pub(crate) struct Surge {
    pub used: u32,
    pub damage: f32,
}

/// The surge of `def` that `o` would fire now, by its energy and its mark, its weapon's base damage `base` (its
/// Damage with its owner's research, `crate::combat::weapons`; module docs).
pub(crate) fn next(o: &Object, def: &SurgeDef, base: f32) -> Surge {
    let used = used(def, o.energy.unwrap_or(0), o.amplified);
    Surge {
        used,
        damage: raised(damage(def, used), base, rated(o)),
    }
}

/// The base damage of `o`'s type's attack: its Damage, a normal surge's, before research.
fn rated(o: &Object) -> f32 {
    o.def()
        .unit
        .as_ref()
        .and_then(|unit| unit.attack)
        .map_or(0.0, |attack| attack.damage)
}

/// A surge's `dealt` at its type's base damage `rated`, scaled to the base damage `base` (module docs): as it is
/// where the two are the same, so a surge without research keeps its bits.
fn raised(dealt: f32, base: f32, rated: f32) -> f32 {
    if base == rated || rated == 0.0 {
        dealt
    } else {
        dealt * (base / rated)
    }
}

/// `o` fired a surge that used `used`: it is spent from its pool (`energy::spend`; never more than the pool holds,
/// [`used`]) and its mark is cleared (only the next surge is marked).
pub(crate) fn spend(o: &mut Object, used: u32) {
    if let Some(energy) = &mut o.energy {
        energy::spend(energy, used.min(*energy));
    }
    o.amplified = false;
}

/// Amplify (module docs): `o`'s next surge uses its whole pool, if its attack has surges.
pub(crate) fn amplify(o: &mut Object) {
    if has(o) {
        o.amplified = true;
    }
}

/// `Object::amplified` as a capability (`crate::sim::capabilities`): Amplify's mark.
pub(crate) struct AmplifiedCapability;

impl cap::Capability for AmplifiedCapability {
    fn tags(&self) -> &'static [u8] {
        &[23]
    }

    fn hash(&self, o: &cap::Object, h: &mut cap::StateHasher) {
        if o.amplified {
            h.tag(23);
        }
    }

    /// Kept while the new type's attack has surges: the Laser Battery's two modes.
    fn on_change_kind(&self, o: &mut cap::Object, _fresh: &mut cap::Object, change: &cap::KindChange) {
        o.amplified &= of_kind(change.to).is_some();
    }
}

#[cfg(test)]
mod tests;
