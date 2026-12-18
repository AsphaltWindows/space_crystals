//! The frozen units' invariants: X1, stasis (`crate::stasis`; `factions/colonists/units/shield_battery.md > Stasis
//! Shield`), and Y2, a Transport's delay (`crate::transport`; `factions/colonists/units/transporter.md > Transport`).
//!
//! - **X1, in the state**: only a unit is ever in stasis, never a structure; its stasis ends after the next tick and
//!   within the longest stasis of any source from now, a Stasis Shield's or a cast on itself's
//!   (`SpellDef::stasis_time`; `Sim::stasis`, released in the scan of the falls); it is in no Transport's delay (each
//!   cast refuses the other's target); and no unit aboard a carrier or in a building is in stasis (a carrier's Load of
//!   it is refused).
//! - **X1, from a tick to the next**: a unit in stasis at both checks is frozen in time: it kept its position, facing,
//!   HP, Shields and energy exactly, and gained no buff (its buffs' ends move on with the stasis: F1 bounds them).
//! - **Y2**: a unit in a Transport's delay arrives after this tick and within the longest Transport's delay from now
//!   (`Sim::transport`, `Sim::step_transports`); in the delay at both checks, it kept its position and facing exactly.
//!   Its arrival is the tick's `SimEvent::Transported`, which ends the delay: such a unit is in none at the second
//!   check.
//! - **X2** (`systems/mechanics/stasis.md > Rules`, Orders are dropped, Frozen in time; `crate::stasis::drops_orders`):
//!   a unit in stasis has no order, current or queued, but a deploy under way (a process, which pauses), engages no
//!   object or location, and has no attack sequence under way (Aiming or Firing).

use std::collections::BTreeMap;

use glam::Vec2;

use super::Violation;
use crate::buffs::BuffKind;
use crate::combat::AttackPhase;
use crate::defs::{Category, ObjectKind, OnUnitEffect, SpellDef};
use crate::ids::ObjectId;
use crate::object::Object;
use crate::sim::Sim;
use crate::units::Tick;

/// The units in stasis or in a Transport's delay at a check, as they were (module docs).
#[derive(Clone, Debug, Default)]
pub(crate) struct Frozen(BTreeMap<ObjectId, Frame>);

#[derive(Clone, Debug)]
struct Frame {
    pos: Vec2,
    facing: f32,
    hp: Option<f32>,
    shields: Option<f32>,
    energy: Option<u32>,
    buffs: Vec<BuffKind>,
    stasis: bool,
    delay: bool,
}

impl Frozen {
    pub(crate) fn of(sim: &Sim) -> Self {
        let frames = (sim.objects())
            .filter(|o| o.stasis.is_some() || o.transport.is_some())
            .map(|o| {
                let frame = Frame {
                    pos: o.pos,
                    facing: o.facing,
                    hp: o.hp,
                    shields: o.shields,
                    energy: o.energy,
                    buffs: o.buffs.iter().map(|buff| buff.ability).collect(),
                    stasis: o.stasis.is_some(),
                    delay: o.transport.is_some(),
                };
                (o.id, frame)
            })
            .collect();
        Self(frames)
    }
}

/// The longest time of any type's spell's that `time` gives, ticks.
fn longest(time: impl Fn(&SpellDef) -> Option<Tick>) -> Tick {
    (ObjectKind::ALL.iter())
        .filter_map(|kind| kind.def().unit.as_ref())
        .flat_map(|unit| unit.spells.iter())
        .filter_map(time)
        .max()
        .unwrap_or(0)
}

/// X1 and Y2 (module docs), against the units frozen at the check before.
pub(super) fn frozen(sim: &Sim, before: &Frozen) -> Result<(), Violation> {
    let now = sim.tick();
    let stasis = longest(SpellDef::stasis_time);
    let delay = longest(|spell| spell.on_unit(OnUnitEffect::Transport).map(|cast| cast.time));
    for held in sim.held() {
        let o = &held.object;
        if o.stasis.is_some() {
            return Err(fail(
                o,
                "X1",
                "is in stasis aboard a carrier or in a building".to_string(),
            ));
        }
    }
    for o in sim.objects() {
        if let Some(until) = o.stasis {
            if o.def().category != Category::Unit {
                return Err(fail(o, "X1", "is in stasis, not a unit".to_string()));
            }
            if until <= now.saturating_add(1) || until > now.saturating_add(stasis) {
                let message = format!(
                    "is in stasis until tick {until}, not after tick {} and by tick {}",
                    now + 1,
                    now + stasis
                );
                return Err(fail(o, "X1", message));
            }
            if o.transport.is_some() {
                return Err(fail(o, "X1", "is in stasis and in a Transport's delay".to_string()));
            }
        }
        if let Some(transport) = o.transport
            && (transport.arrives <= now || transport.arrives > now.saturating_add(delay))
        {
            let arrives = transport.arrives;
            let message = format!(
                "arrives at tick {arrives}, not after tick {now} and by tick {}",
                now + delay
            );
            return Err(fail(o, "Y2", message));
        }
        let Some(b) = before.0.get(&o.id) else {
            continue;
        };
        if b.stasis
            && o.stasis.is_some()
            && let Some(problem) = thawed(b, o)
        {
            return Err(fail(o, "X1", format!("is in stasis and {problem}")));
        }
        if b.delay && o.transport.is_some() && (o.pos != b.pos || o.facing != b.facing) {
            let message = format!(
                "is in a Transport's delay and moved from {} facing {} to {} facing {}",
                b.pos, b.facing, o.pos, o.facing
            );
            return Err(fail(o, "Y2", message));
        }
    }
    Ok(())
}

/// What changed of `o`, in stasis since the check before, where it was `b`, if anything (module docs).
fn thawed(b: &Frame, o: &Object) -> Option<String> {
    if o.pos != b.pos || o.facing != b.facing {
        return Some(format!(
            "moved from {} facing {} to {} facing {}",
            b.pos, b.facing, o.pos, o.facing
        ));
    }
    if o.hp != b.hp || o.shields != b.shields {
        let (hp, shields) = (o.hp, o.shields);
        return Some(format!(
            "its HP and Shields went from {:?}, {:?} to {hp:?}, {shields:?}",
            b.hp, b.shields
        ));
    }
    if o.energy != b.energy {
        return Some(format!("its energy went from {:?} to {:?}", b.energy, o.energy));
    }
    let gained = o.buffs.iter().find(|buff| !b.buffs.contains(&buff.ability))?;
    Some(format!("gained {:?}", gained.ability))
}

/// X2 (module docs): no unit in stasis has an order, but a deploy under way, nor an attack target or sequence.
pub(super) fn orders(sim: &Sim) -> Result<(), Violation> {
    for o in (sim.objects()).filter(|o| o.stasis.is_some()) {
        if let Some(orders) = &o.orders {
            if !orders.queue.is_empty() {
                return Err(fail(
                    o,
                    "X2",
                    format!("is in stasis with {} orders queued", orders.queue.len()),
                ));
            }
            if let Some(active) = orders.current.as_ref().filter(|_| !orders.deploying()) {
                return Err(fail(
                    o,
                    "X2",
                    format!("is in stasis carrying out {:?}", active.order.kind),
                ));
            }
        }
        let Some(attack) = &o.attack else {
            continue;
        };
        if attack.target.is_some() || attack.location.is_some() {
            let message = format!("is in stasis engaging {:?} or {:?}", attack.target, attack.location);
            return Err(fail(o, "X2", message));
        }
        let phase = attack.phase;
        let under_way = matches!(
            phase,
            Some(
                AttackPhase::Aiming { .. }
                    | AttackPhase::AimingAt { .. }
                    | AttackPhase::Firing { .. }
                    | AttackPhase::FiringAt { .. }
            )
        );
        if under_way {
            return Err(fail(
                o,
                "X2",
                format!("is in stasis with its attack {phase:?} under way"),
            ));
        }
    }
    Ok(())
}

fn fail(o: &Object, invariant: &'static str, problem: String) -> Violation {
    Violation {
        invariant,
        message: format!("#{} ({:?}) {problem}", o.id.0, o.kind),
        at: o.pos,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::command::TickInputs;
    use crate::ids::PlayerId;
    use crate::scenario::SpawnAt;
    use crate::testing::ScenarioBuilder;
    use crate::testing::invariants::Invariants;

    const P1: PlayerId = PlayerId(1);

    /// Player 1's Shield Battery (1) in stasis until tick 100, its Shield Battery (2) in its Transport's delay
    /// until tick 10, cast by its Transporter (3), and its Generator (4), as saved at tick 0.
    fn saved() -> serde_json::Value {
        let builder = ScenarioBuilder::new(&format!("{}\n", ".".repeat(30)).repeat(20))
            .spawn(
                ObjectKind::ShieldBattery,
                Some(P1),
                SpawnAt::Point(Vec2::new(112.0, 112.0)),
            )
            .spawn(
                ObjectKind::ShieldBattery,
                Some(P1),
                SpawnAt::Point(Vec2::new(400.0, 112.0)),
            )
            .spawn(
                ObjectKind::Transporter,
                Some(P1),
                SpawnAt::Point(Vec2::new(700.0, 112.0)),
            )
            .spawn(
                ObjectKind::Generator,
                Some(P1),
                SpawnAt::Tile(crate::units::TilePos::new(12, 12)),
            );
        let mut json = serde_json::to_value(Sim::new(&builder.build())).expect("a state serializes");
        object(&mut json, 1)["stasis"] = json!(100);
        object(&mut json, 2)["transport"] = json!({ "caster": 3, "arrives": 10 });
        json
    }

    fn object(json: &mut serde_json::Value, n: u32) -> &mut serde_json::Value {
        let objects = json["objects"].as_array_mut().expect("the objects are a list");
        objects.iter_mut().find(|o| o["id"] == n).expect("in the state")
    }

    fn load(json: serde_json::Value) -> Sim {
        serde_json::from_value(json).expect("the edited state loads")
    }

    /// The checks of the state as saved with `edit`, after the state as saved.
    fn check(edit: impl Fn(&mut serde_json::Value)) -> Result<(), Violation> {
        let mut json = saved();
        edit(&mut json);
        Invariants::new(&load(saved())).check_rules(&load(json), &TickInputs::default())
    }

    fn broken(edit: impl Fn(&mut serde_json::Value), invariant: &str, problem: &str) {
        let violation = check(edit).unwrap_err();
        assert_eq!(violation.invariant, invariant, "{violation:?}");
        assert!(violation.message.contains(problem), "{problem}: {violation:?}");
    }

    /// `n` moved by 8 su along x.
    fn moved(json: &mut serde_json::Value, n: u32) {
        let pos = &mut object(json, n)["pos"];
        pos[0] = json!(pos[0].as_f64().unwrap() + 8.0);
    }

    /// The negative test: a structure in stasis, a stasis too long or over, one in a Transport's delay, and a unit
    /// in stasis that moved, turned, lost HP, Shields or energy or gained a buff break X1; a Transport's delay too
    /// long or over, and a unit in it that moved, break Y2. The state as saved keeps them, and so does a unit that
    /// moves as its stasis starts.
    #[test]
    fn a_stasis_or_a_delay_that_thaws_breaks_x1_or_y2() {
        assert_eq!(check(|_| {}), Ok(()), "as saved");
        let last = longest(SpellDef::stasis_time);
        assert_eq!(
            check(|json| object(json, 1)["stasis"] = json!(last)),
            Ok(()),
            "a stasis cast now"
        );
        assert_eq!(
            check(|json| object(json, 1)["stasis"] = json!(2)),
            Ok(()),
            "a tick more"
        );
        let start = |json: &mut serde_json::Value| {
            object(json, 3)["stasis"] = json!(50);
            moved(json, 3);
        };
        assert_eq!(check(start), Ok(()), "moved as its stasis starts");
        broken(|json| object(json, 4)["stasis"] = json!(50), "X1", "not a unit");
        broken(|json| object(json, 1)["stasis"] = json!(last + 1), "X1", "by tick 256");
        broken(|json| object(json, 1)["stasis"] = json!(1), "X1", "not after tick 1");
        broken(
            |json| object(json, 1)["transport"] = json!({ "caster": 3, "arrives": 10 }),
            "X1",
            "and in a Transport's delay",
        );
        broken(|json| moved(json, 1), "X1", "moved");
        broken(|json| object(json, 1)["facing"] = json!(1.0), "X1", "moved");
        broken(|json| object(json, 1)["hp"] = json!(1.0), "X1", "HP and Shields");
        broken(|json| object(json, 1)["shields"] = json!(1.0), "X1", "HP and Shields");
        broken(|json| object(json, 1)["energy"] = json!(0), "X1", "energy");
        let buff = crate::buffs::Buff {
            ability: BuffKind::Overcharge,
            until: 100,
            max_shields: 10.0,
        };
        let overcharge = serde_json::to_value([buff]).expect("a buff serializes");
        broken(
            |json| object(json, 1)["buffs"] = overcharge.clone(),
            "X1",
            "gained Overcharge",
        );
        broken(
            |json| object(json, 2)["transport"] = json!({ "caster": 3, "arrives": 33 }),
            "Y2",
            "by tick 32",
        );
        broken(
            |json| object(json, 2)["transport"] = json!({ "caster": 3, "arrives": 0 }),
            "Y2",
            "not after tick 0",
        );
        broken(|json| moved(json, 2), "Y2", "moved");
    }

    /// The negative test: a unit in stasis with an order queued or under way, but a deploy, an attack target or
    /// location, or an attack Aiming or Firing breaks X2. One in its attack's Cooldown or Reloading keeps it.
    #[test]
    fn a_unit_in_stasis_with_an_order_or_an_attack_under_way_breaks_x2() {
        use crate::combat::{AttackPhase, AttackState};
        use crate::orders::{ActiveOrder, Behaviour, Order, OrderGroup, OrderKind, Target};
        let edited = |edit: &dyn Fn(&mut Object)| {
            let mut sim = load(saved());
            edit(sim.object_mut(ObjectId(1)).expect("in the state"));
            Invariants::new(&load(saved())).check_rules(&sim, &TickInputs::default())
        };
        let broken = |edit: &dyn Fn(&mut Object), problem: &str| {
            let violation = edited(edit).unwrap_err();
            assert_eq!(violation.invariant, "X2", "{violation:?}");
            assert!(violation.message.contains(problem), "{problem}: {violation:?}");
        };
        let order = Order {
            kind: OrderKind::Move(Target::Point(Vec2::ONE)),
            group: OrderGroup(0),
            slot: None,
        };
        let attack = |phase, target| {
            move |o: &mut Object| {
                o.attack = Some(AttackState {
                    target,
                    phase: Some(phase),
                    ..Default::default()
                })
            }
        };
        for phase in [AttackPhase::Cooldown, AttackPhase::Reloading] {
            assert_eq!(edited(&attack(phase, None)), Ok(()), "{phase:?}");
        }
        let queued = |o: &mut Object| o.orders.as_mut().expect("orders").queue.push_back(order.clone());
        broken(&queued, "1 orders queued");
        let current = |o: &mut Object| {
            o.orders.as_mut().expect("orders").current = Some(ActiveOrder {
                order: order.clone(),
                since: 0,
                state: Behaviour::default(),
            })
        };
        broken(&current, "carrying out Move");
        broken(&attack(AttackPhase::Reloading, Some(ObjectId(3))), "engaging");
        broken(&attack(AttackPhase::Firing { target: None }, None), "Firing");
        broken(&attack(AttackPhase::Aiming { target: ObjectId(3) }, None), "Aiming");
    }
}
