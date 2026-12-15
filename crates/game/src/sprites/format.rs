//! `sprite.json` as the render tool writes it (`docs/architecture/art-pipeline.md > sprite.json`), and the pure
//! rules that pick a cell of a part's sheets: the row of a heading, the column of an animation at a time, and a
//! turret's anchor on its hull.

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
}

/// The row of the facing nearest the sim heading `heading` (radians, 0 east, clockwise on screen) among `facings`
/// evenly spaced ones, facing `i` at `i × 360° / facings` (`artifacts/director/art/contract.md > Parts, facings and
/// orientations`).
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
}
