//! Objects that change their kind in place — one object through every transformation. A Drone
//! deploying into a Beacon (`factions/colonists/economy.md > Beacon Deployment`), a Beacon warping in a
//! building (`factions/colonists/economy.md > Warp In`), a Legionnaire pressed to convert its weapon
//! (`factions/colonists/units/weapon_conversion.md`; its type switches at the press) and a
//! Peacekeeper raising or lowering its Riot Shield each stay the same object, with the same `ObjectId`, so
//! selections, control groups, rally points and the fog's records keep it (the Drone unit itself transforms into the
//! Beacon in place).
//!
//! [`Sim::change_kind`] is the one place an object's kind changes. `capabilities::fresh` is what an object of a
//! kind starts with, for a new object (`Sim::insert_object`) and a changed one alike, so the two can't drift apart.
//!
//! A Tunnel's tier changes in place the same way (one Tunnel type, whose objects carry their tier):
//! [`Sim::set_tier`].

use super::Sim;
use super::capabilities::{self, CAPABILITIES, KindChange};
use crate::augmentation::{self, Research};
use crate::construction;
use crate::defs::{Category, ObjectKind};
use crate::events::SimEvent;
use crate::ids::ObjectId;
use crate::object::Placement;
use crate::production;
use crate::tunnel;

impl Sim {
    /// Object `id` becomes a `kind`, placed at `placement` (`None` for a unit), and stays the same
    /// object. Returns whether it exists; nothing happens to an id that doesn't.
    ///
    /// - **Kept**: its id, owner and facing. Its position, unless it gets a placement: a tile-based object stands at
    ///   its placement's centre (`Placement::center`), and jumps there, as a teleport does (`prev_pos` too). Its HP, at
    ///   most the new kind's MaxHP, and its Shields, at most the new kind's MaxShields (`crate::shields`; full for an
    ///   object that had none, none for a kind without them): a transformation in progress sets its interpolated values
    ///   itself (`factions/colonists/economy.md > Beacon Deployment > HP/Shields Interpolation`), and a Weapon
    ///   Conversion's forms have the same maxima (`crate::conversion`). A conversion or a transformation under way is
    ///   its caller's to end.
    /// - **Its Augmentations** (`factions/cults/augmentation.md > Persistence`): kept
    ///   through a change to a kind that can have them (`augmentation::is_augmentable`: a trained unit inherits its
    ///   Recruit's AugmentationState unchanged), lost through a change to any other (if augmented Recruits are
    ///   consumed to produce a vehicle, their Augmentations are lost). The new kind's MaxHP that its HP stays within
    ///   is the one with those it keeps (`Object::max_hp_with`).
    /// - **Capabilities**, rebuilt from the new kind's definition (`capabilities::of_kind`, each capability's
    ///   `Capability::on_change_kind`): one the old kind had with
    ///   the same definition keeps its state, the others start as on a new object, and those the new kind lacks go. So
    ///   a unit that stays a unit keeps its orders and its move (Orders are kept), and plans its
    ///   path again if it walks on another grid. A unit that keeps an attack keeps what it engages (its order's
    ///   target); with another weapon in hand, its attack sequence starts again, the new weapon ready, and with the
    ///   same one it goes on as it was, a shot or a reload included. The weapon in hand is the
    ///   form's (`combat::weapon`), which a pending Weapon Conversion holds (`Object::conversion`): a Legionnaire
    ///   whose type a press switches keeps its weapon, and its attack, until its conversion ends
    ///   (`conversion::hold_form`); the Riot Shield's two types have the same weapon, as only the shield sets them
    ///   apart. A Riot Shield that the new kind shares keeps how far up it is,
    ///   whose speed its caller settles (`riot_shield`); one that goes takes its slowdown with it.
    /// - **Paid state is never lost**: a production queue or a construction the new kind has no place for is
    ///   refunded first, as when the object leaves the game (`Sim::refund_production`, `Sim::refund_constructors`).
    /// - A [`SimEvent::KindChanged`] (after the refunds' events).
    ///
    /// The new kind counts from the change on, its footprint and its capabilities included (the object is
    /// the target kind from the first frame); a caller whose object isn't functional yet (a building warping in)
    /// holds those back itself, and keeps its `Object::transform` (`sim/transform.rs`: a Warp In and its cancel).
    /// Phase 5b brings the grids up to date with the footprint, so a kind changes before it, in the commands phase
    /// or in a step right after 5a, or the caller syncs them (`paths::sync`). Map resources never change kind.
    pub(crate) fn change_kind(&mut self, id: ObjectId, kind: ObjectKind, placement: Option<Placement>) -> bool {
        let Some(o) = self.objects.get(&id) else {
            return false;
        };
        let from = o.kind;
        let (old, new) = (from.def(), kind.def());
        debug_assert!(
            old.category != Category::Resource && new.category != Category::Resource,
            "map resources never change kind: {from:?} to {kind:?}"
        );
        debug_assert_eq!(
            new.tile_size().is_some(),
            placement.is_some(),
            "a tile-based kind has a placement, a unit none: {kind:?}"
        );
        // A unit walks on the new kind's grid from the change on, and a behaviour or a command may read it before
        // the next grid sync: it is built here if the unit is the first on it (`paths`).
        self.cover_kind(kind);
        let keeps_production = production::kept_through_change(from, kind);
        let keeps_constructor = construction::kept_through_change(from, kind);
        if !keeps_production {
            self.refund_production(id);
        }
        if !keeps_constructor {
            self.refund_constructors(&[id]);
        }
        let tick = self.tick;
        let mut fresh = capabilities::of_kind(&self.objects, kind, placement.as_ref(), tick);
        let Some(o) = self.objects.get_mut(&id) else {
            return false;
        };
        let change = KindChange { from, to: kind, tick };
        for capability in CAPABILITIES {
            capability.on_change_kind(o, &mut fresh, &change);
        }
        // Its HP within the new kind's MaxHP with the Augmentations it keeps, which its capabilities settled.
        let increments = o.augmentation.increments(Research::new(&self.players).levels_of(o));
        o.kind = kind;
        if let Some(placement) = &placement {
            o.pos = placement.center();
            o.prev_pos = o.pos;
        }
        o.placement = placement;
        let max_hp = new.max_hp.map(|max| augmentation::max_hp_of(max, increments));
        o.hp = max_hp.map(|max| o.hp.map_or(max, |hp| hp.min(max)));
        o.shields = (new.max_shields).map(|max| o.shields.map_or(max, |shields| shields.min(max)));
        o.resource = None;
        self.events.push(SimEvent::KindChanged { id, from, to: kind });
        true
    }

    /// Object `id`, a Tunnel, goes to tier `tier` in place (`tunnel::set_tier`: its MaxHP becomes
    /// the tier's and the damage it has taken stays): an upgrade's completion (slice,
    /// `sim/upgrades.rs`), and `DebugCommand::SetTier`, whose gate checks the tier. An upgrade under way ends with it,
    /// unrefunded: the Tunnel is at the tier it goes to. Nothing for an object that isn't a Tunnel, or a tier its table
    /// hasn't.
    pub(crate) fn set_tier(&mut self, id: ObjectId, tier: u8) {
        let Some(o) = self.objects.get_mut(&id) else {
            return;
        };
        if tunnel::set_tier(o, tier)
            && let Some(state) = &mut o.tunnel
            && state.operation.and_then(tunnel::Operation::upgrade_to).is_some()
        {
            state.operation = None;
        }
    }
}

#[cfg(test)]
mod tests;
