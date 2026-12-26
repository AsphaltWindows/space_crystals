//! The Shield Battery (`factions/colonists/units/shield_battery.md`): the Heavy Portal trains it for 100 Space Crystals
//! and 100 Essence, charged as 200 Space Crystals (`sc_sim::defs::ColonistsRules::refined_as_crystals`), over 640
//! frames once a Fusion Core and a Structural Analyzer stand; its energy, its Overcharge, its Regeneration Field (a
//! passive aura) and its Stasis Shield, with the real def.
//!
//! Player 1 is the Colonists, player 2 the Cults. Units are spawned directly.
//!
//! `numbers`: the design's checks of its size, movement, sight, Overcharge, Stasis Shield and Field. `queued`: both
//! casts Shift-queued behind a Move, cast at their turn, or dropped then, nothing paid. `cost`: what it charges, paid
//! at once, refused without all of it, and given back on a cancel or the portal's destruction; the Essence charged as
//! itself is the `rules` program's (`refined_costs`). `cabin`: its cast source, which turns at 180° a second to face
//! the target before a cast goes off, the Battery driving on.

mod cabin;
mod cost;
mod numbers;
mod queued;

use sc_sim::defs::OnUnitEffect;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Ability, Command, DebugCommand, Faction, ObjectId, ObjectKind, PlayerCommand, PlayerId, ProductionCommand, Reject,
    SpawnAt, TICKS_PER_SECOND, TilePos, Vec2, energy, overcharge, regeneration_aura, stasis,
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

fn essence(t: &TestSim) -> u32 {
    t.sim().player(P1).unwrap().essence
}

fn bank(t: &mut TestSim, crystals: u32, essence: u32) {
    t.debug_at(
        1,
        DebugCommand::SetResources {
            player: P1,
            crystals,
            supplies: 0,
            alloys: 0,
            essence,
            flux: 0,
        },
    );
}

/// A Heavy Portal (1) and an Egress Node (2, Beacon Capacity) of player 1, with 1000 Space Crystals and 100 Essence,
/// and a Fusion Core (3) if `core` and a Structural Analyzer (4) if `analyzer`.
fn portal(core: bool, analyzer: bool) -> TestSim {
    portal_with(core, analyzer, 1000)
}

/// [`portal`] with `crystals` Space Crystals in the bank.
fn portal_with(core: bool, analyzer: bool, crystals: u32) -> TestSim {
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
    bank(&mut t, crystals, 100);
    t.step().step();
    t
}

/// W trains a Shield Battery for 200 Space Crystals, the Essence left in the bank, in 640 frames, with a Fusion Core
/// and a Structural Analyzer standing; with only one of them the order is refused.
#[test]
fn the_heavy_portal_trains_it_for_200_crystals_in_640_frames_needing_a_fusion_core_and_an_analyzer() {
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
    assert_eq!(
        (crystals(&t), essence(&t)),
        (before - 200, 100),
        "100 Space Crystals and 100 Essence charged as 200 Space Crystals"
    );
    let count = |t: &TestSim| t.sim().objects().filter(|o| o.kind == ShieldBattery).count();
    t.run_until(start + 620);
    assert_eq!(count(&t), 0, "not yet");
    t.run_until(start + 660);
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

/// The placeholder stats, as the sim holds a spawned one: its body, its energy (200, starting at 50, 0.75 a second).
#[test]
fn a_shield_battery_has_the_designs_stats_and_energy() {
    let mut t = game().start();
    let o = t.sim().object(BATTERY).unwrap();
    assert_eq!((o.max_hp(), o.max_shields()), (Some(150.0), Some(20.0)));
    assert_eq!(energy::of(o), Some((50.0, 200.0)));
    t.run(TICKS_PER_SECOND * 20);
    let gained = energy_of(&t, BATTERY) - 50.0;
    assert!((gained - 15.0).abs() < 0.5, "{gained}");
}

/// Overcharge on an own unit in range costs 50 and gives +30 MaxShields and Shields for 800 frames, then they
/// drop back.
#[test]
fn an_overcharge_gives_30_shields_for_800_frames_for_50_energy() {
    assert_eq!(overcharge::longest(), 800);
    let mut t = game().start();
    t.without_auto_targeting();
    t.step().step();
    let base = max_shields(&t, NEAR);
    assert_eq!(validate(&t, cast(OnUnitEffect::Overcharge, NEAR)), Ok(()));
    t.at(3, P1, cast(OnUnitEffect::Overcharge, NEAR));
    t.run_until(5);
    assert_eq!((max_shields(&t, NEAR), shields(&t, NEAR)), (base + 30.0, base + 30.0));
    let spent = 50.0 + 0.75 * 5.0 / TICKS_PER_SECOND as f32 - energy_of(&t, BATTERY);
    assert!((spent - 50.0).abs() < 0.5, "{spent}");
    t.run_until(3 + 780);
    assert_eq!(max_shields(&t, NEAR), base + 30.0, "still raised");
    t.run_until(3 + 820);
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
    assert_eq!(max_shields(&t, FAR), 15.0, "not yet");
    t.run_until(3 + TICKS_PER_SECOND * 10);
    assert_eq!(max_shields(&t, FAR), 45.0, "cast on arrival");
    let at = t.sim().object(BATTERY).unwrap().pos;
    assert!(at.x > start.x + 3.0 * GU, "it drove east: {start} to {at}");
    assert!(
        energy_of(&t, BATTERY) < 10.0 + 1.0,
        "50 spent: {}",
        energy_of(&t, BATTERY)
    );
}

/// The field, always on: Shields shot off a unit within 3 grid units come back at 6 a second, the rate's 4 and the
/// field's 2, with no command and no energy spent.
#[test]
fn the_field_adds_2_shields_a_second_round_it_for_nothing() {
    let mut t = game().start();
    t.step().step();
    assert!(regeneration_aura::gives(t.sim().object(BATTERY).unwrap()));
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
        assert!(guard < 800, "the enemy never hit it");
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
    // Over eight ticks, 6 a second is 1.5.
    let low = shields(&t, NEAR);
    let energy_from = energy_of(&t, BATTERY);
    t.run(8);
    let on = shields(&t, NEAR) - low;
    assert!((on - 1.5).abs() < 0.01, "{on}");
    t.run(TICKS_PER_SECOND - 8);
    let gained = energy_of(&t, BATTERY) - energy_from;
    assert!((gained - 0.75).abs() < 0.2, "its regeneration alone: {gained}");
}

/// Stasis on an enemy unit: 100 energy, 480 frames. Refused on a building and on a unit already in stasis, nothing
/// spent.
#[test]
fn a_stasis_shield_holds_an_enemy_for_480_frames_never_a_building_nor_a_held_unit() {
    let mut t = game().start();
    t.grant_at(1, P1, sc_sim::Tech::StasisShield);
    t.without_auto_targeting();
    // 100 energy: from 50 at three quarters a second.
    t.run_until(2200);
    assert!(energy_of(&t, BATTERY) >= 100.0, "{}", energy_of(&t, BATTERY));
    assert_eq!(
        validate(&t, cast(OnUnitEffect::Stasis, BUILDING)).err(),
        Some(Reject::InvalidCastTarget)
    );
    let before = energy_of(&t, BATTERY);
    t.at(2201, P1, cast(OnUnitEffect::Stasis, ENEMY));
    t.run_until(2203);
    assert!(stasis::holds(t.sim().object(ENEMY).unwrap()));
    let spent = before - energy_of(&t, BATTERY);
    assert!((spent - 100.0).abs() < 0.5, "{spent}");
    assert_eq!(
        validate(&t, cast(OnUnitEffect::Stasis, ENEMY)).err(),
        Some(Reject::TargetInStasis)
    );
    t.run_until(2201 + 460);
    assert!(stasis::holds(t.sim().object(ENEMY).unwrap()), "still held");
    t.run_until(2201 + 500);
    assert!(!stasis::holds(t.sim().object(ENEMY).unwrap()), "released");
}
