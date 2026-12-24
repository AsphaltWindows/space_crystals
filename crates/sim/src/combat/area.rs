//! Area damage — `systems/combat.md > AoEDamage`: the one path of every area attack in the game. A grenade's blast
//! calls it now (`super::projectiles`), and the Rocketman's missiles' bursts, normal and locked; the mortar's, the
//! bombs', the shells' and the mines' will. Single-target damage keeps its own path (`super::damage`).
//!
//! - **Who is hit** ([`hits_domain`]): every destructible object whose domain the blast's TargetDomain reaches, the
//!   attack's, or for the Rocketman's missiles the domain of what they were fired at ([`blast_domain`]), any owner, the
//!   attacker's own objects and the attacker itself included: `systems/combat.md > AoEDamage`. Underground objects too,
//!   seen or not: this module never asks whom an object is hidden from (`crate::vision::hidden`).
//! - **How much** ([`strike`]): the exact area of the circle inside each object's shape ([`covered`]: its footprint, or
//!   its Silhouette as it lies, a rectangle axis-aligned or turned, a circle or a polygon, as every [`Shape`] is)
//!   makes its damage share, its effective armour (its FullArmor, its PointArmor for each [`LIGHT_INFANTRY_AREA`] of
//!   its area, by the fraction of its shape covered: [`full_armor`]) and its minimum; the directional zone is taken
//!   from the circle's centre. Each object hit is one [`Hit`] on the tick's list, which resolves it in
//!   `> DamageModifierOrder`'s steps like any hit, its Shields first at full value (`super::resolve`).
//! - **Determinism**: the overlap is exact, in `f32`, with only basic arithmetic and `crate::math`'s `asin` and `sqrt`
//!   (libm): the same bits on every machine. A unit test pins some of them.

use glam::Vec2;

use super::damage::{Hit, directional_multiplier};
use super::targeting::{TargetView, Targets};
use crate::defs::{AttackAttrs, BlastDomain, Domain, LIGHT_INFANTRY_DIAMETER, TargetDomain, TargetType};
use crate::ids::ObjectId;
use crate::math::{self, PI};
use crate::ruleset::rules;
use crate::shape::Shape;

/// The area of a light infantry unit's round Silhouette ([`LIGHT_INFANTRY_DIAMETER`] across), in su², the circle's own
/// (`systems/units.md > FullArmor`): against area damage, each such area of an object carries its PointArmor
/// ([`full_armor`]).
pub const LIGHT_INFANTRY_AREA: f32 = PI * (LIGHT_INFANTRY_DIAMETER / 2.0) * (LIGHT_INFANTRY_DIAMETER / 2.0);

/// `systems/units.md > FullArmor`: the FullArmor of an object with PointArmor `point` whose area is `area` (su²,
/// `defs::ObjectDef::area`), its PointArmor for each [`LIGHT_INFANTRY_AREA`] of it, for every object. Area damage
/// meets it in proportion to the part of the shape it covers (`systems/combat.md > AoEDamage`, [`share`]).
pub fn full_armor(point: f32, area: f32) -> f32 {
    point * area / LIGHT_INFANTRY_AREA
}

/// An area attack's effect where it lands (`systems/combat.md > AoEDamage`): a circle of uniform damage.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Blast {
    /// The object whose attack it is; it may be gone (a projectile lands even if its shooter died:).
    pub attacker: ObjectId,
    /// The circle's centre, space units.
    pub at: Vec2,
    /// The AoERadius, space units.
    pub radius: f32,
    /// The attack's Damage: the total over the circle.
    pub damage: f32,
    /// The attack's TargetDomain ([`hits_domain`]).
    pub domain: TargetDomain,
}

/// `systems/combat.md > AoEDamage`: whether area damage of TargetDomain `attack` hits an object of domain `target`
/// (structures stand on the ground: `super::object_domain`). A Ground blast hits every Underground unit, surfaced or
/// not (a surfaced one is a Ground unit by its type, `UnitDef::domain`), where a single-target Ground attack targets
/// only surfaced ones (`super::domain_allows`).
pub fn hits_domain(attack: TargetDomain, target: Domain) -> bool {
    match (attack, target) {
        (TargetDomain::Universal, _)
        | (TargetDomain::Ground, Domain::Ground | Domain::Underground)
        | (TargetDomain::Air, Domain::Air) => true,
        (TargetDomain::Ground, Domain::Air) | (TargetDomain::Air, Domain::Ground | Domain::Underground) => false,
    }
}

/// The TargetDomain of the blast of attack `attrs` fired at an object of domain `target`, or at the ground with
/// none (an Attack Ground), fixed as it is fired: by its def's [`BlastDomain`] (`TargetType::AoE`).
/// - **The attack's** (`BlastDomain::Attack`, every area attack's but the Rocketman's): its TargetDomain
///   (`systems/combat.md > AoEDamage`), a Universal blast every domain. A single-target attack's projectile hits in its
///   TargetDomain too (`super::projectiles`).
/// - **The target's** (`BlastDomain::Target`, the Rocketman's missiles: `factions/gdo/units/rocketman.md >
///   AttackAttributes (normal attack)`): its target's domain: Air for an air target and Ground for any
///   other, a ground or an underground one, or the ground (the Ground blast hits ground and underground objects alike:
///   [`hits_domain`]).
///
/// Placeholder (not in the design: what a missile fired at an object that left the game while it was being fired, in
/// its Firing, keeps): it is launched at the spot alone (`AttackPhase::FiringAt`'s target is cleared then), as at the
/// ground, a Ground blast.
pub(super) fn blast_domain(attrs: &AttackAttrs, target: Option<Domain>) -> TargetDomain {
    match (attrs.target_type, target) {
        (
            TargetType::AoE {
                blast: BlastDomain::Target,
                ..
            },
            Some(Domain::Air),
        ) => TargetDomain::Air,
        (
            TargetType::AoE {
                blast: BlastDomain::Target,
                ..
            },
            Some(Domain::Ground | Domain::Underground) | None,
        ) => TargetDomain::Ground,
        (
            TargetType::SingleTarget
            | TargetType::AoE {
                blast: BlastDomain::Attack,
                ..
            },
            _,
        ) => attrs.target_domain,
    }
}

/// The area of the part of the circle of `radius` around `centre` that lies inside the axis-aligned rectangle with
/// corners `lo` and `hi` (space units, square space units back): exact, up to `f32` rounding, and the same bits on every
/// machine (module docs). 0 for a rectangle the circle doesn't reach, the rectangle's area for one wholly inside the
/// circle, the circle's for a circle wholly inside the rectangle.
pub fn overlap(centre: Vec2, radius: f32, lo: Vec2, hi: Vec2) -> f32 {
    let (lo, hi) = (lo - centre, hi - centre);
    let r = radius;
    if r <= 0.0 || hi.x <= lo.x || hi.y <= lo.y {
        return 0.0;
    }
    let squared = |v: Vec2| v.x * v.x + v.y * v.y;
    // The rectangle's point nearest to the centre, and its corner farthest from it.
    let nearest = Vec2::ZERO.clamp(lo, hi);
    if squared(nearest) >= r * r {
        return 0.0;
    }
    let farthest = lo.abs().max(hi.abs());
    let rect = (hi.x - lo.x) * (hi.y - lo.y);
    if squared(farthest) <= r * r {
        return rect;
    }
    let circle = PI * r * r;
    if lo.x <= -r && hi.x >= r && lo.y <= -r && hi.y >= r {
        return circle;
    }
    // The circle's halves above and below its centre's line, each folded onto the upper side.
    let area = if lo.y >= 0.0 {
        above(lo.x, hi.x, lo.y, r) - above(lo.x, hi.x, hi.y, r)
    } else if hi.y <= 0.0 {
        above(lo.x, hi.x, -hi.y, r) - above(lo.x, hi.x, -lo.y, r)
    } else {
        2.0 * above(lo.x, hi.x, 0.0, r) - above(lo.x, hi.x, hi.y, r) - above(lo.x, hi.x, -lo.y, r)
    };
    area.clamp(0.0, rect.min(circle))
}

/// The area of the circle of radius `r` around the origin between `x0` and `x1` (`x0 <= x1`) and at or beyond `y`
/// (`y >= 0`), up the y axis: the integral of `√(r² − x²) − y` over the `x` where the circle reaches beyond `y`.
fn above(x0: f32, x1: f32, y: f32, r: f32) -> f32 {
    if y >= r {
        return 0.0;
    }
    // Where the line at `y` crosses the circle.
    let reach = math::sqrt((r * r - y * y).max(0.0));
    let x0 = x0.clamp(-reach, reach);
    let x1 = x1.clamp(-reach, reach);
    // An antiderivative of `√(r² − x²) − y`.
    let integral = |x: f32| {
        let half_chord = math::sqrt((r * r - x * x).max(0.0));
        0.5 * (x * half_chord + r * r * math::asin((x / r).clamp(-1.0, 1.0))) - y * x
    };
    integral(x1) - integral(x0)
}

/// The area of the part of the circle of `radius` around `centre` inside `shape`, and `shape`'s own area, both su²:
/// exact, up to `f32` rounding, and the same bits on every machine (module docs). An axis-aligned rectangle's by
/// [`overlap`], its own area from its corners; a circle's by the lens the two circles share ([`lens`]); a turned
/// rectangle's as the polygon of its corners, and a polygon's, by the circle's part of the triangle from the circle's
/// centre to each of its edges ([`in_polygon`]). None of a shape the circle doesn't overlap ([`Shape::overlaps`]).
pub fn covered(centre: Vec2, radius: f32, shape: &Shape) -> (f32, f32) {
    if shape.axis_aligned() {
        let (lo, hi) = shape.bounds();
        return (overlap(centre, radius, lo, hi), (hi.x - lo.x) * (hi.y - lo.y));
    }
    let area = shape.area();
    if radius <= 0.0 || !shape.overlaps(&Shape::circle(centre, radius)) {
        return (0.0, area);
    }
    let inside = match shape.round() {
        Some(round) => lens(centre.distance(shape.centre()), radius, round),
        None => in_polygon(centre, radius, shape.corners(), area),
    };
    (inside, area)
}

/// The area two circles share, of radii `r0` and `r1`, their centres `d` apart: none apart, the smaller circle's inside
/// the other, else the two segments their common chord cuts off, each `r² acos(x / r) − x √(r² − x²)` for the chord at
/// `x` from its circle's centre toward the other's (past its centre when `x` is negative).
fn lens(d: f32, r0: f32, r1: f32) -> f32 {
    if d >= r0 + r1 {
        return 0.0;
    }
    if d <= (r0 - r1).abs() {
        let r = r0.min(r1);
        return PI * r * r;
    }
    let x0 = (d * d + r0 * r0 - r1 * r1) / (2.0 * d);
    let segment = |r: f32, x: f32| {
        let acos = PI / 2.0 - math::asin((x / r).clamp(-1.0, 1.0));
        r * r * acos - x * math::sqrt((r * r - x * x).max(0.0))
    };
    segment(r0, x0) + segment(r1, d - x0)
}

/// The area of the part of the circle of `radius` around `centre` inside the convex polygon with the corners `corners`,
/// in either turn, whose own area is `area`: the sum over its edges of the circle's part of the triangle from `centre`
/// to the edge, signed by the triangle's turn ([`in_triangle`]), so that the parts outside the polygon cancel. Its own
/// area when every corner is inside the circle, the circle's when the circle is inside every edge.
fn in_polygon(centre: Vec2, radius: f32, corners: impl Iterator<Item = Vec2> + Clone, area: f32) -> f32 {
    let r = radius;
    if corners.clone().all(|c| c.distance_squared(centre) <= r * r) {
        return area;
    }
    let edges = || corners.clone().zip(corners.clone().cycle().skip(1));
    // The polygon's turn: the sign of twice its signed area, counter-clockwise positive.
    let turn = (edges().map(|(a, b)| (a - centre).perp_dot(b - centre)).sum::<f32>()).signum();
    let circle = PI * r * r;
    if edges().all(|(a, b)| turn * (b - a).perp_dot(centre - a) >= r * (b - a).length()) {
        return circle;
    }
    let signed: f32 = edges().map(|(a, b)| in_triangle(a - centre, b - centre, r)).sum();
    (signed * turn).clamp(0.0, area.min(circle))
}

/// The signed area of the part of the circle of radius `r` around the origin inside the triangle from the origin to
/// `a` and `b`: positive when it turns counter-clockwise, from `a` to `b`. Its edge from `a` to `b` crosses the circle
/// at most twice, at the roots of `qa t² + 2 qb t + qc` (the larger in size first, then the other from their product,
/// as `crate::shape` finds a line's crossings of a circle). Out to the circle's edge the triangle's parts are sectors,
/// `r² θ / 2` for the angle `θ` each spans; the stretch of its edge inside the circle makes a triangle, half the cross
/// product of its ends.
fn in_triangle(a: Vec2, b: Vec2, r: f32) -> f32 {
    let sector = |p: Vec2, q: Vec2| 0.5 * r * r * math::atan2(p.perp_dot(q), p.dot(q));
    let e = b - a;
    let (qa, qb, qc) = (e.dot(e), a.dot(e), a.dot(a) - r * r);
    let discriminant = qb * qb - qa * qc;
    if qa <= 0.0 || discriminant <= 0.0 {
        return sector(a, b);
    }
    let root = math::sqrt(discriminant);
    let k = if qb < 0.0 { root - qb } else { -root - qb };
    let (t0, t1) = (k / qa, qc / k);
    let (enter, exit) = if t0 < t1 { (t0, t1) } else { (t1, t0) };
    if exit <= 0.0 || enter >= 1.0 {
        return sector(a, b);
    }
    let p = if enter <= 0.0 { a } else { a + e * enter };
    let q = if exit >= 1.0 { b } else { a + e * exit };
    sector(a, p) + 0.5 * p.perp_dot(q) + sector(q, b)
}

/// `systems/combat.md > AoEDamage`: the hits of `blast` on `targets` (phase 5e's snapshot: the positions after
/// movement, the HP before this tick's hits), put on the tick's list `hits` in id order, one for each object it
/// reaches ([`hits_domain`]) whose shape the circle overlaps. For an object whose shape has the area `A`, `a` of it
/// inside the circle of area `C`:
/// - its **damage share**: `Damage × a / C`. Its Shields take that share at full value (`> DamageModifierOrder`;
///   `super::resolve`);
/// - its **effective armor**: `FullArmor × a / A`, its FullArmor from its own area ([`full_armor`]; a near-ellipse's
///   exact, `defs::ObjectDef::area`), in place of the PointArmor of a single-target hit;
/// - its **directional zone**, from the angle from the unit's centre to the blast's centre (`> DirectionalArmor`, for
///   an object with DirectionalArmor; a blast right on its centre counts as side-on, as a single-target shot
///   from on top of it does: `super::directional_multiplier`);
/// - its **minimum**: `MinimumDamage × a / A` (`> MinimumDamage > AoE`).
pub(super) fn strike(blast: &Blast, targets: &Targets, hits: &mut Vec<Hit>) {
    let circle = PI * blast.radius * blast.radius;
    if circle <= 0.0 {
        return;
    }
    // Friendly fire: every object whose domain the blast hits, whoever owns it, the attacker and its owner's objects
    // included. No owner filter.
    for t in targets.all() {
        if !hits_domain(blast.domain, t.domain) {
            continue;
        }
        let (inside, total) = covered(blast.at, blast.radius, &t.shape);
        if inside <= 0.0 || total <= 0.0 {
            continue;
        }
        let directional = if t.directional_armor {
            directional_multiplier(t.facing, blast.at - t.pos)
        } else {
            1.0
        };
        hits.push(share(
            blast.attacker,
            t,
            blast.damage,
            inside,
            total,
            circle,
            directional,
        ));
    }
}

/// `systems/combat.md > AoEDamage`: the hit on `t` of `attacker`'s area attack of `damage` over an area `area`, `inside`
/// of which lies inside `t`'s shape, whose own area is `total` (`inside` > 0, `total` > 0): its damage share `damage ×
/// inside / area`, its effective armour `FullArmor × inside / total` with FullArmor from its own area ([`full_armor`],
/// `TargetView::area`), its minimum `MinimumDamage × inside / total`, and the DirectionalArmor multiplier
/// `directional`. The one place these rules are written: [`strike`]'s, for a circle, and a Shroud's release, over its
/// cloud (`crate::shroud`), whose areas are counts of points.
pub(super) fn share(
    attacker: ObjectId,
    t: &TargetView,
    damage: f32,
    inside: f32,
    total: f32,
    area: f32,
    directional: f32,
) -> Hit {
    let fraction = inside / total;
    Hit {
        attacker,
        target: t.id,
        damage: damage * (inside / area),
        pre_armor: t.pre_armor,
        armor: full_armor(t.point_armor, t.area) * fraction,
        directional,
        minimum: rules().tuning.combat.minimum_damage * fraction,
    }
}

#[cfg(test)]
mod tests;
