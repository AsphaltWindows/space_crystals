//! Blight — `systems/mechanics/blight.md`, laid by the Hand of Heaven's Blight Payload
//! (`factions/cults/units/hand_of_heaven.md > Payloads: Smite and Blight`).
//!
//! - **The payload** (`Object::payload`, [`Payload`]): Smite for every unit at its making; the toggle
//!   (`Ability::Payload`, [`switch`]) sets the payload of the next missile, which a missile takes at its launch
//!   ([`loaded`], `combat::Projectile::blight`): one in flight keeps its own. The switch to Blight is gated by the
//!   payload's technology ([`gate`], `PayloadsDef::gate`).
//! - **The patch** ([`Patch`], the store [`Blights`], `Sim::blights`): where a Blight missile lands, phase 5e lays a
//!   patch over its circle (`sim/blight.rs`), with no blast and no hits. It is a grid of [`CELL`] su cells aligned to
//!   the world (a tile is 8 x 8 of them), holding those whose centres lie in the circle; a cell picked up is cleaned
//!   (`systems/mechanics/blight.md > The patch`: how finely it is tracked is ours to choose). Every cell expires with
//!   its patch, `lifetime` after its landing. Patches may overlap, each its own.
//! - **The pickup** ([`Patch::pick_up`]): an object picks up every uncleaned cell whose centre its shape covers
//!   (`Shape::covers`: a unit's Silhouette, a building's footprint), at the landing everything inside the circle, and
//!   afterwards each tick the ground units on the patch (`systems/mechanics/blight.md > Picking it up`). Each cell
//!   gives the patch's remaining lifetime over the cells of a tile ([`CELLS_PER_TILE`]): a tile's worth of cells gives
//!   the whole remaining lifetime. Who ([`picks_up`]): every ground unit and building of any owner on the map, never an
//!   aircraft, nothing underground, nothing held (inside a carrier, a building or the Tunnel Network: not among the
//!   objects) and nothing in stasis.
//! - **The poisoning** (`Object::blight`, [`Poisoned`], [`poison`]): one timer per object, in [`PARTS`]ths of a tick,
//!   to which every pickup adds; while it runs the object loses the Blight's damage a second straight to its HP, past
//!   its Shields and its armour (`systems/mechanics/blight.md > Poisoned`; `systems/combat.md > Shields`), the timer
//!   counting down a tick each tick. Stasis pauses both; a held object's timer keeps running (`sim/blight.rs`). A death
//!   by Blight goes through the removal path, credited to no one.

use glam::Vec2;
use serde::{Deserialize, Serialize};

use crate::command::Ability;
use crate::defs::{BlightDef, Domain, PayloadsDef, Tech};
use crate::hash::{StateHash, StateHasher};
use crate::object::Object;
use crate::shape::Shape;
use crate::sim::capabilities as cap;
use crate::units::{TICKS_PER_SECOND, Tick};

/// A patch cell's side, space units (module docs).
pub const CELL: f32 = 8.0;
/// The cells of a tile: 8 x 8 (`systems/mechanics/blight.md > Picking it up`, its tile's worth of area).
pub const CELLS_PER_TILE: u32 = 64;
/// The parts of a tick a blight timer counts in: one cell of a patch with `n` ticks left gives `n` of them, `n /
/// CELLS_PER_TILE` ticks, exactly.
pub const PARTS: u32 = CELLS_PER_TILE;

/// The payload of a unit's next missile (module docs).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Payload {
    /// Its attack as its type has it.
    #[default]
    Smite,
    /// A blight patch where it lands, in place of a blast.
    Blight,
}

impl Payload {
    /// Whether it is Smite, every unit's at its making (`Object::payload`'s files).
    pub fn is_smite(&self) -> bool {
        *self == Payload::Smite
    }
}

/// The payloads of a unit of type `kind`'s missile (`UnitDef::payloads`): the Hand of Heaven's; `None` for every other
/// type.
pub fn payloads_of(kind: crate::defs::ObjectKind) -> Option<PayloadsDef> {
    kind.def().unit.as_ref()?.payloads
}

/// The technology a press of `ability` by a unit of type `kind` needs: its payloads' gate for a switch to Blight;
/// `None` for a switch to Smite, and for another ability or type.
pub fn gate(kind: crate::defs::ObjectKind, ability: Ability) -> Option<Tech> {
    match ability {
        Ability::Payload { blight: true } => payloads_of(kind).map(|def| def.gate),
        _ => None,
    }
}

/// `Ability::Payload`: `o`'s next missile takes the Blight payload (`blight`) or Smite, if its type has the payloads.
pub fn switch(o: &mut Object, blight: bool) {
    if payloads_of(o.kind).is_some() {
        o.payload = if blight { Payload::Blight } else { Payload::Smite };
    }
}

/// The Blight `o`'s missile carries if it launched one now: its type's, while its payload is Blight.
pub fn loaded(o: &Object) -> Option<BlightDef> {
    let def = payloads_of(o.kind)?;
    (o.payload == Payload::Blight).then_some(def.blight)
}

/// Whether `o`, on the map, picks up Blight (module docs, `systems/mechanics/blight.md > Picking it up`, its Who): a
/// destructible object on the ground, of a type that isn't an aircraft, and not in stasis.
pub fn picks_up(o: &Object) -> bool {
    o.hp.is_some()
        && crate::combat::kind_domain(o.kind) == Domain::Ground
        && crate::combat::object_domain(o) == Domain::Ground
        && !crate::stasis::holds(o)
}

/// A blight patch on the ground (module docs).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Patch {
    /// The tick it was laid.
    pub laid: Tick,
    /// The tick in which it is gone: `lifetime` after `laid`.
    pub expires: Tick,
    /// The HP a second an object poisoned by it loses (`BlightDef::damage_per_second`).
    pub damage_per_second: f32,
    /// The first cell of its box, in cells from the world's origin.
    pub origin: (i32, i32),
    /// Its box's size, cells.
    pub size: (u32, u32),
    /// One bit for each cell of its box, row by row from `origin`: set while the cell holds Blight.
    pub cells: Vec<u64>,
}

impl Patch {
    /// The patch of `def` laid in tick `laid` over the circle of `radius` su round `at`: the cells whose centres lie in
    /// the circle.
    pub fn lay(at: Vec2, radius: f32, laid: Tick, def: &BlightDef) -> Self {
        let first = ((at - Vec2::splat(radius)) / CELL).floor();
        let last = ((at + Vec2::splat(radius)) / CELL).floor();
        let origin = (first.x as i32, first.y as i32);
        let size = ((last.x - first.x) as u32 + 1, (last.y - first.y) as u32 + 1);
        let mut patch = Patch {
            laid,
            expires: laid + def.lifetime,
            damage_per_second: def.damage_per_second,
            origin,
            size,
            cells: vec![0; (size.0 * size.1).div_ceil(64) as usize],
        };
        for row in 0..size.1 {
            for col in 0..size.0 {
                if patch.centre(col, row).distance_squared(at) <= radius * radius {
                    let bit = patch.bit(col, row);
                    patch.cells[bit / 64] |= 1 << (bit % 64);
                }
            }
        }
        patch
    }

    fn bit(&self, col: u32, row: u32) -> usize {
        (row * self.size.0 + col) as usize
    }

    fn centre(&self, col: u32, row: u32) -> Vec2 {
        Vec2::new(
            (self.origin.0 + col as i32) as f32 + 0.5,
            (self.origin.1 + row as i32) as f32 + 0.5,
        ) * CELL
    }

    fn holds(&self, col: u32, row: u32) -> bool {
        let bit = self.bit(col, row);
        self.cells[bit / 64] & (1 << (bit % 64)) != 0
    }

    /// The centres of the cells that still hold Blight, su: what the client shows.
    pub fn cells(&self) -> impl Iterator<Item = Vec2> + '_ {
        (0..self.size.1)
            .flat_map(move |row| (0..self.size.0).map(move |col| (col, row)))
            .filter(|&(col, row)| self.holds(col, row))
            .map(|(col, row)| self.centre(col, row))
    }

    /// The number of cells that still hold Blight.
    pub fn count(&self) -> u32 {
        self.cells.iter().map(|word| word.count_ones()).sum()
    }

    /// The ticks it has left at `tick`.
    pub fn remaining(&self, tick: Tick) -> Tick {
        self.expires.saturating_sub(tick)
    }

    /// Whether `shape`'s box meets its box.
    pub fn near(&self, shape: &Shape) -> bool {
        let (min, max) = shape.bounds();
        let low = Vec2::new(self.origin.0 as f32, self.origin.1 as f32) * CELL;
        let high = low + Vec2::new(self.size.0 as f32, self.size.1 as f32) * CELL;
        min.x < high.x && max.x > low.x && min.y < high.y && max.y > low.y
    }

    /// `shape` picks up the cells holding Blight whose centres it covers (`Shape::covers`), which are cleaned: how
    /// many.
    pub fn pick_up(&mut self, shape: &Shape) -> u32 {
        if !self.near(shape) {
            return 0;
        }
        let (min, max) = shape.bounds();
        let span = |low: f32, high: f32, origin: i32, size: u32| {
            let first = ((low / CELL).floor() as i32 - origin).max(0);
            let last = ((high / CELL).floor() as i32 - origin).min(size as i32 - 1);
            first..=last
        };
        let mut picked = 0;
        for row in span(min.y, max.y, self.origin.1, self.size.1) {
            for col in span(min.x, max.x, self.origin.0, self.size.0) {
                let (col, row) = (col as u32, row as u32);
                if self.holds(col, row) && shape.covers(self.centre(col, row)) {
                    let bit = self.bit(col, row);
                    self.cells[bit / 64] &= !(1 << (bit % 64));
                    picked += 1;
                }
            }
        }
        picked
    }

    /// The blight time `cells` of it give at `tick`, in [`PARTS`] of a tick (module docs).
    pub fn dose(&self, cells: u32, tick: Tick) -> u32 {
        cells * self.remaining(tick)
    }
}

impl StateHash for Patch {
    fn hash(&self, h: &mut StateHasher) {
        let Patch {
            laid,
            expires,
            damage_per_second,
            origin,
            size,
            cells,
        } = self;
        laid.hash(h);
        expires.hash(h);
        damage_per_second.hash(h);
        origin.0.hash(h);
        origin.1.hash(h);
        size.0.hash(h);
        size.1.hash(h);
        cells.hash(h);
    }
}

/// The blight patches on the ground, in the order they were laid (module docs; `Sim::blights`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Blights {
    pub patches: Vec<Patch>,
}

impl Blights {
    pub fn is_empty(&self) -> bool {
        self.patches.is_empty()
    }

    /// The patches whose time is over at `tick` go.
    pub fn expire(&mut self, tick: Tick) {
        self.patches.retain(|p| p.expires > tick);
    }

    /// `o` picks up from every patch what its shape covers of it (`Patch::pick_up`) at `tick`, which its timer adds
    /// ([`Poisoned::add`]): whether it picked up any.
    pub fn pick_up(&mut self, o: &mut Object, tick: Tick) -> bool {
        let shape = Shape::of(o);
        let mut any = false;
        for p in &mut self.patches {
            let cells = p.pick_up(&shape);
            if cells > 0 {
                Poisoned::add(&mut o.blight, p.dose(cells, tick), p.damage_per_second);
                any = true;
            }
        }
        any
    }
}

impl StateHash for Blights {
    fn hash(&self, h: &mut StateHasher) {
        self.patches.hash(h);
    }
}

/// An object's blight timer (`Object::blight`, module docs).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Poisoned {
    /// What is left of it, in [`PARTS`] of a tick.
    pub left: u32,
    /// The HP a second it takes while it runs: its last pickup's patch's. Placeholder (not in the design: a damage a
    /// second for each patch; only the Blight Payload lays one).
    pub damage_per_second: f32,
}

impl Poisoned {
    /// `timer` adds `parts` of a tick, picked up from a patch whose Blight does `damage_per_second`.
    pub fn add(timer: &mut Option<Poisoned>, parts: u32, damage_per_second: f32) {
        if parts == 0 {
            return;
        }
        let left = timer.map_or(0, |t| t.left) + parts;
        *timer = Some(Poisoned {
            left,
            damage_per_second,
        });
    }

    /// The ticks it has left, as a fraction.
    pub fn ticks(&self) -> f32 {
        self.left as f32 / PARTS as f32
    }
}

/// One tick of `o`'s poisoning (module docs): its timer goes a tick down and it loses that tick's share of the
/// Blight's damage straight from its HP, unless it is in stasis. Whether it died of it.
pub fn poison(o: &mut Object) -> bool {
    if crate::stasis::holds(o) {
        return false;
    }
    let Some(timer) = &mut o.blight else {
        return false;
    };
    let taken = timer.left.min(PARTS);
    let lost = timer.damage_per_second / TICKS_PER_SECOND as f32 * taken as f32 / PARTS as f32;
    timer.left -= taken;
    if timer.left == 0 {
        o.blight = None;
    }
    let Some(hp) = &mut o.hp else {
        return false;
    };
    *hp -= lost;
    *hp <= 0.0
}

/// `Object::payload` and `Object::blight` as a capability (`crate::sim::capabilities`).
pub(crate) struct BlightCapability;

impl cap::Capability for BlightCapability {
    fn tags(&self) -> &'static [u8] {
        &[52, 53]
    }

    fn hash(&self, o: &cap::Object, h: &mut cap::StateHasher) {
        if o.payload == Payload::Blight {
            h.tag(52);
        }
        if let Some(Poisoned {
            left,
            damage_per_second,
        }) = o.blight
        {
            h.tag(53);
            left.hash(h);
            damage_per_second.hash(h);
        }
    }

    /// The payload kept while the new type has the payloads; the timer kept whatever the type.
    fn on_change_kind(&self, o: &mut cap::Object, _fresh: &mut cap::Object, change: &cap::KindChange) {
        if payloads_of(change.to).is_none() {
            o.payload = Payload::Smite;
        }
    }
}

#[cfg(test)]
mod tests;
