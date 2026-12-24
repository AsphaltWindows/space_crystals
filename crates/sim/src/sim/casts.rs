//! The casts of the area abilities (`Command::Cast`; `factions/cults/structures/shrine.md >
//! Abilities`): the gate's checks ([`Sim::check_cast`]), the part of them the panel greys Q and W by
//! ([`Sim::can_cast`]), and the cast, in the commands phase ([`Sim::cast`]), whose buffs are `crate::buffs`'.
//! The Prayer-mobile's Inspire and Suppress are casts too (`AbilityArea`): Inspire round it, which its R sends at once
//! (instant, no target), and Suppress toward the point its F is aimed at (a targeted direction cast, `crate::suppress`):
//! aimed within its CastArc it is cast at once, else the gate gives it as its order (`orders::cast_toward`), cast at
//! the order's turn (`Sim::step_casts`). Shift-queued, either is that order, a `Command::Order` of it, cast at its turn
//! with the energy then, else dropped (`systems/mechanics/energy_and_effects.md > Queueing`); a structure has no queue,
//! and its casts are only this command's. So is the Radar Station's Scan, free but on a
//! cooldown (`crate::cooldown`), cast at any point of the map, whose effect is sight (`crate::vision::scans`).
//!
//! The gate takes a cast when:
//! - one of the casters, the player's, casts the ability (`StructureDef::abilities`; a unit's spells,
//!   `SpellDef::Cast`), else [`Reject::LacksAbility`];
//! - one of those is not a unit in stasis (`crate::stasis`), else [`Reject::InStasis`];
//! - one of those is in operation (`Object::is_operational`), not a site, else [`Reject::UnderConstruction`];
//! - one of those is not suppressed (`crate::suppress`), else [`Reject::Suppressed`];
//! - one of those has the energy it costs (`factions/cults/structures/shrine.md > Abilities`; a free ability, Scan's,
//!   costs none), else [`Reject::NotEnoughEnergy`], and waits out no cooldown (`Object::cooldown`), else
//!   [`Reject::CoolingDown`]: the first such one in id order casts (each press casts from one caster: the client sends
//!   it to the one Shrine, Prayer-mobile or Radar Station of the ActiveGroup). **Placeholder (not in the design: a
//!   command naming several casters)**;
//! - its point is finite, else [`Reject::OffMap`], and, for an ability cast at a point (the Shrine's), on the map,
//!   else [`Reject::OffMap`], and the player sees it now, as the last tick left their vision
//!   (`factions/cults/structures/shrine.md > Abilities`): the point must be one the player currently has vision of, as
//!   a Place is judged by knowledge: its tile is Visible, else [`Reject::OutOfSight`].
//!   Scan's point is anywhere on the map, seen or not (a left-click on any point of the map;
//!   `AbilityArea::AnyPoint`), else [`Reject::OffMap`].
//!   An ability cast round its caster takes its area from the caster, where the last tick left it, and the command's
//!   point names nothing: the client sends the caster's position. A direction cast's point (Suppress's) sets its
//!   direction only, its facing for a point at its centre: it need be neither on the map nor seen.
//!
//! "No cooldowns": a Shrine with the energy casts again in the next tick, or the same one; so does a
//! Prayer-mobile (`factions/cults/units/prayer_mobile.md > Placeholder stats` gives none). A Radar Station
//! casts again once its cooldown is over (`crate::cooldown`).

use glam::Vec2;

use super::Sim;
use super::gate::{Checked, Reject};
use crate::augmentation::Research;
use crate::buffs;
use crate::cooldown;
use crate::defs::{AbilityArea, AreaAbility, BuffEffect};
use crate::energy;
use crate::events::SimEvent;
use crate::ids::{ObjectId, PlayerId};
use crate::object::Object;
use crate::units::TilePos;
use crate::vision::{Scan, VisibilityState};

impl Sim {
    /// Which of `player`'s `casters` would cast `ability` now, wherever it is cast (module docs: the gate's checks but
    /// the point's): the first in id order that casts it, in operation, not suppressed, with the energy it costs and no
    /// cooldown to wait out. What the panel greys the Shrine's Q and W by, the
    /// Prayer-mobile's R and F and the Radar Station's Q, and why it would refuse: [`Reject::CoolingDown`] if
    /// one has the energy but waits, else [`Reject::NotEnoughEnergy`].
    pub fn can_cast(&self, player: PlayerId, casters: &[ObjectId], ability: AreaAbility) -> Result<ObjectId, Reject> {
        // A thrown one is the throw's to judge (`sim/throws.rs`): no energy or cooldown, a grenade carried.
        if let AbilityArea::Thrown = ability.def().area {
            return self.can_throw(player, casters, Some(ability)).map(|units| units[0]);
        }
        let casters = self.own_units(player, casters, |o| buffs::casts(o, ability))?;
        let Some(&first) = casters.first() else {
            return Err(Reject::LacksAbility);
        };
        // A unit in stasis casts nothing (`crate::stasis`): left out, the cast refused if every caster is in stasis.
        let casters: Vec<ObjectId> = (casters.into_iter())
            .filter(|id| !crate::stasis::holds(&self.objects[id]))
            .collect();
        if casters.is_empty() {
            return Err(Reject::InStasis);
        }
        let operational: Vec<&Object> = (casters.iter())
            .map(|id| &self.objects[id])
            .filter(|o| o.is_operational())
            .collect();
        if operational.is_empty() {
            return Err(Reject::UnderConstruction(first));
        }
        // A suppressed unit casts nothing (`crate::suppress`): left out, the cast refused if every caster is.
        let operational: Vec<&Object> = (operational.into_iter())
            .filter(|o| crate::suppress::may_cast(o).is_ok())
            .collect();
        if operational.is_empty() {
            return Err(Reject::Suppressed);
        }
        // Its technology gate (`AbilityDef::gate`, `core/tech_and_research.md > Tech Gates`): the Shrine's Empowerment.
        if let Some(tech) = ability.def().gate
            && !self.player(player).is_some_and(|p| p.has(tech))
        {
            return Err(Reject::RequiresTech(tech));
        }
        let cost = ability.def().cost;
        // A free ability, Scan's, needs no energy pool.
        let paid = |o: &Object| cost <= 0.0 || energy::has(o, cost);
        if let Some(o) = operational.iter().find(|o| paid(o) && cooldown::ready(o)) {
            return Ok(o.id);
        }
        Err(if operational.iter().any(|o| paid(o)) {
            Reject::CoolingDown
        } else {
            Reject::NotEnoughEnergy
        })
    }

    /// The gate's checks of `player`'s cast of `ability` at `at` by one of `casters` (module docs).
    pub(super) fn check_cast(
        &self,
        player: PlayerId,
        casters: &[ObjectId],
        ability: AreaAbility,
        at: Vec2,
    ) -> Result<Checked, Reject> {
        // A thrown one is an order to every caster that may throw it, each walking into range first
        // (`sim/throws.rs`, `orders::throw_grenade`).
        if let AbilityArea::Thrown = ability.def().area {
            return Ok(Checked::Order {
                units: self.check_throw(player, casters, Some(ability), at)?,
                kind: crate::orders::OrderKind::ThrowGrenade { at },
                queue: false,
            });
        }
        let caster = self.can_cast(player, casters, ability)?;
        if !at.is_finite() {
            return Err(Reject::OffMap);
        }
        match ability.def().area {
            AbilityArea::AtPoint => {
                if !self.map.contains_point(at) {
                    return Err(Reject::OffMap);
                }
                if !self.sees_point(player, at) {
                    return Err(Reject::OutOfSight);
                }
            }
            // Scan's: any point on the map.
            AbilityArea::AnyPoint => {
                if !self.map.contains_point(at) {
                    return Err(Reject::OffMap);
                }
            }
            AbilityArea::AroundCaster | AbilityArea::Thrown => {}
            // Aimed at the point, which sets the direction only: at once within its CastArc, else its order
            // (`Sim::casts_at_once`, `orders::cast_toward`).
            AbilityArea::Toward { .. } => {
                if !self.casts_at_once(caster, at, true) {
                    return Ok(Checked::Order {
                        units: vec![caster],
                        kind: crate::orders::OrderKind::CastToward { ability, at },
                        queue: false,
                    });
                }
            }
        }
        Ok(Checked::Cast { caster, ability, at })
    }

    /// Whether `player` sees the point `at` now, as the gate judges a cast's point (module docs): on the map, on a tile
    /// Visible to them as the last tick left their vision. What the
    /// client's cast cursor shows by, and its click is taken by.
    pub fn sees_point(&self, player: PlayerId, at: Vec2) -> bool {
        self.map.contains_point(at) && self.vision.state(player, TilePos::containing(at)) == VisibilityState::Visible
    }

    /// `caster` casts `ability` at `at`, as the gate passed it: it pays the energy, and the units in its area get the
    /// buff (`crate::buffs::give`), in the commands phase, where the last tick left them: the circle round `at`, or
    /// round the caster or ahead of its facing (module docs), where the last tick left it. An ability
    /// with a cooldown starts its caster's (`crate::cooldown`), from this tick; Scan's sight is its owner's scan of the
    /// circle round `at` for its duration, which phase 5f of this tick stamps (`crate::vision::scans`).
    pub(super) fn cast(&mut self, caster: ObjectId, ability: AreaAbility, at: Vec2) {
        let def = ability.def();
        let Some(o) = self.objects.get_mut(&caster) else {
            return;
        };
        let (pos, facing) = (o.pos, o.facing);
        let Some(owner) = o.owner else {
            return;
        };
        // The gate passed it with the energy (`energy::has`): it pays it all. A free one pays nothing.
        if def.cost > 0.0 {
            let Some(energy) = o.energy.as_mut() else {
                return;
            };
            if !energy::spend(energy, energy::units(def.cost)) {
                return;
            }
        }
        if ability.cooldown() > 0 {
            o.cooldown = Some(cooldown::start(ability.cooldown()));
        }
        // Suppress's arc is centred on the direction to its point, its facing for a point at its centre.
        let facing = match def.area {
            AbilityArea::Toward { .. } if at != pos => crate::math::vector_angle(at - pos),
            _ => facing,
        };
        let at = match def.area {
            AbilityArea::AtPoint | AbilityArea::AnyPoint | AbilityArea::Thrown => at,
            AbilityArea::AroundCaster | AbilityArea::Toward { .. } => pos,
        };
        // Its circle, as wide as its owner's research makes it (`crate::tech_effects::radius`).
        let wider = crate::tech_effects::radius(Research::new(&self.players), Some(owner), ability);
        match def.effect {
            BuffEffect::Sight => {
                let scan = Scan {
                    at,
                    radius: def.radius,
                    until: self.tick.saturating_add(ability.duration()),
                };
                self.vision.scan(owner, scan);
            }
            // No buff: the units in its circle are disabled (`crate::grenades`).
            BuffEffect::Disable => self.disable_round(ability, at, wider),
            BuffEffect::Health { .. }
            | BuffEffect::Energy { .. }
            | BuffEffect::Inspire { .. }
            | BuffEffect::HoldFire
            | BuffEffect::Slow { .. } => {
                buffs::give(
                    &mut self.objects,
                    caster,
                    owner,
                    ability,
                    (at, facing, wider),
                    self.tick,
                );
            }
        }
        self.events.push(SimEvent::Cast {
            caster,
            ability,
            at,
            facing,
        });
    }
}
