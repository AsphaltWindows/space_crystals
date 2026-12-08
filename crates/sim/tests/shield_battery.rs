//! The Shield Battery (`factions/colonists/units/shield_battery.md`): the Heavy Portal trains it for 150 Space Crystals
//! over 480 frames once a Fusion Core and a Structural Analyzer stand; its energy, its Overcharge, its Regeneration
//! Field and its Stasis Shield, with the real def.
//!
//! Player 1 is the Colonists, player 2 the Cults. Units are spawned directly.

use sc_sim::defs::OnUnitEffect;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Ability, Command, DebugCommand, Faction, ObjectId, ObjectKind, PlayerCommand, PlayerId, ProductionCommand, Reject,
    SpawnAt, TICKS_PER_SECOND, TilePos, Vec2, energy, overcharge, regeneration_field, stasis,
};

use ObjectKind::{
    Beacon, Disciple, EgressNode, FusionCore, HeavyPortal, RifleLegionnaire, ShieldBattery, StructuralAnalyzer,
};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const GU: f32 = 64.0;
const BATTERY: ObjectId = ObjectId(1);
/// Player 1's Rifle Legionnaire 3 grid units east of the Battery.
const NEAR: ObjectId = ObjectId(2);
/// Player 1's Rifle Legionnaire 12 grid units east, out of the Overcharge's range.
const FAR: ObjectId = ObjectId(3);
/// Player 2's Disciple 5 grid units east of the Battery.
const ENEMY: ObjectId = ObjectId(4);
/// Player 2's Beacon beside it.
const BUILDING: ObjectId = ObjectId(5);

fn id(n: u32) -> ObjectId {
    ObjectId(n)
}

fn point(x: f32, y: f32) -> SpawnAt {
    SpawnAt::Point(Vec2::new(x, y))
}

fn flat() -> String {
    vec![".".repeat(40); 20].join("\n")
}

fn east(d: f32) -> SpawnAt {
    point(400.0 + d * GU, 448.0)
}

fn validate(t: &TestSim, command: Command) -> Result<(), Reject> {
    t.sim().validate(&PlayerCommand { player: P1, command })
}

fn production(portal: u32, command: ProductionCommand) -> Command {
    Command::Production {
        objects: vec![id(portal)],
        command,
    }
}

fn crystals(t: &TestSim) -> u32 {
    t.sim().player(P1).unwrap().crystals
}

fn bank(t: &mut TestSim, crystals: u32) {
    t.debug_at(
        1,
        DebugCommand::SetResources {
            player: P1,
            crystals,
            supplies: 0,
            alloys: 0,
            essence: 0,
            flux: 0,
        },
    );
}

/// A Heavy Portal (1) and an Egress Node (2, Beacon Capacity) of player 1, with 1000 Space Crystals, and a Fusion Core
/// (3) if `core` and a Structural Analyzer (4) if `analyzer`.
fn portal(core: bool, analyzer: bool) -> TestSim {
    let mut b = ScenarioBuilder::new(&flat())
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Cults)
        .spawn(HeavyPortal, Some(P1), SpawnAt::Tile(TilePos::new(12, 6)))
        .spawn(EgressNode, Some(P1), SpawnAt::Tile(TilePos::new(1, 1)));
    if core {
        b = b.spawn(FusionCore, Some(P1), SpawnAt::Tile(TilePos::new(20, 6)));
    }
    if analyzer {
        b = b.spawn(StructuralAnalyzer, Some(P1), SpawnAt::Tile(TilePos::new(26, 6)));
    }
    let mut t = b.start();
    bank(&mut t, 1000);
    t.step().step();
    t
}

/// W trains a Shield Battery for 150 Space Crystals in 480 frames, with a Fusion Core and a Structural Analyzer
/// standing; with only one of them the order is refused.
#[test]
fn the_heavy_portal_trains_it_for_150_crystals_in_480_frames_needing_a_fusion_core_and_a_structural_analyzer() {
    let train = || production(1, ProductionCommand::Train(ShieldBattery));
    assert_eq!(
        validate(&portal(true, false), train()),
        Err(Reject::Requires(StructuralAnalyzer))
    );
    assert_eq!(
        validate(&portal(false, true), train()),
        Err(Reject::Requires(FusionCore))
    );
    let mut t = portal(true, true);
    assert_eq!(validate(&t, train()), Ok(()));
    let before = crystals(&t);
    t.at(t.sim().tick() + 1, P1, train());
    t.step();
    let start = t.sim().tick();
    assert_eq!(crystals(&t), before - 150);
    let count = |t: &TestSim| t.sim().objects().filter(|o| o.kind == ShieldBattery).count();
    t.run_until(start + 470);
    assert_eq!(count(&t), 0, "not yet");
    t.run_until(start + 500);
    assert_eq!(count(&t), 1);
}

/// A Shield Battery (1), two Rifle Legionnaires (2, 3) of player 1, a Disciple (4) and a Beacon (5) of player 2.
fn game() -> ScenarioBuilder {
    ScenarioBuilder::new(&flat())
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Cults)
        .spawn(ShieldBattery, Some(P1), east(0.0))
        .spawn(RifleLegionnaire, Some(P1), east(3.0))
        .spawn(RifleLegionnaire, Some(P1), east(12.0))
        .spawn(Disciple, Some(P2), east(5.0))
        .spawn(Beacon, Some(P2), SpawnAt::Tile(TilePos::new(12, 8)))
}

fn energy_of(t: &TestSim, id: ObjectId) -> f32 {
    energy::of(t.sim().object(id).unwrap()).unwrap().0
}

fn shields(t: &TestSim, id: ObjectId) -> f32 {
    t.sim().object(id).unwrap().shields.unwrap()
}

fn max_shields(t: &TestSim, id: ObjectId) -> f32 {
    t.sim().object(id).unwrap().max_shields().unwrap()
}

fn cast(spell: OnUnitEffect, target: ObjectId) -> Command {
    Command::Ability {
        units: vec![BATTERY],
        ability: Ability::CastOn { spell, target },
    }
}

fn field(on: bool) -> Command {
    Command::Ability {
        units: vec![BATTERY],
        ability: Ability::Field { on },
    }
}

/// The placeholder stats, as the sim holds a spawned one: its body, its energy (200, starting at 50, 0.75 a second).
#[test]
fn a_shield_battery_has_the_designs_stats_and_energy() {
    let mut t = game().start();
    let o = t.sim().object(BATTERY).unwrap();
    assert_eq!((o.max_hp(), o.max_shields()), (Some(200.0), Some(150.0)));
    assert_eq!(energy::of(o), Some((50.0, 200.0)));
    t.run(TICKS_PER_SECOND * 20);
    let gained = energy_of(&t, BATTERY) - 50.0;
    assert!((gained - 15.0).abs() < 0.5, "{gained}");
}

/// Overcharge on an own unit in range costs 50 and gives +50 MaxShields and Shields for 320 frames, then they drop back.
#[test]
fn an_overcharge_gives_50_shields_for_320_frames_for_50_energy() {
    assert_eq!(overcharge::longest(), 320);
    let mut t = game().start();
    t.without_auto_targeting();
    t.step().step();
    let base = max_shields(&t, NEAR);
    assert_eq!(validate(&t, cast(OnUnitEffect::Overcharge, NEAR)), Ok(()));
    t.at(3, P1, cast(OnUnitEffect::Overcharge, NEAR));
    t.run_until(5);
    assert_eq!((max_shields(&t, NEAR), shields(&t, NEAR)), (base + 50.0, base + 50.0));
    let spent = 50.0 + 0.75 * 5.0 / TICKS_PER_SECOND as f32 - energy_of(&t, BATTERY);
    assert!((spent - 50.0).abs() < 0.5, "{spent}");
    t.run_until(3 + 310);
    assert_eq!(max_shields(&t, NEAR), base + 50.0, "still raised");
    t.run_until(3 + 330);
    assert_eq!((max_shields(&t, NEAR), shields(&t, NEAR)), (base, base));
    assert_eq!(
        validate(&t, cast(OnUnitEffect::Overcharge, ENEMY)).err(),
        Some(Reject::InvalidCastTarget)
    );
}

/// A target out of range, an order that drives into range (6 grid units) and casts there.
#[test]
fn an_overcharge_out_of_range_drives_into_range_and_casts() {
    let mut t = game().start();
    t.without_auto_targeting();
    t.step().step();
    let start = t.sim().object(BATTERY).unwrap().pos;
    t.at(3, P1, cast(OnUnitEffect::Overcharge, FAR));
    t.run_until(4);
    assert_eq!(max_shields(&t, FAR), 10.0, "not yet");
    t.run_until(3 + TICKS_PER_SECOND * 10);
    assert_eq!(max_shields(&t, FAR), 60.0, "cast on arrival");
    let at = t.sim().object(BATTERY).unwrap().pos;
    assert!(at.x > start.x + 3.0 * GU, "it drove east: {start} to {at}");
    assert!(
        energy_of(&t, BATTERY) < 10.0 + 1.0,
        "50 spent: {}",
        energy_of(&t, BATTERY)
    );
}

/// The field: 10 energy to switch on, 2 a second while on (net 1.25 with its regeneration), Shields ×3 round it, off
/// when the energy runs out.
#[test]
fn the_field_triples_shields_round_it_drains_and_goes_off_when_energy_runs_out() {
    let mut t = game().start();
    t.step().step();
    // Shields shot off the near Rifle by an enemy that is then removed.
    t.spawn_unit_at(
        t.sim().tick() + 1,
        RifleLegionnaire,
        P2,
        Vec2::new(400.0 + 5.0 * GU, 448.0 + 64.0),
    );
    let mut guard = 0;
    while shields(&t, NEAR) > 2.0 {
        t.step();
        guard += 1;
        assert!(guard < 400, "the enemy never hit it");
    }
    let enemy = t
        .sim()
        .objects()
        .find(|o| o.owner == Some(P2) && o.kind == RifleLegionnaire)
        .unwrap()
        .id;
    let tick = t.sim().tick();
    t.debug_at(tick + 1, DebugCommand::Remove { id: enemy });
    t.run_until(tick + 2);
    // Shields come back at a quarter a tick (up to 10): over four ticks, a unit.
    let low = shields(&t, NEAR);
    t.run(4);
    let off = shields(&t, NEAR) - low;
    assert!((off - 1.0).abs() < 0.01, "{off}");
    t.at(t.sim().tick() + 1, P1, field(true));
    t.step().step();
    assert!(regeneration_field::is_on(t.sim().object(BATTERY).unwrap()));
    let low = shields(&t, NEAR);
    let drain_from = energy_of(&t, BATTERY);
    t.run(4);
    let on = shields(&t, NEAR) - low;
    assert!((on - 3.0).abs() < 0.01, "tripled: {on} against {off}");
    t.run(TICKS_PER_SECOND - 4);
    let drained = drain_from - energy_of(&t, BATTERY);
    assert!((drained - 1.25).abs() < 0.2, "net 1.25 a second: {drained}");
    // It runs dry: 50 energy at 1.25 net a second is some 40 seconds.
    t.run(TICKS_PER_SECOND * 45);
    assert!(
        !regeneration_field::is_on(t.sim().object(BATTERY).unwrap()),
        "off at 0 energy"
    );
}

/// It needs 10 energy to switch on.
#[test]
fn the_field_needs_10_energy_to_switch_on() {
    let mut t = game().start();
    t.step().step();
    t.at(3, P1, cast(OnUnitEffect::Overcharge, NEAR));
    t.run_until(5);
    // 50 spent: 0 left, 10 comes after about 13 seconds.
    assert_eq!(validate(&t, field(true)).err(), Some(Reject::NotEnoughEnergy));
    t.run_until(5 + TICKS_PER_SECOND * 14);
    assert_eq!(validate(&t, field(true)), Ok(()));
}

/// Stasis on an enemy unit: 100 energy, 128 frames. Refused on a building and on a unit already in stasis, nothing
/// spent.
#[test]
fn a_stasis_shield_holds_an_enemy_for_128_frames_never_a_building_nor_a_held_unit() {
    let mut t = game().start();
    t.without_auto_targeting();
    // 100 energy: from 50 at three quarters a second.
    t.run_until(1100);
    assert!(energy_of(&t, BATTERY) >= 100.0, "{}", energy_of(&t, BATTERY));
    assert_eq!(
        validate(&t, cast(OnUnitEffect::Stasis, BUILDING)).err(),
        Some(Reject::InvalidCastTarget)
    );
    let before = energy_of(&t, BATTERY);
    t.at(1101, P1, cast(OnUnitEffect::Stasis, ENEMY));
    t.run_until(1103);
    assert!(stasis::holds(t.sim().object(ENEMY).unwrap()));
    let spent = before - energy_of(&t, BATTERY);
    assert!((spent - 100.0).abs() < 0.5, "{spent}");
    assert_eq!(
        validate(&t, cast(OnUnitEffect::Stasis, ENEMY)).err(),
        Some(Reject::TargetInStasis)
    );
    t.run_until(1101 + 120);
    assert!(stasis::holds(t.sim().object(ENEMY).unwrap()), "still held");
    t.run_until(1101 + 135);
    assert!(!stasis::holds(t.sim().object(ENEMY).unwrap()), "released");
}
