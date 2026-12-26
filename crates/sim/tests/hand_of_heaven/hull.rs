//! Aiming by the hull (`factions/cults/units/hand_of_heaven.md > TurretAttributes`): its attack comes from its
//! launcher, a turret (`systems/combat.md > TurretSource`), whose sequence starts only at a target within its arc
//! (`systems/controls/command_behaviors.md > AttackingObject` 2). Out of the arc it goes the soonest way to a firing
//! position, its heading there included (`orders::approach`; `AttackingObject > Algorithm` 4): where that way turns
//! where it stands, its behaviour asks the movement step, phase 5d, to turn its hull (`Unit::turn_hull`,
//! `Mover::turn_to`), which spins it by the SpinRate of a TrackedVehicle at rest
//! (`systems/units.md > SpeedTurnRadiusMovement`), 3.84° a tick, as far as its Silhouette stays free: once any
//! part of the target (a building's footprint) is within ±10° of its heading (`AttackingObject` 2), it aims, and
//! aiming, its hull turns on only till the target's centre is at the edge of that arc (`AttackingObject` 2, Aiming:
//! turret first, then hull). Farther out than its ways are planned it drives toward the target as any attacker does
//! (MovingToObject, step 4).

use sc_sim::math::{self, PI};
use sc_sim::mover::{MoveGoal, Orientation};
use sc_sim::orders::state::Auto;
use sc_sim::testing::invariants::Invariants;
use sc_sim::{DebugCommand, Sim, TickInputs};

use super::*;

/// The Hand of Heaven's SpinRate (15/7 radians a second, about 123°; 3.84° a tick) and its launcher's half arc.
const SPIN: f32 = sc_sim::units::per_sec(15.0 / 7.0);
/// Its un-sticking creep a tick from rest (`movement::creep_speed`): 12 su a second.
const CREEP: f32 = sc_sim::units::per_sec(12.0);
/// Where the Hand of Heaven stands beside the wall of [`beside_a_wall`]: in tile column 6, its side 12 su from the face
/// of the mountains on row 3.
const BY_THE_WALL: Vec2 = Vec2::new(6.5 * SU_PER_GU, 4.0 * SU_PER_GU + 34.0 + 12.0);
const HALF_ARC: f32 = 10.0 * PI / 180.0;

/// Player 1's Hand of Heaven (1) at the centre of tile (10, 4), facing east, and player 2's Junkyard (2) on tiles (9,
/// 15) to (11, 17), its centre 12 tiles due south; player 1's Recruit (3) beside the Junkyard, its spotter, and player
/// 2's Storage (4), which keeps it in the game.
fn south() -> TestSim {
    let mut t = cults(24, 24)
        .spawn(HAND, Some(P1), point(centre(10, 4)))
        .spawn(ObjectKind::Junkyard, Some(P2), tile(9, 15))
        .spawn(ObjectKind::Recruit, Some(P1), point(centre(14, 16)))
        .spawn(ObjectKind::Storage, Some(P2), tile(20, 1))
        .start();
    t.without_auto_targeting();
    t
}

/// The angle off unit 1's heading of `at`, radians, unsigned.
fn off_heading(t: &TestSim, at: Vec2) -> f32 {
    let to = at - t.pos(1);
    math::wrap_angle(math::vector_angle(to) - facing(t, 1)).abs()
}

/// Whether any part of a building's footprint, `tiles` × `tiles` tiles centred on `at` (the Junkyard's 3 × 3), is
/// within unit `n`'s launcher's arc, as aiming needs (`systems/controls/command_behaviors.md > AttackingObject >
/// Algorithm` 2): the bearings of its corners off unit `n`'s heading, signed, reach into ±10°. For a footprint less
/// than a half turn off its heading.
fn footprint_in_arc(t: &TestSim, n: u32, at: Vec2, tiles: f32) -> bool {
    let half = tiles / 2.0 * SU_PER_GU;
    let offs = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)].map(|(x, y): (f32, f32)| {
        let to = at + Vec2::new(x * half, y * half) - t.pos(n);
        math::wrap_angle(math::vector_angle(to) - facing(t, n))
    });
    let lo = offs.iter().copied().fold(f32::MAX, f32::min);
    let hi = offs.iter().copied().fold(f32::MIN, f32::max);
    lo <= HALF_ARC && hi >= -HALF_ARC
}

/// A stopped Hand of Heaven facing 90° away from a building in range turns its hull, then aims, then fires. Ordered to
/// attack the Junkyard due south, a quarter turn off its heading, in range, the Hand of Heaven stands, and phase 5d
/// spins its hull at its SpinRate (`movement::turn_in_place`), eighteen full ticks and a part of a nineteenth, not a
/// space unit moved: it turns only as far as a heading from which part of the Junkyard is inside its launcher's ±10°,
/// not squarely at it (`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4, Approach to a firing
/// position), so its last tick's turn is short. The Junkyard's near corner is then at the edge of the arc though its
/// centre is more than 10° off (any part of it counts, `AttackingObject` 2): it starts aiming in tick 19, for 2 s, and
/// fires: the missile leaves from where it stood at the order. Aiming, its hull turns on, on the spot, only till the
/// Junkyard's centre is 10° off its heading, at the edge of the launcher's arc (`AttackingObject` 2, Aiming).
#[test]
fn facing_90_degrees_away_it_spins_its_hull_then_aims_then_fires() {
    let mut t = south();
    let (start, at) = (t.pos(1), t.pos(2));
    assert_eq!(at - start, Vec2::new(0.0, TWELVE_TILES));
    assert!((off_heading(&t, at) - PI / 2.0).abs() < 1e-6, "a quarter turn off");
    order(&mut t, 1, P1, &[1], OrderKind::Attack(id(2)));
    let mut turned = Vec::new();
    let mut aiming_from = None;
    while aiming_from.is_none() {
        let was = facing(&t, 1);
        t.step();
        turned.push(math::wrap_angle(facing(&t, 1) - was));
        if matches!(phase(&t, 1), Some(AttackPhase::Aiming { .. })) {
            aiming_from = Some(t.sim().tick());
        }
        assert!(t.sim().tick() < 30 * 2, "turned {turned:?}, {:?}", phase(&t, 1));
    }
    let aiming_from = aiming_from.unwrap();
    assert_eq!(aiming_from, 19, "turned {turned:?}");
    assert!(
        footprint_in_arc(&t, 1, at, 3.0),
        "a part of it within the arc once aiming"
    );
    assert!(
        off_heading(&t, at) > HALF_ARC,
        "its centre not: {}",
        off_heading(&t, at)
    );
    let (last, full) = turned.split_last().unwrap();
    assert!(
        full.iter().all(|&turn| (turn - SPIN).abs() < 1e-6) && (0.0..SPIN).contains(last),
        "clockwise, SpinRate a tick, the last short: {turned:?}"
    );
    assert_eq!(t.pos(1), start, "on the spot");
    until(&mut t, 80 * 2, "the launch", |t| !launches(t).is_empty());
    let [launch] = launches(&t)[..] else {
        panic!("one missile: {:?}", launches(&t));
    };
    assert_eq!(launch.tick, aiming_from + AIM + FIRING - 1, "2 s aimed, 0.125 s fired");
    assert_eq!((launch.from, launch.to), (start, at));
    assert!(
        (off_heading(&t, at) - HALF_ARC).abs() < 1e-5 && facing(&t, 1) > turned.iter().sum::<f32>(),
        "its hull turned on till the centre is at the arc's edge: {}",
        facing(&t, 1)
    );
    assert_eq!(t.pos(1), start, "still on the spot");
}

/// `systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4, Approach to a firing position;
/// `factions/cults/units/hand_of_heaven.md`: a building behind it, off its path, it turns to on the spot only as far
/// as a heading from which part of the building is inside its arc, its centre not, and fires, never driving.
#[test]
fn a_building_behind_it_off_its_path_it_turns_to_on_the_spot_and_fires_never_driving() {
    let mut t = cults(40, 18)
        .spawn(ObjectKind::DeploymentCenter, Some(P2), tile(5, 7))
        .spawn(ObjectKind::Recruit, Some(P1), point(Vec2::new(544.0, 352.0)))
        .spawn(HAND, Some(P1), point(Vec2::new(1216.0, 576.0)))
        .start();
    t.without_auto_targeting();
    let (start, at) = (t.pos(3), t.pos(1));
    order(&mut t, 1, P1, &[2], OrderKind::Hold);
    order(&mut t, 4, P1, &[3], OrderKind::Attack(id(1)));
    let mut aiming_from = None;
    while launches(&t).is_empty() {
        t.step();
        assert_eq!(t.pos(3), start, "tick {}: on the spot", t.sim().tick());
        if aiming_from.is_none() && matches!(phase(&t, 3), Some(AttackPhase::Aiming { .. })) {
            aiming_from = Some(t.sim().tick());
            let off = math::wrap_angle(math::vector_angle(at - start) - facing(&t, 3));
            // Not squarely at it: a part of the building is within the arc, its centre not.
            assert!(off.abs() > HALF_ARC, "the centre outside the arc: {off}");
            assert!(footprint_in_arc(&t, 3, at, 4.0), "a part of it within the arc: {off}");
        }
        assert!(t.sim().tick() < 80 * 2, "{:?}", phase(&t, 3));
    }
    let aiming_from = aiming_from.expect("it aimed");
    assert!(
        aiming_from <= 4 + 45,
        "π less the half arc at 3.84° a tick: aiming from {aiming_from}"
    );
    let [launch] = launches(&t)[..] else {
        panic!("one missile: {:?}", launches(&t));
    };
    assert_eq!(launch.tick, aiming_from + AIM + FIRING - 1);
    assert_eq!((launch.target, launch.from, launch.to), (Some(id(1)), start, at));
}

/// Player 1's Hand of Heaven (1) at [`BY_THE_WALL`], facing east, its side 12 su from a row of mountains on row 3, and
/// player 2's Junkyard (2) on tiles (5, 11) to (7, 13), its centre 498 su due south: a quarter turn, of which the wall
/// allows the Hand of Heaven only about 11° where it stands (its corners 72.5 su from its centre, 46 from the wall's
/// face). Player 1's Recruit (3) beside the Junkyard spots it, and player 2's Storage (4) keeps player 2 in the game.
/// The Hand of Heaven is ordered to attack the Junkyard in tick 1.
fn beside_a_wall() -> TestSim {
    let mut rows = vec![".".repeat(20); 16];
    rows[3] = "M".repeat(20);
    let mut t = ScenarioBuilder::new(&rows.join("\n"))
        .faction(P1, Faction::Cults)
        .faction(P2, Faction::Cults)
        .spawn(HAND, Some(P1), point(BY_THE_WALL))
        .spawn(ObjectKind::Junkyard, Some(P2), tile(5, 11))
        .spawn(ObjectKind::Recruit, Some(P1), point(centre(9, 10)))
        .spawn(ObjectKind::Storage, Some(P2), tile(15, 6))
        .start();
    t.without_auto_targeting();
    order(&mut t, 1, P1, &[1], OrderKind::Attack(id(2)));
    t
}

/// `systems/units.md > UnitCollision > Collision Response (Un-sticking)`: its spin to the heading its way plans
/// (`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4, part of the Junkyard in the arc) is cut by
/// the wall, and made as far as a push clear frees it (`World::push_clear_turn`): each tick, the largest part of its
/// spin, within a 32nd, that a push of at most its creep's speed frees, along the direction in 45° steps round straight
/// back that frees it by the least. So it backs off the wall, never faster than its creep, its spin a part of its
/// SpinRate a tick, till its centre is about its half diagonal, 72.5 su, from the wall's face, 26.5 su off its start.
/// Its spin is free from there, and it aims in tick 85.
#[test]
fn beside_a_wall_its_spin_is_cut_and_it_creeps_off_toward_the_target_then_fires() {
    let mut t = beside_a_wall();
    let (at, target) = (t.pos(1), t.pos(2));
    assert_eq!(target - at, Vec2::new(0.0, 498.0));
    let mut aiming_from = None;
    while aiming_from.is_none() {
        let (was, was_at) = (facing(&t, 1), t.pos(1));
        t.step();
        let turned = math::wrap_angle(facing(&t, 1) - was);
        assert!(
            (0.0..=SPIN + 1e-6).contains(&turned),
            "tick {}: {turned}",
            t.sim().tick()
        );
        // Within f32's rounding of positions a few hundred su from the origin.
        let moved = t.pos(1) - was_at;
        assert!(
            moved.length() <= CREEP + 1e-3,
            "tick {}: backed off by its creep's speed at most: {moved}",
            t.sim().tick()
        );
        if matches!(phase(&t, 1), Some(AttackPhase::Aiming { .. })) {
            aiming_from = Some(t.sim().tick());
        }
        assert!(t.sim().tick() < 60 * 2, "{}", t.ascii(Some(t.pos(1))));
    }
    assert_eq!(aiming_from, Some(85));
    // Its half diagonal from the wall's face, less the 46 su it starts at, within a tick's push.
    let off_wall = Vec2::new(64.0, 34.0).length() - 46.0;
    assert!(
        (t.pos(1).y - at.y - off_wall).abs() <= CREEP,
        "backed off the wall till its spin is free: {}",
        t.pos(1) - at
    );
    assert!(
        footprint_in_arc(&t, 1, target, 3.0),
        "a part of it within the arc once aiming"
    );
    assert!(
        off_heading(&t, target) > HALF_ARC,
        "its centre not: {}",
        off_heading(&t, target)
    );
    let from = t.pos(1);
    until(&mut t, 80 * 2, "the launch", |t| !launches(t).is_empty());
    let [launch] = launches(&t)[..] else {
        panic!("one missile: {:?}", launches(&t));
    };
    assert_eq!((launch.target, launch.from, launch.to), (Some(id(2)), from, target));
}

/// **Negative test** of I5/I7's exception for the hull aim (`docs/movement.md > 8`): a unit without a goal that turned
/// in place toward its aim in a tick, its Orientation Turning, may move in it by the un-sticking creep's speed at most
/// (`movement::creep_speed`). The Hand of Heaven beside the wall backs off the wall in tick 3, its spin cut short, by
/// the creep's speed at most (`World::push_clear_turn`), and the invariants hold; edited to have moved the creep's
/// speed farther, or to be Maintaining its facing, it breaks I5/I7. The state is edited, as in `movement_separate.rs`:
/// the movement step never does this.
#[test]
fn only_a_unit_turning_to_its_aim_creeps_and_only_by_its_acceleration() {
    let mut t = beside_a_wall();
    t.run_until(2);
    let (before, at) = (t.sim().clone(), t.pos(1));
    t.step();
    let moved = t.pos(1) - at;
    assert!(
        moved.y > 0.0 && moved.length() <= CREEP,
        "it backs off the wall in tick 3, by its creep's speed at most: {moved}"
    );
    let edited = |edit: fn(&mut serde_json::Value)| {
        let mut json = serde_json::to_value(t.sim()).expect("a state serializes");
        let objects = json["objects"].as_array_mut().expect("the objects are a list");
        let hand = objects
            .iter_mut()
            .find(|o| o["id"] == 1)
            .expect("the Hand of Heaven is in the state");
        edit(hand);
        let after: Sim = serde_json::from_value(json).expect("the edited state loads");
        let result = Invariants::new(&before).check(&after, &TickInputs::default());
        result.err().map(|violation| violation.invariant)
    };
    assert_eq!(edited(|_| {}), None, "as the step left it");
    assert_eq!(
        edited(|hand| hand["pos"][1] = (hand["pos"][1].as_f64().unwrap() + f64::from(CREEP)).into()),
        Some("I5/I7"),
        "more than its creep"
    );
    assert_eq!(
        edited(|hand| hand["mover"]["orientation"] = "Maintaining".into()),
        Some("I5/I7"),
        "not turning"
    );
}

/// A map 30 × 20 whose rows 7 and 8 are cliff from side to side, and whose row 11 too is cliff west of column
/// `open_from` (30: none), so that rows 9 and 10 are a corridor two tiles wide that far, too narrow for its hull to
/// turn in: player 1's Hand of Heaven (1) in tile column 10 on row 9, facing east along the cliff, its side 12 su from
/// the cliff's face, and player 2's Junkyard (2) across the cliff on tiles (9, 1) to (11, 3), its centre due north, a
/// quarter turn off its heading, in its range and sight (5.7 grid units from its centre to the Junkyard's edge, beyond
/// its MinRange of 3), with player 2's Storage (3) in the far
/// corner, which keeps player 2 in the game; with a `spotter`, player 1's Recruit (4) north of the cliff beside the
/// Junkyard, which sees it wherever the Hand of Heaven goes. Its spin toward the Junkyard is cut where a corner meets
/// the cliff, some 26° round, and its creep toward the Junkyard takes it into the cliff: it can't turn its hull to the
/// Junkyard where it stands (`systems/controls/command_behaviors.md > AttackingObject > Can't aim from where it
/// stands`).
fn along_a_cliff(open_from: usize, spotter: bool) -> TestSim {
    let mut rows = vec![".".repeat(30); 20];
    rows[7] = "c".repeat(30);
    rows[8] = "c".repeat(30);
    rows[11] = "c".repeat(open_from) + &".".repeat(30 - open_from);
    let game = ScenarioBuilder::new(&rows.join("\n"))
        .faction(P1, Faction::Cults)
        .faction(P2, Faction::Cults)
        .spawn(
            HAND,
            Some(P1),
            point(Vec2::new(10.5 * SU_PER_GU, 9.0 * SU_PER_GU + 34.0 + 12.0)),
        )
        .spawn(ObjectKind::Junkyard, Some(P2), tile(9, 1))
        .spawn(ObjectKind::Storage, Some(P2), tile(26, 14));
    match spotter {
        true => game.spawn(ObjectKind::Recruit, Some(P1), point(centre(14, 2))),
        false => game,
    }
    .start()
}

#[test]
fn along_a_cliff_with_its_target_across_it_it_moves_clear_turns_and_fires() {
    let mut t = along_a_cliff(0, false);
    t.without_auto_targeting();
    let (start, target) = (t.pos(1), t.pos(2));
    assert_eq!(start - target, Vec2::new(0.0, 462.0));
    order(&mut t, 1, P1, &[1], OrderKind::Attack(id(2)));
    until(&mut t, 120 * 2, "the launch", |t| !launches(t).is_empty());
    let [launch] = launches(&t)[..] else {
        panic!("one missile: {:?}", launches(&t));
    };
    assert_eq!((launch.target, launch.to), (Some(id(2)), target));
    let moved = launch.from - start;
    // Its half diagonal clear of the cliff's face, less the 46 su it starts at.
    assert!(
        moved.y > Vec2::new(64.0, 34.0).length() - 46.0 && moved.length() <= 34.0,
        "a short way clear of the cliff: {moved}"
    );
    assert!(footprint_in_arc(&t, 1, target, 3.0), "turned to it");
    let current = t.sim().object(id(1)).and_then(|o| o.orders.as_ref()?.current.as_ref());
    assert!(current.is_some(), "the Attack goes on");
}

/// `systems/controls/command_behaviors.md > AttackingObject`
#[test]
fn ordered_from_a_corridor_with_no_room_to_turn_near_it_goes_round_to_a_spot_and_fires() {
    let mut t = along_a_cliff(18, true);
    t.without_auto_targeting();
    let (start, target) = (t.pos(1), t.pos(2));
    order(&mut t, 1, P1, &[1], OrderKind::Attack(id(2)));
    t.run_until(2);
    until(&mut t, 600 * 2, "the launch", |t| {
        let current = t.sim().object(id(1)).and_then(|o| o.orders.as_ref()?.current.as_ref());
        assert!(current.is_some(), "tick {}: the Attack goes on", t.sim().tick());
        !launches(t).is_empty()
    });
    let launch = launches(&t)[0];
    assert_eq!((launch.target, launch.to), (Some(id(2)), target));
    assert!(
        launch.from.y > 11.0 * SU_PER_GU && launch.from.distance(start) > 2.0 * SU_PER_GU,
        "beyond the corridor's south wall: {}",
        launch.from
    );
    assert!(footprint_in_arc(&t, 1, target, 3.0), "turned to it");
}

/// The same with an idle Hand of Heaven auto-acquiring the target: it repositions within its 4 GU leash, or disengages
/// if the only spot is farther away. Idle along the cliff ([`along_a_cliff`]), its auto-targeting acquires the
/// Junkyard, and it moves the same 32 su or so clear, within its IdleLeashDistance of where it acquired it, turns and
/// fires. In the corridor two tiles wide whose end is 7 grid units east (`along_a_cliff(18, false)`), it has no room to
/// turn within its leash: it disengages (`systems/controls/behaviors.md > BaseAutoTargeting`), stands where it is and
/// never fires, its auto-targeting taking the Junkyard again every 32 ticks (`Orders::give_up_retry_ticks`) and
/// disengaging again.
#[test]
fn idle_along_a_cliff_it_repositions_within_its_leash_or_disengages() {
    let mut t = along_a_cliff(0, false);
    let (start, target) = (t.pos(1), t.pos(2));
    until(&mut t, 120 * 2, "the launch", |t| !launches(t).is_empty());
    let [launch] = launches(&t)[..] else {
        panic!("one missile: {:?}", launches(&t));
    };
    assert_eq!((launch.target, launch.to), (Some(id(2)), target));
    let moved = launch.from - start;
    // Its half diagonal clear of the cliff's face, less the 46 su it starts at.
    assert!(
        moved.y > Vec2::new(64.0, 34.0).length() - 46.0 && moved.length() <= 34.0,
        "a short way clear of the cliff: {moved}"
    );

    let mut t = along_a_cliff(18, false);
    let start = t.pos(1);
    let mut engaged = 0;
    for _ in 0..200 {
        t.step();
        let o = t.sim().object(id(1)).expect("the Hand of Heaven");
        let orders = o.orders.as_ref().expect("a unit's orders");
        engaged += u32::from(matches!(orders.auto, Auto::Engaging { .. }));
        assert!(o.pos.distance(start) < 1.0, "tick {}: it stays", t.sim().tick());
    }
    assert_eq!(launches(&t), [], "never fired");
    assert!(engaged <= 8, "engaged only as it acquires: {engaged} ticks");
}

/// `core/game_rules.md > On Defeat`
#[test]
fn a_unit_that_creeps_in_the_tick_its_owner_is_defeated_keeps_the_invariants() {
    let mut rows = vec![".".repeat(20); 16];
    rows[3] = "M".repeat(20);
    let mut t = ScenarioBuilder::new(&rows.join("\n"))
        .faction(P1, Faction::Cults)
        .faction(P2, Faction::Cults)
        .spawn(HAND, Some(P1), point(BY_THE_WALL))
        .spawn(ObjectKind::Junkyard, Some(P2), tile(5, 11))
        .spawn(ObjectKind::Recruit, Some(P1), point(centre(9, 10)))
        .spawn(ObjectKind::Storage, Some(P2), tile(15, 6))
        .spawn(ObjectKind::Storage, Some(P1), tile(15, 12))
        .start();
    t.without_auto_targeting();
    order(&mut t, 1, P1, &[1], OrderKind::Attack(id(2)));
    t.debug_at(3, DebugCommand::Remove { id: id(5) });
    t.run_until(2);
    let at = t.pos(1);
    t.step();
    assert!(
        t.sim().player(P1).is_some_and(|p| p.is_defeated()),
        "player 1 is defeated in tick 3"
    );
    let hand = t.sim().object(id(1)).expect("the Hand of Heaven stays");
    assert_eq!(hand.owner, None, "neutral");
    let mut owned = beside_a_wall();
    owned.run_until(2);
    let owned_at = owned.pos(1);
    owned.step();
    assert_eq!(
        t.pos(1) - at,
        owned.pos(1) - owned_at,
        "it backed off in tick 3, as it does with an owner"
    );
    let mover = hand.mover.as_ref().expect("a unit moves");
    assert_eq!(
        (mover.goal, mover.orientation),
        (MoveGoal::None, Orientation::Maintaining),
        "stopped"
    );
}

/// [`south`]'s game with `player`'s unit of `kind` (5) as well, idle against the front half of the Hand of Heaven's
/// south side, 1 su off it: in the way of its corner as it turns toward the Junkyard.
fn beside(kind: ObjectKind, player: PlayerId) -> TestSim {
    let at = centre(10, 4);
    let mut t = cults(24, 24)
        .spawn(HAND, Some(P1), point(at))
        .spawn(ObjectKind::Junkyard, Some(P2), tile(9, 15))
        .spawn(ObjectKind::Recruit, Some(P1), point(centre(14, 16)))
        .spawn(ObjectKind::Storage, Some(P2), tile(20, 1))
        .spawn(kind, Some(player), point(at + Vec2::new(40.0, 48.5)))
        .start();
    t.without_auto_targeting();
    order(&mut t, 1, P1, &[1], OrderKind::Attack(id(2)));
    t
}

/// The crushes so far (`SimEvent::Crushed`): their tick, the crushed and the crusher.
fn crushes(t: &TestSim) -> Vec<(Tick, ObjectId, ObjectId)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::Crushed { id, crusher, .. } => Some((*tick, id, crusher)),
            _ => None,
        })
        .collect()
}

/// Its hull's spin crushes (`systems/units.md > UnitCollision > Crushing`: Silhouette overlap while Moving, Reversing
/// or Stationary + Turning): the turn that aims it is a turn in place. Player 2's Militant (5), idle against its south
/// side, dies in its first tick of turning toward the Junkyard and doesn't stop it: it aims from tick 19, as in the
/// open.
#[test]
fn turning_its_hull_to_aim_it_crushes_an_enemy_infantryman_its_hull_swings_into() {
    let mut t = beside(ObjectKind::Militant, P2);
    until(&mut t, 10 * 2, "aiming", |t| {
        matches!(phase(t, 1), Some(AttackPhase::Aiming { .. }))
    });
    assert_eq!(t.sim().tick(), 19);
    assert_eq!(crushes(&t), [(1, id(5), id(1))]);
}

/// No friendly crushing (`systems/units.md > UnitCollision > Crushing`): its own infantryman cuts its spin at contact,
/// and is asked to make way as one that cuts a turn on a path is, though a push clear frees a part of the spin
/// (`World::push_clear_turn`; `systems/units.md > Ground Collision > Friendly yielding`). Player 1's idle Recruit (5),
/// where the Militant above stood, round and 1 su off the side, meets it some 1.4° into the turn (its centre's distance
/// from the turned side, 48.5 cos θ − 40 sin θ − 34, down to its radius), and a push clear frees a little more: half
/// its spin, 1.9°, in tick 1, an eighth in each of ticks 2 to 4, measured. The Recruit steps aside from tick 5, and the
/// hull, spinning on, meets it again some 24.5° round in tick 11, its spin cut to a part again till the Recruit has
/// stepped out of its swing, east and south of where it stood, by tick 22. Then it spins free, 3.84° a tick, to the
/// 73° from which part of the Junkyard is in its arc (`systems/controls/command_behaviors.md > AttackingObject >
/// Algorithm` 4), and it aims from tick 31, twelve ticks later than in the open, nobody crushed.
#[test]
fn its_own_infantryman_in_the_way_of_its_hull_stops_it_then_steps_aside() {
    let mut t = beside(ObjectKind::Recruit, P1);
    let at = t.pos(5);
    let mut trace = Vec::new();
    while !matches!(phase(&t, 1), Some(AttackPhase::Aiming { .. })) && t.sim().tick() < 120 {
        t.step();
        trace.push((t.sim().tick(), facing(&t, 1).to_degrees(), t.pos(5) - at));
    }
    let first = trace[0].1.to_radians();
    assert!(first <= SPIN / 2.0 + 1e-6, "cut at contact: {first}");
    assert_eq!(t.sim().tick(), 31);
    let moved = t.pos(5) - at;
    assert!(
        moved.x > 20.0 && moved.y > 0.0,
        "stepped aside, east and out of its hull's swing: {moved}"
    );
    assert_eq!(crushes(&t), []);
}

/// `systems/controls/behaviors.md > BaseAutoTargeting`
#[test]
fn idle_it_turns_its_hull_to_an_enemy_its_auto_targeting_acquires_and_fires() {
    let at = centre(10, 4);
    let mut t = cults(24, 16)
        .spawn(HAND, Some(P1), point(at))
        .spawn(ObjectKind::Militant, Some(P2), point(centre(10, 10)))
        .start();
    order(&mut t, 1, P2, &[2], OrderKind::Hold);
    let target = t.pos(2);
    until(&mut t, 80 * 2, "a launch", |t| !launches(t).is_empty());
    let [launch] = launches(&t)[..] else {
        panic!("one missile: {:?}", launches(&t));
    };
    assert_eq!((launch.target, launch.from, launch.to), (Some(id(2)), at, target));
    assert!(
        launch.tick <= 1 + 24 + AIM + FIRING,
        "a quarter turn, then 2 s aimed: {}",
        launch.tick
    );
    // Part of it in the arc, not squarely: its centre off the heading by at most the half arc and the angle its radius
    // makes from where the Hand of Heaven stands.
    let radius = ObjectKind::Militant.def().half_extents().expect("a Silhouette").x;
    let half_width = math::asin(radius / at.distance(target));
    assert!(
        off_heading(&t, target) <= HALF_ARC + half_width,
        "turned to it: {} off, its half-width {half_width}",
        off_heading(&t, target)
    );
    assert_eq!(t.pos(1), at, "on the spot");
}

/// `systems/controls/command_behaviors.md > HoldingPosition`; `systems/controls/commands.md > TurretCommandState > When
/// a lock ends`
#[test]
fn on_hold_its_hull_stays_put_as_its_target_walks_out_of_the_arc() {
    let at = centre(10, 10);
    let mut t = cults(30, 20)
        .spawn(HAND, Some(P1), point(at))
        .spawn(ObjectKind::Militant, Some(P2), point(centre(16, 10)))
        .start();
    t.without_auto_targeting();
    order(&mut t, 1, P1, &[1], OrderKind::Attack(id(2)));
    order(&mut t, 2, P1, &[1], OrderKind::Hold);
    order(
        &mut t,
        2,
        P2,
        &[2],
        OrderKind::Move(sc_sim::Target::Point(centre(16, 2))),
    );
    let mut edge = false;
    while t.sim().tick() < 160 {
        t.step();
        let tick = t.sim().tick();
        assert_eq!((t.pos(1), facing(&t, 1)), (at, 0.0), "tick {tick}: the hull stays put");
        let turret = t
            .sim()
            .object(id(1))
            .and_then(|o| o.attack.as_ref()?.turret)
            .unwrap_or_default();
        edge |= (turret.facing + HALF_ARC).abs() < 1e-6;
    }
    assert!(edge, "the launcher followed the Militant to the edge of its arc");
    assert!(off_heading(&t, t.pos(2)) > HALF_ARC, "the Militant out of the arc");
    let locked = t.sim().object(id(1)).and_then(|o| o.attack.as_ref()?.turret?.locked);
    assert_eq!(locked, None, "the lock dropped");
}

/// `systems/controls/command_behaviors.md > AttackingLocation`
#[test]
fn an_attack_ground_behind_it_spins_it_round_then_it_fires_there_again_and_again() {
    let at = centre(20, 6);
    let mut t = cults(32, 12).spawn(HAND, Some(P1), point(at)).start();
    t.without_auto_targeting();
    let ground = at - Vec2::new(10.0 * SU_PER_GU, 0.0);
    order(&mut t, 1, P1, &[1], OrderKind::AttackGround(ground));
    t.run_until(1 + 52 + 2 * (AIM + FIRING + COOLDOWN + RELOAD));
    let fired = launches(&t);
    assert!(fired.len() >= 2, "again and again: {fired:?}");
    // About 170° at its SpinRate first: 45 ticks.
    assert!(fired[0].tick < 1 + 48 + AIM + FIRING, "{fired:?}");
    for launch in &fired {
        assert_eq!((launch.target, launch.from, launch.to), (None, at, ground));
    }
    assert_eq!(t.pos(1), at, "on the spot");
    assert_eq!(
        fired[1].tick - fired[0].tick,
        AIM + FIRING + COOLDOWN + RELOAD,
        "one every 5 s"
    );
}
