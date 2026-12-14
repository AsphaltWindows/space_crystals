//! The cooldown invariant C2 (`crate::ability_cooldown`; `systems/mechanics/ability_cooldowns.md`), on the units on the
//! map at both checks (a held unit's timers run on too, `Sim::step` stepping them, but C2 judges the map's alone):
//!
//! - **The wait**: a timer under way at both checks went down by exactly one tick, or stayed where the unit was held
//!   in stasis in the tick's economy phase (`systems/mechanics/stasis.md > Rules`, Frozen in time): in stasis at the
//!   check before (the release comes later in that phase, `Sim::step_falls`) or now (every stasis starts before it). One
//!   at 1 at the check before is gone now, unless it stayed.
//! - **The start**: a timer that wasn't under way at the check before starts only in a tick the unit cast that spell
//!   (`systems/mechanics/ability_cooldowns.md`: a refused or dropped cast starts nothing), at its def's Cooldown less the tick's step (or all
//!   of it, held in stasis): a targeted unit cast by its `SimEvent::CastOn`, the anchor by its
//!   `SimEvent::AnchorLaunched`, a cast on itself by the stasis it starts in this tick (`Sim::stasis`: from now for its
//!   time; it sends no event). Not judged in a tick that changed the rules (`SimEvent::RulesChanged`).
//! - **The bound**: every timer, on the map or held, at most its def's Cooldown, of a spell its type has.

use std::collections::BTreeMap;

use super::Violation;
use crate::ability_cooldown::AbilityCooldown;
use crate::defs::{OnSelfEffect, SpellDef, SpellKey};
use crate::events::SimEvent;
use crate::ids::ObjectId;
use crate::object::Object;
use crate::sim::Sim;
use crate::units::Tick;

/// What C2 keeps of a unit on the map at a check.
#[derive(Clone, Debug)]
struct Was {
    timers: Vec<AbilityCooldown>,
    stasis: bool,
}

/// The units on the map at a check, with their timers, for C2 at the next.
#[derive(Clone, Debug, Default)]
pub(crate) struct Cooldowns(BTreeMap<ObjectId, Was>);

/// `o`'s type's spell named `key`, if it has it.
fn def_of(o: &Object, key: SpellKey) -> Option<&'static SpellDef> {
    let unit = o.def().unit.as_ref()?;
    unit.spells.iter().find(|spell| spell.key() == Some(key))
}

/// Whether `o` cast its spell `key` in the tick `sim` has just stepped (module docs).
pub(super) fn cast(sim: &Sim, o: &Object, key: SpellKey) -> bool {
    let now = sim.tick();
    match key {
        SpellKey::OnUnit(effect) => (sim.events().iter())
            .any(|e| matches!(*e, SimEvent::CastOn { caster, spell, .. } if caster == o.id && spell == effect)),
        SpellKey::Anchor => {
            (sim.events().iter()).any(|e| matches!(*e, SimEvent::AnchorLaunched { unit, .. } if unit == o.id))
        }
        SpellKey::OnSelf(OnSelfEffect::Refract) => {
            (sim.events().iter()).any(|e| matches!(*e, SimEvent::Refracted { unit } if unit == o.id))
        }
        SpellKey::OnSelf(OnSelfEffect::Stasis) => {
            let time = def_of(o, key).and_then(SpellDef::stasis_time);
            time.is_some_and(|time| o.stasis == Some(now.saturating_add(time)))
        }
    }
}

impl Cooldowns {
    pub(crate) fn of(sim: &Sim) -> Self {
        let units = (sim.objects())
            .filter(|o| o.def().unit.is_some())
            .map(|o| {
                let was = Was {
                    timers: o.ability_cooldowns.clone(),
                    stasis: o.stasis.is_some(),
                };
                (o.id, was)
            })
            .collect();
        Self(units)
    }

    /// C2 (module docs), from these, the last check's, to `sim` now.
    pub(crate) fn check(&self, sim: &Sim) -> Result<(), Violation> {
        let held = sim.held().map(|h| &h.object);
        for o in sim.objects().chain(held) {
            for timer in &o.ability_cooldowns {
                let top = def_of(o, timer.spell).map(SpellDef::cooldown);
                if top.is_none_or(|top| timer.left == 0 || timer.left > top) {
                    let message = format!(
                        "has {} ticks left of {:?}, whose Cooldown is {top:?}",
                        timer.left, timer.spell
                    );
                    return Err(fail(o, message));
                }
            }
        }
        let rules_changed = (sim.events().iter()).any(|e| matches!(e, SimEvent::RulesChanged));
        for o in sim.objects() {
            let Some(was) = self.0.get(&o.id) else {
                continue;
            };
            // Held in stasis in the economy phase (module docs).
            let held = was.stasis || o.stasis.is_some();
            for b in &was.timers {
                let expected = match held {
                    true => b.left,
                    false => b.left - 1,
                };
                let left = crate::ability_cooldown::left(o, b.spell).unwrap_or(0);
                if left != expected {
                    let message = format!(
                        "has {left} ticks left of {:?}, {} at the check before, not {expected} (held in stasis: {held})",
                        b.spell, b.left
                    );
                    return Err(fail(o, message));
                }
            }
            for a in &o.ability_cooldowns {
                if was.timers.iter().any(|b| b.spell == a.spell) || rules_changed {
                    continue;
                }
                if !cast(sim, o, a.spell) {
                    let message = format!("started its cooldown of {:?} with no cast of it", a.spell);
                    return Err(fail(o, message));
                }
                let full: Tick = def_of(o, a.spell).map_or(0, SpellDef::cooldown);
                let expected = match held {
                    true => full,
                    false => full - 1,
                };
                if a.left != expected {
                    let message = format!(
                        "started its cooldown of {:?} at {} ticks, not {expected} (held in stasis: {held})",
                        a.spell, a.left
                    );
                    return Err(fail(o, message));
                }
            }
        }
        Ok(())
    }
}

fn fail(o: &Object, problem: String) -> Violation {
    Violation {
        invariant: "C2",
        message: format!("#{} ({:?}) {problem}", o.id.0, o.kind),
        at: o.pos,
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec2;
    use serde_json::{Value, json};

    use super::super::edits::{a_tick_on, broken, event, object, pos, psions, ticked};
    use super::*;
    use crate::anchor::Anchor;
    use crate::defs::ObjectKind;
    use crate::units::gu;

    /// Psion 1 launching an anchor a tick on, its timer then at `left`.
    fn launched(json: &mut Value, left: Tick) {
        ticked(json);
        let from = pos(json, 1);
        let def = crate::sim::anchor::def_of(ObjectKind::Psion).expect("a Psion launches anchors");
        let anchor = Anchor::launch(def, from, from + Vec2::new(gu(2.0), 0.0), 1);
        object(json, 1)["anchor"] = serde_json::to_value(anchor).expect("an anchor serializes");
        let timer = AbilityCooldown {
            spell: SpellKey::Anchor,
            left,
        };
        let timers = object(json, 1)["ability_cooldowns"].as_array_mut().expect("a list");
        timers.push(serde_json::to_value(timer).expect("a timer serializes"));
        let (to, lands_at) = (anchor.to, anchor.lands_at);
        event(
            json,
            SimEvent::AnchorLaunched {
                unit: ObjectId(1),
                from,
                to,
                lands_at,
            },
        );
    }

    /// The negative test: a timer past its Cooldown, one that doesn't fall a tick, one that falls in stasis, and one
    /// that starts with no cast or not at its Cooldown less a tick break C2. Timers that fall, stand still in stasis
    /// or start with their cast keep it.
    #[test]
    fn a_timer_that_runs_wrong_or_starts_with_no_cast_breaks_c2() {
        let before = psions();
        assert_eq!(a_tick_on(&before, ticked), Ok(()), "a tick on");
        let in_stasis = |json: &mut Value| {
            ticked(json);
            object(json, 1)["stasis"] = json!(40);
            object(json, 1)["ability_cooldowns"][0]["left"] = json!(100);
        };
        assert_eq!(a_tick_on(&before, in_stasis), Ok(()), "stood still in stasis");
        assert_eq!(a_tick_on(&before, |json| launched(json, 239)), Ok(()), "a launch");
        let past = |json: &mut Value| object(json, 1)["ability_cooldowns"][0]["left"] = json!(321);
        broken(&before, past, "C2", "whose Cooldown is");
        let stood = |json: &mut Value| {
            ticked(json);
            object(json, 3)["ability_cooldowns"][0]["left"] = json!(200);
        };
        broken(&before, stood, "C2", "not 199");
        let fell_in_stasis = |json: &mut Value| {
            ticked(json);
            object(json, 1)["stasis"] = json!(40);
        };
        broken(&before, fell_in_stasis, "C2", "held in stasis: true");
        let no_cast = |json: &mut Value| {
            launched(json, 239);
            json["events"] = json!([]);
        };
        broken(&before, no_cast, "C2", "with no cast");
        broken(&before, |json| launched(json, 240), "C2", "at 240 ticks, not 239");
    }
}
