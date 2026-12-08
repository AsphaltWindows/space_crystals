//! The relay invariant J1 (`crate::relay`; `factions/syndicate/units/prism.md`,
//! `factions/syndicate/units/laser_battery.md > Relay (ability, deployed only)`), as the tick leaves the state:
//! - **A lock** (`Relay::Lock`): its unit is of a relaying type (`UnitDef::relaying`); its chain names at least one
//!   Prism, none twice, each on the map, of a type with the relay part (`UnitDef::relay`) and of the unit's owner; the
//!   first within the unit's reach, each next linked to the one before (each within the other's link range, centre to
//!   centre: the relay step found it from the positions phase 5d left, the tick's last move); the last an armed Prism
//!   that names the unit.
//! - **An armed Prism** (`Relay::Armed`): of a type with the relay part, naming its units in id order, each once,
//!   each on the map and of its owner, and each locked onto a chain that ends at it. Its live chains are the locks of
//!   its units.
//! - **A dropped lock**: the removal path drops a lock through an object that is gone, and an armed Prism's unit that
//!   is gone (`relay::forget`), and a change of kind drops a unit's lock; the next relay step finds the chain again or
//!   disarms the Prism. So an armed Prism's unit may have no lock, and an armed Prism no unit, at one check only: the
//!   check of the tick before must not have found the same ([`Dropped`]).
//! - **Stasis** (`factions/syndicate/units/laser_battery.md > Relay (ability, deployed only) > A Prism in stasis`): no
//!   Prism in stasis is a link of a lock or armed. The casts run before the relay step, which reroutes round it or
//!   ends the relay in the same tick, so with no grace tick.

use std::collections::BTreeSet;

use super::Violation;
use crate::ids::ObjectId;
use crate::object::Object;
use crate::relay::{self, Relay};
use crate::sim::Sim;
use crate::units::gu;

/// The armed Prisms whose unit has no lock (the Prism and the unit), or that have no unit (the Prism and `None`), as a
/// check found them: J1's dropped locks (module docs).
#[derive(Clone, Debug, Default)]
pub(crate) struct Dropped(BTreeSet<(ObjectId, Option<ObjectId>)>);

impl Dropped {
    pub(crate) fn of(sim: &Sim) -> Self {
        let mut dropped = BTreeSet::new();
        for o in sim.objects() {
            let Some(Relay::Armed(units)) = &o.relay else {
                continue;
            };
            if units.is_empty() {
                dropped.insert((o.id, None));
            }
            for &id in units {
                if sim.object(id).is_some_and(|unit| unit.relay.is_none()) {
                    dropped.insert((o.id, Some(id)));
                }
            }
        }
        Self(dropped)
    }
}

/// J1 (module docs), with the dropped locks the check of the tick before found.
pub(crate) fn relays(sim: &Sim, before: &Dropped) -> Result<(), Violation> {
    for o in sim.objects() {
        let fail = |problem: String| {
            Err(Violation {
                invariant: "J1",
                message: format!("#{} ({:?}) {problem}", o.id.0, o.kind),
                at: o.pos,
            })
        };
        match &o.relay {
            None => {}
            Some(Relay::Lock(chain)) => {
                if let Err(problem) = lock(sim, o, chain) {
                    return fail(problem);
                }
            }
            Some(Relay::Armed(units)) => {
                if relay::relay_of(o.kind).is_none() {
                    return fail("is armed, of a type that takes no relay".to_string());
                }
                if o.stasis.is_some() {
                    return fail("is armed, in stasis".to_string());
                }
                if units.is_empty() && before.0.contains(&(o.id, None)) {
                    return fail("is armed by no unit, two checks running".to_string());
                }
                if !units.is_sorted_by(|a, b| a < b) {
                    return fail(format!("is armed by {units:?}, out of id order or twice"));
                }
                for &id in units {
                    let Some(unit) = sim.object(id) else {
                        return fail(format!("is armed by #{}, not on the map", id.0));
                    };
                    if unit.owner != o.owner {
                        return fail(format!("is armed by #{}, {:?}'s", id.0, unit.owner));
                    }
                    match &unit.relay {
                        None if before.0.contains(&(o.id, Some(id))) => {
                            return fail(format!("is armed by #{}, with no lock two checks running", id.0));
                        }
                        None => {}
                        Some(Relay::Lock(chain)) if chain.last() == Some(&o.id) => {}
                        other => return fail(format!("is armed by #{}, whose relay is {other:?}", id.0)),
                    }
                }
            }
        }
    }
    Ok(())
}

/// What breaks J1 in the lock `chain` of `o`, if anything.
fn lock(sim: &Sim, o: &Object, chain: &[ObjectId]) -> Result<(), String> {
    let reach = relay::relaying_of(o.kind)
        .ok_or("locks, of a type that doesn't relay")?
        .reach;
    let mut before: Option<&Object> = None;
    for (i, &id) in chain.iter().enumerate() {
        if chain[..i].contains(&id) {
            return Err(format!("locks through #{} twice", id.0));
        }
        let link = sim
            .object(id)
            .ok_or_else(|| format!("locks through #{}, not on the map", id.0))?;
        let range = relay::relay_of(link.kind)
            .ok_or_else(|| format!("locks through #{} ({:?}), which takes no relay", id.0, link.kind))?
            .link_range;
        if link.owner != o.owner {
            return Err(format!("locks through #{}, {:?}'s", id.0, link.owner));
        }
        if link.stasis.is_some() {
            return Err(format!("locks through #{}, in stasis", id.0));
        }
        match before {
            None if o.pos.distance(link.pos) > gu(reach) => {
                return Err(format!("locks onto #{} beyond its reach", id.0));
            }
            Some(prev) => {
                let both = range.min(relay::relay_of(prev.kind).map_or(0.0, |def| def.link_range));
                if prev.pos.distance(link.pos) > gu(both) {
                    return Err(format!("locks through #{} and #{}, out of link range", prev.id.0, id.0));
                }
            }
            None => {}
        }
        before = Some(link);
    }
    let last = before.ok_or("locks through no Prism")?;
    match &last.relay {
        Some(Relay::Armed(units)) if units.contains(&o.id) => Ok(()),
        other => Err(format!("locks onto #{}, whose relay is {other:?}", last.id.0)),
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

    const P1: PlayerId = PlayerId(1);

    /// Player 1's deployed Laser Battery (1) locked through its Prism (2) onto its Prism (3), armed, and its Prism (4)
    /// far off, as saved.
    fn saved() -> serde_json::Value {
        let builder = ScenarioBuilder::new(&"................................\n".repeat(12))
            .spawn(
                ObjectKind::LaserBatteryDeployed,
                Some(P1),
                SpawnAt::Point(Vec2::new(80.0, 80.0)),
            )
            .spawn(ObjectKind::Prism, Some(P1), SpawnAt::Point(Vec2::new(176.0, 80.0)))
            .spawn(ObjectKind::Prism, Some(P1), SpawnAt::Point(Vec2::new(272.0, 80.0)))
            .spawn(ObjectKind::Prism, Some(P1), SpawnAt::Point(Vec2::new(944.0, 80.0)));
        let sim = Sim::new(&builder.build());
        let mut json = serde_json::to_value(&sim).expect("a state serializes");
        object(&mut json, 1)["relay"] = json!({ "Lock": [2, 3] });
        object(&mut json, 3)["relay"] = json!({ "Armed": [1] });
        json
    }

    fn object(json: &mut serde_json::Value, n: u32) -> &mut serde_json::Value {
        let objects = json["objects"].as_array_mut().expect("the objects are a list");
        objects.iter_mut().find(|o| o["id"] == n).expect("in the state")
    }

    fn load(json: serde_json::Value) -> Sim {
        serde_json::from_value(json).expect("the edited state loads")
    }

    /// The checks of `json`'s state after the state as saved.
    fn check(json: serde_json::Value) -> Result<(), Violation> {
        Invariants::new(&load(saved())).check(&load(json), &TickInputs::default())
    }

    /// The negative test: a lock through a Prism out of the game, an enemy's, one out of link range, one beyond
    /// reach, one twice, through what takes no relay, or onto an unarmed Prism, and an armed Prism a unit doesn't
    /// lock onto, break J1, which the state as saved keeps, and so does an armed Prism whose unit's lock the removal
    /// path dropped, or with its unit forgotten, for one check: at the next, it breaks J1. A Prism of the chain in
    /// stasis, or the armed one, breaks J1 at once.
    #[test]
    fn a_lock_through_what_the_chain_rules_refuse_breaks_j1() {
        assert_eq!(check(saved()), Ok(()), "as saved");
        let mut dropped = saved();
        object(&mut dropped, 1)["relay"] = serde_json::Value::Null;
        assert_eq!(check(dropped.clone()), Ok(()), "a lock dropped");
        let mut unarmed = saved();
        object(&mut unarmed, 1)["relay"] = serde_json::Value::Null;
        object(&mut unarmed, 3)["relay"] = json!({ "Armed": [] });
        assert_eq!(check(unarmed.clone()), Ok(()), "a unit forgotten");
        // The same at the next check: no relay step found the chain again, nor disarmed the Prism.
        for (json, problem) in [
            (dropped, "with no lock two checks running"),
            (unarmed, "no unit, two checks running"),
        ] {
            let sim = load(json);
            let violation = Invariants::new(&sim).check(&sim, &TickInputs::default()).unwrap_err();
            assert_eq!(violation.invariant, "J1", "{violation:?}");
            assert!(violation.message.contains(problem), "{problem}: {violation:?}");
        }
        let broken = |edit: &dyn Fn(&mut serde_json::Value), problem: &str| {
            let mut json = saved();
            edit(&mut json);
            let violation = check(json).unwrap_err();
            assert_eq!(violation.invariant, "J1", "{violation:?}");
            assert!(violation.message.contains(problem), "{problem}: {violation:?}");
        };
        broken(
            &|json| object(json, 1)["relay"] = json!({ "Lock": [9, 3] }),
            "not on the map",
        );
        broken(&|json| object(json, 2)["owner"] = 2.into(), "Some(PlayerId(2))'s");
        broken(
            &|json| object(json, 1)["relay"] = json!({ "Lock": [2, 4, 3] }),
            "out of link range",
        );
        broken(
            &|json| object(json, 1)["relay"] = json!({ "Lock": [4, 3] }),
            "beyond its reach",
        );
        broken(&|json| object(json, 1)["relay"] = json!({ "Lock": [2, 2, 3] }), "twice");
        broken(
            &|json| object(json, 1)["relay"] = json!({ "Lock": [1, 3] }),
            "takes no relay",
        );
        broken(
            &|json| object(json, 1)["relay"] = json!({ "Lock": [2] }),
            "whose relay is None",
        );
        broken(
            &|json| object(json, 2)["relay"] = json!({ "Armed": [1] }),
            "whose relay is Some(Lock",
        );
        broken(&|json| object(json, 2)["stasis"] = json!(50), "#2, in stasis");
        broken(&|json| object(json, 3)["stasis"] = json!(50), "in stasis");
    }
}
