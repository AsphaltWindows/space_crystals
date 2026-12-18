//! The Disable invariant V3 (`crate::disable`, `crate::disabled`; `systems/mechanics/disable.md > Rules`,
//! `systems/mechanics/disabled.md`):
//!
//! - **In the state**: a disabled object is a unit on the map (none held: a Load of it waits), on the surface, not in
//!   stasis, its timed sources' end after the next tick and, disabled by them alone, a ground vehicle. A tethered
//!   object is of one of the bases its caster's Disable lists (Which targets), on the surface (`crate::underground::below_ground`: a DrillUnit surfacing
//!   counts), not in stasis (a stasis ends it); its caster is on the map (Also ends: its removal or its leaving the map
//!   ends it at once) and within the leash (`crate::disable::past_leash`, judged after the tick's movement and
//!   arrivals, the step's last); its release after the next tick (its time ends it in its last tick's economy phase)
//!   and within its cast's time from now.
//! - **From a tick to the next**: a tether of the check before that is gone or changed now ended for a reason: its
//!   time, its caster gone or past the leash, or its unit in stasis or gone. Its caster's stasis is none (Holds through
//!   the caster's stasis).

use std::collections::BTreeMap;

use super::Violation;
use crate::defs::OnUnitEffect;
use crate::disable::Tether;
use crate::ids::ObjectId;
use crate::object::Object;
use crate::sim::Sim;
use crate::sim::cast_on::def_of;

/// The tethers at a check, by their units, for V3 at the next.
#[derive(Clone, Debug, Default)]
pub(crate) struct Disables(BTreeMap<ObjectId, Tether>);

impl Disables {
    pub(crate) fn of(sim: &Sim) -> Self {
        Self(
            (sim.objects())
                .filter_map(|o| Some((o.id, crate::disable::tether(o)?)))
                .collect(),
        )
    }

    /// V3 (module docs), from these, the last check's, to `sim` now.
    pub(crate) fn check(&self, sim: &Sim) -> Result<(), Violation> {
        let now = sim.tick();
        if let Some(held) = sim.held().find(|h| h.object.disabled.is_some()) {
            return Err(fail(&held.object, "is disabled off the map".to_string()));
        }
        for o in sim.objects() {
            let Some(disabled) = o.disabled else {
                continue;
            };
            if crate::underground::below_ground(o) {
                return Err(fail(o, "is disabled below ground".to_string()));
            }
            if o.stasis.is_some() {
                return Err(fail(o, "is disabled in stasis".to_string()));
            }
            if let Some(until) = disabled.timed
                && until <= now.saturating_add(1)
            {
                return Err(fail(
                    o,
                    format!("is disabled by a timed source until tick {until}, not after the next"),
                ));
            }
            let Some(disabled) = disabled.tether else {
                let base = o.def().unit.as_ref().map(|unit| unit.base);
                if base.is_none_or(|base| !crate::disabled::VEHICLES.contains(&base)) {
                    return Err(fail(o, format!("is disabled, of base {base:?}, not a ground vehicle")));
                }
                continue;
            };
            let Some(caster) = sim.object(disabled.caster) else {
                return Err(fail(
                    o,
                    format!("is disabled by #{}, not on the map", disabled.caster.0),
                ));
            };
            let Some(def) = def_of(caster.kind, OnUnitEffect::Disable) else {
                return Err(fail(
                    o,
                    format!("is disabled by a {:?}, which casts no Disable", caster.kind),
                ));
            };
            let base = o.def().unit.as_ref().map(|unit| unit.base);
            if base.is_none_or(|base| !def.bases.is_empty() && !def.bases.contains(&base)) {
                return Err(fail(
                    o,
                    format!("is disabled, of base {base:?}, which the Disable doesn't list"),
                ));
            }
            if crate::disable::past_leash(o, caster, sim.map()) {
                return Err(fail(o, format!("is disabled past its caster #{}'s leash", caster.id.0)));
            }
            let until = disabled.until;
            if until <= now.saturating_add(1) || until > now.saturating_add(def.time) {
                let message = format!(
                    "is disabled until tick {until}, not after tick {} and by tick {}",
                    now + 1,
                    now + def.time
                );
                return Err(fail(o, message));
            }
        }
        for (&id, &was) in &self.0 {
            let Some(o) = sim.object(id) else {
                continue;
            };
            if crate::disable::tether(o) == Some(was) {
                continue;
            }
            let time = was.until <= now.saturating_add(1);
            let caster = sim.object(was.caster);
            let leash = caster.is_none_or(|caster| crate::disable::past_leash(o, caster, sim.map()));
            if !(time || leash || o.stasis.is_some()) {
                let message = format!(
                    "lost its Disable by #{} until tick {}, for none of its ends",
                    was.caster.0, was.until
                );
                return Err(fail(o, message));
            }
        }
        Ok(())
    }
}

fn fail(o: &Object, problem: String) -> Violation {
    Violation {
        invariant: "V3",
        message: format!("#{} ({:?}) {problem}", o.id.0, o.kind),
        at: o.pos,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::super::edits::{a_tick_on, broken, object, psions, ticked};
    use crate::units::gu;

    /// The negative test: a Disable by a caster gone or that casts none, of a base it doesn't list, in stasis, past
    /// the leash, ending too soon or too late, and one lost for none of its ends break V3. A caster in stasis keeps
    /// its Disable, and its unit's stasis ends it.
    #[test]
    fn a_disable_out_of_its_rules_breaks_v3() {
        let before = psions();
        let edited = |edit: fn(&mut Value)| {
            move |json: &mut Value| {
                ticked(json);
                edit(json);
            }
        };
        let caster_in_stasis = |json: &mut Value| {
            ticked(json);
            object(json, 1)["stasis"] = json!(40);
            object(json, 1)["ability_cooldowns"][0]["left"] = json!(100);
        };
        assert_eq!(a_tick_on(&before, caster_in_stasis), Ok(()), "its caster in stasis");
        let in_stasis = |json: &mut Value| {
            object(json, 2)["stasis"] = json!(40);
            object(json, 2)["disabled"] = Value::Null;
        };
        assert_eq!(
            a_tick_on(&before, edited(in_stasis)),
            Ok(()),
            "ended by its unit's stasis"
        );
        broken(
            &before,
            edited(|json| object(json, 2)["disabled"]["caster"] = json!(9)),
            "V3",
            "not on the map",
        );
        broken(
            &before,
            edited(|json| object(json, 2)["disabled"]["caster"] = json!(2)),
            "V3",
            "casts no Disable",
        );
        let infantry = |json: &mut Value| object(json, 3)["disabled"] = json!({ "caster": 1, "until": 50 });
        broken(&before, edited(infantry), "V3", "doesn't list");
        broken(
            &before,
            edited(|json| object(json, 2)["stasis"] = json!(40)),
            "V3",
            "in stasis",
        );
        let far = |json: &mut Value| object(json, 2)["pos"][0] = json!(320.0 + gu(12.0));
        broken(&before, edited(far), "V3", "leash");
        broken(
            &before,
            edited(|json| object(json, 2)["disabled"]["until"] = json!(2)),
            "V3",
            "not after tick 2",
        );
        broken(
            &before,
            edited(|json| object(json, 2)["disabled"]["until"] = json!(162)),
            "V3",
            "by tick 161",
        );
        broken(
            &before,
            edited(|json| object(json, 2)["disabled"] = Value::Null),
            "V3",
            "none of its ends",
        );
    }
}
