//! Frozen in time (`factions/colonists/units/shield_battery.md > Stasis Shield`; `crate::stasis`): what doesn't
//! regenerate, the drain toggles and the clocks paused, in a game without enemies ([`game`]).

use std::fmt::Debug;

use super::*;
use crate::combat::ramp::Ramp;
use crate::defs::{PatchKind, RegenFieldDef};
use crate::kept_reloads::{KeptReload, Weapon};

/// Player 1's Rifle Legionnaire a test def gives many Shields and no attack, within the field of [`CASTER`] and the
/// Healing area of [`TENT`].
const SHIELDED: ObjectId = ObjectId(3);
/// Player 1's Shadebringer.
const SHADE: ObjectId = ObjectId(4);
/// Player 1's First Aid Tent.
const TENT: ObjectId = ObjectId(5);

/// Player 1's [`CASTER`] and [`SECOND`], Sabre Legionnaires a test def gives the Shield Battery's energy, Stasis Shield
/// and Regeneration Field (`factions/colonists/units/shield_battery.md > Placeholder stats`), and an Overcharge, their
/// energy full and regenerating; [`SHIELDED`], [`SHADE`] and [`TENT`]. One tick in.
fn game() -> (Vec<TestDef>, Sim) {
    let mut caster = ObjectKind::SabreLegionnaire.def().clone();
    caster.energy = Some(PoolDef {
        max: 200.0,
        start: PoolStart::At(200.0),
        refill: Refill::PerSecond(0.75),
        min: 0.0,
    });
    caster.unit.as_mut().unwrap().spells = Vec::leak(vec![
        SpellDef::OnUnit(OnUnitDef {
            effect: OnUnitEffect::Stasis,
            cost: CastCost::Fixed(100.0),
            range: Some(7.0),
            targets: CastTargets::Any,
            time: TIME,
            amount: 0.0,
            cooldown: 0,
            bases: &[],
            leash: None,
            queueable: true,
        }),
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
    rifle.max_shields = Some(1000.0);
    let unit = rifle.unit.as_mut().unwrap();
    unit.attack = None;
    unit.second_attack = None;
    let defs = vec![TestDef::set(caster), TestDef::set(rifle)];
    let at = |x: f32, y: f32| SpawnAt::Point(Vec2::new(x, y));
    let scenario = ScenarioBuilder::new(&format!("{}\n", ".".repeat(60)).repeat(22))
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Syndicate)
        .spawn(ObjectKind::SabreLegionnaire, Some(P1), at(300.0, 700.0))
        .spawn(ObjectKind::SabreLegionnaire, Some(P1), at(300.0, 800.0))
        .spawn(ObjectKind::RifleLegionnaire, Some(P1), at(200.0, 800.0))
        .spawn(ObjectKind::Shadebringer, Some(P1), at(420.0, 700.0))
        .spawn(ObjectKind::FirstAidTent, Some(P1), SpawnAt::Tile(TilePos::new(2, 13)))
        .build();
    let mut sim = Sim::new(&scenario);
    step(&mut sim, Vec::new());
    (defs, sim)
}

fn press(unit: ObjectId, ability: Ability) -> PlayerCommand {
    PlayerCommand {
        player: P1,
        command: Command::Ability {
            units: vec![unit],
            ability,
        },
    }
}

/// `caster` casts a Stasis on `target`: `value` stays what it was before the cast through the stasis's ticks, the
/// cast's included, and the stasis is over.
fn frozen<T: PartialEq + Debug>(sim: &mut Sim, caster: ObjectId, target: ObjectId, value: impl Fn(&Sim) -> T) {
    let before = value(sim);
    step(sim, vec![cast_by(caster, target)]);
    assert_eq!(sim.stasis_of(target), Some(sim.tick + TIME), "cast");
    assert_eq!(value(sim), before, "the cast's tick");
    for _ in 1..TIME {
        step(sim, Vec::new());
        assert_eq!(value(sim), before, "tick {}", sim.tick);
    }
    assert_eq!(sim.stasis_of(target), None, "released after its last tick");
}

fn shields(sim: &Sim, id: ObjectId) -> f32 {
    sim.object(id).unwrap().shields.unwrap()
}

fn set_energy(sim: &mut Sim, id: ObjectId, points: f32) {
    sim.object_mut(id).unwrap().energy = Some(crate::energy::units(points));
}

/// `factions/colonists/units/shield_battery.md > Stasis Shield`: a damaged unit's Shields don't
/// regenerate, by themselves or under a Regeneration Field, and go on from where they stopped after it.
#[test]
fn its_shields_dont_regenerate_in_stasis_nor_under_a_field() {
    for field in [false, true] {
        let (_defs, mut sim) = game();
        if field {
            step(&mut sim, vec![press(CASTER, Ability::Field { on: true })]);
        }
        sim.object_mut(SHIELDED).unwrap().shields = Some(0.0);
        frozen(&mut sim, CASTER, SHIELDED, |sim| shields(sim, SHIELDED));
        step(&mut sim, Vec::new());
        assert_eq!(
            shields(&sim, SHIELDED),
            if field { 0.75 } else { 0.25 },
            "field {field}"
        );
    }
}

/// Nor does its HP heal within a Healing area (`crate::hp_restoration::healing`).
#[test]
fn its_hp_doesnt_heal_in_stasis() {
    let (_defs, mut sim) = game();
    assert!(sim.object(TENT).is_some());
    sim.object_mut(SHIELDED).unwrap().hp = Some(10.0);
    step(&mut sim, Vec::new());
    let healing = hp(&sim, SHIELDED);
    assert!(healing > 10.0, "healed before");
    frozen(&mut sim, CASTER, SHIELDED, |sim| hp(sim, SHIELDED));
    step(&mut sim, Vec::new());
    let again = hp(&sim, SHIELDED) - healing;
    assert!(
        (again - (healing - 10.0)).abs() < 1e-4,
        "healed again at its rate: {again}"
    );
}

/// `> Energy in stasis`: its energy doesn't regenerate, and does after it.
#[test]
fn its_energy_doesnt_regenerate_in_stasis() {
    let (_defs, mut sim) = game();
    set_energy(&mut sim, CASTER, 50.0);
    frozen(&mut sim, SECOND, CASTER, |sim| energy_of(sim, CASTER));
    step(&mut sim, Vec::new());
    assert!(energy_of(&sim, CASTER) > 50.0);
}

/// `> Energy in stasis`: a caster in stasis with its Regeneration Field on keeps it on, but it drains nothing and
/// speeds no Shields round it (they regenerate at the plain rate); after it, both again.
#[test]
fn a_field_on_in_stasis_drains_nothing_and_has_no_aura() {
    let (_defs, mut sim) = game();
    set_energy(&mut sim, CASTER, 150.0);
    step(&mut sim, vec![press(CASTER, Ability::Field { on: true })]);
    sim.object_mut(SHIELDED).unwrap().shields = Some(0.0);
    let since = sim.tick;
    frozen(&mut sim, SECOND, CASTER, |sim| {
        let caster = sim.object(CASTER).unwrap();
        let plain = (sim.tick - since) as f32 * 0.25;
        let on = crate::regeneration_field::is_on(caster);
        (caster.energy, on, shields(sim, SHIELDED) - plain)
    });
    let (energy, regenerated) = (energy_of(&sim, CASTER), shields(&sim, SHIELDED));
    step(&mut sim, Vec::new());
    assert!(crate::regeneration_field::is_on(sim.object(CASTER).unwrap()));
    assert!(energy_of(&sim, CASTER) < energy, "drains again");
    assert_eq!(shields(&sim, SHIELDED) - regenerated, 0.75, "its aura again");
}

/// The newest end of [`SHADE`]'s sludge patches, if it has one on the ground.
fn trail(sim: &Sim) -> Option<Tick> {
    (sim.patches.iter())
        .filter(|patch| patch.by == SHADE && patch.kind == PatchKind::Sludge)
        .map(|patch| patch.until)
        .max()
}

/// `> Energy in stasis`'s drain toggle, a tank's: a Shadebringer in stasis with its Sludge on keeps it on, but its tank
/// drains nothing and it lays no trail; after it, both again.
#[test]
fn a_sludge_on_in_stasis_drains_nothing_and_lays_nothing() {
    let (_defs, mut sim) = game();
    step(&mut sim, vec![press(SHADE, Ability::Sludge { on: true })]);
    run(&mut sim, 3);
    let laid = trail(&sim).expect("laid");
    frozen(&mut sim, CASTER, SHADE, |sim| sim.object(SHADE).unwrap().tanks);
    let tanks = sim.object(SHADE).unwrap().tanks.unwrap();
    assert!(tanks.get(PatchKind::Sludge).on);
    assert!(trail(&sim) <= Some(laid), "nothing laid");
    step(&mut sim, Vec::new());
    assert_ne!(sim.object(SHADE).unwrap().tanks, Some(tanks), "drains again");
    assert!(trail(&sim) > Some(laid), "laid again");
}

/// The ticks `id`'s Overcharge has left after this one.
fn left(sim: &Sim, id: ObjectId) -> Option<Tick> {
    (sim.object(id).unwrap().buffs.iter())
        .find(|buff| buff.max_shields != 0.0)
        .map(|buff| buff.until - sim.tick)
}

/// Its timed effects pause: an Overcharge with 40 ticks left keeps them through the stasis, and ends as many ticks after
/// it as it would have without it.
#[test]
fn a_buff_keeps_its_time_left_through_the_stasis() {
    let (_defs, mut sim) = game();
    let until = sim.tick + 40;
    crate::overcharge::give(sim.object_mut(SHIELDED).unwrap(), 50.0, until);
    frozen(&mut sim, CASTER, SHIELDED, |sim| left(sim, SHIELDED));
    assert_eq!(left(&sim, SHIELDED), Some(40));
    run(&mut sim, 38);
    assert_eq!(left(&sim, SHIELDED), Some(2), "its last tick next");
    step(&mut sim, Vec::new());
    assert_eq!(left(&sim, SHIELDED), None, "ended");
}

/// Its absolute clocks pause: a kept reload's and a damage ramp's, each with the time it had left after it.
#[test]
fn a_kept_reload_and_a_damage_ramp_keep_their_time() {
    let (_defs, mut sim) = game();
    let now = sim.tick;
    let o = sim.object_mut(SECOND).unwrap();
    o.kept_reloads.push(KeptReload {
        weapon: Weapon {
            form: ObjectKind::SabreLegionnaire,
            slot: 1,
        },
        ready_at: now + 20,
    });
    o.attack.as_mut().unwrap().ramp = Some(Ramp {
        target: CASTER,
        since: now - 1,
    });
    frozen(&mut sim, CASTER, SECOND, |sim| {
        let o = sim.object(SECOND).unwrap();
        let ramp = o.attack.as_ref().unwrap().ramp.unwrap();
        (o.kept_reloads[0].ready_at - sim.tick, sim.tick - ramp.since)
    });
    let o = sim.object(SECOND).unwrap();
    assert_eq!(o.kept_reloads[0].ready_at, now + 20 + TIME);
    assert_eq!(o.attack.as_ref().unwrap().ramp.unwrap().since, now - 1 + TIME);
}

/// Saved and loaded mid-stasis with a buff paused: the same state and hash, then and as it ends.
#[test]
fn a_paused_buff_survives_save_and_load() {
    let (_defs, mut sim) = game();
    let until = sim.tick + 40;
    crate::overcharge::give(sim.object_mut(SHIELDED).unwrap(), 50.0, until);
    step(&mut sim, vec![cast_by(CASTER, SHIELDED)]);
    run(&mut sim, 50);
    let mut loaded: Sim = serde_json::from_str(&serde_json::to_string(&sim).unwrap()).unwrap();
    assert_eq!(left(&loaded, SHIELDED), left(&sim, SHIELDED));
    assert_eq!(loaded.state_hash(), sim.state_hash());
    run(&mut loaded, TIME - 50);
    run(&mut sim, TIME - 50);
    assert_eq!(left(&loaded, SHIELDED), left(&sim, SHIELDED));
    assert!(left(&sim, SHIELDED).is_some());
    assert_eq!(loaded.state_hash(), sim.state_hash());
}
