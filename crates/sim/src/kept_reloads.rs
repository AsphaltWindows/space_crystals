//! Each weapon keeps its own reload (`systems/mechanics/multiple_weapons.md > Rules`,
//! `factions/colonists/units/weapon_conversion.md > Slinger (Missile ↔ Rifle)`): a unit with more than one weapon
//! runs one attack sequence (`combat::AttackState`), with the weapon in hand. A weapon that leaves the hand in its
//! Reloading ([`stash`]) keeps the tick its reload ends with the unit (`Object::kept_reloads`), an absolute tick, so
//! that the reload runs on while the weapon is away. Back in hand ([`resume`]), it reloads for what is left, or is
//! ready if that tick has passed. A weapon is its form's type and a slot in it ([`Weapon`]): a switch of form
//! (`crate::toggle`, `ModeToggleDef::keeps_reloads`) changes the type, a unit with two weapons in one form the slot.

use serde::{Deserialize, Serialize};

use crate::augmentation::Research;
use crate::combat::{self, AttackPhase};
use crate::defs::ObjectKind;
use crate::hash::{StateHash, StateHasher};
use crate::object::Object;
use crate::sim::capabilities as cap;
use crate::units::Tick;

/// One of a unit's weapons (module docs): the one of its form `form`'s type in `slot`, 0 for its first.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Weapon {
    pub form: ObjectKind,
    pub slot: u8,
}

impl Weapon {
    /// The only weapon of form `form`.
    pub fn of(form: ObjectKind) -> Self {
        Weapon { form, slot: 0 }
    }
}

/// A weapon away from the hand in its reload (module docs): the tick it is ready in.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeptReload {
    pub weapon: Weapon,
    pub ready_at: Tick,
}

impl StateHash for KeptReload {
    fn hash(&self, h: &mut StateHasher) {
        self.weapon.form.hash(h);
        self.weapon.slot.hash(h);
        self.ready_at.hash(h);
    }
}

/// What a weapon's reload is timed by: the tick of the Modes step it changes hands in, and the research its
/// attributes follow (`combat::weapons`).
#[derive(Copy, Clone, Debug)]
pub struct Clock<'a> {
    pub now: Tick,
    pub research: Research<'a>,
}

impl Clock<'static> {
    /// Tick 0, no one's research: for tests, and for an object outside any game.
    pub const START: Self = Clock {
        now: 0,
        research: Research::NONE,
    };
}

/// `o`'s weapon in hand, `weapon`, leaves it (module docs): if it is in its Reloading, the tick that ends it is kept.
/// The caller then changes the weapon in hand (`combat::weapons` still reads `weapon` here).
pub(crate) fn stash(o: &mut Object, weapon: Weapon, clock: Clock) {
    o.kept_reloads.retain(|kept| kept.weapon != weapon);
    let Some(attack) = (o.attack.as_ref()).filter(|attack| attack.phase == Some(AttackPhase::Reloading)) else {
        return;
    };
    let reload = reload_of(o, weapon, clock);
    let left = reload.saturating_sub(attack.elapsed);
    if left > 0 {
        let ready_at = clock.now.saturating_add(left);
        o.kept_reloads.push(KeptReload { weapon, ready_at });
    }
}

/// `weapon` is in `o`'s hand again (module docs; `combat::weapons` reads it): its kept reload runs on for what is left
/// of it, as if it had never left; past its tick, or with none kept, the weapon's sequence is as the caller left it.
pub(crate) fn resume(o: &mut Object, weapon: Weapon, clock: Clock) {
    let Some(at) = o.kept_reloads.iter().position(|kept| kept.weapon == weapon) else {
        return;
    };
    let KeptReload { ready_at, .. } = o.kept_reloads.remove(at);
    let left = ready_at.saturating_sub(clock.now);
    if left == 0 {
        return;
    }
    let reload = reload_of(o, weapon, clock);
    if let Some(attack) = &mut o.attack {
        attack.phase = Some(AttackPhase::Reloading);
        attack.elapsed = reload.saturating_sub(left);
    }
}

/// The Reload of `weapon`, one of `o`'s form's in hand now, with research applied (`combat::weapons`).
fn reload_of(o: &Object, weapon: Weapon, clock: Clock) -> u32 {
    let mut slots = combat::WeaponSlots::default();
    (combat::weapons(o, clock.research, &mut slots).slot(weapon.slot)).map_or(0, |attrs| attrs.reload_ticks)
}

/// `Object::kept_reloads` as a capability (`crate::sim::capabilities`): set only while a weapon is away in its
/// reload. A change of kind keeps it where the new kind keeps the toggle (`toggle::kept_through_change`).
pub(crate) struct KeptReloadsCapability;

impl cap::Capability for KeptReloadsCapability {
    fn tags(&self) -> &'static [u8] {
        &[39]
    }

    fn hash(&self, o: &cap::Object, h: &mut cap::StateHasher) {
        if !o.kept_reloads.is_empty() {
            h.tag(39);
            o.kept_reloads.hash(h);
        }
    }

    fn on_change_kind(&self, o: &mut cap::Object, _fresh: &mut cap::Object, change: &cap::KindChange) {
        if !crate::toggle::kept_through_change(change.from, change.to) {
            o.kept_reloads.clear();
        }
    }

    fn invariant(&self, sim: &cap::Sim, checks: &cap::Checks) -> Result<(), cap::Violation> {
        crate::testing::invariants::reloads::reloads(sim, checks.clocks)
    }
}

#[cfg(test)]
mod tests;
