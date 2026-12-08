//! Targeted unit casts in a game (`systems/mechanics/energy_and_effects.md > Cast archetypes > Targeted unit cast`;
//! `defs::OnUnitDef`): the gate's checks ([`Sim::check_cast_on`]), the cast ([`Sim::cast_on`]) and the step that casts
//! the orders phase 5a brought to their cast ([`Sim::step_casts`], `orders::cast_on`).
//!
//! The gate takes a cast on `target` from the first of the units, in id order, whose type has the cast
//! (`UnitDef::spells`, `SpellDef::on_unit`), else [`Reject::LacksAbility`], not an illusion, else
//! [`Reject::IllusionsCantCast`], that may cast it on `target` now: one cast a press, by one caster
//! (`systems/controls/selection.md > No smart-casting`). It may when
//! - `target` is a unit on the map, not a building; its owner's own unit, or, for a cast on any unit, another player's
//!   unit that its owner sees now, detected if it is hidden (`PlayerVision::object_box_state`; the vision the last
//!   tick left); and, for a cost by BeaconCapacityCost, a unit with one (`defs::CastCost`); else
//!   [`Reject::InvalidCastTarget`], as for a unit its effect doesn't take (`crate::transport::takes`,
//!   `crate::overcharge::takes`), but for a unit in stasis, which no cast affects, [`Reject::TargetInStasis`]
//!   (`crate::stasis::untouched`), and one in a Transport's delay that a Stasis is aimed at,
//!   [`Reject::TargetBeingTransported`] (`crate::stasis::takes`);
//! - it has the energy the cast costs on `target`, else [`Reject::NotEnoughEnergy`]: at the press, but for a queued
//!   step, whose energy is judged at its turn (`systems/mechanics/energy_and_effects.md > Queueing`).
//!
//! Refused, nothing is spent: the unavailable-command feedback (`systems/controls/interface.md > Pressing an unavailable
//! command`). The range isn't the gate's: a caster out of range is given the cast as its order, and closes in first
//! (`orders::cast_on`).

use super::Sim;
use super::gate::{Checked, Reject};
use crate::command::Ability;
use crate::defs::{CastTargets, ObjectKind, OnUnitDef, OnUnitEffect, SpellDef};
use crate::energy;
use crate::events::SimEvent;
use crate::ids::ObjectId;
use crate::orders::{self, OrderKind};
use crate::shape::Shape;
use crate::units::SU_PER_GU;

/// The targeted unit cast whose effect is `spell` of type `kind`, if its type has one.
pub(crate) fn def_of(kind: ObjectKind, spell: OnUnitEffect) -> Option<&'static OnUnitDef> {
    let unit = kind.def().unit.as_ref()?;
    unit.spells.iter().find_map(|s| s.on_unit(spell))
}

impl Sim {
    /// The gate's checks of a cast of `spell` on `target` by one of `units`, the player's own (module docs): the one
    /// that casts it. `energy`: whether its energy is judged now.
    pub(crate) fn check_cast_on(
        &self,
        units: &[ObjectId],
        spell: OnUnitEffect,
        target: ObjectId,
        energy: bool,
    ) -> Result<ObjectId, Reject> {
        let is_spell = |s: &SpellDef| s.on_unit(spell).is_some();
        let mut casters = self.check_caster(units.to_vec(), is_spell)?;
        casters.sort_unstable();
        let mut refusal = Reject::InvalidCastTarget;
        for caster in casters {
            match self.may_cast_on(caster, spell, target, energy) {
                Ok(_) => return Ok(caster),
                // A caster that takes the target but lacks the energy names the refusal.
                Err(reject) if refusal == Reject::InvalidCastTarget => refusal = reject,
                Err(_) => {}
            }
        }
        Err(refusal)
    }

    /// The gate's `Ability::CastOn` (module docs): the caster casts at once, its orders kept, when it may
    /// ([`Self::casts_at_once`]); else it is given the cast as its order, which replaces its others.
    pub(super) fn check_ability_cast_on(
        &self,
        units: &[ObjectId],
        spell: OnUnitEffect,
        target: ObjectId,
    ) -> Result<Checked, Reject> {
        let caster = self.check_cast_on(units, spell, target, true)?;
        if self.casts_at_once(caster, spell, target) {
            let ability = Ability::CastOn { spell, target };
            return Ok(Checked::Ability {
                units: vec![caster],
                ability,
            });
        }
        Ok(Checked::Order {
            units: vec![caster],
            kind: OrderKind::CastOn { spell, target },
            queue: false,
        })
    }

    /// What `caster` would pay to cast `spell` on `target` now, energy points, or why it may not (module docs; the
    /// energy only if `energy`).
    fn may_cast_on(
        &self,
        caster: ObjectId,
        spell: OnUnitEffect,
        target: ObjectId,
        energy: bool,
    ) -> Result<f32, Reject> {
        let o = self.objects.get(&caster).ok_or(Reject::LacksAbility)?;
        let def = def_of(o.kind, spell).ok_or(Reject::LacksAbility)?;
        let t = self.objects.get(&target).ok_or(Reject::InvalidCastTarget)?;
        let unit = t.def().unit.as_ref().ok_or(Reject::InvalidCastTarget)?;
        let own = o.owner.is_some() && t.owner == o.owner;
        let sees = || o.owner.is_some_and(|player| self.vision.sees(player, t));
        if !own && (def.targets == CastTargets::Own || !sees()) {
            return Err(Reject::InvalidCastTarget);
        }
        // No cast affects a unit in stasis (`crate::stasis::untouched`).
        crate::stasis::untouched(t)?;
        // The effect's own targets (`crate::transport::takes`).
        let takes = match spell {
            OnUnitEffect::Mark => true,
            OnUnitEffect::Transport => crate::transport::takes(caster, t),
            OnUnitEffect::Overcharge => crate::overcharge::takes(t),
            OnUnitEffect::Stasis => crate::stasis::takes(t).map(|()| true)?,
        };
        if !takes {
            return Err(Reject::InvalidCastTarget);
        }
        let cost = (def.cost.on(unit.beacon_capacity_cost)).ok_or(Reject::InvalidCastTarget)?;
        if energy && !energy::has(o, cost) {
            return Err(Reject::NotEnoughEnergy);
        }
        Ok(cost)
    }

    /// Whether a cast of `spell` on `target` given without Shift is cast at once, `caster`'s orders kept, rather than
    /// given as its order, which replaces them and leaves it standing after the cast
    /// (`systems/mechanics/energy_and_effects.md > Cast archetypes > Targeted unit cast`, Casting and the caster's
    /// orders): when the target is within range, or the cast has none, and what the caster is doing isn't a cast
    /// approach. Replacing a cast approach, the new cast is still made in the same tick when in range
    /// (`orders::cast_on`, `Sim::step_casts`).
    fn casts_at_once(&self, caster: ObjectId, spell: OnUnitEffect, target: ObjectId) -> bool {
        let approaching = (self.objects.get(&caster))
            .and_then(|o| o.orders.as_ref()?.current.as_ref())
            .is_some_and(|active| matches!(active.order.kind, OrderKind::CastOn { .. }));
        !approaching && self.in_cast_range(caster, spell, target)
    }

    /// Whether `target` is within `caster`'s range for `spell`, edge to edge (`defs::OnUnitDef::range`): always for a
    /// cast without one.
    fn in_cast_range(&self, caster: ObjectId, spell: OnUnitEffect, target: ObjectId) -> bool {
        let (Some(o), Some(t)) = (self.objects.get(&caster), self.objects.get(&target)) else {
            return false;
        };
        let Some(def) = def_of(o.kind, spell) else {
            return false;
        };
        def.range.is_none_or(|range| {
            let gap = Shape::on_map(o, &self.map).gap(&Shape::on_map(t, &self.map));
            gap <= range * SU_PER_GU
        })
    }

    /// `caster` casts `spell` on `target`, if it may now and the target is within range (module docs): it pays the
    /// cost from its energy, and the effect applies, with its `SimEvent::CastOn`. Why not, else; nothing is spent then.
    pub(super) fn cast_on(&mut self, caster: ObjectId, spell: OnUnitEffect, target: ObjectId) -> Result<(), Reject> {
        let cost = self.may_cast_on(caster, spell, target, true)?;
        if !self.in_cast_range(caster, spell, target) {
            return Err(Reject::InvalidCastTarget);
        }
        let Some(pool) = self.objects.get_mut(&caster).and_then(|o| o.energy.as_mut()) else {
            return Err(Reject::NotEnoughEnergy);
        };
        if !energy::spend(pool, energy::units(cost)) {
            return Err(Reject::NotEnoughEnergy);
        }
        let (time, amount) = (self.objects.get(&caster))
            .and_then(|o| def_of(o.kind, spell))
            .map_or((0, 0.0), |def| (def.time, def.amount));
        self.events.push(SimEvent::CastOn { caster, target, spell });
        match spell {
            // The event is all of it (`OnUnitEffect::Mark`).
            OnUnitEffect::Mark => {}
            OnUnitEffect::Transport => self.freeze(caster, target, time),
            OnUnitEffect::Overcharge => self.overcharge(target, amount, time),
            OnUnitEffect::Stasis => self.stasis(target, time),
        }
        Ok(())
    }

    /// The step right after phase 5a: each unit whose queued Mirage 5a started (`orders::mirage`), or whose targeted
    /// unit cast 5a brought to its cast (`orders::cast_on`), ends that order and casts it, or drops it with a
    /// `SimEvent::OrderDropped`, the refusal feedback. Its queued orders go on from the next tick. One scan for both.
    pub(super) fn step_casts(&mut self, first_new: ObjectId) {
        let casting: Vec<(ObjectId, Option<(OnUnitEffect, ObjectId)>)> = (self.objects.range(..first_new))
            .filter_map(|(&id, o)| match orders::mirage::casting(o) {
                true => Some((id, None)),
                false => orders::cast_on::casting(o).map(|cast| (id, Some(cast))),
            })
            .collect();
        for (id, cast) in casting {
            let Some((spell, target)) = cast else {
                self.step_mirage(id);
                continue;
            };
            if let Some(orders) = self.objects.get_mut(&id).and_then(|o| o.orders.as_mut()) {
                orders.current = None;
            }
            if self.cast_on(id, spell, target).is_err() {
                let order = OrderKind::CastOn { spell, target };
                self.events.push(SimEvent::OrderDropped { unit: id, order });
            }
        }
    }
}

#[cfg(test)]
mod tests;
