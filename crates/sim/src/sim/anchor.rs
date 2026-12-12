//! Anchors in a game (`crate::anchor`): the gate's checks ([`Sim::check_anchor`]), the launch ([`Sim::launch_anchor`]),
//! at once in the commands phase (`Ability::PhaseAnchor`), the fizzle ([`Sim::step_anchors`]) and the client's query
//! ([`Sim::anchor_of`]).
//!
//! The gate takes the press for each of its units that may launch now, every one of them launching toward the point
//! (no smart-casting, `systems/controls/selection.md > No smart-casting`). A unit may when
//! - its type has the spell (`UnitDef::spells`, `SpellDef::anchor`), else `Reject::LacksAbility`, and it isn't an
//!   illusion, else `Reject::IllusionsCantCast`;
//! - it can act (`crate::acts::can_act`: not falling, in a Transport's delay, in stasis nor disabled;
//!   `Sim::check_ability`);
//! - its cooldown of the spell isn't under way (`crate::ability_cooldown`), else `Reject::CoolingDown`, then its anchor
//!   isn't in flight, else `Reject::AnchorInFlight`: a launch starts a cooldown, so the first refuses a second launch
//!   but for a cooldown shorter than the flight;
//! - it has the energy the spell costs, else `Reject::NotEnoughEnergy`; one that costs none (`defs::CastCost::Free`)
//!   needs no energy pool.
//!
//! Refused, nothing is spent or started.

use glam::Vec2;

use super::Sim;
use super::gate::Reject;
use crate::ability_cooldown;
use crate::anchor::Anchor;
use crate::defs::{AnchorDef, ObjectKind, SpellKey};
use crate::energy;
use crate::events::SimEvent;
use crate::ids::ObjectId;
use crate::object::Object;

#[cfg(test)]
mod tests;

/// The anchor's launch of type `kind`, if its type has one.
pub(crate) fn def_of(kind: ObjectKind) -> Option<&'static AnchorDef> {
    let unit = kind.def().unit.as_ref()?;
    unit.spells.iter().find_map(|s| s.anchor())
}

/// What `o` would pay to launch its anchor now, energy points, or why it may not (module docs), but for whether it can
/// act, which the gate judges for every ability.
fn may_launch(o: &Object) -> Result<f32, Reject> {
    let def = def_of(o.kind).ok_or(Reject::LacksAbility)?;
    if crate::mirage::is_illusion(o) {
        return Err(Reject::IllusionsCantCast);
    }
    ability_cooldown::ready(o, SpellKey::Anchor)?;
    if o.anchor.is_some() {
        return Err(Reject::AnchorInFlight);
    }
    let capacity = o.def().unit.as_ref().and_then(|unit| unit.beacon_capacity_cost);
    let cost = def.cost.on(capacity).ok_or(Reject::LacksAbility)?;
    if !def.cost.is_free() && !energy::has(o, cost) {
        return Err(Reject::NotEnoughEnergy);
    }
    Ok(cost)
}

impl Sim {
    /// The gate's `Ability::PhaseAnchor` (module docs), of `units`, which have it and can act: those that may launch
    /// now, or the first refusal in id order if none may.
    pub(super) fn check_anchor(&self, units: Vec<ObjectId>) -> Result<Vec<ObjectId>, Reject> {
        let mut refusal = None;
        let mut launching = Vec::new();
        for o in units.iter().filter_map(|id| self.objects.get(id)) {
            match may_launch(o) {
                Ok(_) => launching.push(o.id),
                Err(why) => _ = refusal.get_or_insert(why),
            }
        }
        match launching.is_empty() {
            true => Err(refusal.unwrap_or(Reject::LacksAbility)),
            false => Ok(launching),
        }
    }

    /// `caster` launches its anchor toward `at`, a point on the map, if it may now (module docs): it pays the cost from
    /// its energy, its cooldown starts and its anchor flies (`crate::anchor`), with `SimEvent::AnchorLaunched`; its
    /// orders are kept. Why not, else; nothing is spent or started then.
    pub(super) fn launch_anchor(&mut self, caster: ObjectId, at: Vec2) -> Result<(), Reject> {
        let tick = self.tick;
        let o = self.objects.get_mut(&caster).ok_or(Reject::LacksAbility)?;
        let cost = may_launch(o)?;
        let def = def_of(o.kind).ok_or(Reject::LacksAbility)?;
        if !def.cost.is_free() {
            let pool = o.energy.as_mut().ok_or(Reject::NotEnoughEnergy)?;
            if !energy::spend(pool, energy::units(cost)) {
                return Err(Reject::NotEnoughEnergy);
            }
        }
        ability_cooldown::start(o, SpellKey::Anchor, def.cooldown);
        let anchor = Anchor::launch(def, o.pos, at, tick);
        o.anchor = Some(anchor);
        self.events.push(SimEvent::AnchorLaunched {
            unit: caster,
            from: anchor.from,
            to: anchor.to,
            lands_at: anchor.lands_at,
        });
        Ok(())
    }

    /// The anchors whose flight ends in this tick fizzle (`crate::anchor`), in id order, each with its
    /// `SimEvent::AnchorFizzled`. In the economy phase, so that an anchor is in flight through the commands phase of its
    /// last tick. A caster held off the map (in a carrier, a building or its Tunnel Network: `crate::network::Place`)
    /// keeps its anchor flying, which fizzles at the same tick as on the map
    /// (`systems/mechanics/anchored_teleport.md > Stage 2: teleport`).
    pub(super) fn step_anchors(&mut self) {
        let tick = self.tick;
        let on_map = self.objects.values_mut();
        let held = self.held.values_mut().map(|h| &mut h.object);
        let mut fizzled: Vec<(ObjectId, Vec2)> = Vec::new();
        for o in on_map.chain(held) {
            if let Some(anchor) = o.anchor.filter(|anchor| anchor.lands_at <= tick) {
                o.anchor = None;
                fizzled.push((o.id, anchor.to));
            }
        }
        fizzled.sort_by_key(|&(id, _)| id);
        for (unit, at) in fizzled {
            self.events.push(SimEvent::AnchorFizzled { unit, at });
        }
    }

    /// `unit`'s anchor while one is in flight (`crate::anchor`): where it is in this tick, and the anchor, with where
    /// its flight ends ([`Anchor::to`]) and when ([`Anchor::lands_at`]).
    pub fn anchor_of(&self, unit: ObjectId) -> Option<(Vec2, Anchor)> {
        let anchor = self.objects.get(&unit)?.anchor?;
        Some((anchor.at(self.tick), anchor))
    }
}
