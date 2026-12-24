//! `systems/mechanics/multi_hit_attacks.md`, through the whole sim: no type of the design has a multi-hit attack yet,
//! so a test gives one to the Guard (FullyConnected, or the homing missile, `combat::testing::MISSILE`) or to the
//! Gunner (TailDisjointed) with `defs::test_defs`, against a Peacekeeper of player 2 given PointArmor 2.

use super::*;
use crate::combat::testing::MISSILE;
use crate::defs::test_defs::TestDef;
use crate::defs::{Armor, BlastDomain};
use crate::events::SimEvent;
use crate::orders::OrderKind;
use crate::testing::{ScenarioBuilder, TestSim};
use crate::units::{SU_PER_GU, Tick, gu};

const P2: PlayerId = PlayerId(2);
const SHOOTER: ObjectId = ObjectId(1);
const TARGET: ObjectId = ObjectId(2);
const FIRING: Tick = 5;
const COOLDOWN: Tick = 3;
const RELOAD: Tick = 4;

/// `attack` with 3 hits 2 ticks apart in a Firing of 5 ticks, then Cooldown 3 and Reload 4, at Range 4.
fn salvo(attack: AttackAttrs) -> AttackAttrs {
    AttackAttrs {
        hit_count: 3,
        hit_interval: 2,
        firing_ticks: FIRING,
        cooldown_ticks: COOLDOWN,
        reload_ticks: RELOAD,
        range: 4.0,
        ..attack
    }
}

/// The Guard's own attack, FullyConnected, of Damage 10 a hit.
fn guard_salvo() -> AttackAttrs {
    let guard = ObjectKind::Guard.def().unit.as_ref().unwrap().attack.unwrap();
    salvo(AttackAttrs { damage: 10.0, ..guard })
}

/// While it lives, `kind` attacks with `attack`.
fn armed(kind: ObjectKind, attack: AttackAttrs) -> TestDef {
    TestDef::unit(kind, |unit| unit.attack = Some(attack))
}

/// While it lives, the Peacekeeper has `max_hp`, PointArmor 2 (a light infantry Silhouette: its FullArmor is 2).
fn target(max_hp: f32) -> TestDef {
    let mut def = ObjectKind::Peacekeeper.def().clone();
    (def.max_hp, def.armor) = (Some(max_hp), Armor { point: 2.0 });
    TestDef::set(def)
}

/// 16 × 10 open tiles: `shooter` of player 1 and the Peacekeeper 3 grid units off, which it is ordered to attack, or
/// the ground where it stands.
fn scene(shooter: ObjectKind, ground: bool) -> TestSim {
    let from = Vec2::new(300.0, 320.0);
    let at = from + Vec2::new(24.0 + gu(3.0), 0.0);
    let order = if ground {
        OrderKind::AttackGround(at)
    } else {
        OrderKind::Attack(TARGET)
    };
    let mut t = ScenarioBuilder::new(&"................\n".repeat(10)).start();
    t.without_auto_targeting()
        .spawn_unit_at(1, shooter, MINE, from)
        .spawn_unit_at(1, ObjectKind::Peacekeeper, P2, at)
        .order_at(2, MINE, &[SHOOTER], order, false);
    t
}

/// The tick at the end of which the shooter's next Firing ends.
fn firing_end(t: &mut TestSim) -> Tick {
    loop {
        assert!(t.sim().tick() < 300, "it never fired\n{}", t.ascii(None));
        t.step();
        let attack = t.sim().object(SHOOTER).unwrap().attack.as_ref().unwrap();
        if let Some(AttackPhase::Firing { .. } | AttackPhase::FiringAt { .. }) = attack.phase
            && attack.elapsed == 0
        {
            return t.sim().tick() + FIRING;
        }
    }
}

/// The ticks of the events of the run so far that `pick` picks.
fn ticks(t: &TestSim, pick: impl Fn(&SimEvent) -> bool) -> Vec<Tick> {
    (t.events().iter())
        .filter(|(_, e)| pick(e))
        .map(|(tick, _)| *tick)
        .collect()
}

/// The HP damage the Peacekeeper took in each hit of the run so far.
fn hits(t: &TestSim) -> Vec<f32> {
    let hit = |(_, e): &(Tick, SimEvent)| match *e {
        SimEvent::Hit { target, damage, .. } if target == TARGET => Some(damage),
        _ => None,
    };
    t.events().iter().filter_map(hit).collect()
}

/// 3 hits 2 ticks apart, FullyConnected, 10 a hit against PointArmor 2: each lands for 8, at the end of Firing less 4,
/// less 2, and at its end, each with its own shot event.
#[test]
fn three_hits_land_two_ticks_apart_each_less_its_armour() {
    let (_guard, _target) = (armed(ObjectKind::Guard, guard_salvo()), target(50.0));
    let mut t = scene(ObjectKind::Guard, false);
    let end = firing_end(&mut t);
    t.run_until(end + 1);
    let shot = |e: &SimEvent| matches!(e, SimEvent::Attacked { attacker: SHOOTER, .. });
    assert_eq!(ticks(&t, shot), [end - 4, end - 2, end]);
    assert_eq!(hits(&t), [8.0, 8.0, 8.0]);
}

/// A target destroyed by the first hit: the other two land on nothing, and the attacker runs its Cooldown and Reload
/// to their ends all the same.
#[test]
fn hits_after_the_target_is_destroyed_are_wasted() {
    let (_guard, _target) = (armed(ObjectKind::Guard, guard_salvo()), target(8.0));
    let mut t = scene(ObjectKind::Guard, false);
    let end = firing_end(&mut t);
    let mut phases = Vec::new();
    while t.sim().tick() < end + COOLDOWN + RELOAD + 2 {
        t.step();
        let attack = t.sim().object(SHOOTER).unwrap().attack.as_ref().unwrap();
        phases.push((t.sim().tick(), attack.phase));
    }
    let shot = |e: &SimEvent| matches!(e, SimEvent::Attacked { attacker: SHOOTER, .. });
    assert_eq!(ticks(&t, shot), [end - 4]);
    assert_eq!(hits(&t), [8.0]);
    let died = |e: &SimEvent| matches!(e, SimEvent::Died { id: TARGET, .. });
    assert_eq!(ticks(&t, died), [end - 4]);
    let phase_at = |tick: Tick| phases.iter().find(|(at, _)| *at == tick).unwrap().1;
    assert!(matches!(phase_at(end - 1), Some(AttackPhase::Firing { .. })));
    assert_eq!(phase_at(end), Some(AttackPhase::Cooldown));
    assert_eq!(phase_at(end + COOLDOWN - 1), Some(AttackPhase::Cooldown));
    assert_eq!(phase_at(end + COOLDOWN), Some(AttackPhase::Reloading));
    assert_eq!(phase_at(end + COOLDOWN + RELOAD - 1), Some(AttackPhase::Reloading));
    assert_eq!(phase_at(end + COOLDOWN + RELOAD), None);
}

/// A HeadDisjointed salvo launches a projectile at each delivery of its first Firing, and each lands as a hit of its
/// own: 20 less PointArmor 2.
#[test]
fn a_projectile_attack_launches_one_projectile_a_delivery() {
    let (_guard, _target) = (armed(ObjectKind::Guard, salvo(MISSILE)), target(100.0));
    let mut t = scene(ObjectKind::Guard, false);
    let end = firing_end(&mut t);
    t.run_until(end + 60);
    let launched = |e: &SimEvent| matches!(e, SimEvent::ProjectileLaunched { shooter: SHOOTER, .. });
    let first: Vec<Tick> = ticks(&t, launched).into_iter().filter(|&tick| tick <= end).collect();
    assert_eq!(first, [end - 4, end - 2, end]);
    assert_eq!(hits(&t)[..3], [18.0, 18.0, 18.0]);
}

/// The Gunner's TailDisjointed attack, with 2 hits 2 ticks apart in its Firing: the first destroys its target at the
/// spot it locked, and the second still strikes that spot, where nothing stands now: a miss.
#[test]
fn a_location_locked_attack_delivers_to_its_spot_after_its_target_dies() {
    let gunner = ObjectKind::Gunner.def().unit.as_ref().unwrap().attack.unwrap();
    let attack = AttackAttrs {
        hit_count: 2,
        damage: 10.0,
        ..salvo(gunner)
    };
    let (_gunner, _target) = (armed(ObjectKind::Gunner, attack), target(8.0));
    let mut t = scene(ObjectKind::Gunner, false);
    let end = firing_end(&mut t);
    t.run_until(end + 1);
    let shot = |e: &SimEvent| {
        matches!(
            e,
            SimEvent::Attacked {
                attacker: SHOOTER,
                target: TARGET,
                ..
            }
        )
    };
    let missed = |e: &SimEvent| matches!(e, SimEvent::Missed { attacker: SHOOTER, .. });
    assert_eq!(ticks(&t, shot), [end - 2]);
    assert_eq!(ticks(&t, missed), [end]);
}

/// An area attack blasts at each delivery, and each blast is a damage event of its own: the Gunner given Damage 100
/// over 40 su and 2 hits, at the ground where the Peacekeeper stands, hits it twice for its share less its FullArmor,
/// 2.
#[test]
fn an_area_attack_blasts_once_a_delivery() {
    let gunner = ObjectKind::Gunner.def().unit.as_ref().unwrap().attack.unwrap();
    let attack = AttackAttrs {
        hit_count: 2,
        damage: 100.0,
        target_type: TargetType::AoE {
            radius: 40.0 / SU_PER_GU,
            blast: BlastDomain::Attack,
        },
        ..salvo(gunner)
    };
    let (_gunner, _target) = (armed(ObjectKind::Gunner, attack), target(50.0));
    let mut t = scene(ObjectKind::Gunner, true);
    let end = firing_end(&mut t);
    t.run_until(end + 1);
    let blast = |e: &SimEvent| {
        matches!(
            e,
            SimEvent::Blast {
                attacker: Some(SHOOTER),
                ..
            }
        )
    };
    assert_eq!(ticks(&t, blast), [end - 2, end]);
    // The Peacekeeper, a light infantry circle of radius 13.5, wholly inside: its FullArmor is its PointArmor.
    let share = 100.0 * (PI * 13.5 * 13.5 / (PI * 40.0 * 40.0));
    assert_eq!(hits(&t), [share - 2.0, share - 2.0]);
}

/// A cycle's ammo round and surge charge (`systems/mechanics/multi_hit_attacks.md`): a shooter with ammo and surges,
/// its 3 hits 2 ticks apart from tick 1 of a 12-tick cycle, spends one round and one surge with each cycle's first
/// delivery, and each of its deliveries deals the surge's damage.
#[test]
fn a_cycle_spends_one_round_and_one_surge_with_its_first_delivery() {
    let attrs = AttackAttrs {
        hit_count: 3,
        hit_interval: 2,
        ..super::attrs(0, FIRING, COOLDOWN, RELOAD)
    };
    let (map, targets, vision) = world(0.0);
    let mut shooter = Shooter::new(&map, &me(Some(MINE)), &attrs, vision.player(MINE), 0.0);
    shooter.spends_rounds = true;
    shooter.surge = Some(Surge { used: 40, damage: 30.0 });
    let mut state = AttackState::default();
    state.engage(Some(FOE));
    let (mut hit, mut rounds, mut surges) = (Vec::new(), Vec::new(), Vec::new());
    for tick in 1..=24 {
        let mut volley = Volley::new(tick, false);
        run(&mut state, &mut 0.0, &shooter, &targets, &mut volley, &mut Vec::new());
        hit.extend(volley.hits.iter().map(|h| (tick, h.damage)));
        rounds.extend(volley.rounds.iter().map(|id| (tick, *id)));
        surges.extend(volley.surges.iter().map(|surge| (tick, *surge)));
    }
    assert_eq!(hit, [1, 3, 5, 13, 15, 17].map(|tick| (tick, 30.0)));
    assert_eq!(rounds, [(1, ME), (13, ME)]);
    assert_eq!(surges, [(1, (ME, 40)), (13, (ME, 40))]);
}

/// An aircraft's ammo counts salvos (`systems/mechanics/multi_hit_attacks.md`, `systems/mechanics/aircraft_landing.md
/// > Rearming archetypes`): a Hornet given 4 rounds and the Guard's 3-hit salvo fires 4 full salvos, 12 hits, and is
/// then out of ammo, its 4 rounds missing, so its rearm takes RearmTimePerAmmo × 4 (`crate::landing`).
#[test]
fn an_aircraft_with_4_rounds_fires_4_full_salvos() {
    let hornet = TestDef::unit(ObjectKind::Hornet, |unit| {
        unit.attack = Some(guard_salvo());
        unit.ammo.as_mut().expect("the Hornet's ammo").max = 4;
    });
    let (_hornet, _target) = (hornet, target(10_000.0));
    let mut t = scene(ObjectKind::Hornet, false);
    t.run_until(600);
    assert_eq!(hits(&t), [8.0; 12]);
    let hit_ticks = ticks(&t, |e| matches!(e, SimEvent::Hit { target: TARGET, .. }));
    for salvo in hit_ticks.chunks(3) {
        assert_eq!(salvo, [salvo[0], salvo[0] + 2, salvo[0] + 4], "{hit_ticks:?}");
    }
    let hornet = t.sim().object(SHOOTER).unwrap();
    let def = ObjectKind::Hornet.def().unit.as_ref().unwrap().ammo.unwrap();
    assert_eq!(hornet.aircraft.unwrap().ammo, 0);
    assert_eq!(def.max - hornet.aircraft.unwrap().ammo, 4);
}

/// A burst round the attacker keeps blasting after its target dies (`systems/mechanics/multi_hit_attacks.md`): the
/// Guard's salvo made a blast of 200 su round it kills its target, a Prospector of player 2's given 1 HP, with its
/// first, and the second and third still go off and hit a Guard of player 2's standing in the radius.
#[test]
fn a_burst_round_the_attacker_keeps_blasting_after_its_target_dies() {
    const BYSTANDER: ObjectId = ObjectId(3);
    let attack = AttackAttrs {
        damage: 1_000.0,
        target_type: TargetType::AoE {
            radius: 200.0 / SU_PER_GU,
            blast: BlastDomain::Attack,
        },
        ..guard_salvo()
    };
    let mut prospector = ObjectKind::Prospector.def().clone();
    prospector.max_hp = Some(1.0);
    let (_guard, _target) = (armed(ObjectKind::Guard, attack), TestDef::set(prospector));
    let from = Vec2::new(300.0, 320.0);
    let mut t = ScenarioBuilder::new(&"................\n".repeat(10)).start();
    t.without_auto_targeting()
        .spawn_unit_at(1, ObjectKind::Guard, MINE, from)
        .spawn_unit_at(1, ObjectKind::Prospector, P2, from + Vec2::new(24.0 + gu(3.0), 0.0))
        .spawn_unit_at(1, ObjectKind::Guard, P2, from - Vec2::new(0.0, 64.0))
        .order_at(2, MINE, &[SHOOTER], OrderKind::Attack(TARGET), false);
    let end = firing_end(&mut t);
    t.run_until(end + 1);
    let blast = |e: &SimEvent| {
        matches!(
            e,
            SimEvent::Blast {
                attacker: Some(SHOOTER),
                ..
            }
        )
    };
    assert_eq!(ticks(&t, blast), [end - 4, end - 2, end]);
    let hit_on = |id: ObjectId| move |e: &SimEvent| matches!(e, SimEvent::Hit { target, .. } if *target == id);
    assert_eq!(ticks(&t, hit_on(TARGET)), [end - 4]);
    assert_eq!(ticks(&t, hit_on(BYSTANDER)), [end - 4, end - 2, end]);
    assert!(t.sim().object(TARGET).is_none());
}
