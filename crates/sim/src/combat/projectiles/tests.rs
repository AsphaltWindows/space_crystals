//! Through the whole sim, with the test grenade (`combat::testing`): the flight, dodging, a
//! hidden Hideout under a blast and whom it reveals the thrower to, a shot whose thrower died, and the hash; and
//! verifications of friendly fire and of the reveal: a grenade into its thrower's own
//! melee, one at its own feet, and one dodged from the fog.

use glam::Vec2;

use super::*;
use crate::combat::testing::{DART, GRENADE, grenadier};
use crate::command::DebugCommand;
use crate::defs::ObjectKind;
use crate::ids::PlayerId;
use crate::math::PI;
use crate::orders::{OrderKind, Target};
use crate::player::Faction;
use crate::scenario::SpawnAt;
use crate::testing::{ScenarioBuilder, TestSim};
use crate::units::TilePos;

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const SHOOTER: ObjectId = ObjectId(1);
const TARGET: ObjectId = ObjectId(2);

/// 16 × 10 open tiles.
pub(super) fn open() -> String {
    "................\n".repeat(10)
}

/// The launches of the run so far: (tick, from, to, lands_at).
pub(super) fn launches(t: &TestSim) -> Vec<(Tick, Vec2, Vec2, Tick)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::ProjectileLaunched { from, to, lands_at, .. } => Some((*tick, from, to, lands_at)),
            _ => None,
        })
        .collect()
}

/// The blasts of the run so far: (tick, centre, radius).
pub(super) fn blasts(t: &TestSim) -> Vec<(Tick, Vec2, f32)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::Blast { at, radius, .. } => Some((*tick, at, radius)),
            _ => None,
        })
        .collect()
}

/// The HP damage `id` took in each hit of the run so far: (tick, damage).
pub(super) fn hits_on(t: &TestSim, id: ObjectId) -> Vec<(Tick, f32)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::Hit { target, damage, .. } if target == id => Some((*tick, damage)),
            _ => None,
        })
        .collect()
}

/// Runs until the first launch, and returns its tick.
pub(super) fn until_launched(t: &mut TestSim) -> Tick {
    while launches(t).is_empty() {
        assert!(t.sim().tick() < 200, "nothing was launched\n{}", t.ascii(None));
        t.step();
    }
    t.sim().tick()
}

fn current(t: &TestSim, id: ObjectId) -> Option<OrderKind> {
    let orders = t.sim().object(id).unwrap().orders.as_ref().unwrap();
    orders.current.as_ref().map(|active| active.order.kind)
}

/// The flight. An Attack Ground 256 su east of the thrower: the projectile leaves from its
/// centre at the end of Firing, flies 32 ticks, and its blast hits the Peacekeeper of player 2 standing there with its
/// share less its FullArmor, all of it inside the circle. The store holds the projectile just as long; the order goes
/// on past the blast, as an Attack Ground keeps firing, and the next grenade leaves a cycle after the first.
#[test]
fn a_shot_at_four_grid_units_lands_32_ticks_after_it_leaves() {
    let _grenadier = grenadier(GRENADE);
    let from = Vec2::new(200.0, 320.0);
    let at = from + Vec2::new(256.0, 0.0);
    let mut t = ScenarioBuilder::new(&open()).start();
    t.without_auto_targeting()
        .spawn_unit_at(1, ObjectKind::Guard, P1, from)
        .spawn_unit_at(1, ObjectKind::Peacekeeper, P2, at)
        .order_at(2, P1, &[SHOOTER], OrderKind::AttackGround(at), false);
    let launched = until_launched(&mut t);
    assert_eq!(flight_ticks(from, at, Some(8.0)), 32);
    assert_eq!(launches(&t), [(launched, from, at, launched + 32)]);
    assert_eq!(t.sim().projectiles().len(), 1);
    t.run_until(launched + 31);
    assert_eq!(t.sim().projectiles().len(), 1, "still in flight");
    assert!(blasts(&t).is_empty());
    t.step();
    assert_eq!(blasts(&t), [(launched + 32, at, 40.0)]);
    assert!(t.sim().projectiles().is_empty());
    let peacekeeper = ObjectKind::Peacekeeper.def();
    // The Peacekeeper, a light infantry circle of radius 13.5, wholly inside: its FullArmor is its PointArmor.
    let share = 100.0 * (PI * 13.5 * 13.5 / (PI * 40.0 * 40.0));
    assert_eq!(hits_on(&t, TARGET), [(launched + 32, share - peacekeeper.armor.point)]);
    let cycle = GRENADE.aim_ticks + GRENADE.firing_ticks + GRENADE.cooldown_ticks + GRENADE.reload_ticks;
    t.run_until(launched + cycle);
    assert_eq!(current(&t, SHOOTER), Some(OrderKind::AttackGround(at)), "it goes on");
    assert_eq!(launches(&t).len(), 2, "the next grenade");
}

/// Dodging. The thrower's Attack locks where the Peacekeeper stood at the end of its Aiming;
/// the Peacekeeper walks off as the grenade leaves, and the blast lands behind it.
#[test]
fn a_target_that_walks_off_is_clear_when_it_lands() {
    let _grenadier = grenadier(GRENADE);
    let from = Vec2::new(200.0, 320.0);
    let stood = from + Vec2::new(256.0, 0.0);
    let mut t = ScenarioBuilder::new(&open()).start();
    t.without_auto_targeting()
        .spawn_unit_at(1, ObjectKind::Guard, P1, from)
        .spawn_unit_at(1, ObjectKind::Peacekeeper, P2, stood)
        .order_at(2, P1, &[SHOOTER], OrderKind::Attack(TARGET), false);
    let launched = until_launched(&mut t);
    assert_eq!(launches(&t)[0].2, stood, "locked where it stood");
    let away = Target::Point(Vec2::new(1000.0, 320.0));
    t.order_at(launched + 1, P2, &[TARGET], OrderKind::Move(away), false)
        .run_until(launched + 32);
    assert_eq!(blasts(&t), [(launched + 32, stood, 40.0)]);
    assert!(t.pos(2).x - stood.x > 40.0 + 13.5, "clear of the circle: {}", t.pos(2));
    assert_eq!(hits_on(&t, TARGET), []);
    assert_eq!(t.sim().object(TARGET).unwrap().hp, ObjectKind::Peacekeeper.def().max_hp);
}

/// Hidden information, in the sim: player 2 throws a grenade at the ground over player 1's
/// Hideout, which player 2 can't see. The Hideout takes 100 − 6 × 5026.5 / 572.6 ≈ 47.3, and the thrower, which player
/// 1 doesn't see, is revealed to player 1 at the blast, not before, for the reveal's 24 ticks. Player 2 still sees
/// nothing of the Hideout.
#[test]
fn a_blast_over_a_hidden_hideout_reveals_the_thrower_to_its_owner() {
    let _grenadier = grenadier(GRENADE);
    let mut t = ScenarioBuilder::new(&open())
        .faction(P1, Faction::Syndicate)
        .spawn(ObjectKind::Hideout, Some(P1), SpawnAt::Tile(TilePos::new(8, 4)))
        .start();
    let hideout = t.sim().objects().next().unwrap().id;
    let centre = t.sim().object(hideout).unwrap().pos;
    let shooter = ObjectId(hideout.0 + 1);
    t.without_auto_targeting()
        .spawn_unit_at(1, ObjectKind::Guard, P2, centre - Vec2::new(64.0 + 180.0, 0.0))
        .order_at(2, P2, &[shooter], OrderKind::AttackGround(centre), false);
    // Stopped as it throws: the test grenade's cycle (40 ticks) is shorter than the reveal (48), and a second throw
    // would reveal it again.
    let launched = until_launched(&mut t);
    t.order_at(launched + 1, P2, &[shooter], OrderKind::Stop, false);
    let revealed = |t: &TestSim| t.sim().vision().player(P1).unwrap().is_revealed(shooter);
    t.run_until(t.sim().projectiles()[0].lands_at - 1);
    assert!(!revealed(&t), "not before the blast");
    t.step();
    assert_eq!(blasts(&t).len(), 1);
    let [(_, taken)] = hits_on(&t, hideout)[..] else {
        panic!("one hit on the Hideout");
    };
    assert_eq!((taken * 10.0).round(), 473.0, "{taken}");
    assert!(revealed(&t), "revealed at the blast");
    let hideout_object = t.sim().object(hideout).unwrap().clone();
    assert!(!t.sim().is_visible(P2, &hideout_object));
    t.run(48);
    assert!(!revealed(&t), "for 48 ticks");
}

/// The thrower is removed as its grenade flies: the blast still hits the Peacekeeper, and reveals no one.
#[test]
fn a_grenade_lands_after_its_thrower_is_gone() {
    let _grenadier = grenadier(GRENADE);
    let from = Vec2::new(200.0, 320.0);
    let at = from + Vec2::new(200.0, 0.0);
    let mut t = ScenarioBuilder::new(&open()).start();
    t.without_auto_targeting()
        .spawn_unit_at(1, ObjectKind::Guard, P1, from)
        .spawn_unit_at(1, ObjectKind::Peacekeeper, P2, at)
        .order_at(2, P1, &[SHOOTER], OrderKind::Attack(TARGET), false);
    let launched = until_launched(&mut t);
    t.debug_at(launched + 1, DebugCommand::Remove { id: SHOOTER }).run(1);
    assert!(t.sim().object(SHOOTER).is_none());
    let p = t.sim().projectiles()[0].clone();
    assert_eq!((p.shooter, p.target), (SHOOTER, Some(TARGET)));
    t.run_until(p.lands_at);
    assert_eq!(hits_on(&t, TARGET).len(), 1);
    assert!(!t.sim().vision().player(P2).unwrap().is_revealed(SHOOTER));
}

/// The hits of the run so far: (tick, attacker, target).
fn hits(t: &TestSim) -> Vec<(Tick, ObjectId, ObjectId)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::Hit { attacker, target, .. } => Some((*tick, attacker, target)),
            _ => None,
        })
        .collect()
}

/// Player 1's thrower attacks player 2's Peacekeeper, which stands in a scrum with one of player 1's own Peacekeepers
/// and a neutral one (light infantry circles 27 su across, 1 su apart): the grenade, locked on the enemy, lands on all
/// three, each a hit of the thrower's, and the thrower's own unit loses HP to it.
#[test]
fn a_grenade_into_its_own_melee_damages_its_own_units() {
    let _grenadier = grenadier(GRENADE);
    let from = Vec2::new(200.0, 320.0);
    let enemy = from + Vec2::new(256.0, 0.0);
    let (own, neutral) = (ObjectId(3), ObjectId(4));
    let mut t = ScenarioBuilder::new(&open()).start();
    t.without_auto_targeting()
        .spawn_unit_at(1, ObjectKind::Guard, P1, from)
        .spawn_unit_at(1, ObjectKind::Peacekeeper, P2, enemy)
        .spawn_unit_at(1, ObjectKind::Peacekeeper, P1, enemy + Vec2::new(28.0, 0.0))
        .debug_at(
            1,
            DebugCommand::Spawn {
                kind: ObjectKind::Peacekeeper,
                owner: None,
                at: SpawnAt::Point(enemy - Vec2::new(0.0, 28.0)),
                orientation: Default::default(),
            },
        )
        .order_at(2, P1, &[SHOOTER], OrderKind::Attack(TARGET), false);
    until_launched(&mut t);
    let lands_at = t.sim().projectiles()[0].lands_at;
    t.run_until(lands_at);
    assert_eq!(blasts(&t), [(lands_at, enemy, 40.0)]);
    let struck = [TARGET, own, neutral].map(|id| (lands_at, SHOOTER, id));
    assert_eq!(
        hits(&t),
        struck,
        "the enemy, the thrower's own unit and the neutral one"
    );
    let own_unit = t.sim().object(own).unwrap();
    assert_eq!(own_unit.owner, Some(P1));
    assert!(own_unit.hp < ObjectKind::Peacekeeper.def().max_hp, "{:?}", own_unit.hp);
}

/// Friendly fire hits the attacker itself: a thrower that attacks the ground 20 su from its centre, inside its own
/// round Silhouette (41 su across), takes its blast's share of the overlap, as any object there would, and reveals
/// itself to no one. Keeping on at the spot, it kills itself with its sixth grenade (120 HP over a hit of about 24).
#[test]
fn a_grenade_at_its_own_feet_hits_the_thrower() {
    let _grenadier = grenadier(GRENADE);
    let from = Vec2::new(200.0, 320.0);
    let at = from + Vec2::new(20.0, 0.0);
    let mut t = ScenarioBuilder::new(&open()).start();
    t.without_auto_targeting()
        .spawn_unit_at(1, ObjectKind::Guard, P1, from)
        .order_at(2, P1, &[SHOOTER], OrderKind::AttackGround(at), false);
    until_launched(&mut t);
    let lands_at = t.sim().projectiles()[0].lands_at;
    t.run_until(lands_at);
    // The lens where the blast and the Guard's circle cross.
    let (inside, total) = crate::combat::area::covered(at, 40.0, &crate::shape::Shape::circle(from, 20.5));
    let guard = ObjectKind::Guard.def();
    let fraction = inside / total;
    let share = 100.0 * (inside / (PI * 40.0 * 40.0));
    assert!(fraction > 0.9 && fraction < 1.0, "{fraction}");
    assert_eq!(hits(&t), [(lands_at, SHOOTER, SHOOTER)]);
    assert_eq!(
        hits_on(&t, SHOOTER),
        [(
            lands_at,
            share - crate::combat::full_armor(guard.armor.point, guard.area()) * fraction
        )]
    );
    assert!(!revealed_to(&t, P1, SHOOTER) && !revealed_to(&t, P2, SHOOTER));
    while t.sim().object(SHOOTER).is_some() {
        assert!(t.sim().tick() < lands_at + 200, "it never died");
        t.step();
    }
    assert_eq!(hits_on(&t, SHOOTER).len(), 6, "its sixth grenade");
}

/// The reveal: player 2's thrower (a Range of 8 grid units), 8 grid units off, beyond the sight of 7 of either side's
/// infantry, attacks the ground under player 1's Peacekeeper, which it doesn't see either. In one
/// game the Peacekeeper walks off as the grenade leaves: the blast damages nothing, and the thrower is never revealed
/// to player 1, nor seen, though it goes on throwing at the empty spot. In the other it stays: the thrower is revealed
/// at the blast, and not before, at the throw or in flight.
#[test]
fn a_grenade_dodged_from_the_fog_reveals_nothing() {
    let _grenadier = grenadier(crate::defs::AttackAttrs { range: 8.0, ..GRENADE });
    let (walker, thrower) = (ObjectId(1), ObjectId(2));
    let stands = Vec2::new(200.0, 320.0);
    let play = |dodge: bool| {
        let mut t = ScenarioBuilder::new(&open()).start();
        t.without_auto_targeting()
            .spawn_unit_at(1, ObjectKind::Peacekeeper, P1, stands)
            .spawn_unit_at(1, ObjectKind::Guard, P2, stands + Vec2::new(512.0, 0.0))
            .order_at(2, P2, &[thrower], OrderKind::AttackGround(stands), false);
        let launched = until_launched(&mut t);
        if dodge {
            let away = Target::Point(Vec2::new(40.0, 320.0));
            t.order_at(launched + 1, P1, &[walker], OrderKind::Move(away), false);
        }
        let lands_at = t.sim().projectiles()[0].lands_at;
        assert_eq!(lands_at, launched + 64, "512 su at 8 su a tick");
        while t.sim().tick() < lands_at {
            let tick = t.sim().tick();
            assert!(
                !revealed_to(&t, P1, thrower),
                "not at the throw, nor in flight: tick {tick}"
            );
            t.step();
        }
        assert_eq!(blasts(&t).len(), 1);
        t
    };
    let stayed = play(false);
    assert_eq!(hits_on(&stayed, walker).len(), 1);
    assert!(revealed_to(&stayed, P1, thrower), "revealed at the blast");

    let mut dodged = play(true);
    assert_eq!(hits(&dodged), [], "the blast damaged nothing");
    let cycle = GRENADE.aim_ticks + GRENADE.firing_ticks + GRENADE.cooldown_ticks + GRENADE.reload_ticks;
    for _ in 0..3 * cycle {
        assert!(!revealed_to(&dodged, P1, thrower), "tick {}", dodged.sim().tick());
        let shooter = dodged.sim().object(thrower).unwrap();
        assert!(!dodged.sim().is_visible(P1, shooter), "unseen");
        dodged.step();
    }
    assert!(blasts(&dodged).len() >= 3, "it threw on: {:?}", blasts(&dodged));
    assert_eq!(hits(&dodged), [], "at the empty spot");
}

/// Whether `id` is revealed to `player` (`vision::reveal`).
fn revealed_to(t: &TestSim, player: PlayerId, id: ObjectId) -> bool {
    t.sim().vision().player(player).unwrap().is_revealed(id)
}

/// The removal path: a projectile aimed at an object that leaves the game no longer names it, and still lands where
/// it was locked.
#[test]
fn a_projectile_forgets_its_target_and_flies_on() {
    let mut store = vec![Projectile {
        shooter: ObjectId(1),
        owner: Some(P1),
        target: Some(ObjectId(7)),
        from: Vec2::ZERO,
        to: Vec2::new(100.0, 0.0),
        lands_at: 20,
        damage: 100.0,
        radius: 40.0,
        domain: TargetDomain::Ground,
        homing: None,
        burst: None,
        blight: None,
    }];
    forget(&mut store, &[ObjectId(3), ObjectId(9)]);
    assert_eq!(store[0].target, Some(ObjectId(7)));
    forget(&mut store, &[ObjectId(1), ObjectId(7)]);
    assert_eq!((store[0].shooter, store[0].target), (ObjectId(1), None));
}

/// The flight takes the straight distance over the speed, rounded up to whole ticks; none without
/// a speed, or to the shooter's own centre.
#[test]
fn the_flight_is_the_distance_over_the_speed_rounded_up() {
    let o = Vec2::new(10.0, 10.0);
    assert_eq!(flight_ticks(o, o + Vec2::new(256.0, 0.0), Some(8.0)), 32);
    assert_eq!(flight_ticks(o, o + Vec2::new(256.5, 0.0), Some(8.0)), 33);
    assert_eq!(flight_ticks(o, o + Vec2::new(30.0, 40.0), Some(10.0)), 5);
    assert_eq!(flight_ticks(o, o, Some(8.0)), 0);
    assert_eq!(flight_ticks(o, o + Vec2::X, None), 0);
}

/// The goldens' guard (Director's note 4): the store is hashed and serialized only while it holds a projectile. A sim
/// with none hashes and saves as one from before the store existed; one with a projectile differs, and loads back.
#[test]
fn the_store_counts_only_while_a_projectile_flies() {
    let _grenadier = grenadier(GRENADE);
    let from = Vec2::new(200.0, 320.0);
    let mut t = ScenarioBuilder::new(&open()).start();
    t.without_auto_targeting()
        .spawn_unit_at(1, ObjectKind::Guard, P1, from)
        .order_at(
            2,
            P1,
            &[SHOOTER],
            OrderKind::AttackGround(from + Vec2::new(150.0, 0.0)),
            false,
        );
    let json = |t: &TestSim| serde_json::to_value(t.sim()).unwrap();
    assert!(json(&t).get("projectiles").is_none());
    until_launched(&mut t);
    let saved = json(&t);
    assert_eq!(saved["projectiles"].as_array().map(Vec::len), Some(1));
    let loaded: crate::sim::Sim = serde_json::from_value(saved).unwrap();
    assert_eq!(loaded.state_hash(), t.sim().state_hash());
    assert_eq!(loaded.projectiles(), t.sim().projectiles());
}

/// A single-target projectile, the test dart, at a Peacekeeper of player 2 standing 256 su east: it leaves from the
/// shooter's centre at the end of Firing, flies 16 ticks, and lands where the Peacekeeper stood at the end of Aiming, a
/// blast of radius 0 there, hitting the Peacekeeper with its Damage less its PointArmor.
#[test]
fn a_missile_hits_the_unit_at_the_spot() {
    let _dart = grenadier(DART);
    let from = Vec2::new(200.0, 320.0);
    let at = from + Vec2::new(256.0, 0.0);
    let mut t = ScenarioBuilder::new(&open()).start();
    t.without_auto_targeting()
        .spawn_unit_at(1, ObjectKind::Guard, P1, from)
        .spawn_unit_at(1, ObjectKind::Peacekeeper, P2, at)
        .order_at(2, P1, &[SHOOTER], OrderKind::Attack(TARGET), false);
    let launched = until_launched(&mut t);
    assert_eq!(launches(&t), [(launched, from, at, launched + 16)]);
    t.run_until(launched + 16);
    assert_eq!(blasts(&t), [(launched + 16, at, 0.0)]);
    let peacekeeper = ObjectKind::Peacekeeper.def();
    assert_eq!(hits_on(&t, TARGET), [(launched + 16, 20.0 - peacekeeper.armor.point)]);
}

/// `systems/combat.md > DoublyDisjointed`. The Peacekeeper walks off as the dart leaves: it lands behind it, and hits
/// nothing.
#[test]
fn a_target_that_walks_off_dodges_the_missile() {
    let _dart = grenadier(DART);
    let from = Vec2::new(200.0, 320.0);
    let stood = from + Vec2::new(256.0, 0.0);
    let mut t = ScenarioBuilder::new(&open()).start();
    t.without_auto_targeting()
        .spawn_unit_at(1, ObjectKind::Guard, P1, from)
        .spawn_unit_at(1, ObjectKind::Peacekeeper, P2, stood)
        .order_at(2, P1, &[SHOOTER], OrderKind::Attack(TARGET), false);
    let launched = until_launched(&mut t);
    let away = Target::Point(Vec2::new(900.0, 320.0));
    t.order_at(launched + 1, P2, &[TARGET], OrderKind::Move(away), false)
        .run_until(launched + 16);
    assert_eq!(blasts(&t), [(launched + 16, stood, 0.0)]);
    assert!(t.pos(2).x - stood.x > 12.0, "off the spot: {}", t.pos(2));
    assert_eq!(hits_on(&t, TARGET), []);
}

/// Whoever owns them (the module docs' placeholder: TailDisjointed's rule): an Attack Ground on the spot of one of the
/// shooter's own Peacekeepers hits the Peacekeeper, and never the shooter itself.
#[test]
fn a_missile_hits_whatever_stands_at_the_spot_whoever_owns_it() {
    let _dart = grenadier(DART);
    let from = Vec2::new(200.0, 320.0);
    let at = from + Vec2::new(256.0, 0.0);
    let mut t = ScenarioBuilder::new(&open()).start();
    t.without_auto_targeting()
        .spawn_unit_at(1, ObjectKind::Guard, P1, from)
        .spawn_unit_at(1, ObjectKind::Peacekeeper, P1, at)
        .order_at(2, P1, &[SHOOTER], OrderKind::AttackGround(at), false);
    let launched = until_launched(&mut t);
    t.run_until(launched + 16);
    let peacekeeper = ObjectKind::Peacekeeper.def();
    assert_eq!(hits_on(&t, TARGET), [(launched + 16, 20.0 - peacekeeper.armor.point)]);
    assert_eq!(hits_on(&t, SHOOTER), []);
}

mod bursts;
