//! The Cults' units in combat, with their own numbers, through the gate: a debug-spawned Militant
//! (`factions/cults/units/militant.md`) fights a Peacekeeper to a result, and the Gunner
//! (`factions/cults/units/gunner.md`), the first kind of the design with a MinRange, never fires at a target nearer
//! than 2 grid units (`systems/controls/command_behaviors.md > AttackingObject > Target inside MinRange`,
//! `systems/controls/behaviors.md > BaseAutoTargeting > Targets inside MinRange`). It backs off from such a target, to
//! MinRange + 1 grid unit, and fails its Attack with a `SimEvent::TargetTooClose` once it can't back off further. So it
//! does from a location it is ordered to attack (`systems/controls/command_behaviors.md > AttackingLocation`), failing
//! with a `SimEvent::LocationTooClose`. A Gunner that can't move at all fails at once: `sc_sim::orders`' tests, since
//! none can yet, so it needs a test def.
//!
//! Every test runs under the invariants of `TestSim`.

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{ObjectId, ObjectKind, OrderKind, PlayerId, SimEvent, Tick, Vec2, gu};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
/// A LightInfantry's radius (`systems/units.md > Unit > Silhouette`): the Militant's, the Gunner's and the
/// Peacekeeper's.
const HALF: f32 = sc_sim::defs::LIGHT_INFANTRY_DIAMETER / 2.0;
/// `factions/cults/units/gunner.md > AttackAttributes`.
const RANGE_GU: f32 = 5.0;
/// `factions/cults/units/gunner.md > AttackAttributes`: "MinRange: 2".
const MIN_RANGE_GU: f32 = 2.0;
/// `systems/controls/command_behaviors.md > AttackingObject > Target inside MinRange`: the back-off distance, every
/// unit's: 3 grid units for the Gunner.
const BACK_OFF_GU: f32 = MIN_RANGE_GU + 1.0;

/// 16 × 10 open tiles.
fn open() -> String {
    "................\n".repeat(10)
}

/// The HP damage `id` took in each hit of the run so far.
fn hits_on(t: &TestSim, id: ObjectId) -> Vec<f32> {
    let hit = |(_, e): &(Tick, SimEvent)| match *e {
        SimEvent::Hit { target, damage, .. } if target == id => Some(damage),
        _ => None,
    };
    t.events().iter().filter_map(hit).collect()
}

/// The ticks of `attacker`'s attacks on `target` so far.
fn attacks(t: &TestSim, attacker: ObjectId, target: ObjectId) -> Vec<Tick> {
    let attack = |(tick, e): &(Tick, SimEvent)| match *e {
        SimEvent::Attacked {
            attacker: a, target: b, ..
        } if a == attacker && b == target => Some(*tick),
        _ => None,
    };
    t.events().iter().filter_map(attack).collect()
}

/// The distance from `a`'s centre to `b`'s edge (`systems/combat.md > Range Measurement`), both side by side on a row.
fn distance(t: &TestSim, a: ObjectId, b: ObjectId) -> f32 {
    let pos = |id| t.sim().object(id).expect("alive").pos;
    pos(a).distance(pos(b)) - HALF
}

fn current(t: &TestSim, id: ObjectId) -> Option<OrderKind> {
    let orders = t.sim().object(id).expect("alive").orders.as_ref().expect("a unit");
    orders.current.as_ref().map(|active| active.order.kind)
}

/// A debug-spawned Militant fights a Peacekeeper to a result. Player 1's Militant and player
/// 2's Peacekeeper, debug-spawned 3 grid units apart, within both their Ranges of 4, take each other by auto-targeting.
/// The Militant's 4 damage loses 1 to the Peacekeeper's PointArmor, 3 a shot, one every 20 ticks; the Peacekeeper's 8
/// meet no armour, one shot every 32 ticks, and its sixth takes the Militant's 45 HP. The Militant dies; the
/// Peacekeeper stands, with 50 HP less what the Militant's shots took, and nothing else hit it.
#[test]
fn a_militant_fights_a_peacekeeper_to_a_result() {
    let (militant, peacekeeper) = (ObjectId(1), ObjectId(2));
    let at = Vec2::new(300.0, 320.0);
    let mut t = ScenarioBuilder::new(&open()).start();
    t.spawn_unit_at(1, ObjectKind::Militant, P1, at)
        .spawn_unit_at(1, ObjectKind::Peacekeeper, P2, at + Vec2::new(HALF + gu(3.0), 0.0))
        .run_until(1);
    assert_eq!(distance(&t, militant, peacekeeper), gu(3.0));
    while t.sim().object(militant).is_some() && t.sim().object(peacekeeper).is_some() {
        assert!(t.sim().tick() < 400, "no result\n{}", t.ascii(None));
        t.step();
    }
    let died: Vec<(ObjectId, ObjectKind)> = (t.events().iter())
        .filter_map(|(_, e)| match *e {
            SimEvent::Died { id, kind, .. } => Some((id, kind)),
            _ => None,
        })
        .collect();
    assert_eq!(died, [(militant, ObjectKind::Militant)]);
    assert_eq!(hits_on(&t, militant), [8.0; 6], "six shots of 8, no armour");
    let taken = hits_on(&t, peacekeeper);
    assert!(
        taken.len() >= 4 && taken.iter().all(|&damage| damage == 3.0),
        "{taken:?}"
    );
    let hp = t.sim().object(peacekeeper).expect("it stands").hp;
    assert_eq!(hp, Some(75.0 - 3.0 * taken.len() as f32));
}

/// The Gunner ordered to attack a Peacekeeper of player 2 that hugs it, 16 su off (auto-targeting off: the Peacekeeper
/// doesn't fight back). `systems/controls/command_behaviors.md > AttackingObject > Target inside MinRange`: it walks
/// straight away from the Peacekeeper, never firing while it is within 2 grid units, its Attack order running all the
/// while; then it stops within its Range and fires, and its shot takes 14 less the Peacekeeper's PointArmor 1. It
/// fires from MinRange + 1 grid unit, 3 grid units off. Its order engages the Peacekeeper again in the tick after its
/// last step (the order step runs before the movement step), and its attack sequence starts then: its hit lands at the
/// end of its Firing, Aim 18 + Firing 2 ticks on (`factions/cults/units/gunner.md > AttackAttributes`,
/// `systems/combat.md > AttackPhase`). It stands while it attacks, one shot every Aim + Firing + Cooldown 14 +
/// Reload 14, 48 ticks.
#[test]
fn a_gunner_backs_off_from_a_target_inside_its_min_range_then_fires() {
    let (gunner, target) = (ObjectId(1), ObjectId(2));
    let start = Vec2::new(400.0, 320.0);
    let mut t = ScenarioBuilder::new(&open()).start();
    t.without_auto_targeting()
        .spawn_unit_at(1, ObjectKind::Gunner, P1, start)
        .spawn_unit_at(
            1,
            ObjectKind::Peacekeeper,
            P2,
            start + Vec2::new(2.0 * HALF + 16.0, 0.0),
        )
        .order_at(2, P1, &[gunner], OrderKind::Attack(target), false)
        .run_until(2);
    assert!(distance(&t, gunner, target) < gu(MIN_RANGE_GU));
    let mut last_step = 0;
    while attacks(&t, gunner, target).is_empty() {
        assert!(t.sim().tick() < 240, "it never fired\n{}", t.ascii(None));
        let before = distance(&t, gunner, target);
        let was = t.sim().object(gunner).unwrap().pos;
        t.step();
        if t.sim().object(gunner).unwrap().pos != was {
            last_step = t.sim().tick();
        }
        assert_eq!(
            current(&t, gunner),
            Some(OrderKind::Attack(target)),
            "tick {}",
            t.sim().tick()
        );
        if before < gu(MIN_RANGE_GU) {
            let x = t.sim().object(gunner).unwrap().pos.x;
            assert!(x <= start.x, "tick {}: away from the Peacekeeper", t.sim().tick());
        }
    }
    let fired = distance(&t, gunner, target);
    assert!(
        (gu(MIN_RANGE_GU)..=gu(RANGE_GU)).contains(&fired),
        "fired across a gap of {fired}"
    );
    assert!(
        (fired - gu(BACK_OFF_GU)).abs() < 1.0,
        "from MinRange + 1 grid unit: {fired}"
    );
    let stood = t.sim().object(gunner).unwrap().pos;
    assert!(stood.x < start.x && stood.y == start.y, "straight back: {stood}");
    assert_eq!(hits_on(&t, target), [13.0], "14 less PointArmor 1");
    let first = last_step + 18 + 2;
    assert_eq!(attacks(&t, gunner, target), [first], "Aim + Firing after its last step");
    t.run(120);
    assert_eq!(t.sim().object(gunner).unwrap().pos, stood, "it stands while it attacks");
    assert_eq!(
        attacks(&t, gunner, target),
        [first, first + 48, first + 96],
        "one shot every 48 ticks"
    );
}

/// `systems/controls/command_behaviors.md > AttackingObject > Target inside MinRange`. The Gunner stands with its back
/// to the map's west edge, and a Peacekeeper of player 2 hugs it from the east (auto-targeting off). Ordered to attack
/// it, the Gunner backs off as far as the edge lets it, and fails the order there with a `SimEvent::TargetTooClose`,
/// its one feedback; it never fires, and stays where it stopped.
#[test]
fn a_cornered_gunner_fails_its_attack_with_target_too_close() {
    let (gunner, target) = (ObjectId(1), ObjectId(2));
    let start = Vec2::new(HALF + 4.0, 320.0);
    let mut t = ScenarioBuilder::new(&open()).start();
    t.without_auto_targeting()
        .spawn_unit_at(1, ObjectKind::Gunner, P1, start)
        .spawn_unit_at(1, ObjectKind::Peacekeeper, P2, start + Vec2::new(2.0 * HALF + 8.0, 0.0))
        .order_at(2, P1, &[gunner], OrderKind::Attack(target), false)
        .run_until(2);
    let too_close = |t: &TestSim| -> Vec<(Tick, SimEvent)> {
        let failed = |(_, e): &&(Tick, SimEvent)| matches!(e, SimEvent::TargetTooClose { .. });
        t.events().iter().filter(failed).cloned().collect()
    };
    while too_close(&t).is_empty() {
        assert!(t.sim().tick() < 400, "it never gave up\n{}", t.ascii(None));
        assert_eq!(
            current(&t, gunner),
            Some(OrderKind::Attack(target)),
            "tick {}",
            t.sim().tick()
        );
        t.step();
    }
    let failed = too_close(&t);
    assert_eq!(failed.len(), 1, "{failed:?}");
    assert_eq!(failed[0].1, SimEvent::TargetTooClose { unit: gunner, target });
    assert_eq!(current(&t, gunner), None, "the order ended");
    assert!(distance(&t, gunner, target) < gu(MIN_RANGE_GU));
    let stood = t.sim().object(gunner).unwrap().pos;
    assert!(
        stood.x < start.x && stood.y == start.y,
        "it backed straight off: {stood}"
    );
    t.run(80);
    assert_eq!(attacks(&t, gunner, target), [] as [Tick; 0]);
    assert_eq!(t.sim().object(gunner).unwrap().pos, stood);
    assert_eq!(too_close(&t).len(), 1);
}

/// `systems/controls/behaviors.md > BaseAutoTargeting > Targets inside MinRange`: an idle Gunner, with a Peacekeeper
/// of player 2 hugging it and
/// another 3 grid units off, beyond its MinRange and within its Range, both on Hold, picks the far one, though the near
/// one is closer, and never fires at the near one.
#[test]
fn an_idle_gunner_skips_an_enemy_inside_its_min_range() {
    let (gunner, near, far) = (ObjectId(1), ObjectId(2), ObjectId(3));
    let at = Vec2::new(400.0, 320.0);
    let mut t = ScenarioBuilder::new(&open()).start();
    t.spawn_unit_at(1, ObjectKind::Gunner, P1, at)
        .spawn_unit_at(1, ObjectKind::Peacekeeper, P2, at + Vec2::new(2.0 * HALF + 8.0, 0.0))
        .spawn_unit_at(
            1,
            ObjectKind::Peacekeeper,
            P2,
            at + Vec2::new(0.0, 2.0 * HALF + gu(3.0)),
        )
        .order_at(2, P2, &[near, far], OrderKind::Hold, false)
        .run_until(32);
    let engaged = t.sim().object(gunner).expect("alive").attack.as_ref().unwrap().target;
    assert_eq!(engaged, Some(far));
    assert_eq!(attacks(&t, gunner, near), [] as [Tick; 0]);
    assert!(!attacks(&t, gunner, far).is_empty());
}

/// The ticks of `attacker`'s shots at the ground at `at` so far: its TailDisjointed shots there that found nothing at
/// the spot (`SimEvent::Missed`, aimed at no object).
fn shots_at_the_ground(t: &TestSim, attacker: ObjectId, at: Vec2) -> Vec<Tick> {
    let shot = |(tick, e): &(Tick, SimEvent)| match *e {
        SimEvent::Missed {
            attacker: a,
            target: None,
            to,
            ..
        } if a == attacker && to == at => Some(*tick),
        _ => None,
    };
    t.events().iter().filter_map(shot).collect()
}

/// The distance from a unit's centre to the point `at` (`systems/combat.md > Range Measurement`).
fn reach(t: &TestSim, id: ObjectId, at: Vec2) -> f32 {
    at.distance(t.sim().object(id).expect("alive").pos)
}

/// `systems/controls/command_behaviors.md > AttackingLocation` is the same as AttackingObject, MinRange included
/// (`systems/controls/command_behaviors.md > AttackingObject > Target inside MinRange`, an Attack's own code). The
/// Gunner ordered to attack the ground 52 su off its centre walks straight away from the point, never firing while it
/// does, its order running all the while; then it fires at the point from MinRange + 1 grid unit, 3 grid units off, and
/// stands there firing again and again.
#[test]
fn a_gunner_backs_off_from_a_location_inside_its_min_range_then_fires() {
    let gunner = ObjectId(1);
    let start = Vec2::new(400.0, 320.0);
    let at = start + Vec2::new(HALF + 40.0, 0.0);
    let mut t = ScenarioBuilder::new(&open()).start();
    t.spawn_unit_at(1, ObjectKind::Gunner, P1, start)
        .order_at(2, P1, &[gunner], OrderKind::AttackGround(at), false)
        .run_until(2);
    assert!(reach(&t, gunner, at) < gu(MIN_RANGE_GU));
    let mut x = start.x;
    while shots_at_the_ground(&t, gunner, at).is_empty() {
        assert!(t.sim().tick() < 240, "it never fired\n{}", t.ascii(None));
        t.step();
        assert_eq!(
            current(&t, gunner),
            Some(OrderKind::AttackGround(at)),
            "tick {}",
            t.sim().tick()
        );
        let now = t.sim().object(gunner).unwrap().pos.x;
        assert!(now <= x, "tick {}: away from the point", t.sim().tick());
        x = now;
    }
    let fired = reach(&t, gunner, at);
    assert!(
        (fired - gu(BACK_OFF_GU)).abs() < 1.0,
        "from MinRange + 1 grid unit: {fired}"
    );
    let stood = t.sim().object(gunner).unwrap().pos;
    assert!(stood.x < start.x && stood.y == start.y, "straight back: {stood}");
    t.run(120);
    assert_eq!(t.sim().object(gunner).unwrap().pos, stood, "it stands while it fires");
    assert!(shots_at_the_ground(&t, gunner, at).len() >= 3);
    assert_eq!(current(&t, gunner), Some(OrderKind::AttackGround(at)));
}

/// `systems/controls/command_behaviors.md > AttackingObject > Target inside MinRange` for a location. The Gunner stands
/// with its back to the map's west edge, and is ordered to attack the ground 8 su off its edge. It backs off as far as
/// the edge lets it, and gives the order up there with a `SimEvent::LocationTooClose`, its one feedback; it never
/// fires, and stays where it stopped.
#[test]
fn a_cornered_gunner_gives_up_its_attack_ground_with_target_too_close() {
    let gunner = ObjectId(1);
    let start = Vec2::new(HALF + 4.0, 320.0);
    let at = start + Vec2::new(HALF + 8.0, 0.0);
    let mut t = ScenarioBuilder::new(&open()).start();
    t.spawn_unit_at(1, ObjectKind::Gunner, P1, start)
        .order_at(2, P1, &[gunner], OrderKind::AttackGround(at), false)
        .run_until(2);
    let too_close = |t: &TestSim| -> Vec<(Tick, SimEvent)> {
        let failed = |(_, e): &&(Tick, SimEvent)| {
            matches!(e, SimEvent::TargetTooClose { .. } | SimEvent::LocationTooClose { .. })
        };
        t.events().iter().filter(failed).cloned().collect()
    };
    while too_close(&t).is_empty() {
        assert!(t.sim().tick() < 400, "it never gave up\n{}", t.ascii(None));
        assert_eq!(
            current(&t, gunner),
            Some(OrderKind::AttackGround(at)),
            "tick {}",
            t.sim().tick()
        );
        t.step();
    }
    let failed = too_close(&t);
    assert_eq!(failed.len(), 1, "{failed:?}");
    assert_eq!(failed[0].1, SimEvent::LocationTooClose { unit: gunner, at });
    assert_eq!(current(&t, gunner), None, "the order ended");
    assert!(reach(&t, gunner, at) < gu(MIN_RANGE_GU));
    let stood = t.sim().object(gunner).unwrap().pos;
    assert!(
        stood.x < start.x && stood.y == start.y,
        "it backed straight off: {stood}"
    );
    t.run(80);
    assert_eq!(shots_at_the_ground(&t, gunner, at), [] as [Tick; 0]);
    assert_eq!(t.sim().object(gunner).unwrap().pos, stood);
    assert_eq!(too_close(&t).len(), 1);
}
