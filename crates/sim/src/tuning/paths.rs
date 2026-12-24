//! Paths: the path server's budget and costs, what blocks a ground path, and when a chase is planned again (the
//! implementation's `docs/movement.md > 5`; `crate::nav`, `crate::paths`).

use crate::units::{Tick, secs};

tunables! {
    /// The tunables of paths (module docs).
    Paths;

    /// `docs/movement.md > 5.5`: node expansions per tick within which the path server starts jobs. Placeholder (not in
    /// the design): the navigation library's, a bound on a tick's path work.
    path_budget: u32 = 32_000,

    /// `docs/movement.md > 5.5`: from this many requests of one order group on whose goals the group's anchor sees,
    /// they share one Dijkstra field. Placeholder (not in the design): the navigation library's.
    group_field_min: usize = 4,

    /// `docs/movement.md > 5.3`: cost of an orthogonal step. Placeholder (not in the design): with
    /// [`Paths::diagonal_cost`], 1 and √2 in whole numbers.
    step_cost: u32 = 10,

    /// `docs/movement.md > 5.3`: cost of a diagonal step (√2 × [`Paths::step_cost`], in whole numbers).
    diagonal_cost: u32 = 14,

    /// `docs/movement.md > 5.3`: what a step onto a tile costs on top for a unit that fits there by its width but has
    /// no room there to turn by its longest side (`nav::turning_room`): half an orthogonal step. Placeholder (not in
    /// the design): the reason for its value is in that section.
    cramped_cost: u32 = 5,

    /// Whether map resources (crystal patches, supply stations) block ground units. Placeholder: the default is yes
    /// until the design settles it.
    resources_block: bool = true,

    /// Whether a Rugged tile is impassable for a base with RuggedTerrain = false. Placeholder: the default is yes until
    /// the design settles it.
    rugged_impassable: bool = true,

    /// `docs/movement.md > 5.6`: a path to an object is planned again once the object is farther than this from where
    /// it was when the path was planned, grid units. Placeholder (not in the design).
    chase_replan_gu: f32 = 1.0,

    /// or than this share of the unit's distance to it, whichever is more (`docs/movement.md > 5.6`). Placeholder (not
    /// in the design).
    chase_replan_share: f32 = 0.25,

    /// `docs/movement.md > 5.6`: a chase is planned again at most this often, ticks. It doesn't count against the
    /// repath cap. Placeholder (not in the design), a multiple of
    /// [`Movement::stagger`](super::movement::Movement::stagger).
    chase_replan_ticks: Tick = secs(0.5),
}
