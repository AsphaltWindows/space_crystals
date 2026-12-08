//! The field invariant N2 (`crate::regeneration_field`; `factions/colonists/units/shield_battery.md > Regeneration
//! Field`): a Regeneration Field is on only on a type that has one, and never with no energy: the tick that empties
//! the energy switches it off. Held units too. Its drain and its aura are its module's tests'.

use super::Violation;
use crate::object::Object;
use crate::regeneration_field;
use crate::sim::Sim;

/// N2 (module docs).
pub(crate) fn fields(sim: &Sim) -> Result<(), Violation> {
    let held = sim.held().map(|held| &held.object);
    for o in sim.objects().chain(held) {
        if let Some(problem) = on_wrongly(o) {
            return Err(Violation {
                invariant: "N2",
                message: format!("#{} ({:?}) {problem}", o.id.0, o.kind),
                at: o.pos,
            });
        }
    }
    Ok(())
}

/// What breaks N2 in `o`, if anything.
fn on_wrongly(o: &Object) -> Option<String> {
    if !regeneration_field::is_on(o) {
        return None;
    }
    if regeneration_field::def_of(o.kind).is_none() {
        return Some("has its Regeneration Field on, of a type without one".to_string());
    }
    match o.energy {
        Some(energy) if energy > 0 => None,
        energy => Some(format!("has its Regeneration Field on with energy {energy:?}")),
    }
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

    /// Player 1's Shield Battery (1), its field on, and its Transporter (2), edited by `edit`.
    fn check(edit: impl Fn(&mut Vec<serde_json::Value>)) -> Result<(), Violation> {
        let builder = ScenarioBuilder::new(&"..........\n".repeat(8))
            .spawn(
                ObjectKind::ShieldBattery,
                Some(PlayerId(1)),
                SpawnAt::Point(Vec2::new(112.0, 112.0)),
            )
            .spawn(
                ObjectKind::Transporter,
                Some(PlayerId(1)),
                SpawnAt::Point(Vec2::new(240.0, 112.0)),
            );
        let mut json = serde_json::to_value(Sim::new(&builder.build())).expect("a state serializes");
        let objects = json["objects"].as_array_mut().expect("the objects are a list");
        objects[0]["regeneration_field"] = json!(true);
        edit(objects);
        let sim: Sim = serde_json::from_value(json).expect("the edited state loads");
        Invariants::new(&sim).check_rules(&sim, &TickInputs::default())
    }

    /// The negative test: a field on with no energy, or on a type without one, breaks N2; one on with energy keeps it.
    #[test]
    fn a_field_on_with_no_energy_or_no_field_breaks_n2() {
        assert_eq!(check(|_| {}), Ok(()), "on, with energy");
        let empty = check(|objects| objects[0]["energy"] = json!(0)).unwrap_err();
        assert_eq!(empty.invariant, "N2", "{empty:?}");
        assert!(empty.message.contains("with energy Some(0)"), "{empty:?}");
        let none = check(|objects| objects[1]["regeneration_field"] = json!(true)).unwrap_err();
        assert_eq!(none.invariant, "N2", "{none:?}");
        assert!(none.message.contains("without one"), "{none:?}");
    }
}
