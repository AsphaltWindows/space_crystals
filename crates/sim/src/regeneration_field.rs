//! The Regeneration Field (`factions/colonists/units/shield_battery.md > Regeneration Field`): a drain toggle on its
//! caster's energy (`systems/mechanics/energy_and_effects.md > Drain toggle`; `crate::energy`), whose aura speeds its
//! owner's Shields' regeneration round it (`crate::shields`). Its numbers are its type's spell's
//! (`defs::SpellDef::Field`, [`RegenFieldDef`]).
//!
//! - **The press** ([`switch`]; `Ability::Field`): on or off, as the command says, at once in the commands phase
//!   (`Sim::use_ability`); it keeps the unit's orders and isn't queueable. Switching on is refused below the energy it
//!   needs (`RegenFieldDef::needs`; the gate's `Reject::NotEnoughEnergy`, as a spell's) and for a unit whose type has no
//!   field (`Reject::LacksAbility`); a press that changes nothing does nothing.
//! - **The state**: `Object::regeneration_field`, whether it is on ([`FieldCapability`]): saved and hashed only while
//!   on. Nothing but the player, the empty energy and the caster's removal switches it off: a caster frozen in a
//!   Transport's delay keeps it on, its aura round it where it stands (`crate::transport`); a change of kind into a type
//!   without a field ends it.
//! - **The drain** ([`drain`]; `crate::energy::step`): while on, its drain a second, in the energy's fixed point, every
//!   tick, right after the energy's regeneration, which goes on under it (`systems/mechanics/energy_and_effects.md >
//!   Drain toggle`). The tick that empties the energy switches it off.
//! - **The aura** ([`Fields`]; `crate::shields::step`): the fields on are gathered once a tick, before the Shields
//!   regenerate (none on, the regeneration is the plain one). An object of the caster's owner's, on the map, with
//!   Shields, whose centre is within the field's radius of the caster's centre, edge included (`field::Disc`),
//!   regenerates its Shields by the field's factor, up to its maximum now (an Overcharge's raised one included); under
//!   several fields, by the highest factor, never their product. The caster's own Shields too. An object of another
//!   player's, or without Shields, never.

use std::collections::BTreeMap;

use crate::defs::{ObjectKind, RegenFieldDef};
use crate::field::Disc;
use crate::ids::{ObjectId, PlayerId};
use crate::object::Object;
use crate::sim::capabilities as cap;
use crate::units::SU_PER_GU;

/// The Regeneration Field of a unit of type `kind`, if its type has one.
pub fn def_of(kind: ObjectKind) -> Option<&'static RegenFieldDef> {
    (kind.def().unit.as_ref()?.spells.iter()).find_map(|spell| spell.field())
}

/// Whether `o`'s Regeneration Field is on.
#[inline]
pub fn is_on(o: &Object) -> bool {
    o.regeneration_field
}

/// `o` switches its field on or off (module docs; `Ability::Field`): on, with the energy it needs (the gate has
/// refused the press otherwise). A unit without the field is left be.
pub(crate) fn switch(o: &mut Object, on: bool) {
    let Some(def) = def_of(o.kind) else {
        return;
    };
    match on {
        true if crate::energy::has(o, def.needs) => o.regeneration_field = true,
        true => {}
        false => o.regeneration_field = false,
    }
}

/// A tick's drain of `o`'s field, if it is on (module docs): its drain a second's tick (`energy::per_tick`), the field
/// going off once the energy is empty.
pub(crate) fn drain(o: &mut Object) {
    if !is_on(o) {
        return;
    }
    let (Some(def), Some(energy)) = (def_of(o.kind), &mut o.energy) else {
        o.regeneration_field = false;
        return;
    };
    if crate::energy::drain(energy, crate::energy::per_tick(def.drain)) {
        o.regeneration_field = false;
    }
}

/// The fields on in a tick (module docs): each one's owner, its disc and its factor.
pub(crate) struct Fields(Vec<(PlayerId, Disc, f32)>);

impl Fields {
    /// The fields of `objects` that are on now, in id order: an owned caster's whose type has the field.
    pub(crate) fn on(objects: &BTreeMap<ObjectId, Object>) -> Fields {
        let field = |o: &Object| {
            let def = def_of(o.kind)?;
            let disc = Disc {
                centre: o.pos,
                radius: def.radius * SU_PER_GU,
            };
            Some((o.owner?, disc, def.factor))
        };
        Fields((objects.values()).filter(|o| is_on(o)).filter_map(field).collect())
    }

    /// Whether no field is on.
    #[inline]
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The factor of `o`'s Shields' regeneration (module docs): the highest of its owner's fields that take its centre
    /// in, `None` outside every one.
    pub(crate) fn factor(&self, o: &Object) -> Option<f32> {
        let owner = o.owner?;
        (self.0.iter())
            .filter(|(player, disc, _)| *player == owner && disc.covers(o.pos))
            .map(|&(_, _, factor)| factor)
            .reduce(f32::max)
    }
}

/// `Object::regeneration_field` as a capability (`crate::sim::capabilities`): off as a unit starts, and set only while
/// on.
pub(crate) struct FieldCapability;

impl cap::Capability for FieldCapability {
    fn tags(&self) -> &'static [u8] {
        &[42]
    }

    fn hash(&self, o: &cap::Object, h: &mut cap::StateHasher) {
        if o.regeneration_field {
            h.tag(42);
        }
    }

    /// Off in a type without the field (module docs).
    fn on_change_kind(&self, o: &mut cap::Object, _fresh: &mut cap::Object, change: &cap::KindChange) {
        if def_of(change.to).is_none() {
            o.regeneration_field = false;
        }
    }
}

#[cfg(test)]
mod tests;
