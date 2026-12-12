//! The Regeneration Field through the whole sim (module docs), on Drones a test def gives the Shield Battery's energy
//! and field (`factions/colonists/units/shield_battery.md > Placeholder stats`), round Rifle Legionnaires a test def
//! gives 40 MaxShields and no attack, so that nothing fights ([`game`]).

use glam::Vec2;

use super::*;
use crate::combat::{Hit, resolve};
use crate::command::{Ability, Command, PlayerCommand, TickInputs};
use crate::defs::test_defs::TestDef;
use crate::defs::{
    CastCost, CastTargets, OnUnitDef, OnUnitEffect, PoolDef, PoolStart, Refill, RegenFieldDef, SpellDef,
};
use crate::player::Faction;
use crate::scenario::SpawnAt;
use crate::sim::{Reject, Sim};
use crate::testing::ScenarioBuilder;
use crate::units::TilePos;

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
/// Player 1's Drone with the field.
const CASTER: ObjectId = ObjectId(1);
/// Player 1's Rifle Legionnaire 200 su from the caster.
const NEAR: ObjectId = ObjectId(2);
/// Player 1's Rifle Legionnaire 319 su from the caster, its radius 320.
const EDGE_IN: ObjectId = ObjectId(3);
/// Player 1's Rifle Legionnaire 321 su from the caster.
const EDGE_OUT: ObjectId = ObjectId(4);
/// Player 2's Rifle Legionnaire 200 su from the caster.
const ENEMY: ObjectId = ObjectId(5);
/// Player 1's Beacon, a structure with Shields, its centre within the radius.
const BEACON: ObjectId = ObjectId(6);
/// Player 1's second Drone with the field, 200 su from `NEAR` and beyond the radius of the others.
const SECOND: ObjectId = ObjectId(7);
const BASE: f32 = 40.0;
const AT: Vec2 = Vec2::new(1000.0, 700.0);

/// The game of the module docs, its Drones with `energy` points, one tick in.
fn game(energy: f32) -> (Vec<TestDef>, Sim) {
    let mut drone = ObjectKind::Drone.def().clone();
    drone.energy = Some(PoolDef {
        max: 200.0,
        start: PoolStart::At(energy),
        refill: Refill::PerSecond(0.75),
        min: 0.0,
    });
    drone.unit.as_mut().unwrap().spells = Vec::leak(vec![
        SpellDef::Field(RegenFieldDef {
            drain: 2.0,
            needs: 10.0,
            radius: 5.0,
            factor: 3.0,
        }),
        // So that an Overcharge given in a test lasts as a cast's would (`overcharge::longest`).
        SpellDef::OnUnit(OnUnitDef {
            effect: OnUnitEffect::Overcharge,
            cost: CastCost::Fixed(50.0),
            range: Some(6.0),
            targets: CastTargets::Own,
            time: 320,
            amount: 50.0,
            cooldown: 0,
            bases: &[],
            leash: None,
            queueable: true,
        }),
    ]);
    let mut rifle = ObjectKind::RifleLegionnaire.def().clone();
    rifle.max_shields = Some(BASE);
    let unit = rifle.unit.as_mut().unwrap();
    unit.attack = None;
    unit.second_attack = None;
    let defs = vec![TestDef::set(drone), TestDef::set(rifle)];
    let at = |x: f32, y: f32| SpawnAt::Point(AT + Vec2::new(x, y));
    let scenario = ScenarioBuilder::new(&format!("{}\n", ".".repeat(60)).repeat(22))
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Colonists)
        .spawn(ObjectKind::Drone, Some(P1), at(0.0, 0.0))
        .spawn(ObjectKind::RifleLegionnaire, Some(P1), at(200.0, 0.0))
        .spawn(ObjectKind::RifleLegionnaire, Some(P1), at(0.0, 319.0))
        .spawn(ObjectKind::RifleLegionnaire, Some(P1), at(0.0, -321.0))
        .spawn(ObjectKind::RifleLegionnaire, Some(P2), at(-200.0, 0.0))
        .spawn(ObjectKind::Beacon, Some(P1), SpawnAt::Tile(TilePos::new(15, 12)))
        .spawn(ObjectKind::Drone, Some(P1), at(400.0, 0.0))
        .build();
    let mut sim = Sim::new(&scenario);
    step(&mut sim, Vec::new());
    (defs, sim)
}

fn press(units: &[ObjectId], on: bool) -> PlayerCommand {
    let command = Command::Ability {
        units: units.to_vec(),
        ability: Ability::Field { on },
    };
    PlayerCommand { player: P1, command }
}

fn step(sim: &mut Sim, commands: Vec<PlayerCommand>) {
    sim.step(&TickInputs { commands });
}

fn run(sim: &mut Sim, ticks: u32) {
    for _ in 0..ticks {
        step(sim, Vec::new());
    }
}

/// Its energy, points.
fn energy_of(sim: &Sim, id: ObjectId) -> f32 {
    crate::energy::points(sim.object(id).unwrap().energy.unwrap())
}

fn shields(sim: &Sim, id: ObjectId) -> f32 {
    sim.object(id).unwrap().shields.unwrap()
}

/// A hit of `damage` on `id`, without modifiers (`combat::resolve`): the Shields take it first.
fn hit(sim: &mut Sim, id: ObjectId, damage: f32) {
    let o = sim.object_mut(id).unwrap();
    let taken = resolve(&Hit::single(CASTER, id, damage, 1.0, 0.0, 1.0), o.shields);
    o.shields = o.shields.map(|shields| shields - taken.shields);
    o.hp = o.hp.map(|hp| hp - taken.hp);
}

/// What `id`'s Shields gain over a second (16 ticks) from now.
fn gain_in_a_second(sim: &mut Sim, id: ObjectId) -> f32 {
    let before = shields(sim, id);
    run(sim, 16);
    shields(sim, id) - before
}

/// The distance from the caster's centre to `id`'s, space units.
fn distance(sim: &Sim, id: ObjectId) -> f32 {
    sim.object(CASTER).unwrap().pos.distance(sim.object(id).unwrap().pos)
}

/// Switched on, the field drains 2 a second while the energy's 0.75 a second goes on
/// (`systems/mechanics/energy_and_effects.md > Drain toggle`): a net fall of 1.25 a second, exactly.
#[test]
fn the_energy_falls_by_the_drain_less_its_regeneration_which_goes_on() {
    let (_defs, mut sim) = game(50.0);
    let before = energy_of(&sim, CASTER);
    step(&mut sim, vec![press(&[CASTER], true)]);
    assert!(is_on(sim.object(CASTER).unwrap()));
    run(&mut sim, 15);
    assert_eq!(energy_of(&sim, CASTER), before - 1.25);
    run(&mut sim, 16 * 4);
    assert_eq!(energy_of(&sim, CASTER), before - 1.25 * 5.0);
}

/// From a full 200 energy, the field on: about 187.5 after 10 seconds (the first tick's regeneration is lost at the
/// maximum), and off by itself after about 160 seconds.
#[test]
fn from_full_energy_the_field_lasts_about_160_seconds() {
    let (_defs, mut sim) = game(200.0);
    step(&mut sim, vec![press(&[CASTER], true)]);
    run(&mut sim, 16 * 10 - 1);
    let energy = energy_of(&sim, CASTER);
    assert!((energy - 187.5).abs() < 0.1, "{energy}");
    let mut seconds = 10.0;
    while is_on(sim.object(CASTER).unwrap()) {
        assert!(seconds < 170.0, "still on");
        step(&mut sim, Vec::new());
        seconds += 1.0 / 16.0;
    }
    assert!((159.0..=161.0).contains(&seconds), "{seconds}");
}

/// `factions/colonists/units/shield_battery.md > Regeneration Field`'s case: a damaged own unit within 5 grid units
/// regains its Shields at 12 a second; at 0 energy the field switches off, and it is back at 4 a second.
#[test]
fn a_damaged_unit_within_regains_shields_at_12_a_second_until_the_energy_runs_out() {
    let (_defs, mut sim) = game(12.0);
    hit(&mut sim, NEAR, 38.0);
    step(&mut sim, vec![press(&[CASTER], true)]);
    assert_eq!(gain_in_a_second(&mut sim, NEAR), 12.0);
    let mut ticks = 0;
    while is_on(sim.object(CASTER).unwrap()) {
        assert!(ticks < 16 * 20, "ran out");
        step(&mut sim, Vec::new());
        ticks += 1;
    }
    assert_eq!(sim.object(CASTER).unwrap().energy, Some(0), "switched off at 0");
    hit(&mut sim, NEAR, 30.0);
    assert_eq!(gain_in_a_second(&mut sim, NEAR), 4.0);
}

/// Below the energy it needs, switching on is refused, and a press that changes nothing does nothing; off, it is
/// switched off by a press, whatever the energy.
#[test]
fn switching_on_needs_10_energy_and_a_press_switches_it_off() {
    let (_defs, mut sim) = game(9.0);
    assert_eq!(
        sim.validate(&press(&[CASTER], true)).err(),
        Some(Reject::NotEnoughEnergy)
    );
    assert_eq!(sim.validate(&press(&[NEAR], true)).err(), Some(Reject::LacksAbility));
    step(&mut sim, vec![press(&[CASTER], true)]);
    assert!(!is_on(sim.object(CASTER).unwrap()));
    let (_defs, mut sim) = game(10.0);
    step(&mut sim, vec![press(&[CASTER], true)]);
    assert!(is_on(sim.object(CASTER).unwrap()));
    let energy = energy_of(&sim, CASTER);
    step(&mut sim, vec![press(&[CASTER], true)]);
    assert!(is_on(sim.object(CASTER).unwrap()));
    assert_eq!(energy_of(&sim, CASTER), energy - 1.25 / 16.0, "a tick's drain, no more");
    step(&mut sim, vec![press(&[CASTER], false)]);
    assert!(!is_on(sim.object(CASTER).unwrap()));
}

/// The aura takes in its owner's objects with Shields by their centres, the edge included: a unit just inside, not one
/// just outside; an own building; never an enemy's.
#[test]
fn the_aura_takes_in_own_objects_by_their_centres() {
    let (_defs, mut sim) = game(100.0);
    assert!(distance(&sim, EDGE_IN) <= 320.0 && distance(&sim, EDGE_OUT) > 320.0);
    assert!(distance(&sim, BEACON) <= 320.0 && distance(&sim, ENEMY) <= 320.0);
    for id in [EDGE_IN, EDGE_OUT, ENEMY] {
        hit(&mut sim, id, 30.0);
    }
    hit(&mut sim, BEACON, 8.0);
    step(&mut sim, vec![press(&[CASTER], true)]);
    let gains = [EDGE_IN, EDGE_OUT, ENEMY].map(|id| {
        let before = shields(&sim, id);
        (id, before)
    });
    let beacon = shields(&sim, BEACON);
    run(&mut sim, 2);
    assert_eq!(shields(&sim, BEACON) - beacon, 1.5, "an own building");
    run(&mut sim, 14);
    let gained = gains.map(|(id, before)| shields(&sim, id) - before);
    assert_eq!(gained, [12.0, 4.0, 4.0], "just inside, just outside, an enemy");
}

/// Two fields over one unit don't stack: the highest factor, ×3.
#[test]
fn two_fields_give_the_highest_factor_never_their_product() {
    let (_defs, mut sim) = game(100.0);
    assert!(sim.object(SECOND).unwrap().pos.distance(sim.object(NEAR).unwrap().pos) <= 320.0);
    hit(&mut sim, NEAR, 38.0);
    step(&mut sim, vec![press(&[CASTER, SECOND], true)]);
    assert!(is_on(sim.object(SECOND).unwrap()));
    assert_eq!(gain_in_a_second(&mut sim, NEAR), 12.0);
}

/// An Overcharged unit within regenerates at 12 a second up to its raised maximum (`crate::overcharge`); the caster's
/// own Shields regenerate by the field too.
#[test]
fn an_overcharged_unit_regenerates_to_its_raised_maximum_and_the_caster_by_its_own_field() {
    let (_defs, mut sim) = game(100.0);
    let until = sim.tick() + 320;
    crate::overcharge::give(sim.object_mut(NEAR).unwrap(), 50.0, until);
    assert_eq!(shields(&sim, NEAR), 90.0);
    hit(&mut sim, NEAR, 80.0);
    hit(&mut sim, CASTER, 9.0);
    step(&mut sim, vec![press(&[CASTER], true)]);
    assert_eq!(gain_in_a_second(&mut sim, NEAR), 12.0);
    assert_eq!(shields(&sim, CASTER), 10.0, "its own, 1 + 0.75 × 17, up to 10");
    run(&mut sim, 16 * 6);
    assert_eq!(shields(&sim, NEAR), 90.0, "up to the raised maximum");
    let o = sim.object(NEAR).unwrap();
    assert_eq!(o.max_shields(), Some(90.0));
}

/// Saved and loaded with the field on: the same state and hash, then and later; off, the hash leaves it out.
#[test]
fn a_field_on_survives_save_and_load() {
    let (_defs, mut sim) = game(100.0);
    let off = sim.state_hash();
    hit(&mut sim, NEAR, 30.0);
    step(&mut sim, vec![press(&[CASTER], true)]);
    let mut loaded: Sim = serde_json::from_str(&serde_json::to_string(&sim).unwrap()).unwrap();
    assert!(is_on(loaded.object(CASTER).unwrap()));
    assert_eq!(loaded.state_hash(), sim.state_hash());
    assert_ne!(off, sim.state_hash());
    run(&mut loaded, 20);
    run(&mut sim, 20);
    assert_eq!(shields(&loaded, NEAR), shields(&sim, NEAR));
    assert_eq!(loaded.state_hash(), sim.state_hash());
}

/// A field switched on, saved and loaded, still regenerates the Shields round it, the loaded game's casters
/// rebuilt from its objects (`Casters`).
#[test]
fn a_loaded_field_still_regenerates_shields() {
    let (_defs, mut sim) = game(100.0);
    hit(&mut sim, NEAR, 38.0);
    step(&mut sim, vec![press(&[CASTER], true)]);
    let mut loaded: Sim = serde_json::from_str(&serde_json::to_string(&sim).unwrap()).unwrap();
    assert_eq!(gain_in_a_second(&mut loaded, NEAR), 12.0);
}
