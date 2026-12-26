//! The shapes distances are measured between — `systems/combat.md > AttackAttributes > Range Measurement`,
//! `systems/controls/command_behaviors.md > MovingToObject > Proximity` — and,
//! the shape a unit whose Silhouette turns collides with.
//!
//! An attack's Range and MinRange start **at the attacker's centre** and run **along a line to where it first meets
//! the target's shape** (`systems/combat.md > Range Measurement`, Firing): the attacker's line of fire, or the line
//! to the target's centre for the approach and the choice of a target ([`Shape::ray_entry`], [`Shape::line_range_to`]).
//! Ground locations, casts, leashes, the relay and sight take the nearest point of the shape ([`Shape::range_to`]);
//! proximity **edge to edge**, the shortest distance between two objects' shapes, the gap between them
//! ([`Shape::gap`]). A unit's shape is its Silhouette (`systems/units.md > Unit > Silhouette`), a structure's or map
//! resource's its footprint.
//!
//! **Oriented Silhouettes** (`systems/units.md > UnitCollision > Silhouette Rotation`). A Silhouette that
//! isn't square (`ObjectDef::silhouette_turns`: the Cults' vehicles) turns with its unit's facing: its length (`w`)
//! lies along the facing, its width (`h`) across it, so facing east it is wide and flat. A square one stays an
//! axis-aligned rectangle: turned, it would differ by at most a few space units, while every golden and every
//! measured crowd would move (the approximation is `docs/movement.md` gap G6). Footprints are whole tiles, and
//! axis-aligned. The geometry, with only + − × ÷ and square roots (the facing's sine and cosine come from
//! `crate::math`, so it is the same on every machine):
//! - **Overlap**: the separating-axis test on the four edge directions of the two rectangles ([`Shape::overlaps`]),
//!   strictly, so touching is free (`docs/movement.md > 3`).
//! - **The gap**: 0 if they overlap, else the least distance from a corner of one to the other ([`Shape::gap`]):
//!   between two convex shapes apart, the nearest points are always a corner and an edge.
//! - **Tile work** (vision, the grids, the footprints a unit keeps off) takes the shape's bounding box
//!   ([`Shape::bounds`], [`Shape::bound_half`]): exact against a wall's straight face, wider at a corner. Only the
//!   blocked tiles a unit may not overlap (invariant I2) are tested against the shape itself, by its bounding box
//!   first ([`Shape::clear_on`], [`Shape::tile_contact`]): a path cuts a corner by less than a turned Silhouette's
//!   box, but not by less than the Silhouette.
//! - **The sweep** of a moving shape against a standing one ([`Shape::sweep`]): the separating-axis test along the
//!   move, for collision (`movement::space`).
//!
//! **Round Silhouettes** (`systems/units.md > Infantry by faction`, and the GDO Drone Operator's drone in
//! `factions/gdo/units/drone_operator.md`). A near-circle is a true circle here, a centre and a radius
//! ([`Shape::circle`]), in the same continuous geometry as the rectangles, with the same arithmetic. Being round, it is
//! the same at every facing, so collision, crushing, range measurement and proximity take it as it lies whichever way
//! its unit faces (`systems/units.md > UnitCollision > Silhouette Rotation`, `systems/combat.md > AttackAttributes >
//! Range Measurement`). It overlaps another shape when its centre is nearer to that shape than its radius, strictly,
//! and the gap between them is that distance less its radius; its sweep is its centre's against the standing shape
//! grown by its radius, a rounded rectangle or a bigger circle; the blocked tiles test it as it lies, after its
//! bounding square. It has no corners ([`Shape::corners`]).
//!
//! **Polygon Silhouettes** (`systems/units.md > Unit > Silhouette`: the trapezoid and the near-ellipse). A convex
//! polygon on its def's vertices (`defs::Footprint::Trapezoid`, `defs::Footprint::Oval`, [`Shape::polygon`]), turned
//! with its unit's facing as an oriented rectangle is, in the same arithmetic. Every query answers for it exactly: it
//! overlaps a shape by the separating-axis test on its edges' normals and the other's axes, its projection running from
//! its least to its greatest as it needn't be centred, and a circle as a rectangle does; the gap and the nearest points
//! run from a vertex of one to the other's edges; it covers a point half-open as a rectangle does; a circle's sweep
//! against it is the circle's centre's against it grown by the radius, its edges pushed out and its vertices rounded;
//! the tiles test it as they test a turned rectangle, after its bounding box (`shape::polygon`).
//!
//! Two axis-aligned rectangles take the arithmetic they always did, so nothing square moves by a rounding. Everything
//! that measures goes through [`Shape`]'s constructors and methods, and [`Shape::silhouette`] takes the facing, so
//! oriented boxes change this module only, for measurement: range, proximity and the occupied target. It doesn't hold
//! for collision, which tests boxes of its own: the movement step (`movement::space`), the invariants
//! (`testing::invariants`), the debug teleport and the spots units are put on or kept off (`sim::gate`, `placement`,
//! `sim::popups`, `sim::producers`) ask a unit's [`Shape`] too (`docs/movement.md > 3`).

use glam::Vec2;

use crate::defs::ObjectKind;
use crate::map::Map;
use crate::math;
use crate::nav::{self, NavGrid};
use crate::object::{Object, Placement};
use crate::units::{SU_PER_GU, TilePos};

mod polygon;

use polygon::Polygon;

/// An object's shape on the map, space units: a rectangle, axis-aligned or turned with its unit's facing, a circle,
/// or a convex polygon turned with its unit's facing (see the module docs).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Shape {
    centre: Vec2,
    /// Half its width and height; for an oriented shape half its length, along its axis, and half its width, across
    /// it; for a circle its radius, both ways; for a polygon half the box around it in its own frame.
    half: Vec2,
    form: Form,
}

/// Which figure a [`Shape`] is.
#[derive(Copy, Clone, Debug, PartialEq)]
enum Form {
    /// A rectangle along the map's axes.
    Rect,
    /// A rectangle whose length lies along the unit vector: a Silhouette that turns, at its unit's facing.
    Oriented(Vec2),
    /// A circle, of radius `half.x` (and `half.y`), the same at every facing.
    Circle,
    /// A convex polygon whose own frame's `x` lies along the unit vector, as an oriented rectangle's length does: its
    /// vertices in that frame, from its centre, counter-clockwise, its def's own list (`defs::Footprint`).
    Polygon(Vec2, &'static [Vec2]),
}

impl Shape {
    /// The axis-aligned rectangle around `centre` with half extents `half`.
    pub fn rect(centre: Vec2, half: Vec2) -> Self {
        Self {
            centre,
            half,
            form: Form::Rect,
        }
    }

    /// The tiles of `rect`, a blocking footprint, as a rectangle.
    pub fn tiles(rect: nav::TileRect) -> Self {
        let half = Vec2::new(rect.w as f32, rect.h as f32) * (SU_PER_GU / 2.0);
        Self::rect(rect.origin.corner() + half, half)
    }

    /// A point, `at`: a rectangle of no size, as a turret aims at an Attack Ground's location
    /// (`combat::turret::in_arc`).
    pub fn point(at: Vec2) -> Self {
        Self::rect(at, Vec2::ZERO)
    }

    /// The rectangle around `centre` whose length lies along the unit vector `axis`: `half` is half its length
    /// and half its width.
    pub fn oriented(centre: Vec2, half: Vec2, axis: Vec2) -> Self {
        Self {
            centre,
            half,
            form: Form::Oriented(axis),
        }
    }

    /// The circle around `centre` of radius `radius`: a round Silhouette (see the module docs).
    pub fn circle(centre: Vec2, radius: f32) -> Self {
        Self {
            centre,
            half: Vec2::splat(radius),
            form: Form::Circle,
        }
    }

    /// The convex polygon around `centre` whose own frame's `x` lies along the unit vector `axis`: `vertices` are its
    /// corners in that frame, from `centre`, counter-clockwise (the interior on the left of each edge, from a vertex to
    /// the next), and `centre` is inside it.
    pub fn polygon(centre: Vec2, vertices: &'static [Vec2], axis: Vec2) -> Self {
        Self {
            centre,
            half: (vertices.iter()).fold(Vec2::ZERO, |half, v| half.max(v.abs())),
            form: Form::Polygon(axis, vertices),
        }
    }

    /// The Silhouette of a unit of `kind` at `pos`, facing `facing` (radians): turned with the facing if it
    /// isn't square (`ObjectDef::silhouette_turns`), else axis-aligned; a trapezoid or a near-ellipse is a polygon on
    /// its def's vertices, turned with the facing (`ObjectDef::outline`); a round one is a circle whichever way it
    /// faces (`ObjectDef::radius`). A kind without a Silhouette is a point.
    pub fn silhouette(kind: ObjectKind, pos: Vec2, facing: f32) -> Self {
        let def = kind.def();
        if let Some(radius) = def.radius() {
            return Self::circle(pos, radius);
        }
        if let Some(vertices) = def.outline() {
            return Self::polygon(pos, vertices, math::facing_vector(facing));
        }
        let half = def.half_extents().unwrap_or(Vec2::ZERO);
        if def.silhouette_turns() {
            Self::oriented(pos, half, math::facing_vector(facing))
        } else {
            Self::rect(pos, half)
        }
    }

    /// The footprint of a tile-based object: its whole tiles.
    pub fn footprint(placement: &Placement) -> Self {
        let half = Vec2::new(placement.w as f32, placement.h as f32) * (SU_PER_GU / 2.0);
        Self::rect(placement.origin.corner() + half, half)
    }

    /// `o`'s shape: its footprint if it is tile-based, else its Silhouette where it stands.
    pub fn of(o: &Object) -> Self {
        match &o.placement {
            Some(placement) => Self::footprint(placement),
            None => Self::silhouette(o.kind, o.pos, o.facing),
        }
    }

    /// `o`'s shape where it counts as being on `map` (`Object::map_pos`): [`Shape::of`], but for a Glider past
    /// the map's edge its Silhouette at the point of the map nearest to it, which is where vision, targeting and the
    /// ranges take it to be (`systems/units.md > Air Collision`).
    pub fn on_map(o: &Object, map: &Map) -> Self {
        match &o.placement {
            Some(placement) => Self::footprint(placement),
            None => Self::silhouette(o.kind, o.map_pos(map), o.facing),
        }
    }

    pub fn centre(&self) -> Vec2 {
        self.centre
    }

    /// The same shape, with its centre at `centre`.
    pub fn at(&self, centre: Vec2) -> Self {
        Self { centre, ..*self }
    }

    /// The half extents of the axis-aligned box around the shape ([`bounding_half`]): its own for an
    /// axis-aligned rectangle, its radius both ways for a circle. A polygon's box centred on its centre: as far each
    /// way as its farthest vertex along that axis.
    pub fn bound_half(&self) -> Vec2 {
        match self.form {
            Form::Oriented(axis) => bounding_half(self.half, axis),
            Form::Rect | Form::Circle => self.half,
            Form::Polygon(..) => {
                (self.as_polygon().into_iter().flat_map(|p| p.offsets())).fold(Vec2::ZERO, |half, o| half.max(o.abs()))
            }
        }
    }

    /// The corners `(lo, hi)` of the axis-aligned box around the shape: for what works on tiles (vision). A polygon's
    /// least box, from its vertices, which its centre needn't be the middle of.
    pub fn bounds(&self) -> (Vec2, Vec2) {
        if let Some(polygon) = self.as_polygon() {
            let (lo, hi) = (polygon.offsets()).fold((Vec2::INFINITY, Vec2::NEG_INFINITY), |(lo, hi), o| {
                (lo.min(o), hi.max(o))
            });
            return (self.centre + lo, self.centre + hi);
        }
        let half = self.bound_half();
        (self.centre - half, self.centre + half)
    }

    /// Whether the two shapes overlap: strictly, so touching is free (`docs/movement.md > 3`). Two
    /// axis-aligned rectangles by the box test (`paths::boxes_overlap`); else by the separating-axis test on the edge
    /// directions of both, along each of which their halves' projections must reach past the distance between their
    /// centres. A circle when its centre is nearer to the other than its radius; two circles when their centres are
    /// nearer than the sum of their radii. A polygon by the separating-axis test on its edges' normals and the other's
    /// axes, their projections running from their least to their greatest, as a polygon's needn't be centred.
    pub fn overlaps(&self, other: &Shape) -> bool {
        match (self.form, other.form) {
            (Form::Rect, Form::Rect) => {
                let apart = (self.centre - other.centre).abs();
                apart.x < self.half.x + other.half.x && apart.y < self.half.y + other.half.y
            }
            (Form::Circle, Form::Circle) => self.centre.distance(other.centre) < self.half.x + other.half.x,
            (Form::Circle, _) => other.overlaps_circle(self.centre, self.half.x),
            (_, Form::Circle) => self.overlaps_circle(other.centre, other.half.x),
            (Form::Polygon(..), _) | (_, Form::Polygon(..)) => {
                // Asked in one order whichever shape asks, the one with the lesser centre first: the test's roundings
                // depend on which shape it measures from, and two shapes that touch must never overlap one way only.
                if (other.centre.x, other.centre.y) < (self.centre.x, self.centre.y) {
                    return other.overlaps(self);
                }
                let between = other.centre - self.centre;
                (self.axes().chain(other.axes())).all(|n| {
                    let ((lo, hi), (other_lo, other_hi), apart) = (self.span(n), other.span(n), between.dot(n));
                    apart + other_lo < hi && lo < apart + other_hi
                })
            }
            _ => {
                let between = other.centre - self.centre;
                (self.axes_with(other).into_iter()).all(|n| between.dot(n).abs() < self.radius(n) + other.radius(n))
            }
        }
    }

    /// `systems/controls/command_behaviors.md > Proximity`, and a melee attack's reach (`systems/combat.md > Range
    /// Measurement`): the shortest distance between this shape and `other`, the gap between their edges. 0 when they
    /// touch or overlap. With an oriented shape: 0 if they overlap
    /// ([`Shape::overlaps`]), else the least distance from a corner of either to the other ([`Shape::distance_to`]),
    /// a polygon's vertices its corners. With a circle: the distance from its centre to the other, less its radius;
    /// between two circles, the distance between their centres less both radii.
    pub fn gap(&self, other: &Shape) -> f32 {
        match (self.form, other.form) {
            (Form::Rect, Form::Rect) => {
                let apart = (self.centre - other.centre).abs() - (self.half + other.half);
                return apart.max(Vec2::ZERO).length();
            }
            (Form::Circle, Form::Circle) => {
                return (self.centre.distance(other.centre) - (self.half.x + other.half.x)).max(0.0);
            }
            (Form::Circle, _) => return (other.distance_to(self.centre) - self.half.x).max(0.0),
            (_, Form::Circle) => return (self.distance_to(other.centre) - other.half.x).max(0.0),
            _ => {}
        }
        if self.overlaps(other) {
            return 0.0;
        }
        let from_mine = self.corners().map(|corner| other.distance_to(corner));
        let from_theirs = other.corners().map(|corner| self.distance_to(corner));
        from_mine.into_iter().chain(from_theirs).fold(f32::INFINITY, f32::min)
    }

    /// `systems/combat.md > Range Measurement`: the shortest distance from this shape to `point`, a target's to an
    /// attacker's centre ([`Shape::range_to`]); 0 inside it. An oriented shape measures `point` in its own frame, along
    /// its length and across. A circle: from its centre, less its radius.
    pub fn distance_to(&self, point: Vec2) -> f32 {
        if let Some(polygon) = self.as_polygon() {
            return polygon.distance_to(point);
        }
        if self.form == Form::Circle {
            return (self.centre.distance(point) - self.half.x).max(0.0);
        }
        let apart = self.local(point).abs() - self.half;
        apart.max(Vec2::ZERO).length()
    }

    /// `systems/combat.md > Range Measurement`: how far `target` is for a Range measured from this shape, the
    /// attacker's or the caster's: from its centre to `target`'s shape ([`Shape::distance_to`]), so its own size adds
    /// nothing to its reach, whichever way it faces.
    pub fn range_to(&self, target: &Shape) -> f32 {
        target.distance_to(self.centre)
    }

    /// `systems/combat.md > Range Measurement`, Firing: how far along the ray from `from` in the direction `dir` (any
    /// length but zero) it first meets this shape, space units; 0 with `from` inside it, `None` if the ray misses it or
    /// only grazes it. A circle by the ray's nearest pass to its centre and the half chord there (no difference of
    /// two large squares, which would round off a part of a space unit far off), a rectangle or a polygon by the
    /// stretch of the ray's line inside it (its slabs, its edges' half-planes).
    pub fn ray_entry(&self, from: Vec2, dir: Vec2) -> Option<f32> {
        let length = dir.length();
        if length == 0.0 {
            return None;
        }
        let d = dir / length;
        if self.form == Form::Circle {
            let to = self.centre - from;
            let along = to.dot(d);
            let inside = self.half.x * self.half.x - (to - d * along).length_squared();
            if inside <= 0.0 {
                return None;
            }
            let half_chord = inside.sqrt();
            return (along + half_chord > 0.0).then_some((along - half_chord).max(0.0));
        }
        let (enter, exit, _) = self.crossing(from, d)?;
        (exit > 0.0).then_some(enter.max(0.0))
    }

    /// `systems/combat.md > Range Measurement`, Firing: how far `target` is for a Range measured along the line from
    /// this shape's centre to `target`'s centre: where that line first meets `target`'s shape ([`Shape::ray_entry`]),
    /// so never nearer than [`Shape::range_to`]. A round target's nearest point is on that line: it takes
    /// [`Shape::range_to`] itself, to the last float step. 0 with the centre inside `target`.
    pub fn line_range_to(&self, target: &Shape) -> f32 {
        let toward = target.centre - self.centre;
        if target.form == Form::Circle || target.distance_to(self.centre) == 0.0 || toward == Vec2::ZERO {
            return self.range_to(target);
        }
        // The line runs through `target`'s centre, inside it, so it always meets it; a rounding that misses it takes
        // the nearest point instead.
        (target.ray_entry(self.centre, toward)).unwrap_or_else(|| self.range_to(target))
    }

    /// Whether this shape covers `point`, its edges half-open (from its low edge, not up to its high one, in its own
    /// frame), so that points on a regular grid as fine as its sides are covered in a whole number of rows and columns,
    /// whatever its position: a 24 su wide shape covers 3 of every column of points 8 su apart (`crate::blight`). A
    /// circle covers the points nearer its centre than its radius, its edge left out. A polygon's edges are half-open
    /// as a rectangle's: those facing its frame's low `x`, or straight toward its low `y`, are its own.
    pub fn covers(&self, point: Vec2) -> bool {
        if let Some(polygon) = self.as_polygon() {
            return polygon.covers(point);
        }
        if self.form == Form::Circle {
            return self.centre.distance(point) < self.half.x;
        }
        let p = self.local(point);
        p.x >= -self.half.x && p.x < self.half.x && p.y >= -self.half.y && p.y < self.half.y
    }

    /// The point of this shape nearest to `point`: `point` itself inside it, else the nearest point of its edge.
    pub fn nearest_point(&self, point: Vec2) -> Vec2 {
        if let Some(polygon) = self.as_polygon() {
            return polygon.nearest_point(point);
        }
        if self.form == Form::Circle {
            let (off, radius) = (point - self.centre, self.half.x);
            let length = off.length();
            return if length <= radius {
                point
            } else {
                self.centre + off * (radius / length)
            };
        }
        let local = self.local(point).clamp(-self.half, self.half);
        let (u, v) = self.edges();
        self.centre + u * local.x + v * local.y
    }

    /// `systems/mechanics/damage_by_distance.md > Point-blank`: how far its edge is from its centre along the line to
    /// `point`, space units: the nearer of the two edges the line crosses, its end or its side, so half its length for
    /// a line along its axis and half its width for one square to it. At its centre, where no line is drawn, half its
    /// shorter side. A circle's radius, toward any point and at its centre. A polygon's nearest edge on the line, and
    /// at its centre its nearest edge's distance.
    pub fn extent_toward(&self, point: Vec2) -> f32 {
        if let Some(polygon) = self.as_polygon() {
            return polygon.extent_toward(point);
        }
        if self.form == Form::Circle {
            return self.half.x;
        }
        let local = self.local(point);
        let length = local.length();
        if length == 0.0 {
            return self.half.x.min(self.half.y);
        }
        // Along the line's direction, `local / length`, the edge across its length is crossed at its half length over
        // the direction's part along it, the edge along its length at its half width over the part across it; a line
        // parallel to an edge never crosses it.
        let crossing = |half: f32, part: f32| {
            if part == 0.0 {
                f32::INFINITY
            } else {
                half * length / part.abs()
            }
        };
        crossing(self.half.x, local.x).min(crossing(self.half.y, local.y))
    }

    /// The point of this shape nearest to `other`, the one [`Shape::gap`] measures from: apart, the nearer end of the
    /// shortest segment between them, a corner of either against the other's edge; overlapping, its point nearest to
    /// `other`'s centre. Edges that face each other along a stretch give the middle of the stretch. With a circle,
    /// apart: a shape's point nearest to a circle is its point nearest to the circle's centre, and a circle's point
    /// nearest to a shape lies on the line from its centre to the shape's point nearest to it.
    pub fn nearest_to(&self, other: &Shape) -> Vec2 {
        if self.overlaps(other) || other.form == Form::Circle {
            return self.nearest_point(other.centre);
        }
        if self.form == Form::Circle {
            return self.nearest_point(other.nearest_point(self.centre));
        }
        let from_theirs = other.corners().map(|corner| (self.nearest_point(corner), corner));
        let from_mine = self.corners().map(|corner| (corner, other.nearest_point(corner)));
        let pairs: Vec<(f32, Vec2)> = (from_theirs.into_iter().chain(from_mine))
            .map(|(mine, theirs)| (mine.distance(theirs), mine))
            .collect();
        let least = pairs.iter().fold(f32::INFINITY, |least, &(d, _)| least.min(d));
        // Two edges facing each other along a stretch: the middle of the stretch, between its ends.
        let ends: Vec<Vec2> = (pairs.into_iter())
            .filter(|&(d, _)| d <= least + 1e-3)
            .map(|(_, mine)| mine)
            .collect();
        let farthest = |from: Vec2| {
            (ends.iter().copied()).fold(
                from,
                |far, p| if p.distance(from) > far.distance(from) { p } else { far },
            )
        };
        let one_end = farthest(ends[0]);
        (one_end + farthest(one_end)) / 2.0
    }

    /// The shape moving along `d` against `other`, which stands (collision, `movement::space::contact`): the
    /// part of `d` travelled when the two first overlap (`0..1`), and the edge direction of the two they meet on, the
    /// one along which their projections come to overlap last. `None` if they never overlap on the way. As for
    /// [`Shape::overlaps`], touching is free: a shape sliding along another, or leaving it, isn't in contact; one
    /// already inside meets it at 0. The separating-axis test along the move: on each edge direction the two overlap
    /// for an interval of the move, and they meet where the last of those intervals begins, if it does before the
    /// first ends (the slab test of `movement::space::sweep`, on four axes). A moving circle's sweep is its centre's
    /// against the standing shape grown by its radius, and a moving shape's against a standing circle the circle's
    /// centre moving back against the shape grown by its radius (`Shape::swept_by`): there the direction they meet on
    /// is a rectangle's edge direction if it meets a face, else the line from where they meet to the circle's centre;
    /// a circle resting against the other, within the rounding of positions, meets it at 0 only if the move closes on
    /// it. The sign is the frame's, whichever side they meet from: an edge direction is a rectangle's length or the
    /// direction across it (`x` or `y` for an axis-aligned one), and a line to a circle's centre points toward
    /// positive `x`, or, along the `y` axis, toward positive `y`, as the map's axes do (a circle's frame is the map's).
    /// With a polygon, the same test on its edges' normals and the other's axes ([`Shape::overlaps`]); a polygon's
    /// normal is signed as its frame's axes are, so that a polygon on a rectangle's corners meets on its edge
    /// directions.
    #[inline]
    pub fn sweep(&self, d: Vec2, other: &Shape) -> Option<(f32, Vec2)> {
        if d == Vec2::ZERO {
            return None;
        }
        match (self.form, other.form) {
            (Form::Circle, _) => return other.swept_by(self.centre, d, self.half.x),
            (_, Form::Circle) => return self.swept_by(other.centre, -d, other.half.x),
            (Form::Polygon(..), _) | (_, Form::Polygon(..)) => return self.sweep_spans(d, other),
            _ => {}
        }
        let r = self.centre - other.centre;
        let (mut t_in, mut t_out) = (0.0_f32, 1.0_f32);
        // The axis entered last, and when.
        let mut met: Option<(f32, Vec2)> = None;
        for n in self.axes_with(other) {
            let reach = self.radius(n) + other.radius(n);
            let (r, d) = (r.dot(n), d.dot(n));
            if d == 0.0 {
                if r.abs() >= reach {
                    return None;
                }
                continue;
            }
            let (t0, t1) = ((-reach - r) / d, (reach - r) / d);
            let (near, far) = if t0 < t1 { (t0, t1) } else { (t1, t0) };
            if met.is_none_or(|(entered, _)| near > entered) {
                met = Some((near, n));
            }
            t_in = t_in.max(near);
            t_out = t_out.min(far);
        }
        if t_in >= t_out {
            return None;
        }
        met.map(|(_, n)| (t_in, n))
    }

    /// [`Shape::sweep`] with a polygon: the same slab test, each shape's projection on an axis running from its least
    /// to its greatest ([`Shape::span`]). On each axis the moving shape's projection, `r` past the other's centre's,
    /// overlaps the other's while `r` lies between the other's least less its greatest and the other's greatest less
    /// its least.
    fn sweep_spans(&self, d: Vec2, other: &Shape) -> Option<(f32, Vec2)> {
        let r = self.centre - other.centre;
        let (mut t_in, mut t_out) = (0.0_f32, 1.0_f32);
        // The axis entered last, and when.
        let mut met: Option<(f32, Vec2)> = None;
        for n in self.axes().chain(other.axes()) {
            let ((lo, hi), (other_lo, other_hi)) = (self.span(n), other.span(n));
            let (low, high) = (other_lo - hi, other_hi - lo);
            let (r, d) = (r.dot(n), d.dot(n));
            if d == 0.0 {
                if r <= low || r >= high {
                    return None;
                }
                continue;
            }
            let (t0, t1) = ((low - r) / d, (high - r) / d);
            let (near, far) = if t0 < t1 { (t0, t1) } else { (t1, t0) };
            if met.is_none_or(|(entered, _)| near > entered) {
                met = Some((near, n));
            }
            t_in = t_in.max(near);
            t_out = t_out.min(far);
        }
        if t_in >= t_out {
            return None;
        }
        met.map(|(_, n)| (t_in, n))
    }

    /// Whether the shape overlaps no solid tile of `grid` and lies inside the map: invariant I2's test
    /// (`docs/movement.md > 3`). An axis-aligned rectangle by its box (`nav::box_clear`). An oriented one or a circle
    /// by its bounding box first, which settles it where that is clear, else by [`Shape::overlaps`] against each solid
    /// tile the box overlaps, the tiles off the map among them: exact, so a turned Silhouette or a circle is clear of a
    /// corner that its edge clears, as on a path that cuts the corner.
    pub fn clear_on(&self, grid: &NavGrid) -> bool {
        let half = self.bound_half();
        if nav::box_clear(grid, half, self.centre) {
            return true;
        }
        if self.form == Form::Rect || !self.centre.is_finite() {
            return false;
        }
        let (first, last) = tiles_overlapped(self.centre - half, self.centre + half);
        (first.y..=last.y).all(|y| {
            (first.x..=last.x).all(|x| {
                let tile = TilePos::new(x, y);
                !grid.is_solid(tile) || !self.overlaps(&Shape::tile(tile))
            })
        })
    }

    /// The part of `d` (`0..1`) the shape travels before it first enters a solid tile of `grid`, the tiles
    /// off the map among them: the earliest [`Shape::sweep`] against each solid tile its bounding box overlaps on the
    /// way. 0 if it is in one already, `None` if it enters none. Exact, for a shape of any orientation and a circle.
    pub fn tile_contact(&self, d: Vec2, grid: &NavGrid) -> Option<f32> {
        if !(self.centre.is_finite() && d.is_finite()) {
            return Some(0.0);
        }
        if d == Vec2::ZERO {
            return (!self.clear_on(grid)).then_some(0.0);
        }
        let half = self.bound_half();
        let (lo, hi) = (self.centre - half, self.centre + half);
        let (first, last) = tiles_overlapped(lo.min(lo + d), hi.max(hi + d));
        let mut earliest: Option<f32> = None;
        for y in first.y..=last.y {
            for x in first.x..=last.x {
                let tile = TilePos::new(x, y);
                if !grid.is_solid(tile) {
                    continue;
                }
                if let Some((t, _)) = self.sweep(d, &Shape::tile(tile)) {
                    earliest = Some(earliest.map_or(t, |e| e.min(t)));
                }
            }
        }
        earliest
    }

    /// Tile `tile`'s square.
    fn tile(tile: TilePos) -> Self {
        let half = Vec2::splat(SU_PER_GU / 2.0);
        Self::rect(tile.corner() + half, half)
    }

    /// Its edge directions, unit vectors: along its length and across it (`x` and `y` for an axis-aligned one, and
    /// for a circle, whose frame is the map's; a polygon's frame's).
    fn edges(&self) -> (Vec2, Vec2) {
        match self.form {
            Form::Oriented(u) | Form::Polygon(u, _) => (u, Vec2::new(-u.y, u.x)),
            Form::Rect | Form::Circle => (Vec2::X, Vec2::Y),
        }
    }

    /// The four axes of the separating-axis test between it and `other`: the edge directions of both.
    fn axes_with(&self, other: &Shape) -> [Vec2; 4] {
        let ((a, b), (c, d)) = (self.edges(), other.edges());
        [a, b, c, d]
    }

    /// The axes of the separating-axis test it brings: its edge directions, or a polygon's edges' normals.
    fn axes(&self) -> impl Iterator<Item = Vec2> {
        let polygon = self.as_polygon();
        let (u, v) = self.edges();
        let rectangle = polygon.is_none().then_some([u, v]);
        (rectangle.into_iter().flatten()).chain(polygon.into_iter().flat_map(|p| p.axes()))
    }

    /// Its projection on the unit vector `n`, from its centre's: `(least, greatest)`, `±` [`Shape::radius`] but for a
    /// polygon.
    fn span(&self, n: Vec2) -> (f32, f32) {
        match self.as_polygon() {
            Some(polygon) => polygon.span(n),
            None => (-self.radius(n), self.radius(n)),
        }
    }

    /// Its polygon where it lies, for a polygon.
    fn as_polygon(&self) -> Option<Polygon> {
        match self.form {
            Form::Polygon(axis, vertices) => Some(Polygon {
                centre: self.centre,
                axis,
                vertices,
            }),
            _ => None,
        }
    }

    /// Half its extent along the unit vector `n`: how far its projection on `n` reaches from its centre's (a circle's
    /// radius, whatever `n`).
    fn radius(&self, n: Vec2) -> f32 {
        if self.form == Form::Circle {
            return self.half.x;
        }
        let (u, v) = self.edges();
        self.half.x * u.dot(n).abs() + self.half.y * v.dot(n).abs()
    }

    /// `point` in its own frame, from its centre: along its length and across it.
    fn local(&self, point: Vec2) -> Vec2 {
        let r = point - self.centre;
        match self.form {
            Form::Oriented(u) | Form::Polygon(u, _) => Vec2::new(r.dot(u), r.y * u.x - r.x * u.y),
            Form::Rect | Form::Circle => r,
        }
    }

    /// Whether the circle of radius `radius` around `centre` overlaps this rectangle, strictly: `centre` is nearer to
    /// it than `radius` ([`Shape::distance_to`]), or, for a circle of no size, inside it, as a point would be.
    fn overlaps_circle(&self, centre: Vec2, radius: f32) -> bool {
        if let Some(polygon) = self.as_polygon() {
            return polygon.overlaps_circle(centre, radius);
        }
        let apart = self.local(centre).abs() - self.half;
        (apart.x < 0.0 && apart.y < 0.0) || apart.max(Vec2::ZERO).length() < radius
    }

    /// The sweep of the circle of radius `radius` around `p`, moving along `d`, against this shape, which stands
    /// ([`Shape::sweep`]): the sweep of its centre against this shape grown by `radius`, which its centre is inside
    /// where the circle overlaps this shape. A circle grown is a bigger circle. A rectangle grown is rounded: it is
    /// the rectangle lengthened by `radius` at both ends, the rectangle widened by it at both sides, and the circles
    /// of radius `radius` round its corners. The line of the move crosses each part for a stretch, and the grown
    /// shape, which is convex, from the earliest entry into a part to the latest exit; the move meets it where that
    /// begins, across the part it enters, if it does before that ends. The direction they meet on is that part's: the
    /// edge direction a grown rectangle is entered across, with its frame's sign, or the line from a circle's centre to
    /// where it is entered, signed as the map's axes are. Neither turns with the side the move comes from, as for two
    /// rectangles ([`Shape::sweep`]), so a shape moving against a circle meets it on the direction the circle moving
    /// back would.
    fn swept_by(&self, p: Vec2, d: Vec2, radius: f32) -> Option<(f32, Vec2)> {
        let mut grown: Option<(f32, f32, Vec2)> = None;
        let mut add = |part: Option<(f32, f32, Vec2)>| {
            let Some((enter, exit, n)) = part else {
                return;
            };
            grown = Some(match grown {
                Some((first, last, met)) if first <= enter => (first, last.max(exit), met),
                Some((_, last, _)) => (enter, last.max(exit), n),
                None => (enter, exit, n),
            });
        };
        if self.form == Form::Circle {
            add(crossing_circle(p, d, self.centre, self.half.x + radius));
        } else if let Some(polygon) = self.as_polygon() {
            polygon.grown(p, d, radius).for_each(add);
        } else {
            for grow in [Vec2::new(radius, 0.0), Vec2::new(0.0, radius)] {
                let half = self.half + grow;
                add(Shape { half, ..*self }.crossing(p, d));
            }
            for corner in self.corners() {
                add(crossing_circle(p, d, corner, radius));
            }
        }
        let (enter, exit, n) = grown?;
        // Resting against this shape, within the rounding of positions: a move up to a contact found by a sweep leaves
        // the circle there, a rounding off it or into it. It meets the shape at once if the move closes on it, and is
        // free if the move leaves it or slides along it, as a box resting on another is (`movement::space::resting`):
        // else a rounding into it would hold the circle there whichever way it moved, and a rounding off it would let
        // it creep closer by a rounding a tick.
        let rounding = rounding(p, self.centre);
        if (self.distance_to(p) - radius).abs() <= rounding {
            return self.closes_on(p, d, rounding).then_some((0.0, n));
        }
        let t = enter.max(0.0);
        (t < exit.min(1.0)).then_some((t, n))
    }

    /// Whether the move `d` of the centre `p` of a circle resting against this shape ([`Shape::swept_by`]) closes on
    /// it: its part toward the shape's point nearest to `p` is more than `rounding`. A move along the shape's edge,
    /// toward it by no more than a rounding of its direction, slides along it.
    fn closes_on(&self, p: Vec2, d: Vec2, rounding: f32) -> bool {
        (self.nearest_point(p) - p).normalize_or_zero().dot(d) > rounding
    }

    /// The stretch `(enter, exit)` of the line `p + t d` inside this rectangle, strictly, and the edge direction it
    /// enters across: the separating-axis test of [`Shape::sweep`] for a point, along the whole line. `None` if the
    /// line never enters it. A polygon's by its edges' half-planes, entered across an edge whose normal it gives.
    fn crossing(&self, p: Vec2, d: Vec2) -> Option<(f32, f32, Vec2)> {
        if let Some(polygon) = self.as_polygon() {
            return polygon.crossing(p, d);
        }
        let r = p - self.centre;
        let (u, v) = self.edges();
        let mut met: Option<(f32, Vec2)> = None;
        let mut exit = f32::INFINITY;
        for (n, reach) in [(u, self.half.x), (v, self.half.y)] {
            let (r, d) = (r.dot(n), d.dot(n));
            if d == 0.0 {
                if r.abs() >= reach {
                    return None;
                }
                continue;
            }
            let (t0, t1) = ((-reach - r) / d, (reach - r) / d);
            let (near, far) = if t0 < t1 { (t0, t1) } else { (t1, t0) };
            if met.is_none_or(|(entered, _)| near > entered) {
                met = Some((near, n));
            }
            exit = exit.min(far);
        }
        let (enter, n) = met?;
        (enter < exit).then_some((enter, exit, n))
    }

    /// Its corners: a rectangle's four, a polygon's vertices in their turn. A circle has none, and asking a circle is
    /// a bug: it panics. This module's methods never ask one, as they take a circle's own arithmetic, and their callers
    /// mustn't.
    pub fn corners(&self) -> impl Iterator<Item = Vec2> + Clone {
        let polygon = match self.form {
            Form::Circle => unreachable!("a circle has no corners"),
            Form::Polygon(..) => self.as_polygon(),
            Form::Rect | Form::Oriented(_) => None,
        };
        let (u, v) = self.edges();
        let (along, across) = (u * self.half.x, v * self.half.y);
        let rectangle = polygon.is_none().then_some([
            self.centre + along + across,
            self.centre + along - across,
            self.centre - along - across,
            self.centre - along + across,
        ]);
        let vertices = (polygon.into_iter()).flat_map(|p| (0..p.vertices.len()).map(move |i| p.corner(i)));
        rectangle.into_iter().flatten().chain(vertices)
    }

    /// Its area, su²: a rectangle's length by its width, a circle's `π r²`, a polygon's by its vertices
    /// (the shoelace formula, in its own frame).
    pub fn area(&self) -> f32 {
        match self.as_polygon() {
            Some(polygon) => polygon.area(),
            None if self.form == Form::Circle => math::PI * self.half.x * self.half.x,
            None => 4.0 * self.half.x * self.half.y,
        }
    }

    /// Its radius, for a circle; `None` for a rectangle or a polygon.
    pub fn round(&self) -> Option<f32> {
        (self.form == Form::Circle).then_some(self.half.x)
    }

    /// Whether it is a rectangle along the map's axes, its own bounding box ([`Shape::bounds`]).
    pub fn axis_aligned(&self) -> bool {
        self.form == Form::Rect
    }
}

/// The first and the last tile (by row and column) that the open box `lo..hi` overlaps: touching a tile's
/// border isn't overlapping it (as `nav::box_clear` counts them).
fn tiles_overlapped(lo: Vec2, hi: Vec2) -> (TilePos, TilePos) {
    let first = TilePos::containing(lo);
    let last = TilePos::new(
        ((hi.x / SU_PER_GU).ceil() as i32 - 1).max(first.x),
        ((hi.y / SU_PER_GU).ceil() as i32 - 1).max(first.y),
    );
    (first, last)
}

/// The stretch `(enter, exit)` of the line `p + t d` nearer than `radius` to `centre`, and the line from `centre` to
/// where it enters, a unit vector signed as the map's axes are ([`signed_as_axes`]); `None` if the line never comes
/// that near, or only touches the circle. Its ends are the roots of `a t² + 2 b t + c`, where the line's distance
/// from `centre` is `radius`: the larger in size first, then the other from their product `c / a`, so that neither
/// loses its digits to a cancellation.
fn crossing_circle(p: Vec2, d: Vec2, centre: Vec2, radius: f32) -> Option<(f32, f32, Vec2)> {
    let m = p - centre;
    let (a, b, c) = (d.dot(d), m.dot(d), m.dot(m) - radius * radius);
    let discriminant = b * b - a * c;
    if radius > 0.0 && a > 0.0 && discriminant > 0.0 {
        let root = discriminant.sqrt();
        let q = if b < 0.0 { root - b } else { -root - b };
        let (t0, t1) = (q / a, c / q);
        let (enter, exit) = if t0 < t1 { (t0, t1) } else { (t1, t0) };
        Some((enter, exit, signed_as_axes((m + d * enter) / radius)))
    } else {
        None
    }
}

/// `n` or `-n`, whichever points as the map's `x` and `y` do: toward positive `x`, or, along the `y` axis, toward
/// positive `y`. The sign of a direction [`Shape::sweep`] meets on that is no rectangle's edge direction.
fn signed_as_axes(n: Vec2) -> Vec2 {
    if n.x > 0.0 || (n.x == 0.0 && n.y > 0.0) { n } else { -n }
}

/// The rounding of positions at `a` and `b`, su: four float steps of the largest of their coordinates (of 1 su at
/// least). Two shapes whose gap is within it touch ([`Shape::swept_by`]).
fn rounding(a: Vec2, b: Vec2) -> f32 {
    4.0 * f32::EPSILON * a.abs().max_element().max(b.abs().max_element()).max(1.0)
}

/// The half extents of the axis-aligned box around a rectangle with half extents `half` whose length lies
/// along the unit vector `axis`: `(|cos| hl + |sin| hw, |sin| hl + |cos| hw)`. Facing along an axis it is `half`
/// itself, on its side `half` swapped; at 45°, a 56x40 Silhouette's is 67.9 su square.
pub fn bounding_half(half: Vec2, axis: Vec2) -> Vec2 {
    let (c, s) = (axis.x.abs(), axis.y.abs());
    Vec2::new(c * half.x + s * half.y, s * half.x + c * half.y)
}

#[cfg(test)]
mod tests;
