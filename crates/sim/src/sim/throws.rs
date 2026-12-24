//! The gate's checks of a grenade's throw, and the throws themselves (`crate::grenades`;
//! `factions/syndicate/units/guard.md > Sonic Grenade (ability)`, `factions/syndicate/units/grenadier.md > EMP Grenade
//! (ability)`).
//!
//! The gate keeps, of the player's units that throw the grenade (a `Command::Cast`'s ability; any one for a
//! `Command::Order` of `OrderKind::ThrowGrenade`, each its own), in this order: if none, [`Reject::LacksAbility`];
//! those whose grenade's structure its owner has in operation (`AbilityDef::requires`, the Vault), else
//! [`Reject::Requires`]; with its technology gate set (`core/tech_and_research.md > Tech Gates`), those whose owner has
//! it, else [`Reject::RequiresTech`]; those not in stasis, else [`Reject::InStasis`]; those not suppressed
//! (`crate::suppress`), else [`Reject::Suppressed`]; those still carrying a grenade, else its own reject
//! (`grenades::spent`). Each refusal is the first unit's. The point must be on the map, else
//! [`Reject::OffMap`]; no vision is needed (`systems/mechanics/energy_and_effects.md > Targeted area cast`).

use glam::Vec2;

use super::{Reject, Sim};
use crate::combat::{Projectile, reaches_point, weapons_in_hand};
use crate::defs::AreaAbility;
use crate::elevation::Elevation;
use crate::events::SimEvent;
use crate::grenades;
use crate::ids::{ObjectId, PlayerId};
use crate::orders::{self, OrderKind};

impl Sim {
    /// Which of `player`'s `units` would throw `ability` (any grenade, each its own, for none) at `at` (module docs).
    pub(crate) fn check_throw(
        &self,
        player: PlayerId,
        units: &[ObjectId],
        ability: Option<AreaAbility>,
        at: Vec2,
    ) -> Result<Vec<ObjectId>, Reject> {
        let units = self.can_throw(player, units, ability)?;
        if !at.is_finite() || !self.map.contains_point(at) {
            return Err(Reject::OffMap);
        }
        Ok(units)
    }

    /// Which of `player`'s `units` would throw `ability` (any grenade, each its own, for none) now, wherever it is
    /// thrown: the gate's checks but the point's (module docs).
    pub(crate) fn can_throw(
        &self,
        player: PlayerId,
        units: &[ObjectId],
        ability: Option<AreaAbility>,
    ) -> Result<Vec<ObjectId>, Reject> {
        let units = self.own_units(player, units, |o| {
            grenades::thrown(o).is_some_and(|thrown| ability.is_none_or(|ability| thrown == ability))
        })?;
        let grenade = |id: &ObjectId| grenades::thrown(&self.objects[id]).expect("a thrower");
        // Each grenade's gates, judged once.
        let mut gates: Vec<(AreaAbility, Result<(), Reject>)> = Vec::new();
        for ability in units.iter().map(grenade) {
            if !gates.iter().any(|&(judged, _)| judged == ability) {
                gates.push((ability, self.grenade_allowed(player, ability)));
            }
        }
        let gate = |id: &ObjectId| {
            (gates.iter())
                .find(|&&(judged, _)| judged == grenade(id))
                .map(|(_, gate)| *gate)
        };
        let units = keep(units, |id| gate(id).unwrap_or(Err(Reject::LacksAbility)))?;
        let units = keep(units, |id| match crate::stasis::holds(&self.objects[id]) {
            true => Err(Reject::InStasis),
            false => Ok(()),
        })?;
        let units = keep(units, |id| crate::suppress::may_cast(&self.objects[id]))?;
        keep(units, |id| match grenades::carries(&self.objects[id]) {
            true => Ok(()),
            false => Err(grenades::spent(grenade(id))),
        })
    }

    /// Whether `player` may throw `ability` now, whatever its units carry: its structure in operation
    /// (`AbilityDef::requires`, `crate::tech::counts`), then its technology (module docs).
    fn grenade_allowed(&self, player: PlayerId, ability: AreaAbility) -> Result<(), Reject> {
        let def = ability.def();
        if let Some(kind) = def.requires {
            self.check_requires(player, [kind])?;
        }
        if let Some(tech) = def.gate
            && !self.player(player).is_some_and(|p| p.has(tech))
        {
            return Err(Reject::RequiresTech(tech));
        }
        Ok(())
    }

    /// The step right after phase 5a: each unit whose throw 5a brought to its throw (`orders::throw_grenade`) ends
    /// that order and throws, if it still carries its grenade, isn't suppressed (`crate::suppress`), its owner may
    /// throw it (`AbilityDef::requires`, its technology) and its ground weapon reaches the point: its grenade leaves at
    /// its def's speed (`Projectile::thrown`), its charge spent. Else the order is dropped with a
    /// `SimEvent::OrderDropped`. One scan for them all.
    pub(super) fn step_throws(&mut self, first_new: ObjectId) {
        let throwing: Vec<(ObjectId, Vec2)> = (self.objects.range(..first_new))
            .filter_map(|(&id, o)| orders::throw_grenade::throwing(o).map(|at| (id, at)))
            .collect();
        for (id, at) in throwing {
            let Some(o) = self.objects.get(&id) else {
                continue;
            };
            let allowed = |ability: &AreaAbility| match o.owner {
                Some(owner) => self.grenade_allowed(owner, *ability).is_ok(),
                None => false,
            };
            let able = grenades::carries(o) && crate::suppress::may_cast(o).is_ok();
            let grenade = grenades::thrown(o).filter(|_| able).filter(allowed);
            let Some(o) = self.objects.get_mut(&id) else {
                continue;
            };
            if let Some(orders) = o.orders.as_mut() {
                orders.current = None;
            }
            let weapons = weapons_in_hand(o);
            let attrs = weapons.ground().filter(|attrs| {
                reaches_point(
                    attrs,
                    &crate::shape::Shape::silhouette(o.kind, o.pos, o.facing),
                    Elevation::of_object(&self.map, o),
                    at,
                    Elevation::ground(&self.map, at),
                )
            });
            let (Some(ability), Some(attrs)) = (grenade, attrs) else {
                let order = OrderKind::ThrowGrenade { at };
                self.events.push(SimEvent::OrderDropped { unit: id, order });
                continue;
            };
            let grenade = Projectile::thrown(id, o.owner, attrs, o.pos, at, ability, self.tick);
            o.grenade_thrown = true;
            self.events.push(grenade.launched());
            self.projectiles.push(grenade);
        }
    }

    /// A disabling grenade's burst at `at` (`crate::grenades`), once phase 5e's dead are gone: every unit that can be
    /// disabled (`disabled::can_be`) whose centre is in `ability`'s circle, `wider` grid units wider than its def's
    /// (`Effect::Radius`), whoever owns it, seen or not, is disabled for its duration (`Sim::disable_for`), in id order.
    pub(super) fn disable_round(&mut self, ability: AreaAbility, at: Vec2, wider: f32) {
        let reached: Vec<ObjectId> = (self.objects.values())
            .filter(|o| crate::disabled::can_be(o) && crate::buffs::in_wider_circle(ability, wider, at, o.pos))
            .map(|o| o.id)
            .collect();
        for id in reached {
            self.disable_for(id, ability.duration());
        }
    }
}

/// The units of `units` that `judge` lets through, in their order; if none, the first one's refusal.
fn keep(units: Vec<ObjectId>, judge: impl Fn(&ObjectId) -> Result<(), Reject>) -> Result<Vec<ObjectId>, Reject> {
    let first = units.first().map(&judge);
    let kept: Vec<ObjectId> = units.into_iter().filter(|id| judge(id).is_ok()).collect();
    match first {
        Some(Err(reject)) if kept.is_empty() => Err(reject),
        None => Err(Reject::LacksAbility),
        _ => Ok(kept),
    }
}
