//! What blocks sight: the ground fields that do (`FieldDef::blocks_sight`, smoke:
//! `factions/syndicate/units/shadebringer.md > Cover (toggle)`), as the vision last saw them ([`Smoke`]). They are
//! laid clear of a driving layer's centre, and over a parked one's (`crate::patches::lay_point`), so only the parked
//! one, or one driven back into its smoke, is blind in it (`super::sight::stamp`).
//!
//! - **The copy**: phase 5f first takes the patches that block sight from `Sim::patches` ([`Smoke::catch_up`]), by the
//!   cell of a coarse grid their centres lie in ([`CELL`]). Derived from the patches, never hashed or saved.
//! - **Revisions**: each cell has the number of the last catch-up that changed its discs, from a counter that only goes
//!   up, 0 for a cell whose discs never changed. An eye's revision ([`Smoke::revision`]) is the largest among the cells
//!   its sight reaches with the widest disc's radius: it changes whenever a disc it could meet comes or goes, and it is
//!   0 for an eye that never had smoke near it, which blocks nothing ([`super::sight::stamp`]). A game with no smoke
//!   reads no cell at all.

use glam::Vec2;

use crate::defs::PatchKind;
use crate::patches::Patches;
use crate::units::SU_PER_GU;

/// The side of a cell of the smoke's grid, space units: 4 grid units. A technical number: it changes how many cells
/// an eye reads and how often a change near it stamps it again, never what it sees.
pub(super) const CELL: f32 = 4.0 * SU_PER_GU;

/// One disc that blocks sight: a patch's centre and radius, space units.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(super) struct Disc {
    pub(super) centre: Vec2,
    pub(super) radius: f32,
}

impl Disc {
    /// Whether `point` is in it, on its edge too, as a patch covers a point (`Patch::covers`).
    #[inline]
    pub(super) fn covers(&self, point: Vec2) -> bool {
        point.distance_squared(self.centre) <= self.radius * self.radius
    }

    /// Whether the segment from `from` to `to` meets it, its ends included.
    #[inline]
    pub(super) fn meets(&self, from: Vec2, to: Vec2) -> bool {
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

/// The discs that block sight, by cell, and each cell's revision (module docs).
#[derive(Clone, Debug)]
pub(super) struct Smoke {
    /// Cells across and down.
    columns: u32,
    rows: u32,
    /// Each cell's discs, row-major, in the patches' order.
    discs: Vec<Vec<Disc>>,
    /// Each cell's revision, row-major.
    revisions: Vec<u32>,
    /// The cells with a disc, ascending.
    occupied: Vec<u32>,
    /// The latest revision given out; 0 while the vision never saw smoke.
    latest: u32,
    /// The widest disc's radius, space units, 0 with none: how far round its sight an eye reads.
    reach: f32,
    /// Scratch for a catch-up: the new discs, with their cells.
    scratch: Vec<(u32, Disc)>,
}

impl Smoke {
    /// No smoke, on a map of `width` × `height` tiles.
    pub(super) fn new(width: u32, height: u32) -> Self {
        let cells = |tiles: u32| (tiles as f32 * SU_PER_GU / CELL).ceil().max(1.0) as u32;
        let (columns, rows) = (cells(width), cells(height));
        let n = (columns * rows) as usize;
        Self {
            columns,
            rows,
            discs: vec![Vec::new(); n],
            revisions: vec![0; n],
            occupied: Vec::new(),
            latest: 0,
            reach: 0.0,
            scratch: Vec::new(),
        }
    }

    /// The cell `point` lies in, clamped to the grid.
    fn cell(&self, point: Vec2) -> (u32, u32) {
        let at = |v: f32, len: u32| ((v / CELL).floor().max(0.0) as u32).min(len - 1);
        (at(point.x, self.columns), at(point.y, self.rows))
    }

    /// The cells within `reach` (and the widest disc's radius) of `at`: columns and rows, inclusive.
    fn around(&self, at: Vec2, reach: f32) -> ((u32, u32), (u32, u32)) {
        let reach = Vec2::splat(reach + self.reach);
        (self.cell(at - reach), self.cell(at + reach))
    }

    /// Phase 5f, first: takes the patches of every kind that blocks sight from `patches`, and gives each cell whose
    /// discs changed a new revision. Nothing to do while neither has any.
    pub(super) fn catch_up(&mut self, patches: &Patches) {
        let kinds = PatchKind::ALL.map(|kind| kind.def().blocks_sight && patches.count(kind) > 0);
        if self.occupied.is_empty() && !kinds.contains(&true) {
            return;
        }
        let mut fresh = std::mem::take(&mut self.scratch);
        fresh.clear();
        let mut reach = 0.0_f32;
        for patch in patches.iter().filter(|patch| kinds[patch.kind.index()]) {
            let (x, y) = self.cell(patch.centre);
            reach = reach.max(patch.radius);
            let disc = Disc {
                centre: patch.centre,
                radius: patch.radius,
            };
            fresh.push((y * self.columns + x, disc));
        }
        fresh.sort_by_key(|&(cell, _)| cell);
        let revision = self.latest.wrapping_add(1).max(1);
        let mut changed = false;
        let mut occupied = Vec::with_capacity(self.occupied.len());
        let mut old = std::mem::take(&mut self.occupied).into_iter().peekable();
        for group in fresh.chunk_by(|a, b| a.0 == b.0) {
            let cell = group[0].0;
            // The cells that had discs and have none now.
            while let Some(gone) = old.next_if(|&c| c < cell) {
                self.discs[gone as usize].clear();
                self.revisions[gone as usize] = revision;
                changed = true;
            }
            old.next_if_eq(&cell);
            let discs = &mut self.discs[cell as usize];
            if discs.len() != group.len() || discs.iter().zip(group).any(|(a, b)| *a != b.1) {
                discs.clear();
                discs.extend(group.iter().map(|&(_, disc)| disc));
                self.revisions[cell as usize] = revision;
                changed = true;
            }
            occupied.push(cell);
        }
        for gone in old {
            self.discs[gone as usize].clear();
            self.revisions[gone as usize] = revision;
            changed = true;
        }
        if changed {
            self.latest = revision;
        }
        self.occupied = occupied;
        // A narrower widest disc reads fewer cells, which only ever drops cells with no disc that reaches.
        self.reach = reach;
        self.scratch = fresh;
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
        if self.occupied.is_empty() {
            return;
        }
        let ((x0, y0), (x1, y1)) = self.around(at, reach);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let discs = &self.discs[(y * self.columns + x) as usize];
                out.extend(discs.iter().filter(|d| d.centre.distance(at) <= reach + d.radius));
            }
        }
    }

    /// Whether `point` is in smoke: in a disc, or on its edge.
    pub(super) fn covers(&self, point: Vec2) -> bool {
        if self.occupied.is_empty() {
            return false;
        }
        let ((x0, y0), (x1, y1)) = self.around(point, 0.0);
        (y0..=y1).any(|y| {
            (x0..=x1).any(|x| {
                self.discs[(y * self.columns + x) as usize]
                    .iter()
                    .any(|d| d.covers(point))
            })
        })
    }
}
