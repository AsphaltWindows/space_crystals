//! The Drop's steps in a game (`crate::paradrop`): the gate's rule, the jumps and the falls, in the economy phase
//! beside the unloads (`sim/holding/carriers.rs`), after 5d, so that a unit never moves in the tick it appears, and
//! before 5f, which sees it.

use glam::Vec2;

use crate::carry;
use crate::defs::ObjectKind;
use crate::events::SimEvent;
use crate::ids::ObjectId;
use crate::landing;
use crate::math;
use crate::orders::{Behaviour, OrderKind};
use crate::paradrop::Fall;
use crate::sim::{Reject, Sim};
use crate::units::SU_PER_GU;

impl Sim {
    /// The gate's rule for a Drop (`OrderKind::Drop`): the carriers with a Paradrop (`CarrierDef::paradrop`) take it,
    /// the others ignore it; with none, [`Reject::LacksAbility`]. One with nothing aboard takes it too: it flies there.
    pub(crate) fn check_drop(&self, units: Vec<ObjectId>) -> Result<Vec<ObjectId>, Reject> {
        let takes = |id: &ObjectId| {
            (self.objects.get(id)).is_some_and(|o| carry::def_of(o).is_some_and(|def| def.paradrop.is_some()))
        };
        let carriers: Vec<ObjectId> = units.into_iter().filter(takes).collect();
        if carriers.is_empty() {
            return Err(Reject::LacksAbility);
        }
        Ok(carriers)
    }

    /// The falls (`crate::paradrop`): each falling unit's frame, those done landing where they are. In the same scan,
    /// the units in stasis whose last tick this is are released (`crate::stasis`), and the units in a Transport's
    /// delay (`crate::transport`), in id order, are those it returns.
    pub(in crate::sim) fn step_falls(&mut self) -> Vec<ObjectId> {
        let mut in_delay = Vec::new();
        let tick = self.tick;
        for o in self.objects.values_mut() {
            if o.fall.as_mut().is_some_and(Fall::step) {
                o.fall = None;
            }
            if crate::stasis::ends(o, tick) {
                o.stasis = None;
            }
            if o.transport.is_some() {
                in_delay.push(o.id);
            }
        }
        in_delay
    }

    /// The Drops (`crate::paradrop`): each carrier before `first_new` whose Drop is due (`Behaviour::Drop`: there,
    /// and its interval since the last jump waited out), in id order, lets its next passenger jump ([`Sim::jump`]);
    /// one with no spot stays aboard, skipped. Once each passenger had its turn the order ends.
    pub(in crate::sim) fn step_drops(&mut self, first_new: ObjectId) {
        let tick = self.tick;
        let due: Vec<(ObjectId, u32)> = (self.objects.range(..first_new))
            .filter_map(|(&id, o)| {
                let active = o.orders.as_ref()?.current.as_ref()?;
                match (active.order.kind, &active.state) {
                    (
                        OrderKind::Drop(_),
                        &Behaviour::Drop {
                            next: Some(at),
                            skipped,
                            ..
                        },
                    ) if at <= tick => Some((id, skipped)),
                    _ => None,
                }
            })
            .collect();
        for (carrier, skipped) in due {
            let def = (self.objects.get(&carrier)).and_then(|o| carry::def_of(o)?.paradrop);
            let next = (self.passengers(carrier).get(skipped as usize)).map(|held| (held.object.id, held.object.kind));
            let state = match (def, next) {
                (Some(def), Some((unit, kind))) => {
                    let skipped = skipped + u32::from(!self.jump(carrier, unit, kind, Some(def.fall)));
                    let left = self.passengers(carrier).len() > skipped as usize;
                    left.then_some(Behaviour::Drop {
                        sent: true,
                        next: Some(tick + def.interval.max(1)),
                        skipped,
                    })
                }
                _ => None,
            };
            self.set_drop(carrier, state);
        }
    }

    /// The carriers among `gone` whose passengers bail out (`Effect::BailOut`, at their owners' technologies now:
    /// `tech_effects::bails_out`), in id order, with a passenger aboard.
    pub(in crate::sim) fn bail_outs(&self, gone: &[ObjectId]) -> Vec<ObjectId> {
        if self.held.is_empty() {
            return Vec::new();
        }
        let research = crate::augmentation::Research::new(&self.players);
        (gone.iter().filter_map(|id| self.objects.get(id)))
            .filter(|o| carry::def_of(o).is_some() && crate::tech_effects::bails_out(o, research))
            .map(|o| o.id)
            .filter(|&id| !self.passengers(id).is_empty())
            .collect()
    }

    /// The passengers of `carrier`, about to be destroyed, bail out of it before it goes
    /// (`factions/cults/structures/scrap_hangar.md > Second Chance`), all at once, each with a `SimEvent::Unloaded`.
    /// In flight, each jumps as in its Drop ([`Sim::jump`]: below it, or on the nearest spot where it fits, falling its
    /// `ParadropDef::fall` frames, an air target with its orders held). Landed, or landing or on its take-off run, they
    /// come out as its Unload All puts them ([`Sim::unload`]), and one with no free spot round it lands as a jump does,
    /// without the fall. One with nowhere on the map stays aboard, and dies with it.
    pub(in crate::sim) fn bail_out(&mut self, carrier: ObjectId) {
        let Some(o) = self.objects.get(&carrier) else {
            return;
        };
        let fall = carry::def_of(o).and_then(|def| def.paradrop).map(|def| def.fall);
        let grounded = o.landing.is_some() || o.mover.as_ref().is_some_and(|mover| mover.takeoff.is_some());
        let fall = if grounded {
            self.unload(carrier);
            None
        } else {
            fall
        };
        let passengers: Vec<(ObjectId, ObjectKind)> = (self.passengers(carrier).into_iter())
            .map(|held| (held.object.id, held.object.kind))
            .collect();
        for (unit, kind) in passengers {
            self.jump(carrier, unit, kind, fall);
        }
    }

    /// `carrier`'s Drop goes on in `state`, or with `None` ends, its queued orders going on from the next tick.
    fn set_drop(&mut self, carrier: ObjectId, state: Option<Behaviour>) {
        let Some(orders) = self.objects.get_mut(&carrier).and_then(|o| o.orders.as_mut()) else {
            return;
        };
        match (state, orders.current.as_mut()) {
            (Some(state), Some(active)) => active.state = state,
            _ => orders.current = None,
        }
    }

    /// Passenger `unit` of type `kind` jumps out of `carrier` (`crate::paradrop`): onto the nearest spot to the
    /// carrier's point on the map where it fits facing as the carrier does (`Sim::check_unit_fits_facing`,
    /// [`nearest_spot`]), falling there for `frames` frames (none: down at once), with a `SimEvent::Unloaded`. Whether
    /// it found one: without, nowhere on the map, it stays aboard.
    fn jump(&mut self, carrier: ObjectId, unit: ObjectId, kind: ObjectKind, frames: Option<u32>) -> bool {
        let Some(o) = self.objects.get(&carrier) else {
            return false;
        };
        let (from, facing) = (self.map.clamp_point(o.pos), o.facing);
        let fits = |p: Vec2| self.map.contains_point(p) && self.check_unit_fits_facing(kind, p, facing, None).is_ok();
        let tiles = self.map.width().max(self.map.height());
        let Some(spot) = nearest_spot(from, tiles, fits) else {
            return false;
        };
        if !self.put_on_map(unit, spot, math::facing_vector(facing)) {
            return false;
        }
        if let Some(out) = self.objects.get_mut(&unit) {
            out.facing = facing;
            out.prev_facing = facing;
            out.fall = frames.map(Fall::new);
        }
        self.events.push(SimEvent::Unloaded { unit, carrier });
        true
    }
}

/// The landing spot (`systems/mechanics/carrying.md > Paradrop (an addition to an aircraft carrier)`): the nearest
/// point to `from` where `fits`, wherever it is on a map at most `tiles` tiles across.
/// - **Near**: a Field landing's search (`landing::field_points`: points 16 su apart, out to 2 grid units), which
///   finds it below the jump or beside it.
/// - **Over wider ground no one stands on** (a lake, a mountain range): squares of points a grid unit apart, each
///   twice as wide as the last, nearest first. A fit within a square's inner circle is the nearest of its grid; the
///   square that covers the map takes any fit.
pub(in crate::sim) fn nearest_spot(from: Vec2, tiles: u32, fits: impl Fn(Vec2) -> bool) -> Option<Vec2> {
    if let Some(spot) = landing::field_points(from).find(|&p| fits(p)) {
        return Some(spot);
    }
    let whole = tiles.max(1) as i32;
    let mut rings = 4.min(whole);
    loop {
        let covers = rings >= whole;
        let mut offsets: Vec<(i32, i32)> = (-rings..=rings)
            .flat_map(|y| (-rings..=rings).map(move |x| (x, y)))
            .collect();
        offsets.sort_by_key(|&(x, y)| (x * x + y * y, y, x));
        let found = (offsets.into_iter())
            .take_while(|&(x, y)| covers || x * x + y * y <= rings * rings)
            .map(|(x, y)| from + Vec2::new(x as f32, y as f32) * SU_PER_GU)
            .find(|&p| fits(p));
        if found.is_some() || covers {
            return found;
        }
        rings = (rings * 2).min(whole);
    }
}
