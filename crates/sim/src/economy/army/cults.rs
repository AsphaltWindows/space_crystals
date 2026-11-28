//! The Cults' Unit Control (as the Director amended it; `factions/cults/overview.md > CultsResources > Unit Control`):
//! what the HUD shows, `factions/cults/structures/recruitment_hall.md > Cults Unit Control HUD Display`'s, from
//! `crate::recruitment`'s figures.
//!
//! - **Available**: the sum of the player's completed Halls' capacities, each rounded down: two Halls of 33 tiles each
//!   provide 12 (6 + 6). A Hall under construction claims nothing, so it provides nothing, and a destroyed one's
//!   capacity leaves the sum in the tick it is gone.
//! - **Used**: the usage of the player's Halls, the entries of every unit's lineage that name them and their Recruits
//!   in production, plus the player's orphaned points: the entries of their units whose Hall is gone and the points of
//!   their Cults units' costs that no lineage entry stands for, the whole cost of one without a lineage. The units held
//!   off the map count as those on it.
//!
//! It is for display only: no production waits for it.

use super::{ArmyCap, ArmyResource};
use crate::ids::PlayerId;
use crate::map::Map;
use crate::object::Object;
use crate::recruitment::{self, Capacity, Claims, Lineages};

/// `player`'s Unit Control among `objects`, which are every object of the game, the units held off the map included,
/// on `map` (module docs).
pub(super) fn cap<'a>(objects: impl IntoIterator<Item = &'a Object>, map: &Map, player: PlayerId) -> ArmyCap {
    let objects: Vec<&Object> = objects.into_iter().collect();
    let claims = Claims::of(objects.iter().copied(), map);
    let lineages = Lineages::of(objects.iter().copied());
    let (mut used, mut available) = (lineages.orphaned(player), 0u32);
    let halls = (objects.iter())
        .filter(|o| o.owner == Some(player))
        .filter_map(|o| Some((o.id, recruitment::def_of(o.kind)?)));
    for (hall, def) in halls {
        used = used.saturating_add(lineages.usage(hall));
        available = available.saturating_add(Capacity::of(def, claims.tiles(hall)).floor());
    }
    ArmyCap {
        resource: ArmyResource::CultsUnitControl,
        used,
        available,
    }
}
