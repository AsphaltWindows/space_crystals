//! Vision — `core/vision.md`. Phase 5f (`docs/movement.md > 4`): what each player sees, from the tick's final
//! positions; at the very end of the tick, what it remembers of the structures and resources it has seen.
//!
//! - **States** (`core/vision.md > VisibilityState`): every tile is [`VisibilityState::Unexplored`], `Explored` or
//!   `Visible` for each player. Explored is history: one bit per tile and player, set the first time the tile is
//!   Visible and never cleared, so it is hashed and serialized with the rest of the state. A tile is Visible while at
//!   least one of the player's sight sources sees it, which is a count per tile, kept up to date incrementally, never
//!   hashed and rebuilt from the objects when a save is loaded; and for the fog delay after the last one stops seeing
//!   it ([`linger`], `core/vision.md > Visible > Fog delay`), which is history again. Each player's
//!   are a [`PlayerVision`] (`player`).
//! - **Reveals** ([`reveal`], `core/vision.md > Attacks from outside vision`): an attacker that
//!   shoots one of a player's objects from outside the player's vision is Visible to that player for a while, it alone,
//!   not its tiles. History, like the delay.
//! - **Scans** ([`scans`]): a Radar Station's Scan sees a disc of tiles for its owner
//!   for a while, as a source with no object. History, like the delay.
//! - **Sources** (`core/entities.md > Object Type > SightRange`: vision goes to the owner): every owned object whose
//!   type has a SightRange above 0. Neutral objects and resources (`core/map.md > Resource`: no vision) see nothing.
//! - **Sight** ([`sight`]): a disc around the object's centre. A tile is seen when its centre lies within the
//!   SightRange, the boundary included, with the ElevationModifier between the object and the ground at the tile's
//!   centre (`core/vision.md > ElevationModifier`): one grid unit more towards lower tiles, one less towards higher
//!   ones; air units take none. No terrain blocks sight: there is no line of sight.
//! - **Smoke** ([`smoke`], `factions/syndicate/units/shadebringer.md > Cover (toggle)`): the ground fields that block
//!   sight (`FieldDef::blocks_sight`) block it into them and past them, for every eye but a satellite's
//!   (`UnitDef::satellite`; `factions/syndicate/units/prism.md > Sight`). An eye whose centre is in smoke sees
//!   nothing: a Shadebringer parked in its own smoke, or driven back into it, too, though not one laying it as it
//!   drives, whose smoke is laid clear of its centre (`crate::patches::lay_point`); any other sees no tile whose sight point is in smoke or whose segment to the eye meets smoke
//!   ([`sight::stamp`]). An object is seen by its tiles as ever, so one past a wall is unseen, and one at the smoke's
//!   edge is seen by a clear tile it stands on, or by its edge where the segment to it is clear ([`edge`]). A reveal
//!   isn't sight
//!   ([`reveal`]), so smoke doesn't block it; a Scan has no viewpoint, so smoke blocks it only for the tiles inside it
//!   ([`scans`]). For display only, each player also has the smoke's haze ([`smoke`], [`PlayerVision::in_haze`]).
//! - **Update** (incremental stamps): each source keeps the tiles it stamped and its [`Eye`], everything the stamp
//!   depends on (owner, centre, SightRange, elevation, and the revision of the smoke its sight could meet,
//!   [`smoke::Smoke::revision`]). Phase 5f walks the objects in id order along with the
//!   sources. A source whose eye is unchanged costs nothing; one that moved stamps its disc again, and only the
//!   tiles that differ change their counts; a source that is gone takes its tiles away. Then the tiles whose fog
//!   delay ends turn Explored, and the reveals that end are over, each from a queue or a list of its own, never a
//!   scan of the map. Each player's [`PlayerVision::revision`] changes whenever one of its tiles changed state, so
//!   views redraw only then.
//! - **Timing**: phase 5f sees every object at the end of the tick, those spawned in it included, so Visible is a
//!   function of the end-of-tick state and the history, and a loaded save sees what the running game saw. The next
//!   tick reads it: combat's target checks in 5e (`systems/combat.md > ValidTarget` 2) and, later, the behaviours in
//!   5a see last tick's visibility (`docs/movement.md > 4`). The shots of 5e reveal their attackers ([`reveal`]) on
//!   top of it, for the next tick.
//! - **Objects** ([`PlayerVision::object_state`], [`PlayerVision::object_box_state`]): an object counts as seen while
//!   it is revealed, while one of the player's eyes reaches its edge or did within the fog delay ([`edge`],
//!   `core/vision.md > Visible > Objects seen by their edge`: measured after the detectors, the walk's objects
//!   looked up in a grid by each eye), or when any tile it covers is Visible; it covers the tiles its silhouette box
//!   (a unit) or footprint (a structure or resource) overlaps. Every question whether a player sees an object comes
//!   there.
//!   An object hidden from the player ([`hidden`]: an owned underground structure, for every
//!   player but its owner) is never seen, whatever its tiles.
//! - **Memory** ([`memory`], `core/vision.md > Explored`: structures and resources show in their last-known state):
//!   each player's records of the structures and resources it has seen ([`LastKnown`], [`PlayerVision::records`]),
//!   history like the Explored tiles. Phase 5f follows which of them the player sees from the tiles that change state,
//!   and [`Vision::remember`], the last thing a tick does, refreshes the records of those in sight. No record is ever
//!   taken of an object hidden from the player.
//!
//! The map never changes during a game; a sim whose map changed would have to build its vision again
//! ([`Vision::new`]).

mod check;
pub mod detection;
mod edge;
pub mod hidden;
pub mod linger;
mod memory;
mod player;
pub mod reveal;
mod save;
pub mod scans;
mod sight;
mod smoke;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::fmt;

use glam::Vec2;
use serde::{Deserialize, Serialize};

use crate::elevation::Elevation;
use crate::hash::{StateHash, StateHasher};
use crate::ids::{ObjectId, PlayerId};
use crate::map::Map;
use crate::object::Object;
use crate::patches::Patches;
use crate::tech_effects::TechEffects;
use crate::units::{Tick, TilePos};

use edge::EdgeGrid;
pub use hidden::{Hiding, PlayerSet, hidden_from};
use memory::Footprints;
pub use memory::LastKnown;
pub use player::PlayerVision;
use player::TileBits;
pub(crate) use save::{SavedVision, load};
pub use scans::Scan;
pub use sight::TILE_SIGHT_POINT;
use sight::stamp;
use smoke::Smoke;

/// `core/vision.md > VisibilityState`: a tile as one player sees it. Ordered from the least to the most seen, so the
/// best state of a few tiles is their `max`.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum VisibilityState {
    /// `core/vision.md > Unexplored`: never within the SightRange of the player's units or structures. Fully black:
    /// terrain, structures and units are hidden.
    Unexplored,
    /// `core/vision.md > Explored`: seen before, not now. Terrain shows, structures and resources in their last-known
    /// state, enemy units not at all.
    Explored,
    /// `core/vision.md > Visible`: in sight of the player now. Everything
    /// shows.
    Visible,
}

/// Everything a sight source's stamp depends on, besides the map. A source whose eye didn't change sees the same
/// tiles.
#[derive(Copy, Clone, Debug, PartialEq)]
struct Eye {
    /// Index of the owner in [`Vision`]'s players.
    player: usize,
    /// The object's centre, space units, where it counts as being (`Object::map_pos`).
    at: Vec2,
    /// Its type's SightRange, grid units, with its buff's ([`sight::range`]); above 0.
    sight: f32,
    /// Its side of the ElevationModifier: its elevation level, or exempt (air units).
    elevation: Elevation,
    /// The revision of the smoke its sight could meet ([`smoke::Smoke::revision`]): 0 for one with none ever near it,
    /// and for a satellite's, which sees through smoke; either way smoke blocks nothing of its sight.
    smoke: u32,
}

/// A sight source: an object that gives its owner vision, and the tiles it stamped.
#[derive(Clone, Debug)]
struct Source {
    id: ObjectId,
    eye: Eye,
    /// The tiles it sees, as tile indexes (row-major), ascending.
    tiles: Vec<u32>,
}

/// The haze of a source with smoke near it ([`smoke`]'s haze): the tiles under smoke it would see were there no
/// smoke, ascending. Display only.
#[derive(Clone, Debug)]
struct Haze {
    /// Its owner, as [`Eye::player`].
    player: usize,
    tiles: Vec<u32>,
}

/// Every player's vision (`core/vision.md`), at the end of the latest tick.
#[derive(Clone)]
pub struct Vision {
    width: u32,
    height: u32,
    /// The elevation level of the ground at each tile's sight point ([`TILE_SIGHT_POINT`]), row-major: the target
    /// side of the ElevationModifier. Derived from the map.
    tile_levels: Vec<u8>,
    /// In the sim's player order.
    players: Vec<PlayerVision>,
    /// The sight sources, by ascending object id. Derived from the objects.
    sources: Vec<Source>,
    /// Scratch for a new stamp, and its haze.
    scratch: Vec<u32>,
    scratch_haze: Vec<u32>,
    /// The hazes of the sources with smoke near them, by object id ([`Haze`]). Empty while no eye has smoke near it,
    /// so that the sources and every other stamp carry nothing for it. Derived.
    hazes: BTreeMap<ObjectId, Haze>,
    /// The tile-based objects and the tiles they cover, which the memory looks up ([`memory`]). Derived from the
    /// objects.
    footprints: Footprints,
    /// The fields that block sight ([`smoke`]), as phase 5f last took them. Derived from the patches.
    smoke: Smoke,
    /// The detectors in the world, as phase 5f last found them ([`detection`]): the objects', then the scans'. Derived
    /// from the objects and the scans.
    detectors: Vec<detection::Detector>,
    /// The grid the eyes look up the objects they reach by their edge in ([`edge`]). Scratch.
    edge_grid: EdgeGrid,
    /// Every player sees every tile ([`Vision::see_all`]), so that a vision built afresh sees them too
    /// ([`Vision::check`]). Derived from the game's options (`SimConfig::full_vision`).
    all_seen: bool,
}

impl Vision {
    /// No vision yet: every tile Unexplored for each of `players`, on `map`. [`Vision::update`] adds the sources.
    pub fn new(map: &Map, players: impl IntoIterator<Item = PlayerId>) -> Self {
        let (width, height) = (map.width(), map.height());
        let mut tile_levels = Vec::with_capacity(width as usize * height as usize);
        for y in 0..height as i32 {
            for x in 0..width as i32 {
                tile_levels.push(map.elevation_level(TilePos::new(x, y).corner() + TILE_SIGHT_POINT));
            }
        }
        Self {
            width,
            height,
            tile_levels,
            players: players
                .into_iter()
                .map(|id| PlayerVision::new(id, width, height))
                .collect(),
            sources: Vec::new(),
            scratch: Vec::new(),
            scratch_haze: Vec::new(),
            hazes: BTreeMap::new(),
            footprints: Footprints::new(width, height),
            smoke: Smoke::new(width, height),
            detectors: Vec::new(),
            edge_grid: EdgeGrid::default(),
            all_seen: false,
        }
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    /// `player`'s vision; `None` for a player who isn't in the game.
    pub fn player(&self, player: PlayerId) -> Option<&PlayerVision> {
        self.players.iter().find(|p| p.id == player)
    }

    /// Every player's vision, in the sim's player order.
    pub fn players(&self) -> &[PlayerVision] {
        &self.players
    }

    /// `core/vision.md > VisibilityState`: how `player` sees `tile`; Unexplored off the map and for a player who
    /// isn't in the game.
    pub fn state(&self, player: PlayerId, tile: TilePos) -> VisibilityState {
        self.player(player)
            .map_or(VisibilityState::Unexplored, |p| p.state(tile))
    }

    /// How `player` sees `object` ([`PlayerVision::object_state`]): Visible while it is revealed or seen by its edge,
    /// else the best state among the tiles it covers.
    pub fn object_state(&self, player: PlayerId, object: &Object) -> VisibilityState {
        self.player(player)
            .map_or(VisibilityState::Unexplored, |p| p.object_state(object))
    }

    /// Whether `player` sees `object` now: it is revealed, seen by its edge ([`edge`]), or a tile it covers is Visible.
    pub fn sees(&self, player: PlayerId, object: &Object) -> bool {
        self.player(player).is_some_and(|p| p.sees(object))
    }

    /// The eye of `o`, if it is a sight source: owned by a player of the game, of a type with a SightRange, which its
    /// owner's research may lengthen (`effects`).
    fn eye(&self, map: &Map, o: &Object, effects: &TechEffects) -> Option<Eye> {
        let owner = o.owner?;
        let sight = sight::range(o, effects);
        if sight <= 0.0 {
            return None;
        }
        let at = o.map_pos(map);
        // Before any smoke has been laid (most games, most of the time) no eye has a revision to look up.
        let satellite = || o.def().unit.as_ref().is_some_and(|unit| unit.satellite);
        Some(Eye {
            player: self.players.iter().position(|p| p.id == owner)?,
            at,
            sight,
            elevation: Elevation::of_object(map, o),
            smoke: if !self.smoke.ever() || satellite() {
                0
            } else {
                self.smoke.revision(at, sight::reach(sight))
            },
        })
    }

    /// Phase 5f of a tick, before [`Vision::update`]: the fields that block sight among `patches` (`Sim::patches`)
    /// are those the update sees ([`smoke`]). The sim calls it on its own vision; it is public so that tests can.
    pub fn see_smoke(&mut self, patches: &Patches) {
        self.smoke.catch_up(patches);
    }

    /// Phase 5f of `tick`: catches up with `objects`, every object of the sim in ascending id order, each source's
    /// SightRange with what its owner's completed research adds (`effects`, `Sim::tech_effects`), read in every update
    /// so that the eyes already out follow a technology at once. New sources
    /// stamp the tiles they see, moved ones stamp again (only the tiles that differ change), and gone ones take their
    /// tiles away; tiles that become Visible become Explored too. A tile none sees any more stays Visible for the fog
    /// delay ([`linger`]); the tiles whose delay ends now turn Explored, and the reveals that end now are over
    /// ([`reveal`]). Then each player's revealed objects ([`detection`]), from the detectors among `objects` and the
    /// scans. Each player whose tiles changed state gets a new [`PlayerVision::revision`]. The memory follows
    /// ([`memory`]): which structures and resources each player sees now, from the tiles that changed state and the
    /// footprints that came or went, and the records of those seen gone are dropped. [`Vision::remember`] refreshes
    /// the records at the end of the tick. The ticks of successive updates never go down.
    ///
    /// The sim calls it on its own vision; it is public so that tests can time it and check it on a copy.
    pub fn update<'a, I>(&mut self, map: &Map, objects: I, tick: Tick, effects: &TechEffects)
    where
        I: IntoIterator<Item = &'a Object>,
        I::IntoIter: Clone,
    {
        let objects = objects.into_iter();
        let all = objects.clone();
        let measured = objects.clone();
        self.detectors.clear();
        let mut old = std::mem::take(&mut self.sources).into_iter().peekable();
        let mut kept = Vec::with_capacity(old.len());
        let mut footprints = self.footprints.walk();
        for o in objects {
            footprints.visit(o);
            while let Some(gone) = old.next_if(|s| s.id < o.id) {
                self.retire(&gone, tick);
            }
            let previous = old.next_if(|s| s.id == o.id);
            let eye = self.eye(map, o, effects);
            if let Some(detector) = eye.and_then(|eye| detection::Detector::of(o, eye.player, eye.at, eye.sight)) {
                self.detectors.push(detector);
            }
            match (previous, eye) {
                (Some(source), Some(eye)) if source.eye == eye => kept.push(source),
                (Some(mut source), Some(eye)) => {
                    self.restamp(&mut source, eye, tick);
                    kept.push(source);
                }
                (Some(source), None) => self.retire(&source, tick),
                (None, Some(eye)) => {
                    let mut tiles = Vec::new();
                    self.stamp_source(o.id, &eye, &mut tiles);
                    let player = &mut self.players[eye.player];
                    for &i in &tiles {
                        player.see(i);
                    }
                    kept.push(Source { id: o.id, eye, tiles });
                }
                (None, None) => {}
            }
        }
        for gone in old {
            self.retire(&gone, tick);
        }
        self.sources = kept;
        self.gather_haze();
        // The scans that end now, then those cast in the tick (`scans`).
        self.step_scans(tick);
        self.scan_detectors();
        self.detect(map, all);
        self.see_edges(map, measured, tick);
        let changes = self.footprints.finish(footprints);
        for player in &mut self.players {
            player.expire(tick);
            player.catch_up(&self.footprints, &changes);
            if std::mem::take(&mut player.dirty) {
                player.revision = player.revision.wrapping_add(1);
            }
        }
    }

    /// `systems/controls/behaviors.md > PathKnowledge`: at the start of the game, before its first
    /// look, every player gets a record of each of `objects` that has a footprint, as it is at the end of `tick`.
    /// `objects` are the neutral ones the game starts with (`Sim::settle_start`); the players' starting layouts aren't
    /// among them, since they are never pre-known (`vision::memory`).
    pub(crate) fn seed<'a>(&mut self, objects: impl Iterator<Item = &'a Object> + Clone, tick: Tick) {
        for player in &mut self.players {
            // Neutral objects are hidden from nobody (`hidden`); the rule holds here too, whatever the caller passes.
            let id = player.id;
            let known = objects.clone().filter(|o| !Hiding::own(o).hides_from(id));
            player.set_records(known.filter_map(|o| LastKnown::of(o, tick)));
        }
    }

    /// `core/vision.md > Starting exploration`: every tile starts explored for everyone. The sim calls it at the start
    /// of a game that starts explored (`SimConfig::start_explored`, `Sim::settle_start`), before [`Vision::seed`] gives
    /// every player its records of the neutral objects and the first look: Explored is history, so it is hashed and
    /// saved as any explored tile is.
    pub(crate) fn explore_all(&mut self) {
        for player in &mut self.players {
            player.explore_all();
        }
    }

    /// `core/arena.md > Vision and energy`: every player sees every tile, from now to the end of the game
    /// (`SimConfig::full_vision`), as if a source of theirs saw each tile and never left it. Each tile is Visible, so
    /// Explored, and the memory looks at each as at any tile that becomes Visible, so the records form as in any game.
    /// The objects hidden from a player stay hidden from them but to detection (`core/arena.md > The fight`,
    /// [`PlayerVision::object_box_state`]). The sim calls it at the start of such a game (`Sim::settle_start`), before
    /// the first look; a vision built afresh gets it again ([`load`], [`Vision::check`]).
    pub(crate) fn see_all(&mut self) {
        self.all_seen = true;
        let tiles = self.width * self.height;
        for player in &mut self.players {
            for i in 0..tiles {
                player.see(i);
            }
        }
    }

    /// The end of the tick, after every phase that changes objects (`Sim::step`): each player's records of the
    /// structures and resources it sees now take their current state, stamped with `tick` (`core/vision.md >
    /// Explored`: a record keeps the last state the player saw). The objects the player owns are never recorded.
    /// `object` finds an object of the sim by id; only those in some player's sight are looked up.
    pub fn remember<'a>(&mut self, tick: Tick, object: impl Fn(ObjectId) -> Option<&'a Object>) {
        for player in &mut self.players {
            player.refresh(tick, &object);
        }
    }

    /// Object `id` became `player`'s (a neutral expansion reclaimed, `sim/tunnels.rs`): the player drops its record of
    /// it, if it has one, since a player never remembers its own objects (`vision::memory`), whether or not it sees the
    /// object now.
    pub(crate) fn forget_own(&mut self, player: PlayerId, id: ObjectId) {
        if let Some(sight) = self.players.iter_mut().find(|p| p.id == player) {
            sight.forget_own(id);
        }
    }

    /// Stamps `eye`, source `id`'s, into `out` ([`stamp`]), and keeps its haze in [`Vision::hazes`]. An eye with no
    /// smoke near it has none, and while no source has one, that is all it costs.
    fn stamp_source(&mut self, id: ObjectId, eye: &Eye, out: &mut Vec<u32>) {
        if eye.smoke == 0 {
            stamp(
                eye,
                self.width,
                self.height,
                &self.tile_levels,
                &self.smoke,
                out,
                &mut Vec::new(),
            );
            if !self.hazes.is_empty() {
                self.hazes.remove(&id);
            }
            return;
        }
        let mut haze = std::mem::take(&mut self.scratch_haze);
        stamp(
            eye,
            self.width,
            self.height,
            &self.tile_levels,
            &self.smoke,
            out,
            &mut haze,
        );
        if haze.is_empty() {
            if let Some(gone) = self.hazes.remove(&id) {
                haze = gone.tiles;
            }
        } else {
            let player = eye.player;
            match self.hazes.entry(id) {
                Entry::Occupied(mut kept) => {
                    let kept = kept.get_mut();
                    kept.player = player;
                    std::mem::swap(&mut kept.tiles, &mut haze);
                }
                Entry::Vacant(new) => {
                    new.insert(Haze {
                        player,
                        tiles: std::mem::take(&mut haze),
                    });
                }
            }
        }
        self.scratch_haze = haze;
    }

    /// Each player's haze ([`PlayerVision::in_haze`]): the union of their sources', while there is smoke.
    fn gather_haze(&mut self) {
        for player in &mut self.players {
            player.haze.clear();
        }
        if self.hazes.is_empty() || self.smoke.is_empty() {
            return;
        }
        for haze in self.hazes.values() {
            self.players[haze.player].haze.extend_from_slice(&haze.tiles);
        }
        for player in &mut self.players {
            player.haze.sort_unstable();
            player.haze.dedup();
        }
    }

    /// A source is gone, or no longer gives vision, in phase 5f of `tick`: it is withdrawn ([`Vision::withdraw`]),
    /// and its haze goes.
    fn retire(&mut self, source: &Source, tick: Tick) {
        self.withdraw(source, tick);
        if !self.hazes.is_empty() {
            self.hazes.remove(&source.id);
        }
    }

    /// A source's tiles lose it, in phase 5f of `tick`: it is gone, no longer gives vision, or changed hands.
    fn withdraw(&mut self, source: &Source, tick: Tick) {
        let player = &mut self.players[source.eye.player];
        for &i in &source.tiles {
            player.unsee(i, tick);
        }
    }

    /// A source's eye changed, in phase 5f of `tick`: it stamps again, and only the tiles that differ change.
    fn restamp(&mut self, source: &mut Source, eye: Eye, tick: Tick) {
        let mut fresh = std::mem::take(&mut self.scratch);
        self.stamp_source(source.id, &eye, &mut fresh);
        if source.eye.player == eye.player {
            if fresh != source.tiles {
                self.players[eye.player].restamp(&source.tiles, &fresh, tick);
            }
        } else {
            self.withdraw(source, tick);
            let player = &mut self.players[eye.player];
            for &i in &fresh {
                player.see(i);
            }
        }
        std::mem::swap(&mut source.tiles, &mut fresh);
        source.eye = eye;
        self.scratch = fresh;
    }
}

impl PartialEq for Vision {
    /// The state: each player's history (Explored tiles, the tiles that linger, the reveals and the records). The
    /// rest is derived from the objects, which the sims compare too.
    fn eq(&self, other: &Self) -> bool {
        self.width == other.width
            && self.height == other.height
            && self.players.len() == other.players.len()
            && self.players.iter().zip(&other.players).all(|(a, b)| a.same_history(b))
    }
}

impl fmt::Debug for Vision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let tiles = |p: &PlayerVision, state| p.states().filter(|&s| s == state).count();
        let players: Vec<String> = self
            .players
            .iter()
            .map(|p| {
                format!(
                    "player {}: {} visible ({} lingering), {} explored, {} records, {} revealed, revision {}",
                    p.id.0,
                    tiles(p, VisibilityState::Visible),
                    p.lingering().count(),
                    tiles(p, VisibilityState::Explored),
                    p.records().count(),
                    p.reveals.len(),
                    p.revision
                )
            })
            .collect();
        f.debug_struct("Vision")
            .field("size", &(self.width, self.height))
            .field("players", &players)
            .field("sources", &self.sources.len())
            .finish_non_exhaustive()
    }
}

impl StateHash for Vision {
    /// The history only: each player's ([`PlayerVision`]'s hash). The sight sources and the counts follow from the
    /// objects, which are hashed, the smoke from the patches, which are too, full vision from the game's options, which
    /// are too, and the rest from the map.
    fn hash(&self, h: &mut StateHasher) {
        let Vision {
            width: _,
            height: _,
            tile_levels: _,
            players,
            sources: _,
            scratch: _,
            scratch_haze: _,
            hazes: _,
            footprints: _,
            smoke: _,
            detectors: _,
            edge_grid: _,
            all_seen: _,
        } = self;
        h.len(players.len());
        for p in players {
            p.hash(h);
        }
    }
}
