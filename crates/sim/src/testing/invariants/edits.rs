//! The negative tests' harness of the tick-to-tick invariants: a state saved as JSON, then the same state a tick on
//! with an edit, checked by [`Invariants::check_rules`] from the first to the second.

use glam::Vec2;
use serde_json::{Value, json};

use super::{Invariants, Violation};
use crate::command::TickInputs;
use crate::defs::ObjectKind;
use crate::events::SimEvent;
use crate::ids::PlayerId;
use crate::scenario::SpawnAt;
use crate::sim::Sim;
use crate::testing::ScenarioBuilder;

pub(super) const P1: PlayerId = PlayerId(1);
pub(super) const P2: PlayerId = PlayerId(2);

/// A state at tick 0 of `units` on an open map 30 by 20, numbered from 1 in their order.
pub(super) fn saved(units: &[(ObjectKind, PlayerId, Vec2)]) -> Value {
    let map = format!("{}\n", ".".repeat(30)).repeat(20);
    let builder = (units.iter()).fold(ScenarioBuilder::new(&map), |builder, &(kind, owner, at)| {
        builder.spawn(kind, Some(owner), SpawnAt::Point(at))
    });
    serde_json::to_value(Sim::new(&builder.build())).expect("a state serializes")
}

pub(super) fn object(json: &mut Value, n: u32) -> &mut Value {
    let objects = json["objects"].as_array_mut().expect("the objects are a list");
    objects.iter_mut().find(|o| o["id"] == n).expect("in the state")
}

pub(super) fn pos(json: &mut Value, n: u32) -> Vec2 {
    serde_json::from_value(object(json, n)["pos"].clone()).expect("a position")
}

/// `event` added to the tick's events.
pub(super) fn event(json: &mut Value, event: SimEvent) {
    let event = serde_json::to_value(event).expect("an event serializes");
    match json["events"].as_array_mut() {
        Some(events) => events.push(event),
        None => json["events"] = json!([event]),
    }
}

fn load(json: Value) -> Sim {
    serde_json::from_value(json).expect("the edited state loads")
}

/// The checks of `before`, then of `before` a tick on, as `edit` leaves it.
pub(super) fn a_tick_on(before: &Value, edit: impl Fn(&mut Value)) -> Result<(), Violation> {
    let mut now = before.clone();
    now["tick"] = json!(before["tick"].as_u64().expect("a tick") + 1);
    now["events"] = json!([]);
    edit(&mut now);
    Invariants::new(&load(before.clone())).check_rules(&load(now), &TickInputs::default())
}

pub(super) fn broken(before: &Value, edit: impl Fn(&mut Value), invariant: &str, problem: &str) {
    let violation = a_tick_on(before, edit).unwrap_err();
    assert_eq!(violation.invariant, invariant, "{violation:?}");
    assert!(violation.message.contains(problem), "{problem}: {violation:?}");
}

/// Player 1's Psion (1), with 100 ticks left of its anchor's cooldown and its Disable holding player 2's Prospector (2)
/// beside it until tick 50, its Psion (3), whose anchor flies from where it stands 4 gu along x, landing at tick 40,
/// with 200 ticks left of its launch, and its Psion (4), idle: as saved at tick 0.
pub(super) fn psions() -> Value {
    use crate::ability_cooldown::AbilityCooldown;
    use crate::anchor::Anchor;
    use crate::defs::SpellKey;
    use crate::units::gu;
    let mut json = saved(&[
        (ObjectKind::Psion, P1, Vec2::new(320.0, 320.0)),
        (ObjectKind::Prospector, P2, Vec2::new(320.0 + gu(3.0), 320.0)),
        (ObjectKind::Psion, P1, Vec2::new(1100.0, 320.0)),
        (ObjectKind::Psion, P1, Vec2::new(1500.0, 320.0)),
    ]);
    let timer = |spell, left| serde_json::to_value([AbilityCooldown { spell, left }]).expect("a timer serializes");
    object(&mut json, 1)["ability_cooldowns"] = timer(SpellKey::Anchor, 100);
    object(&mut json, 2)["disabled"] = json!({ "caster": 1, "until": 50 });
    let from = pos(&mut json, 3);
    let anchor = Anchor {
        from,
        to: from + Vec2::new(gu(4.0), 0.0),
        launched: 0,
        lands_at: 40,
    };
    object(&mut json, 3)["anchor"] = serde_json::to_value(anchor).expect("an anchor serializes");
    object(&mut json, 3)["ability_cooldowns"] = timer(SpellKey::Anchor, 200);
    json
}

/// `psions` a tick on, its timers down a tick: what the edits of `a_tick_on` start from.
pub(super) fn ticked(json: &mut Value) {
    object(json, 1)["ability_cooldowns"][0]["left"] = json!(99);
    object(json, 3)["ability_cooldowns"][0]["left"] = json!(199);
}
