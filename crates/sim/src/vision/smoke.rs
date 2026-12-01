//! What blocks sight: the ground fields that do (`FieldDef::blocks_sight`, smoke:
//! `factions/syndicate/units/shadebringer.md > Cover (toggle)`), as the vision last saw them ([`Smoke`]). They are
//! laid clear of a driving layer's centre, and over a parked one's (`crate::patches::lay_point`), so only the parked
//! one, or one driven back into its smoke, is blind in it (`super::sight::stamp`).
//!
//! - **The copy**: phase 5f first takes the patches that block sight from `Sim::patches` ([`Smoke::catch_up`]), their
//!   discs by the cell of a coarse grid their centres lie in ([`CELL`]; the ground fields' store, `DiscGrid`).
//!   Derived from the patches, never hashed or saved.
//! - **Revisions**: each cell has the number of the last catch-up that changed its discs, from a counter that only goes
//!   up, 0 for a cell whose discs never changed. An eye's revision ([`Smoke::revision`]) is the largest among the cells
//!   its sight reaches with the widest disc's radius: it changes whenever a disc it could meet comes or goes, and it is
//!   0 for an eye that never had smoke near it, which blocks nothing ([`super::sight::stamp`]). A game with no smoke
//!   reads no cell at all.
//! - **The haze** (`systems/mechanics/energy_and_effects.md > Ground fields`), for display only: an eye with smoke near
//!   it also marks the tiles under smoke it would see were there no smoke, an eye in smoke too; each player's haze
//!   is the union of their eyes' while there is smoke (`super::PlayerVision::in_haze`). Derived, never hashed or
//!   saved, and no rule reads it.

use glam::Vec2;

use crate::defs::PatchKind;
use crate::field::{Cell, Disc, DiscGrid, Piece};
use crate::patches::Patches;
use crate::units::SU_PER_GU;

/// The side of a cell of the smoke's grid, space units: 4 grid units. A technical number: it changes how many cells
/// an eye reads and how often a change near it stamps it again, never what it sees.
pub(super) const CELL: f32 = 4.0 * SU_PER_GU;

/// The discs that block sight, by cell, and each cell's revision (module docs).
#[derive(Clone, Debug)]
pub(super) struct Smoke {
    /// Cells across and down the map, the revisions' grid: a cell off the map has the revision of the edge's.
    columns: u32,
    rows: u32,
    /// The discs, in cells of [`CELL`], each cell's in the patches' order.
    discs: DiscGrid<Disc>,
    /// Each cell's revision, row-major.
    revisions: Vec<u32>,
    /// The latest revision given out; 0 while the vision never saw smoke.
    latest: u32,
    /// Scratch for a catch-up: the new discs, with their cells.
    scratch: Vec<(Cell, Disc)>,
}

impl Smoke {
    /// No smoke, on a map of `width` × `height` tiles.
    pub(super) fn new(width: u32, height: u32) -> Self {
        let cells = |tiles: u32| (tiles as f32 * SU_PER_GU / CELL).ceil().max(1.0) as u32;
        let (columns, rows) = (cells(width), cells(height));
        Self {
            columns,
            rows,
            discs: DiscGrid::new(CELL),
            revisions: vec![0; (columns * rows) as usize],
            latest: 0,
            scratch: Vec::new(),
        }
    }

    /// The cell of the revisions' grid `point` lies in, clamped to the map.
    fn cell(&self, point: Vec2) -> (u32, u32) {
        let at = |v: f32, len: u32| ((v / CELL).floor().max(0.0) as u32).min(len - 1);
        (at(point.x, self.columns), at(point.y, self.rows))
    }

    /// The cells of the revisions' grid within `reach` (and the widest disc's radius) of `at`: columns and rows,
    /// inclusive.
    fn around(&self, at: Vec2, reach: f32) -> ((u32, u32), (u32, u32)) {
        let reach = Vec2::splat(reach + self.discs.reach());
        (self.cell(at - reach), self.cell(at + reach))
    }

    /// Phase 5f, first: takes the patches of every kind that blocks sight from `patches`, and gives each cell whose
    /// discs changed a new revision. Nothing to do while neither has any.
    pub(super) fn catch_up(&mut self, patches: &Patches) {
        let kinds = PatchKind::ALL.map(|kind| kind.def().blocks_sight && patches.count(kind) > 0);
        if self.discs.is_empty() && !kinds.contains(&true) {
            return;
        }
        let mut fresh = std::mem::take(&mut self.scratch);
        fresh.clear();
        for patch in patches.iter().filter(|patch| kinds[patch.kind.index()]) {
            let disc = patch.disc();
            fresh.push((self.discs.cell(disc.centre), disc));
        }
        fresh.sort_by_key(|&(cell, _)| cell);
        let revision = self.latest.wrapping_add(1).max(1);
        let (columns, rows, revisions) = (self.columns, self.rows, &mut self.revisions);
        let mut changed = false;
        self.discs.replace(&fresh, |(x, y)| {
            let at = |v: i32, len: u32| v.clamp(0, len as i32 - 1) as u32;
            revisions[(at(y, rows) * columns + at(x, columns)) as usize] = revision;
            changed = true;
        });
        if changed {
            self.latest = revision;
        }
        self.scratch = fresh;
    }

    /// Whether any smoke has been laid yet: before, every [`Smoke::revision`] is 0.
    #[inline]
    pub(super) fn ever(&self) -> bool {
        self.latest != 0
    }

    /// The revision of the smoke an eye at `at` whose sight reaches `reach` (space units) could meet (module docs): 0
    /// while there never was any near it.
    pub(super) fn revision(&self, at: Vec2, reach: f32) -> u32 {
        if self.latest == 0 {
            return 0;
        }
        let ((x0, y0), (x1, y1)) = self.around(at, reach);
        let mut revision = 0;
        for y in y0..=y1 {
            let row = (y * self.columns) as usize;
            for &r in &self.revisions[row + x0 as usize..=row + x1 as usize] {
                revision = revision.max(r);
            }
        }
        revision
    }

    /// The discs an eye at `at` whose sight reaches `reach` (space units) could meet, into `out` (cleared first).
    pub(super) fn near(&self, at: Vec2, reach: f32, out: &mut Vec<Disc>) {
        out.clear();
        self.discs.any_near(at, reach, |d| {
            if d.centre.distance(at) <= reach + d.radius {
                out.push(*d);
            }
            false
        });
    }

    /// Whether there is no smoke now.
    #[inline]
    pub(super) fn is_empty(&self) -> bool {
        self.discs.is_empty()
    }

    /// Whether `point` is in smoke: in a disc, or on its edge.
    pub(super) fn covers(&self, point: Vec2) -> bool {
        self.discs.any_near(point, 0.0, |d| d.covers(point))
    }
}
