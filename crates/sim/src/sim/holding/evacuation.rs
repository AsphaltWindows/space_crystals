//! Evacuation of a destroyed building's units (`factions/cults/economy.md > Cults Building Mechanics > Evacuation on
//! Destruction`).
//!
//! It is part of the one way objects leave the game (`Sim::remove_objects`): the units inside a building that goes are
//! read before anything else of the removal, and its finished entry taken off its queue ([`Sim::evacuations`]), then
//! put on the map once the building has gone ([`Sim::evacuate`]), in the same tick, so before the defeat check judges
//! their owner (`sim/phase.rs`). The grids catch up with the footprint that went only after the removal
//! (`paths::sync`), so a unit's spot is checked against the terrain alone, which is all that lies under a footprint.
//!
//! - **Where** ([`Sim::footprint_spot`]): the footprint's tiles in a fixed order, row by row from its north-west tile,
//!   west to east (`Placement::tiles`), each unit on the centre of the next tile, round again when there are more
//!   units than tiles: of ten Recruits in an Armory (3 × 2 tiles), two on each of the first four tiles and one on each
//!   of the last two. A tile whose terrain the unit can't stand on (`nav::box_on_terrain`) is passed over, so no unit
//!   lands on terrain it can't stand on, and none starts outside the footprint. **Placeholder (not in the design: how
//!   the units spread over the footprint)**: the design has them spread over it, with no placement order.
//! - **Where a vehicle stood** (`OnDestroyed::EvacuateWhereStood`; `systems/mechanics/garrisoning.md > Garrison
//!   vehicle`; [`Sim::stood_spot`]): its passengers, longest aboard first, each on the centre of the next cell of a
//!   grid laid over its Silhouette where it stood, as near square as the Silhouette allows, one cell per passenger.
//!   A cell whose terrain the unit can't stand on gives way to the vehicle's centre, and a unit that can stand on
//!   neither is removed. **Placeholder (not in the design: how the units spread over the area it occupied)**.
//! - **Overlaps** are the movement's (`systems/units.md > Ground Collision > Units that already overlap`): units that
//!   overlap as a unit's turn begins don't block each other (`movement::space`), and each idle one steps off another
//!   until they are apart (`movement::separate`), from the first movement phase after the removal on.
//! - **As what**: as they are, the units an entry reserved too, as Recruits (the refunds of `Sim::remove_objects` come
//!   between); the unit a finished training was letting out as its new type ([`Sim::evacuate`], `Sim::train`), and the
//!   one a finished augmentation order was letting out augmented (`Sim::augment`): **Placeholder (not in the design: an
//!   augmentation finished and waiting for the doorway as its building goes)**, read as a training is (its training was
//!   complete), unrefunded. Each stands where it is put, facing as it did, idle, with a `SimEvent::Evacuated`.

use glam::Vec2;

use crate::defs::ObjectKind;
use crate::defs::OnDestroyed;
use crate::events::SimEvent;
use crate::ids::ObjectId;
use crate::math;
use crate::nav;
use crate::object::Placement;
use crate::paths;
use crate::production::QueueEntry;
use crate::shape::Shape;
use crate::sim::Sim;
use crate::units::{SU_PER_GU, TilePos};

/// The units of one building that is about to leave the game ([`Sim::evacuations`]), as it is before it goes.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::sim) struct Evacuation {
    building: ObjectId,
    area: Area,
    /// Its units, longest inside first (`Sim::held_in`), in the order they take the footprint's tiles, but for those
    /// its finished entry consumes ([`Finished::consumed`]).
    units: Vec<ObjectId>,
    /// Its front entry, if that was finished.
    finished: Option<Finished>,
}

/// The entry a building's front had finished as the building went (comes out trained): its first reserved unit, waiting
/// for the doorway (`Sim::ready_to_leave`), comes out as the entry makes it (`Sim::complete`): a training's as the unit
/// it trains, the others it reserved going into it (`Sim::train`), an augmentation order's augmented, a Release's as it
/// is.
/// Where an evacuation's units come out ([`Evacuation`]).
#[derive(Clone, Debug, PartialEq)]
enum Area {
    /// Inside a building's former footprint.
    Footprint(Placement),
    /// Over the Silhouette of a vehicle where it stood: its centre, facing and half extents.
    Stood { pos: Vec2, facing: f32, half: Vec2 },
}

#[derive(Clone, Debug, PartialEq)]
struct Finished {
    unit: ObjectId,
    entry: QueueEntry,
    consumed: Vec<ObjectId>,
}

impl Evacuation {
    /// Whether `unit` is among the units it lets out.
    pub(in crate::sim) fn holds(&self, unit: ObjectId) -> bool {
        self.units.contains(&unit)
    }
}

impl Sim {
    /// The units inside the buildings among `gone` that hold units, as the buildings are before they go, in id order of
    /// the buildings, each building's longest inside first: the units its queue's entries reserved and the ones ejected
    /// and not out yet among them (`factions/cults/economy.md > Cults Building Mechanics > Evacuation on Destruction`).
    /// A pool producer's front entry, if finished, leaves its queue here, unrefunded ([`Sim::finished_entry`]);
    /// `Sim::remove_objects` refunds the others after this, in full, and their units come out as they went in.
    pub(in crate::sim) fn evacuations(&mut self, gone: &[ObjectId]) -> Vec<Evacuation> {
        if self.held.is_empty() {
            return Vec::new();
        }
        let mut evacuations = Vec::new();
        for &id in gone {
            let Some(holder) = self.objects.get(&id) else {
                continue;
            };
            let area = match holder.def().hold.map(|hold| hold.on_destroyed) {
                Some(OnDestroyed::EvacuateFootprint) => holder.placement.map(Area::Footprint),
                Some(OnDestroyed::EvacuateWhereStood) => (holder.def().half_extents()).map(|half| Area::Stood {
                    pos: holder.pos,
                    facing: holder.facing,
                    half,
                }),
                Some(OnDestroyed::Die) | None => None,
            };
            let Some(area) = area else {
                continue;
            };
            let aboard = matches!(area, Area::Stood { .. });
            let finished = self.finished_entry(id);
            let consumed = finished.as_ref().map_or(&[][..], |finished| &finished.consumed[..]);
            let inside = if aboard { self.passengers(id) } else { self.held_in(id) };
            let units: Vec<ObjectId> = (inside.into_iter())
                .map(|held| held.object.id)
                .filter(|unit| !consumed.contains(unit))
                .collect();
            if !units.is_empty() {
                evacuations.push(Evacuation {
                    building: id,
                    area,
                    units,
                    finished,
                });
            }
        }
        evacuations
    }

    /// Pool producer `building`'s front entry, if it is finished, its unit waiting for the doorway (the producers'
    /// step, `sim/producers/pool.rs`), leaves its queue without a refund: its training was complete, and so was an
    /// augmentation order (module docs); a Release's unit comes out as it is, as it was
    /// leaving. `None` for an entry not finished (`Sim::refund_production` refunds it), and for any other building.
    fn finished_entry(&mut self, building: ObjectId) -> Option<Finished> {
        let o = self.objects.get_mut(&building)?;
        let def = o.def().structure.as_ref()?.production.as_ref()?;
        let production = o.production.as_mut()?;
        if !production.status(def, None)?.waiting {
            return None;
        }
        let (entry, reserved) = production.release()?;
        let (&unit, consumed) = reserved.split_first()?;
        Some(Finished {
            unit,
            entry,
            consumed: consumed.to_vec(),
        })
    }

    /// The units of `evacuations` come out inside their buildings' former footprints, which have left the game,
    /// building by building, all in this call (module docs): each at the first tile from the next one in the
    /// footprint's order where it stands as what it comes out as ([`Sim::footprint_spot`]), facing as it did, idle, a
    /// finished training's unit trained into its new type there (`Sim::train`, a `SimEvent::KindChanged`), a finished
    /// augmentation order's augmented (`Sim::augment`), each with a `SimEvent::Evacuated`. **Placeholder (not in the design: a footprint none of whose tiles a unit can stand on,
    /// whose terrain was buildable but isn't passable for it)**: the unit leaves the game (`Sim::remove_held`), with
    /// the units it would have consumed.
    pub(in crate::sim) fn evacuate(&mut self, evacuations: &[Evacuation]) {
        for evacuation in evacuations {
            let building = evacuation.building;
            let tiles: Vec<TilePos> = match &evacuation.area {
                Area::Footprint(placement) => placement.tiles().collect(),
                Area::Stood { .. } => Vec::new(),
            };
            let mut next = 0;
            for (n, &unit) in evacuation.units.iter().enumerate() {
                let Some(held) = self.held.get(&unit) else {
                    continue;
                };
                let finished = evacuation.finished.as_ref().filter(|finished| finished.unit == unit);
                let kind = finished
                    .and_then(|finished| finished.entry.unit())
                    .unwrap_or(held.object.kind);
                let facing = math::facing_vector(held.object.facing);
                let spot = match &evacuation.area {
                    Area::Footprint(placement) => (0..tiles.len()).map(|i| (next + i) % tiles.len()).find_map(|i| {
                        let spot = self.footprint_spot(kind, facing, placement, tiles[i])?;
                        Some((i, spot))
                    }),
                    &Area::Stood {
                        pos,
                        facing: turned,
                        half,
                    } => {
                        let cell = self.stood_spot(kind, facing, (pos, turned, half), n, evacuation.units.len());
                        cell.map(|spot| (n, spot))
                    }
                };
                let Some((tile, pos)) = spot else {
                    let consumed = finished.map_or(&[][..], |finished| &finished.consumed[..]);
                    self.remove_held(&[&[unit][..], consumed].concat());
                    continue;
                };
                next = tile + 1;
                if !self.put_on_map(unit, pos, facing) {
                    continue;
                }
                if let Some(finished) = finished {
                    self.complete(unit, finished.entry, &finished.consumed);
                }
                self.events.push(SimEvent::Evacuated { unit, building });
            }
        }
    }

    /// Where a unit of `kind` facing `facing` stands on `tile` of the footprint `placement` (module docs): the tile's
    /// centre, moved in as far as it takes for the unit's box to lie inside the footprint (along an axis on which the
    /// box is longer than the footprint, at the footprint's middle; no type the design's buildings hold is), if the
    /// terrain under the box is all ground the unit's grid lets it stand on (`nav::box_on_terrain`). The box is
    /// the bounding box of its Silhouette as it faces (`Shape::bound_half`), a Seeker's turned with it. `None`
    /// if it isn't, or `kind` is no unit.
    /// Where the `n`-th of `count` units of a vehicle's, a unit of `kind` facing `facing`, comes out over the vehicle
    /// that stood at `stood`, its centre, facing and half extents (module docs): the centre of its cell of the grid
    /// over the vehicle's Silhouette, else the vehicle's centre; `None` where it can stand on neither.
    fn stood_spot(
        &self,
        kind: ObjectKind,
        facing: Vec2,
        (pos, turned, half): (Vec2, f32, Vec2),
        n: usize,
        count: usize,
    ) -> Option<Vec2> {
        let def = kind.def();
        let (unit, silhouette) = (def.unit.as_ref()?, def.silhouette()?);
        let own = Shape::silhouette(kind, Vec2::ZERO, math::vector_angle(facing)).bound_half();
        let count = count.max(1);
        let cols = ((count as f32 * half.x / half.y.max(f32::EPSILON)).sqrt().ceil() as usize).clamp(1, count);
        let rows = count.div_ceil(cols);
        let (col, row) = (n % cols, n / cols);
        let local = Vec2::new(
            half.x * (2.0 * (col as f32 + 0.5) / cols as f32 - 1.0),
            half.y * (2.0 * (row as f32 + 0.5) / rows as f32 - 1.0),
        );
        let ahead = math::facing_vector(turned);
        let across = Vec2::new(-ahead.y, ahead.x);
        let cell = pos + ahead * local.x + across * local.y;
        let grid = paths::unit_grid(self.nav.nav(), unit, silhouette);
        let stands = |spot: Vec2| grid.is_none_or(|grid| nav::box_on_terrain(grid, own, spot));
        [cell, pos].into_iter().find(|&spot| stands(spot))
    }

    fn footprint_spot(&self, kind: ObjectKind, facing: Vec2, placement: &Placement, tile: TilePos) -> Option<Vec2> {
        let def = kind.def();
        let (unit, silhouette) = (def.unit.as_ref()?, def.silhouette()?);
        let half = Shape::silhouette(kind, Vec2::ZERO, math::vector_angle(facing)).bound_half();
        let size = Vec2::new(placement.w as f32, placement.h as f32) * SU_PER_GU;
        let (lo, hi) = (
            placement.origin.corner() + half,
            placement.origin.corner() + size - half,
        );
        let (centre, middle) = (tile.center(), placement.center());
        let inside = |axis: usize| match lo[axis] <= hi[axis] {
            true => centre[axis].max(lo[axis]).min(hi[axis]),
            false => middle[axis],
        };
        let spot = Vec2::new(inside(0), inside(1));
        // Its grid by its size class, which its Silhouette gives, however it is turned.
        let grid = paths::unit_grid(self.nav.nav(), unit, silhouette);
        grid.is_none_or(|grid| nav::box_on_terrain(grid, half, spot))
            .then_some(spot)
    }
}
