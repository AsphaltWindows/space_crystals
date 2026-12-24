//! One unit's move against tiles and units — `docs/movement.md > 6.3`: lane seeking ([`World::lane`], in
//! `lanes`), then the rules after the sweep ([`World::resolve`]); of those, going around a standing or oncoming unit
//! is in `contact` ([`World::around`]).
//!
//! Every position this module returns passed [`World::is_free`], the exact predicates of invariants I1 and I2
//! (`docs/movement.md > 8`), against the tiles and against every unit at the position it has right now. Units are
//! committed one after another, so no two ever come to overlap, by construction (`docs/movement.md > 4`), but
//! those `space::blocks` lets through each other. When a candidate
//! fails that test (a rounding corner case), the unit stays where it is, which is free by induction.
//!
//! A unit whose Silhouette turns with its facing (`space::Body::oriented`) is tested in its turned shape, at
//! the facing its tick has turned it to so far ([`World::body`], [`World::mine`]); its turn is tried in `turn`
//! ([`World::turn`]). Its contacts are those of its shape, and so are those of a square box against it
//! (`space::contact`, `space::overlaps`); where such a contact leaves the move is the halving of [`World::up_to`].
//! Against the tiles it is its bounding box where that is clear, else the shape itself (`shape::Shape::clear_on`,
//! `shape::Shape::tile_contact`), which [`World::along_axis`] slides up to. A round unit (`space::Body::radius`) is
//! tested in its circle the same way (`space::Body::is_box`).

mod contact;
mod lanes;
mod straight;
mod turn;

use glam::Vec2;

use super::MoveCounters;
use super::space::{Body, Contact, Layer, blocks, contact, overlaps, resting};
use crate::defs::ContactStep;
use crate::mover::{Mover, Side};
use crate::nav::{self, NavGrid};
use crate::production::ExitDoor;
use crate::units::{SU_PER_GU, Tick};

#[cfg(test)]
use contact::turned_45;
pub(crate) use lanes::Lane;

/// What one unit's move sees: its tiles, its layer's units, itself.
pub(super) struct World<'a> {
    /// The grid of the unit's nav class; `None` for air units, which cross every tile.
    pub grid: Option<&'a NavGrid>,
    /// The grid of the unit's collision layer; `None` for air units, which collide with nothing.
    pub layer: Option<&'a Layer>,
    pub bodies: &'a [Body],
    /// The moving unit's index in `bodies`.
    pub me: usize,
    /// The contact step of the moving unit's base.
    pub contact: ContactStep,
    /// The exit doorway the moving unit is still in, if it is one a producer released and not yet clear of the
    /// footprint.
    pub door: Option<ExitDoor>,
    /// Scratch of [`World::lane`].
    pub lanes: &'a mut Vec<Lane>,
    pub counters: &'a mut MoveCounters,
    /// The moving unit as its tick has turned it so far: `bodies[me]`, with a Silhouette that turns with its
    /// facing turned to it ([`World::turn`]). It is what [`World::body`] returns and every move of the unit is tested
    /// in; `bodies[me]` stays as the tick began, which the exceptions of `space::blocks` read.
    pub mine: Body,
}

/// The unit that stops a sweep first.
#[derive(Copy, Clone, Debug)]
struct Hit {
    /// Index into `bodies`.
    index: usize,
    contact: Contact,
}

/// How one unit's tick went.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(super) struct Moved {
    pub pos: Vec2,
    /// The unit got on: it moved freely, slid, followed or stepped diagonally around its blocker. `false` when it
    /// stayed, only closed up to its blocker, or only stepped sideways (`Mover::blocked_ticks` counts these).
    pub forward: bool,
    /// The unit (index into `bodies`) that blocked the way to the steering target, if one did.
    pub blocker: Option<usize>,
    /// The step is one aside: along its blocker's face, or straight across to a lane. It doesn't get the
    /// unit on (`forward` is false), but it is how the unit gets round. A unit with momentum needs many ticks for
    /// it, and isn't blocked while it makes them (`super::follow`).
    pub aside: bool,
    /// The step is a slide along tiles: the way to the steering target ran into a blocked tile or the map's edge, and
    /// the step is what was left of it. A unit with momentum makes the move it asked for itself and meets the tile.
    pub slid: bool,
}

/// Whether `me` at `pos` overlaps no blocked tile of `grid` and stays on the map ([`World::fits`]).
pub(super) fn on_free_tiles(grid: &NavGrid, me: &Body, pos: Vec2) -> bool {
    // (G) In the open, a small box is clear of the tiles without a look at them. A turned or round Silhouette
    // where its bounding box isn't: the shape itself decides (`Shape::clear_on`).
    (me.half.max_element() <= SU_PER_GU && grid.open_around(pos))
        || if me.is_box() {
            nav::box_clear(grid, me.half, pos)
        } else {
            me.shape_at(pos).clear_on(grid)
        }
}

/// `(x, y)` turned 90° towards `side`. Right is clockwise on screen (+y is south), so units heading east step south.
pub(super) fn turned_90(d: Vec2, side: Side) -> Vec2 {
    match side {
        Side::Right => Vec2::new(-d.y, d.x),
        Side::Left => Vec2::new(d.y, -d.x),
    }
}

impl World<'_> {
    /// The moving unit, as its tick has turned it so far ([`World::mine`]).
    pub(super) fn body(&self) -> &Body {
        &self.mine
    }

    /// **The one collision exception against tiles**: for a unit still in the exit
    /// doorway of the building that released it, whether its box, with half extents `half`, may be at `to`, coming
    /// from `from`. That building's tiles don't block it, but for ground under them it can't stand on,
    /// every other blocked tile does (`ExitDoor::box_clear`), and it may only come out of the footprint
    /// (`ExitDoor::allows`). `None` for every other unit: the tiles block it as they are.
    fn door_free(&self, half: Vec2, from: Vec2, to: Vec2) -> Option<bool> {
        let door = self.door?;
        Some(door.allows(from, to, half) && self.grid.is_none_or(|grid| door.box_clear(grid, half, to)))
    }

    /// Whether the unit's box can travel from `pos` along `d` without entering a blocked tile or leaving the map.
    pub(super) fn tiles_free(&mut self, pos: Vec2, d: Vec2) -> bool {
        // A step out of a doorway is shorter than the box: where it ends decides.
        if let Some(free) = self.door_free(self.body().half, pos, pos + d) {
            return free;
        }
        let Some(grid) = self.grid else {
            return true;
        };
        self.counters.tile_sweeps += 1;
        // (G) In the open, a short move of a small box can't reach a solid tile.
        let reach = self.body().half.max_element() + d.abs().max_element();
        (reach <= SU_PER_GU && grid.open_around(pos))
            || nav::los(grid, self.body().half, pos, pos + d)
            // The bounding box of a turned or round Silhouette is wider than it at a corner: the shape decides.
            || (!self.body().is_box() && self.body().shape_at(pos).tile_contact(d, grid).is_none())
    }

    /// The first unit the box meets travelling from `pos` along `d`: the earliest contact, then the lowest id
    /// (`docs/movement.md > 6.3`).
    fn first_unit(&mut self, pos: Vec2, d: Vec2) -> Option<Hit> {
        let layer = self.layer?;
        if d == Vec2::ZERO {
            return None;
        }
        self.counters.unit_sweeps += 1;
        // Its shape as turned so far; the exceptions are read where its tick began.
        let (me, start) = (*self.body(), &self.bodies[self.me]);
        let (lo, hi) = (pos.min(pos + d) - me.half, pos.max(pos + d) + me.half);
        let mut best: Option<Hit> = None;
        let mut tests = 0;
        layer.near(lo, hi, |index| {
            let other = &self.bodies[index as usize];
            if other.id == me.id {
                return;
            }
            tests += 1;
            let Some(contact) = contact(&me, pos, d, other) else {
                return;
            };
            // The exceptions last: few of the units near a move are in its way (`blocks` is a box test more).
            if !blocks(start, other) {
                return;
            }
            let earlier = best.is_none_or(|b| {
                contact.t < b.contact.t || (contact.t == b.contact.t && other.id < self.bodies[b.index].id)
            });
            if earlier {
                best = Some(Hit {
                    index: index as usize,
                    contact,
                });
            }
        });
        self.counters.pair_tests += tests;
        best
    }

    /// Whether the unit's box at `pos` overlaps no blocked tile, stays on the map and overlaps no unit: the
    /// predicates of invariants I1 and I2.
    pub(super) fn is_free(&self, pos: Vec2) -> bool {
        self.is_free_for(self.me, pos)
    }

    /// [`World::is_free`] for another unit of the layer, `who` (an index into `bodies`), on the same tiles.
    pub(super) fn is_free_for(&self, who: usize, pos: Vec2) -> bool {
        let me = if who == self.me { &self.mine } else { &self.bodies[who] };
        self.fits(me, who, pos)
    }

    /// [`World::is_free_for`] for unit `who` (an index into `bodies`) as `me` says it lies: the moving unit
    /// turned some way ([`World::turn`]). The exceptions of `space::blocks` are read from `bodies[who]`, as its tick
    /// began.
    fn fits(&self, me: &Body, who: usize, pos: Vec2) -> bool {
        // The unit in a doorway is measured from where its tick began: never deeper in than that.
        let door = Some(who)
            .filter(|&who| who == self.me)
            .and_then(|_| self.door_free(me.half, me.pos, pos));
        let clear = |grid: &NavGrid| on_free_tiles(grid, me, pos);
        if !pos.is_finite() || !door.unwrap_or_else(|| self.grid.is_none_or(clear)) {
            return false;
        }
        let Some(layer) = self.layer else {
            return true;
        };
        let start = &self.bodies[who];
        let mut free = true;
        layer.near(pos - me.half, pos + me.half, |index| {
            let other = &self.bodies[index as usize];
            free &= !(overlaps(me, pos, other) && blocks(start, other));
        });
        free
    }

    /// Whether the whole move from `pos` along `d` is free of tiles and units. A unit in the way is noted in
    /// `touched`.
    pub(super) fn clear(&mut self, pos: Vec2, d: Vec2, touched: &mut Vec<usize>) -> bool {
        if !self.tiles_free(pos, d) {
            return false;
        }
        if let Some(hit) = self.first_unit(pos, d) {
            touched.push(hit.index);
            return false;
        }
        self.is_free(pos + d)
    }

    /// `pos` moved along `d` up to the contact with `hit` (`docs/movement.md > 6.3`: advance to contact). On the
    /// contact axis the position is assigned from the blocker's edge. `pos` itself if that spot isn't free.
    /// Where one of the two is round or turns with its facing, the sweep's contact, or the free part of the way to it
    /// ([`World::free_part`]): no edge to assign from.
    fn up_to(&mut self, pos: Vec2, d: Vec2, hit: Hit) -> Vec2 {
        let other = self.bodies[hit.index];
        if !self.body().is_box() || !other.is_box() {
            return self.free_part(pos, d, hit.contact.t);
        }
        let axis = hit.contact.axis;
        let mut at = pos + d * hit.contact.t;
        let reach = self.body().half[axis] + other.half[axis];
        let edge = resting(other.pos[axis], reach, d[axis] > 0.0);
        // Never backwards, never beyond the move.
        at[axis] = if d[axis] > 0.0 {
            edge.clamp(pos[axis], pos[axis] + d[axis])
        } else {
            edge.clamp(pos[axis] + d[axis], pos[axis])
        };
        if at != pos && self.tiles_free(pos, at - pos) && self.is_free(at) {
            at
        } else {
            pos
        }
    }

    /// `pos` moved by `amount` along one axis, as far as tiles and units allow (`docs/movement.md > 6.3`, rule 2).
    /// A unit that stops it is noted in `touched`.
    fn along_axis(&mut self, pos: Vec2, axis: usize, amount: f32, touched: &mut Vec<usize>) -> Vec2 {
        if amount == 0.0 {
            return pos;
        }
        let half = self.body().half;
        let mut to = pos;
        to[axis] += amount;
        if let Some(free) = self.door_free(half, pos, to) {
            // In a doorway the unit takes the step or stays: it doesn't rest against the tiles beside it.
            if !free {
                return pos;
            }
        } else if let Some(grid) = self.grid
            && !self.body().is_box()
        {
            // A turned or round Silhouette slides up to where it meets the tiles, or as near as is free: no border it
            // rests on is a whole number of su from its centre.
            if let Some(t) = self.body().shape_at(pos).tile_contact(to - pos, grid) {
                to = self.free_part(pos, to - pos, t);
            }
        } else if let Some(grid) = self.grid
            && !nav::box_clear(grid, half, to)
        {
            // The step is shorter than a tile, so the box runs into the next row or column of tiles: it rests on
            // the border between them. Borders and half extents are whole numbers, so this is exact.
            let border = if amount > 0.0 {
                ((pos[axis] + half[axis]) / SU_PER_GU).ceil() * SU_PER_GU - half[axis]
            } else {
                ((pos[axis] - half[axis]) / SU_PER_GU).floor() * SU_PER_GU + half[axis]
            };
            to[axis] = if amount > 0.0 {
                border.clamp(pos[axis], to[axis])
            } else {
                border.clamp(to[axis], pos[axis])
            };
        }
        if to == pos {
            return pos;
        }
        if let Some(hit) = self.first_unit(pos, to - pos) {
            touched.push(hit.index);
            return self.up_to(pos, to - pos, hit);
        }
        if self.is_free(to) { to } else { pos }
    }

    /// The sidestep of a yielding unit (`docs/movement.md > 6.6`): `pos` moved by `d` if the whole move is free,
    /// else by its two axis components one after the other, the larger first, each as far as tiles and units
    /// allow. The units in the way are noted in `touched`.
    pub(super) fn shuffle(&mut self, pos: Vec2, d: Vec2, touched: &mut Vec<usize>) -> Vec2 {
        if d == Vec2::ZERO {
            return pos;
        }
        if self.clear(pos, d, touched) {
            return pos + d;
        }
        let first = if d.x.abs() >= d.y.abs() { 0 } else { 1 };
        let at = self.along_axis(pos, first, d[first], touched);
        self.along_axis(at, 1 - first, d[1 - first], touched)
    }

    /// A yielding unit's sidestep (`docs/movement.md > 6.6`): [`World::shuffle`]; but a round Silhouette that runs into
    /// a unit goes up to it and on along the tangent where they touch, as far as that is free. A blocked move keeps the
    /// part along what blocks it (`systems/units.md > UnitCollision > Collision Response`), and between circles that is
    /// no axis: along the axes, a round unit pushed into the next of a row of round units along the row's line would
    /// move none of it, and pass the request down the row instead of slipping off it. Pushed dead at the middle of the
    /// unit it meets (within [`contact::DEAD_CENTRE_SU`]), where the tangent keeps nothing of the move, it stops there
    /// and asks that unit on if `asks_on` holds for it; else it goes on along the tangent to the Right of its way, by
    /// what is left of the move: right first where it is dead centre (`systems/units.md > UnitCollision > Ground
    /// Collision`, Which side). Idle units pushed out of a doorway, each the same way, stand in such a row, and a row
    /// longer than the chain of requests is deep would hold the doorway for good.
    pub(super) fn slip(
        &mut self,
        pos: Vec2,
        d: Vec2,
        touched: &mut Vec<usize>,
        asks_on: impl Fn(&Body) -> bool,
    ) -> Vec2 {
        if self.body().radius.is_none() || d == Vec2::ZERO {
            return self.shuffle(pos, d, touched);
        }
        if self.clear(pos, d, touched) {
            return pos + d;
        }
        if self.tiles_free(pos, d)
            && let Some(hit) = self.first_unit(pos, d)
        {
            let at = self.up_to(pos, d, hit);
            let face = hit.contact.face();
            let rest = pos + d - at;
            let along = face.along(rest);
            let right = face.along(turned_90(d, Side::Right));
            let slide = if along.abs() > contact::DEAD_CENTRE_SU || right == 0.0 || asks_on(&self.bodies[hit.index]) {
                face.along_by(along)
            } else {
                face.along_by(rest.length().copysign(right))
            };
            return if slide == Vec2::ZERO {
                at
            } else {
                self.free_part(at, slide, 1.0)
            };
        }
        self.shuffle(pos, d, touched)
    }

    /// `docs/movement.md > 6.3`: one unit's move of `d` from `pos` towards its steering target. `snap` is the
    /// goal when it is within this step: the unit then lands exactly on it. `touched` collects the units that
    /// were in the way (indices into `bodies`).
    ///
    /// 1. Nothing in the way: the whole move.
    /// 2. A tile first: slide, the two axis components one after the other, the larger first, each as far as it
    ///    goes.
    /// 3. A unit moving the same way (`velocity · d > 0`): follow, up to contact, no detour.
    /// 4. A unit standing or oncoming: go around it ([`World::around`]). A walker (`closes_first`) first closes to
    ///    contact, and goes around from there on a later tick.
    /// 5. All fail: up to contact, or stay.
    #[cfg(test)]
    pub(super) fn resolve(
        &mut self,
        pos: Vec2,
        d: Vec2,
        snap: Option<Vec2>,
        mover: &mut Mover,
        tick: Tick,
        touched: &mut Vec<usize>,
    ) -> Moved {
        self.resolve_for(pos, d, d.length(), snap, mover, tick, touched, false, false)
    }

    /// [`World::resolve`] for a unit that goes round a standing unit on the **near side** if `near_side`
    /// ([`World::around`]): the units with momentum. `speed` is how far the unit moves in a tick: `d`
    /// is shorter next to its steering target, and a contact step isn't. A unit that walks in strides
    /// (`closes_first`, `MovementAttrs::Stride`) closes to a standing or oncoming unit before it goes round.
    #[expect(
        clippy::too_many_arguments,
        reason = "one unit's move, and how its model goes round a blocker"
    )]
    pub(super) fn resolve_for(
        &mut self,
        pos: Vec2,
        d: Vec2,
        speed: f32,
        snap: Option<Vec2>,
        mover: &mut Mover,
        tick: Tick,
        touched: &mut Vec<usize>,
        near_side: bool,
        closes_first: bool,
    ) -> Moved {
        if !self.tiles_free(pos, d) {
            return self.slide(pos, d, touched);
        }
        let Some(hit) = self.first_unit(pos, d) else {
            let to = snap.unwrap_or(pos + d);
            let free = self.is_free(to);
            return Moved {
                pos: if free { to } else { pos },
                forward: free,
                blocker: None,
                aside: false,
                slid: false,
            };
        };
        touched.push(hit.index);
        let blocker = Some(hit.index);
        // A walker doesn't follow a unit that only steps aside (it heads nowhere: a yielding unit's sidestep, asked
        // again each tick while the walker presses on behind it): it goes round it, as round a standing unit.
        let only_aside = closes_first && self.bodies[hit.index].heading == Vec2::ZERO;
        if self.bodies[hit.index].velocity.dot(d) > 0.0 && !only_aside {
            let at = self.up_to(pos, d, hit);
            return Moved {
                pos: at,
                forward: at != pos,
                blocker,
                aside: false,
                slid: false,
            };
        }
        // `systems/units.md > UnitCollision > Collision Response` (item 3) and `> StrideMovement > Rules`
        // (Collisions): a walker takes the free part of its step, up to contact, and drops only the blocked part; it
        // goes round from contact, on a later tick. Other ground units go round from where they stand, up to a
        // step short of contact (their steps are even, and mostly land on contact). A walker blocked in the tick before
        // goes round at once, so it doesn't creep after a blocker that gets out of its way a little each tick.
        if closes_first && mover.blocked_ticks == 0 {
            let at = self.up_to(pos, d, hit);
            if at != pos {
                return Moved {
                    pos: at,
                    forward: false,
                    blocker,
                    aside: false,
                    slid: false,
                };
            }
        }
        if let Some((at, forward)) = self.around(pos, d, speed, hit, mover, tick, touched, near_side) {
            return Moved {
                pos: at,
                forward,
                blocker,
                aside: !forward,
                slid: false,
            };
        }
        Moved {
            pos: self.up_to(pos, d, hit),
            forward: false,
            blocker,
            aside: false,
            slid: false,
        }
    }

    /// The step `d` met a blocked tile or the map's edge: what is left of it, axis by axis (the longer first).
    fn slide(&mut self, pos: Vec2, d: Vec2, touched: &mut Vec<usize>) -> Moved {
        let first = if d.x.abs() >= d.y.abs() { 0 } else { 1 };
        let mut at = self.along_axis(pos, first, d[first], touched);
        at = self.along_axis(at, 1 - first, d[1 - first], touched);
        Moved {
            pos: at,
            forward: at != pos,
            blocker: touched.first().copied(),
            aside: false,
            slid: true,
        }
    }

    /// A walker's step in the middle of a stride, straight along its facing: it never goes round a unit
    /// (`systems/units.md > StrideMovement > Rules`, `> UnitCollision > Collision Response`). A blocked tile slides
    /// it as in [`World::resolve_for`]; a unit cuts the step at contact, the blocked part dropped, and the walker
    /// follows a unit that moves along `d`; a free step ends on `snap` if given.
    pub(super) fn straight_on(&mut self, pos: Vec2, d: Vec2, snap: Option<Vec2>, touched: &mut Vec<usize>) -> Moved {
        if !self.tiles_free(pos, d) {
            return self.slide(pos, d, touched);
        }
        let Some(hit) = self.first_unit(pos, d) else {
            let to = snap.unwrap_or(pos + d);
            let free = self.is_free(to);
            return Moved {
                pos: if free { to } else { pos },
                forward: free,
                blocker: None,
                aside: false,
                slid: false,
            };
        };
        touched.push(hit.index);
        let other = self.bodies[hit.index];
        let follows = other.velocity.dot(d) > 0.0 && other.heading != Vec2::ZERO;
        let at = self.up_to(pos, d, hit);
        Moved {
            pos: at,
            forward: follows && at != pos,
            blocker: Some(hit.index),
            aside: false,
            slid: false,
        }
    }
}

#[cfg(test)]
mod tests;
