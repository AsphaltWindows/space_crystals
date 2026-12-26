//! The units' modes in a game: what an ability command does to the
//! units it goes to ([`Sim::use_ability`]), and the Modes step of the tick ([`Sim::step_modes`], `docs/architecture/tick-pipeline.md >
//! Tick pipeline`), which takes every mode under way one tick on: a Riot Shield going up or down (`riot_shield`) and
//! a Weapon Conversion (`conversion`). A mode isn't an order (`docs/architecture/tick-pipeline.md > Tick pipeline`): an
//! ability leaves the units' orders as they are.
//!
//! **A toggle sets a target state** (`factions/colonists/units/weapon_conversion.md > A toggle sets a target form`,
//! `factions/gdo/units/peacekeeper.md > Riot Shield > Two unit types`; the rule is `crate::toggle`'s): the
//! Legionnaires' Convert and the Peacekeeper's Riot Shield switch the unit's type at the press, through
//! [`Sim::change_kind`] ([`Ability::switched_kind`]), and leave what the unit has in the world, its weapon or its
//! shield, to the mode's own state, which the Modes step then works toward the type
//! (`docs/architecture/object-model-state.md > Object model > Type and form`). So the type is what the player commands,
//! and a press reaches the units as they are now. A unit Firing or in Cooldown (`combat::mid_attack`: the phases that
//! can't be interrupted) finishes them first (the press is deferred, not rejected): the first Modes step after its
//! Cooldown's last tick, before the Reloading that followed has run a tick, starts its conversion, or its shield up, as
//! a press in that tick would.
//!
//! **A tank's toggle** (`Ability::Sludge`, `Ability::Cover`; `crate::patches`) switches no type: it sets the
//! tank's toggle at the press, which nothing defers, the unit having no attack (a toggle keeps the unit's orders and
//! can't be queued, as a mode switch does, `factions/syndicate/units/shadebringer.md > Placeholder stats`).

use super::Sim;
use crate::augmentation::Research;
use crate::command::Ability;
use crate::defs::{ObjectKind, OnSelfEffect};
use crate::ids::ObjectId;
use crate::kept_reloads::Clock;
use crate::network::Place;
use crate::refract::{self, RefractEnd};
use crate::{patches, surge, toggle};

impl Ability {
    /// The type a unit of type `kind` switches to at the press of this ability, if it does (module docs): a Convert
    /// flips a Legionnaire's (`toggle::converts_to`: R flips the unit's target form), a raise or a lowering of the
    /// Riot Shield makes a Peacekeeper the type it asks for, if it is the other one (`toggle::toggled_kind`).
    /// `None` for Set Drop-off Location, a Buy, a Mirage and a tank's toggle, and for a unit without the ability. What
    /// the client shows of a press before the sim has it.
    pub fn switched_kind(self, kind: ObjectKind) -> Option<ObjectKind> {
        match self {
            Ability::RiotShield { raise } => toggle::toggled_kind(kind, raise),
            Ability::SetDropOff(_)
            | Ability::Buy
            | Ability::CancelPurchase
            | Ability::Mirage
            | Ability::Sludge { .. }
            | Ability::Cover { .. }
            | Ability::Amplify
            | Ability::Payload { .. }
            | Ability::CastOn { .. }
            | Ability::CastSelf { .. }
            | Ability::PhaseAnchor { .. }
            | Ability::PhaseShift => None,
            Ability::Convert => toggle::converts_to(kind),
        }
    }

    /// Whether using it ends its unit's Refract (`crate::refract`; `systems/mechanics/refract.md > Rules`): every
    /// ability but Refract itself and a toggle switched off.
    fn ends_refract(self) -> bool {
        !matches!(
            self,
            Ability::CastSelf {
                spell: OnSelfEffect::Refract
            } | Ability::Sludge { on: false }
                | Ability::Cover { on: false }
        )
    }
}

impl Sim {
    /// `Command::Ability`, checked by the gate (`gate/orders.rs`: `units` are the player's own units that have the
    /// ability): each of them uses `ability`, at once, in id order. A toggle switches the unit's type (module docs): a
    /// Riot Shield's from where it is, a Legionnaire's keeping the form it has (`toggle::hold`: its weapon
    /// and its attack go on as they are) until the Modes step changes it, a conversion that hasn't started and whose
    /// form is the type again being over. A worker's AssignedDropOff changes. A Buy
    /// starts each unit's purchase, paid at the press (`Sim::buy`), until its owner's bank can't pay for one. A
    /// Mirage is each unit's cast (`Sim::cast_mirage`). A tank's toggle goes on or off (`patches::switch`), the
    /// unit's orders kept. A targeted unit cast is
    /// its one caster's, within range (`Sim::cast_on`), its orders kept, once its cast source faces the target
    /// (`Sim::cast_at_once`); a cast on itself each unit's
    /// (`Sim::cast_self`), its orders kept but by a Stasis, which drops them (`Sim::stasis`), and so are an anchor's
    /// launch (`Sim::launch_anchor`) and the teleport to it (`Sim::phase_shift`). Any but Refract and a toggle switched
    /// off ends the unit's Refract first (`crate::refract`).
    pub(super) fn use_ability(&mut self, units: &[ObjectId], ability: Ability) {
        for &id in units {
            if ability.ends_refract()
                && let Some(o) = self.objects.get_mut(&id)
            {
                refract::end(o, RefractEnd::Ability, &mut self.events);
            }
            if ability == Ability::Mirage {
                self.cast_mirage(id);
                continue;
            }
            if let Ability::CastOn { spell, target } = ability {
                // The gate took it: within range, with the energy. A cast source with a turn rate may make it wait.
                self.cast_at_once(id, spell, target);
                continue;
            }
            if let Ability::CastSelf { spell } = ability {
                // The gate took it: ready, with the energy. A Stasis on itself drops its orders (`Sim::stasis`).
                let _ = self.cast_self(id, spell);
                continue;
            }
            if let Ability::PhaseAnchor { at } = ability {
                // The gate took it: ready, none in flight, with the energy, toward a point on the map.
                let _ = self.launch_anchor(id, at);
                continue;
            }
            if ability == Ability::PhaseShift {
                // The gate took it: its anchor in flight.
                let _ = self.phase_shift(id);
                continue;
            }
            let Some(o) = self.objects.get_mut(&id) else {
                continue;
            };
            match ability {
                // Cast above, the unit's borrow free for the illusions it makes, and the targeted unit cast.
                Ability::Mirage
                | Ability::CastOn { .. }
                | Ability::CastSelf { .. }
                | Ability::PhaseAnchor { .. }
                | Ability::PhaseShift => {}
                // `factions/colonists/units/drone.md > Assigned Drop-off`.
                Ability::SetDropOff(node) => {
                    if let Some(worker) = &mut o.worker {
                        worker.drop_off = Some(node);
                    }
                }
                // `crate::stock`: paid at the press, its orders kept; served in id order until the bank can't
                // pay (the rule for queuing).
                Ability::Buy => {
                    if !self.buy(id) {
                        break;
                    }
                }
                // `crate::stock`: its last purchase off, refunded in full; its orders kept.
                Ability::CancelPurchase => self.cancel_purchase(id),
                // `crate::surge`: the next surge uses the whole pool; the unit's orders go on.
                Ability::Amplify => surge::amplify(o),
                // `crate::blight`: the next missile's payload; the unit's orders go on.
                Ability::Payload { blight } => crate::blight::switch(o, blight),
                // `crate::patches`: one rule for both toggles.
                Ability::Sludge { .. } | Ability::Cover { .. } => {
                    if let Some((kind, on)) = ability.toggle() {
                        patches::switch(o, kind, on);
                    }
                }
                Ability::RiotShield { .. } | Ability::Convert => {
                    let Some(kind) = ability.switched_kind(o.kind) else {
                        continue;
                    };
                    toggle::hold(o);
                    self.change_kind(id, kind, None);
                    if let Some(o) = self.objects.get_mut(&id) {
                        toggle::settle(o);
                    }
                }
            }
        }
    }

    /// The Modes step, for the objects before `first_new` (one created this tick starts in the next), in id order: a
    /// Riot Shield goes one tick on toward its unit's type (`toggle::step`), and a Weapon Conversion takes its
    /// next frame, or, its frames done, gives the unit its other form, or starts toward the unit's type
    /// (`toggle::step`); a raise or a conversion waits while the unit is Firing or in Cooldown (module docs).
    /// After the commands, so that a press counts from its own tick; before 5a, so that the behaviours, the movement
    /// and the combat of the tick all see the mode it leaves, and a converted unit fights with its new weapon from the
    /// first phase of the tick. Neither changes a kind: the types changed at the press.
    pub(super) fn step_modes(&mut self, first_new: ObjectId) {
        let clock = Clock {
            now: self.tick,
            research: Research::new(&self.players),
        };
        toggle::step(&mut self.objects, first_new, clock);
        // A shield lowered as its unit went into a building that it fires from goes on down inside
        // (`Sim::lower_shield_to_fire`): only a Riot Shield goes into a building under way, so only a reversible
        // switch steps there.
        let inside = (self.held.values_mut()).filter(|held| matches!(held.place, Place::Building(_)));
        for held in inside.filter(|held| held.object.riot_shield().is_some()) {
            toggle::step_one(&mut held.object, clock);
        }
    }
}

#[cfg(test)]
mod tests;
