//! A Reverse out of a dead end (`systems/controls/commands.md > Reverse`, `systems/controls/command_behaviors.md >
//! ReversingToLocation`), with the Artillery Rig (`factions/gdo/units/artillery_rig.md`: a TrackedVehicle, its
//! Silhouette 184 × 120 su): driven to the end of a corridor three tiles wide, too narrow to turn round in, it stays
//! there facing in; reversed to a point behind the corridor's mouth and off to one side, it backs out on its planned
//! path, turning by the tread law, and never turns round; so does the DrillUnit above ground, tracked as well. Sent
//! round on a move instead, the Rig turns as far as it fits, boxed in, and stays, till a Reverse backs it out. The
//! Seeker's is `vehicles::reverse`.

use sc_sim::defs::MovementModel;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{MOVEMENT_MODELS, MoveStatus, ObjectKind, SpawnAt, Vec2, math};

use super::{P1, centre, done, facing, flat, move_to, reverse_to, step};

const RIG: ObjectKind = ObjectKind::ArtilleryRig;

/// 26 × 15 tiles: open ground west of x = 12, and east of it a corridor three tiles (192 su) wide, rows 6 to 8, up to
/// a dead end at x = 22.
fn dead_end() -> String {
    let solid = |x: usize, y: usize| x >= 12 && !(x < 22 && (6..=8).contains(&y));
    (0..15)
        .map(|y| (0..26).map(|x| if solid(x, y) { 'M' } else { '.' }).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

/// One tick of a unit's move: its displacement, the facing it had before it and the angle it turned.
#[derive(Debug)]
pub(crate) struct Tick {
    pub moved: Vec2,
    pub was: f32,
    pub turned: f32,
}

/// What one unit's move came to: its ticks, and the turns planned for it and the deviations it met
/// (`MoveCounters`), with the tick of its first rejoin.
#[derive(Debug, Default)]
pub(crate) struct Drive {
    pub ticks: Vec<Tick>,
    pub turns: u32,
    pub rejoins: u32,
    pub rejoined: Option<usize>,
    pub repaths: u32,
}

impl Drive {
    /// Whether every move went along the unit's facing, or against it if `back`, or nowhere.
    pub(crate) fn all_one_way(&self, back: bool) -> Result<(), String> {
        let way = if back { -1.0 } else { 1.0 };
        match self
            .ticks
            .iter()
            .position(|tick| tick.moved.dot(math::facing_vector(tick.was)) * way < -1e-4)
        {
            Some(at) => Err(format!("tick {at} of the move: {:?}", self.ticks[at])),
            None => Ok(()),
        }
    }

    /// The most the unit's facing swung from `from`, radians.
    pub(crate) fn swing(&self, from: f32) -> f32 {
        let last = self.ticks.last().map_or(from, |tick| tick.was + tick.turned);
        (self.ticks.iter().map(|tick| tick.was).chain([last]))
            .map(|f| math::wrap_angle(f - from).abs())
            .fold(0.0, f32::max)
    }
}

/// Steps `t` until unit 1, of the movement model `model`, has no move under way, at most `ticks` ticks.
fn drive(t: &mut TestSim, model: MovementModel, ticks: u32) -> Drive {
    let at = MOVEMENT_MODELS.iter().position(|&m| m == model).expect("a model");
    let mut drive = Drive::default();
    for _ in 0..ticks {
        let was = facing(t, 1);
        let (moved, turned) = step(t, 1);
        drive.ticks.push(Tick { moved, was, turned });
        let moves = t.sim().move_counters();
        let (turns, deviations) = (moves.turn_waypoints, moves.deviations);
        drive.turns += turns.begun[at] + turns.later[at] + turns.first[at] + turns.cut[at] + turns.creep[at];
        drive.rejoins += deviations.rejoins[at];
        if drive.rejoins > 0 && drive.rejoined.is_none() {
            drive.rejoined = Some(drive.ticks.len() - 1);
        }
        drive.repaths += deviations.repaths_far[at] + deviations.repaths_line_cut[at];
        if done(t, 1) {
            return drive;
        }
    }
    panic!(
        "unit 1 still moving after {ticks} ticks: {:?}\n{}",
        t.mover(1),
        t.ascii(None)
    );
}

/// Unit 1, a `kind` of the movement model `model`, set down in the open west of [`dead_end`] and sent to the end of
/// its corridor: it drives in forwards and stays there facing in, east, 300 ticks on. Then reversed to `goal`: its
/// drive out, and the facing it had when it began.
pub(crate) fn out_of_a_dead_end(kind: ObjectKind, model: MovementModel, goal: Vec2) -> (TestSim, Drive, f32) {
    let map = dead_end();
    let mut t = ScenarioBuilder::new(&map)
        .spawn(kind, Some(P1), SpawnAt::Point(centre(5, 7)))
        .start();
    t.without_auto_targeting();
    let end = centre(20, 7);
    move_to(&mut t, 1, &[1], end);
    let inward = drive(&mut t, model, 2000);
    assert_eq!(t.status(1), MoveStatus::Arrived);
    assert!(t.pos(1).distance(end) < 1.0, "at the end: {}", t.pos(1));
    inward.all_one_way(false).expect("forwards all the way in");
    let (pos, faces) = (t.pos(1), facing(&t, 1));
    assert!(faces.abs() < 0.01, "facing in, east: {faces}");
    t.run(300);
    assert_eq!((t.pos(1), facing(&t, 1)), (pos, faces), "it stays there facing in");
    let tick = t.sim().tick() + 1;
    reverse_to(&mut t, tick, &[1], goal);
    let out = drive(&mut t, model, 3000);
    assert_eq!(
        t.status(1),
        MoveStatus::Arrived,
        "{:?}",
        (out.turns, out.rejoins, out.repaths)
    );
    assert!(t.pos(1).distance(goal) < 1.0, "on the point: {}", t.pos(1));
    (t, out, faces)
}

/// The ticks of a drive from its first that moves or turns the unit, whatever wait went first, up to the one in which
/// it rejoined its route.
fn to_rejoin(drive: &Drive) -> &[Tick] {
    let first = drive
        .ticks
        .iter()
        .position(|tick| tick.moved != Vec2::ZERO || tick.turned != 0.0);
    &drive.ticks[first.unwrap_or(0)..=drive.rejoined.expect("a rejoin")]
}

/// The Rig reversed to a point three tiles behind the dead end's mouth and four to the north backs out: every move
/// against its facing (`TestSim` holds each turn to the tread law at its speed, S1); its facing swung, as it turns its
/// tail north-west, by about 59°, the bearing of its path's last leg, and never by more than 65° from where it started
/// backing (round would be 180°). Its reverse numbers are its forward ones (ReverseMaxSpeed its MaxSpeed, its one
/// Acceleration), so it plans and drives its way out as a Rig set down at the dead end's end facing out, west, drives
/// it forwards to the same point: the same turns planned (at the corridor's mouth and at the corner after it) and the
/// same rejoin past the mouth, where the corner's speed it braked to leaves no clear arc from where it turns; move for
/// move up to that rejoin, its facing that one's turned round. Then, close by the mouth's corner, the two part within
/// the rounding of a facing against that facing turned round, and both end on the point heading the same way.
#[test]
fn a_rig_reversed_out_of_a_dead_end_backs_out_as_one_facing_out_drives_out() {
    let goal = centre(8, 3);
    let (t, out, faces) = out_of_a_dead_end(RIG, MovementModel::SpeedTurnRadius, goal);
    out.all_one_way(true).expect("backwards all the way out");
    let (swung, most) = (math::wrap_angle(facing(&t, 1) - faces), out.swing(faces));
    assert!(
        (55f32.to_radians()..62f32.to_radians()).contains(&swung),
        "tail north-west: {swung}"
    );
    assert!(most < 65f32.to_radians(), "never round: at most {most}");

    let map = dead_end();
    let mut ahead = ScenarioBuilder::new(&map)
        .spawn(RIG, Some(P1), SpawnAt::Point(centre(20, 7)))
        .start();
    // Turned out of the game's rules, which the invariants would take for a turn in a tick.
    ahead.check_invariants(false);
    ahead.face(1, math::PI);
    ahead.step();
    ahead.check_invariants(true);
    let tick = ahead.sim().tick() + 1;
    move_to(&mut ahead, tick, &[1], goal);
    let forwards = drive(&mut ahead, MovementModel::SpeedTurnRadius, 3000);
    assert_eq!(ahead.status(1), MoveStatus::Arrived);
    let counts = |drive: &Drive| (drive.turns, drive.rejoins, drive.repaths);
    assert_eq!(counts(&out), counts(&forwards));
    assert_eq!(counts(&out), (2, 1, 0));
    let (back, on) = (to_rejoin(&out), to_rejoin(&forwards));
    assert_eq!(back.len(), on.len());
    for (i, (back, on)) in back.iter().zip(on).enumerate() {
        assert!(back.moved.distance(on.moved) < 1e-3, "move {i}: {back:?} {on:?}");
        assert!(
            math::wrap_angle(back.was + math::PI - on.was).abs() < 1e-3,
            "move {i}: {back:?} {on:?}"
        );
    }
    assert!(math::wrap_angle(facing(&t, 1) + math::PI - facing(&ahead, 1)).abs() < 0.01);
}

/// The Rig at the dead end's end, facing in, ordered to a point behind the corridor's mouth: round in the corridor it
/// can't turn, its half diagonal (110 su) more than the corridor's half width (96 su). Its blocked spin pushes it clear
/// by the least push in any direction, back off the end wall its nose stood 4 su short of and off the corridor's
/// sides (`systems/units.md > UnitCollision > Collision Response (Un-sticking)`), till its corners touch both sides,
/// some 28° round, where no push frees it: boxed in, that
/// part of its turn doesn't happen. It turns only as far as it fits, its move ends there, short of the point, and it
/// stays; then the Reverse to the point backs it out.
#[test]
fn a_rig_sent_round_in_the_dead_end_turns_as_far_as_it_fits_boxed_in_and_a_reverse_backs_it_out() {
    let map = dead_end();
    let mut t = ScenarioBuilder::new(&map)
        .spawn(RIG, Some(P1), SpawnAt::Point(centre(5, 7)))
        .start();
    t.without_auto_targeting();
    let end = centre(20, 7);
    move_to(&mut t, 1, &[1], end);
    drive(&mut t, MovementModel::SpeedTurnRadius, 2000);
    assert!(t.pos(1).distance(end) < 1.0, "at the end: {}", t.pos(1));
    let (faces, goal) = (facing(&t, 1), centre(8, 3));
    let tick = t.sim().tick() + 1;
    move_to(&mut t, tick, &[1], goal);
    let round = drive(&mut t, MovementModel::SpeedTurnRadius, 2000);
    assert_ne!(t.status(1), MoveStatus::Arrived, "it can't get round");
    let swing = round.swing(faces);
    assert!(swing > 0.4 && swing < 0.55, "as far as it fits: {swing}");
    // Boxed in, it stays.
    let (pos, facing_now) = (t.pos(1), facing(&t, 1));
    for _ in 0..100 {
        t.step();
    }
    assert_eq!((t.pos(1), facing(&t, 1)), (pos, facing_now), "it stays");
    let tick = t.sim().tick() + 1;
    reverse_to(&mut t, tick, &[1], goal);
    let out = drive(&mut t, MovementModel::SpeedTurnRadius, 3000);
    assert_eq!(t.status(1), MoveStatus::Arrived);
    assert!(t.pos(1).distance(goal) < 1.0, "on the point: {}", t.pos(1));
    out.all_one_way(true).expect("backwards all the way out");
}

/// The DrillUnit above ground backs up as a TrackedVehicle does (`systems/units.md > DrillUnit`; the surfaced
/// Subterranean Transport's SpeedTurnRadiusMovement, ReverseMaxSpeed its MaxSpeed): it could spin round in the
/// corridor, but reversed out of the dead end it backs out, every move against its facing, one turn of its path
/// planned for it backing up (at the corridor's mouth: its path, planned for its width, starts straight along the
/// corridor), and no new path. Backing up as fast as it drives, at which the turning law leaves it no turn, it strays
/// off its route and rejoins it 12 times on the way. Its facing swings by about 88°, never round.
#[test]
fn the_drill_unit_above_ground_backs_out_of_the_dead_end_as_a_tracked_vehicle() {
    let kind = ObjectKind::SubterraneanTransport;
    let (_, out, faces) = out_of_a_dead_end(kind, MovementModel::SpeedTurnRadius, centre(8, 3));
    out.all_one_way(true).expect("backwards all the way out");
    assert_eq!(
        (out.turns, out.rejoins, out.repaths),
        (1, 12, 0),
        "turns planned, rejoins, new paths"
    );
    let most = out.swing(faces);
    assert!(most < 90f32.to_radians(), "never round: at most {most}");
}

/// Backing up from rest onto a leg square to the way it backs, a Demolisher (`factions/colonists/units/demolisher.md`:
/// tracked, ReverseMaxSpeed half its MaxSpeed) backs as it turns, as its corner choice has it, rather than spinning
/// first: on the arc of that choice's speed, planned from where it stands, which it gathers speed on
/// (`movement::turns`, `Tracked::arc`). Every move against its facing, the one turn planned, no rejoin and no new path:
/// unplanned, its turn would take it some 13 su off its leg.
#[test]
fn backing_from_rest_square_to_its_way_it_drives_the_planned_arc_of_its_turn() {
    let start = centre(10, 10);
    let mut t = flat(20, 20)
        .spawn(ObjectKind::Demolisher, Some(P1), SpawnAt::Point(start))
        .start();
    t.without_auto_targeting();
    let goal = start + Vec2::new(0.0, -400.0);
    reverse_to(&mut t, 1, &[1], goal);
    let out = drive(&mut t, MovementModel::SpeedTurnRadius, 2000);
    assert_eq!(t.status(1), MoveStatus::Arrived);
    assert!(t.pos(1).distance(goal) < 1.0, "on the point: {}", t.pos(1));
    out.all_one_way(true).expect("backwards all the way");
    assert_eq!(
        (out.turns, out.rejoins, out.repaths),
        (1, 0, 0),
        "turns planned, rejoins, new paths"
    );
}
