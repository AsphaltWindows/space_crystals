//! The Prospector's and the Outpost's HP, armour and sight (`factions/gdo/units/prospector.md > Placeholder stats`,
//! `factions/gdo/structures/outpost.md`), and the Prospector's Unit Control
//! (`factions/gdo/overview.md > Unit Control`).

use sc_sim::combat::{full_armor, overlap};
use sc_sim::{OrderKind, ProductionCommand, SimEvent, Tick, Vec2, vehicle_deploy};

use super::*;

const PK: ObjectKind = ObjectKind::Peacekeeper;
const RIG: ObjectKind = ObjectKind::ArtilleryRigDeployed;
const SU: f32 = 64.0;

/// The centre of tile (`x`, `y`).
fn centre(x: i32, y: i32) -> Vec2 {
    Vec2::new(x as f32 * SU + SU / 2.0, y as f32 * SU + SU / 2.0)
}

fn order(t: &mut TestSim, player: PlayerId, unit: ObjectId, kind: OrderKind) {
    let command = Command::Order {
        units: vec![unit],
        kind,
        queue: false,
    };
    let tick = t.sim().tick() + 1;
    t.at(tick, player, command);
    t.step();
}

/// The hits on `target` so far: (tick, damage).
fn hits_on(t: &TestSim, target: ObjectId) -> Vec<(Tick, f32)> {
    let hit = |(tick, e): &(Tick, SimEvent)| match *e {
        SimEvent::Hit {
            target: hit, damage, ..
        } if hit == target => Some((*tick, damage)),
        _ => None,
    };
    t.events().iter().filter_map(hit).collect()
}

/// A fresh Prospector shows 300 of 300. A shell of player 1's deployed Artillery Rig landing on player 2's
/// Prospector, the whole vehicle inside its 96 su circle, destroys it: its 750 over the vehicle's share of the circle
/// less its FullArmor (about 58.1), the side multiplier on it, is over 300. Killed undeployed, it frees its 3
/// Unit Control.
#[test]
fn a_direct_artillery_shell_destroys_a_fresh_prospector() {
    let rig = centre(10, 20);
    let spot = rig + Vec2::new(6.0 * SU, 0.0);
    let scenario =
        base()
            .spawn(RIG, Some(P1), SpawnAt::Point(rig))
            .spawn(ObjectKind::Prospector, Some(P2), SpawnAt::Point(spot));
    let mut t = started(scenario, 0);
    let prospector = t.sim().object(id(4)).expect("on the map");
    assert_eq!(prospector.kind, ObjectKind::Prospector);
    assert_eq!((prospector.hp, prospector.def().max_hp), (Some(300.0), Some(300.0)));
    assert_eq!(t.sim().unit_control(P2), 3);
    let size = ObjectKind::Prospector.def().silhouette().expect("a unit");
    let area = size.x * size.y;
    let circle = std::f32::consts::PI * 96.0 * 96.0;
    let side = sc_sim::rules().tuning.combat.directional_side;
    let share = (750.0 * area / circle - full_armor(2.0, area)) * side;
    assert!(share > 300.0, "over its 300: {share}");
    order(&mut t, P1, id(3), OrderKind::AttackGround(spot));
    t.run(60);
    assert!(t.sim().object(id(4)).is_none(), "destroyed: {:?}", hits_on(&t, id(4)));
    assert_eq!(t.sim().unit_control(P2), 0, "freed on its death");
}

/// It reveals 6 grid units round it: an enemy 5 off is seen by its owner, one 7 off isn't.
#[test]
fn the_prospector_sees_6_grid_units() {
    let at = centre(25, 20);
    let half = PK.def().silhouette().expect("a unit").x / 2.0;
    let scenario = base()
        .spawn(ObjectKind::Prospector, Some(P1), SpawnAt::Point(at))
        .spawn(PK, Some(P2), SpawnAt::Point(at + Vec2::new(5.0 * SU + half, 0.0)))
        .spawn(PK, Some(P2), SpawnAt::Point(at + Vec2::new(0.0, 7.0 * SU + half)));
    let mut t = started(scenario, 0);
    t.run(4);
    let seen = |n: u32| t.sim().is_visible(P1, t.sim().object(id(n)).expect("on the map"));
    assert!(seen(4), "5 grid units off");
    assert!(!seen(5), "7 grid units off");
}

/// A Peacekeeper's single-target hit on an Outpost does its Damage less the Outpost's PointArmor, 2.
#[test]
fn a_single_hit_on_an_outpost_does_2_less() {
    let scenario =
        base()
            .spawn(ObjectKind::Outpost, Some(P2), tile(25, 18))
            .spawn(PK, Some(P1), SpawnAt::Point(centre(22, 19)));
    let mut t = started(scenario, 0);
    assert_eq!(t.sim().object(id(3)).map(|o| o.kind), Some(ObjectKind::Outpost));
    order(&mut t, P1, id(4), OrderKind::Attack(id(3)));
    for _ in 0..600 {
        if !hits_on(&t, id(3)).is_empty() {
            break;
        }
        t.step();
    }
    let attack = PK
        .def()
        .unit
        .as_ref()
        .and_then(|unit| unit.attack.as_ref())
        .expect("armed");
    let hits = hits_on(&t, id(3));
    let [(_, damage)] = hits[..] else {
        panic!("one hit within 600 ticks: {hits:?}");
    };
    assert!(
        (damage - (attack.damage - 2.0)).abs() < 1e-4,
        "{damage}, not {} - 2",
        attack.damage
    );
}

/// A shell centred on the Outpost's east edge covers half its circle; the Outpost takes the 750's share over the part
/// of it under the circle, less its FullArmor (about 128.7) by the fraction of its 192 × 192 that part is
/// (`systems/combat.md > AoEDamage`).
#[test]
fn a_shell_on_an_outpost_meets_its_full_armor_by_the_part_under_it() {
    let rig = centre(10, 20);
    let scenario = base()
        .spawn(RIG, Some(P1), SpawnAt::Point(rig))
        .spawn(ObjectKind::Outpost, Some(P2), tile(15, 19));
    let mut t = started(scenario, 0);
    let (min, max) = (Vec2::new(15.0, 19.0) * SU, Vec2::new(18.0, 22.0) * SU);
    let spot = Vec2::new(max.x, (min.y + max.y) / 2.0);
    let full = full_armor(2.0, 192.0 * 192.0);
    assert!((full - 128.7).abs() < 0.1, "FullArmor {full}");
    order(&mut t, P1, id(3), OrderKind::AttackGround(spot));
    t.run(60);
    let inside = overlap(spot, 96.0, min, max);
    let circle = std::f32::consts::PI * 96.0 * 96.0;
    assert!(
        (inside / circle - 0.5).abs() < 1e-3,
        "half the circle: {}",
        inside / circle
    );
    let expected = 750.0 * inside / circle - full * inside / (192.0 * 192.0);
    let hits = hits_on(&t, id(4));
    let [(_, damage)] = hits[..] else {
        panic!("one hit: {hits:?}");
    };
    assert!((damage - expected).abs() < 1e-2, "{damage}, not {expected}");
    let hp = t.sim().object(id(4)).and_then(|o| o.hp).expect("standing");
    assert!((hp - (600.0 - damage)).abs() < 1e-3);
}

/// Player 1's Factory (3) with its Power and Advanced Mechanics (7), 8 Supplies, a Prospector (8) on its site at tiles
/// 30 to 32 by 10 to 12, and 197 Peacekeepers: Unit Control 200 of 200.
fn full_house() -> TestSim {
    let mut scenario = base()
        .spawn(ObjectKind::Factory, Some(P1), tile(16, 10))
        .spawn(ObjectKind::Generator, Some(P1), tile(2, 8))
        .spawn(ObjectKind::Generator, Some(P1), tile(5, 8))
        .spawn(ObjectKind::Generator, Some(P1), tile(8, 8))
        .spawn(ObjectKind::AdvancedMechanics, Some(P1), tile(16, 16))
        .spawn(ObjectKind::Prospector, Some(P1), SpawnAt::Point(centre(31, 11)));
    for i in 0..197 {
        let (col, row) = ((i % 25) as f32, (i / 25) as f32);
        let at = Vec2::new(1000.0 + 30.0 * col, 1800.0 + 30.0 * row);
        scenario = scenario.spawn(PK, Some(P1), SpawnAt::Point(at));
    }
    started(scenario, 8)
}

/// At 200 of 200, a Prospector queued at the Factory waits for its 3. The Prospector on its site, facing west, ordered
/// to deploy with the ghost unturned, turns 180° to face east first (`factions/gdo/units/prospector.md > Deploy into
/// Outpost (ability)`), its 3 still used meanwhile; in the tick of its first frame its 3 is freed, and the Factory
/// starts the new one in that same tick, used staying 200.
#[test]
fn a_factory_waiting_for_room_starts_in_the_tick_of_a_prospectors_first_frame() {
    let (factory, unit) = (id(3), id(8));
    let mut t = full_house();
    assert_eq!(t.sim().object(unit).map(|o| o.kind), Some(ObjectKind::Prospector));
    // Turned outside the rules, and the invariants started again from there.
    t.face(unit.0, std::f32::consts::PI).check_invariants(true);
    assert_eq!(t.sim().unit_control(P1), 200);
    let train = Command::Production {
        objects: vec![factory],
        command: ProductionCommand::Train(ObjectKind::Prospector),
    };
    t.at(2, P1, train);
    t.run_until(5);
    let blocked = |t: &TestSim| t.sim().production_status(factory).expect("a producer").blocked;
    let waits = Some(sc_sim::ArmyResource::UnitControl);
    assert_eq!(blocked(&t), waits, "it waits for room");
    let deploy = OrderKind::VehicleDeployAt {
        into: ObjectKind::Outpost,
        origin: TilePos::new(30, 10),
        orientation: Default::default(),
    };
    order(&mut t, P1, unit, deploy);
    let mut turning = 0;
    for _ in 0..600 {
        let o = t.sim().object(unit).expect("the unit");
        if vehicle_deploy::frames_started(o) {
            break;
        }
        turning += u32::from(vehicle_deploy::is_deploying(o));
        assert_eq!(
            (blocked(&t), t.sim().unit_control(P1)),
            (waits, 200),
            "tick {}",
            t.sim().tick()
        );
        t.step();
    }
    let o = t.sim().object(unit).expect("the unit");
    assert!(vehicle_deploy::frames_started(o), "its first frame within 600 ticks");
    assert_eq!(o.facing, 0.0, "facing east");
    assert!(turning >= 43, "a half turn first: {turning} ticks deploying");
    assert_eq!(blocked(&t), None, "started in the tick of its first frame");
    assert_eq!(t.sim().unit_control(P1), 200, "197, and the new one's 3");
}
