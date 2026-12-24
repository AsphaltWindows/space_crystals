//! What every ground field is made of (`systems/mechanics/energy_and_effects.md > Ground fields`): the sludge and smoke
//! trails (`crate::patches`), Shroud's cloud (`crate::shroud`), and the vision's copy of the smoke
//! (`crate::vision`). Each field's effect, and what its pieces' lives are, stay with it.
//!
//! - **A piece** is a [`Disc`]: an object is in it by its centre, its edge included ([`Disc::covers`]).
//! - **A store of pieces** is a [`DiscGrid`]: the pieces by the cell of a coarse grid their centres lie in, so that a
//!   lookup round a point reads the cells round it alone ([`DiscGrid::any_near`]), each cell's in the order they came.

use std::collections::BTreeMap;

use glam::Vec2;

/// A piece of a field: a disc, space units (module docs).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Disc {
    /// Its centre.
    pub centre: Vec2,
    /// Its radius.
    pub radius: f32,
}

impl Disc {
    /// Whether `point` is in it: in the disc, or on its edge.
    #[inline]
    pub fn covers(&self, point: Vec2) -> bool {
        point.distance_squared(self.centre) <= self.radius * self.radius
    }

    /// Whether it and `other` touch or overlap, their edges included.
    #[inline]
    pub fn touches(&self, other: &Disc) -> bool {
        let reach = self.radius + other.radius;
        self.centre.distance_squared(other.centre) <= reach * reach
    }

    /// Whether the segment from `from` to `to` meets it, its ends included: a line of sight through it.
    #[inline]
    pub fn meets(&self, from: Vec2, to: Vec2) -> bool {
        let along = to - from;
        let length2 = along.length_squared();
        let t = if length2 > 0.0 {
            ((self.centre - from).dot(along) / length2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.covers(from + along * t)
    }
}

/// What a [`DiscGrid`] keeps: a piece with its disc.
pub trait Piece {
    /// Its disc.
    fn disc(&self) -> Disc;
}

impl Piece for Disc {
    #[inline]
    fn disc(&self) -> Disc {
        *self
    }
}

/// A cell of a [`DiscGrid`]: column and row, unbounded.
pub type Cell = (i32, i32);

/// Pieces by the cell of their centres (module docs), cell by cell in the order of [`Cell`], each cell's in the order
/// they came.
#[derive(Clone, Debug, PartialEq)]
pub struct DiscGrid<T> {
    /// A cell's side, space units. A technical number: it changes how many cells a lookup reads, never what it finds.
    side: f32,
    cells: BTreeMap<Cell, Vec<T>>,
    /// The largest radius among the pieces, space units, 0 with none: how far round a point a lookup reads.
    reach: f32,
}

impl<T: Piece> DiscGrid<T> {
    /// No piece, in cells of `side` space units.
    pub const fn new(side: f32) -> Self {
        Self {
            side,
            cells: BTreeMap::new(),
            reach: 0.0,
        }
    }

    /// No piece.
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    /// The largest radius among the pieces, space units, 0 with none.
    pub fn reach(&self) -> f32 {
        self.reach
    }

    /// The cell `point` lies in.
    pub fn cell(&self, point: Vec2) -> Cell {
        (
            (point.x / self.side).floor() as i32,
            (point.y / self.side).floor() as i32,
        )
    }

    /// Every piece, cell by cell, each cell's in the order they came.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.cells.values().flatten()
    }

    /// The pieces of `cell`, if it has any.
    pub fn cell_mut(&mut self, cell: Cell) -> Option<&mut Vec<T>> {
        self.cells.get_mut(&cell)
    }

    /// `piece` comes, after those of its cell.
    pub fn push(&mut self, piece: T) {
        let disc = piece.disc();
        self.reach = self.reach.max(disc.radius);
        self.cells.entry(self.cell(disc.centre)).or_default().push(piece);
    }

    /// Takes out the first piece of `cell` that `pick` picks, if any, the cell's others keeping their order. The reach
    /// stays: a lookup may read further than it needs, never less.
    pub fn take(&mut self, cell: Cell, pick: impl FnMut(&T) -> bool) -> Option<T> {
        let pieces = self.cells.get_mut(&cell)?;
        let piece = pieces.remove(pieces.iter().position(pick)?);
        if pieces.is_empty() {
            self.cells.remove(&cell);
        }
        Some(piece)
    }

    /// Only the pieces `keep` keeps stay, each cell's in their order.
    pub fn retain(&mut self, mut keep: impl FnMut(&T) -> bool) {
        let mut reach = 0.0_f32;
        self.cells.retain(|_, pieces| {
            pieces.retain(|piece| keep(piece));
            for piece in pieces.iter() {
                reach = reach.max(piece.disc().radius);
            }
            !pieces.is_empty()
        });
        self.reach = reach;
    }

    /// The pieces become those of `fresh`, each with its cell ([`DiscGrid::cell`]), sorted by cell, each cell's in
    /// their order; `changed` is told of each cell whose pieces are not what they were.
    pub fn replace(&mut self, fresh: &[(Cell, T)], mut changed: impl FnMut(Cell))
    where
        T: Copy + PartialEq,
    {
        let mut groups = fresh.chunk_by(|a, b| a.0 == b.0).peekable();
        let mut new = false;
        self.cells.retain(|&cell, pieces| {
            // A cell that had none: added below.
            while groups.next_if(|group| group[0].0 < cell).is_some() {
                new = true;
            }
            let Some(group) = groups.next_if(|group| group[0].0 == cell) else {
                changed(cell);
                return false;
            };
            if pieces.len() != group.len() || pieces.iter().zip(group).any(|(a, b)| *a != b.1) {
                pieces.clear();
                pieces.extend(group.iter().map(|&(_, piece)| piece));
                changed(cell);
            }
            true
        });
        if new || groups.next().is_some() {
            for group in fresh.chunk_by(|a, b| a.0 == b.0) {
                let cell = group[0].0;
                if let std::collections::btree_map::Entry::Vacant(vacant) = self.cells.entry(cell) {
                    vacant.insert(group.iter().map(|&(_, piece)| piece).collect());
                    changed(cell);
                }
            }
        }
        self.reach = (fresh.iter()).fold(0.0_f32, |reach, (_, piece)| reach.max(piece.disc().radius));
    }

    /// Whether `f` holds for a piece whose disc may lie within `reach` of `point` (space units): one whose centre lies
    /// in the cells round it, as far as `reach` and the largest radius reach, or, should those be more than the cells
    /// with a piece (a reach wider than the map), any. `f` is asked of no piece after the first it holds for.
    pub fn any_near(&self, point: Vec2, reach: f32, mut f: impl FnMut(&T) -> bool) -> bool {
        if self.cells.is_empty() {
            return false;
        }
        let mut in_it = |pieces: &Vec<T>| pieces.iter().any(&mut f);
        let reach = Vec2::splat(reach + self.reach);
        let ((x0, y0), (x1, y1)) = (self.cell(point - reach), self.cell(point + reach));
        let around = (i64::from(x1) - i64::from(x0) + 1) * (i64::from(y1) - i64::from(y0) + 1);
        if around > self.cells.len() as i64 {
            return self.cells.values().any(in_it);
        }
        (x0..=x1).any(|x| (y0..=y1).any(|y| self.cells.get(&(x, y)).is_some_and(&mut in_it)))
    }
}

impl<T: Piece> IntoIterator for DiscGrid<T> {
    type Item = T;
    type IntoIter = std::iter::Flatten<std::collections::btree_map::IntoValues<Cell, Vec<T>>>;

    /// Every piece, as [`DiscGrid::iter`].
    fn into_iter(self) -> Self::IntoIter {
        self.cells.into_values().flatten()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn disc(x: f32, y: f32, radius: f32) -> Disc {
        Disc {
            centre: Vec2::new(x, y),
            radius,
        }
    }

    #[test]
    fn a_disc_holds_its_edge_and_meets_a_segment_through_it() {
        let d = disc(0.0, 0.0, 10.0);
        assert!(d.covers(Vec2::new(10.0, 0.0)) && !d.covers(Vec2::new(10.01, 0.0)));
        assert!(d.touches(&disc(20.0, 0.0, 10.0)) && !d.touches(&disc(20.1, 0.0, 10.0)));
        assert!(d.meets(Vec2::new(-50.0, 10.0), Vec2::new(50.0, 10.0)));
        assert!(!d.meets(Vec2::new(-50.0, 11.0), Vec2::new(50.0, 11.0)));
        assert!(
            !d.meets(Vec2::new(20.0, 0.0), Vec2::new(40.0, 0.0)),
            "its ends, not the line beyond"
        );
    }

    #[test]
    fn a_grid_finds_what_lies_round_a_point_and_tells_the_cells_that_change() {
        let mut grid = DiscGrid::new(128.0);
        for d in [
            disc(10.0, 10.0, 5.0),
            disc(1000.0, 10.0, 30.0),
            disc(-300.0, -300.0, 5.0),
        ] {
            grid.push(d);
        }
        assert_eq!(grid.reach(), 30.0);
        let finds = |grid: &DiscGrid<Disc>, at: Vec2| grid.any_near(at, 0.0, |d| d.covers(at));
        assert!(finds(&grid, Vec2::new(1029.0, 10.0)) && finds(&grid, Vec2::new(-300.0, -304.0)));
        assert!(!finds(&grid, Vec2::new(500.0, 10.0)));
        assert_eq!(grid.iter().count(), 3);
        let order: Vec<Cell> = grid.iter().map(|d| grid.cell(d.centre)).collect();
        assert!(order.is_sorted(), "cell by cell");

        let fresh: Vec<(Cell, Disc)> = [disc(10.0, 10.0, 5.0), disc(500.0, 500.0, 8.0)]
            .map(|d| (grid.cell(d.centre), d))
            .into_iter()
            .collect();
        let mut changed = Vec::new();
        grid.replace(&fresh, |cell| changed.push(cell));
        changed.sort();
        assert_eq!(changed, [(-3, -3), (3, 3), (7, 0)]);
        assert_eq!(grid.reach(), 8.0);
        let mut again = Vec::new();
        grid.replace(&fresh, |cell| again.push(cell));
        assert!(again.is_empty(), "nothing changed");
        grid.retain(|d| d.radius > 6.0);
        assert_eq!((grid.iter().count(), grid.reach()), (1, 8.0));
        let cell = grid.cell(Vec2::splat(500.0));
        assert_eq!(grid.take(cell, |d| d.radius < 6.0), None, "none it picks");
        assert_eq!(grid.take(cell, |d| d.radius == 8.0), Some(disc(500.0, 500.0, 8.0)));
        assert!(grid.is_empty(), "its cell gone with its last piece");
    }
}
