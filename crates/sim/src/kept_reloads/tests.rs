use std::collections::BTreeMap;

use glam::Vec2;

use super::*;
use crate::combat::AttackState;
use crate::defs::CONVERT_TICKS;
use crate::defs::ObjectKind::{RifleLegionnaire, SabreLegionnaire};
use crate::defs::test_defs::TestDef;
use crate::ids::ObjectId;
use crate::toggle;

/// The Sabre's and the Rifle's reloads in these tests, longer than a round trip of switches.
const SABRE_RELOAD: u32 = 40;
const RIFLE_RELOAD: u32 = 24;

/// The Legionnaire's pair whose weapons keep their reloads (`ModeToggleDef::keeps_reloads`), with long reloads.
fn keeping_pair() -> [TestDef; 2] {
    [(SabreLegionnaire, SABRE_RELOAD), (RifleLegionnaire, RIFLE_RELOAD)].map(|(kind, reload)| {
        TestDef::unit(kind, |unit| {
            unit.mode_toggle.as_mut().unwrap().keeps_reloads = true;
            unit.attack.as_mut().unwrap().reload_ticks = reload;
        })
    })
}

/// A Sabre with its attack in `phase`, `elapsed` ticks in, in a table of one.
fn sabre(phase: Option<AttackPhase>, elapsed: u32) -> BTreeMap<ObjectId, Object> {
    let attack = AttackState {
        phase,
        elapsed,
        ..AttackState::default()
    };
    let o = Object {
        attack: Some(attack),
        ..Object::new(ObjectId(1), SabreLegionnaire, None, Vec2::ZERO)
    };
    BTreeMap::from([(o.id, o)])
}

/// A Convert pressed on the unit (`Sim::use_ability`, the forms sharing everything but the weapon).
fn press(objects: &mut BTreeMap<ObjectId, Object>) {
    let o = objects.get_mut(&ObjectId(1)).unwrap();
    toggle::hold(o);
    o.kind = toggle::converts_to(o.kind).unwrap();
}

/// The Modes step of tick `now`.
fn modes(objects: &mut BTreeMap<ObjectId, Object>, now: Tick) {
    let clock = Clock {
        now,
        research: Research::NONE,
    };
    toggle::step(objects, ObjectId(2), clock);
}

fn attack(objects: &BTreeMap<ObjectId, Object>) -> (Option<AttackPhase>, u32) {
    let attack = objects[&ObjectId(1)].attack.as_ref().unwrap();
    (attack.phase, attack.elapsed)
}

/// `factions/colonists/units/weapon_conversion.md > Slinger (Missile ↔ Rifle)`: a salvo fired, then two presses at
/// once. The switch, deferred to the Cooldown's end, starts as the Reloading does (tick 10), the switch back follows it
/// (two conversions), and the first weapon is in hand again at tick 26 with its reload 16 ticks in: phase 5e ends it in
/// tick 50, its full reload after the salvo, as if it had never left.
#[test]
fn a_round_trip_before_the_reload_ends_leaves_it_running() {
    let _defs = keeping_pair();
    let mut objects = sabre(Some(AttackPhase::Reloading), 0);
    press(&mut objects);
    modes(&mut objects, 10);
    let kept = KeptReload {
        weapon: Weapon::of(SabreLegionnaire),
        ready_at: 10 + SABRE_RELOAD,
    };
    assert_eq!(objects[&ObjectId(1)].kept_reloads, [kept]);
    assert_eq!(attack(&objects), (None, 0), "the Rifle starts ready");
    press(&mut objects);
    for now in 11..=10 + 2 * CONVERT_TICKS {
        modes(&mut objects, now);
    }
    assert_eq!(toggle::form(&objects[&ObjectId(1)]), SabreLegionnaire);
    let left = 10 + SABRE_RELOAD - (10 + 2 * CONVERT_TICKS);
    assert_eq!(attack(&objects), (Some(AttackPhase::Reloading), SABRE_RELOAD - left));
    assert!(objects[&ObjectId(1)].kept_reloads.is_empty());
}

/// A weapon back in hand after its reload's end is ready at once.
#[test]
fn a_weapon_back_after_its_reload_is_ready() {
    let _defs = keeping_pair();
    let mut objects = sabre(Some(AttackPhase::Reloading), SABRE_RELOAD - 5);
    press(&mut objects);
    modes(&mut objects, 0);
    assert_eq!(objects[&ObjectId(1)].kept_reloads[0].ready_at, 5);
    for now in 1..=CONVERT_TICKS {
        modes(&mut objects, now);
    }
    assert_eq!(toggle::form(&objects[&ObjectId(1)]), RifleLegionnaire);
    press(&mut objects);
    for now in CONVERT_TICKS + 1..=2 * CONVERT_TICKS + 1 {
        modes(&mut objects, now);
    }
    assert_eq!(toggle::form(&objects[&ObjectId(1)]), SabreLegionnaire);
    assert_eq!(attack(&objects), (None, 0));
    assert!(objects[&ObjectId(1)].kept_reloads.is_empty());
}

/// The arriving weapon's own reload, kept as it left, runs on as it arrives: the Rifle, away with its reload still
/// running, is back in hand after one conversion with 1 tick of that reload run.
#[test]
fn the_arriving_weapon_resumes_its_own_reload() {
    let _defs = keeping_pair();
    let mut objects = sabre(None, 0);
    let rifle = KeptReload {
        weapon: Weapon::of(RifleLegionnaire),
        ready_at: CONVERT_TICKS + RIFLE_RELOAD - 1,
    };
    objects.get_mut(&ObjectId(1)).unwrap().kept_reloads = vec![rifle];
    press(&mut objects);
    for now in 0..CONVERT_TICKS {
        modes(&mut objects, now);
        assert_eq!(
            objects[&ObjectId(1)].kept_reloads,
            [rifle],
            "a ready Sabre keeps nothing"
        );
    }
    modes(&mut objects, CONVERT_TICKS);
    assert_eq!(toggle::form(&objects[&ObjectId(1)]), RifleLegionnaire);
    assert_eq!(
        attack(&objects),
        (
            Some(AttackPhase::Reloading),
            RIFLE_RELOAD - (CONVERT_TICKS + RIFLE_RELOAD - 1 - CONVERT_TICKS)
        )
    );
    assert!(objects[&ObjectId(1)].kept_reloads.is_empty());
}

/// A switch whose toggle doesn't keep reloads keeps none: the new weapon starts ready, the old one's reload is gone.
#[test]
fn a_toggle_that_does_not_keep_reloads_keeps_none() {
    let mut objects = sabre(Some(AttackPhase::Reloading), 0);
    press(&mut objects);
    for now in 0..=CONVERT_TICKS {
        modes(&mut objects, now);
    }
    press(&mut objects);
    for now in CONVERT_TICKS + 1..=2 * CONVERT_TICKS + 1 {
        modes(&mut objects, now);
    }
    assert_eq!(toggle::form(&objects[&ObjectId(1)]), SabreLegionnaire);
    assert_eq!(attack(&objects), (None, 0));
    assert!(objects[&ObjectId(1)].kept_reloads.is_empty());
}
