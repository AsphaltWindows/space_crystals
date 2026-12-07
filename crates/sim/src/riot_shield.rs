//! The Peacekeeper's Riot Shield — `factions/gdo/units/peacekeeper.md > Riot Shield (toggled ability)`.
//!
//! **Two unit types** (`factions/gdo/units/peacekeeper.md > Two unit types`): the two states are the unit types
//! **Peacekeeper** and **Peacekeeper (Shielded)**, switched by raising or lowering the shield. Both carry the same
//! `ModeToggleDef`, which names them (`ModeToggleDef::forms`). So the client groups the two apart
//! (`factions/gdo/units/peacekeeper.md > In a selection, the two types form separate SelectionGroups`) and gives each
//! its own command: Raise Shield on the Peacekeeper, Lower Shield on the Peacekeeper (Shielded), whose panel has no
//! Attack.
//!
//! **A toggle sets a target** (`factions/gdo/units/peacekeeper.md > Two unit types`): the rule of `crate::toggle`: the
//! type switches at the press. As a Legionnaire's (`crate::conversion`), a Peacekeeper's type is the state it works
//! toward, and its shield the state it is in (`docs/architecture/object-model-state.md > Object model > Type and
//! form`): its type is the way the shield goes, and what commands the unit reads; its shield is how far up it is
//! ([`RiotShield`]), and what it does in the world, the speed, the attack and the damage taken, reads the two together
//! ([`mode`]).
//!
//! A **mode**, not an order. The player raises and lowers it with an ability command (`Command::Ability`), which
//! applies at once and leaves the unit's orders alone (`Sim::use_ability`), so the shield goes up while the unit walks,
//! holds or stands idle. A mode isn't a task (`systems/units.md > UnitCollision > Ground Collision > Friendly
//! yielding`): an idle unit with its shield up still yields, at its shielded speed.
//!
//! **Orders are kept** (`factions/gdo/units/peacekeeper.md > Riot Shield > Orders are kept`): toggling never clears the
//! command queue, and an order the unit can't carry out while shielded waits. An explicit Attack follows its target
//! while the shield is up and attacks it again once it is down (`orders::engage::attack`); an AttackMove or a Patrol
//! only moves meanwhile, and engages along the way again once it is down (`orders::travel::march`: the scans find
//! nothing while the unit may not attack). **Not queueable**: the toggle always applies at once; the command has no
//! queue flag.
//!
//! - **State**: a unit whose type has the shield has a `toggle::ModeToggle` (`Object::mode_toggle`), its
//!   [`RiotShield`] (`Object::riot_shield`): how far up
//!   the shield is, in ticks of the toggle time (progress 0..1 with a direction), the direction being the unit's type.
//!   [`mode`] tells it as Lowered, Deferred, Raising, Raised or Lowering ([`ShieldMode`]). A Peacekeeper starts with
//!   its shield down; a Peacekeeper (Shielded) put in the game as one (a map's or a debug spawn) with its shield up.
//!   Hashed and serialized like all state.
//! - **Toggling** (`Sim::use_ability`, `sim/modes.rs`): the unit becomes the type the command asks for at once, with
//!   the tick's commands (`Sim::change_kind`: the same object, its HP, orders, move and attack kept; the weapon is the
//!   same, so a shot or a reload goes on), and its shield then works toward it from where it is: a second press mid-way
//!   reverses from the current point. Raising a shield that is up or on its way up changes nothing, nor does lowering
//!   one that is down or on its way down. The Modes step takes the shield one tick on (`toggle::step`), after the
//!   commands and before phase 5a, so a toggle in tick `t` from all the way down (or up) has the shield all the way up
//!   (or down) at the end of tick `t + toggle_ticks − 1`, and every phase of that tick already sees it so.
//! - **Pressed mid-attack** (`factions/gdo/units/peacekeeper.md > During the toggle`): pressed during Firing or
//!   Cooldown, the raise is deferred behind the shot, as for the Legionnaires' Convert. The unit is a Peacekeeper
//!   (Shielded) from the press on, its shield down ([`ShieldMode::Deferred`]) while it is Firing or in Cooldown
//!   (`combat::mid_attack`): its shot lands, and the first Modes step after its Cooldown's last tick starts the shield
//!   up. The raise leaves the weapon alone: the Reloading that the Cooldown's end began goes on behind the shield. A
//!   lower pressed while a raise is deferred drops the raise: the unit is a Peacekeeper again, its shield down, its
//!   shot going on. A lowering never waits: a shield off the ground has no shot to wait for (its unit doesn't attack).
//! - **Effects** (`factions/gdo/units/peacekeeper.md > Riot Shield`;
//!   `factions/gdo/units/peacekeeper.md > During the toggle`), from the shield's state:
//!   - **Half speed** from the start of a raise to the end of a lowering: the unit moves at the Peacekeeper
//!     (Shielded)'s MaxSpeed while its shield is off the ground, the Peacekeeper's halved, and at the Peacekeeper's
//!     while it is all the way down, whatever its type: its `Mover::speed_factor` is
//!     the ratio of that MaxSpeed to its type's (`toggle::speed_factor`). Movement and yielding go at that speed. (A
//!     raise that waits for a shot leaves the shield down, at full speed; the unit's attack holds it still meanwhile.)
//!   - **No attacking** but by a Peacekeeper whose shield is all the way down (`toggle::allows_attack`): with the
//!     shield up it can't attack, nor while raising or lowering; nor does a
//!     Peacekeeper (Shielded) whose raise waits for its shot, which lands. The behaviours engage nothing and pick no
//!     target (`orders::world::Unit::weapons`: no auto-targeting either), and phase 5e drops whatever is still engaged,
//!     which cancels an aim (`combat::step`; Firing and Cooldown run on, so a shot already fired lands). An Attack
//!     order the unit has goes on as a follow meanwhile (above), and attacks once the shield is down.
//!   - Incoming damage × `FormAllows::damage_factor` (halved), a pre-armor multiplier from every direction
//!     (`combat::pre_armor_multiplier`, `systems/combat.md > DamageModifierOrder` step 1; `toggle::damage_factor`),
//!     only with the shield fully up.
//! - **Orders given during the toggle** (`factions/gdo/units/peacekeeper.md > During the toggle`): which orders it
//!   takes follows its type at once; carrying them out waits for the toggle (`toggle::takes_attack_orders`). A
//!   Peacekeeper (Shielded), its shield up or on its way up, takes no Attack order (the gate, `Sim::validate`,
//!   `Reject::CannotAttack`), and a right-click on an enemy makes it follow (`orders::resolution::Abilities`). A
//!   Peacekeeper whose shield is on its way down takes both, holding them, and attacks when the shield is down: its
//!   Attack follows the target until then (`orders::engage::attack`, as behind a raised shield).

use crate::hash::{StateHash, StateHasher};
use crate::object::Object;
use crate::toggle::{self, Toward};

/// A unit's Riot Shield (module docs), as its `toggle::ModeToggle` has it: how far up it is. Which way it goes is the
/// unit's type ([`mode`]).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct RiotShield {
    /// The ticks of the toggle time the shield is up: 0 all the way down, `ModeToggleDef::ticks` all the way up.
    pub up: u32,
}

/// What a Riot Shield is doing, as the design tells it ([`mode`]): from its unit's type, how far up it is and, for a
/// raise that hasn't begun, the unit's attack.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ShieldMode {
    /// All the way down, on a Peacekeeper: it behaves normally (`factions/gdo/units/peacekeeper.md > Riot Shield`).
    Lowered,
    /// All the way down, on a Peacekeeper (Shielded) Firing or in Cooldown (`combat::mid_attack`): the raise is
    /// deferred until its shot is over, the type switched already.
    Deferred,
    /// On its way up, on a Peacekeeper (Shielded), `left` ticks to go: `ModeToggleDef::ticks` for a raise that
    /// begins in the next Modes step.
    Raising { left: u32 },
    /// All the way up, on a Peacekeeper (Shielded).
    Raised,
    /// On its way down, on a Peacekeeper, `left` ticks to go.
    Lowering { left: u32 },
}

impl ShieldMode {
    /// How far up the shield is, from 0 (down) to 1 (up), with a toggle time of `toggle_ticks`: for drawing it.
    pub fn progress(self, toggle_ticks: u32) -> f32 {
        let ticks = toggle_ticks.max(1) as f32;
        match self {
            ShieldMode::Lowered | ShieldMode::Deferred => 0.0,
            ShieldMode::Raising { left } => toggle_ticks.saturating_sub(left) as f32 / ticks,
            ShieldMode::Raised => 1.0,
            ShieldMode::Lowering { left } => left.min(toggle_ticks) as f32 / ticks,
        }
    }
}

/// What `o`'s Riot Shield is doing (module docs), from its type and how far up it is, and whether its attack holds a
/// raise back (`toggle::toward`: a shield off the ground has begun, so a lowering never waits); `None` for an object
/// without one.
pub fn mode(o: &Object) -> Option<ShieldMode> {
    let shield = o.riot_shield()?;
    let def = toggle::def_of(o)?;
    let ticks = def.ticks;
    let raising = o.kind == def.forms[1];
    let there = if raising { shield.up >= ticks } else { shield.up == 0 };
    Some(match (toggle::toward(o, there, shield.up > 0), raising) {
        (Toward::There, true) => ShieldMode::Raised,
        (Toward::There, false) => ShieldMode::Lowered,
        (Toward::Waits, _) => ShieldMode::Deferred,
        (Toward::Goes, true) => ShieldMode::Raising {
            left: ticks.saturating_sub(shield.up),
        },
        (Toward::Goes, false) => ShieldMode::Lowering {
            left: shield.up.min(ticks),
        },
    })
}

impl StateHash for RiotShield {
    /// As an `Option` of how far up it is, `None` all the way down: a shield that is down hashes as it did before the
    /// two types, so only a game that raises one hashes otherwise.
    fn hash(&self, h: &mut StateHasher) {
        let RiotShield { up } = *self;
        match up {
            0 => h.tag(0),
            up => {
                h.tag(1);
                up.hash(h);
            }
        }
    }
}

#[cfg(test)]
mod tests;
