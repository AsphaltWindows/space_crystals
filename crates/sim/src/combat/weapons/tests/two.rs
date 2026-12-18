//! A unit with two weapons (`systems/mechanics/multiple_weapons.md`): the test unit is the turret units' Guard
//! (`combat::turret::testing`) with a 360° turret at 8° a tick and the timings, ranges and types of
//! `factions/colonists/units/warden.md`'s missiles (Air) and torpedoes (Ground); their Damage is cut so that the
//! targets live through the tests.

use glam::Vec2;

use crate::Reject;
use crate::augmentation::{Augmentation, Level, Levels, Research};
use crate::combat::turret::testing::{TURRET_UNIT, locked, open, toward, turret};
use crate::combat::{AttackPhase, AttackState, Threat, WeaponSlots, weapons, weapons_of};
use crate::command::{Command, PlayerCommand};
use crate::defs::test_defs::TestDef;
use crate::defs::{
    AttackAttrs, AttackType, Augmentable, BlastDomain, Domain, FullyConnectedSubtype, MovementAttrs, ObjectKind,
    TargetDomain, TargetType, UnitBase,
};
use crate::ids::{ObjectId, PlayerId};
use crate::kept_reloads::Weapon;
use crate::math;
use crate::object::Object;
use crate::orders::{OrderKind, Target};
use crate::testing::{ScenarioBuilder, TestSim};
use crate::units::{SU_PER_GU, Tick};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const UNIT: ObjectId = ObjectId(1);
const AIRCRAFT: ObjectId = ObjectId(2);
const TANK: ObjectId = ObjectId(3);

/// The missile salvo, against air.
const MISSILES: AttackAttrs = AttackAttrs {
    attack_type: AttackType::HeadDisjointed,
    target_domain: TargetDomain::Air,
    target_type: TargetType::SingleTarget,
    damage: 0.01,
    range: 6.0,
    projectile_speed: Some(18.0),
    aim_ticks: 2,
    firing_ticks: 8,
    cooldown_ticks: 2,
    reload_ticks: 20,
    hit_count: 4,
    hit_interval: 2,
    ..AttackAttrs::BASE
};

/// The torpedo, against ground: a slow projectile to where its target stood, an area blast, a MinRange.
const TORPEDOES: AttackAttrs = AttackAttrs {
    attack_type: AttackType::DoublyDisjointed,
    target_domain: TargetDomain::Ground,
    target_type: TargetType::AoE {
        radius: 0.75,
        blast: BlastDomain::Attack,
    },
    damage: 0.01,
    range: 6.0,
    min_range: 1.0,
    projectile_speed: Some(6.0),
    aim_ticks: 4,
    firing_ticks: 2,
    cooldown_ticks: 4,
    reload_ticks: 30,
    ..AttackAttrs::BASE
};

/// While the guard lives, the Guard holds `missiles` and `torpedoes` on its turret.
fn two_weapons(missiles: AttackAttrs, torpedoes: AttackAttrs) -> TestDef {
    two_weapons_at(missiles, torpedoes, 5.0)
}

/// [`two_weapons`] with the unit's own MaxSpeed, su a tick.
fn two_weapons_at(missiles: AttackAttrs, torpedoes: AttackAttrs, max_speed: f32) -> TestDef {
    TestDef::unit(TURRET_UNIT, |unit| {
        unit.base = UnitBase::Mech;
        unit.movement = MovementAttrs::TurnRate {
            turn_rate: math::degrees_to_radians(5.0),
            acceleration: None,
            deceleration: None,
            max_speed,
        };
        unit.turret = Some(turret(360.0, 8.0));
        unit.attack = Some(missiles);
        unit.second_attack = Some(torpedoes);
    })
}

const AT: Vec2 = Vec2::new(400.0, 400.0);

/// The unit at [`AT`], an enemy Supply Chopper (an unarmed aircraft) `air` su east and an enemy Drone (a ground unit)
/// `ground` su off at 45°, the unit holding position.
fn game(air: f32, ground: f32) -> TestSim {
    let mut t = ScenarioBuilder::new(&open(20, 16)).start();
    t.spawn_unit_at(1, TURRET_UNIT, P1, AT)
        .spawn_unit_at(1, ObjectKind::SupplyChopper, P2, toward(AT, 0.0, air))
        .spawn_unit_at(1, ObjectKind::Drone, P2, toward(AT, 45.0, ground))
        .order_at(2, P1, &[UNIT], OrderKind::Hold, false)
        .run_until(2);
    t
}

fn attack(t: &TestSim) -> AttackState {
    (t.sim().object(UNIT).and_then(|o| o.attack.clone())).expect("its attack")
}

/// Its projectiles in flight whose blast hits `domain`: missiles (Air) or torpedoes (Ground).
fn in_flight(t: &TestSim, domain: TargetDomain) -> usize {
    (t.sim().projectiles().iter())
        .filter(|p| p.shooter == UNIT && p.domain == domain)
        .count()
}

/// A game and the launches seen in it: the tick and the domain of each projectile the unit launched.
struct Watched {
    t: TestSim,
    launches: Vec<(Tick, TargetDomain)>,
}

impl Watched {
    fn step(&mut self) {
        let before = [TargetDomain::Air, TargetDomain::Ground].map(|d| in_flight(&self.t, d));
        self.t.step();
        for (domain, before) in [TargetDomain::Air, TargetDomain::Ground].into_iter().zip(before) {
            for _ in before..in_flight(&self.t, domain) {
                self.launches.push((self.t.sim().tick(), domain));
            }
        }
    }

    /// Steps until `done` holds, at most `limit` ticks; the tick it holds in.
    fn until(&mut self, limit: Tick, done: impl Fn(&Watched) -> bool) -> Tick {
        for _ in 0..limit {
            self.step();
            if done(self) {
                return self.t.sim().tick();
            }
        }
        panic!("not within {limit} ticks: {:?}", attack(&self.t));
    }

    fn phase(&self) -> Option<AttackPhase> {
        attack(&self.t).phase
    }

    fn launched(&self, domain: TargetDomain) -> Vec<Tick> {
        (self.launches.iter()).filter(|l| l.1 == domain).map(|l| l.0).collect()
    }

    fn order(&mut self, target: ObjectId) {
        let tick = self.t.sim().tick() + 1;
        self.t.order_at(tick, P1, &[UNIT], OrderKind::Attack(target), false);
    }
}

fn watched(air: f32, ground: f32) -> Watched {
    Watched {
        t: game(air, ground),
        launches: Vec::new(),
    }
}

/// `systems/mechanics/multiple_weapons.md > Rules`: an Attack on an aircraft fires the salvo, 4 missiles 2 ticks apart;
/// an Attack on a ground unit then turns the turret, aims for 4 ticks and launches a torpedo while the missiles' reload
/// still runs, kept with the unit; back on the aircraft, the missiles fire only once their own reload, which ran on, is
/// over.
#[test]
fn the_target_picks_the_weapon_and_each_keeps_its_reload() {
    let _def = two_weapons(MISSILES, TORPEDOES);
    let mut w = watched(3.0 * SU_PER_GU, 3.0 * SU_PER_GU);
    w.order(AIRCRAFT);
    let reloading = w.until(40, |w| w.phase() == Some(AttackPhase::Reloading));
    let salvo = w.launched(TargetDomain::Air);
    assert_eq!(salvo.len(), 4, "{salvo:?}");
    assert!(salvo.windows(2).all(|p| p[1] == p[0] + 2), "2 ticks apart: {salvo:?}");
    assert_eq!(attack(&w.t).weapon, 0);

    // The switch, in the missiles' Reloading: at once.
    w.order(TANK);
    w.step();
    assert_eq!(attack(&w.t).weapon, 1, "the torpedoes in hand");
    let kept = w.t.sim().object(UNIT).unwrap().kept_reloads.clone();
    assert_eq!(kept.len(), 1, "the missiles' reload kept: {kept:?}");
    assert_eq!(
        kept[0].weapon,
        Weapon {
            form: TURRET_UNIT,
            slot: 0
        }
    );
    let ready = kept[0].ready_at;
    // Its Reloading began counting in the tick after `reloading`, and runs on from there.
    assert_eq!(
        ready,
        reloading + 1 + MISSILES.reload_ticks,
        "it runs on from where it was"
    );
    let launched = w.until(40, |w| !w.launched(TargetDomain::Ground).is_empty());
    assert!(
        launched < ready,
        "the torpedo at {launched}, before the missiles' reload ends at {ready}"
    );
    assert_eq!(locked(&w.t, UNIT), Some(TANK), "the turret locked the tank");

    // Back to the aircraft once the torpedo's Cooldown is over: the missiles wait for their own reload.
    w.until(20, |w| w.phase() == Some(AttackPhase::Reloading));
    w.order(AIRCRAFT);
    let next = w.until(60, |w| w.launched(TargetDomain::Air).len() > 4);
    assert!(
        next > ready + MISSILES.aim_ticks,
        "the next salvo at {next}, after its reload's end at {ready} and an Aim"
    );
    assert_eq!(attack(&w.t).weapon, 0);
    let kept = &w.t.sim().object(UNIT).unwrap().kept_reloads;
    assert_eq!(kept.len(), 1, "the torpedoes' reload kept in turn: {kept:?}");
    assert_eq!(kept[0].weapon.slot, 1);
}

/// A switch asked for in a Firing or a Cooldown waits for their end; in an Aiming it happens at once, the old Aim
/// dropped.
#[test]
fn a_firing_and_a_cooldown_are_never_cut_short() {
    let _def = two_weapons(MISSILES, TORPEDOES);
    let mut w = watched(3.0 * SU_PER_GU, 3.0 * SU_PER_GU);
    w.order(AIRCRAFT);
    w.until(40, |w| matches!(w.phase(), Some(AttackPhase::Firing { .. })));
    w.order(TANK);
    loop {
        w.step();
        let state = attack(&w.t);
        match state.phase {
            Some(AttackPhase::Firing { .. } | AttackPhase::Cooldown) => assert_eq!(state.weapon, 0, "{state:?}"),
            _ => break,
        }
    }
    assert_eq!(w.launched(TargetDomain::Air).len(), 4, "the whole salvo fired");
    assert_eq!(
        w.phase(),
        Some(AttackPhase::Reloading),
        "the Cooldown over, the missiles reload"
    );
    w.step();
    assert_eq!(attack(&w.t).weapon, 1, "then the switch, in the Reloading");

    // In the torpedo's Aiming, back to the aircraft: at once.
    w.until(40, |w| matches!(w.phase(), Some(AttackPhase::Aiming { .. })));
    w.order(AIRCRAFT);
    w.step();
    let state = attack(&w.t);
    assert_eq!(state.weapon, 0, "{state:?}");
    assert_ne!(
        state.phase,
        Some(AttackPhase::Aiming { target: TANK }),
        "the torpedo's Aim dropped"
    );
    assert!(w.launched(TargetDomain::Ground).is_empty(), "no torpedo launched");
}

/// The torpedoes' MinRange: holding position, it fires no torpedo at a ground unit within 1 grid unit, while it
/// fires at an aircraft that close.
#[test]
fn no_torpedo_inside_its_min_range() {
    let _def = two_weapons(MISSILES, TORPEDOES);
    let mut w = watched(10.0 * SU_PER_GU, 0.9 * SU_PER_GU);
    w.t.run_until(40);
    assert_eq!(in_flight(&w.t, TargetDomain::Ground), 0);
    assert_eq!(locked(&w.t, UNIT), None);
    let mut w = watched(0.9 * SU_PER_GU, 10.0 * SU_PER_GU);
    w.until(40, |w| !w.launched(TargetDomain::Air).is_empty());
}

/// An Attack Ground fires torpedoes at the location.
#[test]
fn an_attack_ground_fires_the_torpedoes() {
    let _def = two_weapons(MISSILES, TORPEDOES);
    let mut w = watched(10.0 * SU_PER_GU, 10.0 * SU_PER_GU);
    let at = toward(AT, 180.0, 3.0 * SU_PER_GU);
    w.t.order_at(3, P1, &[UNIT], OrderKind::AttackGround(at), false);
    w.until(60, |w| !w.launched(TargetDomain::Ground).is_empty());
    assert_eq!(attack(&w.t).weapon, 1);
    let torpedo = w.t.sim().projectiles().iter().find(|p| p.shooter == UNIT).unwrap();
    assert!(torpedo.to.distance(at) < 1.0, "{torpedo:?}");
}

/// Each target acquired at its own weapon's reach: with the missiles' Range 4.5 and the torpedoes' 2.5 (within the
/// test unit's SightRange of 5), the idle turret locks an aircraft 4 grid units off but not a ground unit there, and
/// a ground unit 2.2 off.
#[test]
fn each_target_is_acquired_at_its_own_weapon_s_reach() {
    let _def = two_weapons(
        AttackAttrs { range: 4.5, ..MISSILES },
        AttackAttrs {
            range: 2.5,
            ..TORPEDOES
        },
    );
    let lock = |air: f32, ground: f32| {
        let mut t = game(air * SU_PER_GU, ground * SU_PER_GU);
        t.run_until(4);
        locked(&t, UNIT)
    };
    assert_eq!(lock(4.0, 10.0), Some(AIRCRAFT));
    assert_eq!(
        lock(10.0, 4.0),
        None,
        "the ground unit at 4 is beyond the torpedoes' reach"
    );
    assert_eq!(lock(10.0, 2.2), Some(TANK));
}

/// An Air and a Ground weapon threaten Air and Ground units, not Underground ones, and take no Attack on one.
#[test]
fn an_air_and_ground_unit_threatens_no_underground_unit() {
    let _def = two_weapons(MISSILES, TORPEDOES);
    let threat = weapons_of(TURRET_UNIT).threat();
    assert!(threat.hits(Domain::Air) && threat.hits(Domain::Ground));
    assert!(!threat.hits(Domain::Underground));
    assert_eq!(
        threat,
        Threat::of(TargetDomain::Air).with(Threat::of(TargetDomain::Ground))
    );
    let t = game(10.0 * SU_PER_GU, 10.0 * SU_PER_GU);
    let unit = crate::orders::resolution::Abilities::of(t.sim().object(UNIT).unwrap()).unwrap();
    assert!(unit.attacks(Domain::Air) && unit.attacks(Domain::Ground));
    assert!(
        !unit.attacks(Domain::Underground),
        "no Attack on an unsurfaced Underground unit"
    );
    assert!(!crate::combat::threat(t.sim().object(UNIT).unwrap()).hits(Domain::Underground));
}

/// Saved and loaded with the torpedoes in hand and the missiles' reload kept: the same state and hash, and the same
/// game after. A unit with its first weapon in hand (only an aircraft in reach) leaves the slot out of its file.
#[test]
fn a_save_keeps_the_weapon_in_hand_and_the_reload_kept() {
    let _def = two_weapons(MISSILES, TORPEDOES);
    let only_air = game(3.0 * SU_PER_GU, 10.0 * SU_PER_GU);
    let first = serde_json::to_string(&attack(&only_air)).unwrap();
    assert!(!first.contains("weapon"), "{first}");
    let mut w = watched(3.0 * SU_PER_GU, 3.0 * SU_PER_GU);
    w.order(AIRCRAFT);
    w.until(40, |w| w.phase() == Some(AttackPhase::Reloading));
    w.order(TANK);
    w.step();
    assert_eq!(attack(&w.t).weapon, 1);
    assert_eq!(w.t.sim().object(UNIT).unwrap().kept_reloads.len(), 1);
    let t = &mut w.t;
    let mut loaded: crate::Sim = serde_json::from_str(&serde_json::to_string(t.sim()).unwrap()).unwrap();
    assert_eq!(&loaded, t.sim());
    assert_eq!(loaded.state_hash(), t.sim().state_hash());
    for _ in 0..40 {
        t.step();
        loaded.step(t.replay().inputs.last().unwrap());
        assert_eq!(loaded.state_hash(), t.sim().state_hash());
    }
}

/// Each weapon takes research on its own, from its own attributes (`combat::weapons`): an augmented unarmed unit's
/// Constitution adds to each weapon's Damage, the missiles' bonus left out of the torpedoes' and the higher level
/// raising both, the defs untouched.
#[test]
fn each_weapon_takes_its_research_from_its_own_attributes() {
    let _def = TestDef::unit(TURRET_UNIT, |unit| {
        unit.attack = Some(MISSILES);
        unit.second_attack = Some(AttackAttrs {
            damage: 5.0,
            ..TORPEDOES
        });
        unit.augmentable = Some(Augmentable { unarmed: true });
    });
    let mut o = Object::new(UNIT, TURRET_UNIT, None, Vec2::ZERO);
    o.augmentation = Augmentation {
        constitution: true,
        metabolism: false,
    };
    let damages = |constitution| {
        let mut slots = WeaponSlots::default();
        let levels = Levels {
            constitution,
            metabolism: Level::NoResearch,
        };
        let held = weapons(&o, Research::at(levels), &mut slots);
        [0, 1].map(|slot| held.slot(slot).unwrap().damage)
    };
    let [missiles, torpedoes] = damages(Level::NoResearch);
    let bonus = missiles - MISSILES.damage;
    assert!(bonus > 0.0, "{missiles}");
    assert_eq!(torpedoes, 5.0 + bonus, "the torpedoes' own Damage and its bonus alone");
    let [missiles_l2, torpedoes_l2] = damages(Level::L2);
    assert!(missiles_l2 > missiles && torpedoes_l2 > torpedoes);
    assert_eq!(torpedoes_l2 - 5.0, missiles_l2 - MISSILES.damage);
    let defs = weapons_of(TURRET_UNIT);
    assert_eq!(
        (defs.slot(0).unwrap().damage, defs.slot(1).unwrap().damage),
        (MISSILES.damage, 5.0)
    );
}

/// The torpedo (DoublyDisjointed) flies to where its target stood at the end of its Aiming: a ground unit that drives
/// off is missed, the torpedo landing behind it. A slower torpedo here (and its phases doubled, as the Drone's pace is halved a tick), so that the Drone is well clear of the blast.
#[test]
fn a_torpedo_misses_a_target_that_drives_off() {
    let _def = two_weapons_at(
        MISSILES,
        AttackAttrs {
            projectile_speed: Some(1.0),
            aim_ticks: 8,
            firing_ticks: 4,
            cooldown_ticks: 8,
            reload_ticks: 60,
            ..TORPEDOES
        },
        // Slower with the Drone, which it would overtake as it drove off.
        2.5,
    );
    let mut w = watched(10.0 * SU_PER_GU, 3.0 * SU_PER_GU);
    w.order(TANK);
    let away = toward(AT, 45.0, 12.0 * SU_PER_GU);
    w.t.order_at(6, P2, &[TANK], OrderKind::Move(Target::Point(away)), false);
    let drone = |w: &Watched| w.t.sim().object(TANK).unwrap().clone();
    let mut stood = drone(&w).pos;
    w.until(80, |w| matches!(w.phase(), Some(AttackPhase::Aiming { .. })));
    while matches!(w.phase(), Some(AttackPhase::Aiming { .. })) {
        stood = drone(&w).pos;
        w.step();
    }
    assert_eq!(attack(&w.t).weapon, 1);
    w.until(20, |w| !w.launched(TargetDomain::Ground).is_empty());
    let torpedo =
        w.t.sim()
            .projectiles()
            .iter()
            .find(|p| p.shooter == UNIT)
            .unwrap()
            .clone();
    // `stood` is where the Drone was a step before the Aiming ended: at most a frame's travel (8 su) off.
    assert!(torpedo.to.distance(stood) <= 8.5, "{torpedo:?} {stood}");
    let hp = drone(&w).hp;
    w.until(600, |w| in_flight(&w.t, TargetDomain::Ground) == 0);
    assert_eq!(drone(&w).hp, hp, "missed");
    assert!(
        drone(&w).pos.distance(torpedo.to) > SU_PER_GU,
        "{:?} {:?}",
        drone(&w).pos,
        torpedo.to
    );
}

/// Attack Ground needs a weapon that can target the ground: refused for a unit whose missiles (Air) and FullyConnected
/// Ground gun can't, taken by one with the torpedoes (`systems/controls/commands.md > AttackGround`).
#[test]
fn an_attack_ground_needs_a_weapon_that_targets_the_ground() {
    let gun = AttackAttrs {
        attack_type: AttackType::FullyConnected(FullyConnectedSubtype::Ranged),
        target_type: TargetType::SingleTarget,
        min_range: 0.0,
        ..TORPEDOES
    };
    let at = toward(AT, 180.0, 3.0 * SU_PER_GU);
    let attack_ground = |gun: AttackAttrs| {
        let _def = two_weapons(MISSILES, gun);
        let t = game(10.0 * SU_PER_GU, 10.0 * SU_PER_GU);
        let units = vec![UNIT];
        let kind = OrderKind::AttackGround(at);
        let command = Command::Order {
            units,
            kind,
            queue: false,
        };
        t.sim().validate(&PlayerCommand { player: P1, command })
    };
    assert_eq!(attack_ground(gun), Err(Reject::CannotTargetGround));
    assert_eq!(attack_ground(TORPEDOES), Ok(()));
}
