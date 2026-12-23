//! The Shield Regeneration Aura through the whole sim (module docs), the Shield Battery's Regeneration Field, with the
//! real defs: a Shield Battery round Lancers, a Talon and a Beacon of its owner's and an enemy's Lancer, with no
//! auto-targeting, so that nothing fights ([`game`]). The Shields regenerate at 4 a second (`systems/combat.md >
//! ShieldRegenRate`), 6 within the field for its owner's ground units and buildings.

use glam::Vec2;

use super::*;
use crate::command::{Ability, Command, PlayerCommand};
use crate::ids::ObjectId;
use crate::player::Faction;
use crate::scenario::SpawnAt;
use crate::sim::Reject;
use crate::testing::{ScenarioBuilder, TestSim};
use crate::units::{TICKS_PER_SECOND, TilePos};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
/// Player 1's Shield Battery.
const BATTERY: ObjectId = ObjectId(1);
/// Player 1's Lancer 200 su from the Battery.
const NEAR: ObjectId = ObjectId(2);
/// Player 1's Lancer 319 su from the Battery, the field's radius 320.
const EDGE_IN: ObjectId = ObjectId(3);
/// Player 1's Lancer 321 su from the Battery.
const EDGE_OUT: ObjectId = ObjectId(4);
/// Player 2's Lancer 200 su from the Battery.
const ENEMY: ObjectId = ObjectId(5);
/// Player 1's Beacon, its centre within the radius.
const BEACON: ObjectId = ObjectId(6);
/// Player 1's Talon, an aircraft, above the Battery.
const TALON: ObjectId = ObjectId(7);
/// Player 1's second Shield Battery, 400 su from the first, when there is one: 200 su from `NEAR`.
const SECOND: ObjectId = ObjectId(8);
const AT: Vec2 = Vec2::new(1000.0, 700.0);

/// The game of the module docs, with a second Battery if `two`, its objects' Shields at 0, a tick in.
fn game(two: bool) -> TestSim {
    let at = |x: f32, y: f32| SpawnAt::Point(AT + Vec2::new(x, y));
    let mut builder = ScenarioBuilder::new(&format!("{}\n", ".".repeat(60)).repeat(22))
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Colonists)
        .spawn(ObjectKind::ShieldBattery, Some(P1), at(0.0, 0.0))
        .spawn(ObjectKind::Lancer, Some(P1), at(200.0, 0.0))
        .spawn(ObjectKind::Lancer, Some(P1), at(0.0, 319.0))
        .spawn(ObjectKind::Lancer, Some(P1), at(0.0, -321.0))
        .spawn(ObjectKind::Lancer, Some(P2), at(-200.0, 0.0))
        .spawn(ObjectKind::Beacon, Some(P1), SpawnAt::Tile(TilePos::new(15, 12)))
        .spawn(ObjectKind::Talon, Some(P1), at(0.0, 0.0));
    if two {
        builder = builder.spawn(ObjectKind::ShieldBattery, Some(P1), at(400.0, 0.0));
    }
    let mut t = builder.start();
    t.without_auto_targeting();
    t.step();
    damage_all(&mut t);
    t
}

/// Every object's Shields at 0.
fn damage_all(t: &mut TestSim) {
    let ids: Vec<ObjectId> = t.sim().objects().map(|o| o.id).collect();
    for id in ids {
        let o = t.sim_mut().object_mut(id).unwrap();
        o.shields = o.shields.map(|_| 0.0);
    }
}

fn shields(t: &TestSim, id: ObjectId) -> f32 {
    t.sim().object(id).unwrap().shields.unwrap()
}

/// What each of `ids`' Shields gain over `ticks` from now.
fn gains(t: &mut TestSim, ids: &[ObjectId], ticks: u32) -> Vec<f32> {
    let before: Vec<f32> = ids.iter().map(|&id| shields(t, id)).collect();
    t.run(ticks);
    (ids.iter().zip(before))
        .map(|(&id, before)| shields(t, id) - before)
        .collect()
}

/// What `id`'s Shields gain over a second from now.
fn gain_in_a_second(t: &mut TestSim, id: ObjectId) -> f32 {
    gains(t, &[id], TICKS_PER_SECOND)[0]
}

/// The distance from the Battery's centre to `id`'s, space units.
fn distance(t: &TestSim, id: ObjectId) -> f32 {
    t.sim()
        .object(BATTERY)
        .unwrap()
        .pos
        .distance(t.sim().object(id).unwrap().pos)
}

/// `factions/colonists/units/shield_battery.md > Regeneration Field`'s case: a damaged own Lancer within 5 grid units
/// regains its Shields at 6 a second, one just inside too, edge included; one just outside at 4, as an enemy's within.
#[test]
fn an_own_unit_within_regains_6_a_second_one_outside_or_an_enemy_s_4() {
    let mut t = game(false);
    assert_eq!((distance(&t, EDGE_IN), distance(&t, EDGE_OUT)), (319.0, 321.0));
    let gained = gains(&mut t, &[NEAR, EDGE_IN, EDGE_OUT, ENEMY], TICKS_PER_SECOND);
    assert_eq!(
        gained,
        vec![6.0, 6.0, 4.0, 4.0],
        "near, at the edge, outside, an enemy's"
    );
}

/// An own building within regains 6 a second, and so does the Battery itself; an own aircraft within, 4, its own rate
/// (the Battery's field affects its owner's ground units and buildings only).
#[test]
fn an_own_building_and_the_battery_itself_regain_6_a_second_an_own_aircraft_4() {
    let mut t = game(false);
    assert!(distance(&t, BEACON) < 320.0, "{}", distance(&t, BEACON));
    let gained = gains(&mut t, &[BEACON, BATTERY], TICKS_PER_SECOND / 2);
    assert_eq!(gained, vec![3.0, 3.0], "half a second");
    // The Talon glides on: by the tick, while it is within.
    for _ in 0..TICKS_PER_SECOND {
        let before = shields(&t, TALON);
        t.step();
        assert!(distance(&t, TALON) < 300.0, "{}", distance(&t, TALON));
        assert_eq!(shields(&t, TALON) - before, 0.125);
    }
}

/// Who an aura affects, by its def's domain and the type's: Ground, the ground units and the buildings; Air, the
/// aircraft; Universal, all of them.
#[test]
fn an_aura_affects_the_types_of_its_domain() {
    use ObjectKind::{Beacon, Lancer, Talon};
    let takes = |domain| [Lancer, Beacon, Talon].map(|kind| affects(domain, kind));
    assert_eq!(takes(TargetDomain::Ground), [true, true, false]);
    assert_eq!(takes(TargetDomain::Air), [false, false, true]);
    assert_eq!(takes(TargetDomain::Universal), [true, true, true]);
}

/// Two Batteries' fields over one Lancer don't stack: 6 a second, not 8.
#[test]
fn two_fields_add_their_bonus_once() {
    let mut t = game(true);
    assert_eq!(distance(&t, SECOND), 400.0);
    assert_eq!(gain_in_a_second(&mut t, NEAR), 6.0);
}

/// A Battery in stasis, then disabled, gives nothing while held, and gives again as it is released
/// (`systems/mechanics/stasis.md`, `systems/mechanics/disable.md`).
#[test]
fn a_held_battery_gives_nothing_until_it_is_released() {
    let mut t = game(false);
    let tick = t.sim().tick();
    t.sim_mut().object_mut(BATTERY).unwrap().stasis = Some(tick + 2 * TICKS_PER_SECOND);
    assert!(!gives(t.sim().object(BATTERY).unwrap()));
    assert_eq!(gain_in_a_second(&mut t, NEAR), 4.0, "in stasis");
    t.run(TICKS_PER_SECOND + 1);
    assert!(gives(t.sim().object(BATTERY).unwrap()), "released");
    assert_eq!(gain_in_a_second(&mut t, NEAR), 6.0, "after the stasis");
    t.sim_mut().object_mut(NEAR).unwrap().shields = Some(0.0);
    let tick = t.sim().tick();
    let mut lancer = ObjectKind::Lancer.def().clone();
    lancer.unit.as_mut().unwrap().spells = crate::disable::any_disable(2 * TICKS_PER_SECOND);
    let _lancer = crate::defs::test_defs::TestDef::set(lancer);
    t.sim_mut().object_mut(BATTERY).unwrap().disabled = Some(
        crate::disable::Tether {
            caster: ENEMY,
            until: tick + 2 * TICKS_PER_SECOND,
        }
        .into(),
    );
    assert_eq!(gain_in_a_second(&mut t, NEAR), 4.0, "disabled");
    t.run(TICKS_PER_SECOND + 1);
    assert!(gives(t.sim().object(BATTERY).unwrap()), "released");
    assert_eq!(gain_in_a_second(&mut t, NEAR), 6.0, "after the Disable");
}

/// The field spends no energy: the Battery's goes up by its regeneration alone, and no command switches a field
/// (the Battery's abilities are its two casts).
#[test]
fn the_field_spends_no_energy_and_no_command_switches_it() {
    let mut t = game(false);
    let energy = |t: &TestSim| crate::energy::points(t.sim().object(BATTERY).unwrap().energy.unwrap());
    let before = energy(&t);
    t.run(TICKS_PER_SECOND * 4);
    assert!(
        (energy(&t) - before - 3.0).abs() < 0.01,
        "0.75 a second: {} to {}",
        before,
        energy(&t)
    );
    let def = ObjectKind::ShieldBattery.def().unit.as_ref().unwrap();
    assert!(
        def.spells
            .iter()
            .all(|spell| spell.on_unit(crate::defs::OnUnitEffect::Overcharge).is_some()
                || spell.on_unit(crate::defs::OnUnitEffect::Stasis).is_some())
    );
    // A command that names none of its abilities is refused as for any unit without them.
    let command = PlayerCommand {
        player: P1,
        command: Command::Ability {
            units: vec![BATTERY],
            ability: Ability::Mirage,
        },
    };
    assert_eq!(t.sim().validate(&command).err(), Some(Reject::LacksAbility));
}

/// An Overcharged Lancer within regenerates at 6 a second up to its raised maximum (`crate::overcharge`).
#[test]
fn an_overcharged_unit_regenerates_to_its_raised_maximum() {
    let mut t = game(false);
    let tick = t.sim().tick();
    let o = t.sim_mut().object_mut(NEAR).unwrap();
    crate::overcharge::give(o, 50.0, tick + 600);
    o.shields = Some(0.0);
    assert_eq!(gain_in_a_second(&mut t, NEAR), 6.0);
    t.run(TICKS_PER_SECOND * 15);
    assert_eq!(shields(&t, NEAR), 70.0, "its 20 and the Overcharge's 50");
}

/// Saved and loaded, the field gives as before: nothing of it is saved.
#[test]
fn a_loaded_game_s_fields_give() {
    let mut t = game(false);
    let json = serde_json::to_string(t.sim()).unwrap();
    assert!(!json.contains("regeneration_aura"), "no state");
    let mut loaded: crate::sim::Sim = serde_json::from_str(&json).unwrap();
    assert_eq!(loaded.state_hash(), t.sim().state_hash());
    let before = loaded.object(NEAR).unwrap().shields.unwrap();
    for _ in 0..TICKS_PER_SECOND {
        loaded.step(&crate::command::TickInputs::default());
    }
    assert_eq!(loaded.object(NEAR).unwrap().shields.unwrap() - before, 6.0);
    t.run(TICKS_PER_SECOND);
    assert_eq!(loaded.state_hash(), t.sim().state_hash());
}
