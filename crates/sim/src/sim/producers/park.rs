//! Parking round a taken rally point: `core/entities.md > Entrance and exit > Exit Doorway` point 7: a newly released
//! vehicle parks at the nearest free spot by a taken rally point, at any rally distance.
//!
//! - **Which move** ([`Sim::park`]): the rally move of a wheeled or tracked vehicle that a building releases through
//!   the doorway of an exit side (`production::ExitDoor::Side`), newly made, when its rally point gives it a Move to a
//!   point (`Sim::rally_order`): today the Factory's Raptor and Twister (`Sim::release_unit`) and the Junkyard's
//!   Seeker and Hand of Heaven, which its pool trains out of the Recruits it holds (`Sim::let_out`, [`Sim::park_out_of`]).
//!   And the Move of a vehicle ejected out of a Tunnel's exit path with no order to its stop point clear of the path
//!   (`factions/syndicate/tunnels.md > Tunnel Structure Sides > Side A`; `Sim::eject_next`), the path's spot its
//!   doorway ([`Sim::park_by`]). Not infantry, which yields; not a unit ejected with an order or released unchanged;
//!   not a unit out of a portal's energy doorway, nor one released into a Tunnel Network or onto a runway .
//! - **Its end**: the move stays the Move to the rally point that every released unit gets, its own destination
//!   (`orders::Order::slot`, as the magic box gives each unit of a group its own) the spot it parks on. It travels
//!   and arrives as any Move does (`systems/controls/command_behaviors.md > MovingToLocation`), and a player's Move,
//!   which nothing here touches, keeps its own arrival. While the rally point is free, the move is what it always was.
//! - **Taken** ([`Parking::takes`]): within the vehicle's reach of the point, the half diagonal of its Silhouette (the
//!   circle its box lies in whichever way it faces, since it comes to rest facing the way its drive there leaves it:
//!   **placeholder reading**), stands a unit of its layer that doesn't yield, a wheeled or tracked vehicle of any owner
//!   (`UnitBaseDef::yields`), or lies a spot another of its owner's vehicles is driving to, the destination of its Move
//!   to a point, within the two reaches: that vehicle's claim, so that two vehicles never head for one spot, whatever
//!   order sent the other there (**placeholder (not in the design: two vehicles on their way to one spot)**, as a
//!   builder's claim on its spot, `sim/spot_work.rs`). Own infantry, which steps aside for a vehicle (point 4), takes
//!   nothing.
//! - **Free**: a spot nothing takes, where the vehicle fits by the rule of every unit put on the map
//!   (`Sim::check_unit_fits_facing`: on the map, its box clear of blocked tiles, of blocking footprints and of the
//!   units of its layer), in four facings 45° apart, and off the lane out of the doorway it left by, the box it has
//!   just outside the exit side, touching it: **placeholder (not in the design: a spot in the doorway's way out)**,
//!   so that a cluster round a point near the building never stalls its doorway. And one it can get to: the straight
//!   way there from where it came out, as wide as the vehicle and `Production::parking_lane_margin_su` more on either
//!   side, meets no unit that takes a spot (but one of its owner's on its way to a claimed spot, which drives on out
//!   of it) and no claimed spot (**placeholder (not in the design: a spot behind the
//!   cluster)**). A spot beyond the vehicles already parked, which it would drive into, is no spot for it: it would
//!   meet them within 3 grid units of its spot, MovingToLocation's Occupied target location, and stop there, in
//!   front of the cluster, as in the line toward the door that the rule does away with. For a vehicle that can't turn
//!   in place (FixedTurnRadiusMovement), one outside both of its turning circles, of its MinimumTurnRadius, at its pose
//!   once out of the doorway: in the lane's box, facing out of it. No turn reaches a point inside one from there; it
//!   would loop for it (`movement::follow`, the forward loop) in front of the door. **Placeholder (not in the design:
//!   a spot inside a vehicle's turning circles)**.
//! - **The search** ([`Parking::spot`]): the rings round the point, `Production::parking_step_su` apart, out as far
//!   as it takes, the nearest free spot at any distance, to the ring past the map's corner farthest from the point; on
//!   each ring its points that far apart, from the one straight beyond the point (on along the way from the door to
//!   it) round both ways in turn, the positive one (clockwise on screen) first, the one back toward the door last. The
//!   first free one is the spot. With none on the map the vehicle drives to the point. **Placeholder (not in the
//!   design: how finely it looks, and which of two spots as near it takes)**.

use glam::Vec2;

use crate::defs::{Domain, MovementAttrs, ObjectKind, UnitBase};
use crate::ids::{ObjectId, PlayerId};
use crate::math::{self, PI};
use crate::object::Object;
use crate::orders::{OrderKind, Target};
use crate::production::{Door, ExitDoor};
use crate::ruleset::rules;
use crate::shape::Shape;
use crate::sim::Sim;
use crate::units::SU_PER_GU;

/// The four facings a free spot fits the vehicle in: east, then each 45° on.
const FACINGS: [f32; 4] = [0.0, PI / 4.0, PI / 2.0, 3.0 * PI / 4.0];

/// A released vehicle's search for its spot round its rally point (module docs).
struct Parking {
    /// The vehicle, its kind and its reach: the half diagonal of its Silhouette.
    unit: ObjectId,
    kind: ObjectKind,
    reach: f32,
    /// Its rally point.
    point: Vec2,
    /// The shapes of the units that take spots: those of its layer that don't yield; each with whether it is one of
    /// its owner's on its way to a claimed spot, which is in no way of its own (module docs, *Free*).
    takers: Vec<(Shape, bool)>,
    /// The spots its owner's other vehicles are driving to, with their reaches.
    claims: Vec<(Vec2, f32)>,
    /// The lane out of the doorway it left by: its box just outside the exit side, touching it.
    lane: Shape,
    /// Where it came out, and half the width of the way it wants from there to its spot.
    from: Vec2,
    across: f32,
    /// For a vehicle that can't turn in place, the centres of its two turning circles at its pose out of the doorway
    /// and their radius, its MinimumTurnRadius (module docs, *Free*); `None` for one that can.
    circles: Option<([Vec2; 2], f32)>,
}

impl Parking {
    /// Whether something takes the vehicle's place at `p` (module docs, *Taken*).
    fn takes(&self, p: Vec2) -> bool {
        self.takers.iter().any(|(shape, _)| shape.distance_to(p) < self.reach)
            || (self.claims.iter()).any(|&(at, reach)| at.distance(p) < self.reach + reach)
    }

    /// The spot the vehicle parks on (module docs, *The search*): the first free point of the rings round its rally
    /// point, from the nearest out, taken in turn from `ahead` (an angle) round both ways. `None` if none is free.
    fn spot(&self, sim: &Sim, ahead: f32) -> Option<Vec2> {
        let step = rules().tuning.production.parking_step_su;
        // Out to the map's corner farthest from the point: no ring beyond it has a point on the map.
        let size = Vec2::new(sim.map.width() as f32, sim.map.height() as f32) * SU_PER_GU;
        let farthest = (self.point - size / 2.0).abs() + size / 2.0;
        let rings = (farthest.length() / step).ceil() as u32;
        (1..=rings).find_map(|ring| {
            let radius = ring as f32 * step;
            // As many points as the ring's length takes `step` apart, and at least 8.
            let count = ((2.0 * PI * radius / step) as u32 + 1).max(8);
            (0..count).find_map(|i| {
                // 0, +1, −1, +2, −2, … of the ring's points from `ahead`.
                let turns = if i % 2 == 1 {
                    i.div_ceil(2) as f32
                } else {
                    -((i / 2) as f32)
                };
                let p = self.point + math::facing_vector(ahead + turns * 2.0 * PI / count as f32) * radius;
                self.free(sim, p).then_some(p)
            })
        })
    }

    /// Whether the vehicle may park at `p` (module docs, *Free*).
    fn free(&self, sim: &Sim, p: Vec2) -> bool {
        sim.map.contains_point(p)
            && !self.takes(p)
            && self.lane.distance_to(p) >= self.reach
            && (self.circles).is_none_or(|(centres, radius)| centres.iter().all(|c| c.distance(p) >= radius))
            && self.reaches(p)
            && (FACINGS.iter()).all(|&facing| {
                sim.check_unit_fits_facing(self.kind, p, facing, Some(self.unit))
                    .is_ok()
            })
    }

    /// Whether the straight way from where the vehicle came out to `p`, [`Parking::across`] either side of it, meets
    /// no unit that takes a spot and no claimed spot (module docs, *Free*).
    fn reaches(&self, p: Vec2) -> bool {
        let way = p - self.from;
        let length = way.length();
        if length == 0.0 {
            return true;
        }
        let lane = Shape::oriented(
            (self.from + p) / 2.0,
            Vec2::new(length / 2.0, self.across),
            way / length,
        );
        !(self.takers.iter()).any(|(shape, driving)| !driving && lane.overlaps(shape))
            && (self.claims.iter()).all(|&(at, reach)| lane.distance_to(at) >= reach)
    }
}

/// The spot `unit` is on its way to, the destination of its Move to a point, current or next (module docs, *Taken*).
fn claimed(unit: &Object) -> Option<Vec2> {
    let orders = unit.orders.as_ref()?;
    let order = (orders.current.as_ref().map(|active| &active.order)).or_else(|| orders.queue.front())?;
    let OrderKind::Move(Target::Point(_)) = order.kind else {
        return None;
    };
    order.destination()
}

/// Whether a unit of `base` takes part in the parking (module docs): a wheeled or tracked vehicle.
fn parks(base: UnitBase) -> bool {
    matches!(base, UnitBase::WheeledVehicle | UnitBase::TrackedVehicle)
}

impl Sim {
    /// Per the module docs: `unit`, just released through `door` with the order its rally point
    /// gives it, parks at the free spot nearest its rally point if that is taken: its Move to the point gets that spot
    /// as its own destination (`orders::Order::slot`). Nothing for any other unit or order, nor with the point free or
    /// no spot free on the map.
    pub(super) fn park(&mut self, unit: ObjectId, door: &Door) {
        self.park_by(unit, door.outward(), door.middle());
    }

    /// [`Sim::park`] for `unit`, just come out with its Move to a point through a doorway in the middle of a side
    /// at `middle` that faces `outward`: an exit side's, or a Tunnel's exit path's spot (module docs).
    pub(in crate::sim) fn park_by(&mut self, unit: ObjectId, outward: Vec2, middle: Vec2) {
        let Some(spot) = self.parking_spot(unit, outward, middle) else {
            return;
        };
        let orders = self.objects.get_mut(&unit).and_then(|o| o.orders.as_mut());
        if let Some(order) = orders.and_then(|orders| orders.queue.back_mut()) {
            order.slot = Some(spot);
        }
    }

    /// [`Sim::park`] for `unit`, which `building`'s pool just trained and let out of its exit side's doorway with its
    /// rally point's order (`Sim::let_out`): through the door it came out of.
    pub(in crate::sim) fn park_out_of(&mut self, building: ObjectId, unit: ObjectId) {
        let (Some(o), Some(pos)) = (self.objects.get(&building), self.objects.get(&unit).map(|o| o.pos)) else {
            return;
        };
        if let Some(ExitDoor::Side(doorway)) = ExitDoor::of(o) {
            let door = doorway.door_at(pos);
            self.park(unit, &door);
        }
    }

    /// The spot of [`Sim::park`], if the unit parks.
    fn parking_spot(&self, unit: ObjectId, outward: Vec2, middle: Vec2) -> Option<Vec2> {
        let o = self.objects.get(&unit)?;
        let def = o.def();
        let unit_def = def.unit.as_ref().filter(|u| parks(u.base))?;
        let order = o.orders.as_ref()?.queue.back()?;
        let OrderKind::Move(Target::Point(point)) = order.kind else {
            return None;
        };
        let size = def.half_extents()?;
        let reach = size.length();
        // Its type's Domain, its own over its base's (`UnitDef::domain`), as the others' below.
        let domain = unit_def.domain();
        let tuning = &rules().tuning.production;
        // Its box out of the doorway, turned to face out of it, as every unit out of a side's is.
        let half = Shape::silhouette(o.kind, Vec2::ZERO, math::vector_angle(outward)).bound_half();
        let depth = outward.abs().dot(half);
        // Its half extents are half its length along its facing and half its width (`ObjectDef::half_extents`).
        let across = size.y + tuning.parking_lane_margin_su;
        // Its pose once out of the doorway: in the lane's box, facing out of it. Its right, clockwise on screen.
        let out = middle + outward * depth;
        let right = Vec2::new(-outward.y, outward.x);
        let circles = match unit_def.movement {
            MovementAttrs::FixedTurnRadius {
                minimum_turn_radius: r, ..
            } => Some(([out + right * r, out - right * r], r)),
            _ => None,
        };
        let parking = Parking {
            unit,
            kind: o.kind,
            reach,
            point,
            takers: self.parking_takers(unit, o.owner, domain),
            claims: self.parking_claims(unit, o.owner, domain),
            lane: Shape::rect(out, half),
            from: o.pos,
            across,
            circles,
        };
        if !parking.takes(point) {
            return None;
        }
        let toward = point - middle;
        let ahead = math::vector_angle(if toward == Vec2::ZERO { outward } else { toward });
        parking.spot(self, ahead)
    }

    /// The shapes of the units of `domain` but `unit` that don't yield (module docs, *Taken*), each with whether it is
    /// `owner`'s on its way to a spot ([`claimed`]).
    fn parking_takers(&self, unit: ObjectId, owner: Option<PlayerId>, domain: Domain) -> Vec<(Shape, bool)> {
        (self.objects.values())
            .filter(|other| other.id != unit)
            .filter_map(|other| {
                let def = other.def();
                let other_unit = def.unit.as_ref()?;
                let takes = def.half_extents().is_some() && other_unit.domain() == domain && !other_unit.yields();
                let driving = other.owner == owner && claimed(other).is_some();
                takes.then(|| (Shape::of(other), driving))
            })
            .collect()
    }

    /// The spots that `owner`'s vehicles of `domain` but `unit` are on their way to, the destinations of their Moves to
    /// a point, current or next, with their reaches (module docs, *Taken*).
    fn parking_claims(&self, unit: ObjectId, owner: Option<PlayerId>, domain: Domain) -> Vec<(Vec2, f32)> {
        (self.objects.values())
            .filter(|other| other.id != unit && other.owner == owner)
            .filter_map(|other| {
                let def = other.def();
                let other_unit = def.unit.as_ref()?;
                let (at, reach) = (claimed(other)?, def.half_extents()?.length());
                let claims = other_unit.domain() == domain && !other_unit.yields();
                claims.then_some((at, reach))
            })
            .collect()
    }
}
