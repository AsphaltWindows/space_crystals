//! A convex polygon where it lies: the figure of a polygon [`Shape`](super::Shape), a trapezoid or a near-ellipse
//! Silhouette (`systems/units.md > Unit > Silhouette`), turned with its unit's facing as an oriented rectangle is.
//! Its vertices lie in its own frame (`x` along the facing), counter-clockwise: the interior is on the left of each
//! edge, from a vertex to the next, and its centre is inside it. Each query works in that frame, on the vertices as
//! its def gives them, and turns its answer back into the map's, with the rectangles' arithmetic: + − × ÷ and square
//! roots.

use std::iter;

use glam::Vec2;

use super::{crossing_circle, signed_as_axes};

/// A polygon where it lies.
#[derive(Copy, Clone, Debug)]
pub(super) struct Polygon {
    /// Its centre, on the map.
    pub(super) centre: Vec2,
    /// Its own frame's `x` on the map, a unit vector: its unit's facing.
    pub(super) axis: Vec2,
    /// Its vertices in its own frame, from its centre, counter-clockwise.
    pub(super) vertices: &'static [Vec2],
}

impl Polygon {
    /// `point` in its own frame, from its centre, as an oriented rectangle measures it (`Shape::local`).
    pub(super) fn local(&self, point: Vec2) -> Vec2 {
        self.local_dir(point - self.centre)
    }

    /// The map's direction `d` in its own frame.
    fn local_dir(&self, d: Vec2) -> Vec2 {
        let u = self.axis;
        Vec2::new(d.dot(u), d.y * u.x - d.x * u.y)
    }

    /// Its own frame's direction `l` on the map.
    pub(super) fn turned(&self, l: Vec2) -> Vec2 {
        let u = self.axis;
        Vec2::new(u.x * l.x - u.y * l.y, u.y * l.x + u.x * l.y)
    }

    /// Its vertices on the map.
    pub(super) fn corner(&self, i: usize) -> Vec2 {
        self.centre + self.turned(self.vertices[i])
    }

    /// Its vertices from its centre, in the map's frame.
    pub(super) fn offsets(&self) -> impl Iterator<Item = Vec2> + use<> {
        let polygon = *self;
        (polygon.vertices.iter()).map(move |&v| polygon.turned(v))
    }

    /// Its edges in its own frame, each from a vertex to the next.
    fn edges(&self) -> impl Iterator<Item = (Vec2, Vec2)> + use<> {
        let vertices = self.vertices;
        (0..vertices.len()).map(move |i| (vertices[i], vertices[(i + 1) % vertices.len()]))
    }

    /// Its edges' lines in its own frame, each its outward unit normal `n` and its distance `c` from the centre along
    /// `n`: the inside of the edge is `n · x < c`.
    fn planes(&self) -> impl Iterator<Item = (Vec2, f32)> + use<> {
        self.edges().map(|(a, b)| {
            let e = b - a;
            let n = Vec2::new(e.y, -e.x) / e.length();
            (n, n.dot(a))
        })
    }

    /// The axes of the separating-axis test it brings (`Shape::sweep`): its edges' normals on the map, each signed as
    /// its frame's axes are ([`signed_as_axes`] in its own frame), so that a rectangle's are its length and the
    /// direction across it, as an oriented rectangle's edge directions are.
    pub(super) fn axes(&self) -> impl Iterator<Item = Vec2> + use<> {
        let polygon = *self;
        self.planes().map(move |(n, _)| polygon.turned(signed_as_axes(n)))
    }

    /// Its projection on the map's unit vector `n`, from its centre's: `(least, greatest)`.
    pub(super) fn span(&self, n: Vec2) -> (f32, f32) {
        let n = self.local_dir(n);
        (self.vertices.iter()).fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), v| {
            let along = v.dot(n);
            (lo.min(along), hi.max(along))
        })
    }

    /// Whether its own frame's point `l` is inside it, its edges included or, `strictly`, left out: on the left of
    /// each edge, by the cross product of the edge and the line from its start to `l`.
    fn holds(&self, l: Vec2, strictly: bool) -> bool {
        self.edges().all(|(a, b)| {
            let side = (b - a).perp_dot(l - a);
            side > 0.0 || (!strictly && side == 0.0)
        })
    }

    /// Whether it covers `point`, its edges half-open as a rectangle's are (`Shape::covers`): an edge whose outward
    /// normal points toward its frame's negative `x`, or straight toward negative `y`, is its own, the others aren't.
    /// An edge from `a` to `b` has the outward normal `(e.y, −e.x)`, `e = b − a`.
    pub(super) fn covers(&self, point: Vec2) -> bool {
        let l = self.local(point);
        self.edges().all(|(a, b)| {
            let e = b - a;
            let side = e.perp_dot(l - a);
            side > 0.0 || (side == 0.0 && (e.y < 0.0 || (e.y == 0.0 && e.x > 0.0)))
        })
    }

    /// Whether the circle of radius `radius` around `centre` overlaps it, strictly: `centre` is nearer to it than
    /// `radius`, or, for a circle of no size, inside it, as a point would be (`Shape::overlaps_circle`).
    pub(super) fn overlaps_circle(&self, centre: Vec2, radius: f32) -> bool {
        self.holds(self.local(centre), true) || self.distance_to(centre) < radius
    }

    /// The point of its edges nearest to its own frame's point `l`, in its own frame.
    fn nearest_on_edges(&self, l: Vec2) -> Vec2 {
        let on_edge = (self.edges()).map(|(a, b)| {
            let e = b - a;
            a + e * ((l - a).dot(e) / e.dot(e)).clamp(0.0, 1.0)
        });
        let (_, nearest) = on_edge.fold((f32::INFINITY, l), |(least, nearest), p| {
            let squared = l.distance_squared(p);
            if squared < least {
                (squared, p)
            } else {
                (least, nearest)
            }
        });
        nearest
    }

    /// Its distance from `point`: 0 inside it or on its edge, else to its edges' nearest point (`Shape::distance_to`).
    pub(super) fn distance_to(&self, point: Vec2) -> f32 {
        let l = self.local(point);
        if self.holds(l, false) {
            return 0.0;
        }
        l.distance(self.nearest_on_edges(l))
    }

    /// Its point nearest to `point`: `point` itself inside it, else its edges' nearest (`Shape::nearest_point`).
    pub(super) fn nearest_point(&self, point: Vec2) -> Vec2 {
        let l = self.local(point);
        if self.holds(l, false) {
            return point;
        }
        self.centre + self.turned(self.nearest_on_edges(l))
    }

    /// How far its edge is from its centre along the line to `point` (`Shape::extent_toward`): the nearest of the
    /// edges the line runs out through, each crossed at its distance from the centre over the line's direction's part
    /// along its normal. At its centre, its nearest edge's distance, as a rectangle's half shorter side.
    pub(super) fn extent_toward(&self, point: Vec2) -> f32 {
        let l = self.local(point);
        let length = l.length();
        if length == 0.0 {
            return self.planes().map(|(_, c)| c).fold(f32::INFINITY, f32::min);
        }
        (self.planes())
            .filter_map(|(n, c)| {
                let part = n.dot(l);
                (part > 0.0).then(|| c * length / part)
            })
            .fold(f32::INFINITY, f32::min)
    }

    /// The stretch `(enter, exit)` of the line `p + t d` (on the map) strictly inside it, and the normal of the edge it
    /// enters across, signed as its frame's axes are (`Shape::crossing`). `None` if the line never enters it.
    pub(super) fn crossing(&self, p: Vec2, d: Vec2) -> Option<(f32, f32, Vec2)> {
        let stretch = through(self.local(p), self.local_dir(d), self.planes());
        stretch.map(|(enter, exit, n)| (enter, exit, self.turned(signed_as_axes(n))))
    }

    /// The parts of the polygon grown by `radius` that the line `p + t d` (on the map) crosses, for the sweep of a
    /// circle against it (`Shape::swept_by`): each part's stretch `(enter, exit)` and the direction it is entered on.
    /// The polygon grown is the polygon, the strip `radius` deep beyond each edge, between the lines square to the edge
    /// through its ends, and the circle of radius `radius` round each vertex, all convex. A face's direction is its
    /// normal signed as the frame's axes are, a circle's the line from its centre to where it is entered signed as the
    /// map's (as a rectangle's: `Shape::swept_by`).
    pub(super) fn grown(&self, p: Vec2, d: Vec2, radius: f32) -> impl Iterator<Item = Option<(f32, f32, Vec2)>> {
        let (polygon, p, d) = (*self, self.local(p), self.local_dir(d));
        let strips = self.edges().zip(self.planes()).map(move |((a, b), (n, c))| {
            let along = (b - a) / (b - a).length();
            through(
                p,
                d,
                [
                    (n, c + radius),
                    (-n, -c),
                    (-along, -along.dot(a)),
                    (along, along.dot(b)),
                ],
            )
        });
        let faces = (iter::once(through(p, d, self.planes())).chain(strips))
            .map(move |part| part.map(|(enter, exit, n)| (enter, exit, polygon.turned(signed_as_axes(n)))));
        let rounds = (self.vertices.iter()).map(move |&v| {
            let part = crossing_circle(p, d, v, radius);
            part.map(|(enter, exit, n)| (enter, exit, signed_as_axes(polygon.turned(n))))
        });
        faces.chain(rounds)
    }

    /// Its area, su²: half the sum of its edges' cross products (the shoelace formula), in its own frame.
    pub(super) fn area(&self) -> f32 {
        self.edges().map(|(a, b)| a.perp_dot(b)).sum::<f32>() / 2.0
    }
}

/// The stretch `(enter, exit)` of the line `p + t d` strictly inside every half-plane `n · x < c` of `planes`, and the
/// normal `n` of the one it enters last; `None` if it is never inside them all. A plane the line runs along keeps it
/// out or lets it be, whatever `t`.
fn through(p: Vec2, d: Vec2, planes: impl IntoIterator<Item = (Vec2, f32)>) -> Option<(f32, f32, Vec2)> {
    let mut met: Option<(f32, Vec2)> = None;
    let mut exit = f32::INFINITY;
    for (n, c) in planes {
        let (along, toward) = (n.dot(p), n.dot(d));
        if toward == 0.0 {
            if along >= c {
                return None;
            }
            continue;
        }
        let t = (c - along) / toward;
        if toward > 0.0 {
            exit = exit.min(t);
        } else if met.is_none_or(|(entered, _)| t > entered) {
            met = Some((t, n));
        }
    }
    let (enter, n) = met?;
    (enter < exit).then_some((enter, exit, n))
}
