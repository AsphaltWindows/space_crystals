//! Targeted unit casts in a game (`systems/mechanics/energy_and_effects.md > Cast archetypes > Targeted unit cast`;
//! `defs::OnUnitDef`): the gate's checks ([`Sim::check_cast_on`]), the cast ([`Sim::cast_on`]) and the step that casts
//! the orders phase 5a brought to their cast ([`Sim::step_casts`], `orders::cast_on`, and the targeted direction
//! casts', `orders::cast_toward`).
//!
//! **At once or an order** ([`Sim::casts_at_once`], the one rule of the targeted unit and direction casts;
//! `systems/mechanics/energy_and_effects.md > Cast source (like a turret)`): a caster casts from a cast source with its
//! CastArc (`ObjectDef::cast_arc`, a full turn unless its type gives a narrower one). A cast given without Shift that it
//! can aim within its CastArc ([`within_cast_arc`]), at a target within range (a direction cast has none), while what
//! it is doing isn't a cast order, is made at once, its orders kept; else it is given as its order, which replaces its
//! others and leaves it standing after the cast. A unit cast's order closes in to its range and doesn't turn: every
//! caster of one has a full CastArc. **Placeholder (not in the design: no such caster with a narrower arc)**. A cast
//! source with a turn rate turns to face the target first, the cast made at once waiting meanwhile, its caster's
//! orders kept while the target stays within range, and given as its order once the target leaves it
//! ([`Sim::cast_at_once`], [`Sim::step_cast_sources`]; `crate::cast_source`).
//!
//! The gate takes a cast on `target` from the first of the units, in id order, whose type has the cast
//! (`UnitDef::spells`, `SpellDef::on_unit`), else [`Reject::LacksAbility`], not an illusion, else
//! [`Reject::IllusionsCantCast`], that may cast it on `target` now: one cast a press, by one caster
//! (`systems/controls/selection.md > No smart-casting`). It may when
//! - `target` is a unit on the map, not a building; its owner's own unit, or, for a cast on any unit, another player's
//!   unit that its owner sees now, detected if it is hidden (`PlayerVision::object_box_state`; the vision the last
//!   tick left), and for a cast on enemies only (`CastTargets::Enemy`), only that; and, for a cost by
//!   BeaconCapacityCost, a unit with one (`defs::CastCost`); else [`Reject::InvalidCastTarget`], as for a unit its
//!   effect doesn't take (`crate::transport::takes`, `crate::overcharge::takes`, `crate::disable::takes`), but for a
//!   unit in stasis, which no cast affects, [`Reject::TargetInStasis`] (`crate::stasis::untouched`), one in a
//!   Transport's delay that a Stasis is aimed at, [`Reject::TargetBeingTransported`] (`crate::stasis::takes`), and one
//!   disabled already that a Disable is aimed at, [`Reject::TargetDisabled`] (`crate::disable::takes`);
//! - its owner has the technology the cast needs, if it needs one (`OnUnitDef::gate`), else [`Reject::RequiresTech`],
//!   judged again at a queued step's turn;
//! - it isn't suppressed (`crate::suppress`), else [`Reject::Suppressed`]; its cooldown of the cast isn't under way
//!   (`crate::ability_cooldown`), else [`Reject::CoolingDown`]; and it has the energy the cast costs on `target`, else
//!   [`Reject::NotEnoughEnergy`]: each at the press, but for a queued step, judged at its turn
//!   (`systems/mechanics/energy_and_effects.md > Queueing`). A cast that costs no energy
//!   (`defs::CastCost::Free`) needs no energy pool, and checks and spends none.
//!
//! The cast starts its cooldown (`crate::ability_cooldown::start`), at once or when its order reaches it; a refused
//! or dropped cast starts none.
//!
//! Refused, nothing is spent: the unavailable-command feedback (`systems/controls/interface.md > Pressing an unavailable
//! command`). The range isn't the gate's: a caster out of range is given the cast as its order, and closes in first
//! (`orders::cast_on`).

use glam::Vec2;

use super::Sim;
use super::gate::{Checked, Reject};
use crate::ability_cooldown;
use crate::cast_source::{self, PendingCast};
use crate::command::Ability;
use crate::defs::{
    AbilityArea, AreaAbility, CastTargets, ObjectKind, OnSelfEffect, OnUnitDef, OnUnitEffect, SpellDef, SpellKey,
    TurretAttrs,
};
use crate::energy;
use crate::events::SimEvent;
use crate::ids::ObjectId;
use crate::math::{self, TAU};
use crate::orders::{self, OrderKind};
use crate::shape::Shape;
use crate::units::SU_PER_GU;

/// The targeted unit cast whose effect is `spell` of type `kind`, if its type has one.
pub(crate) fn def_of(kind: ObjectKind, spell: OnUnitEffect) -> Option<&'static OnUnitDef> {
    let unit = kind.def().unit.as_ref()?;
    unit.spells.iter().find_map(|s| s.on_unit(spell))
}

/// Whether a cast by a caster of type `kind` at `pos` facing `facing`, aimed at `at`, is aimed within its CastArc
/// (module docs; `ObjectDef::cast_arc`): the direction to `at` within half the arc of its facing, bounds included.
/// Always for a full turn, and for a point at `pos`, which names no direction: the facing's, as the cast takes then
/// (`crate::suppress`).
pub(crate) fn within_cast_arc(kind: ObjectKind, pos: Vec2, facing: f32, at: Vec2) -> bool {
    let arc = kind.def().cast_arc;
    let to = at - pos;
    arc >= TAU || to == Vec2::ZERO || math::wrap_angle(math::vector_angle(to) - facing).abs() <= arc / 2.0
}

impl Sim {
    /// The gate's checks of a cast of `spell` on `target` by one of `units`, the player's own (module docs): the one
    /// that casts it. `now`: whether its Suppress, its cooldown and energy are judged now.
    pub(crate) fn check_cast_on(
        &self,
        units: &[ObjectId],
        spell: OnUnitEffect,
        target: ObjectId,
        now: bool,
    ) -> Result<ObjectId, Reject> {
        let is_spell = |s: &SpellDef| s.on_unit(spell).is_some();
        let mut casters = self.check_caster(units.to_vec(), is_spell)?;
        casters.sort_unstable();
        let mut refusal = Reject::InvalidCastTarget;
        for caster in casters {
            match self.may_cast_on(caster, spell, target, now) {
                Ok(_) => return Ok(caster),
                // A caster that takes the target but lacks the energy, or waits out its cooldown, names the refusal.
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
        let at = self.objects.get(&target).map_or(Vec2::ZERO, |t| t.pos);
        if self.casts_at_once(caster, at, self.in_cast_range(caster, spell, target)) {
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

    /// What `caster` would pay to cast `spell` on `target` now, energy points, or why it may not (module docs; its
    /// Suppress, the cooldown and the energy only if `now`).
    fn may_cast_on(&self, caster: ObjectId, spell: OnUnitEffect, target: ObjectId, now: bool) -> Result<f32, Reject> {
        let o = self.objects.get(&caster).ok_or(Reject::LacksAbility)?;
        let def = def_of(o.kind, spell).ok_or(Reject::LacksAbility)?;
        if let Some(tech) = def.gate
            && !(o.owner.and_then(|p| self.player(p))).is_some_and(|p| p.has(tech))
        {
            return Err(Reject::RequiresTech(tech));
        }
        if now {
            crate::suppress::may_cast(o)?;
            ability_cooldown::ready(o, SpellKey::OnUnit(spell))?;
        }
        let t = self.objects.get(&target).ok_or(Reject::InvalidCastTarget)?;
        let unit = t.def().unit.as_ref().ok_or(Reject::InvalidCastTarget)?;
        let own = o.owner.is_some() && t.owner == o.owner;
        let sees = || o.owner.is_some_and(|player| self.vision.sees(player, t));
        if !own && (def.targets == CastTargets::Own || !sees()) {
            return Err(Reject::InvalidCastTarget);
        }
        if def.targets == CastTargets::Enemy && (own || t.owner.is_none()) {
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
            OnUnitEffect::Disable => crate::disable::takes(def, t).map(|()| true)?,
        };
        if !takes {
            return Err(Reject::InvalidCastTarget);
        }
        let cost = (def.cost.on(unit.beacon_capacity_cost)).ok_or(Reject::InvalidCastTarget)?;
        if now && !def.cost.is_free() && !energy::has(o, cost) {
            return Err(Reject::NotEnoughEnergy);
        }
        Ok(cost)
    }

    /// Whether a targeted cast aimed at `at` given without Shift is cast at once, `caster`'s orders kept, rather than
    /// given as its order, which replaces them and leaves it standing after the cast (module docs, the one rule;
    /// `systems/mechanics/energy_and_effects.md > Cast archetypes > Targeted unit cast`, Casting and the caster's
    /// orders, and `systems/mechanics/energy_and_effects.md > Cast archetypes > Targeted direction cast`): when it is
    /// aimed within its CastArc from where the caster is and the way it faces, as the last tick left them
    /// ([`within_cast_arc`]), its target is within range (`in_range`), and what the caster is doing isn't a cast order.
    /// Replacing a cast order, the new cast is still made in the same tick when it may be (`orders::cast_on`, `orders::cast_toward`, `Sim::step_casts`).
    pub(super) fn casts_at_once(&self, caster: ObjectId, at: Vec2, in_range: bool) -> bool {
        let Some(o) = self.objects.get(&caster) else {
            return false;
        };
        let casting = (o.orders.as_ref().and_then(|orders| orders.current.as_ref())).is_some_and(|active| {
            matches!(
                active.order.kind,
                OrderKind::CastOn { .. } | OrderKind::CastToward { .. }
            )
        });
        !casting && in_range && within_cast_arc(o.kind, o.pos, o.facing, at)
    }

    /// Whether `target` is within `caster`'s range for `spell`, from its centre (`defs::OnUnitDef::range`): always for
    /// a cast without one.
    fn in_cast_range(&self, caster: ObjectId, spell: OnUnitEffect, target: ObjectId) -> bool {
        let (Some(o), Some(t)) = (self.objects.get(&caster), self.objects.get(&target)) else {
            return false;
        };
        let Some(def) = def_of(o.kind, spell) else {
            return false;
        };
        def.range
            .is_none_or(|range| Shape::on_map(o, &self.map).range_to(&Shape::on_map(t, &self.map)) <= range * SU_PER_GU)
    }

    /// `caster` casts `spell` on `target`, if it may now and the target is within range (module docs): it pays the
    /// cost from its energy, its cooldown starts, and the effect applies, with its `SimEvent::CastOn`. Why not, else;
    /// nothing is spent or started then.
    pub(super) fn cast_on(&mut self, caster: ObjectId, spell: OnUnitEffect, target: ObjectId) -> Result<(), Reject> {
        let cost = self.may_cast_on(caster, spell, target, true)?;
        if !self.in_cast_range(caster, spell, target) {
            return Err(Reject::InvalidCastTarget);
        }
        let Some(def) = (self.objects.get(&caster)).and_then(|o| def_of(o.kind, spell)) else {
            return Err(Reject::LacksAbility);
        };
        let Some(o) = self.objects.get_mut(&caster) else {
            return Err(Reject::LacksAbility);
        };
        if !def.cost.is_free() {
            let Some(pool) = o.energy.as_mut() else {
                return Err(Reject::NotEnoughEnergy);
            };
            if !energy::spend(pool, energy::units(cost)) {
                return Err(Reject::NotEnoughEnergy);
            }
        }
        ability_cooldown::start(o, SpellKey::OnUnit(spell), def.cooldown);
        let (time, amount) = (def.time, def.amount);
        self.events.push(SimEvent::CastOn { caster, target, spell });
        match spell {
            // The event is all of it (`OnUnitEffect::Mark`).
            OnUnitEffect::Mark => {}
            OnUnitEffect::Transport => self.freeze(caster, target, time),
            OnUnitEffect::Overcharge => self.overcharge(target, amount, time),
            OnUnitEffect::Stasis => self.stasis(target, time),
            OnUnitEffect::Disable => self.disable(caster, target, time),
        }
        Ok(())
    }

    /// A cast of `spell` on `target` made at once by `caster`, its orders kept (`Sim::use_ability`; the gate took it:
    /// within range, with the energy): it goes off now, unless the caster's cast source has a turn rate and doesn't
    /// face the target yet; then it waits as the source's pending cast (`crate::cast_source`). Either way it replaces
    /// a cast that waited.
    pub(super) fn cast_at_once(&mut self, caster: ObjectId, spell: OnUnitEffect, target: ObjectId) {
        let waits = self.source_faces(caster, target) == Some(false);
        if let Some(o) = self.objects.get_mut(&caster)
            && (waits || o.cast_source.is_some())
        {
            o.cast_source.get_or_insert_default().pending = waits.then_some(PendingCast { spell, target });
        }
        if !waits {
            let _ = self.cast_on(caster, spell, target);
        }
    }

    /// Whether the cast source with a turn rate of `caster` faces `target` now (`crate::cast_source::faces`), as the
    /// last tick and this one's turn left them; `None` for a caster without one, or with `target` gone.
    fn source_faces(&self, caster: ObjectId, target: ObjectId) -> Option<bool> {
        let o = self.objects.get(&caster)?;
        cast_source::attrs_of(o.kind)?;
        let t = self.objects.get(&target)?;
        let (from, to) = (Shape::on_map(o, &self.map), Shape::on_map(t, &self.map));
        Some(cast_source::faces(&from, cast_source::facing(o), &to))
    }

    /// The step right after phase 5a, before the casts' ([`Self::step_casts`]): each caster whose cast source has a
    /// turn rate and that can act turns it toward what it aims at (`crate::cast_source`), else back to its front
    /// (`cast_source::rest`), and its pending cast goes off once the source faces its target. A pending cast that may
    /// not be made now is dropped first, with a `SimEvent::OrderDropped`, the refusal feedback; one whose target is out
    /// of range is given as the caster's cast order instead, replacing its orders, and aimed at in this tick still: the
    /// order starts in the next tick's phase 5a.
    pub(super) fn step_cast_sources(&mut self, first_new: ObjectId) {
        let casters: Vec<(ObjectId, TurretAttrs)> = (self.objects.range(..first_new))
            .filter_map(|(&id, o)| {
                let attrs = cast_source::attrs_of(o.kind)?;
                crate::acts::can_act(o).then_some((id, attrs))
            })
            .collect();
        for (id, attrs) in casters {
            let mut pending = (self.objects.get(&id)).and_then(|o| o.cast_source?.pending);
            let mut ordered = None;
            if let Some(PendingCast { spell, target }) = pending {
                let refused = self.may_cast_on(id, spell, target, true).is_err();
                if refused || !self.in_cast_range(id, spell, target) {
                    if let Some(source) = self.objects.get_mut(&id).and_then(|o| o.cast_source.as_mut()) {
                        source.pending = None;
                    }
                    let order = OrderKind::CastOn { spell, target };
                    if refused {
                        self.events.push(SimEvent::OrderDropped { unit: id, order });
                    } else {
                        self.give_order(&[id], order, false);
                        ordered = Some(target);
                    }
                    pending = None;
                }
            }
            let Some(o) = self.objects.get(&id) else {
                continue;
            };
            let aim = (pending.map(|cast| cast.target).or(ordered)).or_else(|| orders::cast_on::target(o));
            let seen = |t: &&crate::object::Object| o.owner.is_some_and(|player| self.vision.sees(player, t));
            let Some(shape) =
                (aim.and_then(|t| self.objects.get(&t)).filter(seen)).map(|t| Shape::on_map(t, &self.map))
            else {
                if let Some(source) = self.objects.get_mut(&id).and_then(|o| o.cast_source.as_mut()) {
                    cast_source::rest(source, &attrs);
                }
                continue;
            };
            let (facing, pos) = (o.facing, o.pos);
            if let Some(o) = self.objects.get_mut(&id) {
                let source = o.cast_source.get_or_insert_default();
                crate::combat::turret::turn(&mut source.facing, &attrs, facing, pos, &shape);
            }
            if let Some(PendingCast { spell, target }) = pending
                && self.source_faces(id, target) == Some(true)
            {
                if let Some(source) = self.objects.get_mut(&id).and_then(|o| o.cast_source.as_mut()) {
                    source.pending = None;
                }
                // Judged above: it may be made now, within range.
                let _ = self.cast_on(id, spell, target);
            }
        }
    }

    /// The step right after phase 5a: each unit whose queued Mirage, cast on itself, anchor launch or teleport 5a
    /// started (`orders::mirage`, `orders::cast_self`, `orders::anchor`), or whose targeted unit or direction cast 5a
    /// brought to its cast (`orders::cast_on`, `orders::cast_toward`), ends that order and casts it, if it may now
    /// (its cooldown and its energy judged here, by the cast's own check), but for a targeted unit cast that waits for
    /// a cast source with a turn rate not facing its target yet ([`Self::step_cast_sources`]), which stands on, or
    /// drops it with a `SimEvent::OrderDropped`, the refusal feedback, nothing spent or started. Its queued orders go
    /// on from the next tick, but for those behind a Stasis on itself that went off, which its stasis drops
    /// (`Sim::stasis`). A cast but Refract ends the unit's Refract (`crate::refract`). One scan for them all.
    pub(super) fn step_casts(&mut self, first_new: ObjectId) {
        let casting: Vec<(ObjectId, Casting)> = (self.objects.range(..first_new))
            .filter_map(|(&id, o)| {
                if orders::mirage::casting(o) {
                    return Some((id, Casting::Mirage));
                }
                let on = orders::cast_on::casting(o).map(|(spell, target)| Casting::On(spell, target));
                let toward = || orders::cast_toward::casting(o).map(|(ability, at)| Casting::Toward(ability, at));
                let on_self = || orders::cast_self::casting(o).map(Casting::OnSelf);
                let anchor = || orders::anchor::casting(o).map(Casting::Anchor);
                (on.or_else(toward).or_else(on_self).or_else(anchor)).map(|cast| (id, cast))
            })
            .collect();
        for (id, cast) in casting {
            if let Casting::Mirage = cast {
                self.step_mirage(id);
                continue;
            }
            if let Casting::On(spell, target) = cast
                && self.source_faces(id, target) == Some(false)
                && self.may_cast_on(id, spell, target, true).is_ok()
                && self.in_cast_range(id, spell, target)
            {
                continue;
            }
            if let Some(orders) = self.objects.get_mut(&id).and_then(|o| o.orders.as_mut()) {
                orders.current = None;
            }
            let refracts = matches!(cast, Casting::OnSelf(OnSelfEffect::Refract));
            let dropped = match cast {
                Casting::On(spell, target) => {
                    (self.cast_on(id, spell, target).is_err()).then_some(OrderKind::CastOn { spell, target })
                }
                Casting::Toward(ability, at) => {
                    (!self.cast_toward(id, ability, at)).then_some(OrderKind::CastToward { ability, at })
                }
                Casting::OnSelf(spell) => (self.cast_self(id, spell).is_err()).then_some(OrderKind::CastSelf { spell }),
                Casting::Anchor(Some(at)) => {
                    (self.launch_anchor(id, at).is_err()).then_some(OrderKind::PhaseAnchor { at })
                }
                Casting::Anchor(None) => (self.phase_shift(id).is_err()).then_some(OrderKind::PhaseShift),
                Casting::Mirage => None,
            };
            match dropped {
                Some(order) => self.events.push(SimEvent::OrderDropped { unit: id, order }),
                // Another ability used ends a Refract (`crate::refract`).
                None if !refracts => {
                    if let Some(o) = self.objects.get_mut(&id) {
                        crate::refract::end(o, crate::refract::RefractEnd::Ability, &mut self.events);
                    }
                }
                None => {}
            }
        }
    }

    /// `caster`'s targeted direction cast of `ability` toward `at`, or its cast round it, at its order's turn
    /// (`orders::cast_toward`): whether it cast it, if it may now (`Sim::can_cast`: its energy, judged now) and, for a
    /// direction cast, `at` is within its CastArc.
    fn cast_toward(&mut self, caster: ObjectId, ability: AreaAbility, at: Vec2) -> bool {
        let Some(o) = self.objects.get(&caster) else {
            return false;
        };
        let may = (o.owner).is_some_and(|player| self.can_cast(player, &[caster], ability).is_ok());
        let aimed = match ability.def().area {
            AbilityArea::Toward { .. } => within_cast_arc(o.kind, o.pos, o.facing, at),
            _ => true,
        };
        if !may || !aimed {
            return false;
        }
        self.cast(caster, ability, at);
        true
    }
}

/// What a unit's current order brings it to cast in the step after phase 5a (`Sim::step_casts`).
enum Casting {
    /// Its queued Mirage.
    Mirage,
    /// Its targeted unit cast of the spell on the target.
    On(OnUnitEffect, ObjectId),
    /// Its targeted direction cast of the ability toward the point, or its cast round it.
    Toward(AreaAbility, Vec2),
    /// Its queued cast on itself.
    OnSelf(OnSelfEffect),
    /// Its queued anchor launch toward the point, or with none its teleport to its anchor.
    Anchor(Option<Vec2>),
}

#[cfg(test)]
mod tests;
