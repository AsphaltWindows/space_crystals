//! The Regeneration Field (`factions/colonists/units/shield_battery.md > Regeneration Field`): a passive aura, always
//! on, with no energy, no cost and no command, which speeds its owner's Shields' regeneration round its unit
//! (`crate::shields`). Its numbers are its type's (`UnitDef::regeneration_field`, [`RegenFieldDef`]).
//!
//! - **Who gives** ([`gives`]): every owned unit on the map whose type has the field, but one held, in stasis or
//!   disabled (`crate::acts::held`; `systems/mechanics/stasis.md`, `systems/mechanics/disable.md`), whose field gives
//!   again once it is released. A unit off the map (a passenger, `Sim::held`) gives nothing; one frozen in a
//!   Transport's delay stays on the map and gives, round it where it stands (`crate::transport`). No state: nothing is
//!   saved or hashed for it.
//! - **The aura** ([`Fields`]; `crate::shields::step`): the fields that give are gathered once a tick, before the
//!   Shields regenerate. An object of the field's owner's, on the map, with Shields, whose centre is within the field's
//!   radius of its unit's centre, edge included (`field::Disc`), regenerates its Shields at its rate plus the field's
//!   bonus, a flat one (a raised rate leaves it as it is), up to its maximum now (an Overcharge's raised one included);
//!   under several fields, by the highest bonus once, never their sum. Its unit's own Shields too. An object of
//!   another player's, or without Shields, never.

use crate::defs::{ObjectKind, RegenFieldDef};
use crate::field::Disc;
use crate::ids::PlayerId;
use crate::object::Object;
use crate::units::{SU_PER_GU, TICKS_PER_SECOND};

/// The Regeneration Field of a unit of type `kind`, if its type has one.
pub fn def_of(kind: ObjectKind) -> Option<&'static RegenFieldDef> {
    kind.def().unit.as_ref()?.regeneration_field.as_ref()
}

/// Whether `o`'s Regeneration Field gives now, if it is on the map (module docs): an owned unit of a type with the
/// field, not held.
pub fn gives(o: &Object) -> bool {
    o.owner.is_some() && def_of(o.kind).is_some() && !crate::acts::held(o)
}

/// The fields that give in a tick (module docs): each one's owner, its disc and its bonus a tick, in the Shields'
/// points.
#[derive(Clone, Debug, Default)]
pub(crate) struct Fields(Vec<(PlayerId, Disc, f32)>);

impl Fields {
    /// The fields of `objects`, the objects on the map, that give now, in their order.
    pub(crate) fn of<'a>(objects: impl Iterator<Item = &'a Object>) -> Fields {
        let field = |o: &Object| {
            let def = def_of(o.kind).filter(|_| !crate::acts::held(o))?;
            let disc = Disc {
                centre: o.pos,
                radius: def.radius * SU_PER_GU,
            };
            Some((o.owner?, disc, def.bonus / TICKS_PER_SECOND as f32))
        };
        Fields(objects.filter_map(field).collect())
    }

    /// Whether no field gives.
    #[inline]
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// What the fields add to `o`'s Shields' regeneration a tick (module docs): the highest bonus of its owner's fields
    /// that take its centre in, `None` outside every one.
    pub(crate) fn bonus(&self, o: &Object) -> Option<f32> {
        self.bonus_at(o.owner?, o.pos)
    }

    /// What the fields add a tick to the Shields' regeneration of an object of `owner`'s whose centre is at `pos`.
    pub(crate) fn bonus_at(&self, owner: PlayerId, pos: glam::Vec2) -> Option<f32> {
        (self.0.iter())
            .filter(|(player, disc, _)| *player == owner && disc.covers(pos))
            .map(|&(_, _, bonus)| bonus)
            .reduce(f32::max)
    }
}

#[cfg(test)]
mod tests;
