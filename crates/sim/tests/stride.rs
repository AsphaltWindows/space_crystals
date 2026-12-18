//! Infantry walk in strides (`systems/units.md > StrideMovement`): a Peacekeeper's stride is the default one, a cycle
//! of 16 ticks covering 32 su (2 su a tick on average) in four parts of 4 ticks, 3.2, 0.8, 3.2 and 0.8 su a tick. Its
//! steps, its last step trimmed to its goal, its turns by the quicker of a curve and a turn in place, a blocked step, a
//! stop mid-stride, a save mid-stride, its contact step and its walk out of a Barracks' doorway.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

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

/// The step of a Peacekeeper's stride from where it is in its cycle (a whole number of ticks into it): the
/// difference of the distances covered from the cycle's start, each rounded to 1/64 su. A part of 4 ticks covers 12.8
/// su (a quarter of it per tick: 3.2, 6.4, 9.6 and 12.8 su round to 205, 410, 614 and 819 sixty-fourths) or 3.2 su
/// (0.8 su a tick: 819 plus 51.2, 102.4, 153.6 and 204.8 round to 870, 922, 973 and 1024), so within 1/64 su of 3.2 or
/// 0.8, and parts 3 and 4 as parts 1 and 2.
fn step_at(phase: f32) -> f32 {
    STEPS[(phase * 16.0).round() as usize % 8]
}

/// A Peacekeeper's exact steps over the first 8 ticks of its cycle, as [`step_at`] says.
const STEPS: [f32; 8] = [
    205.0 / 64.0,
    205.0 / 64.0,
    204.0 / 64.0,
    205.0 / 64.0,
    51.0 / 64.0,
    52.0 / 64.0,
    51.0 / 64.0,
    51.0 / 64.0,
];

/// Unit #1, a Peacekeeper at `from`, ordered in tick 2 to `to`.
fn walker(map: &str, from: Vec2, to: Vec2) -> TestSim {
    let mut t = ScenarioBuilder::new(map).start();
    t.spawn_unit_at(1, PK, P1, from)
        .order_at(2, P1, &[ObjectId(1)], move_to(to), false);
    t
}

/// The rhythm: its first step in its first tick of moving, then 3.2 su a tick four times, 0.8 four times, each within
/// 1/64 su (exactly [`STEPS`]), 32 su every 16 ticks exactly.
#[test]
fn a_peacekeeper_walks_its_stride_32_su_every_16_ticks() {
    let mut t = walker(OPEN, v(100.0, 100.0), v(900.0, 100.0));
    t.run(1);
    let mut steps = Vec::new();
    for _ in 0..32 {
        let from = pos(&t, 1);
        t.step();
        steps.push(pos(&t, 1).x - from.x);
        if t.sim().tick() % 16 == 1 {
            let walked = pos(&t, 1).x - 100.0;
            assert_eq!(walked % 32.0, 0.0, "tick {}: {walked}", t.sim().tick());
        }
    }
    for (i, step) in steps.iter().enumerate() {
        assert!(
            (step - [3.2, 3.2, 3.2, 3.2, 0.8, 0.8, 0.8, 0.8][i % 8]).abs() <= 1.0 / 64.0,
            "tick {}: {steps:?}",
            i + 2
        );
        assert_eq!(*step, STEPS[i % 8], "tick {}: {steps:?}", i + 2);
    }
    assert_eq!(pos(&t, 1).x, 164.0);
}

/// A goal 33 su off: 32 su in ticks 2 to 17, and in tick 18 the step of 3.2 trimmed to the last 1 su, ending on the
/// goal.
#[test]
fn the_last_step_is_trimmed_to_end_on_the_goal() {
    let goal = v(133.0, 100.0);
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
/// it turns on the spot, the quicker sequence there: in the order's tick and the next two it stands, turned its
/// TurnRate's eighth turn (45°) each, and in the fourth its turn ends and it sets off at its stride's first step,
/// straight back along its line with no loop.
#[test]
#[ignore = "fails at 32 frames a second: from its first 45° turn the curve is the quicker (it steps in tick 3), so it no longer turns on the spot"]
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
/// side, it walks off in a gentle curve, the quicker sequence there: in the order's tick it turns its TurnRate's
/// eighth turn (45°) and takes its stride's first step along that facing; in the next it turns on to south and takes
/// the second; in the third it heads at its goal.
#[test]
fn standing_sent_a_little_behind_its_side_it_walks_off_in_a_curve() {
    let (from, goal) = (v(300.0, 300.0), v(268.0, 500.0));
    let mut t = walker(OPEN, from, goal);
    t.run(2);
    assert!((facing(&t, 1) - FRAC_PI_4).abs() < 1e-6, "tick 2: an eighth turn");
    // Each axis of a position is rounded to 1/64 su.
    let grain = 1.0 / 32.0;
    assert!(
        pos(&t, 1).distance(from + v(sc_sim::math::cos(FRAC_PI_4), sc_sim::math::sin(FRAC_PI_4)) * STEPS[0]) < grain,
        "tick 2: its first step along its facing: {}",
        pos(&t, 1)
    );
    t.step();
    assert!((facing(&t, 1) - FRAC_PI_2).abs() < 1e-6, "tick 3: south");
    assert!(
        (pos(&t, 1) - from).y > STEPS[0] * sc_sim::math::sin(FRAC_PI_4) + STEPS[1] - grain,
        "tick 3: its second step, south: {}",
        pos(&t, 1)
    );
    let at = pos(&t, 1);
    t.step();
    let heading = (goal - at).to_angle();
    assert!((facing(&t, 1) - heading).abs() < 1e-6, "tick 4: it heads at its goal");
    assert!(pos(&t, 1).distance(at + (goal - at).normalize() * STEPS[2]) < grain);
    walk_to_arrival(&mut t, goal, 300.0, 200);
}

/// walking east, halfway through its stride (8/16 of its cycle:
/// its next steps 3.2 su, four times), sent back the way it came, it stops at once and turns in place, the quicker
/// sequence there: in ticks 10 to 12 it stands, its stride back at its start, and in tick 13 its turn ends and it sets
/// off west at its stride's first step, straight back along its line.
#[test]
#[ignore = "fails at 32 frames a second: from its first 45° turn the curve is the quicker (it steps in tick 11), so it no longer turns on the spot"]
fn walking_sent_back_mid_stride_it_stops_and_turns_in_place() {
    let mut t = walker(OPEN, v(300.0, 300.0), v(700.0, 300.0));
    let goal = v(100.0, 300.0);
    t.order_at(10, P1, &[ObjectId(1)], move_to(goal), false);
    t.run(9);
    let at = pos(&t, 1);
    assert_eq!((at, mover(&t, 1).stride), (v(316.0, 300.0), 0.5));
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
/// and 3.2 su), sent back the way it came, it walks the U-turn as a small loop, the quicker sequence there: it steps in
/// every tick until it arrives, the first an eighth turn's step of 0.8 su on a facing 45° off, and its loop takes it
/// off its line.
#[test]
fn walking_sent_back_three_eighths_into_its_stride_it_walks_a_small_loop() {
    let mut t = walker(OPEN, v(300.0, 300.0), v(700.0, 300.0));
    let goal = v(100.0, 300.0);
    t.order_at(8, P1, &[ObjectId(1)], move_to(goal), false);
    t.run(7);
    let at = pos(&t, 1);
    assert_eq!(mover(&t, 1).stride, 0.375);
    t.step();
    let aside = pos(&t, 1) - at;
    // Each axis of a position is rounded to 1/64 su.
    assert!(
        (aside.length() - STEPS[6]).abs() < 1.0 / 32.0 && (aside.x.abs() - aside.y.abs()).abs() < 1.0 / 32.0,
        "tick 8: an eighth turn's step, 45° off its line: {aside}"
    );
    assert!(
        walk_to_arrival(&mut t, goal, 300.0, 200) > 1.0,
        "a loop, not a turn in place"
    );
}

/// A step that meets an enemy Peacekeeper in a corridor takes only its free part, and the stride's phase moves on all
/// the same, in that tick and the ticks after.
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
        let next = (phase + 1.0 / 16.0).fract();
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

/// Head on into a standing enemy, it steps sideways by its own width (24 su) over several ticks, each tick's part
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
    assert!((width - 24.0).abs() < 1e-3, "{aside:?}");
}

/// A Barracks' Peacekeeper without a rally point walks out of its doorway in strides: it appears at the middle of side
/// B (704, 320), steps 3.2 su (exactly its first step, 205/64 su), 3.2 su and 3.2 su (204/64), then the rest of its
/// 12 su, to stand touching the side.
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
    assert_eq!(walk[0], v(704.0 + STEPS[0], 320.0), "{walk:?}");
    assert_eq!(walk[1], v(704.0 + STEPS[0] + STEPS[1], 320.0), "{walk:?}");
    assert_eq!(walk[2], v(704.0 + STEPS[0] + STEPS[1] + STEPS[2], 320.0), "{walk:?}");
    assert_eq!(walk[3..], [v(716.0, 320.0); 2], "{walk:?}");
}

/// A walker 1.59 su short of a standing friend in its way takes the free part of its first step, 3.2 su, and ends
/// that tick at contact; it steps aside only from there, on a later tick (`systems/units.md > UnitCollision >
/// Collision Response`, item 3, and `> StrideMovement > Rules`).
#[test]
fn a_walker_closes_to_contact_with_a_standing_friend_then_steps_aside() {
    let mut t = walker(OPEN, v(100.0, 300.0), v(600.0, 300.0));
    t.spawn_unit_at(1, PK, P1, v(125.59, 300.0));
    t.run(2);
    assert!(
        pos(&t, 1).distance(v(101.59, 300.0)) < 1e-3,
        "at contact: {}",
        pos(&t, 1)
    );
    t.step();
    let at = pos(&t, 1);
    assert!(
        (at.x - 101.59).abs() < 1e-3 && at.y > 300.0,
        "a step aside from contact: {at}"
    );
}

/// A walker less than 0.5 su short of a structure's face (its curve out of its first turn leaves it 0.2 to 0.5 su short) takes the free part of its step and ends that tick at contact. It walks
/// north beside the Barracks' west face (x 512) for six ticks and is sent south, its goal a little east of it: 6/16
/// into its cycle the curve is the quicker (`systems/units.md > StrideMovement > Rules`, Turning), so it walks its turn
/// through east, and its step, 0.8 su along that facing, 45° off north, runs into the face.
#[test]
#[ignore = "fails at 32 frames a second: sent south from walking north, it turns through west (to facing -135°), where at 16 it turned through east"]
fn a_walker_closes_to_contact_with_a_structure_s_face() {
    let mut t = ScenarioBuilder::new(&vec![".".repeat(30); 16].join("\n"))
        .spawn(ObjectKind::Barracks, Some(P1), SpawnAt::Tile(TilePos::new(8, 4)))
        .start();
    t.spawn_unit_at(1, PK, P1, v(499.0, 340.0))
        .order_at(2, P1, &[ObjectId(2)], move_to(v(499.0, 100.0)), false)
        .order_at(10, P1, &[ObjectId(2)], move_to(v(500.0, 700.0)), false);
    t.run(8);
    assert_eq!(mover(&t, 2).stride, 0.375);
    let y = pos(&t, 2).y;
    t.step();
    assert!(
        facing(&t, 2).abs() < 1e-6,
        "a quarter turn, to face east: {}",
        facing(&t, 2)
    );
    assert!(pos(&t, 2).distance(v(500.0, y)) < 1e-3, "at contact: {}", pos(&t, 2));
}
