//! Scans: `factions/gdo/structures/radar_station.md > Placeholder stats`. A Radar Station's cast (`Command::Cast`,
//! `AreaAbility::Scan`, whose numbers are its `AbilityDef`'s) gives its owner a [`Scan`]: sight of a disc round the
//! point, for the ability's duration.
//!
//! - **The state**: each player's scans under way ([`Scans`]), the point, the radius and the tick that ends each.
//!   Nothing in the objects says when a scan was cast, so they are history, as the fog delay's tiles: hashed and saved,
//!   each only while the player has one, so that the games without a scan hash and save as they did.
//! - **Sight**: a scan sees as a sight source does (`super::sight`, the same disc of tiles, each counted in the
//!   player's per-tile counts), its radius the ability's, with no ElevationModifier, as for air units
//!   (`core/vision.md > Air exempt`). **Placeholder**.
//! - **Detection**: a scan is a detector of its player's too (`super::detection`), at its point with its radius, for as
//!   long as its tiles are stamped (`factions/gdo/structures/radar_station.md`): an object hidden from the player
//!   (`super::hidden`, an enemy's mine or underground expansion) is revealed inside its circle.
//! - **Ticks**: a scan cast in tick `t` (the commands phase) is stamped in phase 5f of `t`, so its tiles are Visible at
//!   the end of ticks `t` to `t + duration − 1`, the 128 ticks of "8 seconds". Phase 5f of `t + duration` takes it
//!   away, and its tiles that no other source sees linger for the fog delay (`super::linger`), then turn Explored.
//! - **Cost**: a scan is stamped once, as it starts, and taken away once, as it ends, each from a queue in the order
//!   the scans end ([`Scans::active`]), never a look at the map or at every scan in a tick.
//! - **Smoke** blocks a Scan for what is inside the smoke; a Scan has no viewpoint, so it isn't blocked behind smoke
//!   (`factions/syndicate/units/shadebringer.md > Cover (toggle)`). A scan's tiles leave out those whose sight point
//!   is in smoke ([`scan_tiles`]), and a scan stamps again in each phase 5f whose smoke near it changed, as a source
//!   does (`super::smoke`): the one look at the scans under way in a tick, made only while there is or was smoke.

use std::collections::VecDeque;

use glam::Vec2;
use serde::{Deserialize, Serialize};

use super::detection::Detector;
use super::sight::{reach, sight_point};
use super::smoke::Smoke;
use super::{Eye, Vision, stamp};
use crate::elevation::Elevation;
use crate::hash::{StateHash, StateHasher};
use crate::ids::PlayerId;
use crate::units::Tick;

/// A scan under way (module docs): sight of a disc for its player until phase 5f of `until`.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scan {
    /// Its centre, space units: the point it was cast at.
    pub at: Vec2,
    /// Its radius, grid units: its ability's as it was cast (`AbilityDef::radius`).
    pub radius: f32,
    /// The tick whose phase 5f ends it: the tick of its cast and its ability's duration.
    pub until: Tick,
}

impl StateHash for Scan {
    fn hash(&self, h: &mut StateHasher) {
        let Scan { at, radius, until } = self;
        at.hash(h);
        radius.hash(h);
        until.hash(h);
    }
}

/// One player's scans under way (module docs).
#[derive(Clone, Debug, Default)]
pub(super) struct Scans {
    /// Those cast in the tick under way, which its phase 5f stamps, in cast order. History; empty between ticks.
    pending: Vec<Scan>,
    /// Those stamped, by ascending end (in cast order among equal ends), each with the tiles it stamped, ascending,
    /// and the revision of the smoke near it then (`super::smoke::Smoke::revision`). The scans are history; their
    /// tiles are derived.
    active: VecDeque<(Scan, Vec<u32>, u32)>,
}

impl Scans {
    /// Whether the player has a scan under way.
    pub(super) fn is_empty(&self) -> bool {
        self.pending.is_empty() && self.active.is_empty()
    }

    /// The scans under way: those stamped, in the order they end, then those cast in the tick under way.
    pub(super) fn list(&self) -> impl Iterator<Item = &Scan> + '_ {
        self.active.iter().map(|(scan, _, _)| scan).chain(&self.pending)
    }

    /// Those cast and not stamped yet: none between ticks (`Vision::check`).
    pub(super) fn unstamped(&self) -> impl Iterator<Item = &Scan> + '_ {
        self.pending.iter()
    }

    /// The scans of a save, or of a copy to check against, to be stamped by the next phase 5f.
    pub(super) fn restore(&mut self, scans: impl IntoIterator<Item = Scan>) {
        self.pending.extend(scans);
    }
}

impl PartialEq for Scans {
    /// The same scans; their tiles are derived.
    fn eq(&self, other: &Self) -> bool {
        self.list().eq(other.list())
    }
}

impl StateHash for Scans {
    /// The scans, in [`Scans::list`]'s order.
    fn hash(&self, h: &mut StateHasher) {
        h.len(self.list().count());
        for scan in self.list() {
            scan.hash(h);
        }
    }
}

impl Vision {
    /// `player`'s Radar Station cast a Scan in the commands phase (`Sim::cast`): phase 5f of the tick stamps it (module
    /// docs). Nothing for a player who isn't in the game.
    pub(crate) fn scan(&mut self, player: PlayerId, scan: Scan) {
        if let Some(p) = self.players.iter_mut().find(|p| p.id == player) {
            p.scans.pending.push(scan);
        }
    }

    /// Phase 5f of `tick`, after the sources (`Vision::update`): each player's scans that end now take their tiles
    /// away, which linger for the fog delay, and those cast in the tick stamp theirs, each joining the queue in the
    /// order of its end. One that ends by now already (a duration of none) stamps nothing. Those left whose smoke
    /// changed stamp again (module docs).
    pub(super) fn step_scans(&mut self, tick: Tick) {
        let Vision {
            width,
            height,
            tile_levels,
            players,
            smoke,
            ..
        } = self;
        let size = (*width, *height);
        for (index, player) in players.iter_mut().enumerate() {
            while let Some((scan, _, _)) = player.scans.active.front()
                && scan.until <= tick
            {
                let (_, tiles, _) = player.scans.active.pop_front().expect("a front");
                for i in tiles {
                    player.unsee(i, tick);
                }
            }
            let mut active = std::mem::take(&mut player.scans.active);
            for (scan, tiles, revision) in active.iter_mut() {
                let now = smoke.revision(scan.at, reach(scan.radius));
                if now != *revision {
                    let fresh = scan_tiles(index, scan, size, tile_levels, smoke, now);
                    player.restamp(tiles, &fresh, tick);
                    (*tiles, *revision) = (fresh, now);
                }
            }
            for scan in std::mem::take(&mut player.scans.pending) {
                if scan.until <= tick {
                    continue;
                }
                let revision = smoke.revision(scan.at, reach(scan.radius));
                let tiles = scan_tiles(index, &scan, size, tile_levels, smoke, revision);
                for &i in &tiles {
                    player.see(i);
                }
                let at = active.partition_point(|(other, _, _)| other.until <= scan.until);
                active.insert(at, (scan, tiles, revision));
            }
            player.scans.active = active;
        }
    }
}

impl Vision {
    /// Phase 5f, after [`Vision::step_scans`]: each player's scans under way join the detectors (module docs). Nothing
    /// for a player without one.
    pub(super) fn scan_detectors(&mut self) {
        for (index, player) in self.players.iter().enumerate() {
            for (scan, _, _) in &player.scans.active {
                self.detectors.push(Detector::scan(index, scan));
            }
        }
    }
}

/// The tiles player `index`'s `scan` sees on a map of `size` (module docs): a source's disc round its point with no
/// ElevationModifier and no line of sight, less the tiles whose sight point is in `smoke` while there is smoke near it
/// (`revision`, above 0).
fn scan_tiles(
    index: usize,
    scan: &Scan,
    (width, height): (u32, u32),
    tile_levels: &[u8],
    smoke: &Smoke,
    revision: u32,
) -> Vec<u32> {
    let eye = Eye {
        player: index,
        at: scan.at,
        sight: scan.radius,
        elevation: Elevation::Exempt,
        smoke: 0,
    };
    let mut tiles = Vec::new();
    stamp(&eye, width, height, tile_levels, smoke, &mut tiles, &mut Vec::new());
    if revision != 0 {
        tiles.retain(|&i| !smoke.covers(sight_point(i % width, i / width)));
    }
    tiles
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::Map;
    use crate::object::Object;
    use crate::tech_effects::TechEffects;
    use crate::units::TilePos;
    use crate::vision::VisibilityState;

    const P1: PlayerId = PlayerId(1);
    const P2: PlayerId = PlayerId(2);
    const NONE: [&Object; 0] = [];

    fn hash(vision: &Vision) -> u64 {
        let mut h = StateHasher::new();
        vision.hash(&mut h);
        h.finish()
    }

    /// Player `player`'s state of the tile `(x, y)`, and whether it lingers.
    fn seen(vision: &Vision, player: PlayerId, x: i32, y: i32) -> (VisibilityState, bool) {
        let p = vision.player(player).unwrap();
        (p.state(TilePos::new(x, y)), p.lingers(TilePos::new(x, y)))
    }

    /// A scan cast in tick 2 until tick 7 (module docs): unstamped, it is caught by V1 between ticks
    /// (`Vision::check`); phase 5f of tick 2 stamps its disc, Visible to its player alone at the end of ticks 2 to 6,
    /// and V1 rebuilds the same tiles from it; a vision checked in tick 7 before its phase 5f has run still holds it,
    /// over, which V1 finds; phase 5f of tick 7 takes it away, its tiles lingering for the fog delay. The scans are
    /// history: a vision with one hashes apart from one without, and one without any hashes as it did.
    #[test]
    fn a_scan_is_stamped_taken_away_checked_and_hashed() {
        use VisibilityState::{Unexplored, Visible};
        let map = Map::new(30, 20);
        let mut vision = Vision::new(&map, [P1, P2]);
        vision.update(&map, NONE, 1, &TechEffects::NONE);
        let mut without = vision.clone();
        let at = TilePos::new(15, 10).center();
        vision.scan(
            P1,
            Scan {
                at,
                radius: 3.0,
                until: 7,
            },
        );
        let (point, message) = vision.check(&map, NONE, 1, &TechEffects::NONE).unwrap_err();
        assert_eq!(point, at);
        assert!(message.contains("unstamped"), "{message}");
        assert_eq!(seen(&vision, P1, 15, 10), (Unexplored, false));
        for tick in 2..7 {
            vision.update(&map, NONE, tick, &TechEffects::NONE);
            without.update(&map, NONE, tick, &TechEffects::NONE);
            vision.check(&map, NONE, tick, &TechEffects::NONE).unwrap();
            for (x, y) in [(15, 10), (18, 10), (15, 7), (17, 12)] {
                assert_eq!(seen(&vision, P1, x, y), (Visible, false), "tick {tick}: ({x}, {y})");
            }
            assert_eq!(seen(&vision, P1, 19, 10), (Unexplored, false), "beyond 3 grid units");
            assert_eq!(seen(&vision, P2, 15, 10), (Unexplored, false), "player 1's alone");
            assert_ne!(hash(&vision), hash(&without), "tick {tick}");
        }
        let (point, message) = vision.check(&map, NONE, 7, &TechEffects::NONE).unwrap_err();
        assert_eq!(point, at);
        assert!(message.contains("ends at tick 7"), "{message}");
        vision.update(&map, NONE, 7, &TechEffects::NONE);
        vision.check(&map, NONE, 7, &TechEffects::NONE).unwrap();
        assert_eq!(vision.player(P1).unwrap().scans().count(), 0);
        assert_eq!(seen(&vision, P1, 15, 10), (Visible, true), "lingering");
        let mut never = Vision::new(&map, [P1, P2]);
        never.update(&map, NONE, 1, &TechEffects::NONE);
        let mut scanned = never.clone();
        scanned.scan(
            P2,
            Scan {
                at,
                radius: 3.0,
                until: 1,
            },
        );
        scanned.update(&map, NONE, 2, &TechEffects::NONE);
        never.update(&map, NONE, 2, &TechEffects::NONE);
        assert_eq!(
            hash(&scanned),
            hash(&never),
            "a scan over by its stamp stamps nothing, and is gone"
        );
    }

    /// A Scan over an area half covered by smoke (`factions/syndicate/units/shadebringer.md > Cover (toggle)`): the
    /// tiles whose sight points are in the smoke aren't Visible to its player, and every other tile of its circle is,
    /// those behind the smoke included; once the smoke has gone, the scan, still under way, shows them too; and V1
    /// rebuilds the same tiles all along.
    #[test]
    fn a_scan_half_over_smoke_shows_nothing_inside_it_and_everything_else() {
        use crate::defs::PatchKind;
        use crate::ids::ObjectId;
        use crate::patches::{Patch, Patches};
        let map = Map::new(30, 20);
        let mut vision = Vision::new(&map, [P1, P2]);
        vision.update(&map, NONE, 1, &TechEffects::NONE);
        let centre = TilePos::new(15, 10).center();
        // A wall of smoke across the scan's circle, along the column of tile x = 15, from its centre to the south.
        let smoke: Vec<Patch> = (0..8)
            .map(|k| Patch {
                kind: PatchKind::Smoke,
                by: ObjectId(1),
                centre: centre + Vec2::new(0.0, 32.0 * k as f32),
                radius: 32.0,
                until: 5,
            })
            .collect();
        let patches = Patches::from(smoke);
        vision.scan(
            P1,
            Scan {
                at: centre,
                radius: 4.0,
                until: 20,
            },
        );
        vision.see_smoke(&patches);
        vision.update(&map, NONE, 2, &TechEffects::NONE);
        vision.check(&map, NONE, 2, &TechEffects::NONE).unwrap();
        let state = |vision: &Vision, x, y| seen(vision, P1, x, y).0;
        for y in 10..=13 {
            assert_eq!(
                state(&vision, 15, y),
                VisibilityState::Unexplored,
                "in the smoke, (15, {y})"
            );
        }
        for (x, y) in [(16, 12), (17, 12), (14, 12), (15, 7), (18, 10)] {
            assert_eq!(state(&vision, x, y), VisibilityState::Visible, "out of it, ({x}, {y})");
        }
        vision.see_smoke(&Patches::default());
        vision.update(&map, NONE, 3, &TechEffects::NONE);
        vision.check(&map, NONE, 3, &TechEffects::NONE).unwrap();
        assert_eq!(
            state(&vision, 15, 12),
            VisibilityState::Visible,
            "shown once the smoke has gone"
        );
    }
}
