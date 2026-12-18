//! Shields — `systems/combat.md > Shields` (`ObjectDef::max_shields`).
//!
//! - **State**: `Object::shields`, the current Shields, beside `Object::hp`: `Some` for an object whose kind has
//!   MaxShields, `None` for every other. An object enters the game with full Shields (`Sim::insert_object`, as with
//!   its HP) and keeps them through a change of kind, at most the new maximum (`Sim::change_kind`): a Weapon
//!   Conversion's two forms have equal maxima, so the current values carry over unchanged
//!   (`factions/colonists/units/weapon_conversion.md > HP/Shields`). While an object transforms, its maximum is the
//!   interpolated one ([`Object::max_shields`]): each frame its Shields rise by what that maximum rises
//!   (`transform::follow_max`), and a cancel leaves them the fraction of the maximum they had, with no minimum
//!   (`transform::keep_fraction`; `sim/transform.rs`). Hashed and saved like all state.
//! - **Damage** (`systems/combat.md > Shield Damage Resolution`; `combat::damage`): a hit takes the Shields first, at
//!   full value, and only the overflow goes on to the HP through the usual modifiers, its minimum capped at the
//!   overflow. Hits are resolved as the tick's list is applied, so the second hit of a tick meets
//!   the Shields the first one left.
//! - **Regeneration** ([`step`]): `systems/combat.md > ShieldRegenRate`, 0.25 per frame
//!   (`Shields::shield_regen_per_tick`), with no delay after damage, up to the maximum now ([`Object::max_shields`]):
//!   while the object transforms, the interpolated one, so they regenerate up to the current maximum. It runs right
//!   after phase 5e's dead have left the game and before the economy (`docs/architecture/tick-pipeline.md > Tick
//!   pipeline`), so the dead never regenerate and a unit hit in a tick already regenerates in it. Whoever owns the
//!   object: a defeated player's objects, which have become neutral (`core/game_rules.md > On Defeat`), regenerate as
//!   well (`systems/combat.md > ShieldRegenRate`). Within a Shield Regeneration Aura of its owner's that affects it,
//!   at the rate plus the aura's bonus ([`regenerate_by`]; `crate::regeneration_aura`: the auras that give are
//!   gathered once, before the objects regenerate).
//! - **Shield Generators** (`factions/colonists/structures/fusion_core.md > Research`, its Shield Generators line;
//!   `systems/combat.md > ShieldRegenRate`): each level the owner has researched adds
//!   `Shields::shield_regen_per_level_per_tick` (1 Shield a second) to the rate of every object of theirs that has
//!   Shields, units and buildings alike, those already on the map included ([`rate`] reads the levels each tick). An
//!   aura's bonus adds on top. A defeated player's object, now neutral, keeps their levels (`Object::kept_research`;
//!   `core/game_rules.md > On Defeat`), like every research effect; an object with no research behind it has the base
//!   rate (and an aura's).

use std::collections::BTreeMap;

use crate::augmentation::Research;
use crate::defs::ResearchLine;
use crate::ids::ObjectId;
use crate::ids::PlayerId;
use crate::object::Object;
use crate::regeneration_aura::Auras;
use crate::ruleset::rules;

/// What Shields at `shields` come to after a tick's regeneration (`Shields::shield_regen_per_tick`), with a maximum of
/// `max` now: never above it, and Shields above it (a maximum that fell) come down to it.
pub fn regenerate(shields: f32, max: f32) -> f32 {
    (shields + rules().tuning.shields.shield_regen_per_tick).min(max)
}

/// The regeneration a tick adds to `owner`'s object, before any aura's bonus: the base rate plus, for each level of the
/// owner's Shield Generators, `Shields::shield_regen_per_level_per_tick` (module docs). No owner: the base rate; pass a
/// neutral object's kept research as `owner`.
pub fn rate(research: Research<'_>, owner: Option<PlayerId>) -> f32 {
    let t = &rules().tuning.shields;
    let level = research.lines(owner).level(ResearchLine::ShieldGenerators);
    t.shield_regen_per_tick + f32::from(level) * t.shield_regen_per_level_per_tick
}

/// [`regenerate`] at the rate plus `bonus` a tick: within a Shield Regeneration Aura (`crate::regeneration_aura`).
pub fn regenerate_by(shields: f32, max: f32, bonus: f32) -> f32 {
    (shields + (rules().tuning.shields.shield_regen_per_tick + bonus)).min(max)
}

/// The regeneration of a tick (module docs): every object before `first_new` with Shields, in id order (an object
/// created this tick has full Shields, and starts in the next, `docs/architecture/tick-pipeline.md > Tick pipeline`),
/// plus the bonus of the Shield Regeneration Auras that affect it and take it in, `fields` (`Auras::of`).
pub(crate) fn step(
    objects: &mut BTreeMap<ObjectId, Object>,
    first_new: ObjectId,
    fields: &Auras,
    research: Research<'_>,
) {
    for o in objects.range_mut(..first_new).map(|(_, o)| o) {
        if o.shields.is_none() || crate::stasis::holds(o) {
            continue;
        }
        let max = o.max_shields();
        let bonus = match fields.is_empty() {
            true => None,
            false => fields.bonus(o),
        };
        // The owner's Shield Generators ([`rate`]), with an aura's bonus on top.
        let raised = rate(research, o.owner.or(o.kept_research)) - rules().tuning.shields.shield_regen_per_tick;
        if let (Some(shields), Some(max)) = (&mut o.shields, max) {
            *shields = match bonus {
                None if raised == 0.0 => regenerate(*shields, max),
                bonus => regenerate_by(*shields, max, bonus.unwrap_or(0.0) + raised),
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `systems/combat.md > ShieldRegenRate`: 0.125 a tick, so 0 to 10 in 80 ticks, exactly, and never past the
    /// maximum.
    #[test]
    fn shields_regenerate_an_eighth_a_tick_up_to_the_maximum() {
        let mut shields = 0.0;
        for tick in 1..=80 {
            shields = regenerate(shields, 10.0);
            assert_eq!(shields, tick as f32 * 0.125);
        }
        assert_eq!(shields, 10.0);
        assert_eq!(regenerate(shields, 10.0), 10.0, "never above the maximum");
        assert_eq!(regenerate(9.9, 10.0), 10.0);
        // A maximum that fell below the Shields (none of the design's does) takes them down to it.
        assert_eq!(regenerate(12.0, 10.0), 10.0);
        // Up to the maximum now: a transforming object's interpolated one.
        assert_eq!(regenerate(14.9, 15.0), 15.0);
    }
}
