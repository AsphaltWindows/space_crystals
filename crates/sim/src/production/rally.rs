//! Rally points — `factions/gdo/structures/barracks.md > RallyPoint behavior`,
//! `systems/controls/interface.md > Production Building Default Right-Click`,
//! `systems/controls/interface.md > Rally points on enemy objects`.
//!
//! - **The new unit's order**: `Sim::rally_order` gives it the unit's default order
//!   (`orders::resolution`) on the target as its owner knows it. With no rally point the
//!   unit spawns with no command.
//! - **On an object** ([`follow`], at the end of each tick): an enemy unit leaving its owner's sight resets the rally
//!   point (no rally point); a structure (or a resource) stays the rally out of sight, at its last-known position,
//!   until its owner sees its place without it.
//! - **On an unfinished building**: a producing or releasing building takes its rally point already under construction
//!   or transformation, and keeps it.
//! - **A vehicle building's default**: a building whose type says so (`ProductionDef::default_rally`: the Junkyard's,
//!   the Factory's) starts with a rally point straight out of its exit side, its site from its placement on; an
//!   ordinary rally point, which the rally commands move or clear.
//! - **A Tunnel's** (`factions/syndicate/tunnel_menus.md > Tunnel ObjectInterfaceState`, Rally point): a Tunnel
//!   produces nothing, so it holds its rally point on its `TunnelState`, not a `Production`; [`Object::rally`] reads a
//!   building's wherever it is held. The units it ejects take it as they come out (`Sim::eject_next`).

use std::collections::BTreeMap;

use glam::Vec2;
use serde::{Deserialize, Serialize};

use super::exit::Doorway;
use crate::defs::ObjectKind;
use crate::hash::{StateHash, StateHasher};
use crate::ids::{ObjectId, PlayerId};
use crate::map::Map;
use crate::object::Object;
use crate::units::gu;
use crate::vision::Vision;

/// `BarracksInstanceState > RallyPoint: Coordinates | ObjectInstance` (`None` is no `Rally` at all).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Rally {
    /// A ground point, space units.
    Point(Vec2),
    /// An object, and where its owner last saw it: where the rally shows, a remembered structure's last-known
    /// position.
    Object { id: ObjectId, at: Vec2 },
}

impl Rally {
    /// The ground point the rally shows at: the point, or where the object was last seen.
    pub fn point(&self) -> Vec2 {
        match *self {
            Rally::Point(p) | Rally::Object { at: p, .. } => p,
        }
    }
}

/// Whether a building of `kind` has a RallyPoint (`factions/gdo/structures/barracks.md > BarracksInstanceState`): one
/// that produces or releases units, by its type's `ProductionDef`, but not a research structure, whose staff walk
/// straight out of its exit side (`factions/cults/structures/temple.md > Placeholder stats`: its panel has no Set Rally
/// Point); and a Tunnel, for the units it ejects (`factions/syndicate/tunnel_menus.md > Tunnel ObjectInterfaceState`,
/// Rally point). It has one from the start of its construction or transformation (`systems/controls/selection.md >
/// SelectionGroup`), so the gate takes its `SetRally` then too
/// (`Sim::check_production`), and the interface offers it, but a Tunnel's ([`takes_rally_unfinished`]). A building that
/// never produces nor releases units has none, unfinished or not: a Storage, and the Garrison, which lets its units out
/// but has no rally point (`factions/cults/structures/garrison.md > Placeholder stats > Panel`).
pub fn takes_rally(kind: ObjectKind) -> bool {
    (kind.def().structure.as_ref())
        .is_some_and(|s| (s.production.is_some() && s.research.is_none()) || s.tunnel.is_some())
}

/// Whether an unfinished building of `kind` (a site, or transforming) takes a rally point: one that [`takes_rally`],
/// but a Tunnel, whose site takes no command but Cancel
/// (`factions/syndicate/units/agent.md > While the Tunnel is under construction`), the gate refusing it as its Enter,
/// Eject and Expand (`Sim::check_production`).
pub fn takes_rally_unfinished(kind: ObjectKind) -> bool {
    takes_rally(kind) && kind.def().structure.as_ref().is_some_and(|s| s.tunnel.is_none())
}

impl Object {
    /// The building's RallyPoint, wherever it is held: a Tunnel's on its `TunnelState`, any other's on its
    /// `Production` (module docs).
    pub fn rally(&self) -> Option<Rally> {
        match &self.tunnel {
            Some(tunnel) => tunnel.rally,
            None => self.production.as_ref().and_then(|production| production.rally),
        }
    }

    /// Where [`Object::rally`] is held, to change it; `None` for an object that holds none (an unfinished producer
    /// holds one only once it is given one: `Sim`'s `set_rally`).
    pub(crate) fn rally_mut(&mut self) -> Option<&mut Option<Rally>> {
        match &mut self.tunnel {
            Some(tunnel) => Some(&mut tunnel.rally),
            None => self.production.as_mut().map(|production| &mut production.rally),
        }
    }
}

/// Drops `rally` if it is on an object that is gone (`factions/gdo/structures/barracks.md > RallyPoint behavior`).
pub(crate) fn forget(rally: &mut Option<Rally>, is_gone: impl Fn(ObjectId) -> bool) {
    if let Some(Rally::Object { id, .. }) = *rally
        && is_gone(id)
    {
        *rally = None;
    }
}

/// The RallyPoint `building` starts with as it comes into the game (`Sim::new_object`), a site from the start of its
/// construction: `core/entities.md > Entrance and exit > Exit Doorway` point 7, a vehicle building starts with a
/// RallyPoint outside its exit side (placeholder distance), set at placement so that it exists during construction. Its
/// type's `ProductionDef::default_rally` grid units out of the middle of its exit side, as its placement turns and
/// flips that side ([`Door::spot`](super::Door::spot)); `None` for a type without one. It is an ordinary rally point:
/// the rally commands move it or clear it, as for any other.
///
/// Placeholder (not in the design: a spot off the map, or on ground a vehicle can't stand on): the point of the map
/// nearest to it (`Map::clamp_point`), so that it is one the gate would take (`Sim::check_production`: a rally point
/// off the map is refused), and kept on any ground, as a rally point set by hand may be.
pub fn default_rally(map: &Map, building: &Object) -> Option<Rally> {
    let out = building.def().structure.as_ref()?.production.as_ref()?.default_rally?;
    let door = Doorway::of(building)?.doors().next()?;
    Some(Rally::Point(map.clamp_point(door.spot(gu(out as f32)))))
}

/// Whether `target` is an enemy of `player`: another player's object (no teams yet, so no allies; neutral objects
/// are nobody's enemy).
pub fn is_enemy(player: Option<PlayerId>, target: &Object) -> bool {
    target.owner.is_some() && target.owner != player
}

/// `systems/controls/interface.md > Rally points on enemy objects`, at the end of each tick, on the vision the tick
/// leaves: a rally point on an enemy unit follows that unit only while the owner can see it, and is reset (None) when
/// it leaves sight. While the owner sees the object, the rally notes where it is.
///
/// An object the owner remembers (a structure or a resource) stays the rally out of sight, at its last-known position,
/// destroyed or not, until the owner sees its place without it (`Sim::follow_targets` resets it then, before this
/// runs). So when an object is removed, a rally still on it is one whose owner saw it at the end of the tick before, or
/// one on an own or neutral object: those reset to None (`Production::forget`), an enemy unit dying in sight among
/// them; one on a remembered object stays; and an enemy unit that dies unseen finds the rally point reset already.
pub(crate) fn follow(objects: &mut BTreeMap<ObjectId, Object>, vision: &Vision) {
    let mut changed: Vec<(ObjectId, Option<Rally>)> = Vec::new();
    for o in objects.values() {
        let Some(Rally::Object { id, at }) = o.rally() else {
            continue;
        };
        let Some(target) = objects.get(&id) else {
            continue;
        };
        let sight = o.owner.and_then(|owner| vision.player(owner));
        let rally = if sight.is_some_and(|sight| sight.sees(target)) {
            Some(Rally::Object { id, at: target.pos })
        } else if is_enemy(o.owner, target) && sight.is_none_or(|sight| sight.remembered_record(id).is_none()) {
            None
        } else {
            // A remembered object stays the rally out of sight, and so does an own or neutral
            // one (a remembered Supply Delivery Station).
            continue;
        };
        if rally != Some(Rally::Object { id, at }) {
            changed.push((o.id, rally));
        }
    }
    for (building, rally) in changed {
        if let Some(slot) = objects.get_mut(&building).and_then(Object::rally_mut) {
            *slot = rally;
        }
    }
}

impl StateHash for Rally {
    fn hash(&self, h: &mut StateHasher) {
        match self {
            Rally::Point(p) => {
                h.tag(0);
                p.hash(h);
            }
            Rally::Object { id, at } => {
                h.tag(1);
                id.hash(h);
                at.hash(h);
            }
        }
    }
}
