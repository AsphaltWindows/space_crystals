//! Casts on itself in a game (`systems/mechanics/energy_and_effects.md > Cast archetypes > Instant cast`;
//! `defs::OnSelfDef`): the gate's checks ([`Sim::check_cast_self`]) and the cast ([`Sim::cast_self`]), at once in the
//! commands phase (`Ability::CastSelf`), or at its turn as a step of the queue (`OrderKind::CastSelf`).
//!
//! The gate takes the press for each of its units that may cast it now, every one of them casting (no smart-casting,
//! `systems/controls/selection.md > No smart-casting`). A unit may when
//! - its type has the cast (`UnitDef::spells`, `SpellDef::on_self`), else `Reject::LacksAbility`, and it isn't an
//!   illusion, else `Reject::IllusionsCantCast`;
//! - its owner has the technology the cast needs, if it needs one (`OnSelfDef::gate`), else `Reject::RequiresTech`;
//! - it can act: not falling, in a Transport's delay nor in stasis (`Sim::check_ability`, `Reject::InStasis`);
//! - it isn't suppressed (`crate::suppress`), else `Reject::Suppressed`;
//! - its cooldown of the cast isn't under way (`crate::ability_cooldown`), else `Reject::CoolingDown`;
//! - a cast castable only while flying (`OnSelfDef::flying_only`): it isn't descending into an air entry door nor
//!   rising out of an air exit door (`network::door_lift`), else `Reject::AtAirDoor`;
//! - it has the energy the cast costs, else `Reject::NotEnoughEnergy`. A cast that costs no energy
//!   (`defs::CastCost::Free`) needs no energy pool, and checks and spends none.
//!
//! **Shift-queueable** (`systems/mechanics/energy_and_effects.md > Queueing`): with Shift it is a step of the queue
//! (`OrderKind::CastSelf`, `orders::cast_self`), taken only by the units whose owner has its technology, and cast at
//! its turn if the unit may then (its Suppress, its cooldown and its energy judged then), else dropped. A press
//! without Shift casts at once, the unit's orders kept.
//!
//! **Its orders** (`factions/colonists/units/psion.md > Preservation`; `systems/mechanics/stasis.md > Rules`): its
//! stasis drops them, as any stasis does (`Sim::stasis`, `crate::stasis`), so that it is idle when it ends: pressed,
//! its current order and its queue; queued, the orders behind it, the cast's own step having ended. An order given
//! during its stasis is refused.
//!
//! The cast spends its cost, starts its cooldown (`crate::ability_cooldown::start`) and applies its effect: a Stasis
//! puts the caster in stasis for its time, as a Stasis Shield's target (`Sim::stasis`; `crate::stasis`), with no early
//! release; a Refract hides it for its time (`crate::refract::start`), its orders kept. Its cooldown pauses in that stasis as in any
//! (`systems/mechanics/ability_cooldowns.md`), so it is ready again its time and its Cooldown after the cast.
//! Refused, nothing is spent or started.

use super::Sim;
use super::gate::Reject;
use crate::ability_cooldown;
use crate::defs::{ObjectKind, OnSelfDef, OnSelfEffect, SpellKey};
use crate::energy;
use crate::ids::ObjectId;
use crate::object::Object;
use crate::refract;

/// The cast on itself whose effect is `spell` of type `kind`, if its type has one.
pub(crate) fn def_of(kind: ObjectKind, spell: OnSelfEffect) -> Option<&'static OnSelfDef> {
    let unit = kind.def().unit.as_ref()?;
    unit.spells.iter().find_map(|s| s.on_self(spell))
}

/// What `o` would pay to cast `spell` on itself now, energy points, or why it may not (module docs), but for whether it
/// can act, which the gate judges for every ability.
fn may_cast_self(sim: &Sim, o: &Object, spell: OnSelfEffect) -> Result<f32, Reject> {
    let def = def_of(o.kind, spell).ok_or(Reject::LacksAbility)?;
    if crate::mirage::is_illusion(o) {
        return Err(Reject::IllusionsCantCast);
    }
    sim.has_gate(o, def)?;
    crate::suppress::may_cast(o)?;
    ability_cooldown::ready(o, SpellKey::OnSelf(spell))?;
    if def.flying_only && crate::network::door_lift(o).is_some() {
        return Err(Reject::AtAirDoor);
    }
    let takes = match spell {
        OnSelfEffect::Stasis => crate::stasis::takes(o),
        OnSelfEffect::Refract => Ok(()),
    };
    takes?;
    let capacity = o.def().unit.as_ref().and_then(|unit| unit.beacon_capacity_cost);
    let cost = def.cost.on(capacity).ok_or(Reject::LacksAbility)?;
    if !def.cost.is_free() && !energy::has(o, cost) {
        return Err(Reject::NotEnoughEnergy);
    }
    Ok(cost)
}

impl Sim {
    /// Whether `o`'s owner has the technology its cast `def` needs, if it needs one, else [`Reject::RequiresTech`].
    fn has_gate(&self, o: &Object, def: &OnSelfDef) -> Result<(), Reject> {
        match def.gate {
            Some(tech) if !(o.owner.and_then(|p| self.player(p))).is_some_and(|p| p.has(tech)) => {
                Err(Reject::RequiresTech(tech))
            }
            _ => Ok(()),
        }
    }

    /// Of `units`, which have the cast on itself `spell`, those whose owner has the technology it needs (module docs),
    /// as a queued cast's gate asks: [`Reject::RequiresTech`] if none has.
    pub(crate) fn check_cast_self_gate(
        &self,
        units: Vec<ObjectId>,
        spell: OnSelfEffect,
    ) -> Result<Vec<ObjectId>, Reject> {
        let mut refusal = None;
        let units: Vec<ObjectId> = (units.into_iter())
            .filter(|id| {
                let Some(o) = self.objects.get(id) else {
                    return false;
                };
                let gate = def_of(o.kind, spell).map_or(Ok(()), |def| self.has_gate(o, def));
                gate.map_err(|why| _ = refusal.get_or_insert(why)).is_ok()
            })
            .collect();
        match (units.is_empty(), refusal) {
            (true, Some(why)) => Err(why),
            _ => Ok(units),
        }
    }

    /// The gate's `Ability::CastSelf` (module docs), of `units`, which have it and can act: those that may cast it
    /// now, or the first refusal in id order if none may.
    pub(crate) fn check_cast_self(&self, units: Vec<ObjectId>, spell: OnSelfEffect) -> Result<Vec<ObjectId>, Reject> {
        let mut refusal = None;
        let mut casting = Vec::new();
        for o in units.iter().filter_map(|id| self.objects.get(id)) {
            match may_cast_self(self, o, spell) {
                Ok(_) => casting.push(o.id),
                Err(why) => _ = refusal.get_or_insert(why),
            }
        }
        match casting.is_empty() {
            true => Err(refusal.unwrap_or(Reject::LacksAbility)),
            false => Ok(casting),
        }
    }

    /// `caster` casts `spell` on itself, if it may now (module docs): it pays the cost from its energy, its cooldown
    /// starts, and the effect applies. Why not, else; nothing is spent or started then.
    pub(super) fn cast_self(&mut self, caster: ObjectId, spell: OnSelfEffect) -> Result<(), Reject> {
        let o = self.objects.get(&caster).ok_or(Reject::LacksAbility)?;
        let cost = may_cast_self(self, o, spell)?;
        let def = def_of(o.kind, spell).ok_or(Reject::LacksAbility)?;
        let o = self.objects.get_mut(&caster).ok_or(Reject::LacksAbility)?;
        if !def.cost.is_free() {
            let pool = o.energy.as_mut().ok_or(Reject::NotEnoughEnergy)?;
            if !energy::spend(pool, energy::units(cost)) {
                return Err(Reject::NotEnoughEnergy);
            }
        }
        ability_cooldown::start(o, SpellKey::OnSelf(spell), def.cooldown);
        match spell {
            OnSelfEffect::Stasis => self.stasis(caster, def.time),
            OnSelfEffect::Refract => refract::start(o, def.time, &mut self.events),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
