//! The thrust invariant Q1 (`crate::thrust`; `factions/syndicate/units/prism.md > Movement`): a unit has spent at
//! most the charges it was made with (`thrust::charges`: its type's and its extra ones), held units too. The charges
//! are a count that only goes up, so none goes below 0. The other charges are bounded elsewhere: a Laser Battery's
//! charge is its energy pool (E1), and a drone's battery is a tick (D1).

use super::Violation;
use crate::object::Object;
use crate::sim::Sim;

/// Q1 (module docs).
pub(crate) fn thrusts(sim: &Sim) -> Result<(), Violation> {
    let held = sim.held().map(|held| &held.object);
    for o in sim.objects().chain(held) {
        if let Some(problem) = overspent(o) {
            return Err(Violation {
                invariant: "Q1",
                message: format!("#{} ({:?}) {problem}", o.id.0, o.kind),
                at: o.pos,
            });
        }
    }
    Ok(())
}

/// What breaks Q1 in `o`, if anything.
fn overspent(o: &Object) -> Option<String> {
    let def = o.kind.def().unit.as_ref()?.thrust?;
    let thrust = o.thrust.as_ref()?;
    let (used, charges) = (thrust.used, thrust.charges(&def));
    (used > charges).then(|| format!("has spent {used} of its {charges} charges"))
}

#[cfg(test)]
mod tests {
    use glam::Vec2;
    use serde_json::json;

    use super::*;
    use crate::command::TickInputs;
    use crate::defs::ObjectKind;
    use crate::ids::PlayerId;
    use crate::scenario::SpawnAt;
    use crate::testing::ScenarioBuilder;
    use crate::testing::invariants::Invariants;

    /// Player 1's Prism (1), its thrusts spent as `used`.
    fn check(used: u32) -> Result<(), Violation> {
        let builder = ScenarioBuilder::new(&"..........\n".repeat(8)).spawn(
            ObjectKind::Prism,
            Some(PlayerId(1)),
            SpawnAt::Point(Vec2::new(112.0, 112.0)),
        );
        let mut json = serde_json::to_value(Sim::new(&builder.build())).expect("a state serializes");
        let objects = json["objects"].as_array_mut().expect("the objects are a list");
        let prism = objects.iter_mut().find(|o| o["id"] == 1).expect("in the state");
        prism["thrust"] = json!({ "used": used });
        let sim: Sim = serde_json::from_value(json).expect("the edited state loads");
        Invariants::new(&sim).check(&sim, &TickInputs::default())
    }

    /// The negative test: a Prism that has spent more than its charges breaks Q1; one that has spent them all keeps it.
    #[test]
    fn a_charge_spent_past_its_types_breaks_q1() {
        assert_eq!(check(0), Ok(()), "none spent");
        assert_eq!(check(3), Ok(()), "all spent");
        let violation = check(4).unwrap_err();
        assert_eq!(violation.invariant, "Q1", "{violation:?}");
        assert!(violation.message.contains("spent 4 of its 3"), "{violation:?}");
    }
}
