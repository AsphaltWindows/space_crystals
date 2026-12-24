//! Infantry walk in strides (`systems/units.md > StrideMovement`): a Peacekeeper's stride is the default one, a cycle
//! of 16 ticks covering MaxSpeed × 16 su in four parts of 4 ticks, the shares of its pattern. Its steps, its last step
//! trimmed to its goal, its turns only between strides, a blocked step, a stop mid-stride, a save mid-stride, its
//! contact step and its walk out of a Barracks' doorway. Every number comes from the Peacekeeper's defs.

use std::f32::consts::{FRAC_PI_4, PI};
use std::sync::LazyLock;

use sc_sim::defs::MovementAttrs;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Command, DebugCommand, MoveStatus, ObjectId, ObjectKind, OrderKind, PlayerId, ProductionCommand, Sim, SpawnAt,
    TickInputs, TilePos, Vec2,
};

use crate::unit_moves::{OPEN, P1, PK, move_to, mover, pos, run_to_arrival, v};

const P2: PlayerId = PlayerId(2);

/// A corridor one tile (64 su) wide and 16 long, y from 64 to 128.
const CORRIDOR: &str = "
    ~~~~~~~~~~~~~~~~
    ................
    ~~~~~~~~~~~~~~~~
";

/// The Peacekeeper's stride: the distance of a cycle (MaxSpeed × the cycle's ticks), the ticks of a cycle and the
/// pattern's shares of the distance, one a quarter of the cycle.
fn stride_of_peacekeeper() -> (f32, usize, Vec<f32>) {
    let MovementAttrs::Stride {
        max_speed,
        stride_cycle,
        stride_pattern,
        ..
    } = PK.def().unit.as_ref().expect("a unit").movement
    else {
        panic!("a Peacekeeper walks in strides");
    };
    let ticks = (stride_cycle * 32.0).round() as usize;
    (max_speed * ticks as f32, ticks, stride_pattern.shares().to_vec())
}

/// A Peacekeeper's exact steps over a cycle: the difference of the distances covered from the cycle's start at the
/// tick's two ends, each rounded to 1/64 su, the distance covered at a share of the cycle being the pattern's shares
/// summed over the quarters up to it (a quarter's share spread evenly over its ticks).
static STEPS: LazyLock<Vec<f32>> = LazyLock::new(|| {
    let (distance, ticks, shares) = stride_of_peacekeeper();
    let reached = |tick: usize| {
        let phase = tick as f32 / ticks as f32 * shares.len() as f32;
        let covered: f32 = (0..shares.len())
            .map(|part| shares[part] * (phase - part as f32).clamp(0.0, 1.0))
            .sum();
        (distance * covered * 64.0).round() / 64.0
    };
    (0..ticks).map(|tick| reached(tick + 1) - reached(tick)).collect()
});

/// The distance a whole cycle covers.
fn stride_length() -> f32 {
    stride_of_peacekeeper().0
}

/// The step from where it is in its cycle (a whole number of ticks into it).
fn step_at(phase: f32) -> f32 {
    STEPS[(phase * STEPS.len() as f32).round() as usize % STEPS.len()]
}

/// Unit #1, a Peacekeeper at `from`, ordered in tick 2 to `to`.
fn walker(map: &str, from: Vec2, to: Vec2) -> TestSim {
    let mut t = ScenarioBuilder::new(map).start();
    t.spawn_unit_at(1, PK, P1, from)
        .order_at(2, P1, &[ObjectId(1)], move_to(to), false);
    t
}

/// The rhythm: its first step in its first tick of moving, then each tick's step as the pattern gives it, exactly
/// [`STEPS`], a whole stride's distance every cycle exactly.
#[test]
fn a_peacekeeper_walks_its_stride_every_cycle() {
    let mut t = walker(OPEN, v(100.0, 100.0), v(900.0, 100.0));
    t.run(1);
    let mut steps = Vec::new();
    let cycle = STEPS.len();
    for _ in 0..2 * cycle {
        let from = pos(&t, 1);
        t.step();
        steps.push(pos(&t, 1).x - from.x);
        if t.sim().tick() as usize % cycle == 1 {
            let walked = pos(&t, 1).x - 100.0;
            assert_eq!(walked % stride_length(), 0.0, "tick {}: {walked}", t.sim().tick());
        }
    }
    for (i, step) in steps.iter().enumerate() {
        assert_eq!(*step, STEPS[i % cycle], "tick {}: {steps:?}", i + 2);
    }
    assert_eq!(pos(&t, 1).x, 100.0 + 2.0 * stride_length());
}

/// A goal a stride and 1 su off: the stride in ticks 2 to 17, and in tick 18 the first step trimmed to the last 1 su,
/// ending on the goal.
#[test]
fn the_last_step_is_trimmed_to_end_on_the_goal() {
    let goal = v(100.0 + stride_length() + 1.0, 100.0);
    let mut t = walker(OPEN, v(100.0, 100.0), goal);
    assert_eq!(run_to_arrival(&mut t, 1, 100), 18);
    assert_eq!(pos(&t, 1), goal);
    assert_eq!(mover(&t, 1).stride, 0.0, "standing, it sets off at its stride's start");
}

/// Unit `id`'s facing.
fn facing(t: &TestSim, id: u32) -> f32 {
    t.sim().object(ObjectId(id)).expect("exists").facing
}

/// Steps until unit #1 arrives on `goal`, at most `max_ticks`; returns the most it strayed from the line y = `y`.
fn walk_to_arrival(t: &mut TestSim, goal: Vec2, y: f32, max_ticks: u32) -> f32 {
    let mut off_line: f32 = 0.0;
    for _ in 0..max_ticks {
        let from = pos(t, 1);
        t.step();
        let tick = t.sim().tick();
        assert!(pos(t, 1) != from, "tick {tick}: it stood");
        off_line = off_line.max((pos(t, 1).y - y).abs());
        if mover(t, 1).status == MoveStatus::Arrived {
            assert_eq!(pos(t, 1), goal);
            return off_line;
        }
    }
    panic!("#1 didn't arrive within {max_ticks} ticks: {:?}", mover(t, 1));
}

/// `systems/units.md > StrideMovement > Rules` (Turning): standing, facing east, sent to a point straight behind it,
/// it turns on the spot: the angle to it (180°) is more than one tick's turn, the TurnRate's eighth turn (45°), so in
/// the order's tick and the next two it stands, turned 45° each, and in the fourth its last 45° turn is within a tick's
/// turn and it sets off at its stride's first step, straight back along its line with no loop.
#[test]
fn standing_sent_straight_behind_it_turns_on_the_spot() {
    let (from, goal) = (v(300.0, 300.0), v(100.0, 300.0));
    let mut t = walker(OPEN, from, goal);
    t.run(1);
    for turned in 1..4 {
        t.step();
        assert_eq!(pos(&t, 1), from, "tick {}: it stands, turning", t.sim().tick());
        assert!(
            (facing(&t, 1).abs() - FRAC_PI_4 * turned as f32).abs() < 1e-6,
            "tick {}: {}",
            t.sim().tick(),
            facing(&t, 1)
        );
    }
    t.step();
    assert_eq!(pos(&t, 1), from - v(STEPS[0], 0.0), "tick 5: its first step, west");
    assert!((facing(&t, 1).abs() - PI).abs() < 1e-6, "tick 5: {}", facing(&t, 1));
    assert_eq!(walk_to_arrival(&mut t, goal, 300.0, 200), 0.0, "no loop");
}

/// `systems/units.md > StrideMovement > Rules` (Turning): standing, facing east, sent to a point a little behind its
/// side (the angle to it about 99°, more than two turns of 45°), it only turns in the order's tick and the next, 45°
/// each, standing; in the third the angle left is within a tick's turn, it turns onto its goal and takes its stride's
/// first step straight along that heading, and walks on dead straight to the goal.
#[test]
fn standing_sent_a_little_behind_its_side_turns_twice_then_sets_off_on_its_heading() {
    let (from, goal) = (v(300.0, 300.0), v(268.0, 500.0));
    let mut t = walker(OPEN, from, goal);
    t.run(1);
    for turned in 1..3 {
        t.step();
        assert_eq!(pos(&t, 1), from, "tick {}: it stands, turning", t.sim().tick());
        assert!(
            (facing(&t, 1) - FRAC_PI_4 * turned as f32).abs() < 1e-6,
            "tick {}",
            t.sim().tick()
        );
    }
    t.step();
    let heading = (goal - from).to_angle();
    assert!((facing(&t, 1) - heading).abs() < 1e-6, "tick 4: it heads at its goal");
    // Each axis of a position is rounded to 1/64 su.
    assert!(
        pos(&t, 1).distance(from + (goal - from).normalize() * STEPS[0]) < 1.0 / 32.0,
        "tick 4: its first step along its heading: {}",
        pos(&t, 1)
    );
    for _ in 0..200 {
        t.step();
        assert!(
            (facing(&t, 1) - heading).abs() < 1e-6,
            "tick {}: it never turns again",
            t.sim().tick()
        );
        if mover(&t, 1).status == MoveStatus::Arrived {
            assert_eq!(pos(&t, 1), goal);
            return;
        }
    }
    panic!("#1 didn't arrive: {:?}", mover(&t, 1));
}

/// walking east, halfway through its stride (8/16 of its cycle:
/// its next steps 3.2 su, four times), sent back the way it came, it stops at once and turns in place: in ticks 10 to
/// 12 it stands, its stride back at its start, turning 45° a tick, and in tick 13 its last turn is within a tick's
/// turn and it sets off west at its stride's first step, straight back along its line.
#[test]
fn walking_sent_back_mid_stride_it_stops_and_turns_in_place() {
    let mut t = walker(OPEN, v(300.0, 300.0), v(700.0, 300.0));
    let goal = v(100.0, 300.0);
    t.order_at(10, P1, &[ObjectId(1)], move_to(goal), false);
    t.run(9);
    let at = pos(&t, 1);
    let walked: f32 = STEPS[..8].iter().sum();
    assert_eq!((at, mover(&t, 1).stride), (v(300.0 + walked, 300.0), 0.5));
    for _ in 0..3 {
        t.step();
        assert_eq!(
            (pos(&t, 1), mover(&t, 1).stride),
            (at, 0.0),
            "tick {}: it stands, turning",
            t.sim().tick()
        );
    }
    t.step();
    assert_eq!(pos(&t, 1), at - v(STEPS[0], 0.0), "tick 13: its first step, west");
    assert_eq!(walk_to_arrival(&mut t, goal, 300.0, 200), 0.0, "no loop");
}

/// `systems/units.md > StrideMovement > Rules` (Turning): walking east, 6/16 into its cycle (its next steps 0.8, 0.8
/// and 3.2 su), sent back the way it came, it stops in the tick the order takes over, with no step along its old line,
/// and turns in place as from standing: three ticks of 45°, then the last turn and its first step west in the fourth.
#[test]
fn walking_sent_back_three_eighths_into_its_stride_stops_at_once_and_turns_in_place() {
    let mut t = walker(OPEN, v(300.0, 300.0), v(700.0, 300.0));
    let goal = v(100.0, 300.0);
    t.order_at(8, P1, &[ObjectId(1)], move_to(goal), false);
    t.run(7);
    let at = pos(&t, 1);
    assert_eq!(mover(&t, 1).stride, 0.375);
    for _ in 0..3 {
        t.step();
        assert_eq!(
            (pos(&t, 1), mover(&t, 1).stride),
            (at, 0.0),
            "tick {}: it stands, turning",
            t.sim().tick()
        );
    }
    t.step();
    assert_eq!(pos(&t, 1), at - v(STEPS[0], 0.0), "tick 11: its first step, west");
    assert_eq!(walk_to_arrival(&mut t, goal, 300.0, 200), 0.0, "no loop");
}

/// A step that meets an enemy Peacekeeper in a corridor takes only its free part, and the stride's phase moves on all
/// the same, in that tick and the ticks after; a step cut to nothing stops the stride, its phase back at its start
/// (`systems/units.md > UnitCollision > Collision Response`).
#[test]
fn a_blocked_step_drops_its_blocked_part_and_the_rhythm_runs_on() {
    let mut t = walker(CORRIDOR, v(100.0, 96.0), v(900.0, 96.0));
    t.without_auto_targeting();
    t.spawn_unit_at(1, PK, P2, v(303.0, 96.0));
    t.run(1);
    let mut cut = None;
    for _ in 0..160 {
        let (from, phase) = (pos(&t, 1), mover(&t, 1).stride);
        t.step();
        let tick = t.sim().tick();
        let moved = pos(&t, 1).distance(from);
        let next = if moved == 0.0 {
            0.0
        } else {
            (phase + 1.0 / 16.0).fract()
        };
        assert!(
            (mover(&t, 1).stride - next).abs() < 1e-4,
            "tick {tick}: phase {} after {phase}",
            mover(&t, 1).stride
        );
        assert!(moved <= step_at(phase) + 1e-4, "tick {tick}: {moved}");
        if cut.is_none() && moved < step_at(phase) - 1e-3 {
            cut = Some(tick);
            assert!(
                pos(&t, 1).x <= 303.0 - 24.0 + 1e-3,
                "it stops against the enemy: {}",
                pos(&t, 1)
            );
        }
        if cut.is_some_and(|cut| tick >= cut + 3) {
            return;
        }
    }
    panic!("no step was cut: {}", pos(&t, 1));
}

/// Ordered to attack an enemy in range mid-stride, it stops at once: no step in the order's tick, and its stride back
/// at its start.
#[test]
fn a_walker_stops_to_attack_at_once_mid_stride() {
    let mut t = walker(OPEN, v(100.0, 100.0), v(900.0, 100.0));
    t.without_auto_targeting();
    t.spawn_unit_at(1, PK, P2, v(160.0, 160.0));
    t.order_at(8, P1, &[ObjectId(1)], OrderKind::Attack(ObjectId(2)), false);
    t.run(7);
    assert!((mover(&t, 1).stride - 0.375).abs() < 1e-5, "mid-stride");
    let at = pos(&t, 1);
    t.step();
    assert_eq!(pos(&t, 1), at, "no step in the order's tick");
    assert_eq!((mover(&t, 1).velocity, mover(&t, 1).stride), (Vec2::ZERO, 0.0));
}

/// A save mid-stride (JSON round trip) walks on with the same steps as the game it came from.
#[test]
fn a_save_mid_stride_walks_on_with_the_same_steps() {
    let mut t = walker(OPEN, v(100.0, 100.0), v(900.0, 100.0));
    t.run(7);
    assert!((mover(&t, 1).stride - 0.375).abs() < 1e-5, "mid-stride");
    let json = serde_json::to_string(t.sim()).unwrap();
    let mut loaded: Sim = serde_json::from_str(&json).unwrap();
    assert_eq!(&loaded, t.sim());
    for _ in 0..48 {
        let tick = t.sim().tick() + 1;
        t.step();
        let inputs: &TickInputs = &t.replay().inputs[tick as usize - 1];
        loaded.step(inputs);
        assert_eq!(loaded.state_hash(), t.sim().state_hash(), "tick {tick}");
        let at = loaded.object(ObjectId(1)).unwrap().pos;
        assert_eq!(at, pos(&t, 1), "tick {tick}");
    }
}

/// Head on into a standing enemy, it steps sideways by its own width over several ticks, each tick's part
/// its stride's step, the last part trimmed to end the contact step; then it walks on past the enemy. Its steps are
/// exact (multiples of 1/64 su), so it meets the enemy exactly at contact and one contact step takes it clear: every
/// sideways move of its walk to the goal is that one contact step's.
#[test]
fn a_walker_s_contact_step_takes_its_stride_s_steps() {
    let mut t = walker(OPEN, v(100.0, 300.0), v(600.0, 300.0));
    t.without_auto_targeting();
    t.spawn_unit_at(1, PK, P2, v(300.0, 300.0));
    t.run(1);
    let mut aside = Vec::new();
    for _ in 0..240 {
        let (from, phase) = (pos(&t, 1), mover(&t, 1).stride);
        t.step();
        let d = pos(&t, 1) - from;
        if d.x.abs() < 1e-4 && d.y != 0.0 {
            aside.push((d.y.abs(), step_at(phase)));
        }
        if pos(&t, 1).x > 400.0 {
            break;
        }
    }
    assert!(pos(&t, 1).x > 400.0, "past the enemy within 240 ticks: {}", pos(&t, 1));
    assert!(aside.len() > 1, "a contact step over several ticks: {aside:?}");
    let (last, whole) = aside.split_last().unwrap();
    for (part, step) in whole {
        assert!((part - step).abs() < 1e-4, "{aside:?}");
    }
    assert!(last.0 <= last.1 + 1e-4, "{aside:?}");
    let width: f32 = aside.iter().map(|(part, _)| part).sum();
    assert!(
        (width - sc_sim::defs::LIGHT_INFANTRY_DIAMETER).abs() < 1e-3,
        "{aside:?}"
    );
}

/// A Barracks' Peacekeeper without a rally point walks out of its doorway in strides: it appears at the middle of side
/// B (704, 320), steps its first step (exactly [`STEPS`]'s), then the rest of its radius, its second step trimmed, to
/// stand touching the side.
#[test]
fn a_barracks_peacekeeper_walks_out_of_its_doorway_in_strides() {
    let mut t = ScenarioBuilder::new(&vec![".".repeat(30); 16].join("\n"))
        .spawn(
            ObjectKind::DeploymentCenter,
            Some(P1),
            SpawnAt::Tile(TilePos::new(1, 1)),
        )
        .spawn(ObjectKind::Barracks, Some(P1), SpawnAt::Tile(TilePos::new(8, 4)))
        .start();
    t.debug_at(
        1,
        DebugCommand::SetResources {
            player: P1,
            crystals: 10_000,
            supplies: 0,
            alloys: 0,
            essence: 0,
            flux: 0,
        },
    );
    let train = Command::Production {
        objects: vec![ObjectId(2)],
        command: ProductionCommand::Train(PK),
    };
    t.at(1, P1, train);
    let unit = (0..400)
        .find_map(|_| {
            t.step();
            t.sim().objects().find(|o| o.kind == PK).map(|o| o.id)
        })
        .expect("a Peacekeeper made within 400 ticks");
    assert_eq!(t.sim().object(unit).unwrap().pos, v(704.0, 320.0));
    let mut walk = Vec::new();
    for _ in 0..5 {
        t.step();
        walk.push(t.sim().object(unit).unwrap().pos);
    }
    let radius = sc_sim::defs::LIGHT_INFANTRY_DIAMETER / 2.0;
    assert_eq!(walk[0], v(704.0 + STEPS[0], 320.0), "{walk:?}");
    assert!(
        STEPS[0] < radius && STEPS[0] + STEPS[1] > radius,
        "the scene's radius takes two steps"
    );
    assert_eq!(walk[1..], [v(704.0 + radius, 320.0); 4], "{walk:?}");
}

/// A walker 1.59 su short of a standing friend in its way takes the free part of its first step and ends that tick at
/// contact; its next step is cut to nothing, so it stops and, standing, turns 45° a tick towards the side (a quarter
/// turn, two ticks) and sets off sideways in the second (`systems/units.md > UnitCollision > Collision Response`,
/// item 3, and `> StrideMovement > Rules`).
#[test]
fn a_walker_closes_to_contact_with_a_standing_friend_then_steps_aside() {
    let mut t = walker(OPEN, v(100.0, 300.0), v(600.0, 300.0));
    t.spawn_unit_at(1, PK, P1, v(128.59, 300.0));
    t.run(2);
    assert!(
        pos(&t, 1).distance(v(101.59, 300.0)) < 1e-3,
        "at contact: {}",
        pos(&t, 1)
    );
    let mut stood = 0;
    loop {
        t.step();
        let at = pos(&t, 1);
        assert!(stood < 6, "no step aside within 6 ticks: {at}");
        if at.y != 300.0 {
            break;
        }
        assert!((at.x - 101.59).abs() < 1e-3, "it stands at contact: {at}");
        stood += 1;
    }
    assert!(stood >= 1, "it turns before it steps aside");
}

/// A walker less than 0.5 su short of a structure's face closes to contact with it in one step. It stands 0.4 su west
/// of the Barracks' west face (x 512), facing north, and is sent 11 su east, a point it can't stand on: the
/// destination moves to the nearest point where it is clear, against the face (`docs/movement.md > 6.4`,
/// Unreachable destinations). It turns a quarter in place, to face east (`systems/units.md > StrideMovement > Rules`,
/// Turning only between strides), and the first step of its stride, trimmed to 0.4 su, ends at contact: it arrives.
#[test]
fn a_walker_closes_to_contact_with_a_structure_s_face() {
    let mut t = ScenarioBuilder::new(&vec![".".repeat(30); 16].join("\n"))
        .spawn(ObjectKind::Barracks, Some(P1), SpawnAt::Tile(TilePos::new(8, 4)))
        .start();
    let start = v(498.1, 340.0);
    t.spawn_unit_at(1, PK, P1, start).run(1);
    t.face(2, -PI / 2.0)
        .order_at(2, P1, &[ObjectId(2)], move_to(v(509.5, 340.0)), false)
        .run(1);
    let mut turned = 0;
    while pos(&t, 2) == start {
        assert!(turned < 4, "it never stepped: facing {}", facing(&t, 2));
        t.step();
        turned += 1;
    }
    assert!(
        facing(&t, 2).abs() < 1e-6,
        "a quarter turn, to face east: {}",
        facing(&t, 2)
    );
    assert!(
        pos(&t, 2).distance(v(498.5, 340.0)) < 1e-3,
        "at contact: {}",
        pos(&t, 2)
    );
    assert_eq!(mover(&t, 2).status, MoveStatus::Arrived);
}

/// A wall across the middle of the map, open only at its top and bottom row: a walk across it bends round an end.
const WALL: &str = "
    .........~..........
    .........~..........
    .........~..........
    .........~..........
    .........~..........
    .........~..........
    .........~..........
    .........~..........
    .........~..........
    .........~..........
    ....................
";

/// `systems/units.md > StrideMovement > Rules` (Turning only between strides, Verification): a long walk round the end
/// of a wall changes its facing only at a stride's joint (the tick a cycle ends, or standing), and between joints goes
/// dead straight. Every tick that starts mid-stride leaves the facing as it was; the walk turns more than once.
#[test]
fn a_long_walk_changes_its_facing_only_at_joints() {
    let (from, goal) = (v(100.0, 100.0), v(1200.0, 100.0));
    let mut t = walker(WALL, from, goal);
    t.run(1);
    let mut turns = 0;
    let mut straight_ticks = 0;
    for _ in 0..600 {
        let (facing_before, phase) = (facing(&t, 1), mover(&t, 1).stride);
        t.step();
        let turned = (facing(&t, 1) - facing_before).abs() > 1e-6;
        turns += turned as u32;
        if phase != 0.0 {
            assert!(!turned, "tick {}: it turned mid-stride (phase {phase})", t.sim().tick());
            straight_ticks += 1;
        }
        if mover(&t, 1).status == MoveStatus::Arrived {
            assert_eq!(pos(&t, 1), goal);
            assert!(turns >= 2, "it bent round the wall: {turns} turns");
            assert!(straight_ticks > STEPS.len(), "it strode: {straight_ticks} ticks");
            return;
        }
    }
    panic!("#1 didn't arrive: {:?}", mover(&t, 1));
}

/// `systems/units.md > StrideMovement > Rules` (Turning only between strides, Verification): walking east 8 ticks into
/// its stride, a new order to a point straight north of it stops it in the tick the order takes over, with no further
/// step along its old line; the angle to its goal is 90°, so it stands turning 45° in that tick, and in the next its
/// last 45° turn is within a tick's turn and it takes its first step north, then walks on towards its new goal.
#[test]
fn a_new_order_mid_stride_stops_it_at_once_and_it_sets_off_to_the_new_goal() {
    let mut t = walker(OPEN, v(300.0, 300.0), v(900.0, 300.0));
    let walked: f32 = STEPS[..8].iter().sum();
    let goal = v(300.0 + walked, 100.0);
    t.order_at(10, P1, &[ObjectId(1)], move_to(goal), false);
    t.run(9);
    let at = pos(&t, 1);
    assert_eq!(at, v(300.0 + walked, 300.0));
    assert_eq!(mover(&t, 1).stride, 0.5, "mid-stride");
    t.step();
    assert_eq!(
        (pos(&t, 1), mover(&t, 1).stride),
        (at, 0.0),
        "tick 10: stopped, no step on its old line"
    );
    assert!(
        (facing(&t, 1) + FRAC_PI_4).abs() < 1e-6,
        "tick 10: turned 45° towards north"
    );
    t.step();
    assert_eq!(pos(&t, 1), at - v(0.0, STEPS[0]), "tick 11: its first step, north");
    assert!((facing(&t, 1) + 2.0 * FRAC_PI_4).abs() < 1e-6, "tick 11: facing north");
    assert_eq!(
        walk_to_arrival_at(&mut t, goal, at.x, 200),
        0.0,
        "straight to the new goal"
    );
}

/// Steps until unit #1 arrives on `goal`, at most `max_ticks`; returns the most it strayed from the line x = `x`.
fn walk_to_arrival_at(t: &mut TestSim, goal: Vec2, x: f32, max_ticks: u32) -> f32 {
    let mut off_line: f32 = 0.0;
    for _ in 0..max_ticks {
        t.step();
        off_line = off_line.max((pos(t, 1).x - x).abs());
        if mover(t, 1).status == MoveStatus::Arrived {
            assert_eq!(pos(t, 1), goal);
            return off_line;
        }
    }
    panic!("#1 didn't arrive within {max_ticks} ticks: {:?}", mover(t, 1));
}

/// `systems/units.md > StrideMovement > Rules` (Turning only between strides): a group of Peacekeepers sent through a
/// crowd of standing friends bumps, steps aside and detours, and not one of them ever changes its facing in a tick that
/// starts mid-stride unless its stride stopped in that tick.
#[test]
fn a_group_walking_into_a_crowd_never_turns_mid_stride() {
    let mut t = ScenarioBuilder::new(OPEN).start();
    let walkers: Vec<ObjectId> = (1..=12).map(ObjectId).collect();
    for i in 0..12u32 {
        t.spawn_unit_at(
            1,
            PK,
            P1,
            v(150.0 + 36.0 * (i % 4) as f32, 250.0 + 36.0 * (i / 4) as f32),
        );
    }
    for i in 0..12u32 {
        t.spawn_unit_at(
            1,
            PK,
            P1,
            v(600.0 + 30.0 * (i % 4) as f32, 250.0 + 30.0 * (i / 4) as f32),
        );
    }
    t.order_at(2, P1, &walkers, move_to(v(900.0, 300.0)), false);
    t.run(1);
    let mut strides = 0;
    for _ in 0..500 {
        let before: Vec<(f32, f32)> = (1..=12).map(|id| (facing(&t, id), mover(&t, id).stride)).collect();
        t.step();
        for (i, (facing_before, phase)) in before.into_iter().enumerate() {
            let id = i as u32 + 1;
            if phase != 0.0 {
                strides += 1;
                // A stride that stopped in this tick (its phase isn't the next one's) may turn and begin another.
                let carried_on = (mover(&t, id).stride - (phase + 1.0 / 16.0).fract()).abs() < 1e-4;
                assert!(
                    !carried_on || (facing(&t, id) - facing_before).abs() < 1e-6,
                    "tick {}: #{id} turned mid-stride (phase {phase}): {facing_before} to {}",
                    t.sim().tick(),
                    facing(&t, id)
                );
            }
        }
    }
    assert!(strides > 1000, "the group walked: {strides} walker ticks mid-stride");
}
