//! Objects seen by their edge (`core/vision.md > Visible > Objects seen by their edge`): an enemy or neutral object
//! counts as seen by a player while one of the player's eyes reaches its edge, and for the fog delay after its edge
//! leaves every eye's sight. Its tiles keep their state, and the memory its records (`super::memory`).
//!
//! - **The measure** is Range's (`systems/combat.md > AttackAttributes > Range Measurement`, [`Shape::range_to`]):
//!   from the eye's centre to the object's shape where it counts as being ([`Shape::on_map`]: a unit's Silhouette, a
//!   structure's or resource's footprint), within the eye's SightRange with the ElevationModifier between the eye and
//!   the object (`core/vision.md > ElevationModifier`), the boundary included, as a tile's sight point is.
//! - **The eyes** are the tiles' ([`super::Eye`]), with their smoke rule ([`super::smoke`]): an eye in smoke sees
//!   nothing, and one with smoke near it doesn't see an object whose nearest point is in smoke or behind it (the
//!   segment from the eye meets a disc); a satellite's sees through smoke.
//! - **Whose objects**: those of the players not on the eye's side (`economy::defeat::allied`), and the neutral
//!   ones. An object hidden from the player ([`super::hidden`]) is measured only while its detectors reveal it
//!   ([`super::detection`], which phase 5f runs first).
//! - **Ticks**, as the tiles' fog delay ([`super::linger`]): an object an eye reached in phase 5f of tick `t − 1`
//!   and none reaches in that of tick `t` lingers: it is seen at the end of ticks `t` to `t +
//!   Vision::fog_delay_ticks − 1`, and phase 5f of tick `t + Vision::fog_delay_ticks` ends it, unless an eye
//!   reaches it again first. An object gone from the game doesn't linger.
//! - **State**: per player, the objects the eyes reach (derived, measured again in every phase 5f, a load's
//!   included) and those that linger, each with the tick its delay ends (history: hashed while there is one, under a
//!   tag of its own, and serialized).
//! - **Cost**: each phase 5f puts every object in a grid of cells [`CELL_TILES`] tiles wide, by its owner. Each eye
//!   looks only at the cells within its reach ([`super::sight::reach`]) and the largest half extent of an object, and
//!   in them only at the objects of the other sides, and measures each once per player: one that an eye of the
//!   player reached is skipped by its other eyes, and so is a cell whose objects of a side they all reached. Nothing
//!   is done in a tick with no eye out that follows one with none.
//! - **Asked** through [`PlayerVision::object_box_state`](super::PlayerVision::object_box_state), the one question
//!   whether a player sees an object.

use std::collections::BTreeMap;

use super::Vision;
use super::hidden::Hiding;
use super::player::PlayerVision;
use super::sight::{blocked, reach};
use crate::economy::defeat::allied;
use crate::elevation::{Elevation, sight_range_by};
use crate::field::Disc;
use crate::hash::{StateHash, StateHasher};
use crate::ids::{ObjectId, PlayerId};
use crate::map::Map;
use crate::object::Object;
use crate::ruleset::rules;
use crate::shape::Shape;
use crate::units::{SU_PER_GU, Tick, gu};

/// The side of a cell of the grid the eyes look objects up in, tiles.
const CELL_TILES: u32 = 8;

/// One player's objects seen by their edge.
#[derive(Clone, Debug, Default)]
pub(super) struct Edges {
    /// The objects one of the player's eyes reaches by their edge, as phase 5f last measured them, ascending.
    /// Derived.
    reached: Vec<ObjectId>,
    /// The objects no eye reaches any more that are still seen for the fog delay, each with the tick whose phase 5f
    /// ends it. History.
    linger: BTreeMap<ObjectId, Tick>,
}

impl Edges {
    /// Whether the player sees object `id` by its edge, the fog delay included.
    pub(super) fn sees(&self, id: ObjectId) -> bool {
        self.reached.binary_search(&id).is_ok() || self.linger.contains_key(&id)
    }

    /// The objects the player's eyes reach by their edge, ascending.
    pub(super) fn reached(&self) -> &[ObjectId] {
        &self.reached
    }

    /// The objects that linger, by id, each with the end of its delay.
    pub(super) fn lingering(&self) -> impl Iterator<Item = (ObjectId, Tick)> + '_ {
        self.linger.iter().map(|(&id, &end)| (id, end))
    }

    /// A new player's objects that linger (a save's, or a copy to check against), as `(id, end)` pairs.
    pub(super) fn restore(&mut self, lingering: impl IntoIterator<Item = (ObjectId, Tick)>) {
        self.linger.extend(lingering);
    }

    /// Whether `other` has the same history: the same objects lingering until the same ticks.
    pub(super) fn same_history(&self, other: &Edges) -> bool {
        self.linger == other.linger
    }

    pub(super) fn lingers(&self) -> bool {
        !self.linger.is_empty()
    }

    /// Phase 5f of `tick`, after the sources: the delays that end by `tick` are over.
    pub(super) fn expire(&mut self, tick: Tick) {
        if !self.linger.is_empty() {
            self.linger.retain(|_, &mut end| end > tick);
        }
    }

    /// Phase 5f of `tick`: the eyes reach `reached` (ascending). Those they reached in the last tick but none
    /// reaches in this one, still in the game (`alive`), linger until phase 5f of `tick + Vision::fog_delay_ticks`,
    /// and those reached again stop lingering.
    fn catch_up(&mut self, reached: Vec<ObjectId>, tick: Tick, alive: impl Fn(ObjectId) -> bool) {
        let end = tick + rules().tuning.vision.fog_delay_ticks;
        let before = std::mem::replace(&mut self.reached, reached);
        let Self { reached, linger } = self;
        for id in before {
            if reached.binary_search(&id).is_err() && alive(id) {
                linger.insert(id, end);
            }
        }
        if !linger.is_empty() {
            linger.retain(|id, _| reached.binary_search(id).is_err());
        }
    }
}

impl StateHash for Edges {
    /// The history: the objects that linger and their ends. The objects reached are derived from the objects.
    fn hash(&self, h: &mut StateHasher) {
        h.len(self.linger.len());
        for (id, end) in &self.linger {
            id.hash(h);
            end.hash(h);
        }
    }
}

/// An object as the eyes measure it.
#[derive(Copy, Clone, Debug)]
struct Target {
    id: ObjectId,
    /// Where it counts as being ([`Shape::on_map`]).
    shape: Shape,
    elevation: Elevation,
    /// The owner its own rule hides it from every other player for (`Hiding::own`), if any.
    hidden_by: Option<PlayerId>,
    /// Its key in the grid ([`EdgeGrid::starts`]).
    key: u32,
}

/// The grid phase 5f looks objects up in for the eyes ([`Vision::see_edges`]). Scratch, rebuilt in every phase 5f.
#[derive(Clone, Debug, Default)]
pub(super) struct EdgeGrid {
    /// Every object of the sim, in id order.
    targets: Vec<Target>,
    /// The largest half extent of their shapes' boxes, space units.
    max_half: f32,
    cols: u32,
    rows: u32,
    /// The objects of key `k` are `entries[starts[k]..starts[k + 1]]`: those whose centre is in cell `k / slots`
    /// (row-major), owned by the owner of slot `k % slots`: 0 for none (or someone not in the game), `1 + i` for the
    /// vision's player `i`.
    starts: Vec<u32>,
    /// Indexes into `targets`, by key.
    entries: Vec<u32>,
    /// For each player, one bit per target: an eye of theirs reaches it.
    seen: Vec<u64>,
    /// For each player and key, how many of the key's objects none of the player's eyes reached yet: a key at 0 is
    /// skipped whole.
    left: Vec<u32>,
    /// For each player, a bit per slot whose objects its eyes measure: the neutral slot and those of the players not
    /// on its side.
    others: Vec<u64>,
    discs: Vec<Disc>,
}

impl EdgeGrid {
    /// Puts `objects` (in id order) in the grid of `map`, by the slots of `players`' objects.
    fn fill<'a>(&mut self, map: &Map, objects: impl Iterator<Item = &'a Object>, players: &[PlayerVision]) {
        let slots = players.len() + 1;
        let cell = CELL_TILES as f32 * SU_PER_GU;
        self.cols = map.width().div_ceil(CELL_TILES);
        self.rows = map.height().div_ceil(CELL_TILES);
        let keys = (self.cols * self.rows) as usize * slots;
        self.starts.clear();
        self.starts.resize(keys + 1, 0);
        self.targets.clear();
        self.max_half = 0.0;
        for o in objects {
            let shape = Shape::on_map(o, map);
            let half = shape.bound_half();
            self.max_half = self.max_half.max(half.x).max(half.y);
            let slot = (o.owner)
                .and_then(|owner| players.iter().position(|p| p.player() == owner))
                .map_or(0, |i| i + 1);
            let centre = shape.centre();
            let x = ((centre.x / cell).floor().max(0.0) as u32).min(self.cols - 1);
            let y = ((centre.y / cell).floor().max(0.0) as u32).min(self.rows - 1);
            let key = (y * self.cols + x) as usize * slots + slot;
            self.starts[key] += 1;
            self.targets.push(Target {
                id: o.id,
                shape,
                elevation: Elevation::of_object(map, o),
                hidden_by: Hiding::own(o).hidden_by(),
                key: key as u32,
            });
        }
        self.left.clear();
        for _ in players {
            self.left.extend_from_slice(&self.starts[..keys]);
        }
        // A counting sort: each key's count becomes its end, then its start as its objects are put in from the last.
        for k in 1..keys {
            self.starts[k] += self.starts[k - 1];
        }
        self.starts[keys] = self.targets.len() as u32;
        self.entries.clear();
        self.entries.resize(self.targets.len(), 0);
        for (i, target) in self.targets.iter().enumerate().rev() {
            let start = &mut self.starts[target.key as usize];
            *start -= 1;
            self.entries[*start as usize] = i as u32;
        }
        let words = self.targets.len().div_ceil(64);
        self.seen.clear();
        self.seen.resize(players.len() * words, 0);
        self.others.clear();
        for p in players {
            let others = (players.iter().enumerate())
                .filter(|(_, q)| !allied(q.player(), p.player()))
                .fold(1u64, |mask, (i, _)| mask | 1 << (i + 1));
            self.others.push(others);
        }
    }

    /// The cells along one axis whose objects an eye at `at` could reach, `reach` space units, as an inclusive range.
    fn span(at: f32, reach: f32, len: u32) -> (u32, u32) {
        let cell = CELL_TILES as f32 * SU_PER_GU;
        let first = ((at - reach) / cell).floor().max(0.0) as u32;
        let last = ((at + reach) / cell).floor().max(0.0) as u32;
        (first.min(len - 1), last.min(len - 1))
    }

    /// The ids of the targets player `p`'s eyes reach, ascending.
    fn reached(&self, p: usize) -> Vec<ObjectId> {
        let words = self.targets.len().div_ceil(64);
        let mut ids = Vec::new();
        for (w, &word) in self.seen[p * words..(p + 1) * words].iter().enumerate() {
            let mut rest = word;
            while rest != 0 {
                ids.push(self.targets[w * 64 + rest.trailing_zeros() as usize].id);
                rest &= rest - 1;
            }
        }
        ids
    }

    /// Whether object `id` is among the targets: still in the game.
    fn holds(&self, id: ObjectId) -> bool {
        self.targets.binary_search_by_key(&id, |t| t.id).is_ok()
    }
}

impl Vision {
    /// Phase 5f of `tick`, after the sources and the detectors: which objects (all of the sim's, in id order) each
    /// player's eyes reach by their edge, and those that leave or come back into reach (module docs).
    pub(super) fn see_edges<'a>(&mut self, map: &Map, objects: impl Iterator<Item = &'a Object>, tick: Tick) {
        if self.sources.is_empty() && self.players.iter().all(|p| p.edges.reached().is_empty()) {
            return;
        }
        let Self {
            sources,
            players,
            edge_grid: grid,
            smoke,
            ..
        } = self;
        grid.fill(map, objects, players);
        let slots = players.len() + 1;
        let keys = grid.starts.len() - 1;
        let words = grid.targets.len().div_ceil(64);
        let modifier = rules().tuning.vision.elevation_modifier;
        for source in sources.iter() {
            let eye = &source.eye;
            let player = &players[eye.player];
            let id = player.player();
            let sight = reach(eye.sight);
            grid.discs.clear();
            if eye.smoke != 0 {
                smoke.near(eye.at, sight, &mut grid.discs);
                if grid.discs.iter().any(|disc| disc.covers(eye.at)) {
                    continue;
                }
            }
            let far = sight + grid.max_half;
            let (x0, x1) = EdgeGrid::span(eye.at.x, far, grid.cols);
            let (y0, y1) = EdgeGrid::span(eye.at.y, far, grid.rows);
            let seen = &mut grid.seen[eye.player * words..(eye.player + 1) * words];
            let left = &mut grid.left[eye.player * keys..(eye.player + 1) * keys];
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let cell = (y * grid.cols + x) as usize * slots;
                    let mut others = grid.others[eye.player];
                    while others != 0 {
                        let k = cell + others.trailing_zeros() as usize;
                        others &= others - 1;
                        if left[k] == 0 {
                            continue;
                        }
                        for &i in &grid.entries[grid.starts[k] as usize..grid.starts[k + 1] as usize] {
                            let (word, bit) = (i as usize / 64, 1u64 << (i % 64));
                            if seen[word] & bit != 0 {
                                continue;
                            }
                            let target = &grid.targets[i as usize];
                            if target.hidden_by.is_some_and(|owner| owner != id) && !player.detects(target.id) {
                                continue;
                            }
                            let range = gu(sight_range_by(modifier, eye.sight, eye.elevation, target.elevation));
                            if target.shape.distance_to(eye.at) > range {
                                continue;
                            }
                            if !grid.discs.is_empty()
                                && blocked(&grid.discs, eye.at, target.shape.nearest_point(eye.at))
                            {
                                continue;
                            }
                            seen[word] |= bit;
                            left[k] -= 1;
                        }
                    }
                }
            }
        }
        for (p, player) in players.iter_mut().enumerate() {
            player.edges.catch_up(grid.reached(p), tick, |id| grid.holds(id));
        }
    }
}

#[cfg(test)]
mod tests;
