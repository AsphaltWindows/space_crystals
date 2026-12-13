//! Casts on itself in a game (`systems/mechanics/energy_and_effects.md > Cast archetypes > Instant cast`;
//! `defs::OnSelfDef`): the gate's checks ([`Sim::check_cast_self`]) and the cast ([`Sim::cast_self`]), at once in the
//! commands phase (`Ability::CastSelf`), or at its turn as a step of the queue (`OrderKind::CastSelf`).
//!
//! The gate takes the press for each of its units that may cast it now, every one of them casting (no smart-casting,
//! `systems/controls/selection.md > No smart-casting`). A unit may when
//! - its type has the cast (`UnitDef::spells`, `SpellDef::on_self`), else `Reject::LacksAbility`, and it isn't an
//!   illusion, else `Reject::IllusionsCantCast`;
//! - it can act: not falling, in a Transport's delay nor in stasis (`Sim::check_ability`, `Reject::InStasis`);
//! - its cooldown of the cast isn't under way (`crate::ability_cooldown`), else `Reject::CoolingDown`;
//! - it has the energy the cast costs, else `Reject::NotEnoughEnergy`. A cast that costs no energy
//!   (`defs::CastCost::Free`) needs no energy pool, and checks and spends none.
//!
//! **Shift-queueable** (`systems/mechanics/energy_and_effects.md > Queueing`): with Shift it is a step of the queue
//! (`OrderKind::CastSelf`, `orders::cast_self`), cast at its turn if the unit may then (its cooldown and its energy
//! judged then), else dropped. A press without Shift casts at once, the unit's orders kept.
//!
//! **Its orders** (`factions/colonists/units/psion.md > Preserve`; `systems/mechanics/stasis.md > Rules`): a Stasis on
//! itself leaves its caster idle when it ends ([`Sim::preserve_clears`]): pressed, it clears its current order and its
//! queue; queued, it drops every order behind it. An order given during its stasis is held and carried out after, as
//! in any stasis (`crate::stasis`).
//!
//! The cast spends its cost, starts its cooldown (`crate::ability_cooldown::start`) and applies its effect: a Stasis
//! puts the caster in stasis for its time, as a Stasis Shield's target (`Sim::stasis`; `crate::stasis`), with no early
//! release. Its cooldown pauses in that stasis as in any
//! (`systems/mechanics/ability_cooldowns.md`), so it is ready again its time and its Cooldown after the cast.
//! Refused, nothing is spent or started.

use glam::Vec2;

use super::Sim;
use super::gate::Reject;
use crate::ability_cooldown;
use crate::defs::{ObjectKind, OnSelfDef, OnSelfEffect, SpellKey};
use crate::energy;
use crate::events::SimEvent;
use crate::ids::ObjectId;
use crate::object::Object;
use crate::orders::OrderKind;

/// The cast on itself whose effect is `spell` of type `kind`, if its type has one.
pub(crate) fn def_of(kind: ObjectKind, spell: OnSelfEffect) -> Option<&'static OnSelfDef> {
    let unit = kind.def().unit.as_ref()?;
    unit.spells.iter().find_map(|s| s.on_self(spell))
}

/// What `o` would pay to cast `spell` on itself now, energy points, or why it may not (module docs), but for whether it
/// can act, which the gate judges for every ability.
fn may_cast_self(o: &Object, spell: OnSelfEffect) -> Result<f32, Reject> {
    let def = def_of(o.kind, spell).ok_or(Reject::LacksAbility)?;
    if crate::mirage::is_illusion(o) {
        return Err(Reject::IllusionsCantCast);
    }
    ability_cooldown::ready(o, SpellKey::OnSelf(spell))?;
    let takes = match spell {
        OnSelfEffect::Stasis => crate::stasis::takes(o),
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
    /// The gate's `Ability::CastSelf` (module docs), of `units`, which have it and can act: those that may cast it
    /// now, or the first refusal in id order if none may.
    pub(crate) fn check_cast_self(&self, units: Vec<ObjectId>, spell: OnSelfEffect) -> Result<Vec<ObjectId>, Reject> {
        let mut refusal = None;
        let mut casting = Vec::new();
        for o in units.iter().filter_map(|id| self.objects.get(id)) {
            match may_cast_self(o, spell) {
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
        let cost = may_cast_self(o, spell)?;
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
        }
        Ok(())
    }

    /// After `caster`'s cast on itself of `spell` went off (module docs, Its orders): a Stasis leaves it idle when it
    /// ends. Queued (`queued`, its step ended already), each order behind it is dropped, in order, with a
    /// `SimEvent::OrderDropped`; pressed, its current order and its queue are cleared, as an order without Shift would
    /// replace them, its move stopped and its attack disengaged. Nothing for another effect.
    pub(super) fn preserve_clears(&mut self, caster: ObjectId, spell: OnSelfEffect, queued: bool) {
        let clears = match spell {
            OnSelfEffect::Stasis => true,
        };
        let Some(o) = self.objects.get_mut(&caster).filter(|_| clears) else {
            return;
        };
        let dropped: Vec<OrderKind> = (o.orders.as_mut())
            .map(|orders| {
                orders.current = None;
                orders.queue.drain(..).map(|order| order.kind).collect()
            })
            .unwrap_or_default();
        if queued {
            for order in dropped {
                self.events.push(SimEvent::OrderDropped { unit: caster, order });
            }
            return;
        }
        if let Some(mover) = &mut o.mover {
            mover.stop();
            mover.momentum = Vec2::ZERO;
        }
        if let Some(attack) = &mut o.attack {
            attack.engage(None);
        }
    }
}

#[cfg(test)]
mod tests;
