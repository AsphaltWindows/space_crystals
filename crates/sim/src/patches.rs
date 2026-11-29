//! Fields on the ground (`systems/mechanics/energy_and_effects.md > Ground fields`), and the tank whose toggles lay
//! them ([`tank`]): the Shadebringer's Sludge (`factions/syndicate/units/shadebringer.md > Sludge (toggle)`), and beside
//! it its Cover's smoke. Each kind's numbers and effect are its field def (`PatchKind::def`, `Ruleset::fields`).
//!
//! - **The trail** ([`Patches`], `Sim::patches`; [`lay`], after phase 5d): a chain of discs ([`Patch`]), each of its
//!   field's radius (`FieldDef::radius`), laid at the point behind the unit's motion where the tick's move left it: its
//!   rear edge, or its front while it backs up ([`trail_point`]), so that laying the trail doesn't slow it. A field
//!   that blocks sight (smoke) is laid one of its radii further back while the unit drives, forwards or backing up
//!   ([`lay_point`]), so that its centre stays clear of the piece it lays and it keeps its sight
//!   (`factions/syndicate/units/shadebringer.md > Cover (toggle)`); standing, it lays at its rear edge as the sludge
//!   does, a piece that covers its centre with the built-in numbers, so it is blind then, as it is when it drives back
//!   into its smoke (`crate::vision`). A new disc
//!   each time that point has moved the patches' spacing from the last one (`tuning::patches::Patches::spacing`). Until
//!   then the last disc is laid again, its life starting over, as is the disc where it stands when switched on again: a
//!   parked Shadebringer with a toggle on keeps laying and draining until its tank is empty, and its last patch lasts
//!   its life after that. A patch lasts its field's `FieldDef::life`: laid in a tick, it is on the ground at the end of
//!   that tick and of the 159 after it, and gone in the next one's step. Each toggle on drains its own rate from the
//!   one tank ([`tank`]).
//! - **The slow** ([`slow`], in phase 5d before the units move): a unit of a base sludge slows (`SlowDef::bases`), on
//!   the ground by its type's Domain (`UnitDef::domain()`: a Drill Unit's base is underground, and the Subterranean
//!   Transport above ground has its own, Ground, its burrowed type its base's), whose centre is in a sludge patch where
//!   the last tick left it (on its edge too, as the Shrine's area: **Placeholder (not in the design)**), holds the
//!   sludge's slow (`BuffKind::Sludge`) for the slow's time after (`SlowDef::after`; the slow refreshes while the unit
//!   stays in it). While it holds it, its top speeds are 0.6 of what they would be ([`speed_factor`],
//!   `Object::movement`), from the tick it stepped in to the 32nd after it left. A Shadebringer is slowed by sludge
//!   too, its own included.
//! - **The store**: `Sim::patches`, history, hashed and saved only while there is a patch (Sim tag 4). The patches
//!   are kept by the cell of the coarse grid their centres lie in ([`CELL`]), so that a lookup at a point reads the
//!   cells round it alone.

pub mod tank;

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use glam::Vec2;
use serde::{Deserialize, Serialize};

use crate::buffs::{self, BuffKind};
use crate::defs::{Domain, FieldDef, ObjectKind, PatchKind, SlowDef};
use crate::hash::{StateHash, StateHasher};
use crate::ids::ObjectId;
use crate::math::facing_vector;
use crate::object::Object;
use crate::ruleset::rules;
use crate::units::{Tick, seconds};

pub use tank::{Tank, Toggle, capacity, drain, refill, tank_def, toggle_def};
pub(crate) use tank::{TanksCapability, refill_tanks, switch};

/// The side of a cell of the patches' grid, space units: 2 grid units. A technical number: it
/// changes how many patches a lookup reads, never what it finds.
pub const CELL: f32 = 128.0;

/// How many ticks a piece of the field `def` lasts: 10 s, 160, at least 1.
pub fn life(def: &FieldDef) -> Tick {
    seconds(def.life).max(1)
}

/// How many ticks the slow `slow` holds a unit after the last tick its centre was in a patch: 2 s, 32.
pub fn slow_after(slow: &SlowDef) -> Tick {
    seconds(slow.after)
}

/// How long the sludge's slow lasts, ticks, from the tick a unit is in a patch (`BuffKind::duration`): that tick and
/// the slow's time after it ([`slow_after`]), 33; 1 while sludge slows no one.
pub(crate) fn slow_duration() -> Tick {
    (PatchKind::Sludge.def().slow)
        .map_or(0, |slow| slow_after(&slow))
        .saturating_add(1)
}

/// Whether sludge slows a unit of `kind` (module docs): what holds its slow (`BuffKind::affects`).
pub fn slows(kind: ObjectKind) -> bool {
    (PatchKind::Sludge.def().slow.as_ref()).is_some_and(|slow| slowed_by(slow, kind))
}

/// Whether the slow `slow` slows a unit of `kind` (module docs): one of a base it slows (`SlowDef::bases`), on the
/// ground by its type's Domain (`UnitDef::domain()`: a Drill Unit on the surface).
fn slowed_by(slow: &SlowDef, kind: ObjectKind) -> bool {
    let Some(unit) = kind.def().unit.as_ref() else {
        return false;
    };
    slow.bases.contains(&unit.base) && unit.domain() == Domain::Ground
}

/// Whether `o` holds the sludge's slow.
pub fn slowed(o: &Object) -> bool {
    !o.buffs.is_empty() && (o.buffs.iter()).any(|buff| buff.ability == BuffKind::Sludge)
}

/// What `o`'s top speeds are multiplied by (module docs): 1 − the sludge's slow (0.6 left) while
/// it holds it ([`slowed`]), else 1.
pub fn speed_factor(o: &Object) -> f32 {
    if !slowed(o) {
        return 1.0;
    }
    PatchKind::Sludge.def().slow.map_or(1.0, |slow| 1.0 - slow.by)
}

/// The point `o` lays its trail at as the tick's move left it (module docs): behind its motion, its rear edge (half
/// its Silhouette's length behind its centre, along its facing), or its front while it backs up (its tick's move
/// against its facing, `Mover::velocity`). Standing, its rear edge.
pub fn trail_point(o: &Object) -> Vec2 {
    let half = o.def().silhouette().map_or(0.0, |silhouette| silhouette.x / 2.0);
    o.pos + behind(o) * half
}

/// The point `o` lays a piece of `field` at as the tick's move left it (module docs): its trail point
/// ([`trail_point`]), and, for a field that blocks sight (`FieldDef::blocks_sight`) while it drives (its tick's move,
/// `Mover::velocity`, isn't zero), one of the field's radii further behind its motion, so that its centre is never in
/// the piece it lays (`factions/syndicate/units/shadebringer.md > Cover (toggle)`).
pub fn lay_point(o: &Object, field: &FieldDef) -> Vec2 {
    let driving = o.mover.as_ref().is_some_and(|mover| mover.velocity != Vec2::ZERO);
    match field.blocks_sight && driving {
        true => trail_point(o) + behind(o) * field.radius,
        false => trail_point(o),
    }
}

/// The unit vector behind `o`'s motion as the tick's move left it: against its facing, or along it while it backs up
/// (its tick's move against its facing, `Mover::velocity`).
fn behind(o: &Object) -> Vec2 {
    let ahead = facing_vector(o.facing);
    let backing = o.mover.as_ref().is_some_and(|mover| mover.velocity.dot(ahead) < 0.0);
    match backing {
        true => ahead,
        false => -ahead,
    }
}

/// A patch on the ground (module docs): a disc of a kind's, laid by a unit, until a tick.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Patch {
    /// What it is: sludge, or smoke.
    pub kind: PatchKind,
    /// The unit that laid it, which it outlives.
    pub by: ObjectId,
    /// Its centre, space units.
    pub centre: Vec2,
    /// Its radius, space units: its field's (`FieldDef::radius`) as it was laid.
    pub radius: f32,
    /// The tick whose step removes it ([`lay`]): it is on the ground at the end of every tick before it.
    pub until: Tick,
}

impl Patch {
    /// Whether `point` is in it: in the disc, or on its edge (module docs).
    pub fn covers(&self, point: Vec2) -> bool {
        point.distance_squared(self.centre) <= self.radius * self.radius
    }
}

impl StateHash for PatchKind {
    fn hash(&self, h: &mut StateHasher) {
        (self.index() as u32).hash(h);
    }
}

impl StateHash for Patch {
    fn hash(&self, h: &mut StateHasher) {
        let Patch {
            kind,
            by,
            centre,
            radius,
            until,
        } = self;
        kind.hash(h);
        by.hash(h);
        centre.hash(h);
        radius.hash(h);
        until.hash(h);
    }
}

/// The cell of the patches' grid that `point` lies in ([`CELL`]).
fn cell(point: Vec2) -> (i32, i32) {
    ((point.x / CELL).floor() as i32, (point.y / CELL).floor() as i32)
}

/// Every patch on the ground (`Sim::patches`, module docs), by the cell of its centre, each cell's in the order they
/// were laid. In files as one list, cell by cell.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(from = "Vec<Patch>", into = "Vec<Patch>")]
pub struct Patches {
    cells: BTreeMap<(i32, i32), Vec<Patch>>,
    /// How many there are of each kind, in [`PatchKind::ALL`]'s order.
    counts: [u32; PatchKind::COUNT],
    /// The largest radius among them, space units: how far round a point a lookup reads.
    reach: f32,
}

impl Patches {
    /// No patch: what the hash and the files leave out.
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    /// How many there are.
    pub fn len(&self) -> usize {
        self.counts.iter().map(|&count| count as usize).sum()
    }

    /// How many there are of `kind`.
    pub fn count(&self, kind: PatchKind) -> usize {
        self.counts[kind.index()] as usize
    }

    /// Every patch, cell by cell, each cell's in the order they were laid.
    pub fn iter(&self) -> impl Iterator<Item = &Patch> {
        self.cells.values().flatten()
    }

    /// Whether `point` is in a patch of `kind` ([`Patch::covers`]): one whose centre lies in the cells round it, as
    /// far as the largest radius reaches, or, should those be more than the cells with a patch (a trail tuned wider
    /// than the map), in any.
    pub fn covers(&self, kind: PatchKind, point: Vec2) -> bool {
        if self.counts[kind.index()] == 0 {
            return false;
        }
        let in_it = |patches: &Vec<Patch>| (patches.iter()).any(|patch| patch.kind == kind && patch.covers(point));
        let reach = Vec2::splat(self.reach);
        let ((x0, y0), (x1, y1)) = (cell(point - reach), cell(point + reach));
        let around = (i64::from(x1) - i64::from(x0) + 1) * (i64::from(y1) - i64::from(y0) + 1);
        if around > self.cells.len() as i64 {
            return self.cells.values().any(in_it);
        }
        (x0..=x1).any(|x| (y0..=y1).any(|y| self.cells.get(&(x, y)).is_some_and(in_it)))
    }

    /// `patch` is laid.
    fn add(&mut self, patch: Patch) {
        self.counts[patch.kind.index()] += 1;
        self.reach = self.reach.max(patch.radius);
        self.cells.entry(cell(patch.centre)).or_default().push(patch);
    }

    /// The patch of `kind` that `by` laid at `centre` lasts until `until` from now on, laid again where it stands
    /// (module docs). Whether there was one.
    fn renew(&mut self, by: ObjectId, kind: PatchKind, centre: Vec2, until: Tick) -> bool {
        let mut patches = self.cells.get_mut(&cell(centre)).into_iter().flatten();
        match patches.find(|p| p.by == by && p.kind == kind && p.centre == centre) {
            Some(patch) => {
                patch.until = until;
                true
            }
            None => false,
        }
    }

    /// The patches whose last tick on the ground was the one before `tick` go (module docs).
    fn expire(&mut self, tick: Tick) {
        let (mut counts, mut reach) = ([0; PatchKind::COUNT], 0.0_f32);
        self.cells.retain(|_, patches| {
            patches.retain(|patch| patch.until > tick);
            for patch in patches.iter() {
                counts[patch.kind.index()] += 1;
                reach = reach.max(patch.radius);
            }
            !patches.is_empty()
        });
        self.counts = counts;
        self.reach = reach;
    }
}

impl From<Vec<Patch>> for Patches {
    fn from(list: Vec<Patch>) -> Self {
        let mut patches = Patches::default();
        for patch in list {
            patches.add(patch);
        }
        patches
    }
}

impl From<Patches> for Vec<Patch> {
    fn from(patches: Patches) -> Self {
        patches.cells.into_values().flatten().collect()
    }
}

impl StateHash for Patches {
    fn hash(&self, h: &mut StateHasher) {
        h.len(self.len());
        for patch in self.iter() {
            patch.hash(h);
        }
    }
}

/// The patches' step of tick `tick`, after phase 5d (module docs): those whose time is over go, then every object
/// before `first_new` with a toggle on, in id order, lays each trail of a toggle on where the tick's move left it, a new
/// patch or its last one again, and its tank drains each such toggle's rate, every toggle going off once it is empty.
pub(crate) fn lay(objects: &mut BTreeMap<ObjectId, Object>, patches: &mut Patches, first_new: ObjectId, tick: Tick) {
    if !patches.is_empty() {
        patches.expire(tick);
    }
    let spacing = rules().tuning.patches.spacing;
    for o in objects.range_mut(..first_new).map(|(_, o)| o) {
        if !o.tanks.is_some_and(|tank| tank.any_on()) {
            continue;
        }
        let points = PatchKind::ALL.map(|kind| lay_point(o, kind.def()));
        let (id, kind_of) = (o.id, o.kind);
        let (Some(tank), Some(def)) = (&mut o.tanks, tank_def(kind_of)) else {
            continue;
        };
        let mut drained = 0_u32;
        for (kind, at) in PatchKind::ALL.into_iter().zip(points) {
            let toggle = tank.get_mut(kind);
            if !toggle.on {
                continue;
            }
            let Some(toggle_def) = toggle_def(kind_of, kind) else {
                toggle.off();
                continue;
            };
            let field = kind.def();
            let until = tick.saturating_add(life(field));
            let last = match toggle.laid {
                Some(last) if last.distance_squared(at) < spacing * spacing => Some(last),
                Some(_) => None,
                // Switched on again where it stood: its patch there, if it is still on the ground.
                None => Some(at),
            };
            if last.is_some_and(|last| patches.renew(id, kind, last, until)) {
                toggle.laid = last;
            } else {
                patches.add(Patch {
                    kind,
                    by: id,
                    centre: at,
                    radius: field.radius,
                    until,
                });
                toggle.laid = Some(at);
            }
            drained = drained.saturating_add(drain(toggle_def));
        }
        tank::drain_by(tank, def, drained);
    }
}

/// The sludge's slow in tick `tick`, in phase 5d before the units move (module docs): every unit before `first_new`
/// that sludge slows ([`slows`]) whose centre is in a sludge patch, where the last tick left it, holds the slow from
/// this tick for the slow's time after it, one that holds it already from this tick again.
pub(crate) fn slow(objects: &mut BTreeMap<ObjectId, Object>, patches: &Patches, first_new: ObjectId, tick: Tick) {
    if patches.count(PatchKind::Sludge) == 0 {
        return;
    }
    let Some(slow) = PatchKind::Sludge.def().slow else {
        return;
    };
    let until = tick.saturating_add(1).saturating_add(slow_after(&slow));
    for o in objects.range_mut(..first_new).map(|(_, o)| o) {
        // The cheap tests first: most objects of a map, its crystals and its buildings, have no mover.
        if o.mover.is_none() || !slowed_by(&slow, o.kind) || !patches.covers(PatchKind::Sludge, o.pos) {
            continue;
        }
        buffs::hold(o, BuffKind::Sludge, until);
    }
}
