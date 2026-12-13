//! The Shield Regeneration Aura (`systems/mechanics/shield_regeneration_aura.md`): a passive aura, always on, with no
//! energy, no cost and no command, which speeds some of its owner's objects' Shields' regeneration round its unit
//! (`crate::shields`). Its parameters are its source's type's (`UnitDef::regeneration_aura`, [`RegenAuraDef`]): its
//! radius, its bonus and who it affects. Its sources: the Shield Battery's Regeneration Field
//! (`factions/colonists/units/shield_battery.md > Regeneration Field`) and the Carrier's
//! (`factions/colonists/units/carrier.md > Shield Regeneration Aura`).
//!
//! - **Who gives** ([`gives`]): every owned unit on the map whose type has an aura, but one held, in stasis or
//!   disabled (`crate::acts::held`; `systems/mechanics/stasis.md`, `systems/mechanics/disable.md`), whose aura gives
//!   again once it is released. A unit off the map (a passenger, `Sim::held`) gives nothing; one frozen in a
//!   Transport's delay stays on the map and gives, round it where it stands (`crate::transport`). No state: nothing is
//!   saved or hashed for it.
//! - **Who it affects** ([`affects`]): its owner's objects whose type's domain its def's `affects` takes in, as a
//!   blast of that TargetDomain would (`combat::hits_domain`, `combat::kind_domain`): Ground, the ground units and the
//!   buildings; Air, the air units, a landed one included (an aircraft by its type). An object of another player's,
//!   or without Shields, never.
//! - **The aura** ([`Auras`]; `crate::shields::step`): the auras that give are gathered once a tick, before the
//!   Shields regenerate. An object it affects, on the map, whose centre is within its radius of its unit's centre,
//!   edge included (`field::Disc`), regenerates its Shields at its rate plus the aura's bonus, a flat one (a raised
//!   rate leaves it as it is), up to its maximum now (an Overcharge's raised one included); under several auras, of
//!   one source's type or of several, by the highest bonus once, never their sum. Its unit's own Shields too, if it
//!   affects its unit.

use crate::defs::{ObjectKind, RegenAuraDef, TargetDomain};
use crate::field::Disc;
use crate::ids::PlayerId;
use crate::object::Object;
use crate::units::{SU_PER_GU, TICKS_PER_SECOND};

/// The Shield Regeneration Aura of a unit of type `kind`, if its type has one.
pub fn def_of(kind: ObjectKind) -> Option<&'static RegenAuraDef> {
    kind.def().unit.as_ref()?.regeneration_aura.as_ref()
}

/// Whether `o`'s aura gives now, if it is on the map (module docs): an owned unit of a type with an aura, not held.
pub fn gives(o: &Object) -> bool {
    o.owner.is_some() && def_of(o.kind).is_some() && !crate::acts::held(o)
}

/// Whether an aura whose def's `affects` is `affects` takes in an object of type `kind` of its owner's (module docs).
pub fn affects(affects: TargetDomain, kind: ObjectKind) -> bool {
    crate::combat::hits_domain(affects, crate::combat::kind_domain(kind))
}

/// One aura that gives in a tick: its owner, who it affects, its disc and its bonus a tick, in the Shields' points.
#[derive(Clone, Debug)]
struct Aura {
    owner: PlayerId,
    affects: TargetDomain,
    disc: Disc,
    bonus: f32,
}

/// The auras that give in a tick (module docs).
#[derive(Clone, Debug, Default)]
pub(crate) struct Auras(Vec<Aura>);

impl Auras {
    /// The auras of `objects`, the objects on the map, that give now, in their order.
    pub(crate) fn of<'a>(objects: impl Iterator<Item = &'a Object>) -> Auras {
        let aura = |o: &Object| {
            let def = def_of(o.kind).filter(|_| !crate::acts::held(o))?;
            Some(Aura {
                owner: o.owner?,
                affects: def.affects,
                disc: Disc {
                    centre: o.pos,
                    radius: def.radius * SU_PER_GU,
                },
                bonus: def.bonus / TICKS_PER_SECOND as f32,
            })
        };
        Auras(objects.filter_map(aura).collect())
    }

    /// Whether no aura gives.
    #[inline]
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// What the auras add to `o`'s Shields' regeneration a tick (module docs): the highest bonus of its owner's auras
    /// that affect it and take its centre in, `None` outside every one.
    pub(crate) fn bonus(&self, o: &Object) -> Option<f32> {
        self.bonus_at(o.owner?, o.kind, o.pos)
    }

    /// What the auras add a tick to the Shields' regeneration of an object of type `kind` of `owner`'s whose centre is
    /// at `pos`.
    pub(crate) fn bonus_at(&self, owner: PlayerId, kind: ObjectKind, pos: glam::Vec2) -> Option<f32> {
        (self.0.iter())
            .filter(|aura| aura.owner == owner && affects(aura.affects, kind) && aura.disc.covers(pos))
            .map(|aura| aura.bonus)
            .reduce(f32::max)
    }
}

#[cfg(test)]
mod tests;
