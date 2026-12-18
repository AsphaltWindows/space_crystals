//! The anchor invariant A2 (`crate::anchor`; `systems/mechanics/anchored_teleport.md`):
//!
//! - **In the state**: an anchor in flight, on the map or held (a held caster's flies on), is of a type that launches
//!   one (`AnchorDef`), one at most (`Object::anchor`); its end within the spell's MaxDistance of its launch point
//!   (`> Stage 1: launch`); launched by now, and landing after now (it fizzles in its landing tick's economy phase) and
//!   no later than its launch plus the longest flight, its MaxDistance at its speed. Its caster's removal takes it, being
//!   its state.
//! - **From a tick to the next**: an anchor is never replaced in flight (a launch is refused while one flies); a new
//!   one is the tick's `SimEvent::AnchorLaunched`, launched now, from where its caster stood at the check before (the
//!   launch comes before the movement: at once, or at its turn in phase 5a); one gone was used, the tick's
//!   `SimEvent::PhaseShifted`, or fizzled at its landing, its `SimEvent::AnchorFizzled`.
//! - **The teleport** (`> Stage 2: teleport`): a unit's `SimEvent::PhaseShifted` comes with the anchor it had at the
//!   check before, from where it stood then, to where that anchor is now or a spot beside it (the nearest where it fits,
//!   `Sim::arrival_near`; at most [`beside`] off in a crowd). `super::teleported` lets such a unit "move" without a
//!   goal.

use std::collections::BTreeMap;

use glam::Vec2;

use super::Violation;
use crate::anchor::Anchor;
use crate::events::SimEvent;
use crate::ids::ObjectId;
use crate::object::Object;
use crate::sim::Sim;
use crate::sim::anchor::def_of;
use crate::units::{Tick, gu};

/// How far off its anchor a teleported unit may arrive, space units: the nearest spot where it fits, in a crowd.
/// Placeholder (not in the design: "beside" bounds no distance).
fn beside() -> f32 {
    gu(4.0)
}

/// What a rounding of the launch may put an anchor's end past its MaxDistance, space units.
const SLACK: f32 = 1e-3;

/// What A2 keeps of a unit at a check.
#[derive(Clone, Debug)]
struct Was {
    pos: Vec2,
    on_map: bool,
    anchor: Option<Anchor>,
}

/// The units at a check, on the map and held, with their anchors, for A2 at the next.
#[derive(Clone, Debug, Default)]
pub(crate) struct Anchors(BTreeMap<ObjectId, Was>);

impl Anchors {
    pub(crate) fn of(sim: &Sim) -> Self {
        let was = |o: &Object, on_map| {
            let was = Was {
                pos: o.pos,
                on_map,
                anchor: o.anchor,
            };
            (o.id, was)
        };
        let on_map = (sim.objects())
            .filter(|o| def_of(o.kind).is_some())
            .map(|o| was(o, true));
        let held = (sim.held().map(|h| &h.object))
            .filter(|o| def_of(o.kind).is_some())
            .map(|o| was(o, false));
        Self(on_map.chain(held).collect())
    }

    /// A2 (module docs), from these, the last check's, to `sim` now.
    pub(crate) fn check(&self, sim: &Sim) -> Result<(), Violation> {
        let now = sim.tick();
        let held = sim.held().map(|h| &h.object);
        for o in sim.objects().chain(held) {
            if let Some(anchor) = o.anchor {
                in_flight(o, anchor, now)?;
            }
            let was = self.0.get(&o.id);
            let before = was.and_then(|was| was.anchor);
            if o.anchor == before {
                continue;
            }
            if let Some(anchor) = o.anchor {
                if before.is_some() {
                    return Err(fail(
                        o,
                        format!("has its anchor {before:?} replaced in flight by {anchor:?}"),
                    ));
                }
                let launched = (sim.events().iter()).any(|e| {
                    matches!(*e, SimEvent::AnchorLaunched { unit, from, to, lands_at }
                        if unit == o.id && from == anchor.from && to == anchor.to && lands_at == anchor.lands_at)
                });
                let stood = was.filter(|was| was.on_map).is_none_or(|was| was.pos == anchor.from);
                if !launched || anchor.launched != now || !stood {
                    let message = format!("has a new anchor {anchor:?} with no launch of it now from where it stood");
                    return Err(fail(o, message));
                }
            }
            if let Some(gone) = before.filter(|_| o.anchor.is_none()) {
                let used = (sim.events().iter()).any(|e| match *e {
                    SimEvent::PhaseShifted { unit, .. } => unit == o.id,
                    SimEvent::AnchorFizzled { unit, at } => unit == o.id && at == gone.to && gone.lands_at == now,
                    _ => false,
                });
                if !used {
                    return Err(fail(o, format!("lost its anchor {gone:?}, neither used nor fizzled")));
                }
            }
        }
        for e in sim.events() {
            let SimEvent::PhaseShifted { unit, from, to } = *e else {
                continue;
            };
            let o = sim.object(unit);
            let was = self.0.get(&unit);
            let Some((o, (was, anchor))) = o.zip(was.and_then(|was| Some((was, was.anchor?)))) else {
                return Err(Violation {
                    invariant: "A2",
                    message: format!(
                        "#{} shifted, not on the map or with no anchor at the check before",
                        unit.0
                    ),
                    at: to,
                });
            };
            let at = anchor.at(now);
            if (was.on_map && from != was.pos) || to.distance(at) > beside() {
                let message = format!(
                    "shifted from {from} to {to}, having stood at {} and its anchor being at {at}",
                    was.pos
                );
                return Err(fail(o, message));
            }
        }
        Ok(())
    }
}

/// The state's clause (module docs) of `o`'s anchor in flight, `anchor`, in tick `now`.
fn in_flight(o: &Object, anchor: Anchor, now: Tick) -> Result<(), Violation> {
    let Some(def) = def_of(o.kind) else {
        return Err(fail(o, "has an anchor, of a type that launches none".to_string()));
    };
    let reach = gu(def.max_distance);
    if anchor.from.distance(anchor.to) > reach + SLACK {
        let message = format!(
            "has an anchor from {} to {}, past its {reach} su",
            anchor.from, anchor.to
        );
        return Err(fail(o, message));
    }
    let longest = (reach / def.speed).ceil() as Tick;
    if anchor.launched > now || anchor.lands_at <= now || anchor.lands_at > anchor.launched.saturating_add(longest) {
        let message = format!(
            "has an anchor launched at tick {} landing at tick {}, at tick {now} with a flight of {longest} at most",
            anchor.launched, anchor.lands_at
        );
        return Err(fail(o, message));
    }
    Ok(())
}

fn fail(o: &Object, problem: String) -> Violation {
    Violation {
        invariant: "A2",
        message: format!("#{} ({:?}) {problem}", o.id.0, o.kind),
        at: o.pos,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::super::edits::{a_tick_on, broken, event, object, pos, psions, ticked};
    use super::*;

    /// Psion 3's anchor as saved.
    fn anchor(json: &mut Value) -> Anchor {
        serde_json::from_value(object(json, 3)["anchor"].clone()).expect("an anchor")
    }

    /// Psion 3 shifted a tick on to `to`, from where it stood, its anchor used.
    fn shifted(json: &mut Value, to: Vec2) {
        ticked(json);
        let from = pos(json, 3);
        object(json, 3)["anchor"] = Value::Null;
        object(json, 3)["pos"] = serde_json::to_value(to).expect("a position serializes");
        event(
            json,
            SimEvent::PhaseShifted {
                unit: ObjectId(3),
                from,
                to,
            },
        );
    }

    /// The negative test: an anchor past its reach, landing by now or after its longest flight, replaced in flight,
    /// new with no launch, on a type that launches none or gone with no use or fizzle, and a shift that lands far
    /// from its anchor break A2. A shift to its anchor keeps it.
    #[test]
    fn an_anchor_out_of_its_flight_breaks_a2() {
        let mut before = psions();
        let flying = anchor(&mut before);
        let edited = |edit: fn(&mut Value)| {
            move |json: &mut Value| {
                ticked(json);
                edit(json);
            }
        };
        let at = flying.at(1);
        assert_eq!(
            a_tick_on(&before, |json| shifted(json, at)),
            Ok(()),
            "a shift to its anchor"
        );
        broken(
            &before,
            |json| shifted(json, at + Vec2::new(gu(5.0), 0.0)),
            "A2",
            "its anchor being at",
        );
        let far = |json: &mut Value| object(json, 3)["anchor"]["to"][0] = json!(1100.0 + gu(9.0));
        broken(&before, edited(far), "A2", "past its");
        broken(
            &before,
            edited(|json| object(json, 3)["anchor"]["lands_at"] = json!(1)),
            "A2",
            "landing at tick 1",
        );
        broken(
            &before,
            edited(|json| object(json, 3)["anchor"]["lands_at"] = json!(65)),
            "A2",
            "landing at tick 65",
        );
        let moved = |json: &mut Value| object(json, 3)["anchor"]["to"][0] = json!(1100.0 + gu(5.0));
        broken(&before, edited(moved), "A2", "replaced in flight");
        let new = |json: &mut Value| {
            let mut anchor = anchor(json);
            anchor.launched = 1;
            anchor.lands_at = 41;
            object(json, 1)["anchor"] = serde_json::to_value(anchor).expect("an anchor serializes");
        };
        broken(&before, edited(new), "A2", "with no launch");
        let prospector = |json: &mut Value| {
            let anchor = object(json, 3)["anchor"].clone();
            object(json, 2)["anchor"] = anchor;
        };
        broken(&before, edited(prospector), "A2", "launches none");
        broken(
            &before,
            edited(|json| object(json, 3)["anchor"] = Value::Null),
            "A2",
            "neither used nor fizzled",
        );
    }
}
