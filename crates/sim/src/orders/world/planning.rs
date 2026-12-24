//! What the behaviours read of path planning (`systems/controls/behaviors.md > PathKnowledge`): the version of
//! what a unit's owner knows, and the path a chase would get, for AttackMove's reach rule (`orders::reach`) and a
//! halted chaser's set-off (`orders::engage::close_in`).

use glam::Vec2;

use crate::ids::PlayerId;
use crate::nav::{self, NavGrid, Search};
use crate::paths::knowledge::PathKnowledge;

use super::{Unit, View, World};
use crate::ruleset::rules;

impl<'a> World<'a> {
    /// The snapshot with the versions of what each player knows of the obstacles, as the last tick left them
    /// (`PlayerKnowledge::version`), and the sim's `nav_version` for the units without an owner. Without this, every
    /// version is 0.
    pub(crate) fn with_knowledge(mut self, knowledge: &'a PathKnowledge, nav_version: u32) -> Self {
        self.knowledge = Some(knowledge);
        self.nav_version = nav_version;
        self
    }

    /// The version of the obstacle knowledge the units of `owner` plan on (`paths::serve`): a path planned at
    /// another version may differ.
    pub(crate) fn knowledge_version(&self, owner: Option<PlayerId>) -> u32 {
        owner
            .zip(self.knowledge)
            .and_then(|(player, knowledge)| knowledge.version(player))
            .unwrap_or(self.nav_version)
    }

    /// The grid `unit` plans its moves on where it stands (`paths::NavState::plan_grid`: what its owner knows
    /// of the obstacles); `None` for a unit that walks on no grid (an air unit).
    pub(crate) fn plan_grid(&self, unit: &Unit) -> Option<&NavGrid> {
        let def = unit.kind.def();
        let (unit_def, silhouette) = def.unit.as_ref().zip(def.silhouette())?;
        let class = unit_def.nav_class()?;
        let (_, grid) = (self.nav).plan_grid(unit.owner, class, nav::size_class(silhouette), unit.pos)?;
        Some(grid)
    }

    /// Whether the path `unit` would plan after `target` ([`World::chase_path`]) is one straight leg: its box goes
    /// straight from where it stands to the point by the target it makes for (`nav::reachable_point_from`), on the
    /// grid of what its owner knows, so the path's smoothing keeps no waypoint between them (`nav::smooth`). Always for
    /// a unit that walks on no grid; never where no grid holds it. No search.
    pub(crate) fn straight_chase(&self, unit: &Unit, target: &View) -> bool {
        let def = unit.kind.def();
        let Some((unit_def, silhouette)) = def.unit.as_ref().zip(def.silhouette()) else {
            return false;
        };
        let Some(class) = unit_def.nav_class() else {
            return true;
        };
        let half = silhouette / 2.0;
        let Some((_, grid)) = (self.nav).plan_grid(unit.owner, class, nav::size_class(silhouette), unit.pos) else {
            return false;
        };
        let aim = target.shape.nearest_point(unit.pos);
        let goal = nav::start_component(grid, unit.pos)
            .and_then(|component| nav::reachable_point_from(grid, component, half, target.pos, unit.pos, aim))
            .unwrap_or(target.pos);
        nav::los(grid, half, unit.pos, goal)
    }

    /// The path `unit` plans when it goes after `target` (`MoveGoal::Object`, as phase 5c serves it,
    /// `paths::serve`): on the grid of what its owner knows, from where it stands to the point by the target it makes
    /// for (`nav::reachable_point_from`); straight for a unit that walks on no grid (an air unit).
    /// - `Err()` if no path starts where the unit stands (a tile its grid blocks: the exit doorway of the building
    ///   that released it).
    /// - `Ok(None)` if the path is longer than `max_tiles` orthogonal steps: the search gives up there
    ///   (`nav::find_path_within`), so its cost is bounded by `max_tiles` and not by the map.
    ///
    /// One search on `search`, outside phase 5c's budget.
    pub(crate) fn chase_path(
        &self,
        unit: &Unit,
        target: &View,
        max_tiles: u32,
        search: &mut Search,
    ) -> Result<Option<Vec<Vec2>>, ()> {
        let def = unit.kind.def();
        let (unit_def, silhouette) = def.unit.as_ref().zip(def.silhouette()).ok_or(())?;
        let Some(class) = unit_def.nav_class() else {
            return Ok(Some(vec![unit.pos, target.pos]));
        };
        let half = silhouette / 2.0;
        let (_, grid) = self
            .nav
            .plan_grid(unit.owner, class, nav::size_class(silhouette), unit.pos)
            .ok_or(())?;
        let aim = target.shape.nearest_point(unit.pos);
        let goal = nav::start_component(grid, unit.pos)
            .and_then(|component| nav::reachable_point_from(grid, component, half, target.pos, unit.pos, aim))
            .unwrap_or(target.pos);
        let max_cost = max_tiles.saturating_mul(rules().tuning.paths.step_cost);
        nav::find_path_within(grid, search, half, unit.pos, goal, max_cost)
            .map(|path| path.map(|path| path.waypoints))
            .map_err(|_| ())
    }
}
