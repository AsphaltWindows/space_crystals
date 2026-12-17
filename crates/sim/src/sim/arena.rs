//! The start of a fight (`core/arena.md > Setup`; `crate::scenario::arena`): what [`Sim::try_new`] gives each side
//! beyond creating its objects, as a map's are created, complete and in operation. Its research and its empty bank
//! come first, so that every effect a unit's creation takes from research follows; then each object's facing, energy
//! and Augmentations, and the occupants of its structures, taken in as a unit that walks in is.

use super::Sim;
use crate::augmentation::{self, Augmentation, Research};
use crate::defs::ObjectKind;
use crate::energy;
use crate::holding;
use crate::ids::ObjectId;
use crate::network::Place;
use crate::player::Banks;
use crate::scenario::arena::radians;
use crate::scenario::{ArenaObject, ArenaStart};

impl Sim {
    /// `core/arena.md > Setup`, Research per side and A side starts with no resources: side `n`'s techs are player
    /// `n`'s, and every bank is at 0. Before any object is created.
    pub(super) fn start_sides(&mut self, start: &ArenaStart) {
        for (player, side) in self.players.iter_mut().zip(&start.sides) {
            player.techs = side.techs.clone();
            player.set_banks(Banks::default());
        }
    }

    /// `core/arena.md > Setup`, Placement by hand: object `id` as its side placed it (`placed`): a unit's facing, a
    /// caster's energy, a Cults unit's Augmentations, and a structure's occupants, each created at its centre and taken
    /// in (`Place::Building`) with its energy and Augmentations, a Peacekeeper's shield lowered as one walking in
    /// lowers it. An aircraft needs nothing: a new one is in the air, fully armed. After the objects are created and
    /// before the grids are built (`Sim::settle_start`).
    pub(super) fn place(&mut self, id: ObjectId, placed: &ArenaObject) {
        if let Some(object) = self.objects.get_mut(&id)
            && object.def().unit.is_some()
        {
            object.facing = radians(placed.facing);
            object.prev_facing = object.facing;
        }
        self.set_up(id, placed.energy, placed.augmentation);
        for occupant in &placed.occupants {
            self.occupy(id, occupant.kind, occupant.energy, occupant.augmentation);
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
    /// the building. None is created where the checks fail, which validation reports.
    fn occupy(&mut self, building: ObjectId, kind: ObjectKind, energy: Option<u32>, augmentation: Augmentation) {
        let Some(b) = self.objects.get(&building) else {
            return;
        };
        if holding::admits(b, kind).is_err() || self.room(building) == 0 {
            return;
        }
        let (owner, pos) = (b.owner, b.pos);
        let unit = self.insert_object(kind, owner, pos, None, None);
        self.set_up(unit, energy, augmentation);
        self.lower_shield_to_fire(unit, building);
        self.take_off_map(unit, Place::Building(building), true);
    }
}
