//! Line of sight for a box, and path smoothing — `docs/movement.md > 5.4`.
//!
//! Boxes are axis-aligned with half extents `half`, centred on the point (`docs/movement.md > 3`, collision
//! shape). Touching is free, as in unit collision: a box blocks a segment only when the segment enters its
//! interior. Tiles outside the map are solid, so a clear box is also inside the map.

use glam::Vec2;

use super::NavGrid;
use crate::units::{SU_PER_GU, TilePos};

/// Whether the segment from `a` along `d` (to `a + d`) enters the open box `(lo, hi)`. A slab test. Also the
/// test of a portal's way out (`production::exit::EnergyDoorway`), whose own tiles a unit leaving it crosses.
pub(crate) fn segment_enters_box(a: Vec2, d: Vec2, lo: Vec2, hi: Vec2) -> bool {
    let (mut t_in, mut t_out) = (0.0_f32, 1.0_f32);
    for (a, d, lo, hi) in [(a.x, d.x, lo.x, hi.x), (a.y, d.y, lo.y, hi.y)] {
        if d == 0.0 {
            if a <= lo || a >= hi {
                return false;
            }
        } else {
            let (t0, t1) = ((lo - a) / d, (hi - a) / d);
            t_in = t_in.max(t0.min(t1));
            t_out = t_out.min(t0.max(t1));
        }
    }
    t_in < t_out
}

/// How many tiles around a point's tile a box with these half extents can reach into: 1 up to a whole tile.
fn reach(half: Vec2) -> i32 {
    (half.max_element() / SU_PER_GU).ceil().clamp(1.0, 4.0) as i32
}

/// Whether the segment enters solid tile `t`, inflated by `half`.
fn blocked_by(grid: &NavGrid, half: Vec2, t: TilePos, a: Vec2, d: Vec2) -> bool {
    grid.is_solid(t) && segment_enters_box(a, d, t.corner() - half, t.corner() + Vec2::splat(SU_PER_GU) + half)
}

/// `docs/movement.md > 5.4`: whether a box with half extents `half` can move in a straight line from `a` to `b`
/// without entering a solid tile or leaving the map.
///
/// It walks the tiles the segment crosses (Amanatides–Woo) and slab-tests the segment against each solid tile
/// around them, inflated by `half`. Exact for boxes up to one tile; larger ones (up to 4 tiles) widen the
/// neighbourhood. `false` for points that aren't finite or lie off the map.
pub fn los(grid: &NavGrid, half: Vec2, a: Vec2, b: Vec2) -> bool {
    if !a.is_finite() || !b.is_finite() {
        return false;
    }
    let (mut tile, end) = (TilePos::containing(a), TilePos::containing(b));
    if !grid.in_bounds(tile) || !grid.in_bounds(end) {
        return false;
    }
    let d = b - a;
    // The neighbourhood of the first tile in full; after each step only the row or column that is new.
    let r = reach(half);
    for y in tile.y - r..=tile.y + r {
        for x in tile.x - r..=tile.x + r {
            if blocked_by(grid, half, TilePos::new(x, y), a, d) {
                return false;
            }
        }
    }
    // Per axis: the step direction, the segment parameter at the next tile border, and the parameter per tile.
    let axis = |a: f32, d: f32, tile: i32| {
        if d > 0.0 {
            (1, ((tile + 1) as f32 * SU_PER_GU - a) / d, SU_PER_GU / d)
        } else if d < 0.0 {
            (-1, (tile as f32 * SU_PER_GU - a) / d, -SU_PER_GU / d)
        } else {
            (0, f32::INFINITY, f32::INFINITY)
        }
    };
    let (step_x, mut t_x, delta_x) = axis(a.x, d.x, tile.x);
    let (step_y, mut t_y, delta_y) = axis(a.y, d.y, tile.y);
    // Counting the steps per axis ends the walk on the end tile whatever the rounding.
    let (mut left_x, mut left_y) = ((end.x - tile.x).abs(), (end.y - tile.y).abs());
    while left_x + left_y > 0 {
        if left_y == 0 || (left_x > 0 && t_x < t_y) {
            tile.x += step_x;
            t_x += delta_x;
            left_x -= 1;
            let x = tile.x + step_x * r;
            if (tile.y - r..=tile.y + r).any(|y| blocked_by(grid, half, TilePos::new(x, y), a, d)) {
                return false;
            }
        } else {
            tile.y += step_y;
            t_y += delta_y;
            left_y -= 1;
            let y = tile.y + step_y * r;
            if (tile.x - r..=tile.x + r).any(|x| blocked_by(grid, half, TilePos::new(x, y), a, d)) {
                return false;
            }
        }
    }
    true
}

/// Whether the segment from `a` to `b` stays out of every tile of `tiles` (touching a border is staying out). The
/// avoid tiles of a repath (`docs/movement.md > 6.5`) are tested with it: they block the search, so the smoothed
/// path and the steering must not cut through them either.
pub fn segment_avoids(a: Vec2, b: Vec2, tiles: &[TilePos]) -> bool {
    tiles
        .iter()
        .all(|t| !segment_enters_box(a, b - a, t.corner(), t.corner() + Vec2::splat(SU_PER_GU)))
}

/// Whether a box with half extents `half` centred on `p` overlaps no solid tile and lies inside the map.
pub fn box_clear(grid: &NavGrid, half: Vec2, p: Vec2) -> bool {
    box_over(grid, half, p, |t| !grid.is_solid(t))
}

/// [`box_clear`] by the terrain alone (`NavGrid::is_terrain_solid`): whether a box with half extents `half`
/// centred on `p` lies inside the map, on tiles the grid's class may stand on whatever stands on them. For a unit put
/// on the map where a footprint has just gone, before the grids catch up with it (`Sim::evacuate`).
pub fn box_on_terrain(grid: &NavGrid, half: Vec2, p: Vec2) -> bool {
    box_over(grid, half, p, |t| !grid.is_terrain_solid(t))
}

/// Whether a box with half extents `half` centred on `p` lies inside the map, and every tile it overlaps is `free`.
fn box_over(grid: &NavGrid, half: Vec2, p: Vec2, free: impl Fn(TilePos) -> bool) -> bool {
    if !p.is_finite() {
        return false;
    }
    let (lo, hi) = (p - half, p + half);
    // The tiles the open box overlaps: touching a border isn't overlapping.
    let first = TilePos::containing(lo);
    let last = TilePos::new(
        ((hi.x / SU_PER_GU).ceil() as i32 - 1).max(first.x),
        ((hi.y / SU_PER_GU).ceil() as i32 - 1).max(first.y),
    );
    // A box far off the map isn't worth walking.
    if !grid.in_bounds(first) || !grid.in_bounds(last) {
        return false;
    }
    (first.y..=last.y).all(|y| (first.x..=last.x).all(|x| free(TilePos::new(x, y))))
}

/// The point nearest to `p` inside passable tile `tile` where the box is clear of the tile's solid neighbours,
/// found by pushing out of them. For boxes over one tile wide, or if pushing fails, the centre of the tile's
/// block when `p` isn't clear.
pub(super) fn clamp_to_clear(grid: &NavGrid, half: Vec2, tile: TilePos, p: Vec2) -> Vec2 {
    let limit = SU_PER_GU / 2.0;
    if half.x <= limit && half.y <= limit {
        let lo = tile.corner() + half;
        let hi = tile.corner() + Vec2::splat(SU_PER_GU) - half;
        let solid = |dx: i32, dy: i32| grid.is_solid(TilePos::new(tile.x + dx, tile.y + dy));
        let mut q = p.clamp(tile.corner(), tile.corner() + Vec2::splat(SU_PER_GU));
        if solid(-1, 0) {
            q.x = q.x.max(lo.x);
        }
        if solid(1, 0) {
            q.x = q.x.min(hi.x);
        }
        if solid(0, -1) {
            q.y = q.y.max(lo.y);
        }
        if solid(0, 1) {
            q.y = q.y.min(hi.y);
        }
        // A solid diagonal neighbour cuts a corner rectangle out of the tile: leave it by the shorter way.
        for (dx, dy) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
            if !solid(dx, dy) {
                continue;
            }
            let (edge_x, depth_x) = if dx < 0 { (lo.x, lo.x - q.x) } else { (hi.x, q.x - hi.x) };
            let (edge_y, depth_y) = if dy < 0 { (lo.y, lo.y - q.y) } else { (hi.y, q.y - hi.y) };
            if depth_x > 0.0 && depth_y > 0.0 {
                if depth_x <= depth_y {
                    q.x = edge_x;
                } else {
                    q.y = edge_y;
                }
            }
        }
        if box_clear(grid, half, q) {
            return q;
        }
    } else if box_clear(grid, half, p) {
        return p;
    }
    grid.center(tile)
}

/// `docs/movement.md > 6.4`: the point nearest to `goal` that a unit of
/// `component` with half extents `half` can stand on. That is `goal` itself where the unit fits on a tile of the
/// component; else, in rings of tiles outward from `goal`'s tile, the point nearest to `goal` on a tile of the
/// component where the box is clear ([`clamp_to_clear`]), ties by tile index. The rings stop once no tile further
/// out can hold a nearer point. Exact for boxes up to a tile wide; a wider box gets the centre of the component's
/// nearest tile, as the path service retargets (`NavGrid::nearest_in_component`). `None` if the component doesn't
/// exist or `goal` isn't finite. It never searches.
pub fn reachable_point(grid: &NavGrid, component: u32, half: Vec2, goal: Vec2) -> Option<Vec2> {
    nearest_standable(grid, component, half, goal, None)
}

/// [`reachable_point`] for a unit at `unit` heading for an object centred on `goal` (`docs/movement.md > 5.6`, Object
/// goals): of the points equally near `goal`, the one nearest `unit`, then by tile index, so that it makes for the
/// side of a square structure that faces it. A box over a tile wide, `goal`'s tile off its component, gets the centre
/// of the component's tile whose centre is nearest `aim`, the point of the object's shape nearest `unit`, ties alike
/// ([`nearest_centre`]): so it makes for the part of the object nearest it, a long building's short side too.
pub fn reachable_point_from(
    grid: &NavGrid,
    component: u32,
    half: Vec2,
    goal: Vec2,
    unit: Vec2,
    aim: Vec2,
) -> Option<Vec2> {
    nearest_standable(grid, component, half, goal, Some((unit, aim)))
}

/// [`reachable_point`], its ties going to the point nearest `unit` first when it is given, with `aim`
/// ([`reachable_point_from`]).
fn nearest_standable(
    grid: &NavGrid,
    component: u32,
    half: Vec2,
    goal: Vec2,
    unit: Option<(Vec2, Vec2)>,
) -> Option<Vec2> {
    if component == 0 || component > grid.component_count() || !goal.is_finite() {
        return None;
    }
    let from = grid.clamp(grid.tile_of(goal));
    if half.x > SU_PER_GU / 2.0 || half.y > SU_PER_GU / 2.0 {
        let tile = match unit {
            Some((unit, aim)) if grid.component(from) != Some(component) => {
                nearest_centre(grid, component, grid.clamp(grid.tile_of(aim)), aim, unit)?
            }
            _ => grid.nearest_in_component(component, from)?,
        };
        return Some(if tile == from {
            clamp_to_clear(grid, half, tile, goal)
        } else {
            grid.center(tile)
        });
    }
    // (squared distance to `goal`, squared distance to `unit`, tile index, point) of the best point so far.
    let mut best: Option<(f32, f32, u32, Vec2)> = None;
    let visit = |best: &mut Option<(f32, f32, u32, Vec2)>, x: i32, y: i32| {
        let tile = TilePos::new(x, y);
        let Some(index) = grid.index(tile).filter(|_| grid.component(tile) == Some(component)) else {
            return;
        };
        let p = clamp_to_clear(grid, half, tile, goal);
        let candidate = (
            p.distance_squared(goal),
            unit.map_or(0.0, |(u, _)| p.distance_squared(u)),
            index,
            p,
        );
        let better = |b: &(f32, f32, u32, Vec2)| {
            (candidate.0.total_cmp(&b.0))
                .then(candidate.1.total_cmp(&b.1))
                .then(candidate.2.cmp(&b.2))
                .is_lt()
        };
        if best.as_ref().is_none_or(better) {
            *best = Some(candidate);
        }
    };
    for r in 0..grid.width().max(grid.height()) as i32 {
        // A point of a tile in ring `r` is at least `r - 1` tiles away from any point of `goal`'s tile; one exactly
        // that far ties with a best point as far, which a tie broken by `unit` must still see.
        let floor = (r - 1) as f32 * SU_PER_GU;
        let nearer = |d2: f32| match unit {
            Some(_) => d2 < floor * floor,
            None => d2 <= floor * floor,
        };
        if r > 0 && best.is_some_and(|(d2, ..)| nearer(d2)) {
            break;
        }
        if r == 0 {
            visit(&mut best, from.x, from.y);
            continue;
        }
        for x in from.x - r..=from.x + r {
            visit(&mut best, x, from.y - r);
            visit(&mut best, x, from.y + r);
        }
        for y in from.y - r + 1..from.y + r {
            visit(&mut best, from.x - r, y);
            visit(&mut best, from.x + r, y);
        }
    }
    best.map(|(.., p)| p)
}

/// The tile of `component` whose centre is nearest `aim`, of the centres as near the one nearest `unit`, then by tile
/// index ([`reachable_point_from`]'s box over a tile wide), in rings of tiles outward from `aim`'s tile `from`. The
/// rings stop once no tile further out can have a centre as near.
fn nearest_centre(grid: &NavGrid, component: u32, from: TilePos, aim: Vec2, unit: Vec2) -> Option<TilePos> {
    // (squared distance of its centre to `aim`, squared distance of its centre to `unit`, tile index, tile) of the
    // best tile so far.
    let mut best: Option<(f32, f32, u32, TilePos)> = None;
    let visit = |best: &mut Option<(f32, f32, u32, TilePos)>, x: i32, y: i32| {
        let tile = TilePos::new(x, y);
        let Some(index) = grid.index(tile).filter(|_| grid.component(tile) == Some(component)) else {
            return;
        };
        let centre = grid.center(tile);
        let candidate = (centre.distance_squared(aim), centre.distance_squared(unit), index, tile);
        let better = |b: &(f32, f32, u32, TilePos)| {
            (candidate.0.total_cmp(&b.0))
                .then(candidate.1.total_cmp(&b.1))
                .then(candidate.2.cmp(&b.2))
                .is_lt()
        };
        if best.as_ref().is_none_or(better) {
            *best = Some(candidate);
        }
    };
    for r in 0..grid.width().max(grid.height()) as i32 {
        // A centre in ring `r` is at least `r - 1/2` tiles from any point of `from`'s tile; one exactly that far ties
        // with a best centre as far, which the tie broken by `unit` must still see.
        let floor = (r as f32 - 0.5).max(0.0) * SU_PER_GU;
        if best.is_some_and(|(d2, ..)| d2 < floor * floor) {
            break;
        }
        if r == 0 {
            visit(&mut best, from.x, from.y);
            continue;
        }
        for x in from.x - r..=from.x + r {
            visit(&mut best, x, from.y - r);
            visit(&mut best, x, from.y + r);
        }
        for y in from.y - r + 1..from.y + r {
            visit(&mut best, from.x - r, y);
            visit(&mut best, from.x + r, y);
        }
    }
    best.map(|(.., tile)| tile)
}

/// `docs/movement.md > 5.4`: turns a tile path into waypoints by greedy string-pulling. The candidates are the
/// exact `start`, the centre of every tile of the path, and the exact `goal`; from each kept waypoint the next
/// one is a later candidate with line of sight. The result starts with `start`, ends with `goal`, and has at
/// least two points.
///
/// The farthest waypoint with line of sight is found by bisection, not by testing every candidate: the last candidate
/// if it is visible, else a visible one whose successor is not. That keeps a long path at `O(log n)` tests per
/// waypoint. The next candidate is always taken as visible: it is, for a box up to one tile wide that starts clear,
/// because neighbouring tile centres see each other and every clear point of a tile sees its centre.
pub fn smooth(grid: &NavGrid, half: Vec2, start: Vec2, tiles: &[TilePos], goal: Vec2) -> Vec<Vec2> {
    smooth_avoiding(grid, half, start, tiles, goal, &[])
}

/// [`smooth`] for a path searched with avoid tiles (`docs/movement.md > 5.3`): no leg of the result cuts through
/// a tile of `avoid` ([`segment_avoids`]), so the detour the search found survives the string-pulling.
pub fn smooth_avoiding(
    grid: &NavGrid,
    half: Vec2,
    start: Vec2,
    tiles: &[TilePos],
    goal: Vec2,
    avoid: &[TilePos],
) -> Vec<Vec2> {
    let sees = |a: Vec2, b: Vec2| los(grid, half, a, b) && segment_avoids(a, b, avoid);
    let mut points = Vec::with_capacity(tiles.len() + 2);
    points.push(start);
    points.extend(tiles.iter().map(|&t| grid.center(t)));
    points.push(goal);
    let last = points.len() - 1;
    let mut out = vec![start];
    let mut at = 0;
    while at < last {
        let next = if sees(points[at], points[last]) {
            last
        } else {
            let (mut visible, mut hidden) = (at + 1, last);
            while hidden - visible > 1 {
                let mid = visible + (hidden - visible) / 2;
                if sees(points[at], points[mid]) {
                    visible = mid;
                } else {
                    hidden = mid;
                }
            }
            visible
        };
        // The start and the goal may sit exactly on a tile centre: keep each point once.
        if next == last || points[next] != out[out.len() - 1] {
            out.push(points[next]);
        }
        at = next;
    }
    out
}
