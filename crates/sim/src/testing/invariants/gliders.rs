//! The Glider invariant G1 (`movement::glider`): a Glider in flight never stops and keeps within its speeds. Every
//! Glider on the map that was in the game in the tick before (one that came in this tick hasn't flown yet) flies
//! (Locomotion Moving), at a speed (its momentum's length, `Mover::momentum`) between its IdleSpeed and its MaxSpeed,
//! its own move in the tick being that flight (`Mover::velocity`: the soft separation of air units comes on top,
//! `movement::air`), and where it counts as being (`Object::map_pos`) is on the map, wherever it flies. One stopped
//! after its flight in the tick (`Mover::stop`: an order that ended in phase 5e, its target gone) shows no move,
//! Stationary, until its next flight, from which it circles where it is; it keeps its speed.
//!
//! Its landing is the exception (`movement::approach`): one held still in the air, on an Airfield's slot
//! (landing or down, `crate::landing`), rising off it (`Mover::rise`), or over the point of its landing approach after
//! a tick of holding there (`Approach::Over`), shows no move and no flight (Stationary), and has no speed. One that
//! stopped over that point in this tick's flight, its leg over, is one stopped after its flight: no move, Stationary,
//! the speed it came in at kept.
//!
//! It also holds the exemptions the Gliders and the soft separation need from I3, I5 and I7 (`super::check_units`): a
//! Glider moves, and has momentum, without a goal, and an air unit is pushed apart from another by at most
//! `Air::separation_push_su` a tick, beyond its own move.

use std::collections::BTreeMap;

use glam::Vec2;

use super::{Seen, Violation};
use crate::defs::{Domain, MovementAttrs, ObjectKind, UnitDef};
use crate::events::SimEvent;
use crate::ids::ObjectId;
use crate::landing;
use crate::mover::{Locomotion, MoveGoal};
use crate::object::Object;
use crate::ruleset::rules;
use crate::sim::Sim;

/// The rounding a speed may carry: a flight is its facing's unit vector times its speed (`movement::glider`).
const SPEED_TOLERANCE: f32 = 1e-4;

/// G1 over the units on the map (module docs); `seen` are those of the tick before.
pub(super) fn gliders(sim: &Sim, seen: &BTreeMap<ObjectId, Seen>) -> Result<(), Violation> {
    let research = sim.research();
    for o in sim.objects().filter(|o| seen.contains_key(&o.id)) {
        let (
            Some(mover),
            Some(MovementAttrs::Glider {
                idle_speed, max_speed, ..
            }),
        ) = (&o.mover, o.movement(research))
        else {
            continue;
        };
        let fail = |message: String| {
            Err(Violation {
                invariant: "G1",
                message: format!("#{} ({:?}) {message}", o.id.0, o.kind),
                at: o.pos,
            })
        };
        let speed = mover.momentum.length();
        let at_rest = mover.velocity == Vec2::ZERO && mover.locomotion == Locomotion::Stationary;
        // Held still in the air by its landing (module docs).
        let held = landing::of(o).is_some() || mover.rise.is_some() || (mover.is_over() && speed == 0.0);
        if held && !(at_rest && speed == 0.0) {
            return fail(format!("is held still by its landing, and flies: {mover:?}"));
        }
        let stopped = mover.goal == MoveGoal::None && mover.orbit.is_none() && mover.strafe.is_none() && at_rest;
        if mover.locomotion != Locomotion::Moving && !stopped && !held {
            return fail(format!("is a Glider, and isn't flying: {mover:?}"));
        }
        let slowest = idle_speed * (1.0 - SPEED_TOLERANCE) - SPEED_TOLERANCE;
        if !held && (speed.is_nan() || speed < slowest) {
            return fail(format!(
                "flies at {speed} su a tick, slower than its IdleSpeed of {idle_speed}"
            ));
        }
        if speed > max_speed * (1.0 + SPEED_TOLERANCE) + SPEED_TOLERANCE {
            return fail(format!(
                "flies at {speed} su a tick, faster than its MaxSpeed of {max_speed}"
            ));
        }
        if mover.velocity != mover.momentum && !stopped && !held {
            return fail(format!(
                "moved by {} in its own flight, which was {}",
                mover.velocity, mover.momentum
            ));
        }
        let at = o.map_pos(sim.map());
        if !sim.map().contains_point(at) {
            return fail(format!("at {} counts as being at {at}, off the map", o.pos));
        }
    }
    Ok(())
}

/// Whether `o` moves by GliderMovement (`UnitDef::glides`).
pub(super) fn glides(o: &Object) -> bool {
    (o.def().unit.as_ref()).is_some_and(UnitDef::glides)
}

/// If `o` is an air unit that keeps apart from others (`movement::air`): its SeparationRadius, and the most the soft
/// separation pushes it in a tick, its base's share of `Air::separation_push_su`
/// (`UnitBaseDef::separation_strength`), space units.
fn separation(o: &Object) -> Option<(f32, f32)> {
    o.mover.as_ref().and_then(|_| kind_separation(o.kind))
}

/// [`separation`] for a unit of `kind`.
fn kind_separation(kind: ObjectKind) -> Option<(f32, f32)> {
    let unit = kind.def().unit.as_ref()?;
    let base = unit.base_def();
    if unit.domain() != Domain::Air {
        return None;
    }
    Some((
        unit.separation_radius?,
        rules().tuning.air.separation_push_su * base.separation_strength?,
    ))
}

/// How far the soft separation may push `o` in a tick beyond its own move, space units: the most it pushes an air unit
/// with a SeparationRadius ([`separation`]), 0 for any other unit (I3).
pub(super) fn push_allowance(o: &Object) -> f32 {
    separation(o).map_or(0.0, |(_, push)| push)
}

/// Whether `o`, which moved without a goal of its own, may have been pushed by the soft separation (I5, I7): it is an
/// air unit with a SeparationRadius, it moved by at most the most the separation pushes it ([`separation`]), and
/// another such unit is near enough to have pushed it: within the larger of their two radii of where `o` was before
/// the push (its last position), give or take the other's own push. The other may have left the spot it pushed from
/// after the movement step ([`pushers_gone`]); `seen` are the units of the tick before, and `teleported` those put
/// somewhere in this tick.
pub(super) fn pushed(sim: &Sim, o: &Object, seen: &BTreeMap<ObjectId, Seen>, teleported: &[ObjectId]) -> bool {
    let Some((radius, push)) = separation(o) else {
        return false;
    };
    let near = |at: Vec2, (r, other_push): (f32, f32)| {
        at.distance(o.prev_pos) < radius.max(r) + other_push * (1.0 + SPEED_TOLERANCE)
    };
    let moved = o.pos.distance(o.prev_pos);
    moved <= push * (1.0 + SPEED_TOLERANCE) + SPEED_TOLERANCE
        && (sim
            .objects()
            .any(|other| other.id != o.id && separation(other).is_some_and(|s| near(other.pos, s)))
            || (pushers_gone(sim, seen, teleported).into_iter()).any(|(id, at, s)| id != o.id && near(at, s)))
}

/// The air units with a SeparationRadius that pushed in this tick's movement step (phase 5d) from a spot they left
/// after it: one that died later in the tick (in its combat, 5e), where it died (`SimEvent::Died`), and one a
/// Transport brought to its caster in the economy phase (`crate::transport`, among the `teleported`), where it was a
/// tick earlier, as its delay held it in the step. Each with its id, that spot and its [`separation`].
fn pushers_gone(
    sim: &Sim,
    seen: &BTreeMap<ObjectId, Seen>,
    teleported: &[ObjectId],
) -> Vec<(ObjectId, Vec2, (f32, f32))> {
    let died = (sim.events().iter()).filter_map(|e| match *e {
        SimEvent::Died { id, kind, pos, .. } if seen.contains_key(&id) => Some((id, pos, kind_separation(kind)?)),
        _ => None,
    });
    let brought = (teleported.iter()).filter_map(|&id| {
        let (o, before) = (sim.object(id)?, seen.get(&id)?);
        Some((id, before.pos, separation(o)?))
    });
    died.chain(brought).collect()
}

#[cfg(test)]
mod tests {
    use glam::Vec2;
    use serde_json::{Value, json};

    use crate::command::TickInputs;
    use crate::defs::ObjectKind;
    use crate::ids::PlayerId;
    use crate::scenario::SpawnAt;
    use crate::sim::Sim;
    use crate::testing::invariants::{Invariants, Violation};
    use crate::testing::{ScenarioBuilder, TestSim};

    /// A Sparrow (1) of player 1, circling over a flat map for 20 ticks (the checks of every tick pass), as saved.
    fn saved() -> Value {
        let scenario = ScenarioBuilder::new(&"..........\n".repeat(8))
            .spawn(
                ObjectKind::Sparrow,
                Some(PlayerId(1)),
                SpawnAt::Point(Vec2::new(320.0, 256.0)),
            )
            .build();
        let mut t = TestSim::new(scenario);
        t.run(20);
        serde_json::to_value(t.sim()).expect("a state serializes")
    }

    /// The rules' verdict (`Invariants::check_rules`) on `json` loaded, with each of the Sparrow's mover's `fields`
    /// set to its value.
    fn check_with(mut json: Value, fields: &[(&str, Value)]) -> Result<(), Violation> {
        let objects = json["objects"].as_array_mut().expect("the objects are a list");
        let sparrow = objects.iter_mut().find(|o| o["id"] == 1).expect("in the state");
        for (field, value) in fields {
            sparrow["mover"][*field] = value.clone();
        }
        let sim: Sim = serde_json::from_value(json).expect("the edited state loads");
        Invariants::new(&sim).check_rules(&sim, &TickInputs::default())
    }

    /// The negative test: a Sparrow edited to fly faster than its MaxSpeed of 10 su a tick, slower than its IdleSpeed
    /// of 4, not at all, or by another move than its flight, breaks G1, which the state as saved keeps.
    #[test]
    fn a_glider_out_of_its_speeds_or_not_flying_breaks_g1() {
        let json = saved();
        let sim: Sim = serde_json::from_value(json.clone()).expect("the state loads");
        assert_eq!(Invariants::new(&sim).check_rules(&sim, &TickInputs::default()), Ok(()));
        let momentum = json["objects"][0]["mover"]["momentum"].clone();
        for (field, value, problem) in [
            ("momentum", json!([0.0, 12.0]), "faster than its MaxSpeed"),
            ("momentum", json!([0.0, 3.0]), "slower than its IdleSpeed"),
            ("locomotion", json!("Stationary"), "isn't flying"),
            ("velocity", json!([0.0, 0.0]), "in its own flight"),
        ] {
            let broken = check_with(json.clone(), &[(field, value)]).unwrap_err();
            assert_eq!(broken.invariant, "G1", "{broken:?}");
            assert!(broken.message.contains(problem), "{field}: {broken:?}");
        }
        assert!(momentum.is_array(), "the Sparrow flies: {momentum}");
    }

    /// A Sparrow stopped after its flight in the tick (`Mover::stop`, as when the target of its Attack dies in phase
    /// 5e) shows no move until its next flight, and passes G1 so: no goal, no circle, no strafing run, no velocity,
    /// Stationary. It still keeps its speed, and with anything left of a goal it breaks G1.
    #[test]
    fn a_glider_stopped_after_its_flight_keeps_g1_while_it_keeps_its_speed() {
        let stopped = [
            ("goal", json!("None")),
            ("orbit", Value::Null),
            ("velocity", json!([0.0, 0.0])),
            ("locomotion", json!("Stationary")),
        ];
        let json = saved();
        assert_eq!(check_with(json.clone(), &stopped), Ok(()));
        let slow = [stopped.as_slice(), &[("momentum", json!([0.0, 3.0]))]].concat();
        let broken = check_with(json.clone(), &slow).unwrap_err();
        assert!(broken.message.contains("slower than its IdleSpeed"), "{broken:?}");
        let circling = [&stopped[..1], &stopped[2..]].concat();
        let broken = check_with(json, &circling).unwrap_err();
        assert!(broken.message.contains("isn't flying"), "{broken:?}");
    }

    /// A Glider held still in the air by its landing, over the point of its approach (`Approach::Over`) with
    /// no speed, no move and Stationary, passes G1 so, its circle kept; moved while held, it breaks G1, and with no
    /// speed but not held, it is a Glider stopped in the air. Over the point the tick it stops there, its speed kept
    /// and its leg over, it is one stopped after its flight.
    #[test]
    fn a_glider_held_still_by_its_landing_keeps_g1_at_rest() {
        let held = [
            ("approach", json!("Over")),
            ("momentum", json!([0.0, 0.0])),
            ("velocity", json!([0.0, 0.0])),
            ("locomotion", json!("Stationary")),
        ];
        let json = saved();
        assert_eq!(check_with(json.clone(), &held), Ok(()));
        let moved = [&held[..3], &[("velocity", json!([0.0, 2.0]))]].concat();
        let broken = check_with(json.clone(), &moved).unwrap_err();
        assert!(broken.message.contains("is held still by its landing"), "{broken:?}");
        let broken = check_with(json.clone(), &held[1..]).unwrap_err();
        assert_eq!(broken.invariant, "G1", "{broken:?}");
        let arrived = [
            ("approach", json!("Over")),
            ("goal", json!("None")),
            ("orbit", Value::Null),
            ("momentum", json!([6.0, 0.0])),
            ("velocity", json!([0.0, 0.0])),
            ("locomotion", json!("Stationary")),
        ];
        assert_eq!(check_with(json, &arrived), Ok(()));
    }
}
