//! The weapons' clocks: the reload invariant R2 (`crate::kept_reloads`, `crate::combat`;
//! `systems/mechanics/multiple_weapons.md > Rules`) and the ramp invariant R3 (`combat::ramp`;
//! `systems/mechanics/damage_ramp.md`). Held units too.
//!
//! - **R2**: each weapon's own clock is within 0 and its Reload. A weapon away in its reload (`Object::kept_reloads`)
//!   is one of its form's, kept once, and not the one in hand, but while a switch that runs to its end is under way
//!   (`toggle::start` keeps the old weapon's reload as it begins, and the form is the old one's till it ends). A kept
//!   reload new since the check before ends within its Reload from now: its
//!   type's, or with the effects on it (`combat::weapons`) now or at the check before, if longer. Past its tick it is
//!   ready, so no lower bound. The one in hand, in its Reloading, has spent at most its Reload in it, by the same
//!   measure, or, for a unit inside a holder whose occupants fire, the Reload of the attack it fires there
//!   (`combat::occupant_weapon`, a stand-in's for some kinds: `systems/mechanics/garrisoning.md > Archetypes`): a phase ends at the start of the combat step once it has run its course
//!   (`combat::phases::run`), so an effect that shortens it leaves it past its end until the next.
//! - **R3**: a ramp under way (`AttackState::ramp`) is on an attack in hand that has one, and has counted the hit
//!   that started it (`combat::Ramp::hits`). From a check to the next, an attack lands a hit at most, so a ramp either
//!   started in this tick, back at its start at 1 hit, or counts on from the check before on the same target, by a
//!   hit at most.

use std::collections::BTreeMap;

use super::Violation;
use crate::augmentation::Research;
use crate::combat::{self, AttackPhase, WeaponSlots};
use crate::defs::OccupantFire;
use crate::ids::ObjectId;
use crate::kept_reloads::{KeptReload, Weapon};
use crate::network::Place;
use crate::object::Object;
use crate::sim::Sim;
use crate::units::Tick;

/// What R2 and R3 remember of each armed object from a check to the next.
#[derive(Clone, Debug, Default)]
pub(crate) struct Clocks(BTreeMap<ObjectId, Clock>);

#[derive(Clone, Debug)]
struct Clock {
    /// The weapon in hand and its Reload with the effects on it, if longer than its type's.
    hand: (Weapon, u32),
    kept: Vec<KeptReload>,
    /// The target of its ramp under way and its hits on it.
    ramp: Option<(ObjectId, u32)>,
}

impl Clocks {
    pub(crate) fn of(sim: &Sim) -> Self {
        let held = sim.held().map(|held| &held.object);
        let clocks = (sim.objects().chain(held))
            .filter(|o| o.attack.is_some() || !o.kept_reloads.is_empty())
            .map(|o| {
                let clock = Clock {
                    hand: (in_hand(o), reload_in_hand(sim, o)),
                    kept: o.kept_reloads.clone(),
                    ramp: (o.attack.as_ref()).and_then(|attack| attack.ramp.map(|ramp| (ramp.target, ramp.hits))),
                };
                (o.id, clock)
            })
            .collect();
        Self(clocks)
    }
}

fn fail(o: &Object, invariant: &'static str, problem: String) -> Violation {
    Violation {
        invariant,
        message: format!("#{} ({:?}) {problem}", o.id.0, o.kind),
        at: o.pos,
    }
}

/// `o`'s weapon in hand.
fn in_hand(o: &Object) -> Weapon {
    Weapon {
        form: crate::toggle::form(o),
        slot: o.attack.as_ref().map_or(0, |attack| attack.weapon),
    }
}

/// The Reload of `o`'s weapon in `slot` of its form: its type's, or with the effects on it now if longer.
fn reload_of(sim: &Sim, o: &Object, slot: u8) -> u32 {
    let own = combat::weapons_in_hand(o)
        .slot(slot)
        .map_or(0, |attrs| attrs.reload_ticks);
    let mut slots = WeaponSlots::default();
    let effective = (combat::weapons(o, sim.research(), &mut slots).slot(slot)).map_or(0, |attrs| attrs.reload_ticks);
    own.max(effective)
}

/// The Reload of `o`'s weapon in hand ([`reload_of`]), or, inside a holder whose occupants fire, of the attack it
/// fires there, as phase 5e picks it (`combat::occupant_weapon`): at its owner's levels now or at none, if longer.
fn reload_in_hand(sim: &Sim, o: &Object) -> u32 {
    let Some(fire) = fire_inside(sim, o) else {
        return reload_of(sim, o, in_hand(o).slot);
    };
    let at = |research| combat::occupant_weapon(fire, o, research).map_or(0, |attrs| attrs.reload_ticks);
    at(Research::NONE).max(at(sim.research()))
}

/// How the occupants of the holder `o` is held in fire, if it is in one whose type's do, in operation or not.
fn fire_inside(sim: &Sim, o: &Object) -> Option<&'static OccupantFire> {
    let (Place::Building(holder) | Place::Carrier(holder)) = sim.held_unit(o.id)?.place else {
        return None;
    };
    sim.object(holder)?.def().occupants_fire()
}

/// R2 (module docs), against the clocks of the check before.
pub(crate) fn reloads(sim: &Sim, before: &Clocks) -> Result<(), Violation> {
    let now = sim.tick();
    let held = sim.held().map(|held| &held.object);
    for o in sim.objects().chain(held) {
        if let Some(problem) = reload_beyond(sim, o, now, before.0.get(&o.id)) {
            return Err(fail(o, "R2", problem));
        }
    }
    Ok(())
}

/// What breaks R2 in `o` at the end of tick `now`, where it was `before` at the check before, if anything.
fn reload_beyond(sim: &Sim, o: &Object, now: Tick, before: Option<&Clock>) -> Option<String> {
    let hand = in_hand(o);
    let switching = o.mode_toggle.is_some_and(|toggle| toggle.done > 0);
    // The Reload of `weapon` in hand at the check before, if it was.
    let reload_before = |weapon: Weapon| before.filter(|b| b.hand.0 == weapon).map_or(0, |b| b.hand.1);
    for (i, kept) in o.kept_reloads.iter().enumerate() {
        let weapon = kept.weapon;
        if o.kept_reloads[..i].iter().any(|before| before.weapon == weapon) {
            return Some(format!("keeps the reload of {weapon:?} twice"));
        }
        if weapon == hand && !switching {
            return Some(format!("keeps the reload of {weapon:?}, the weapon in hand"));
        }
        let Some(attrs) = combat::weapons_of(weapon.form).slot(weapon.slot) else {
            return Some(format!("keeps the reload of {weapon:?}, no weapon of its form"));
        };
        if before.is_some_and(|b| b.kept.contains(kept)) {
            continue;
        }
        let now_reload = if weapon.form == hand.form {
            reload_of(sim, o, weapon.slot)
        } else {
            0
        };
        let reload = attrs.reload_ticks.max(now_reload).max(reload_before(weapon));
        let left = kept.ready_at.saturating_sub(now);
        if left > reload {
            return Some(format!(
                "keeps {left} ticks of the reload of {weapon:?}, past its {reload}"
            ));
        }
    }
    let attack = o
        .attack
        .as_ref()
        .filter(|attack| attack.phase == Some(AttackPhase::Reloading))?;
    let reload = reload_in_hand(sim, o).max(reload_before(hand));
    (attack.elapsed > reload).then(|| format!("has reloaded {} ticks, past its {reload}", attack.elapsed))
}

/// R3 (module docs), against the clocks of the check before.
pub(super) fn ramps(sim: &Sim, before: &Clocks) -> Result<(), Violation> {
    let now = sim.tick();
    let held = sim.held().map(|held| &held.object);
    for o in sim.objects().chain(held) {
        let Some(ramp) = o.attack.as_ref().and_then(|attack| attack.ramp) else {
            continue;
        };
        if combat::weapons_in_hand(o)
            .cycling()
            .is_none_or(|attrs| attrs.ramp.is_none())
        {
            return Err(fail(
                o,
                "R3",
                "ramps with a weapon in hand that has no ramp".to_string(),
            ));
        }
        if ramp.hits == 0 {
            return Err(fail(o, "R3", "ramps with no hit counted".to_string()));
        }
        let (target, hits) = (ramp.target.0, ramp.hits);
        match before.0.get(&o.id).and_then(|b| b.ramp) {
            _ if hits == 1 => {}
            Some((target_before, hits_before)) if target_before == ramp.target => {
                if !(hits_before..=hits_before.saturating_add(1)).contains(&hits) {
                    return Err(fail(
                        o,
                        "R3",
                        format!("ramps on #{target} at {hits_before} hits, then {hits} in tick {now}"),
                    ));
                }
            }
            _ => {
                return Err(fail(
                    o,
                    "R3",
                    format!("ramps on #{target}, new in tick {now}, at {hits} hits"),
                ));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use glam::Vec2;
    use serde_json::json;

    use super::*;
    use crate::command::TickInputs;
    use crate::defs::ObjectKind;
    use crate::ids::PlayerId;
    use crate::kept_reloads::KeptReload;
    use crate::scenario::SpawnAt;
    use crate::testing::ScenarioBuilder;
    use crate::testing::invariants::Invariants;

    /// Player 1's Demolisher (1) ramping on player 2's Rifle Legionnaire (2) at its third hit, and player 2's Slinger
    /// in its missile form (3), at tick 5, as saved.
    fn saved() -> serde_json::Value {
        let builder = ScenarioBuilder::new(&"................\n".repeat(10))
            .spawn(
                ObjectKind::Demolisher,
                Some(PlayerId(1)),
                SpawnAt::Point(Vec2::new(112.0, 112.0)),
            )
            .spawn(
                ObjectKind::RifleLegionnaire,
                Some(PlayerId(2)),
                SpawnAt::Point(Vec2::new(240.0, 112.0)),
            )
            .spawn(
                ObjectKind::SlingerMissile,
                Some(PlayerId(2)),
                SpawnAt::Point(Vec2::new(240.0, 240.0)),
            );
        let mut json = serde_json::to_value(Sim::new(&builder.build())).expect("a state serializes");
        json["tick"] = json!(5);
        object(&mut json, 1)["attack"]["ramp"] = json!({ "target": 2, "hits": 3 });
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

    /// The Slinger's (3) kept reloads, `kept`, and its sequence in its Reloading for `elapsed` ticks.
    fn reloading(json: &mut serde_json::Value, kept: &[KeptReload], elapsed: u32) {
        let slinger = object(json, 3);
        slinger["kept_reloads"] = serde_json::to_value(kept).expect("kept reloads serialize");
        slinger["attack"]["phase"] = json!("Reloading");
        slinger["attack"]["elapsed"] = json!(elapsed);
    }

    fn kept(form: ObjectKind, slot: u8, ready_at: Tick) -> KeptReload {
        KeptReload {
            weapon: Weapon { form, slot },
            ready_at,
        }
    }

    /// The negative test: a kept reload twice, of the weapon in hand, of no weapon of its form or longer than its
    /// Reload, or a Reloading past it, breaks R2; a ramp on a weapon without one, with no hit, two hits on from the
    /// check before, or on a new target past its first hit, breaks R3. The state as saved keeps them, and so do a ramp
    /// on a new target at its first hit, one a hit on, and a kept reload whose tick has passed.
    #[test]
    fn a_clock_past_its_reload_or_a_ramp_kept_on_a_new_target_breaks_r2_or_r3() {
        let rifle = ObjectKind::SlingerRifle;
        let reload = combat::weapons_of(rifle).slot(0).unwrap().reload_ticks;
        let own = combat::weapons_of(ObjectKind::SlingerMissile)
            .slot(0)
            .unwrap()
            .reload_ticks;
        assert_eq!(check(|_| {}), Ok(()), "as saved");
        let full = [kept(rifle, 0, 5 + reload)];
        assert_eq!(check(|json| reloading(json, &full, own)), Ok(()), "both full");
        assert_eq!(
            check(|json| reloading(json, &[kept(rifle, 0, 1)], 0)),
            Ok(()),
            "a kept reload over"
        );
        let ramp = |target: u32, hits: u32| {
            move |json: &mut serde_json::Value| {
                object(json, 1)["attack"]["ramp"] = json!({ "target": target, "hits": hits });
            }
        };
        assert_eq!(check(ramp(3, 1)), Ok(()), "a ramp on a new target started now");
        assert_eq!(check(ramp(2, 4)), Ok(()), "a ramp a hit on");
        assert_eq!(check(ramp(2, 1)), Ok(()), "a ramp started again on its target");
        let twice = [kept(rifle, 0, 6), kept(rifle, 0, 6)];
        broken(|json| reloading(json, &twice, 0), "R2", "twice");
        let in_hand = [kept(ObjectKind::SlingerMissile, 0, 6)];
        broken(|json| reloading(json, &in_hand, 0), "R2", "the weapon in hand");
        broken(
            |json| reloading(json, &[kept(rifle, 1, 6)], 0),
            "R2",
            "no weapon of its form",
        );
        let long = [kept(rifle, 0, 6 + reload)];
        broken(|json| reloading(json, &long, 0), "R2", "past its");
        broken(|json| reloading(json, &[], own + 1), "R2", "has reloaded");
        broken(
            |json| object(json, 3)["attack"]["ramp"] = json!({ "target": 2, "hits": 1 }),
            "R3",
            "no ramp",
        );
        broken(ramp(2, 0), "R3", "no hit counted");
        broken(ramp(2, 5), "R3", "at 3 hits, then 5");
        broken(ramp(3, 2), "R3", "new in tick 5");
    }
}
