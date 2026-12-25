//! `sprite.json` as the render tool writes it (`docs/architecture/art-pipeline.md > sprite.json`), and the pure
//! rules that pick a cell of a part's sheets: the row of a heading, the column of an animation at a time, and a
//! turret's anchor on its hull; and the muzzle a shot leaves from ([`pick`]).

use std::collections::BTreeMap;
use std::f32::consts::TAU;

use serde::Deserialize;

/// The asset contract's version the client draws (`artifacts/director/art/contract.md`).
pub const CONTRACT: u32 = 1;

/// One asset's `sprite.json`: the fields the client reads.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct SpriteFile {
    pub contract: u32,
    pub kind: String,
    pub class: String,
    /// The linear grey the owner's surfaces were rendered in.
    pub team_grey: f32,
    /// The linear grey the `Terrain` surfaces were rendered in; given when a part has a ground layer.
    #[serde(default)]
    pub terrain_grey: Option<f32>,
    /// Native px per grid unit.
    pub px_per_gu: u32,
    pub parts: Vec<PartFile>,
}

/// A part's entry in `sprite.json`.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct PartFile {
    pub name: String,
    pub sheet: String,
    pub mask: String,
    /// Its ground layer, for a part with `Terrain` surfaces (`artifacts/director/art/contract.md > The sprites`).
    #[serde(default)]
    pub ground: Option<String>,
    /// A cell's width and height, native px.
    pub cell: [u32; 2],
    /// Where the part's ground origin projects, from a cell's top left, native px (x right, y down).
    pub anchor: [i32; 2],
    pub rows: u32,
    pub columns: u32,
    /// A turning part's facing count; none for a building's part.
    #[serde(default)]
    pub facings: Option<u32>,
    pub animations: Vec<Animation>,
    /// Per point, by row and column: `[dx, dy, h]`, native px.
    #[serde(default)]
    pub points: BTreeMap<String, Vec<Vec<[f32; 3]>>>,
}

/// An animation's columns on a part's sheets.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Animation {
    pub name: String,
    /// Its first column.
    pub column: u32,
    pub frames: u32,
    pub fps: f32,
    #[serde(rename = "loop")]
    pub looping: bool,
    /// What runs it; the sim's time when the file doesn't say.
    #[serde(default)]
    pub clock: Clock,
    /// The drawing layer the part is drawn in while it plays; the plain order when the file doesn't say
    /// (`artifacts/director/art/contract.md > The model's names`).
    #[serde(default)]
    pub layer: Option<Layer>,
}

/// A part's drawing layer while an animation plays (`core/art_direction.md > Drawn Size`); a file naming any other is
/// refused.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Layer {
    /// On the ground: under every ground unit and building, over the terrain and the shadows.
    Ground,
    /// Raised: over every ground unit and building, under the air units.
    Raised,
}

/// What runs an animation (`docs/architecture/art-pipeline.md > sprite.json`); a file naming any other is refused.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Clock {
    /// The sim's time, at the animation's `fps` ([`frame_at`]).
    #[default]
    Time,
    /// A walker's stride (`systems/units.md > StrideMovement`): its frames span one StrideCycle, picked from the
    /// unit's place in its cycle ([`stride_frame`]); `fps` is unread.
    Stride,
}

impl PartFile {
    /// The animation named `name`.
    pub fn animation(&self, name: &str) -> Option<&Animation> {
        self.animations.iter().find(|a| a.name == name)
    }

    /// The point `name`'s `(dx, dy)` at `row` and `column`, native px.
    pub fn point(&self, name: &str, row: u32, column: u32) -> Option<[f32; 2]> {
        let at = self.points.get(name)?.get(row as usize)?.get(column as usize)?;
        Some([at[0], at[1]])
    }

    /// The point `name` as drawn at its height at `row` and `column`, `(dx, dy − h)` native px from the anchor:
    /// where a muzzle flash shows (`artifacts/director/art/contract.md > The sprites`).
    pub fn lifted_point(&self, name: &str, row: u32, column: u32) -> Option<[f32; 2]> {
        let at = self.points.get(name)?.get(row as usize)?.get(column as usize)?;
        Some([at[0], at[1] - at[2]])
    }

    /// Its muzzles (`muzzle`, `muzzle.001`, …), numbered from 0 in name order
    /// (`artifacts/director/art/contract.md > The model's names`).
    pub fn muzzles(&self) -> Vec<&str> {
        let numbered = |n: &str| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit());
        (self.points.keys().map(String::as_str))
            .filter(|name| *name == "muzzle" || name.strip_prefix("muzzle.").is_some_and(numbered))
            .collect()
    }
}

/// A plain integer mix of `a` and `b` (an object's id and a tick) into well-spread bits, two rounds of an avalanching
/// integer hash: the client's choices per object and tick, the same in a replay ([`pick`]).
pub fn mix(a: u32, b: u32) -> u32 {
    let round = |mut x: u32| {
        x ^= x >> 16;
        x = x.wrapping_mul(0x7feb_352d);
        x ^= x >> 15;
        x = x.wrapping_mul(0x846c_a68b);
        x ^ (x >> 16)
    };
    round(round(a) ^ b)
}

/// One of `count` choices for the object `id` in `tick`, numbered from 0, each equally likely: a shot's muzzle
/// (`artifacts/director/art/contract.md > The model's names`).
pub fn pick(id: u32, tick: u32, count: usize) -> usize {
    ((u64::from(mix(id, tick)) * count as u64) >> 32) as usize
}

/// The row of the facing nearest the sim heading `heading` (radians, 0 east, clockwise on screen) among `facings`
/// evenly spaced ones, facing `i` at `i × 360° / facings`
/// (`artifacts/director/art/contract.md > Parts, facings and orientations`).
pub fn nearest_row(heading: f32, facings: u32) -> u32 {
    let n = facings.max(1);
    let step = TAU / n as f32;
    let i = (heading.rem_euclid(TAU) / step).round() as u32;
    i % n
}

/// The column `animation` shows `seconds` into the sim's time for the object whose phase is `phase` (in `[0, 1)`,
/// [`phase_of`]): a looping one runs round from its own phase, so that a group's frames don't step together; one
/// that doesn't loop holds its last frame.
pub fn frame_at(animation: &Animation, seconds: f32, phase: f32) -> u32 {
    let frames = animation.frames.max(1);
    let elapsed = (seconds * animation.fps).max(0.0);
    let frame = if animation.looping {
        ((elapsed + phase * frames as f32).floor() as u64 % u64::from(frames)) as u32
    } else {
        (elapsed.floor() as u64).min(u64::from(frames - 1)) as u32
    };
    animation.column + frame
}

/// The column a stride animation shows at `stride`, the unit's place in its cycle as a share of it (`Mover::stride`):
/// its frames span the cycle evenly, the first at 0, and wrap round at 1
/// (`artifacts/director/art/contract.md > The model's names`).
pub fn stride_frame(animation: &Animation, stride: f32) -> u32 {
    let frames = animation.frames.max(1);
    let frame = (stride.rem_euclid(1.0) * frames as f32).floor() as u32;
    animation.column + frame.min(frames - 1)
}

/// An object's animation phase from its id, in `[0, 1)`: spread by the golden ratio, so that neighbouring ids
/// differ much.
pub fn phase_of(id: u32) -> f32 {
    (id as f64 * 0.618_033_988_749_895).fract() as f32
}

/// A turret's anchor, native px from its hull's anchor (x right, y down): the hull's `turret_pivot` at the hull's
/// row and column (`docs/architecture/art-pipeline.md > sprite.json`); the hull's anchor itself if it has none.
pub fn turret_offset(hull: &PartFile, row: u32, column: u32) -> [f32; 2] {
    hull.point("turret_pivot", row, column).unwrap_or([0.0, 0.0])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn deg(d: f32) -> f32 {
        d.to_radians()
    }

    /// The nearest facing's row, for 4, 16 and 32 facings, round from either side of 0° and 360°.
    #[test]
    fn a_heading_draws_the_nearest_facing_s_row() {
        assert_eq!(nearest_row(0.0, 4), 0);
        assert_eq!(nearest_row(deg(44.0), 4), 0);
        assert_eq!(nearest_row(deg(46.0), 4), 1);
        assert_eq!(nearest_row(deg(180.0), 4), 2);
        assert_eq!(nearest_row(deg(-44.0), 4), 0, "just short of 360°");
        assert_eq!(nearest_row(deg(-46.0), 4), 3);
        assert_eq!(nearest_row(deg(359.0), 4), 0);
        assert_eq!(nearest_row(deg(720.0 + 91.0), 4), 1);
        assert_eq!(nearest_row(deg(11.0), 16), 0);
        assert_eq!(nearest_row(deg(12.0), 16), 1);
        assert_eq!(nearest_row(deg(-12.0), 16), 15);
        assert_eq!(nearest_row(deg(355.0), 16), 0);
        assert_eq!(nearest_row(deg(5.0), 32), 0);
        assert_eq!(nearest_row(deg(6.0), 32), 1);
        assert_eq!(nearest_row(deg(-6.0), 32), 31);
        assert_eq!(nearest_row(deg(354.0), 32), 31);
        assert_eq!(nearest_row(deg(357.0), 32), 0);
        assert_eq!(nearest_row(deg(90.0), 32), 8);
    }

    fn animation(looping: bool) -> Animation {
        Animation {
            name: "a".into(),
            column: 3,
            frames: 4,
            fps: 8.0,
            looping,
            clock: Clock::Time,
            layer: None,
        }
    }

    /// A looping animation runs round at its fps from its own phase; one that doesn't loop holds its last frame.
    #[test]
    fn an_animation_s_frame_follows_the_sim_s_time() {
        let looping = animation(true);
        assert_eq!(frame_at(&looping, 0.0, 0.0), 3);
        assert_eq!(frame_at(&looping, 0.13, 0.0), 4);
        assert_eq!(frame_at(&looping, 0.5, 0.0), 3, "round after 4 frames at 8 fps");
        assert_eq!(frame_at(&looping, 0.0, 0.5), 5, "half way round by its phase");
        let once = animation(false);
        assert_eq!(frame_at(&once, 0.3, 0.0), 5);
        assert_eq!(frame_at(&once, 10.0, 0.0), 6, "its last frame, held");
        assert_eq!(frame_at(&once, 10.0, 0.7), 6);
    }

    /// A stride animation's frame comes from the stride's share of its cycle, whatever the time: the first at 0,
    /// each of its frames an equal share, round again at 1.
    #[test]
    fn a_stride_animation_s_frame_follows_the_stride() {
        let walk = Animation {
            clock: Clock::Stride,
            ..animation(true)
        };
        assert_eq!(stride_frame(&walk, 0.0), 3, "the first frame at the cycle's start");
        assert_eq!(stride_frame(&walk, 0.24), 3);
        assert_eq!(stride_frame(&walk, 0.25), 4);
        assert_eq!(stride_frame(&walk, 0.6), 5);
        assert_eq!(stride_frame(&walk, 0.99), 6);
        assert_eq!(stride_frame(&walk, 1.0), 3, "round at the cycle's end");
        assert_eq!(stride_frame(&walk, 1.3), 4);
        assert_eq!(
            stride_frame(&walk, -0.1),
            6,
            "a share past the start wraps back to the last frame"
        );
    }

    /// `clock` reads `"time"` and `"stride"`, is the time when absent (the contract's first draft), and refuses any
    /// other.
    #[test]
    fn an_animation_s_clock_reads() {
        let read = |clock: &str| {
            let json = format!(r#"{{"name": "move", "column": 1, "frames": 4, "fps": 8, "loop": true{clock}}}"#);
            serde_json::from_str::<Animation>(&json).map(|a| a.clock)
        };
        assert_eq!(read("").unwrap(), Clock::Time);
        assert_eq!(read(r#", "clock": "time""#).unwrap(), Clock::Time);
        assert_eq!(read(r#", "clock": "stride""#).unwrap(), Clock::Stride);
        let refused = read(r#", "clock": "tide""#).unwrap_err().to_string();
        assert!(refused.contains("tide"), "{refused}");
    }

    /// Ids spread their phases: neighbours step at different instants.
    #[test]
    fn an_object_s_phase_comes_from_its_id() {
        let phases: Vec<f32> = (1..=4).map(phase_of).collect();
        assert!(phases.iter().all(|p| (0.0..1.0).contains(p)));
        for pair in phases.windows(2) {
            assert!((pair[0] - pair[1]).abs() > 0.2, "{phases:?}");
        }
        assert_eq!(phase_of(7), phase_of(7));
    }

    /// A turret's anchor is its hull's pivot at the hull's cell; a hull with no pivot puts it on its own anchor.
    #[test]
    fn a_turret_stands_on_its_hull_s_pivot() {
        let json = r#"{"name": "hull", "sheet": "hull.png", "mask": "hull.mask.png", "cell": [8, 8],
            "anchor": [4, 4], "rows": 2, "columns": 2, "facings": 2,
            "animations": [{"name": "idle", "column": 0, "frames": 2, "fps": 8, "loop": true}],
            "points": {"turret_pivot": [[[1, 2, 5], [1, 3, 5]], [[-1, -2, 5], [-1, -3, 5]]]}}"#;
        let hull: PartFile = serde_json::from_str(json).unwrap();
        assert_eq!(turret_offset(&hull, 0, 1), [1.0, 3.0]);
        assert_eq!(turret_offset(&hull, 1, 0), [-1.0, -2.0]);
        let mut bare = hull.clone();
        bare.points.clear();
        assert_eq!(turret_offset(&bare, 1, 1), [0.0, 0.0]);
    }

    /// A part's muzzles are `muzzle`, `muzzle.001`, … in name order, no other point; a muzzle flash shows at
    /// `(dx, dy − h)`.
    #[test]
    fn a_part_s_muzzles_are_numbered_in_name_order() {
        let json = r#"{"name": "turret", "sheet": "turret.png", "mask": "turret.mask.png", "cell": [8, 8],
            "anchor": [4, 4], "rows": 1, "columns": 1, "facings": 1,
            "animations": [{"name": "idle", "column": 0, "frames": 1, "fps": 8, "loop": true}],
            "points": {"muzzle.002": [[[3, 1, 4]]], "muzzle": [[[1, 2, 5]]], "muzzle_old": [[[0, 0, 0]]],
            "muzzle.001": [[[2, 2, 6]]], "turret_pivot": [[[0, 0, 0]]], "muzzle.x": [[[0, 0, 0]]]}}"#;
        let turret: PartFile = serde_json::from_str(json).unwrap();
        assert_eq!(turret.muzzles(), ["muzzle", "muzzle.001", "muzzle.002"]);
        assert_eq!(turret.lifted_point("muzzle.001", 0, 0), Some([2.0, -4.0]));
        assert_eq!(turret.lifted_point("muzzle", 0, 1), None);
    }

    /// The pick is the same for the same object and tick, and spreads evenly over 1 to 4 choices: over 20 000 ticks
    /// of each of three objects, each choice's count within 5% of its share (about four standard deviations).
    #[test]
    fn a_pick_is_even_and_the_same_for_the_same_object_and_tick() {
        assert_eq!(pick(7, 1234, 3), pick(7, 1234, 3));
        assert_eq!(mix(7, 1234), mix(7, 1234));
        assert_ne!(mix(7, 1234), mix(8, 1234));
        assert_ne!(mix(7, 1234), mix(7, 1235));
        const TICKS: u32 = 20_000;
        for count in 1..=4 {
            for id in [1, 2, 977] {
                let mut counts = vec![0u32; count];
                for tick in 0..TICKS {
                    counts[pick(id, tick, count)] += 1;
                }
                let share = TICKS as f32 / count as f32;
                for &n in &counts {
                    assert!(
                        (n as f32 - share).abs() <= share * 0.05,
                        "{count} choices, object {id}: {counts:?}"
                    );
                }
            }
        }
    }
}
