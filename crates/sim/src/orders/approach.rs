//! Where a unit whose turret's arc is less than a full turn goes to fire, and how it faces there
//! (`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4): the soonest it can stand with its target
//! in Range and beyond MinRange, measured from its centre to the target's shape
//! (`systems/combat.md > Range Measurement`), with part of the target within its arc
//! (`systems/units.md > TurretAttributes`), the end heading part of the plan. [`plan`] gives it; where there is none,
//! the caller falls back on a spot
//! (`systems/controls/command_behaviors.md > AttackingObject > Can't aim from where it stands`).
//!
//! A plan is the sooner of two kinds of candidate, its cost the time until the unit can fire, ticks:
//! - **Turning where it stands**, its target in Range and beyond MinRange from there: the turn at its TurnRate
//!   (`movement::turn_rate`) from its facing to the nearest heading with part of the target in its arc
//!   ([`turret::turn_into_arc`]; none if part of it is already). A base that can't turn in place
//!   (`UnitBaseDef::can_turn_in_place`) has this candidate only if it needs no turn.
//! - **Driving to a tile of the Range band**: a tile it can stand on, reachable from its own, within its leash
//!   ([`Leash`]), from whose centre (`NavGrid::center`) the target is in Range and beyond MinRange: the drive, then
//!   the turn there from the heading it arrives with (its last step's direction) to the nearest with part of the
//!   target in its arc, at its TurnRate. The drive is the path's length over its MaxSpeed and the turn from its facing
//!   to its first step's direction: at its TurnRate, or for a base that can't turn in place at the rate it turns at
//!   as it drives ([`turn_rate_driving`]). For a base that can't turn in place, only the tiles it arrives at with part
//!   of the target in its arc already count.
//!
//! One search finds both: Dijkstra from the unit's tile over the grid it plans on (`World::plan_grid`), 8-connected, a
//! diagonal step only past two free orthogonal ones, at the path step costs (`tuning::paths::Paths`), as `nav::Search`
//! searches, a first step costing its start turn besides, as the path the unit would drive in that time (to the nearest
//! whole unit): of two band tiles the same path away, the one ahead is the sooner. Each tile it expands is a candidate
//! if it is on the band. It stops once the cheapest tile left to expand takes longer to drive to than the best
//! candidate takes in all: no tile beyond can beat it. It reaches no tile farther to drive to than its caller's bound,
//! the most it will pay (as `nav::Search::astar_within`), so a band out of reach costs the tiles within the bound, not
//! the map. Ties: turning where it stands first, then the lower tile index. No candidate within the bound: `None`.
//!
//! Its cost: the tiles it expands, each up to eight neighbour checks, a tile of the band also a range and an arc
//! check. Expanding stops at the first band tile's drive plus its turn, or at the bound, so a unit some way off the
//! band expands about the tiles within that drive of it. Measured (the tests' `the_planner_s_cost`, on an open map 100
//! tiles square): a Lancer 10, 20 and 40 tiles from its target expands about 110, 740 and 3,700 tiles, and 1,100, 2,200
//! and 6,400 behind a wall 21 tiles long 2 tiles before it; a Laser Battery and a Hand of Heaven fewer (40 tiles off:
//! 3,000 and 2,000, behind the wall 5,400 and 3,900); with its band beyond a bound of 20 tiles' drive, any of them
//! 1,120, the tiles within it.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use glam::Vec2;

use super::aim::Leash;
use super::world::Unit;
use crate::combat::{reaches, turret};
use crate::defs::{AttackAttrs, MovementAttrs, ObjectKind, TurretAttrs};
use crate::elevation::Elevation;
use crate::map::Map;
use crate::math;
use crate::movement;
use crate::nav::{NEIGHBOURS, NavGrid};
use crate::ruleset::rules;
use crate::shape::Shape;
use crate::units::{SU_PER_GU, TilePos};

/// The unit that plans, as [`plan`] reads it: its type, where it stands and faces, and how it moves.
#[derive(Copy, Clone, Debug)]
pub(super) struct Base {
    pub(super) kind: ObjectKind,
    pub(super) pos: Vec2,
    /// Its hull's facing, radians.
    pub(super) facing: f32,
    /// Its movement numbers with its Augmentations' ([`Unit::movement`]).
    pub(super) moves_by: MovementAttrs,
}

impl Base {
    /// `unit` where it stands; `None` for one without movement numbers.
    pub(super) fn of(unit: &Unit) -> Option<Self> {
        Some(Self {
            kind: unit.kind,
            pos: unit.pos,
            facing: unit.facing,
            moves_by: *unit.movement()?,
        })
    }
}

/// What the unit aims at, as [`plan`] reads it: its shape (an Attack Ground's location: `Shape::point`) and the
/// elevation it stands at.
#[derive(Copy, Clone, Debug)]
pub(super) struct Target {
    pub(super) shape: Shape,
    pub(super) elevation: Elevation,
}

/// A way to a firing position ([`plan`]).
#[derive(Copy, Clone, Debug, PartialEq)]
pub(super) struct Plan {
    /// Where it fires from: `None` where it stands, turning in place; else the centre of the tile it drives to.
    pub(super) to: Option<Vec2>,
    /// The heading it fires from, radians: part of the target is in its arc there.
    pub(super) heading: f32,
    /// The turn it makes to that heading, radians, signed: from its facing where it stands, or from the heading it
    /// arrives with.
    pub(super) turn: f32,
    /// The time until it can fire, ticks: the drive's and the turn's.
    pub(super) ticks: f32,
}

/// The way of the unit `base` to a firing position on `target` (module docs), attacking with `attack` from a turret
/// of `turret`, within `leash`, over `grid`, the grid it plans on, its elevations from `map`, driving at most `within`
/// ticks, the most its caller will pay; `None` if it has none within that.
#[expect(
    clippy::too_many_arguments,
    reason = "the unit, its weapon, its target, the ground and the bounds it plans within"
)]
pub(super) fn plan(
    base: &Base,
    attack: &AttackAttrs,
    turret: &TurretAttrs,
    target: &Target,
    map: &Map,
    grid: &NavGrid,
    leash: Leash,
    within: f32,
) -> Option<Plan> {
    search(base, attack, turret, target, map, grid, leash, within).0
}

/// A firing position found: its plan, and its tile's index (`None` where the unit stands), which breaks ties.
#[derive(Copy, Clone)]
struct Candidate {
    plan: Plan,
    tile: Option<u32>,
}

impl Candidate {
    /// Whether it beats `other`: sooner; as soon, where the unit stands, else the lower tile index.
    fn beats(&self, other: &Candidate) -> bool {
        self.plan.ticks < other.plan.ticks || (self.plan.ticks == other.plan.ticks && self.tile < other.tile)
    }
}

/// A tile's state in the search: not reached yet, reached, expanded.
const UNSEEN: u8 = 0;
const OPEN: u8 = 1;
const CLOSED: u8 = 2;

/// [`plan`], and how many tiles its search expanded.
#[expect(
    clippy::too_many_arguments,
    reason = "the unit, its weapon, its target, the ground and the bounds it plans within"
)]
fn search(
    base: &Base,
    attack: &AttackAttrs,
    turret: &TurretAttrs,
    target: &Target,
    map: &Map,
    grid: &NavGrid,
    leash: Leash,
    within: f32,
) -> (Option<Plan>, u32) {
    let Some(unit) = base.kind.def().unit.as_ref() else {
        return (None, 0);
    };
    let rate = movement::turn_rate(&base.moves_by);
    let turns_in_place = unit.base_def().can_turn_in_place && rate > 0.0;
    // The time a turn takes, ticks; `None` for a turn it can't make.
    let turning = |turn: f32| {
        if turn == 0.0 {
            Some(0.0)
        } else {
            turns_in_place.then(|| turn.abs() / rate)
        }
    };
    let in_range = |at: Vec2, heading: f32| {
        let attacker = Shape::silhouette(base.kind, at, heading);
        reaches(
            attack,
            &attacker,
            Elevation::of(map, base.kind, at),
            &target.shape,
            target.elevation,
        )
    };
    // The firing position at `at`, arriving facing `heading`, after a drive of `drive` ticks.
    let candidate = |at: Vec2, heading: f32, drive: f32, tile: Option<u32>| {
        let turn = turret::turn_into_arc(turret, heading, at, &target.shape);
        turning(turn).map(|turning| Candidate {
            plan: Plan {
                to: tile.map(|_| at),
                heading: math::wrap_angle(heading + turn),
                turn,
                ticks: drive + turning,
            },
            tile,
        })
    };
    let mut best = in_range(base.pos, base.facing)
        .then(|| candidate(base.pos, base.facing, 0.0, None))
        .flatten();

    let speed = base.moves_by.max_speed();
    let start = grid.tile_of(base.pos);
    let Some(start_index) = grid.index(start).filter(|_| !grid.is_blocked(start) && speed > 0.0) else {
        return (best.map(|best| best.plan), 0);
    };
    let (step, diagonal) = (rules().tuning.paths.step_cost, rules().tuning.paths.diagonal_cost);
    // Ticks per unit of path cost: an orthogonal step crosses a tile.
    let per_cost = SU_PER_GU / (step as f32 * speed);
    // The turn from its facing to a first step's direction, as path cost: what it would drive in that time.
    let start_rate = if turns_in_place {
        rate
    } else {
        turn_rate_driving(&base.moves_by)
    };
    let start_turn = |dx: i32, dy: i32| {
        let turn = math::wrap_angle(math::vector_angle(Vec2::new(dx as f32, dy as f32)) - base.facing).abs();
        if start_rate > 0.0 {
            (turn / start_rate / per_cost).round() as u32
        } else {
            0
        }
    };
    let tiles = (grid.width() * grid.height()) as usize;
    let (mut state, mut cost, mut parent) = (vec![UNSEEN; tiles], vec![0_u32; tiles], vec![0_u32; tiles]);
    let mut heap = BinaryHeap::new();
    state[start_index as usize] = OPEN;
    heap.push(Reverse((0_u32, start_index)));
    let mut expanded = 0;
    while let Some(Reverse((g, index))) = heap.pop() {
        let i = index as usize;
        // A stale entry: the tile was expanded already, or reached again at a lower cost.
        if state[i] == CLOSED || g != cost[i] {
            continue;
        }
        let drive = g as f32 * per_cost;
        if best.is_some_and(|best| drive > best.plan.ticks) {
            break;
        }
        state[i] = CLOSED;
        expanded += 1;
        let tile = grid.tile(index);
        if index != start_index {
            let at = grid.center(tile);
            let arrival = math::vector_angle(at - grid.center(grid.tile(parent[i])));
            if leash.allows(at) && in_range(at, arrival) {
                let found = candidate(at, arrival, drive, Some(index));
                if let Some(found) = found.filter(|found| best.is_none_or(|best| found.beats(&best))) {
                    best = Some(found);
                }
            }
        }
        let mut free = [false; 4];
        for (n, &(dx, dy, orthogonal)) in NEIGHBOURS.iter().enumerate() {
            let next = TilePos::new(tile.x + dx, tile.y + dy);
            let Some(j) = grid.index(next).filter(|_| !grid.is_blocked(next)) else {
                continue;
            };
            let step_cost = if n < 4 {
                free[n] = true;
                step
            } else if free[orthogonal[0]] && free[orthogonal[1]] {
                diagonal
            } else {
                // No corner cutting, as `nav::Search`.
                continue;
            };
            let first_turn = if index == start_index { start_turn(dx, dy) } else { 0 };
            let (j, next_g) = (j as usize, g + step_cost + first_turn);
            // Past the bound: never reached, so a band out of reach costs the tiles within it, not the map.
            if next_g as f32 * per_cost > within || state[j] == CLOSED || (state[j] == OPEN && next_g >= cost[j]) {
                continue;
            }
            (state[j], cost[j], parent[j]) = (OPEN, next_g, index);
            heap.push(Reverse((next_g, j as u32)));
        }
    }
    (best.map(|best| best.plan), expanded)
}

/// The rate a base that can't turn in place turns at as it drives, radians a tick: its MaxSpeed over its
/// MinimumTurnRadius (`systems/units.md > FixedTurnRadiusMovement`), a Glider's over the radius it turns on at that
/// speed (`systems/units.md > GliderMovement`, as `movement::glider` turns it); 0 for any other.
fn turn_rate_driving(movement: &MovementAttrs) -> f32 {
    match *movement {
        MovementAttrs::FixedTurnRadius {
            minimum_turn_radius,
            forward_max_speed,
            ..
        } => forward_max_speed / minimum_turn_radius,
        MovementAttrs::Glider {
            max_speed,
            max_centripetal_acceleration,
            ..
        } => max_centripetal_acceleration / max_speed,
        _ => 0.0,
    }
}

#[cfg(test)]
mod tests;
