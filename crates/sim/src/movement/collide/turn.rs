//! The turn of a Silhouette that turns with its facing, and the halving of a blocked step —
//! `systems/units.md > UnitCollision > Collision Response (Un-sticking)`.
//!
//! - **A turn** ([`World::turn`]) is tried whole, in parts along which its corners move at most `Movement::turn_try_su`
//!   (4 su), so that a corner can't jump more than the tip of a unit or a tile between two tries. The first part that
//!   isn't free (the predicates of invariants I1 and I2, in the turned shape: `World::fits`) is halved
//!   `Movement::step_halvings` times, and the unit keeps the free part of it: it turns up to contact, within a 32nd of
//!   that part. A turn has no contact a sweep could find, as a move has.
//! - **A move** meets a shape that turns where the sweep of the two shapes says (`space::contact`, exact), and if a
//!   rounding leaves that point inside the other, the move up to it is halved the same way ([`World::free_part`]).
//! - **A cut turn** of a vehicle is made all the same: the unit is pushed out of the contact as it turns, whatever cut
//!   it, by the least push that frees it in any direction, only as far as its new pose is free, and the other unit is
//!   never moved ([`World::push_clear_turn`]).
//! - A unit whose Silhouette is square turns freely: its box is the same at every facing.
//!
//! A turn that is cut is a blocked move: the unit's speed is zeroed, its stuck clock runs, and the unit that stopped it
//! is its blocker, asked to yield. It doesn't stand and wait: it takes its step in the shape it has
//! (`super::super::follow::creep_on`), since blocked units creep and turn out of the contact rather than freeze. The
//! turn is tried before the move, not with it: the halving of one whole
//! step would test only where it ends, and a long unit's corner passes through another's corner in a turn of 20°; the
//! move is then the sweep of the shape the turn left, with every rule a move has (`docs/movement.md > 6.3`).

use std::f32::consts::FRAC_1_SQRT_2;

use glam::Vec2;

use super::World;
use crate::math;
use crate::movement::space::{Body, Oriented, blocks, overlaps};
use crate::ruleset::rules;

/// The directions a cut turn's push may move a vehicle along ([`World::push_clear`]), at 45° steps all round: their
/// parts along its leg's travel and to its left, straight back first, then back at 45° either side, to either side,
/// ahead at 45° either side and straight ahead (`systems/units.md > UnitCollision > Collision Response (Un-sticking)`).
/// The first in this order is taken on a tie.
const PUSHES: [(f32, f32); 8] = [
    (-1.0, 0.0),
    (-FRAC_1_SQRT_2, FRAC_1_SQRT_2),
    (-FRAC_1_SQRT_2, -FRAC_1_SQRT_2),
    (0.0, 1.0),
    (0.0, -1.0),
    (FRAC_1_SQRT_2, FRAC_1_SQRT_2),
    (FRAC_1_SQRT_2, -FRAC_1_SQRT_2),
    (1.0, 0.0),
];

/// What became of a turn ([`World::turn`]).
#[derive(Copy, Clone, Debug, PartialEq)]
pub(in crate::movement) struct Turned {
    /// The facing the unit reached, radians.
    pub facing: f32,
    /// Whether something stopped the turn short of the facing it wanted.
    pub cut: bool,
    /// The unit that stopped it (an index into `bodies`), if one did rather than the tiles.
    pub blocker: Option<usize>,
}

impl World<'_> {
    /// The unit at `pos` turns from `from` to `to` (radians), the shorter way, as far as its turned Silhouette stays
    /// free (module docs). Its body ([`World::mine`]) lies at the facing it reaches from then on, for the rest of its
    /// tick. A unit whose Silhouette doesn't turn (`space::Body::oriented`) reaches `to`.
    pub(in crate::movement) fn turn(&mut self, pos: Vec2, from: f32, to: f32) -> Turned {
        let tuning = &rules().tuning.movement;
        let whole = Turned {
            facing: to,
            cut: false,
            blocker: None,
        };
        let Some(oriented) = self.mine.oriented else {
            return whole;
        };
        let total = math::wrap_angle(to - from);
        let lies = |facing: f32| oriented.at(facing);
        if total == 0.0 {
            self.mine = self.mine.turned(lies(to));
            return whole;
        }
        // The facing at the part `f` of the turn; the whole of it lands exactly on `to`.
        let at = |f: f32| {
            if f == 1.0 {
                to
            } else {
                math::wrap_angle(from + total * f)
            }
        };
        // Its corners, the farthest of its points, move `total × |half|` along their arcs.
        let parts = (total.abs() * oriented.half.length() / tuning.turn_try_su)
            .ceil()
            .max(1.0) as u32;
        let mut done = 0.0;
        for part in 1..=parts {
            let f = part as f32 / parts as f32;
            if self.lies_free(pos, lies(at(f))) {
                done = f;
                continue;
            }
            // The blocked part, halved: `lo` is always free (where the part began), `hi` never.
            let (mut lo, mut hi) = (done, f);
            for _ in 0..tuning.step_halvings {
                let mid = (lo + hi) * 0.5;
                if self.lies_free(pos, lies(at(mid))) {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let facing = if lo == 0.0 { from } else { at(lo) };
            let blocker = self.stopped_by(pos, lies(at(hi)));
            self.mine = self.mine.turned(lies(facing));
            return Turned {
                facing,
                cut: true,
                blocker,
            };
        }
        self.mine = self.mine.turned(lies(to));
        whole
    }

    /// The turn of a unit that can't turn in place, cut ([`World::turn`]), made all the same with its blocked part
    /// dropped: the unit at `pos` lies at `facing`, pushed clear of what cut it by the least distance that frees its
    /// turned Silhouette along one of [`PUSHES`] round `travel`, the unit vector of its leg's travel, in any direction:
    /// sideways or ahead along what it is pressed against, or back off it (`systems/units.md > UnitCollision >
    /// Collision Response (Un-sticking)`). Straight back,
    /// against its travel, by at most `most` (the depth the turn's corners sweep), as a vehicle pressed nose-first
    /// against a wall turns, pivoting about the corner that touches it; any other way by at most twice `most` (a
    /// corner's sweep frees along a direction up to 60° from its own) and at most `aside`. On a leg of the Reverse
    /// order its travel is backwards, and straight back is forwards. Where no push frees the turn, the unit boxed in,
    /// it doesn't happen. The push is the turn's correction, not travel: the unit makes its tick's move from where it
    /// leaves it, the move's blocked part dropped, and goes on from rest (its callers).
    ///
    /// Its body lies at `facing` from then on ([`World::mine`]), and the place it was pushed to is returned; `None` if
    /// none of them frees it. Where it ends decides (the predicates of invariants I1 and I2, `World::fits`): the
    /// distance is a few su at most, which jumps no tile or unit.
    pub(in crate::movement) fn push_clear(
        &mut self,
        pos: Vec2,
        facing: f32,
        travel: Vec2,
        most: f32,
        aside: f32,
    ) -> Option<Vec2> {
        let oriented = self.mine.oriented?;
        let lies = oriented.at(facing);
        if most <= 0.0 {
            return None;
        }
        // Its left, counterclockwise on screen.
        let side = Vec2::new(travel.y, -travel.x);
        let mut best: Option<(f32, Vec2)> = None;
        for (along, across) in PUSHES {
            let dir = travel * along + side * across;
            let reach = if along == -1.0 { most } else { (most * 2.0).min(aside) };
            if reach > 0.0
                && let Some(found) = self.least_free(pos, lies, dir, reach)
                && best.is_none_or(|(least, _)| found.0 < least)
            {
                best = Some(found);
            }
        }
        let (d, dir) = best?;
        self.mine = self.mine.turned(lies);
        Some(pos + dir * d)
    }

    /// A turn of the unit at `pos` from `from` to `to` (radians) that [`World::turn`] cut, made as far as a push clear
    /// frees it ([`World::push_clear`], round its leg's travel `travel`, another way than straight back at most
    /// `aside`), by at most what the turn's corners sweep and at most `cap`: the whole of it if that frees it, else its
    /// largest part that does, within a 32nd, the rest of it dropped. Its body lies at the facing reached from then on;
    /// returns that facing, the place it was pushed to, `None` if no part of the turn is freed so (its body as
    /// [`World::turn`] left it).
    ///
    /// Whatever cut the turn, a unit, a structure, the tiles or the map's edge, the turning unit so moves out of the
    /// contact as it turns, only as far as its new pose is free, and the other unit is never moved: collision is hard
    /// (`systems/units.md > UnitCollision > Collision Response (Un-sticking)`).
    pub(in crate::movement) fn push_clear_turn(
        &mut self,
        pos: Vec2,
        from: f32,
        to: f32,
        travel: Vec2,
        cap: f32,
        aside: f32,
    ) -> Option<(f32, Vec2)> {
        let tuning = &rules().tuning.movement;
        let reach = self.mine.oriented?.half.length();
        let total = math::wrap_angle(to - from);
        let at = |f: f32| {
            if f == 1.0 {
                to
            } else {
                math::wrap_angle(from + total * f)
            }
        };
        let most = |f: f32| (total.abs() * f * reach).min(cap);
        if let Some(pushed) = self.push_clear(pos, to, travel, most(1.0), aside) {
            return Some((to, pushed));
        }
        // `lo` is freed (none of the turn is, at 0), `hi` isn't. `push_clear` lies the body at each part it frees, so
        // it ends at the last of them, `lo`.
        let (mut lo, mut hi, mut found) = (0.0, 1.0, None);
        for _ in 0..tuning.step_halvings {
            let mid = (lo + hi) * 0.5;
            match self.push_clear(pos, at(mid), travel, most(mid), aside) {
                Some(pushed) => {
                    lo = mid;
                    found = Some((at(mid), pushed));
                }
                None => hi = mid,
            }
        }
        found
    }

    /// The least distance along the unit vector `dir`, within a 32nd of `most`, that frees the unit at `pos` lying as
    /// `oriented`, with `dir`: `None` if even `most` doesn't. `lo` never frees it (the turn there was cut), `hi` does.
    fn least_free(&self, pos: Vec2, oriented: Oriented, dir: Vec2, most: f32) -> Option<(f32, Vec2)> {
        let tuning = &rules().tuning.movement;
        let free = |d: f32| self.lies_free(pos + dir * d, oriented);
        if !free(most) {
            return None;
        }
        let (mut lo, mut hi) = (0.0, most);
        for _ in 0..tuning.step_halvings {
            let mid = (lo + hi) * 0.5;
            if free(mid) {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        Some((hi, dir))
    }

    /// `pos` moved along `d` as far as `t` of it (`0..=1`), if that move is free (the tiles on the way, and where it
    /// ends: [`World::is_free`]); else as far as is free of it, the move halved `Movement::step_halvings` times and the
    /// free part kept. `pos` itself if none of it is. The move up to a sweep's contact with a shape that turns
    /// (`World::up_to`): the contact is exact, but a rounding may leave its point inside.
    pub(super) fn free_part(&mut self, pos: Vec2, d: Vec2, t: f32) -> Vec2 {
        let tuning = &rules().tuning.movement;
        if t > 0.0 && self.free_to(pos, pos + d * t) {
            return pos + d * t;
        }
        let (mut lo, mut hi) = (0.0, t);
        for _ in 0..tuning.step_halvings {
            let mid = (lo + hi) * 0.5;
            if self.free_to(pos, pos + d * mid) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        if lo == 0.0 { pos } else { pos + d * lo }
    }

    /// Whether the unit may move from `pos` to `at`: through free tiles, to a free spot.
    fn free_to(&mut self, pos: Vec2, at: Vec2) -> bool {
        at != pos && self.tiles_free(pos, at - pos) && self.is_free(at)
    }

    /// Whether the unit at `pos`, its Silhouette lying as `oriented`, is free ([`World::is_free`] in that shape).
    fn lies_free(&self, pos: Vec2, oriented: Oriented) -> bool {
        self.fits(&self.mine.turned(oriented), self.me, pos)
    }

    /// The unit with the lowest id that the moving unit at `pos`, lying as `oriented`, would overlap and that blocks
    /// it (`space::blocks`): what stopped its turn, if a unit did.
    fn stopped_by(&self, pos: Vec2, oriented: Oriented) -> Option<usize> {
        let layer = self.layer?;
        let (me, start): (Body, &Body) = (self.mine.turned(oriented), &self.bodies[self.me]);
        let mut first: Option<usize> = None;
        layer.near(pos - me.half, pos + me.half, |index| {
            let index = index as usize;
            let other = &self.bodies[index];
            if overlaps(&me, pos, other) && blocks(start, other) {
                first = Some(first.map_or(index, |found| found.min(index)));
            }
        });
        first
    }
}

#[cfg(test)]
mod tests;
