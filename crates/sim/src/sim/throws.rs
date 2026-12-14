//! The gate's checks of a Sonic Grenade throw, and the throws themselves (`crate::sonic_grenade`,
//! `factions/syndicate/units/grenadier.md > Sonic Grenade (ability)`).
//!
//! The gate keeps, of the player's units that cast it, in this order: if none, [`Reject::LacksAbility`]; with its
//! technology gate set and lacked (`core/tech_and_research.md > Tech Gates`), [`Reject::RequiresTech`]; those not in
//! stasis, else [`Reject::InStasis`]; those still carrying a grenade, else [`Reject::NoSonicGrenade`]. The point must
//! be on the map, else [`Reject::OffMap`]; no vision is needed (`systems/mechanics/energy_and_effects.md > Targeted
//! area cast`).

use glam::Vec2;

use super::{Reject, Sim};
use crate::combat::{Projectile, reaches_point, weapons_in_hand};
use crate::defs::AreaAbility;
use crate::elevation::Elevation;
use crate::events::SimEvent;
use crate::ids::{ObjectId, PlayerId};
use crate::orders::{self, OrderKind};
use crate::sonic_grenade;

impl Sim {
    /// Which of `player`'s `units` would throw a Sonic Grenade at `at` (module docs).
    pub(crate) fn check_throw(&self, player: PlayerId, units: &[ObjectId], at: Vec2) -> Result<Vec<ObjectId>, Reject> {
        let units = self.can_throw(player, units)?;
        if !at.is_finite() || !self.map.contains_point(at) {
            return Err(Reject::OffMap);
        }
        Ok(units)
    }

    /// Which of `player`'s `units` would throw a Sonic Grenade now, wherever it is thrown: the gate's checks but the
    /// point's (module docs).
    pub(crate) fn can_throw(&self, player: PlayerId, units: &[ObjectId]) -> Result<Vec<ObjectId>, Reject> {
        let units = self.own_units(player, units, sonic_grenade::throws)?;
        if units.is_empty() {
            return Err(Reject::LacksAbility);
        }
        if let Some(tech) = AreaAbility::SonicGrenade.def().gate
            && !self.player(player).is_some_and(|p| p.has(tech))
        {
            return Err(Reject::RequiresTech(tech));
        }
        let units: Vec<ObjectId> = (units.into_iter())
            .filter(|id| !crate::stasis::holds(&self.objects[id]))
            .collect();
        if units.is_empty() {
            return Err(Reject::InStasis);
        }
        let units: Vec<ObjectId> = (units.into_iter())
            .filter(|id| sonic_grenade::carries(&self.objects[id]))
            .collect();
        if units.is_empty() {
            return Err(Reject::NoSonicGrenade);
        }
        Ok(units)
    }

    /// The step right after phase 5a: each unit whose throw 5a brought to its throw (`orders::throw_grenade`) ends
    /// that order and throws, if it still carries its grenade and its ground weapon reaches the point: the grenade
    /// leaves as that weapon's projectile would (`Projectile::thrown`), its charge spent. Else the order is dropped
    /// with a `SimEvent::OrderDropped`. One scan for them all.
    pub(super) fn step_throws(&mut self, first_new: ObjectId) {
        let throwing: Vec<(ObjectId, Vec2)> = (self.objects.range(..first_new))
            .filter_map(|(&id, o)| orders::throw_grenade::throwing(o).map(|at| (id, at)))
            .collect();
        for (id, at) in throwing {
            let Some(o) = self.objects.get_mut(&id) else {
                continue;
            };
            if let Some(orders) = o.orders.as_mut() {
                orders.current = None;
            }
            let weapons = weapons_in_hand(o);
            let attrs = weapons.ground().filter(|attrs| {
                sonic_grenade::carries(o)
                    && reaches_point(
                        attrs,
                        &crate::shape::Shape::silhouette(o.kind, o.pos, o.facing),
                        Elevation::of_object(&self.map, o),
                        at,
                        Elevation::ground(&self.map, at),
                    )
            });
            let Some(attrs) = attrs else {
                let order = OrderKind::ThrowGrenade { at };
                self.events.push(SimEvent::OrderDropped { unit: id, order });
                continue;
            };
            let grenade = Projectile::thrown(id, o.owner, attrs, o.pos, at, AreaAbility::SonicGrenade, self.tick);
            o.grenade_thrown = true;
            self.events.push(grenade.launched());
            self.projectiles.push(grenade);
        }
    }
}
