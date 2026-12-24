//! Progress measured against the plan (`systems/controls/command_behaviors.md > MovingToLocation > Failure`): a vehicle
//! that starts pressed against a building gets its creeping turn along it in its plan, and following it is progress; a
//! jam that nothing planned gets out of is stuck, and its unit looks for other routes and gives up, by the schedule
//! (`docs/movement.md > 6.5`). The planned creep on its own, without a game, is `movement/creep/tests.rs`.

use sc_sim::DebugCommand;
use sc_sim::tuning::movement::BUILTIN;

use super::scrape::face;
use super::*;

/// A map 30 × 16 tiles with a Cathedral (3 × 2 tiles) on tiles (10, 6) to (12, 7), its south side along y = 512 su
/// and its east end at x = 832; the Seeker spawned clear of it.
fn cathedral() -> TestSim {
    flat(30, 16)
        .spawn(SEEKER, Some(P1), SpawnAt::Point(Vec2::new(300.0, 300.0)))
        .spawn(ObjectKind::Cathedral, Some(P1), SpawnAt::Tile(TilePos::new(10, 6)))
        .start()
}

/// The Seeker faced to `angle` by way of `via`, put with its highest corner 0.1 su below the Cathedral's south side
/// and its centre 10 su short of the building's east end, and sent 300 su east, by a Move, or by a Reverse if
/// `reverse`: its plan begins with the creep along the building, from where it stands; it follows the creep to its end
/// and never falls behind it, so it is never stuck (no other route looked for, no giving up); then it goes on and
/// arrives. Returns the creep's time, ticks.
fn creeps_round(via: f32, angle: f32, reverse: bool) -> u32 {
    let mut t = cathedral();
    face(&mut t, 1, via);
    let angle = {
        let faces = face(&mut t, 1, angle);
        assert!(turn_between(faces, angle).abs() <= 0.03, "facing {faces}");
        faces
    };
    // Its highest point, a corner, from its centre.
    let above = SEEKER_HALF.x * math::sin(angle).abs() + SEEKER_HALF.y * math::cos(angle).abs();
    let at = Vec2::new(822.0, 512.0 + above + 0.1);
    let goal = at + Vec2::new(300.0, 0.0);
    let tick = t.sim().tick() + 1;
    t.debug_at(
        tick,
        DebugCommand::SetPosition {
            id: ObjectId(1),
            pos: at,
        },
    )
    .step();
    assert_eq!(t.pos(1), at, "placed\n{}", t.ascii(Some(at)));
    let order = if reverse {
        OrderKind::Reverse(goal)
    } else {
        OrderKind::Move(Target::Point(goal))
    };
    t.order_at(tick + 1, P1, &[ObjectId(1)], order, false);
    let (mut planned, mut began, mut ended, mut repaths) = (0, None, None, None);
    while t.sim().tick() <= tick + 1 || !done(&t, 1) {
        t.step();
        let now = t.sim().tick();
        assert!(
            now < tick + 1200,
            "arrived within 1200 ticks: {:?}\n{}",
            t.mover(1),
            t.ascii(None)
        );
        planned += t.sim().move_counters().turn_waypoints.creep.iter().sum::<u32>();
        let mover = t.mover(1);
        if began.is_none() && mover.creep_end > 0 {
            assert_eq!(
                (now, mover.path[0]),
                (tick + 1, at),
                "the creep planned as the move began, from where it stood"
            );
            began = Some(now);
        }
        if began.is_some() && ended.is_none() && mover.creep_end == 0 {
            ended = Some(now);
        }
        assert!(!mover.is_stuck(now), "tick {now}: stuck\n{mover:?}\n{}", t.ascii(None));
        assert_eq!(
            *repaths.get_or_insert(mover.repaths_left),
            mover.repaths_left,
            "tick {now}: another route"
        );
    }
    assert_eq!(planned, 1, "one creep planned");
    assert_eq!(t.status(1), MoveStatus::Arrived, "{:?}\n{}", t.mover(1), t.ascii(None));
    assert!(t.pos(1).distance(goal) <= 0.001, "{} su short", t.pos(1).distance(goal));
    let (began, ended) = (began.expect("a creep planned"), ended.expect("the creep's end"));
    ended - began
}

/// The Seeker, facing 24° north of west, the front corner of its right side 0.1 su below the Cathedral's south side,
/// sent 300 su east: a forward turn of 156° towards the building, which cuts it at once ([`creeps_round`]). The creep's
/// time is a measure, pinned with a margin: 255 ticks, 8 s. Each tick turns it by its speed over its 72 su radius, the
/// creep's step of 0.5625 su but in the first, at the 0.28125 it sets off at from rest: 114° in all, from its facing
/// 22.4° north of west (within the 0.03 rad of 24° that `face` leaves), so that 43.7° of its turn are left where the
/// rest of the turn is clear of the building and the creep ends. The whole turn at the creep's would take 353 ticks,
/// 11 s.
#[test]
fn a_seeker_pressed_along_a_buildings_side_creeps_round_as_planned_and_drives_off() {
    // By way of west, a turn of 24° from there.
    let creep = creeps_round(core::f32::consts::PI, (-156f32).to_radians(), false);
    assert!((240..=270).contains(&creep), "the creep took {creep} ticks");
}

/// The creep above, backing up on a Reverse (`systems/controls/command_behaviors.md > ReversingToLocation`), forward
/// driving mirrored (`systems/controls/commands.md > Reverse`): the Seeker facing 24° south of east, so that its tail
/// lies where its nose lay above, reversed to the same point. Its plan's creep backs it round, its tail turning
/// towards its way, and its blocked turns are pushed clear as a forward creep's are, the least push in any direction
/// (`systems/units.md > UnitCollision > Collision Response (Un-sticking)`). The creep's time is a measure, pinned with
/// a margin: 192 ticks, its step from ReverseAcceleration
/// (0.75 su a tick) longer than the forward creep's.
#[test]
fn a_seeker_reversed_pressed_along_a_buildings_side_creeps_round_backwards_as_planned() {
    // By way of east, a turn of 24° from there.
    let creep = creeps_round(0.0, 24f32.to_radians(), true);
    assert!((180..=205).contains(&creep), "the creep took {creep} ticks");
}

/// A map 24 × 7 tiles with a passage one tile wide along row 3, y 192 to 256 su, between bands of Mountain on rows 2
/// and 4 from column 4 to column 20: open to the west at x = 256, it ends at x = 1280, where column 20 is Mountain on
/// row 3 too. Open ground all round it, beyond its end as well.
fn passage() -> String {
    let solid = |x: i32, y: i32| (4..=20).contains(&x) && (y == 2 || y == 4 || (y == 3 && x == 20));
    (0..7)
        .map(|y| (0..24).map(|x| if solid(x, y) { 'M' } else { '.' }).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Two Seekers nose to tail in a passage one tile wide, both facing east: the front one's nose 0.5 su short of the
/// passage's end, the rear one's 0.5 su short of the front one's tail. The rear one is sent past the front one, to a
/// point beyond the passage's end that its path reaches round the outside, and the front one past the rear one, out
/// of the passage behind it. Neither gets on: neither can turn round in the passage, which is narrower than its
/// turning circle, nor drive backwards on a move, and the creep that would begin either's plan finds no end, the rear
/// one's running into the passage's end on the tiles alone, the front one's getting nowhere. No turn of theirs is
/// planned and neither moves along its path, so nothing they do is progress: each is stuck 1.5 s after its last
/// progress, the start of its leg, looks for another route 2, 3 and 5 s after it, and gives up 6.5 s after it.
#[test]
fn two_seekers_jammed_nose_to_tail_each_sent_past_the_other_are_stuck_and_give_up_by_the_schedule() {
    let front = Vec2::new(1280.0 - SEEKER_HALF.x - 0.5, 224.0);
    let rear = front - Vec2::new(SEEKER_HALF.x * 2.0 + 0.5, 0.0);
    let mut t = ScenarioBuilder::new(&passage())
        .spawn(SEEKER, Some(P1), SpawnAt::Point(rear))
        .spawn(SEEKER, Some(P1), SpawnAt::Point(front))
        .start();
    assert_eq!((t.pos(1), t.pos(2)), (rear, front), "{}", t.ascii(None));
    move_to(&mut t, 1, &[1], Vec2::new(1440.0, 224.0));
    move_to(&mut t, 1, &[2], Vec2::new(100.0, 224.0));
    t.step();
    let creeps = |t: &TestSim| t.sim().move_counters().turn_waypoints.creep.iter().sum::<u32>();
    let mut planned = creeps(&t);
    // For each: the tick it became stuck and its last progress then; the ticks it looked for another route and gave
    // up, from that last progress.
    let (mut stuck, mut repaths, mut gave_up) = ([None; 2], [vec![], vec![]], [None; 2]);
    while (1..=2).any(|id| t.status(id) == MoveStatus::Moving) {
        let left = [t.mover(1).repaths_left, t.mover(2).repaths_left];
        t.step();
        planned += creeps(&t);
        let now = t.sim().tick();
        assert!(
            now < 400,
            "both gave up within 400 ticks: {stuck:?} {repaths:?} {gave_up:?}\n{}",
            t.ascii(None)
        );
        for (i, id) in [1, 2].into_iter().enumerate() {
            let mover = t.mover(id);
            if stuck[i].is_none() && mover.is_stuck(now) {
                assert_eq!(
                    mover.last_progress, mover.last_repath,
                    "unit {id}: no progress since its leg began"
                );
                stuck[i] = Some((now, mover.last_progress));
            }
            let Some((_, last)) = stuck[i] else {
                continue;
            };
            if t.status(id) == MoveStatus::Moving {
                // Its clock stands still while it waits for a path (`docs/movement.md > 6.5`); progress would set it
                // on to the tick.
                assert!(
                    mover.last_progress < stuck[i].map_or(now, |(became, _)| became),
                    "tick {now}: unit {id} got on"
                );
                if mover.repaths_left < left[i] {
                    repaths[i].push(now - last);
                }
            } else if gave_up[i].is_none() {
                assert_eq!(
                    t.status(id),
                    MoveStatus::Failed,
                    "unit {id}, tick {now}: {stuck:?} {repaths:?}"
                );
                gave_up[i] = Some(now - last);
            }
        }
    }
    assert_eq!(planned, 0, "no creep planned");
    let waits = BUILTIN.repath_waits;
    let first = BUILTIN.stuck_ticks + waits[0];
    for i in 0..2 {
        let (became, last) = stuck[i].expect("stuck");
        assert_eq!(
            became - last,
            BUILTIN.stuck_ticks,
            "unit {}: stuck 1.5 s after its last progress",
            i + 1
        );
        assert_eq!(
            repaths[i],
            [first, first + waits[1], first + waits[1] + waits[2]],
            "unit {}",
            i + 1
        );
        assert_eq!(gave_up[i], Some(BUILTIN.give_up_ticks()), "unit {}: 6.5 s", i + 1);
    }
}
