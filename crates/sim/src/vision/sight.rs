//! What one sight source sees (`core/vision.md`): a disc of tiles, as far as its SightRange ([`range`]), each by the
//! one test of what an eye sees ([`sees_tile`]), less what smoke hides from it ([`stamp`], `super::smoke`).

use glam::Vec2;

use super::Eye;
use super::smoke::Smoke;
use crate::elevation::{Elevation, sight_range_by};
use crate::field::Disc;
use crate::network::services;
use crate::object::Object;
use crate::ruleset::rules;
use crate::units::{SU_PER_GU, gu};

/// The point of a tile that has to lie within a source's sight for the source to see the tile: its centre, as an
/// offset from the tile's north-west corner (space units). The boundary counts: a tile whose centre lies exactly at
/// the SightRange is seen.
pub const TILE_SIGHT_POINT: Vec2 = Vec2::splat(SU_PER_GU / 2.0);

/// Added to the widest sight when choosing which tiles to test, so that rounding never leaves out a tile whose
/// centre lies exactly on the boundary; the exact test decides (space units).
const SCAN_MARGIN: f32 = 1.0;

/// `o`'s SightRange as its eye has it, grid units: its type's (`ObjectDef::sight_range`), and while it holds the Null
/// Chamber exit buff what that adds (`factions/syndicate/structures/null_chamber.md > Placeholder stats`,
/// `network::services::sight_bonus`). A type with none sees nothing, buffed or not.
pub(super) fn range(o: &Object) -> f32 {
    let sight = o.def().sight_range;
    if sight <= 0.0 || o.buffs.is_empty() {
        return sight;
    }
    sight + services::sight_bonus(o)
}

/// How far from its centre an eye whose SightRange is `sight` grid units could see a tile's sight point, space
/// units: one ElevationModifier beyond it, and a margin.
pub(super) fn reach(sight: f32) -> f32 {
    gu(sight + rules().tuning.vision.elevation_modifier) + SCAN_MARGIN
}

/// The tiles `eye` sees, as row-major indexes in ascending order, into `out` (cleared first). A tile is seen when
/// its sight point ([`TILE_SIGHT_POINT`]) lies within the disc around the eye whose radius is the eye's SightRange
/// with the ElevationModifier between the eye and the ground there (`tile_levels`: the elevation level at each
/// tile's sight point, `width` × `height`, row-major), the boundary included; and, for an eye with smoke near it
/// (`Eye::smoke`), when no disc of `smoke` meets the segment from the eye's centre to that point. An eye whose centre
/// is in smoke sees nothing (`super`'s docs).
///
/// Into `haze` (cleared first), in the same order, for display only: the tiles under smoke (a disc of `smoke` meets
/// the tile) that the eye would see were there no smoke, and doesn't (`super::smoke`'s docs). Empty for an eye with
/// no smoke near it.
pub(super) fn stamp(
    eye: &Eye,
    width: u32,
    height: u32,
    tile_levels: &[u8],
    smoke: &Smoke,
    out: &mut Vec<u32>,
    haze: &mut Vec<u32>,
) {
    out.clear();
    haze.clear();
    // No tile is seen from further than one modifier beyond the SightRange.
    let reach = reach(eye.sight);
    if eye.smoke != 0 {
        stamp_near_smoke(eye, width, height, tile_levels, smoke, reach, out, haze);
    } else {
        stamp_tiles(eye, width, height, tile_levels, reach, |i, _, _| out.push(i));
    }
}

/// [`stamp`] for an eye with smoke near it, out of line so that the loop for every other eye stays free of it.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn stamp_near_smoke(
    eye: &Eye,
    width: u32,
    height: u32,
    tile_levels: &[u8],
    smoke: &Smoke,
    reach: f32,
    out: &mut Vec<u32>,
    haze: &mut Vec<u32>,
) {
    let mut discs: Vec<Disc> = Vec::new();
    smoke.near(eye.at, reach, &mut discs);
    if discs.is_empty() {
        stamp_tiles(eye, width, height, tile_levels, reach, |i, _, _| out.push(i));
        return;
    }
    // Every eye in smoke is blind, a Shadebringer in its own smoke too: parked, or driven back into it
    // (`factions/syndicate/units/shadebringer.md > Cover (toggle)`). The haze reads its sight as if there were no smoke
    // (`systems/mechanics/energy_and_effects.md > Ground fields`), so it has one all the same.
    let blind = discs.iter().any(|disc| disc.covers(eye.at));
    stamp_tiles(eye, width, height, tile_levels, reach, |i, x, y| {
        if !blind && !blocked(&discs, eye.at, sight_point(x, y)) {
            out.push(i);
        } else if under(&discs, x, y) {
            haze.push(i);
        }
    });
}

/// [`stamp`]'s tile loop: `seen(index, x, y)` for each tile within `reach` that `eye` sees ([`sees_tile`]), smoke
/// aside, in row-major order.
#[inline(always)]
fn stamp_tiles(
    eye: &Eye,
    width: u32,
    height: u32,
    tile_levels: &[u8],
    reach: f32,
    mut seen: impl FnMut(u32, u32, u32),
) {
    let modifier = rules().tuning.vision.elevation_modifier;
    let rows = scan_span(eye.at.y, reach, TILE_SIGHT_POINT.y, height);
    let columns = scan_span(eye.at.x, reach, TILE_SIGHT_POINT.x, width);
    for y in rows {
        for x in columns.clone() {
            let i = y * width + x;
            if sees_tile(
                modifier,
                eye.at,
                eye.sight,
                eye.elevation,
                (x, y),
                tile_levels[i as usize],
            ) {
                seen(i, x, y);
            }
        }
    }
}

/// Whether one of `discs` meets tile `(x, y)`: covers a point of it, its edge included.
fn under(discs: &[Disc], x: u32, y: u32) -> bool {
    let corner = Vec2::new(x as f32, y as f32) * SU_PER_GU;
    discs
        .iter()
        .any(|disc| disc.covers(disc.centre.clamp(corner, corner + SU_PER_GU)))
}

/// The sight point of tile `(x, y)` ([`TILE_SIGHT_POINT`]), space units.
#[inline]
pub(super) fn sight_point(x: u32, y: u32) -> Vec2 {
    Vec2::new(x as f32, y as f32) * SU_PER_GU + TILE_SIGHT_POINT
}

/// Whether one of `discs` meets the segment from `from` to `to`.
#[inline]
fn blocked(discs: &[Disc], from: Vec2, to: Vec2) -> bool {
    discs.iter().any(|disc| disc.meets(from, to))
}

/// Whether an eye at `at` whose SightRange is `sight` grid units, on `elevation`, sees tile `(x, y)`, whose ground
/// lies at elevation level `level`: whether the tile's sight point ([`TILE_SIGHT_POINT`]) lies within the disc around
/// the eye whose radius is the SightRange with the ElevationModifier (of `modifier` grid units) between the eye and
/// that ground, the boundary included: the one test of what an eye sees, [`stamp`]'s.
#[inline]
pub(super) fn sees_tile(
    modifier: f32,
    at: Vec2,
    sight: f32,
    elevation: Elevation,
    tile: (u32, u32),
    level: u8,
) -> bool {
    let dx = tile.0 as f32 * SU_PER_GU + TILE_SIGHT_POINT.x - at.x;
    let dy = tile.1 as f32 * SU_PER_GU + TILE_SIGHT_POINT.y - at.y;
    let radius = gu(sight_range_by(modifier, sight, elevation, Elevation::Level(level)));
    dx * dx + dy * dy <= radius * radius
}

/// The tiles along one axis whose sight point (at `offset` into the tile) lies within `reach` of `at`, clamped to
/// the map's `0..len`.
fn scan_span(at: f32, reach: f32, offset: f32, len: u32) -> std::ops::Range<u32> {
    let first = ((at - reach - offset) / SU_PER_GU).ceil().max(0.0);
    let end = (((at + reach - offset) / SU_PER_GU).floor() + 1.0).min(len as f32);
    if end <= first { 0..0 } else { first as u32..end as u32 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::units::TilePos;

    /// A tile whose sight point lies on the boundary is seen (`core/vision.md`: a disc of radius SightRange): from
    /// the centre of tile (0, 0), at 5 grid units, the tiles (5, 0) and (3, 4) are, and (5, 1) is not; 6 grid units
    /// over lower ground from level 1, 4 up to higher, 5 for an air unit's eye over any.
    #[test]
    fn a_tile_on_the_boundary_is_seen() {
        let at = TilePos::new(0, 0).center();
        let sees = |elevation, tile, level| sees_tile(1.0, at, 5.0, elevation, tile, level);
        let ground = Elevation::Level(1);
        assert!(sees(ground, (5, 0), 1) && sees(ground, (3, 4), 1));
        assert!(!sees(ground, (5, 1), 1));
        assert!(
            sees(ground, (6, 0), 0) && !sees(ground, (6, 1), 0),
            "6 over lower ground"
        );
        assert!(
            sees(ground, (4, 0), 2) && !sees(ground, (5, 0), 2),
            "4 up to higher ground"
        );
        assert!(sees(Elevation::Exempt, (5, 0), 0) && !sees(Elevation::Exempt, (6, 0), 0));
    }
}
