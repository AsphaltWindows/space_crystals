//! The energy invariant E1 (`Object::energy`, `crate::energy`): an object has energy exactly when its type has an
//! energy pool (`ObjectDef::energy`), and from 0 to the pool's maximum (`energy::max`; never below 0, being a count of
//! `energy::ONE`s), a unit held off the map as one on it. But for an illusion (`crate::mirage`), which never has
//! energy.
//!
//! The energy invariant E2 (`systems/mechanics/energy_and_effects.md`), on the units with energy on the map at both
//! checks (a held unit's pool only refills): its energy falls only with a cause in the tick. An event of its own, a
//! cast that paid (`SimEvent::CastOn`, `SimEvent::Cast`, `SimEvent::AnchorLaunched`, `SimEvent::Mirage`,
//! `SimEvent::ShroudStarted`); a change of its type (`SimEvent::KindChanged`: kept at most the new maximum) or of the
//! rules (`SimEvent::RulesChanged`); a cast on itself, which sends no event but the stasis it starts in this tick
//! (`Sim::stasis`, as C2 reads it); a Shroud as its current order at either check, which drains the pool as it goes
//! (`orders::shroud`); or surges in its attack (`crate::surge::has`), which a shot spends.

use std::collections::BTreeMap;

use super::Violation;
use crate::defs::{OnSelfEffect, SpellKey};
use crate::events::SimEvent;
use crate::ids::ObjectId;
use crate::object::Object;
use crate::orders::OrderKind;
use crate::sim::Sim;
use crate::{energy, mirage, surge};

/// E1: every object's energy, and every held unit's, is within its type's pool (module docs).
pub(crate) fn energy(sim: &Sim) -> Result<(), Violation> {
    (sim.objects().chain(sim.held().map(|held| &held.object))).try_for_each(within_its_pool)
}

/// E1 for one object.
fn within_its_pool(o: &Object) -> Result<(), Violation> {
    let pool = energy::max(o.kind).filter(|_| !mirage::is_illusion(o));
    let problem = match (o.energy, pool) {
        (None, None) => return Ok(()),
        (Some(energy), Some(max)) if energy <= max => return Ok(()),
        (Some(energy), Some(max)) => format!("has {energy} energy, above its maximum {max}"),
        (Some(energy), None) if mirage::is_illusion(o) => format!("has {energy} energy, as no illusion has"),
        (Some(energy), None) => format!("has {energy} energy, its type no energy pool"),
        (None, Some(_)) => "has no energy, its type an energy pool".to_string(),
    };
    Err(Violation {
        invariant: "E1",
        message: format!("#{} ({:?}) {problem}", o.id.0, o.kind),
        at: o.pos,
    })
}

/// Whether `o`'s current order is a Shroud, which drains its energy (module docs).
fn shrouding(o: &Object) -> bool {
    let current = o.orders.as_ref().and_then(|orders| orders.current.as_ref());
    current.is_some_and(|active| active.order.kind == OrderKind::Shroud)
}

/// The units with energy on the map at a check, with their energy and whether they were shrouding, for E2 at the next.
#[derive(Clone, Debug, Default)]
pub(crate) struct Energies(BTreeMap<ObjectId, (u32, bool)>);

impl Energies {
    pub(crate) fn of(sim: &Sim) -> Self {
        let units = (sim.objects().filter(|o| o.def().unit.is_some()))
            .filter_map(|o| Some((o.id, (o.energy?, shrouding(o)))))
            .collect();
        Self(units)
    }

    /// E2 (module docs), from these, the last check's, to `sim` now.
    pub(crate) fn check(&self, sim: &Sim) -> Result<(), Violation> {
        if (sim.events().iter()).any(|e| matches!(e, SimEvent::RulesChanged)) {
            return Ok(());
        }
        for o in sim.objects() {
            let (Some(&(was, shrouded)), Some(now)) = (self.0.get(&o.id), o.energy) else {
                continue;
            };
            if now >= was || shrouded || shrouding(o) || surge::has(o) {
                continue;
            }
            let id = o.id;
            let by_event = (sim.events().iter()).any(|e| match *e {
                SimEvent::CastOn { caster, .. } | SimEvent::Cast { caster, .. } => caster == id,
                SimEvent::AnchorLaunched { unit, .. } => unit == id,
                SimEvent::Mirage { disciple, .. } | SimEvent::ShroudStarted { disciple, .. } => disciple == id,
                SimEvent::KindChanged { id: changed, .. } => changed == id,
                _ => false,
            });
            if by_event || super::cooldowns::cast(sim, o, SpellKey::OnSelf(OnSelfEffect::Stasis)) {
                continue;
            }
            return Err(Violation {
                invariant: "E2",
                message: format!(
                    "#{} ({:?}) has {now} energy, {was} at the check before, with no cause",
                    id.0, o.kind
                ),
                at: o.pos,
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;
    use crate::command::TickInputs;
    use crate::defs::ObjectKind;
    use crate::ids::PlayerId;
    use crate::scenario::SpawnAt;
    use crate::testing::ScenarioBuilder;
    use crate::testing::invariants::Invariants;

    const P1: PlayerId = PlayerId(1);

    /// A Disciple (1) and a Recruit (2) of player 1 on a flat map, the Disciple at its start, as saved.
    fn saved() -> serde_json::Value {
        let builder = ScenarioBuilder::new(&"..........\n".repeat(8))
            .spawn(ObjectKind::Disciple, Some(P1), SpawnAt::Point(Vec2::new(100.0, 100.0)))
            .spawn(ObjectKind::Recruit, Some(P1), SpawnAt::Point(Vec2::new(300.0, 100.0)));
        let sim = Sim::new(&builder.build());
        assert_eq!(
            sim.object(crate::ids::ObjectId(1)).unwrap().energy,
            energy::start(ObjectKind::Disciple)
        );
        serde_json::to_value(&sim).expect("a state serializes")
    }

    /// The checker's verdict on `json` loaded, with object `n`'s energy set to `value`.
    fn check_with(mut json: serde_json::Value, n: u32, value: serde_json::Value) -> Result<(), Violation> {
        let objects = json["objects"].as_array_mut().expect("the objects are a list");
        let object = objects.iter_mut().find(|o| o["id"] == n).expect("in the state");
        object["energy"] = value;
        let sim: Sim = serde_json::from_value(json).expect("the edited state loads");
        Invariants::new(&sim).check(&sim, &TickInputs::default())
    }

    /// The negative test: a state edited to have more energy than the pool holds, or energy on a type without a pool,
    /// breaks E1, which a loaded state as saved keeps.
    #[test]
    fn energy_above_the_maximum_or_without_a_pool_breaks_e1() {
        let max = energy::max(ObjectKind::Disciple).unwrap();
        assert_eq!(check_with(saved(), 1, max.into()), Ok(()), "at the maximum");
        let above = check_with(saved(), 1, (max + 1).into()).unwrap_err();
        assert_eq!(above.invariant, "E1", "{above:?}");
        assert!(above.message.contains("above its maximum"), "{above:?}");
        let recruit = check_with(saved(), 2, 5.into()).unwrap_err();
        assert_eq!(recruit.invariant, "E1", "{recruit:?}");
        assert!(recruit.message.contains("no energy pool"), "{recruit:?}");
        // An illusion has none, a Disciple though it is.
        let mut json = saved();
        let objects = json["objects"].as_array_mut().expect("the objects are a list");
        let disciple = objects.iter_mut().find(|o| o["id"] == 1).expect("in the state");
        disciple["illusion_of"] = 2.into();
        let illusion = check_with(json, 1, 5.into()).unwrap_err();
        assert_eq!(illusion.invariant, "E1", "{illusion:?}");
        assert!(illusion.message.contains("as no illusion has"), "{illusion:?}");
    }

    /// The negative test of E2: player 1's Disciple (1), its energy a tick on lowered with no cause, breaks E2; lowered
    /// with its Mirage (`SimEvent::Mirage`) in the tick, or in a tick that changed the rules, it keeps it; the Mirage
    /// of its other Disciple (2) is no cause.
    #[test]
    fn energy_that_falls_with_no_cause_breaks_e2() {
        use super::super::edits::{a_tick_on, broken, event, object, saved};
        let full = u64::from(energy::start(ObjectKind::Disciple).expect("a Disciple has energy"));
        assert!(full >= 1, "a Disciple starts with energy");
        let mut before = saved(&[
            (ObjectKind::Disciple, P1, Vec2::new(320.0, 320.0)),
            (ObjectKind::Disciple, P1, Vec2::new(640.0, 320.0)),
        ]);
        object(&mut before, 1)["energy"] = full.into();
        object(&mut before, 2)["energy"] = full.into();
        let set = |json: &mut serde_json::Value, energy: u64| object(json, 1)["energy"] = energy.into();
        assert_eq!(a_tick_on(&before, |json| set(json, full)), Ok(()), "a tick on");
        broken(&before, |json| set(json, full - 1), "E2", "with no cause");
        let mirage = |disciple: u32| SimEvent::Mirage {
            disciple: crate::ids::ObjectId(disciple),
            illusions: Vec::new(),
        };
        let cast = |json: &mut serde_json::Value| {
            set(json, full - 1);
            event(json, mirage(1));
        };
        assert_eq!(a_tick_on(&before, cast), Ok(()), "its Mirage");
        let rules = |json: &mut serde_json::Value| {
            set(json, full - 1);
            event(json, SimEvent::RulesChanged);
        };
        assert_eq!(a_tick_on(&before, rules), Ok(()), "the rules changed");
        let other = |json: &mut serde_json::Value| {
            set(json, full - 1);
            event(json, mirage(2));
        };
        broken(&before, other, "E2", "with no cause");
    }
}
