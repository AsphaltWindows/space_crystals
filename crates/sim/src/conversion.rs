//! Weapon Conversion — `factions/colonists/units/weapon_conversion.md`.
//!
//! **A toggle sets a target form** (`factions/colonists/units/weapon_conversion.md > A toggle sets a target form`):
//! this is the rule of `crate::toggle`. While a change is pending, a Legionnaire is two forms at once
//! (`docs/architecture/object-model-state.md > Object model > Type and form`):
//! - its **type**, `Object::kind`, is the form it works toward: set at the press (`Sim::change_kind`, the same object).
//!   Whatever commands the unit reads it: the client's selection, groups and panel, the gate, the default command;
//! - its **form** (`toggle::form`) is the one it has in the world now, whose weapon it fights with (`combat::weapons`):
//!   the one it converts from, or still fights with while its conversion waits, as its `toggle::ModeToggle` holds it
//!   (`Object::mode_toggle`, its [`Conversion`]), else its type. The forms share everything but the weapon (an
//!   identical physical profile), so the shape, the sight and the speed are its type's as well as its form's.
//!
//! - **An ability, not an order**: `Ability::Convert` flips the type of each unit it goes to, at once, with the tick's
//!   commands (`Sim::use_ability`), and leaves the unit's orders as they are
//!   (`factions/colonists/units/weapon_conversion.md > Orders are kept`). Nothing queues it, so Shift means nothing for
//!   it. It has no resource cost (`factions/colonists/units/weapon_conversion.md > Cost`).
//! - **Who** (the gate, `sim/gate/orders.rs`): every one of the player's units with another form
//!   (`toggle::converts_to`), whatever it is doing, a conversion waiting or under way included: a press is a flip of
//!   the target, never refused. The client sends it to the ActiveGroup alone
//!   (`factions/colonists/units/weapon_conversion.md > Convert Command`), whose units all have one type, and switches
//!   their group at the press.
//! - **Working toward the type** (the Modes step, [`step`]; each unit works toward its target):
//!   - **waiting** (`factions/colonists/units/weapon_conversion.md > Eligibility`): it can't interrupt the Firing or
//!     Cooldown phases.  A unit whose form isn't its type,
//!     Firing or in Cooldown (`combat::mid_attack`), finishes them with its form's weapon (`toggle::waits`); the
//!     first Modes step after its Cooldown's last tick, before the Reloading that followed has run a tick, starts its
//!     conversion. A press back to its form drops the waiting conversion (the shot already under way still finishes);
//!   - **the start**: an aim or a reload under way ends, and the new weapon starts ready; with
//!     `ModeToggleDef::keeps_reloads`, each weapon keeps its own reload instead (`crate::kept_reloads`): the old one's
//!     runs on while it is away, and the new one, in hand at the end, reloads for what is left of its own.
//!     The unit keeps what its order engages;
//!   - **converting** (`toggle::holds_still`; `factions/colonists/units/weapon_conversion.md > Convert Command`): the
//!     unit converts in place over its def's `ModeToggleDef::ticks`, 4 frames, and holds still. It neither moves nor
//!     turns (`combat::may_move`, `combat::may_turn`: phase 5d holds it and keeps its goal, and the behaviours start no
//!     chase), it makes way for no one (its `Mover::speed_factor` is 0, so `Mover::can_move` says it can't move in its
//!     mode), and it attacks nothing (phase 5e skips it). It stays fully attackable throughout the conversion, with no
//!     invulnerability window (`factions/colonists/units/weapon_conversion.md > Vulnerability`). Its behaviours run as
//!     ever: a target they engage waits for the new weapon. Once started, it runs through
//!     (`factions/colonists/units/weapon_conversion.md > Completion`), whatever the presses do to its type meanwhile;
//!   - **the end**: the unit has its other form, its HP and Shields unchanged (both forms share identical
//!     MaxHP/MaxShields, so the current values carry over; `factions/colonists/units/weapon_conversion.md >
//!     HP/Shields`), and so are its orders, its move and its target. A changed target starts the conversion back in the
//!     same Modes step (a round trip takes 8 frames, longer than either form's reload,
//!     `factions/colonists/units/weapon_conversion.md > Orders are kept > New weapon starts ready`).
//! - **Timing** (as `docs/architecture/economy.md > Economy > Recipe timing` counts frames): pressed in tick `t`, the
//!   unit is of its new type from tick `t` on; converting from `t` (or from the tick after its Cooldown), it spends
//!   ticks `t` to `t + 3` converting and has its new form from tick `t + 4` on: the Modes step of that tick completes
//!   the conversion, before any other phase. Its type changed at the press (with a `SimEvent::KindChanged`); the end
//!   of the conversion changes only its form.

use crate::defs::ObjectKind;
use crate::hash::{StateHash, StateHasher};
use crate::toggle;

/// A Legionnaire's change of form that is pending (module docs), as its `toggle::ModeToggle` has it
/// (`Object::conversion`): from the press that makes its type another form than the one it has until it has its type's
/// form again, `None` otherwise.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Conversion {
    /// The form the unit has now, whose weapon it fights with: the one it converts from, or, while its conversion
    /// waits, the one it fights with until its Cooldown is over. Its type (`Object::kind`) is the form it works
    /// toward.
    pub form: ObjectKind,
    /// The conversion under way, from `form` to its other form: the frames still to come after the one under way, 3
    /// in the tick it starts and 0 in its fourth; the Modes step of each tick takes one, and completes the conversion
    /// when none is left (`toggle::step`). `None` while it hasn't started: the unit's attack holds it back (it is
    /// Firing or in Cooldown), or the press came after this tick's Modes step began (a unit created this tick).
    pub left: Option<u32>,
}

impl Conversion {
    /// The frames of the conversion under way done, the one under way included: 1 in the tick it starts, all of its
    /// form's (`ModeToggleDef::ticks`: 4) in its last; `None` while none is under way.
    pub fn frames_done(self) -> Option<u32> {
        let ticks = toggle::def_of_kind(self.form).map_or(0, |def| def.ticks);
        self.left.map(|left| ticks.saturating_sub(left))
    }
}

impl StateHash for Conversion {
    fn hash(&self, h: &mut StateHasher) {
        let Conversion { form, left } = self;
        form.hash(h);
        left.hash(h);
    }
}

#[cfg(test)]
mod tests;
