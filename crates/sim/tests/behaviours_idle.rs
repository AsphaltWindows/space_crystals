//! Units acting on their own (`systems/controls/behaviors.md > BaseAutoTargeting`, `> HoldingPosition`): an idle
//! unit acquires an enemy within its SightRange by the design's priority, chases it within IdleLeashDistance and
//! returns to where it stood; a unit on Hold Position attacks what its weapon reaches and never moves; a unit on a
//! Move doesn't engage; nobody picks its own side or nobody's units.

use sc_sim::defs::HEAVY_INFANTRY_DIAMETER;
use sc_sim::orders::Auto;
use sc_sim::testing::{ScenarioBuilder, TestSim, at_reach};
const IDLE_LEASH_GU: f32 = sc_sim::tuning::orders::BUILTIN.idle_leash_gu;
use sc_sim::{
    Command, DebugCommand, MoveStatus, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId, Reject, Shape,
    SimConfig, SimEvent, SpawnAt, Target, Tick, Vec2, gu,
};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const PK: ObjectKind = ObjectKind::Peacekeeper; // round, 4.5 su per frame, Range 3, Sight 7
const GUARD: ObjectKind = ObjectKind::Guard; // round, 4.5 su per frame, Range 4, Sight 7

const GUARD_HALF: f32 = 18.0; // half a Guard's Silhouette, su
const PK_HALF: f32 = 12.0; // half a Peacekeeper's Silhouette, su
/// A target's edge this far inside a unit's acquisition reach.
const INSIDE_SU: f32 = 18.0;

/// Where the centre of a target of half-width `half` stands east of `from`, its edge `margin` su inside the
/// acquisition reach of a unit of `kind` at `from` (outside it for a negative `margin`).
fn ahead_of(kind: ObjectKind, from: Vec2, margin: f32, half: f32) -> Vec2 {
    at_reach(kind, from, Vec2::X, margin) + v(half, 0.0)
}

/// A target's edge this far outside it.
const OUTSIDE_SU: f32 = 4.0;

/// 40 × 16 open tiles: 2560 × 1024 su.
const OPEN: &str = "
    ........................................
    ........................................
    ........................................
    ........................................
    ........................................
    ........................................
    ........................................
    ........................................
    ........................................
    ........................................
    ........................................
    ........................................
    ........................................
    ........................................
    ........................................
    ........................................
";

fn v(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

fn id(n: u32) -> ObjectId {
    ObjectId(n)
}

fn pos(t: &TestSim, n: u32) -> Vec2 {
    t.sim().object(id(n)).expect("exists").pos
}

fn is_idle(t: &TestSim, n: u32) -> bool {
    t.sim().object(id(n)).unwrap().orders.as_ref().unwrap().is_idle()
}

/// What the unit's attack engages.
fn target(t: &TestSim, n: u32) -> Option<ObjectId> {
    t.sim().object(id(n)).unwrap().attack.as_ref().unwrap().target
}

fn auto(t: &TestSim, n: u32) -> Auto {
    t.sim().object(id(n)).unwrap().orders.as_ref().unwrap().auto
}

fn gap(t: &TestSim, a: u32, b: u32) -> f32 {
    let shape = |n| Shape::of(t.sim().object(id(n)).expect("exists"));
    shape(a).gap(&shape(b))
}

fn attack_ticks(t: &TestSim, attacker: u32) -> Vec<Tick> {
    t.events()
        .iter()
        .filter(|(_, e)| matches!(e, SimEvent::Attacked { attacker: a, .. } if *a == id(attacker)))
        .map(|&(tick, _)| tick)
        .collect()
}

fn teleport(t: &mut TestSim, tick: Tick, n: u32, to: Vec2) {
    t.debug_at(tick, DebugCommand::SetPosition { id: id(n), pos: to });
}

/// The ticks a walker of `speed` su a tick (its MaxSpeed) takes to walk `distance` su from the start of its stride
/// (`systems/units.md > StrideMovement`, the default stride: a cycle of 16 ticks covering 16 × `speed`, its ticks
/// 0.1 (four of them), 0.025 (four), 0.1 (four) and 0.025 (four) of it).
fn stride_ticks(distance: f32, speed: f32) -> Tick {
    const SHARES: [f32; 16] = [
        0.1, 0.1, 0.1, 0.1, 0.025, 0.025, 0.025, 0.025, 0.1, 0.1, 0.1, 0.1, 0.025, 0.025, 0.025, 0.025,
    ];
    let mut walked = 0.0;
    for tick in 1..10_000 {
        walked += 16.0 * speed * SHARES[(tick - 1) as usize % 16];
        if walked >= distance - 1.0 / 64.0 {
            return tick;
        }
    }
    panic!("{distance} su not walked in 10000 ticks");
}

/// `> Active during Idle`, the brief's chase and leash return: an idle Guard acquires an enemy Guard in its acquisition
/// reach but out of range, which walks away as fast as it follows. Where it stood when it acquired the enemy is its
/// IdleOrigin. Once it is farther than IdleLeashDistance (4 grid units) from there it disengages and walks back,
/// without looking for targets on the way, and stands on the IdleOrigin again.
#[test]
fn an_idle_unit_chases_within_its_leash_and_returns() {
    let origin = v(300.0, 500.0);
    let mut t = ScenarioBuilder::new(OPEN).start();
    // A gap of 220 su: beyond Range (192); its edge 238 su from the centre, within the reach (256).
    t.spawn_unit_at(1, GUARD, P1, origin)
        .spawn_unit_at(1, GUARD, P2, ahead_of(GUARD, origin, INSIDE_SU, GUARD_HALF))
        .order_at(2, P2, &[id(2)], OrderKind::Move(Target::Point(v(2400.0, 500.0))), false);
    t.run_until(2);
    assert_eq!(target(&t, 1), Some(id(2)), "acquired in its first tick");
    assert!(matches!(auto(&t, 1), Auto::Engaging { origin: at, .. } if at == origin));
    assert!(is_idle(&t, 1), "it has no order all the while");
    let mut farthest = 0.0_f32;
    let mut turned_at = None;
    let mut crossed_at = None;
    while t.status(1) != MoveStatus::Arrived {
        assert!(t.sim().tick() < 400, "it never came back\n{}", t.ascii(None));
        t.step();
        farthest = farthest.max((pos(&t, 1).x - origin.x).abs());
        if crossed_at.is_none() && farthest > gu(IDLE_LEASH_GU) {
            crossed_at = Some(t.sim().tick());
        }
        if turned_at.is_none() && auto(&t, 1) == Auto::Returning {
            turned_at = Some(t.sim().tick());
            assert_eq!(target(&t, 1), None, "disengaged");
        }
    }
    // A Guard walks 4.5 su a frame on average (144 su a second), its longest step 0.1 of the stride's 72 su cycle
    // (7.2 su): the step that takes it past 256 su east is followed by the tick that turns it around. Measured east
    // only: how it turns round (a curve or on the spot) is not this test's point.
    assert!(
        farthest > gu(IDLE_LEASH_GU) && farthest <= gu(IDLE_LEASH_GU) + 7.2,
        "one step past the leash: {farthest}"
    );
    assert_eq!(
        turned_at,
        crossed_at.map(|tick| tick + 1),
        "the tick after it is past the leash it turns"
    );
    assert_eq!(pos(&t, 1), origin, "back on its IdleOrigin");
    // The tick that turns it around is the first of its turn: it faces east and turns between strides, by the Guard's
    // TurnRate of 8 pi a second (a quarter pi a frame, 4 frames for the half turn), the 4th also its first step back
    // (`systems/units.md > StrideMovement`). The way back takes that tick's step and the strides after it, so
    // 2 ticks come before the first of the stride's ticks.
    let back = 2 + stride_ticks(farthest, 4.5);
    assert_eq!(t.sim().tick(), turned_at.unwrap() + back);
    assert_eq!(attack_ticks(&t, 1), [] as [Tick; 0], "the enemy was never in range");
    t.run(50);
    assert_eq!(pos(&t, 1), origin, "the enemy is out of sight by now");
    assert_eq!(auto(&t, 1), Auto::default());
}

/// `> Active during Idle`: An Agent (round, 6 su per tick) outruns the idle Guard that goes for it: once it is out
/// of the Guard's reach the Guard stops where it is, and doesn't walk back.
#[test]
fn a_target_that_leaves_sight_leaves_the_idle_unit_where_it_is() {
    let origin = v(300.0, 500.0);
    let mut t = ScenarioBuilder::new(OPEN).start();
    // A gap of 220 su: beyond Range (192); its edge 238 su from the centre, within the reach (256).
    t.spawn_unit_at(1, GUARD, P1, origin)
        .spawn_unit_at(1, ObjectKind::Agent, P2, ahead_of(GUARD, origin, INSIDE_SU, GUARD_HALF))
        .order_at(2, P2, &[id(2)], OrderKind::Move(Target::Point(v(2400.0, 500.0))), false);
    t.run_until(2);
    assert_eq!(target(&t, 1), Some(id(2)));
    t.run_until(120);
    assert_eq!(target(&t, 1), None);
    assert_eq!(auto(&t, 1), Auto::default());
    let stopped = pos(&t, 1);
    assert!(
        stopped.x > origin.x && stopped.distance(origin) < gu(IDLE_LEASH_GU),
        "{stopped}"
    );
    assert_eq!(t.status(1), MoveStatus::Idle, "it stopped, and didn't go back");
    t.run(50);
    assert_eq!(pos(&t, 1), stopped);
}

/// `> Active during HoldPosition`, `> HoldingPosition`: a unit on Hold Position never moves. It attacks an enemy
/// within its weapon's range, turning to face it, and disengages at once when the enemy leaves that range, though
/// it still sees it.
#[test]
fn a_unit_on_hold_attacks_what_it_reaches_and_never_moves() {
    let at = v(300.0, 500.0);
    let enemy_at = |reach: f32| at + v(0.0, reach + PK_HALF);
    let mut t = ScenarioBuilder::new(OPEN).start();
    t.spawn_unit_at(1, PK, P1, at)
        .spawn_unit_at(1, PK, P2, enemy_at(206.0))
        .order_at(2, P1, &[id(1)], OrderKind::Hold, false)
        .order_at(2, P2, &[id(2)], OrderKind::Hold, false);
    t.run_until(80);
    assert!(t.sim().is_visible(P1, t.sim().object(id(2)).unwrap()));
    assert_eq!(target(&t, 1), None, "in sight, out of range: nothing to do");
    assert_eq!(attack_ticks(&t, 1), [] as [Tick; 0]);
    // In range: it turns south and fires.
    teleport(&mut t, 81, 2, enemy_at(186.0));
    t.run_until(81);
    assert_eq!(target(&t, 1), Some(id(2)));
    t.run_until(120);
    assert_eq!(attack_ticks(&t, 1), [86, 118]);
    let unit = t.sim().object(id(1)).unwrap();
    assert!(
        (unit.facing - std::f32::consts::FRAC_PI_2).abs() < 1e-6,
        "{}",
        unit.facing
    );
    // Out of range again: it lets go, and stays.
    teleport(&mut t, 121, 2, enemy_at(198.0));
    t.run_until(121);
    assert_eq!(target(&t, 1), None, "disengaged in the same tick");
    t.run_until(400);
    assert_eq!(attack_ticks(&t, 1), [86, 118]);
    assert_eq!(pos(&t, 1), at, "it never moved");
    assert_eq!(
        pos(&t, 2),
        enemy_at(198.0),
        "nor did the other Peacekeeper, out of its own range all along"
    );
    assert!(!is_idle(&t, 1), "Hold never completes");
}

/// `> Target Selection Priority`: among the enemies in sight (all of them threaten a ground unit here), the one
/// needing the least rotation from the unit's facing, then the closest.
#[test]
fn an_idle_unit_picks_by_rotation_then_by_distance() {
    let at = v(600.0, 500.0);
    let scene = |kind: ObjectKind, enemies: &[Vec2]| {
        let mut t = ScenarioBuilder::new(OPEN).start();
        t.spawn_unit_at(1, kind, P1, at);
        for &offset in enemies {
            t.spawn_unit_at(1, PK, P2, at + offset);
        }
        // The enemies hold, so that they stay where they are.
        let held: Vec<ObjectId> = (2..2 + enemies.len() as u32).map(id).collect();
        t.order_at(2, P2, &held, OrderKind::Hold, false);
        t.run_until(2);
        t
    };
    // The unit faces east. One enemy is near, to the north; one is farther, due east: the one ahead.
    let t = scene(PK, &[v(0.0, -100.0), v(200.0, 0.0)]);
    assert_eq!(target(&t, 1), Some(id(3)), "the least rotation");
    // Both due east: the nearer one, whatever their ids.
    let t = scene(PK, &[v(220.0, 0.0), v(150.0, 0.0)]);
    assert_eq!(target(&t, 1), Some(id(3)), "the closest");
    let t = scene(PK, &[v(150.0, 0.0), v(220.0, 0.0)]);
    assert_eq!(target(&t, 1), Some(id(2)));
    // In its reach but out of range counts too (a Guard, whose reach is its sight part): the unit goes for it.
    let mut t = scene(GUARD, &[ahead_of(GUARD, Vec2::ZERO, INSIDE_SU, PK_HALF)]);
    assert_eq!(target(&t, 1), Some(id(2)));
    t.run(10);
    assert!(pos(&t, 1).x > at.x);
    // Beyond its reach (its edge 272 su from the centre, the reach 268), though player 1 sees it through a scout:
    // nothing.
    let mut t = ScenarioBuilder::new(OPEN).start();
    t.spawn_unit_at(1, PK, P1, at)
        .spawn_unit_at(1, PK, P2, ahead_of(PK, at, -OUTSIDE_SU, PK_HALF))
        .spawn_unit_at(1, PK, P1, at + v(284.0, 280.0))
        .order_at(2, P2, &[id(2)], OrderKind::Hold, false)
        .order_at(2, P1, &[id(3)], OrderKind::Hold, false);
    t.run_until(30);
    assert!(t.sim().is_visible(P1, t.sim().object(id(2)).unwrap()));
    assert_eq!((target(&t, 1), pos(&t, 1)), (None, at));
}

/// `systems/combat.md > ValidTarget`: automatic target picking never chooses the unit's own side or nobody's
/// objects, and a Move is pure movement (`> Not active during`: Move): the unit passes an enemy without a shot and
/// engages it once it has arrived and is idle.
#[test]
fn own_and_neutral_units_are_never_picked_and_a_move_doesnt_engage() {
    let mut t = ScenarioBuilder::new(OPEN).start();
    t.spawn_unit_at(1, PK, P1, v(300.0, 500.0))
        .spawn_unit_at(1, GUARD, P1, v(400.0, 500.0))
        .debug_at(
            1,
            DebugCommand::Spawn {
                kind: GUARD,
                owner: None,
                at: SpawnAt::Point(v(300.0, 600.0)),
                orientation: Default::default(),
            },
        );
    t.run_until(60);
    assert_eq!((target(&t, 1), target(&t, 2), target(&t, 3)), (None, None, None));
    assert_eq!(
        t.events()
            .iter()
            .filter(|(_, e)| matches!(e, SimEvent::Attacked { .. }))
            .count(),
        0
    );

    // An enemy Peacekeeper holds 197 su off the Peacekeeper's way; the Peacekeeper walks past it and on.
    let mut t = ScenarioBuilder::new(OPEN).start();
    t.spawn_unit_at(1, PK, P1, v(300.0, 500.0))
        .spawn_unit_at(1, PK, P2, v(700.0, 697.0))
        .order_at(2, P2, &[id(2)], OrderKind::Hold, false)
        .order_at(2, P1, &[id(1)], OrderKind::Move(Target::Point(v(890.0, 500.0))), false);
    t.run_until(2);
    while t.status(1) != MoveStatus::Arrived {
        t.step();
        assert_eq!(target(&t, 1), None, "tick {}", t.sim().tick());
    }
    let arrived = t.sim().tick();
    assert_eq!(attack_ticks(&t, 1), [] as [Tick; 0]);
    // The Peacekeeper is in the Guard's Range for the ticks 66 to 113 (a shot every 32 ticks: Aim 4, Firing 2, Cooldown
    // 4, Reload 22, `factions/gdo/units/peacekeeper.md`). The first lands in tick 81; the second would land in 113, the
    // walker's last tick in Range, and a walker mid-stride is 14.4 su off the locked spot after 2 ticks of Firing,
    // clear of its 12 su half width: a miss. One hit, as measured.
    assert_eq!(attack_ticks(&t, 2).len(), 1, "the Guard shot at it as it passed");
    // Arrived and idle, with the Guard in its reach: it turns on it by itself.
    t.run(60);
    assert_eq!(target(&t, 1), Some(id(2)));
    assert!(attack_ticks(&t, 1).first().is_some_and(|&first| first > arrived));
    assert!(gap(&t, 1, 2) <= gu(4.0));
}

/// `DebugCommand::SetAutoTargeting`: with auto-targeting off nobody acquires a target, idle or on Hold; an Attack
/// order works as ever; and turned on again, the units pick their fight.
#[test]
fn the_debug_switch_turns_auto_targeting_off_and_on() {
    let mut t = ScenarioBuilder::new(OPEN).start();
    t.without_auto_targeting()
        .spawn_unit_at(1, PK, P1, v(300.0, 500.0))
        .spawn_unit_at(1, GUARD, P2, v(450.0, 500.0))
        .spawn_unit_at(1, PK, P1, v(300.0, 600.0))
        .order_at(2, P1, &[id(3)], OrderKind::Hold, false);
    t.run_until(100);
    assert!(!t.sim().auto_targeting());
    assert_eq!(
        t.events()
            .iter()
            .filter(|(_, e)| matches!(e, SimEvent::Attacked { .. }))
            .count(),
        0
    );
    t.order_at(101, P1, &[id(1)], OrderKind::Attack(id(2)), false)
        .run_until(110);
    assert_eq!(attack_ticks(&t, 1), [106]);
    assert_eq!(attack_ticks(&t, 2), [] as [Tick; 0], "the Guard doesn't fight back");
    t.debug_at(111, DebugCommand::SetAutoTargeting { on: true })
        .run_until(140);
    assert!(t.sim().auto_targeting());
    // The Peacekeeper's aim is 4 ticks; the Guard's is 3, but it turns half a circle to face west, at 45 degrees a
    // tick: 4 ticks as well. Its second shot follows its 24-tick cycle.
    assert_eq!(attack_ticks(&t, 2), [116, 140], "now it does");
    assert_eq!(attack_ticks(&t, 3), [116], "and so does the unit on Hold");

    // A debug command like the others: a game without them ignores it.
    let real = TestSim::with_config(ScenarioBuilder::new(OPEN).build(), SimConfig::default());
    let off = PlayerCommand {
        player: P1,
        command: Command::Debug(DebugCommand::SetAutoTargeting { on: false }),
    };
    assert_eq!(real.sim().validate(&off), Err(Reject::DebugDisabled));
    assert!(real.sim().auto_targeting());
}

/// How many of `attacker`'s hits landed on `target`.
fn hits_by(t: &TestSim, attacker: u32, target: u32) -> usize {
    let (attacker, target) = (id(attacker), id(target));
    let hit =
        |e: &SimEvent| matches!(e, SimEvent::Hit { attacker: a, target: b, .. } if *a == attacker && *b == target);
    t.events().iter().filter(|(_, e)| hit(e)).count()
}

/// The enemy recorded as having hit unit `n` (`Object::attacked_by`).
fn record(t: &TestSim, n: u32) -> Option<ObjectId> {
    t.sim().object(id(n)).unwrap().attacked_by
}

/// Steps `t` to the tick of `attacker`'s first hit on `target`.
fn first_hit(t: &mut TestSim, attacker: u32, target: u32) -> Tick {
    while hits_by(t, attacker, target) == 0 {
        assert!(t.sim().tick() < 200, "never hit\n{}", t.ascii(None));
        t.step();
    }
    t.sim().tick()
}

/// A Rocketman's distance from a Guard's edge when it shoots from beyond the Guard's acquisition reach (6 grid units:
/// SightRange 7 less 1) yet within its own Range (7) and the Guard's sight (7), where a Peacekeeper's Range of 3
/// doesn't reach.
const SHOT_FROM_BEYOND_SU: f32 = 380.0;

/// `> Responding to attack while idle` (and 2): a Rocketman on Hold Position hits an idle Guard whose edge is 380 su
/// from its centre, within its Range (448 su) but beyond the Guard's acquisition reach (the Rocketman's edge 386 su
/// from the Guard's centre, in its sight of 448, the reach 384). The hit is recorded until the Guard's next turn, whose
/// scan acquires the Peacekeeper. The Guard charges, the Rocketman kept 380 su ahead of it, out of its Range, and it
/// chases to IdleLeashDistance from where it stood, then walks back there.
#[test]
fn an_idle_guard_shot_from_beyond_its_reach_charges_within_its_leash_and_returns() {
    let origin = v(300.0, 500.0);
    let ahead = |at: Vec2| at + v(18.0 + SHOT_FROM_BEYOND_SU, 0.0);
    let mut t = ScenarioBuilder::new(OPEN).start();
    t.spawn_unit_at(1, GUARD, P1, origin)
        .spawn_unit_at(1, ObjectKind::Rocketman, P2, ahead(origin))
        .order_at(2, P2, &[id(2)], OrderKind::Hold, false);
    first_hit(&mut t, 2, 1);
    assert_eq!(record(&t, 1), Some(id(2)), "recorded as it hits");
    assert_eq!(target(&t, 1), None, "beyond the reach");
    t.step();
    assert_eq!(record(&t, 1), None, "gone after the scan");
    assert_eq!(target(&t, 1), Some(id(2)), "acquired");
    assert!(matches!(auto(&t, 1), Auto::Engaging { origin: at, answering: true, .. } if at == origin));
    let mut farthest = 0.0_f32;
    while t.status(1) != MoveStatus::Arrived {
        assert!(t.sim().tick() < 400, "it never came back\n{}", t.ascii(None));
        let next = t.sim().tick() + 1;
        let to = ahead(pos(&t, 1));
        teleport(&mut t, next, 2, to);
        t.step();
        farthest = farthest.max(pos(&t, 1).distance(origin));
    }
    assert!(
        farthest > gu(IDLE_LEASH_GU) && farthest <= gu(IDLE_LEASH_GU) + 5.0,
        "{farthest}"
    );
    assert_eq!(pos(&t, 1), origin, "back on its IdleOrigin");
    assert_eq!(attack_ticks(&t, 1), [] as [Tick; 0], "never in range");
}

/// `> Responding to attack while idle`: a unit with an auto-acquired target keeps it. An idle Guard
/// fighting an enemy Guard in its reach keeps it when a Rocketman hits it from beyond its reach.
#[test]
fn an_engaged_unit_keeps_its_target_when_another_enemy_hits_it() {
    let origin = v(600.0, 500.0);
    let mut t = ScenarioBuilder::new(OPEN).start();
    t.spawn_unit_at(1, GUARD, P1, origin)
        .spawn_unit_at(1, GUARD, P2, origin + v(HEAVY_INFANTRY_DIAMETER + 100.0, 0.0))
        .spawn_unit_at(
            1,
            ObjectKind::Rocketman,
            P2,
            origin - v(18.0 + SHOT_FROM_BEYOND_SU, 0.0),
        )
        .order_at(2, P2, &[id(2), id(3)], OrderKind::Hold, false);
    first_hit(&mut t, 3, 1);
    assert_eq!(record(&t, 1), None, "engaged: no record");
    t.step();
    assert_eq!(target(&t, 1), Some(id(2)), "kept");
    assert!(matches!(auto(&t, 1), Auto::Engaging { answering: false, .. }));
}

/// `> Responding to attack while idle` is idle's only: a Guard on Hold Position and one on an AttackMove, which a
/// Rocketman hits from beyond their reach, don't answer it; the first doesn't move, the second goes on its way.
#[test]
fn units_on_hold_or_attack_moving_dont_answer_a_hit() {
    let origin = v(300.0, 500.0);
    let mut t = ScenarioBuilder::new(OPEN).start();
    t.spawn_unit_at(1, GUARD, P1, origin)
        .spawn_unit_at(
            1,
            ObjectKind::Rocketman,
            P2,
            origin + v(18.0 + SHOT_FROM_BEYOND_SU, 0.0),
        )
        .order_at(2, P1, &[id(1)], OrderKind::Hold, false)
        .order_at(2, P2, &[id(2)], OrderKind::Hold, false);
    first_hit(&mut t, 2, 1);
    t.run(60);
    assert_eq!(
        (pos(&t, 1), target(&t, 1), record(&t, 1)),
        (origin, None, None),
        "on Hold"
    );
    let goal = v(2300.0, 900.0);
    let mut t = ScenarioBuilder::new(OPEN).start();
    t.spawn_unit_at(1, GUARD, P1, v(2300.0, 100.0))
        // A Demolisher (Range 8, Sight 8, a direct hit) hits the walking Guard from beyond its reach of 6. A Rocketman
        // stands in no better: placed within its Range (420 su off) it fires, aims and cools down all the way, but its
        // missile is area damage that flies to where the Guard was and misses a walking target (measured: no hit in the
        // 110 ticks the Guard took to pass); at 480 su the Guard is out of its Range of 7.
        .spawn_unit_at(1, ObjectKind::Demolisher, P2, v(2300.0 - 18.0 - 480.0, 500.0))
        .order_at(2, P1, &[id(1)], OrderKind::AttackMove(goal), false)
        .order_at(2, P2, &[id(2)], OrderKind::Hold, false);
    // From the tick after its order: the Guard is spawned in tick 1 and ordered in tick 2.
    t.run_until(3);
    let moving = |t: &TestSim| {
        t.sim()
            .object(id(1))
            .unwrap()
            .orders
            .as_ref()
            .unwrap()
            .current
            .is_some()
    };
    assert!(moving(&t), "on its way");
    while moving(&t) {
        assert!(t.sim().tick() < 400, "never arrived\n{}", t.ascii(None));
        t.step();
        assert_eq!((target(&t, 1), record(&t, 1)), (None, None), "tick {}", t.sim().tick());
    }
    assert!(hits_by(&t, 2, 1) > 0, "hit on its way");
    assert!(pos(&t, 1).distance(goal) < 40.0, "it went its way: {}", pos(&t, 1));
}

/// Idle ground-only infantry (a Peacekeeper, TargetDomain Ground) bombed by a Hornet don't move: an attacker it can't
/// hit gets no response.
#[test]
fn idle_ground_only_infantry_bombed_from_the_air_dont_move() {
    let origin = v(600.0, 500.0);
    let mut t = ScenarioBuilder::new(OPEN).start();
    t.spawn_unit_at(1, PK, P1, origin)
        .spawn_unit_at(1, ObjectKind::Hornet, P2, origin + v(0.0, 300.0))
        .order_at(2, P2, &[id(2)], OrderKind::Attack(id(1)), false);
    first_hit(&mut t, 2, 1);
    for _ in 0..40 {
        t.step();
        assert_eq!(target(&t, 1), None, "tick {}", t.sim().tick());
        assert_eq!(pos(&t, 1), origin, "tick {}", t.sim().tick());
    }
}
