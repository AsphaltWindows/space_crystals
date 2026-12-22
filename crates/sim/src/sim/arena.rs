//! The start of a fight (`core/arena.md > Setup`; `crate::scenario::arena`): what [`Sim::try_new`] gives each side
//! beyond creating its objects, as a map's are created, complete and in operation. Its research and its empty bank
//! come first, so that every effect a unit's creation takes from research follows; then each object's facing, energy,
//! Augmentations and a Tunnel's tier, and the occupants of its structures, taken in as a unit that walks in is, a
//! Tunnel's into its side's Network.

use super::Sim;
use super::gate::Reject;
use crate::augmentation::{self, Augmentation, Research};
use crate::defs::ObjectKind;
use crate::energy;
use crate::holding;
use crate::ids::ObjectId;
use crate::network::{self, Place};
use crate::player::Banks;
use crate::scenario::arena::radians;
use crate::scenario::{ArenaObject, ArenaStart};
use crate::tunnel;

impl Sim {
    /// `core/arena.md > Setup`, In-fight purchases are free: in a fight (`SimConfig::purchases_free`), a kind the Arena
    /// doesn't let a side place (`scenario::arena::placeable`) is refused with [`Reject::NotInArena`].
    pub(super) fn check_buildable(&self, kind: ObjectKind) -> Result<(), Reject> {
        if self.config.purchases_free && !crate::scenario::arena::placeable(kind) {
            return Err(Reject::NotInArena(kind));
        }
        Ok(())
    }

    /// `core/arena.md > Setup`, Research per side and A side starts with no resources: side `n`'s techs are player
    /// `n`'s, and every bank is at 0. Before any object is created.
    pub(super) fn start_sides(&mut self, start: &ArenaStart) {
        for (player, side) in self.players.iter_mut().zip(&start.sides) {
            player.techs = side.techs.clone();
            player.set_banks(Banks::default());
        }
    }

    /// `core/arena.md > Setup`, Placement by hand: each object as its side placed it (`placed`, with its id): a unit's
    /// facing, a caster's energy, a Cults unit's Augmentations and a Tunnel's tier (`tunnel::set_tier`, its HP at its
    /// MaxHP); then the occupants of each, created at its structure's centre with their energy and Augmentations
    /// ([`Sim::occupy`]), once every Tunnel is at its tier, since a unit in the Network passes by any Tunnel of its
    /// side. An aircraft needs nothing: a new one is in the air, fully armed. After the objects are created and before
    /// the grids are built (`Sim::settle_start`).
    pub(super) fn place(&mut self, placed: &[(ObjectId, &ArenaObject)]) {
        for &(id, object) in placed {
            if let Some(o) = self.objects.get_mut(&id) {
                if o.def().unit.is_some() {
                    o.facing = radians(object.facing);
                    o.prev_facing = o.facing;
                }
                if let Some(tier) = object.tunnel_tier() {
                    tunnel::set_tier(o, tier);
                }
            }
            self.set_up(id, object.energy, object.augmentation);
        }
        for &(id, object) in placed {
            for occupant in &object.occupants {
                self.occupy(id, occupant.kind, occupant.energy, occupant.augmentation);
            }
        }
    }

    /// Object `id`'s energy at `energy` points (`None` keeps its kind's start; never above its maximum,
    /// [`energy::max_of`]), and its Augmentations `augmentation` (`augmentation::set`, its HP following its MaxHP).
    fn set_up(&mut self, id: ObjectId, energy: Option<u32>, augmentation: Augmentation) {
        let research = Research::new(&self.players);
        let Some(o) = self.objects.get_mut(&id) else {
            return;
        };
        if let (Some(points), Some(max)) = (energy, energy::max_of(o)) {
            o.energy = Some(points.saturating_mul(energy::ONE).min(max));
        }
        augmentation::set(o, augmentation, research);
    }

    /// A unit of `kind` created in `building`, its owner's, and taken in by the entry's checks and steps
    /// (`sim/network/entries.rs`): the building admits it (`holding::admits`) and has room ([`Sim::room`]), its
    /// energy and Augmentations are set, its shield lowered where it fires from inside, and it goes off the map into
    /// the building. A Tunnel's occupants go into its owner's Network instead, where any of the owner's Tunnels lets
    /// them through (`network::admits`, by its tier's Transit), with no room to count, free to leave at once as a
    /// unit produced inside is (`Held::entered`: **Placeholder (not in the design: whether a unit placed in the
    /// Network waits out the transit delay)**). None is created where the checks fail, which validation reports.
    fn occupy(&mut self, building: ObjectId, kind: ObjectKind, energy: Option<u32>, augmentation: Augmentation) {
        let Some(b) = self.objects.get(&building) else {
            return;
        };
        let (owner, pos) = (b.owner, b.pos);
        let network = tunnel::def_of(b.kind).is_some();
        let admitted = match network {
            true => (self.objects.values())
                .any(|t| t.owner == owner && t.tunnel.is_some() && network::admits(t, kind).is_ok()),
            false => holding::admits(b, kind).is_ok() && self.room(building) > 0,
        };
        if !admitted {
            return;
        }
        let unit = self.insert_object(kind, owner, pos, None, None);
        self.set_up(unit, energy, augmentation);
        if network {
            self.take_off_map(unit, Place::Network, false);
        } else {
            self.lower_shield_to_fire(unit, building);
            self.take_off_map(unit, Place::Building(building), true);
        }
    }
}
