//! Units of measure — `core/scale.md`.
//!
//! World positions are `Vec2` in **space units** (su). Origin = the map's top-left
//! corner, +x = east, **+y = south** (same direction as tile rows). Tile `(x, y)`
//! covers `[x*64, (x+1)*64) × [y*64, (y+1)*64)`.

use glam::Vec2;
use serde::{Deserialize, Serialize};

/// `core/scale.md > SimulationFrame > FramesPerSecond`.
pub const TICKS_PER_SECOND: u32 = 32;

/// `core/scale.md > SpaceUnit > SpaceUnitsPerGridUnit`.
pub const SU_PER_GU: f32 = 64.0;

/// A simulation tick (SimulationFrame) number. Tick 0 is the initial state;
/// each [`crate::Sim::step`] advances it by one.
pub type Tick = u32;

/// Grid units → space units.
pub fn gu(grid_units: f32) -> f32 {
    grid_units * SU_PER_GU
}

/// Seconds → ticks, rounded to the nearest whole tick.
pub fn seconds(s: f32) -> u32 {
    (s * TICKS_PER_SECOND as f32).round() as u32
}

/// A duration in seconds → whole ticks at [`TICKS_PER_SECOND`] (`core/scale.md > SimulationFrame >
/// FramesPerSecond`). Panics on a duration that isn't a whole number of ticks at the current rate (or is negative),
/// at compile time where it fills a `const`: a time in the rules is written in seconds and must land on a tick
/// exactly, never rounded. [`seconds`] is the rounding conversion, for a computed time.
pub const fn secs(s: f32) -> Tick {
    let ticks = s * TICKS_PER_SECOND as f32;
    let whole = ticks as Tick;
    assert!(
        whole as f32 == ticks,
        "units::secs: not a whole number of ticks at TICKS_PER_SECOND"
    );
    whole
}

/// A duration in seconds that the rules round → whole ticks at [`TICKS_PER_SECOND`]: the nearest, halves up, and at
/// least one, so that it never vanishes at any rate (the attack phases' minimums: `systems/combat.md > AttackSpeed`).
/// [`secs`] is the exact conversion, for a time the rules give on a tick. Panics on a negative duration, at compile
/// time where it fills a `const`.
pub const fn secs_rounded(s: f32) -> Tick {
    secs_rounded_at(s, TICKS_PER_SECOND)
}

/// [`secs_rounded`] at `rate` ticks a second.
const fn secs_rounded_at(s: f32, rate: u32) -> Tick {
    assert!(s >= 0.0, "units::secs_rounded: a negative duration");
    // `as` truncates the non-negative sum: a half rounds up.
    let ticks = (s * rate as f32 + 0.5) as Tick;
    if ticks == 0 { 1 } else { ticks }
}

/// A rate per second (a speed in su a second, a turn rate in radians a second, an amount a second) → the same per
/// tick at [`TICKS_PER_SECOND`] (`core/scale.md > SimulationFrame > FramesPerSecond`). The rate is a power of two, so
/// the division is exact in `f32`.
pub const fn per_sec(per_second: f32) -> f32 {
    per_second / TICKS_PER_SECOND as f32
}

/// A rate per second squared (an acceleration in su a second²) → per tick² at [`TICKS_PER_SECOND`]
/// (`core/scale.md > SimulationFrame > FramesPerSecond`); exact in `f32` as [`per_sec`] is.
pub const fn per_sec2(per_second_squared: f32) -> f32 {
    per_second_squared / (TICKS_PER_SECOND * TICKS_PER_SECOND) as f32
}

/// Integer tile (grid cell) coordinate. Tile `(0, 0)` is the map's top-left corner.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct TilePos {
    pub x: i32,
    pub y: i32,
}

impl TilePos {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    /// The tile containing a world position (space units).
    pub fn containing(p: Vec2) -> Self {
        Self {
            x: (p.x / SU_PER_GU).floor() as i32,
            y: (p.y / SU_PER_GU).floor() as i32,
        }
    }

    /// Top-left corner of this tile, in space units.
    pub fn corner(self) -> Vec2 {
        Vec2::new(self.x as f32 * SU_PER_GU, self.y as f32 * SU_PER_GU)
    }

    /// Center of this tile, in space units.
    pub fn center(self) -> Vec2 {
        self.corner() + Vec2::splat(SU_PER_GU / 2.0)
    }

    /// The tile's four corners (`core/map.md > Elevation`): north-west, north-east, south-west, south-east.
    pub fn corners(self) -> [CornerPos; 4] {
        let (x, y) = (self.x, self.y);
        [
            CornerPos::new(x, y),
            CornerPos::new(x + 1, y),
            CornerPos::new(x, y + 1),
            CornerPos::new(x + 1, y + 1),
        ]
    }
}

/// Integer coordinate of a tile corner, where terrain heights live (`core/map.md > Elevation`). Corner `(x, y)` is
/// the north-west corner of tile `(x, y)`, at `(64x, 64y)` su, so a `W × H` map has corners `(0..=W, 0..=H)`.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct CornerPos {
    pub x: i32,
    pub y: i32,
}

impl CornerPos {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    /// The corner's position, in space units.
    pub fn pos(self) -> Vec2 {
        Vec2::new(self.x as f32 * SU_PER_GU, self.y as f32 * SU_PER_GU)
    }
}

/// The point of a map of `width × height` tiles nearest to `p`: `p` itself on the map, else the nearest point
/// of the nearest edge tile, a hair inside the map on its east and south edges, which belong to no tile (tile `(x, y)`
/// covers `[x*64, (x+1)*64)`). What a Glider past the map's edge counts as for vision, targeting and the grids
/// (`Object::map_pos`), and where the gate puts an order's point past the edge. A NaN coordinate
/// stays NaN.
pub fn clamp_to_map(p: Vec2, width: u32, height: u32) -> Vec2 {
    let end = |tiles: u32| (tiles as f32 * SU_PER_GU).next_down().max(0.0);
    Vec2::new(p.x.clamp(0.0, end(width)), p.y.clamp(0.0, end(height)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_units_at_32() {
        assert_eq!(secs(0.25), 8);
        assert_eq!(secs(1.0), 32);
        assert_eq!(secs(0.0), 0);
        assert_eq!(per_sec(80.0).to_bits(), 2.5f32.to_bits());
        assert_eq!(per_sec2(32.0).to_bits(), 0.031_25f32.to_bits());
    }

    /// `systems/combat.md > AttackSpeed`: the phases' minimums at 16 and at 32 ticks a second, 1/32 s in 1 and 1, 1/16
    /// s in 1 and 2; a half rounds up, and nothing comes to less than a tick.
    #[test]
    fn rounded_times_at_16_and_32() {
        let at = |s: f32| [secs_rounded_at(s, 16), secs_rounded_at(s, 32)];
        assert_eq!(at(1.0 / 32.0), [1, 1]);
        assert_eq!(at(1.0 / 16.0), [1, 2]);
        assert_eq!(at(3.0 / 32.0), [2, 3], "1.5 ticks at 16");
        assert_eq!(at(0.0), [1, 1]);
        assert_eq!(secs_rounded(1.0 / 16.0), secs_rounded_at(1.0 / 16.0, TICKS_PER_SECOND));
    }

    #[test]
    #[should_panic(expected = "not a whole number of ticks")]
    fn secs_refuses_a_fraction_of_a_tick() {
        secs(std::hint::black_box(0.1));
    }
}
