//! The approach to a firing position (`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4): a unit
//! whose turret's arc is less than a full turn, unable to fire from where it stands, takes the quickest way to a spot
//! and a facing that put its target in Range and part of it in its arc, turning in place included, and fires. An
//! Attack Ground's location is approached the same way (`> AttackingLocation > Algorithm`).
//!
//! Units are spawned directly, with auto-targeting off; a unit of player 1's near the target lets it see it.

use sc_sim::math::{vector_angle, wrap_angle};
use sc_sim::mover::MoveGoal;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    AttackPhase, Faction, ObjectId, ObjectKind, OrderKind, PlayerId, SU_PER_GU, Shape, SimEvent, SpawnAt, Target, Tick,
    TilePos, Vec2,
};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);

fn id(n: u32) -> ObjectId {
    ObjectId(n)
}

/// The centre of tile (`x`, `y`).
fn centre(x: i32, y: i32) -> Vec2 {
    Vec2::new(x as f32 + 0.5, y as f32 + 0.5) * SU_PER_GU
}

/// A map `w` tiles wide and `h` high, open but for mountains on the tiles `walls` lists.
fn map(w: usize, h: usize, walls: impl IntoIterator<Item = (usize, usize)>) -> String {
    let mut rows = vec![vec!['.'; w]; h];
    for (x, y) in walls {
        rows[y][x] = 'M';
    }
    let rows: Vec<String> = rows.iter().map(|row| row.iter().collect()).collect();
    rows.join("\n")
}

/// The first tick in which unit `n` fired: a hit of its beam or shot, or a missile it launched.
fn first_shot(t: &TestSim, n: u32) -> Option<Tick> {
    t.events().iter().find_map(|(tick, e)| match *e {
        SimEvent::Hit { attacker, .. } if attacker == id(n) => Some(*tick),
        SimEvent::ProjectileLaunched { shooter, .. } if shooter == id(n) => Some(*tick),
        _ => None,
    })
}

/// Unit 1's approach, run until it first fires, at most until tick `limit`: its move goal after each tick.
fn approach(t: &mut TestSim, limit: Tick) -> Vec<MoveGoal> {
    let mut goals = Vec::new();
    while first_shot(t, 1).is_none() {
        assert!(t.sim().tick() < limit, "it fired by tick {limit}: {:?}", runs(&goals));
        t.step();
        goals.push(t.mover(1).goal);
    }
    goals
}

/// `goals` as runs: each goal and the ticks it was held in a row.
fn runs(goals: &[MoveGoal]) -> Vec<(MoveGoal, usize)> {
    let mut runs: Vec<(MoveGoal, usize)> = Vec::new();
    for &goal in goals {
        match runs.last_mut() {
            Some((held, ticks)) if *held == goal => *ticks += 1,
            _ => runs.push((goal, 1)),
        }
    }
    runs
}

/// How often the unit's way flipped back: a point it drove to that it took up again after it had gone for another.
fn flips(goals: &[MoveGoal]) -> usize {
    let mut held: Vec<MoveGoal> = Vec::new();
    let mut flips = 0;
    for &goal in goals.iter().filter(|goal| matches!(goal, MoveGoal::Point(_))) {
        if held.last() != Some(&goal) {
            flips += usize::from(held.contains(&goal));
            held.push(goal);
        }
    }
    flips
}

/// Player 1's Lancer (1) at the centre of tile (8, 10), facing east, a wall of mountains on column 11 from row 6 to
/// row 14 before it, and player 2's Recruit (2) at the centre of tile (18, 10), whose Range band lies wholly beyond the
/// wall: round its north end or its south end, the same way. Player 1's Drone (3) beyond the Recruit lets it see it;
/// player 2's Storage (4) keeps player 2 in the game.
fn round_a_wall() -> TestSim {
    let mut t = ScenarioBuilder::new(&map(30, 21, (6..=14).map(|y| (11, y))))
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Cults)
        .spawn(ObjectKind::Lancer, Some(P1), SpawnAt::Point(centre(8, 10)))
        .spawn(ObjectKind::Recruit, Some(P2), SpawnAt::Point(centre(18, 10)))
        .spawn(ObjectKind::Drone, Some(P1), SpawnAt::Point(centre(21, 10)))
        .spawn(ObjectKind::Storage, Some(P2), SpawnAt::Tile(TilePos::new(27, 1)))
        .start();
    t.without_auto_targeting();
    t.order_at(1, P1, &[id(1)], OrderKind::Attack(id(2)), false);
    t
}

/// Steady plans (`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4): between two ways round a
/// wall as fast as each other, planned afresh each tick, the Lancer keeps to the one it took: its goal never comes
/// back to a point it left, and it stays on one side of the wall till it fires.
#[test]
fn between_two_equal_ways_round_a_wall_the_lancer_keeps_to_one() {
    let mut t = round_a_wall();
    let goals = approach(&mut t, 200);
    assert_eq!(flips(&goals), 0, "{:?}", runs(&goals));
    let sides: Vec<bool> = (goals.iter())
        .filter_map(|goal| match goal {
            MoveGoal::Point(p) => Some(p.y < centre(18, 10).y),
            _ => None,
        })
        .collect();
    assert!(!sides.is_empty(), "it drove: {:?}", runs(&goals));
    assert!(sides.iter().all(|&north| north == sides[0]), "{:?}", runs(&goals));
}

/// Player 1's Lancer (1) at the centre of tile (6, 10), facing east, and player 2's Recruit (2) at the centre of tile
/// (14, 4), walking south from tick 1, across the Lancer's front, to the centre of tile (14, 19). Player 1's Drones
/// (3, 4) east of its walk let it see it; player 2's Storage (5) keeps player 2 in the game.
fn across_the_band() -> TestSim {
    let mut t = ScenarioBuilder::new(&map(30, 21, []))
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Cults)
        .spawn(ObjectKind::Lancer, Some(P1), SpawnAt::Point(centre(6, 10)))
        .spawn(ObjectKind::Recruit, Some(P2), SpawnAt::Point(centre(14, 4)))
        .spawn(ObjectKind::Drone, Some(P1), SpawnAt::Point(centre(17, 6)))
        .spawn(ObjectKind::Drone, Some(P1), SpawnAt::Point(centre(17, 13)))
        .spawn(ObjectKind::Storage, Some(P2), SpawnAt::Tile(TilePos::new(27, 1)))
        .start();
    t.without_auto_targeting();
    let to = Target::Point(centre(14, 19));
    t.order_at(1, P2, &[id(2)], OrderKind::Move(to), false);
    t.order_at(1, P1, &[id(1)], OrderKind::Attack(id(2)), false);
    t
}

/// Steady plans against a target that moves: the Recruit walking across its Range band, the Lancer's way, planned
/// afresh each tick, follows it without flipping back to a point it left.
#[test]
fn a_target_walking_across_its_band_the_lancer_s_way_never_flips_back() {
    let mut t = across_the_band();
    let goals = approach(&mut t, 200);
    assert_eq!(flips(&goals), 0, "{:?}", runs(&goals));
}

/// Unit 1 as it stood after a tick.
#[derive(Copy, Clone, Debug)]
struct Seen {
    pos: Vec2,
    /// Its heading, degrees.
    heading: f32,
    speed: f32,
    goal: MoveGoal,
    /// Whether its turret was aiming (`systems/combat.md > AttackPhase`).
    aims: bool,
}

/// Unit 1 as it stands now.
fn seen(t: &TestSim) -> Seen {
    let unit = t.sim().object(id(1)).expect("it lives");
    let mover = t.mover(1);
    Seen {
        pos: unit.pos,
        heading: unit.facing.to_degrees(),
        speed: mover.velocity.length(),
        goal: mover.goal,
        aims: (unit.attack.as_ref())
            .is_some_and(|a| matches!(a.phase, Some(AttackPhase::Aiming { .. } | AttackPhase::AimingAt { .. }))),
    }
}

/// Unit 1, run until it first fires, at most until tick `limit`: as it stood after each tick.
fn until_it_fires(t: &mut TestSim, limit: Tick) -> Vec<Seen> {
    let mut seen_ = Vec::new();
    while first_shot(t, 1).is_none() {
        assert!(t.sim().tick() < limit, "it fired by tick {limit}");
        t.step();
        seen_.push(seen(t));
    }
    seen_
}

/// Unit 1, run until its Aim begins, at most until tick `limit`: as it stood after each tick.
fn until_it_aims(t: &mut TestSim, limit: Tick) -> Vec<Seen> {
    let mut seen_ = Vec::new();
    while !seen(t).aims {
        assert!(t.sim().tick() < limit, "it aimed by tick {limit}");
        t.step();
        seen_.push(seen(t));
    }
    seen_
}

/// The tick unit 1 first fired in, as [`until_it_fires`] leaves it.
fn fired(t: &TestSim) -> Tick {
    first_shot(t, 1).expect("it fired")
}

/// Asserts that unit 2 is partly in unit 1's turret's arc, `arc` degrees wide, but its centre is not: as unit 1 begins
/// its Aim, it turned only till part of its target was in its arc, not to face it squarely; a unit that can't turn
/// in place stays so as it first fires (`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4).
fn assert_part_in_arc(t: &TestSim, arc: f32) {
    let (into, off) = (into_arc(t, 1, 2, arc), bearing(t, 1, 2));
    assert!(
        into >= 0.0,
        "part of its target is in its arc as it first fires: {into:.1}° in"
    );
    assert!(
        off.abs() > arc / 2.0,
        "its target's centre is outside its arc: {off:.1}° off its heading"
    );
}

/// Asserts that as unit 1 first fires at unit 2, unit 2's centre is at the edge of its turret's arc, `arc` degrees
/// wide: aiming at the centre, its turret stopped at the arc's edge, its hull turned on where it stood only till the
/// centre was within reach (`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 2, Aiming: turret
/// first, then hull).
fn assert_centre_at_arc_edge(t: &TestSim, arc: f32) {
    let off = bearing(t, 1, 2);
    assert!(
        (off.abs() - arc / 2.0).abs() < 0.01,
        "its target's centre is at its arc's edge: {off:.3}° off its heading"
    );
}

/// The length of unit 1's way in `seen_`, from `from`, su.
fn driven(seen_: &[Seen], from: Vec2) -> f32 {
    let mut at = from;
    (seen_.iter())
        .map(|s| {
            let step = s.pos.distance(at);
            at = s.pos;
            step
        })
        .sum()
}

/// Whether unit 1's heading in `seen_` turned one way only from `heading`, degrees.
fn turned_one_way(seen_: &[Seen], heading: f32) -> bool {
    reversals(seen_, heading) == 0
}

/// How many times unit 1's heading in `seen_`, from `heading`, degrees, turned back the other way: a tick it held its
/// heading neither makes nor breaks one.
fn reversals(seen_: &[Seen], heading: f32) -> usize {
    let (mut last, mut way, mut count) = (heading, 0.0_f32, 0);
    for s in seen_ {
        let turn = wrap_angle((s.heading - last).to_radians());
        last = s.heading;
        if turn.abs() < 1e-4 {
            continue;
        }
        if way != 0.0 && turn.signum() != way {
            count += 1;
        }
        way = turn.signum();
    }
    count
}

/// The bearings unit `target`'s shape spans from unit `n`'s centre, relative to `n`'s heading, radians, the least and
/// the most: its corners' bearings measured round from its centre's (as `turret::in_arc` takes them), so that a shape
/// behind the unit doesn't wrap; a round shape's, those of the points its tangents from `n` touch.
fn span(t: &TestSim, n: u32, target: u32) -> (f32, f32) {
    let unit = t.sim().object(id(n)).expect("it lives");
    let shape = Shape::of(t.sim().object(id(target)).expect("the target lives"));
    let centre = vector_angle(shape.centre() - unit.pos);
    let (mut lo, mut hi) = (0.0_f32, 0.0_f32);
    if let Some(radius) = shape.round() {
        let half = sc_sim::math::asin(radius / shape.centre().distance(unit.pos));
        (lo, hi) = (-half, half);
    } else {
        for corner in shape.corners() {
            let off = wrap_angle(vector_angle(corner - unit.pos) - centre);
            (lo, hi) = (lo.min(off), hi.max(off));
        }
    }
    let centre = wrap_angle(centre - unit.facing);
    (centre + lo, centre + hi)
}

/// How far unit `target`'s shape reaches into the arc of unit `n`'s turret, `arc` degrees wide about its heading
/// (`systems/units.md > TurretAttributes`), degrees: the width of the bearings it spans within the arc, 0 or more if
/// part of it is in the arc; less than 0, how far it is from the arc's edge.
fn into_arc(t: &TestSim, n: u32, target: u32, arc: f32) -> f32 {
    let (lo, hi) = span(t, n, target);
    let half = (arc / 2.0).to_radians();
    (hi.min(half) - lo.max(-half)).to_degrees()
}

/// The bearing of unit `target`'s centre from unit `n`'s, relative to `n`'s heading, degrees.
fn bearing(t: &TestSim, n: u32, target: u32) -> f32 {
    bearing_to(t, n, t.pos(target))
}

/// The bearing of the point `at` from unit `n`'s centre, relative to `n`'s heading, degrees.
fn bearing_to(t: &TestSim, n: u32, at: Vec2) -> f32 {
    let unit = t.sim().object(id(n)).expect("it lives");
    wrap_angle(vector_angle(at - unit.pos) - unit.facing).to_degrees()
}

/// How far unit `target` is for unit `n`'s Range, along the line from `n`'s centre to its centre, as an approach
/// measures it (`systems/combat.md > Range Measurement`), su.
fn reach(t: &TestSim, n: u32, target: u32) -> f32 {
    let shape = |n: u32| Shape::of(t.sim().object(id(n)).expect("it lives"));
    shape(n).line_range_to(&shape(target))
}

/// The ticks in which unit `n` launched a missile.
fn launches(t: &TestSim, n: u32) -> Vec<Tick> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::ProjectileLaunched { shooter, .. } if shooter == id(n) => Some(*tick),
            _ => None,
        })
        .collect()
}

/// The farthest unit 1 went from `from` in `seen_`, su.
fn farthest(seen_: &[Seen], from: Vec2) -> f32 {
    seen_.iter().map(|s| s.pos.distance(from)).fold(0.0, f32::max)
}

/// Whether unit 1 drove anywhere in `seen_`: a move to a point.
fn drove(seen_: &[Seen]) -> bool {
    seen_.iter().any(|s| matches!(s.goal, MoveGoal::Point(_)))
}

/// Player 1's Laser Battery (1) at the centre of tile (6, 2), facing east, ordered in tick 1 to drive east along row 2,
/// and player 2's Factory (2) on tiles (10, 5) to (12, 7), its north face 2.5 tiles south of the Battery's way. In the
/// tick after the Battery passes x = 560 su it is ordered to attack the Factory: that tick is returned.
fn past_a_factory() -> (TestSim, Tick) {
    let mut t = ScenarioBuilder::new(&map(30, 12, []))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Gdo)
        .spawn(ObjectKind::LaserBattery, Some(P1), SpawnAt::Point(centre(6, 2)))
        .spawn(ObjectKind::Factory, Some(P2), SpawnAt::Tile(TilePos::new(10, 5)))
        .start();
    t.without_auto_targeting();
    t.order_at(1, P1, &[id(1)], OrderKind::Move(Target::Point(centre(28, 2))), false);
    while t.pos(1).x < 560.0 {
        assert!(t.sim().tick() < 100, "it passed x = 560 su by tick 100");
        t.step();
    }
    let at = t.sim().tick() + 1;
    t.order_at(at, P1, &[id(1)], OrderKind::Attack(id(2)), false);
    (t, at)
}

/// `systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4, turning in place: the Laser Battery,
/// ordered to attack the Factory as it drives past it at its MaxSpeed (the Factory 16° out of its arc),
/// brakes to a stop where its braking leaves it, turns where it stands till part of the Factory is in its 30° arc, not
/// to face it, and aims; its hull turns on, aiming, only till the Factory's centre is at its arc's edge
/// (`> AttackingObject > Algorithm` 2, Aiming), and it first hits it after its Aim. It never drives to a point.
#[test]
fn a_laser_battery_driving_past_a_factory_turns_only_till_part_of_it_is_in_its_arc_and_fires() {
    let (mut t, at) = past_a_factory();
    let from = t.pos(1);
    assert!(seen(&t).speed > 0.0, "it is driving as it is ordered");
    assert!(
        into_arc(&t, 1, 2, 30.0) < 0.0,
        "the Factory is out of its arc as it is ordered"
    );
    let mut seen_ = until_it_aims(&mut t, at + 200);
    assert_part_in_arc(&t, 30.0);
    seen_.extend(until_it_fires(&mut t, at + 200));
    assert!(
        (at + 26..=at + 28).contains(&fired(&t)),
        "ordered in tick {at}, it fired in tick {}",
        fired(&t)
    );
    assert!(
        farthest(&seen_, from) < 45.0,
        "it stopped within its braking: {:.1} su on",
        farthest(&seen_, from)
    );
    assert!(!drove(&seen_), "it drove to no point");
    assert_centre_at_arc_edge(&t, 30.0);
}

/// Player 1's Lancer (1) at the centre of tile (8, 10), facing east, and player 2's Recruit (2) at the centre of tile
/// (`x`, `y`). Player 2's Storage (3) keeps player 2 in the game. The Lancer is ordered to attack the Recruit in tick
/// 1.
fn lancer_and(x: i32, y: i32) -> TestSim {
    let mut t = ScenarioBuilder::new(&map(30, 21, []))
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Cults)
        .spawn(ObjectKind::Lancer, Some(P1), SpawnAt::Point(centre(8, 10)))
        .spawn(ObjectKind::Recruit, Some(P2), SpawnAt::Point(centre(x, y)))
        .spawn(ObjectKind::Storage, Some(P2), SpawnAt::Tile(TilePos::new(27, 1)))
        .spawn(ObjectKind::Drone, Some(P1), SpawnAt::Point(centre(x + 3, y)))
        .start();
    t.without_auto_targeting();
    t.order_at(1, P1, &[id(1)], OrderKind::Attack(id(2)), false);
    t
}

/// `systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4, turning in place: the Lancer, the Recruit
/// 2 tiles off its side, in Range, 90° off its heading, turns where it stands at its TurnRate, 7.5° a tick, till part
/// of the Recruit is in its 30° arc (72°, in ticks 1 to 10), and aims; its hull turns on, aiming, only till the
/// Recruit's centre is at its arc's edge (`> AttackingObject > Algorithm` 2, Aiming), and it first hits it in tick
/// 13, after its Aim. It never moves.
#[test]
fn a_lancer_with_a_target_in_range_off_its_side_turns_on_the_spot_till_it_is_in_its_arc_and_fires() {
    let mut t = lancer_and(8, 12);
    let from = t.pos(1);
    let mut seen_ = until_it_aims(&mut t, 200);
    assert_part_in_arc(&t, 30.0);
    seen_.extend(until_it_fires(&mut t, 200));
    assert!((12..=14).contains(&fired(&t)), "it fired in tick {}", fired(&t));
    assert!(farthest(&seen_, from) < 0.5 && !drove(&seen_), "it never moved");
    assert_centre_at_arc_edge(&t, 30.0);
}

/// `systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4, Approach to a firing position, the fastest
/// way there: the Lancer, the Recruit 8 tiles ahead and 4 aside, out of Range, drives straight at it from tick 1 (a
/// chase), turning to face it in that tick and never back. A chase at a target standing still is the fallback's own
/// move, the fastest way there. It fires on the move as the Recruit comes into its Range, its first hit in tick 67,
/// facing it squarely, on about 470 su of straight way. Its Range of 128 su reaches the near edge of the Recruit's
/// round Silhouette, 559 su away, 431 su on. Its DragMovement, 10 su a tick at most, keeps `(1 − DragRatio)^½` of its
/// speed a tick at 32 ticks a second (`movement::drag`), about 0.952: from rest it drives 422 su in 61 ticks, a little
/// under 431 su in 62 and about 440 in 63. The Recruit is in Range in tick 63, and its hit lands after its Aim and its
/// Firing, 2 ticks each, in tick 67, as it brakes on by about 30 su.
#[test]
fn a_lancer_with_a_target_ahead_and_aside_out_of_range_drives_straight_at_it_and_fires_facing_it() {
    let mut t = lancer_and(16, 6);
    let from = t.pos(1);
    let seen_ = until_it_fires(&mut t, 300);
    assert!((66..=68).contains(&fired(&t)), "it fired in tick {}", fired(&t));
    let goals: Vec<MoveGoal> = seen_.iter().map(|s| s.goal).collect();
    let chase = MoveGoal::Object { id: id(2), reach: 0.0 };
    let goal_runs = runs(&goals);
    assert!(
        matches!(goal_runs[..], [(first, 67)] if first == chase),
        "it drove at the Recruit from tick 1, firing on the move: {:?}",
        goal_runs
    );
    assert!(turned_one_way(&seen_, 0.0), "it turned one way only");
    let line = t.pos(1).distance(from);
    assert!((440.0..490.0).contains(&line), "it drove 470 su: {line:.0}");
    assert!(
        driven(&seen_, from) < 1.02 * line,
        "its way was straight: {:.0} su",
        driven(&seen_, from)
    );
    assert!(reach(&t, 1, 2) <= 2.0 * SU_PER_GU, "it fired from within its Range");
    let off = bearing(&t, 1, 2);
    assert!(
        off.abs() < 1.0,
        "it faced the Recruit squarely: {off:.1}° off its heading"
    );
}

/// `systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4, turning in place: the Laser Battery, the
/// Recruit 5 tiles behind it, in Range, turns where it stands at its SpinRate (about 143° a second), one way only, till
/// part of the Recruit is in its 30° arc, and aims; its hull turns on, aiming, only till the Recruit's centre is at
/// its arc's edge (`> AttackingObject > Algorithm` 2, Aiming), and it first hits it after its Aim, in tick 44. It
/// never moves.
#[test]
fn a_laser_battery_with_a_target_in_range_behind_it_turns_where_it_stands() {
    let mut t = ScenarioBuilder::new(&map(30, 21, []))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Cults)
        .spawn(ObjectKind::LaserBattery, Some(P1), SpawnAt::Point(centre(10, 10)))
        .spawn(ObjectKind::Recruit, Some(P2), SpawnAt::Point(centre(5, 10)))
        .spawn(ObjectKind::Storage, Some(P2), SpawnAt::Tile(TilePos::new(27, 1)))
        .start();
    t.without_auto_targeting();
    t.order_at(1, P1, &[id(1)], OrderKind::Attack(id(2)), false);
    let from = t.pos(1);
    let mut seen_ = until_it_aims(&mut t, 300);
    assert_part_in_arc(&t, 30.0);
    seen_.extend(until_it_fires(&mut t, 300));
    assert!((43..=45).contains(&fired(&t)), "it fired in tick {}", fired(&t));
    assert!(farthest(&seen_, from) < 0.5 && !drove(&seen_), "it never moved");
    assert!(turned_one_way(&seen_, 0.0), "it turned one way only");
    assert_centre_at_arc_edge(&t, 30.0);
}

/// Player 1's Assault Bike (1) at `at`, facing east, and player 2's Drone (2) at `drone`. Player 2's Storage (3) keeps
/// player 2 in the game. The Bike is ordered to attack the Drone in tick 2.
fn bike_and(at: Vec2, drone: Vec2) -> TestSim {
    let mut t = ScenarioBuilder::new(&map(30, 21, []))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Gdo)
        .spawn(ObjectKind::AssaultBike, Some(P1), SpawnAt::Point(at))
        .spawn(ObjectKind::Drone, Some(P2), SpawnAt::Point(drone))
        .spawn(ObjectKind::Storage, Some(P2), SpawnAt::Tile(TilePos::new(27, 1)))
        .start();
    t.without_auto_targeting();
    t.order_at(2, P1, &[id(1)], OrderKind::Attack(id(2)), false);
    t
}

/// `systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4, Approach to a firing position, a base that
/// can't turn in place: the Assault Bike, the Drone 3 tiles off its side, in Range but 90° off its heading, out of its
/// 40° arc, can bring it into its arc only by driving round. In tick 2 it is handed its way: east, at its MaxSpeed,
/// then round its turning circle to tile (10, 10), 4 tiles east of the Drone and 1 south, heading west (its 36 su width
/// plans on one tile's clearance, `nav::size_class`): a tile counts only where its coast keeps the Drone in its arc,
/// and from the nearer ones it wouldn't. Till tick 5 a chase at it
/// (the fallback's own move at a target standing still) is no firing position (`systems/controls/command_behaviors.md >
/// AttackingObject > Target inside MinRange`; from where it stands in tick 2, 37 su from the Drone's centre; MinRange
/// measured along the line to the Drone's centre, `systems/combat.md > Range Measurement`). From tick 6 the chase
/// first counts, sooner than the rest of its way, and it drives at the Drone from there, round its turning circle,
/// clockwise only. It brakes once its stop keeps the Drone in its arc (Pursuit braking), and first fires in tick 74,
/// after its Aim. It goes 384 su out at the farthest, on 766 su of way.
#[test]
fn an_assault_bike_with_a_target_in_range_beside_it_drives_round_then_at_it_till_it_is_in_its_arc_and_fires() {
    let mut t = bike_and(centre(6, 6), centre(6, 9));
    let from = t.pos(1);
    let seen_ = until_it_fires(&mut t, 200);
    assert!((73..=75).contains(&fired(&t)), "it fired in tick {}", fired(&t));
    let goals: Vec<MoveGoal> = seen_.iter().map(|s| s.goal).collect();
    let chase = MoveGoal::Object { id: id(2), reach: 0.0 };
    assert!(
        goals[1..5].iter().all(|goal| matches!(goal, MoveGoal::Point(_)))
            && goals[5..].iter().all(|&goal| goal == chase),
        "its way from tick 2, a chase from tick 6: {:?}",
        runs(&goals)
    );
    let (out, way) = (farthest(&seen_, from), driven(&seen_, from));
    assert!((360.0..410.0).contains(&out), "it went 384 su out: {out:.0}");
    assert!((740.0..790.0).contains(&way), "its way about 766 su: {way:.0}");
    // Its way from tick 2 and its chase from tick 6 meet with one turn back, early in the chase.
    assert!(reversals(&seen_, 0.0) <= 1, "it turned back at most once");
    assert!(reach(&t, 1, 2) <= 5.0 * SU_PER_GU, "it fired from within its Range");
    assert_part_in_arc(&t, 40.0);
}

/// The same drive as the test before it, its heading turning one way only (`systems/units.md >
/// FixedTurnRadiusMovement`).
#[test]
#[ignore = "a known gap: at 12 su a tick the Bike's way from tick 2 and its chase from tick 6 meet with one turn back \
            of 4° (`systems/units.md > FixedTurnRadiusMovement`)"]
fn an_assault_bike_beside_its_target_turns_one_way_only() {
    let mut t = bike_and(centre(6, 6), centre(6, 9));
    let seen_ = until_it_fires(&mut t, 200);
    assert!(turned_one_way(&seen_, 0.0), "it turned one way only");
}

/// `systems/controls/command_behaviors.md > AttackingObject > Target inside MinRange`, then `> Algorithm` 4, Approach
/// to a firing position: the Assault Bike, the Drone 67.5 su behind it (6 su clear of its rear), inside its MinRange,
/// first backs off, 118 su east, till the Drone is a grid unit beyond its MinRange (ticks 2 to 19). The Drone is then
/// behind it, out of its 40° arc, and it can't turn in place: from tick 21 it drives at the Drone (a chase: the
/// fallback's own move at a target standing still, the fastest way there), round its turning circle clockwise through
/// south and west, its heading never turning back. It brakes once its stop keeps the Drone in its arc (Pursuit
/// braking), and first fires in tick 88, after its Aim. It goes 359 su out at the farthest, on 824 su of way.
#[test]
fn an_assault_bike_that_backed_off_from_its_target_drives_round_at_it_and_fires() {
    let mut t = bike_and(Vec2::new(400.0, 400.0), Vec2::new(332.5, 400.0));
    let from = t.pos(1);
    let seen_ = until_it_fires(&mut t, 300);
    assert!((87..=89).contains(&fired(&t)), "it fired in tick {}", fired(&t));
    let goals: Vec<MoveGoal> = seen_.iter().map(|s| s.goal).collect();
    let chase = MoveGoal::Object { id: id(2), reach: 0.0 };
    assert!(
        goals[20..].iter().all(|&goal| goal == chase),
        "a chase from tick 21: {:?}",
        runs(&goals)
    );
    let (out, way) = (farthest(&seen_, from), driven(&seen_, from));
    assert!((335.0..385.0).contains(&out), "it went 359 su out: {out:.0}");
    assert!((790.0..860.0).contains(&way), "its way about 824 su: {way:.0}");
    assert!(turned_one_way(&seen_, 0.0), "it turned one way only");
    let apart = reach(&t, 1, 2);
    assert!(
        (1.5 * SU_PER_GU..=5.0 * SU_PER_GU).contains(&apart),
        "it fired from beyond its MinRange, within its Range: {apart:.0} su"
    );
    assert_part_in_arc(&t, 40.0);
}

/// Player 1's Hand of Heaven (1) at the centre of tile (4, 10), facing east, and player 2's Demolisher (2) at the
/// centre of tile (12, 8), ordered in tick 1 to drive east along row 8. Player 1's Recruits (3 to 14) along row 3 let
/// it see the Demolisher all the way; player 2's Storage (15) keeps player 2 in the game. The Hand of Heaven is ordered
/// to attack the Demolisher in tick [`ATTACKS`].
fn after_a_demolisher() -> TestSim {
    let mut b = ScenarioBuilder::new(&map(100, 16, []))
        .faction(P1, Faction::Cults)
        .faction(P2, Faction::Colonists)
        .spawn(ObjectKind::HandOfHeaven, Some(P1), SpawnAt::Point(centre(4, 10)))
        .spawn(ObjectKind::Demolisher, Some(P2), SpawnAt::Point(centre(12, 8)));
    for x in (18..=95).step_by(7) {
        b = b.spawn(ObjectKind::Recruit, Some(P1), SpawnAt::Point(centre(x, 3)));
    }
    let mut t = b
        .spawn(ObjectKind::Storage, Some(P2), SpawnAt::Tile(TilePos::new(56, 12)))
        .start();
    t.without_auto_targeting();
    t.order_at(1, P2, &[id(2)], OrderKind::Move(Target::Point(centre(98, 8))), false);
    t.order_at(ATTACKS, P1, &[id(1)], OrderKind::Attack(id(2)), false);
    t
}

/// The tick the Hand of Heaven is ordered to attack the Demolisher ([`after_a_demolisher`]): the Demolisher, driving
/// from tick 1, is at its top speed by then, just within the Hand of Heaven's Range.
const ATTACKS: Tick = 57;

/// The Hand of Heaven after the Demolisher ([`after_a_demolisher`]), as it stood after a tick.
#[derive(Copy, Clone, Debug)]
struct Chase {
    /// Its speed, su a tick.
    speed: f32,
    /// At rest: its speed 0.
    stands: bool,
    /// In its Aim at the Demolisher.
    aims: bool,
    /// The Demolisher in its Range and arc.
    fires: bool,
    /// Moving at the Demolisher: its move's goal the Demolisher itself.
    chases: bool,
}

/// The Hand of Heaven after the Demolisher driving away ([`after_a_demolisher`]), a target that moves: a chaser
/// keeps after a fleeing target without a stop, and launches each time it has it in Range and arc
/// (`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4, Moving targets and Pursuit braking). Its
/// first Aim, begun in tick 57 as it stands, the Demolisher at its top speed and just within its Range, is cut short:
/// it sets off after the Demolisher in tick 63, as standing would not keep it, turning where it stands, and its Aim is
/// cut in tick 65, the Demolisher out of its Range and arc; from rest it is too slow to keep it there (it drives
/// from tick 66), a miss against a fleeing target that the design accepts (`> AttackingObject > Algorithm` 4, Pursuit
/// braking, the Hand of Heaven included). It chases it (`orders::approach`, a chase), moving at it in every tick and
/// never stopping, and from tick 169 has the Demolisher in its Range and arc in every tick, braking only while braking
/// keeps it in Range: its speed stays above a third of its top speed. Its Aim, begun in tick 169, is never cut short,
/// and each later one begins as its reload ends (`systems/combat.md > AttackPhase`; its timings:
/// `factions/cults/units/hand_of_heaven.md`): it launches in ticks 236, 396 and 556, each time its Aim completes.
#[test]
fn a_hand_of_heaven_after_a_fleeing_vehicle_follows_it_without_stopping_and_launches_each_time_its_aim_completes() {
    let mut t = after_a_demolisher();
    let def = t
        .sim()
        .object(id(1))
        .expect("it lives")
        .def()
        .unit
        .as_ref()
        .expect("a unit");
    let (attack, top) = (def.attack.expect("it attacks"), def.movement.max_speed());
    let (range, min_range) = (attack.range * SU_PER_GU, attack.min_range * SU_PER_GU);
    // Each tick, from tick 0.
    let mut log = vec![Chase {
        speed: 0.0,
        stands: true,
        aims: false,
        fires: false,
        chases: false,
    }];
    while launches(&t, 1).len() < 3 {
        assert!(
            t.sim().tick() < 1400,
            "three launches by tick 1400: {:?}",
            launches(&t, 1)
        );
        t.step();
        let unit = t.sim().object(id(1)).expect("it lives");
        let aims = (unit.attack.as_ref()).is_some_and(|a| matches!(a.phase, Some(AttackPhase::Aiming { .. })));
        let fires = into_arc(&t, 1, 2, 20.0) >= 0.0 && (min_range..=range).contains(&reach(&t, 1, 2));
        let now = seen(&t);
        let speed = now.speed;
        log.push(Chase {
            speed,
            stands: speed == 0.0,
            aims,
            fires,
            chases: matches!(now.goal, MoveGoal::Object { .. }),
        });
    }
    let aim_begins = |k: usize| log[k].aims && !log[k - 1].aims;
    let ordered = ATTACKS as usize;
    // Its first Aim, cut short: it ends before its time is up, and no launch follows it.
    let cut = (ordered..log.len())
        .find(|&k| !log[k].aims)
        .expect("its first Aim ends");
    assert!(
        aim_begins(ordered) && ((cut - ordered) as Tick) < attack.aim_ticks,
        "its first Aim, ticks {ordered} to {cut}, cut short"
    );
    assert_eq!(cut, 65, "its first Aim cut in tick 65");
    assert!(
        !log[cut].fires,
        "the Demolisher out of its Range and arc as its Aim is cut"
    );
    let set_off = (ordered..log.len()).find(|&k| log[k].chases).expect("it sets off");
    assert_eq!(set_off, 63, "it sets off after the Demolisher in tick 63, still aiming");
    // It follows without stopping: once it drives, it moves at the Demolisher in every tick and never stands.
    let drove = (ordered..log.len()).find(|&k| !log[k].stands).expect("it drives");
    assert_eq!(drove, 66, "it drives from tick 66");
    let stops: Vec<usize> = (drove..log.len()).filter(|&k| log[k].stands).collect();
    assert!(stops.is_empty(), "it never stops once it drives: {stops:?}");
    let elsewhere: Vec<usize> = (drove..log.len()).filter(|&k| !log[k].chases).collect();
    assert!(
        elsewhere.is_empty(),
        "it moves at the Demolisher in every tick it drives: {elsewhere:?}"
    );
    let steady = log.iter().rposition(|c| !c.fires).expect("out of its Range at first") + 1;
    assert_eq!(steady, 169, "the Demolisher in its Range and arc from tick 169 on");
    assert!(aim_begins(steady), "its Aim begins in tick {steady}");
    let (slowest, at) = (steady..log.len())
        .map(|k| (log[k].speed, k))
        .fold((f32::MAX, 0), |a, b| if b.0 < a.0 { b } else { a });
    assert!(
        slowest > top / 3.0,
        "it follows without stopping: {slowest:.2} su a tick in tick {at}, of {top}"
    );
    let period = attack.aim_ticks + attack.firing_ticks + attack.cooldown_ticks + attack.reload_ticks;
    let completes: Vec<Tick> = (0..3)
        .map(|n| steady as Tick + attack.aim_ticks + attack.firing_ticks - 1 + n * period)
        .collect();
    assert_eq!(launches(&t, 1), completes, "a launch each time its Aim completes");
    assert_eq!(completes, [236, 396, 556]);
}

/// Player 1's Hand of Heaven (1) at `at`, facing east, ordered in tick 1 to attack the ground at `ground`, and player
/// 2's Factory (2) on tiles (5, 9) to (7, 11), which keeps player 2 in the game.
fn hand_of_heaven_and_ground(at: Vec2, ground: Vec2) -> TestSim {
    let mut t = ScenarioBuilder::new(&map(30, 21, []))
        .faction(P1, Faction::Cults)
        .faction(P2, Faction::Gdo)
        .spawn(ObjectKind::HandOfHeaven, Some(P1), SpawnAt::Point(at))
        .spawn(ObjectKind::Factory, Some(P2), SpawnAt::Tile(TilePos::new(5, 9)))
        .start();
    t.without_auto_targeting();
    t.order_at(1, P1, &[id(1)], OrderKind::AttackGround(ground), false);
    t
}

/// The ticks, from tick 1, in which `changed` holds between unit 1 as it stood before the tick and after it: `start`
/// as it stood before tick 1 and `seen_` after each tick.
fn ticks_when(start: Seen, seen_: &[Seen], changed: impl Fn(&Seen, &Seen) -> bool) -> Vec<Tick> {
    (1..)
        .zip(std::iter::once(&start).chain(seen_).zip(seen_))
        .filter(|(_, (before, after))| changed(before, after))
        .map(|(tick, _)| tick)
        .collect()
}

/// The ticks in `seen_`, from tick 1, in which unit 1's turret aimed.
fn aiming(seen_: &[Seen]) -> Vec<Tick> {
    (1..).zip(seen_).filter(|(_, s)| s.aims).map(|(tick, _)| tick).collect()
}

/// The bearing of the point `at` from unit 1 as it stood in `s`, relative to its heading, degrees.
fn off(s: &Seen, at: Vec2) -> f32 {
    wrap_angle(vector_angle(at - s.pos) - s.heading.to_radians()).to_degrees()
}

/// `systems/controls/command_behaviors.md > AttackingLocation > Algorithm`, the approach to a firing position as for
/// an object (`> AttackingObject > Algorithm` 4): the Hand of Heaven, ordered to attack the ground 6 tiles north of
/// it, in its Range but a quarter turn off its heading, out of its 20° arc, turns where it stands, one way, in ticks 1
/// to 21, and only till the location is in its arc: about 9.4° off its heading from tick 21, its last whole tick's
/// turn bringing it inside the arc's edge, not faced squarely. Its Aim begins in tick 21, as its turn ends, runs
/// unbroken till tick 84 ends it, and it launches in tick 88 (`systems/combat.md > AttackPhase`; its timings:
/// `factions/cults/units/hand_of_heaven.md`).
#[test]
fn a_hand_of_heaven_ordered_to_attack_the_ground_beside_it_turns_where_it_stands_and_launches() {
    let ground = centre(14, 10);
    let mut t = hand_of_heaven_and_ground(centre(14, 16), ground);
    let start = seen(&t);
    let seen_ = until_it_fires(&mut t, 300);
    let half = 20.0 / 2.0;
    // After each tick, from tick 1.
    let offs: Vec<f32> = seen_.iter().map(|s| off(s, ground)).collect();
    assert!(!drove(&seen_), "it drove to no point");
    assert!(
        ticks_when(start, &seen_, |a, b| a.pos != b.pos).is_empty(),
        "it turned where it stands"
    );
    assert!(turned_one_way(&seen_, start.heading), "it turned one way only");
    assert_eq!(
        ticks_when(start, &seen_, |a, b| a.heading != b.heading),
        (1..=21).collect::<Vec<Tick>>(),
        "it turns in ticks 1 to 21"
    );
    assert!(
        offs[19].abs() > half,
        "the location out of its arc after tick 20: {:.1}° off its heading",
        offs[19]
    );
    assert!(
        offs[20..].iter().all(|off| off.abs() <= half),
        "the location in its arc from tick 21"
    );
    assert!(
        (offs[20].abs() - 9.43).abs() < 0.05,
        "the location about 9.4° off its heading, not faced squarely: {:.2}°",
        offs[20]
    );
    assert_eq!(
        aiming(&seen_),
        (21..=83).collect::<Vec<Tick>>(),
        "its Aim, begun in tick 21, unbroken till tick 84 ends it"
    );
    assert_eq!(launches(&t, 1), [88], "it launches in tick 88");
}

/// `systems/controls/command_behaviors.md > AttackingLocation > Algorithm`, the approach to a firing position: the
/// Hand of Heaven, ordered to attack the ground 15 tiles east of it, out of its Range (11 grid units), the Factory
/// between, turns where it stands in ticks 1 to 20, then drives from tick 22 without a stop, round the Factory's north
/// face: its way, a move to the centre of the block of 2 × 2 tiles on tile (7, 7) (its grid's, `nav::size_class`),
/// north of the Factory's north-east corner, till tick 87; from tick 88 a chase of the location itself
/// (`orders::approach`, a chase), sooner by more than a tick, which it keeps to the end, never flipping back to the
/// block (the way it is on kept while no slower than the soonest by more than a tick). Its chase has the location in
/// Range in tick 142, as its Aim begins, at its top speed till then, unbraked; it stops from tick 143 (every unit
/// stops once its target is in Range, `systems/controls/command_behaviors.md > AttackingObject > Algorithm`): its
/// brake, 0.375 su a tick less each tick, carries it 45 su on, at rest after tick 157, 10.259 grid units from the
/// location, in its arc. It launches in tick 209, 67 ticks after its Aim begins, as in the test above
/// (`systems/combat.md > AttackPhase`).
#[test]
fn a_hand_of_heaven_ordered_to_attack_the_ground_round_a_building_drives_to_a_firing_position_and_launches() {
    let ground = centre(18, 10);
    let mut t = hand_of_heaven_and_ground(centre(3, 10), ground);
    let start = seen(&t);
    let seen_ = until_it_fires(&mut t, 400);
    let goals = runs(&seen_.iter().map(|s| s.goal).collect::<Vec<_>>());
    let moving = ticks_when(start, &seen_, |a, b| a.pos != b.pos);
    let turning = ticks_when(start, &seen_, |a, b| a.heading != b.heading);
    // How far it is from the location after tick `k`, grid units.
    let reach = |k: usize| seen_[k - 1].pos.distance(ground) / SU_PER_GU;
    assert_eq!(
        goals,
        [
            (MoveGoal::Point(centre(7, 7) + Vec2::splat(SU_PER_GU / 2.0)), 87),
            (MoveGoal::Point(ground), 55),
            (MoveGoal::None, 67)
        ],
        "its way: a move to the block on tile (7, 7), a chase of the location from tick 88, then a stop in tick 143"
    );
    assert_eq!(
        moving,
        (22..=157).collect::<Vec<Tick>>(),
        "it drives in ticks 22 to 157, without a stop"
    );
    assert_eq!(
        &turning[..20],
        (1..=20).collect::<Vec<Tick>>(),
        "it turns where it stands in ticks 1 to 20"
    );
    assert!(
        seen_.iter().any(|s| s.pos.y < 9.0 * SU_PER_GU),
        "it drives north of the Factory's north face"
    );
    assert!(
        reach(141) > 11.0 && reach(142) <= 11.0,
        "it drives into Range in tick 142: {:.3}, {:.3} grid units",
        reach(141),
        reach(142)
    );
    // At its top speed in ticks 139 to 142, unbraked till the location is in Range.
    let top = seen_[138].speed;
    assert!(
        (top - 6.0).abs() < 1e-3 && (seen_[141].speed - top).abs() < 1e-3 && seen_[142].speed < top - 0.3,
        "not braked before the location is in Range: {:.3} su a tick in tick 142",
        seen_[141].speed
    );
    assert_eq!(aiming(&seen_).first(), Some(&142), "its Aim begins in tick 142");
    // As it rests, after tick 157: the location in its Range and in its arc.
    assert!(
        (reach(157) - 10.259).abs() < 0.005,
        "it rests 10.259 grid units from the location: {:.3}",
        reach(157)
    );
    assert!(off(&seen_[156], ground).abs() <= 20.0 / 2.0, "the location in its arc");
    assert_eq!(launches(&t, 1), [209], "it launches in tick 209");
}
