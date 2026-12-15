//! Mines, Deployed objects (`systems/mechanics/spawned_objects.md > Deployed object`): the GDO's mine,
//! `factions/gdo/units/twister.md > Mines`. A mine is an object whose type has a [`MineDef`] (`ObjectDef::mine`).
//!
//! - **What it is**: its owner's object, of a category of its own, neither a unit nor a structure: it uses no Unit
//!   Control, doesn't count for defeat (`crate::economy::defeat` counts structures), and is in no movement grid, so
//!   units pass over it. It is hidden from every player but its owner (`crate::vision::Hiding::of`).
//! - **Laid** by a unit whose stock holds mines (`UnitDef::stock`, [`carried`]), through its Lay Mine
//!   (`OrderKind::LayMine`; `Sim::step_lays`, right after phase 5a).
//! - **The trigger** ([`step`], right after phase 5d, before 5e): an enemy unit ([`sets_off`]) whose centre comes within
//!   the mine's `trigger_radius` of the mine's centre sets its fuse ([`Object::fuse`]), `delay` frames long. By the
//!   centre, as for being in an area (`systems/mechanics/energy_and_effects.md > Ground fields`).
//! - **The blast** ([`blast`]): in the tick its fuse runs out, the mine leaves the game and its blast lands in that
//!   tick's phase 5e through the area rule (`super::area`): a Ground blast, which hits the ground and underground
//!   objects of every owner and never an air unit.
//! - **Destroyed by damage**, set off or not, it leaves through the removal path as any dead object, with no blast.

use std::collections::BTreeMap;

use super::Projectile;
use super::targeting::{kind_domain, object_domain};
use crate::defs::{Domain, MineDef, ObjectKind, TargetDomain};
use crate::economy::defeat;
use crate::ids::{ObjectId, PlayerId};
use crate::object::Object;
use crate::sim::capabilities as cap;
use crate::stock;
use crate::units::Tick;

/// The mine def of `kind`'s type, if it is a mine.
pub fn def_of(kind: ObjectKind) -> Option<MineDef> {
    kind.def().mine
}

/// The mine def of what a unit of `kind` carries in its stock, if its stock holds mines.
pub fn carried(kind: ObjectKind) -> Option<MineDef> {
    def_of(stock::def_of(kind)?.item)
}

/// Whether `o` sets off a mine of `def` that an enemy of its owns (module docs): a unit (the infantry and vehicles; a
/// structure or another mine never does), of the Ground domain by its type (`super::kind_domain`: an aircraft, landed
/// or not, never does, nor a burrowed unit, of the Underground domain) and where it is (`super::object_domain`: nor
/// one falling from a Drop), and of a base that doesn't pass over the mine (`MineDef::passed_by`).
pub fn sets_off(o: &Object, def: &MineDef) -> bool {
    let Some(unit) = o.def().unit.as_ref() else {
        return false;
    };
    !def.passed_by.contains(&unit.base) && kind_domain(o.kind) == Domain::Ground && object_domain(o) == Domain::Ground
}

/// Whether players `a` and `b` are enemies, each a player of another side (`economy::defeat::allied`).
fn enemies(a: Option<PlayerId>, b: Option<PlayerId>) -> bool {
    a.zip(b).is_some_and(|(a, b)| !defeat::allied(a, b))
}

/// The mines' step, right after phase 5d of `tick` (module docs), over the objects before `first_new`: each mine not set
/// off yet, in id order, whose trigger an enemy unit is within (as 5d left them) gets its fuse, and the mines whose
/// fuse runs out in `tick` are returned, in id order, for their blasts.
pub(crate) fn step(objects: &mut BTreeMap<ObjectId, Object>, first_new: ObjectId, tick: Tick) -> Vec<ObjectId> {
    let mut armed: Vec<(ObjectId, MineDef)> = Vec::new();
    let mut due = false;
    for (&id, o) in objects.range(..first_new) {
        let Some(def) = def_of(o.kind) else {
            continue;
        };
        match o.fuse {
            None => armed.push((id, def)),
            Some(at) => due |= at <= tick,
        }
    }
    if !armed.is_empty() {
        for (id, at) in fuses(objects, first_new, armed, tick) {
            if let Some(mine) = objects.get_mut(&id) {
                mine.fuse = Some(at);
                due |= at <= tick;
            }
        }
    }
    if !due {
        return Vec::new();
    }
    (objects.range(..first_new))
        .filter(|(_, o)| o.fuse.is_some_and(|at| at <= tick) && def_of(o.kind).is_some())
        .map(|(&id, _)| id)
        .collect()
}

/// The fuses [`step`] sets in `tick`: of the mines `armed`, those an enemy unit before `first_new` sets off, each with
/// the tick it blasts in.
fn fuses(
    objects: &BTreeMap<ObjectId, Object>,
    first_new: ObjectId,
    armed: Vec<(ObjectId, MineDef)>,
    tick: Tick,
) -> Vec<(ObjectId, Tick)> {
    // The units that may set mines off, taken once: each mine type's own bases are checked per mine.
    let units: Vec<&Object> = (objects.range(..first_new).map(|(_, o)| o))
        .filter(|o| o.owner.is_some() && o.def().unit.is_some())
        .collect();
    let mut fused = Vec::new();
    for (id, def) in armed {
        let mine = &objects[&id];
        let reach = def.trigger_radius * def.trigger_radius;
        let found = units
            .iter()
            .any(|o| enemies(mine.owner, o.owner) && o.pos.distance_squared(mine.pos) <= reach && sets_off(o, &def));
        if found {
            fused.push((id, tick.saturating_add(def.delay)));
        }
    }
    fused
}

/// The blast of mine `o`, of its def `def`, in tick `tick` (module docs): it lands where the mine is, in that tick's
/// phase 5e, a Ground blast of its Damage over its AoERadius, whatever became of the mine.
pub(crate) fn blast(o: &Object, def: &MineDef, tick: Tick) -> Projectile {
    Projectile {
        shooter: o.id,
        owner: o.owner,
        target: None,
        from: o.pos,
        to: o.pos,
        lands_at: tick,
        damage: def.damage,
        radius: def.radius,
        domain: TargetDomain::Ground,
        homing: None,
        burst: None,
        blight: None,
    }
}

/// `Object::fuse` as a capability (`crate::sim::capabilities`): set only once a mine is set off.
pub(crate) struct FuseCapability;

impl cap::Capability for FuseCapability {
    fn tags(&self) -> &'static [u8] {
        &[38]
    }

    fn hash(&self, o: &cap::Object, h: &mut cap::StateHasher) {
        cap::tagged(h, 38, &o.fuse);
    }
}

#[cfg(test)]
mod tests;
