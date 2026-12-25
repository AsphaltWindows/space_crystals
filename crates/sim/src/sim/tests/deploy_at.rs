//! The targeted vehicle deploy (`crate::vehicle_deploy`, the targeted form; `systems/mechanics/modes.md > Archetype:
//! Deploy (an order)`): the Prospector, which deploys at a site into the Outpost (3×3, MaxHP 600), in 5 seconds.

use std::f32::consts::{FRAC_PI_2, PI};

use glam::Vec2;

use crate::command::{Command, DebugCommand, PlayerCommand};
use crate::defs::ObjectKind;
use crate::economy::army::unit_control_used;
use crate::events::SimEvent;
use crate::ids::{ObjectId, PlayerId};
use crate::nav::TileRect;
use crate::object::Rotation;
use crate::orders::{OrderKind, Target};
use crate::paths::box_overlaps_rect;
use crate::placement::{PlacementProblem, TileProblem};
use crate::scenario::{BuildingOrientation, SpawnAt};
use crate::sides::SideLetter;
use crate::sim::Reject;
use crate::testing::{ScenarioBuilder, TestSim};
use crate::units::{SU_PER_GU, TilePos, secs};
use crate::vehicle_deploy;

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const UNIT: ObjectId = ObjectId(1);
const FRAMES: u32 = secs(5.0);
/// The site: the Outpost's footprint at tiles 10 to 12 by 4 to 6, its centre at (736, 352).
const ORIGIN: TilePos = TilePos::new(10, 4);
const DEPLOY: OrderKind = OrderKind::VehicleDeployAt {
    into: ObjectKind::Outpost,
    origin: ORIGIN,
    orientation: UNTURNED,
};
/// The default orientation: the Outpost's Side B, its cab end, east.
const UNTURNED: BuildingOrientation = BuildingOrientation {
    rotation: Rotation::R0,
    flip_h: false,
    flip_v: false,
};

/// A 30 × 20 plain, player 1's Prospector (1) at (200, 200), facing east, then `others`.
fn game(others: &[(ObjectKind, PlayerId, SpawnAt)]) -> TestSim {
    game_at(Vec2::new(200.0, 200.0), others)
}

/// [`game`] with the Prospector at `at`.
fn game_at(at: Vec2, others: &[(ObjectKind, PlayerId, SpawnAt)]) -> TestSim {
    let mut builder = ScenarioBuilder::new(&format!("{}\n", ".".repeat(30)).repeat(20)).spawn(
        ObjectKind::Prospector,
        Some(P1),
        SpawnAt::Point(at),
    );
    for &(kind, owner, at) in others {
        builder = builder.spawn(kind, Some(owner), at);
    }
    let mut t = builder.start();
    t.without_auto_targeting();
    t.run_until(1);
    t
}

fn order(t: &mut TestSim, units: &[ObjectId], kind: OrderKind, queue: bool) {
    let tick = t.sim().tick() + 1;
    t.order_at(tick, P1, units, kind, queue);
    t.run_until(tick);
}

fn gate(t: &TestSim, units: &[ObjectId], kind: OrderKind, queue: bool) -> Result<(), Reject> {
    let units = units.to_vec();
    t.sim().validate(&PlayerCommand {
        player: P1,
        command: Command::Order { units, kind, queue },
    })
}

fn kind(t: &TestSim) -> ObjectKind {
    t.sim().object(UNIT).expect("the unit").kind
}

fn deploying(t: &TestSim) -> bool {
    vehicle_deploy::is_deploying(t.sim().object(UNIT).expect("the unit"))
}

/// Steps until the unit deploys (`true`) or its order is gone (`false`), at most 2000 ticks.
fn until_deploying(t: &mut TestSim) -> bool {
    for _ in 0..2000 {
        if deploying(t) {
            return true;
        }
        let o = t.sim().object(UNIT).expect("the unit");
        if o.orders.as_ref().is_some_and(|orders| orders.is_idle()) {
            return false;
        }
        t.step();
    }
    false
}

/// Whether the unit's deploy has taken its first frame.
fn frames_started(t: &TestSim) -> bool {
    vehicle_deploy::frames_started(t.sim().object(UNIT).expect("the unit"))
}

/// Steps until the unit's deploy takes its first frame, at most 2000 ticks.
fn until_first_frame(t: &mut TestSim) {
    for _ in 0..2000 {
        if frames_started(t) {
            return;
        }
        t.step();
    }
    panic!("no first frame within 2000 ticks");
}

/// The Prospector's SpinRate at rest, radians a tick (`MovementAttrs::spin_rate`).
fn spin() -> f32 {
    let unit = ObjectKind::Prospector.def().unit.as_ref().expect("a unit");
    unit.movement.spin_rate().expect("a tracked spin")
}

/// The ticks the unit's turn from `facing` to east, its default Side B, takes: ⌈angle ÷ SpinRate⌉.
fn turn_east(facing: f32) -> u32 {
    (crate::math::wrap_angle(-facing).abs() / spin()).ceil() as u32
}

/// Steps until the unit is the Outpost, at most 2000 ticks: the ticks it took.
fn until_outpost(t: &mut TestSim) -> u32 {
    let start = t.sim().tick();
    for _ in 0..2000 {
        if kind(t) == ObjectKind::Outpost {
            break;
        }
        t.step();
    }
    assert_eq!(kind(t), ObjectKind::Outpost);
    t.sim().tick() - start
}

/// The unit's failed builds: what each was of, and whether its check found nothing (it stopped short).
fn failed(t: &TestSim) -> Vec<(ObjectKind, bool)> {
    (t.events().iter())
        .filter_map(|(_, e)| match e {
            SimEvent::BuildFailed {
                worker, kind, problems, ..
            } if *worker == UNIT => Some((*kind, problems.is_valid())),
            _ => None,
        })
        .collect()
}

fn site_rect() -> TileRect {
    TileRect::new(ORIGIN, 3, 3)
}

/// A unit that reaches its site still moving brakes to a complete stop before its frames start, as the deploy in place
/// does (`systems/mechanics/modes.md > Archetype: Deploy (an order)`): its deploy starts on arrival, none of its frames
/// done while it brakes; at rest it turns to face east, its Side B, and is the Outpost its braking time, its turn and
/// its frames after its arrival.
#[test]
fn a_unit_that_arrives_still_moving_stops_before_its_frames_start() {
    let mut t = game(&[]);
    order(&mut t, &[UNIT], DEPLOY, false);
    assert!(until_deploying(&mut t), "it reached the site");
    let arrived = t.sim().tick();
    let momentum = |t: &TestSim| t.sim().object(UNIT).unwrap().mover.as_ref().unwrap().momentum;
    (t.sim_mut().objects.get_mut(&UNIT).unwrap().mover.as_mut().unwrap()).momentum = Vec2::new(1.5, 0.0);
    let frames_done =
        |t: &TestSim| vehicle_deploy::under_way(t.sim().object(UNIT).unwrap()).map(|(_, p)| p.ticks_done());
    while momentum(&t) != Vec2::ZERO {
        assert!(t.sim().tick() < arrived + 20, "it stops");
        assert!(!vehicle_deploy::switching(t.sim().object(UNIT).unwrap()));
        assert_eq!(frames_done(&t), Some(0), "it brakes, no frame done");
        t.step();
    }
    let braking = t.sim().tick() - arrived;
    assert!(braking > 0 && vehicle_deploy::switching(t.sim().object(UNIT).unwrap()));
    assert_eq!(frames_done(&t), Some(0));
    let turn = turn_east(t.sim().object(UNIT).unwrap().facing);
    assert_eq!(
        until_outpost(&mut t),
        turn + FRAMES,
        "its turn and its frames, from rest"
    );
    assert_eq!(t.sim().tick(), arrived + braking + turn + FRAMES);
}

/// The unit drives to the site, deploys there for its frames, standing, and becomes the Outpost on the site; its
/// damage carries over (`factions/gdo/units/prospector.md`): 200 of 300 makes 500 of 600. It stands on the footprint
/// itself, and never counts against it.
#[test]
fn it_drives_to_the_site_deploys_and_becomes_the_outpost_its_damage_carried() {
    let mut t = game(&[]);
    t.sim_mut().objects.get_mut(&UNIT).unwrap().hp = Some(200.0);
    assert_eq!(gate(&t, &[UNIT], DEPLOY, false), Ok(()));
    order(&mut t, &[UNIT], DEPLOY, false);
    assert!(!deploying(&t), "it drives first");
    assert!(until_deploying(&mut t), "it reached the site");
    let at = t.pos(1);
    assert!(box_overlaps_rect(at, Vec2::new(32.0, 24.0), site_rect()), "on its site");
    let turn = turn_east(t.sim().object(UNIT).unwrap().facing);
    let mut ticks = 0;
    while kind(&t) == ObjectKind::Prospector {
        assert!(
            t.pos(1).distance(at) < 8.0,
            "it stands while it deploys, braking at most"
        );
        t.step();
        ticks += 1;
    }
    assert_eq!(ticks, turn + FRAMES, "its turn and its type's frames");
    let o = t.sim().object(UNIT).unwrap();
    assert_eq!(o.kind, ObjectKind::Outpost);
    let placement = o.placement.expect("placed");
    assert_eq!((placement.origin, placement.w, placement.h), (ORIGIN, 3, 3));
    assert_eq!(o.pos, Vec2::new(11.5, 5.5) * SU_PER_GU);
    assert_eq!(o.hp, Some(500.0));
    assert!(o.orders.is_none(), "a structure takes no orders");
    assert!(failed(&t).is_empty());
    // Permanent: the Outpost has no deploy back.
    let undeploy = OrderKind::VehicleDeploy {
        into: ObjectKind::Prospector,
    };
    assert!(gate(&t, &[UNIT], undeploy, false).is_err());
    assert_eq!(vehicle_deploy::def_of(ObjectKind::Outpost), None);
}

/// `core/entities.md > Placement Validation > Worker-Built Structures`: the gate judges the site by what the player
/// knows, so an enemy Prospector on it out of sight doesn't count; the check on arrival, by the truth, finds it: the
/// order fails, and the unit stops and idles, with a worker's failed build.
#[test]
fn a_site_remembered_clear_but_blocked_now_fails_on_arrival() {
    let far = TilePos::new(24, 14);
    let at = OrderKind::VehicleDeployAt {
        into: ObjectKind::Outpost,
        origin: far,
        orientation: Default::default(),
    };
    let blocker = SpawnAt::Point(Vec2::new(25.5, 15.5) * SU_PER_GU);
    let mut t = game(&[(ObjectKind::Prospector, P2, blocker)]);
    // A vehicle, which the Prospector doesn't crush, held there: a unit with an order never yields.
    let tick = t.sim().tick() + 1;
    t.order_at(tick, P2, &[ObjectId(2)], OrderKind::Hold, false);
    t.run_until(tick);
    assert_eq!(gate(&t, &[UNIT], at, false), Ok(()), "unseen, so not known");
    order(&mut t, &[UNIT], at, false);
    assert!(!until_deploying(&mut t), "it never deploys");
    assert_eq!(failed(&t), vec![(ObjectKind::Outpost, false)], "a unit on the site");
    let o = t.sim().object(UNIT).unwrap();
    assert_eq!(o.kind, ObjectKind::Prospector);
    assert!(o.orders.as_ref().is_some_and(|orders| orders.is_idle()));
    t.run(4);
    assert_ne!(t.status(1), crate::mover::MoveStatus::Moving, "it stands");
}

/// The gate: a Peacekeeper of the player's own on the site, which it knows, makes it unplaceable; so does ground that
/// isn't Buildable, and ground that isn't flat, which the check on arrival finds too.
#[test]
fn the_gate_and_the_arrival_refuse_a_blocked_unbuildable_or_sloped_site() {
    let own = SpawnAt::Point(Vec2::new(11.5, 5.5) * SU_PER_GU);
    let t = game(&[(ObjectKind::Peacekeeper, P1, own)]);
    assert!(matches!(
        gate(&t, &[UNIT], DEPLOY, false),
        Err(Reject::Unplaceable(PlacementProblem::Tile(_, TileProblem::Unit)))
    ));
    let row = |s: &str| format!("{s}\n");
    let mut map = row(&".".repeat(12)).repeat(2);
    map += &row("..r.........");
    map += &row(&".".repeat(12)).repeat(5);
    map += "\n";
    map += &row(&"1".repeat(13)).repeat(5);
    map += &row("1111111211111");
    map += &row(&"1".repeat(13)).repeat(3);
    let mut t = ScenarioBuilder::new(&map)
        .spawn(
            ObjectKind::Prospector,
            Some(P1),
            SpawnAt::Point(Vec2::new(5.0, 4.0) * SU_PER_GU),
        )
        .start();
    t.run_until(1);
    for (origin, problem) in [
        (TilePos::new(1, 1), TileProblem::NotBuildable),
        (TilePos::new(6, 4), TileProblem::NotFlat),
    ] {
        let kind = OrderKind::VehicleDeployAt {
            into: ObjectKind::Outpost,
            origin,
            orientation: Default::default(),
        };
        assert!(
            matches!(gate(&t, &[UNIT], kind, false), Err(Reject::Unplaceable(PlacementProblem::Tile(_, p))) if p == problem),
            "{problem:?}"
        );
        let arrival = t
            .sim()
            .arrival_check(Some(UNIT), ObjectKind::Outpost, origin, BuildingOrientation::default());
        assert!(
            arrival.tiles.iter().any(|&(_, p)| p == problem),
            "{problem:?} on arrival"
        );
    }
}

/// `core/entities.md > Placement Validation > Lingering build ghosts`: a pending deploy reserves its site against its
/// owner's further placements, a second Prospector's among them; only one unit takes a site.
#[test]
fn a_pending_deploy_reserves_its_site() {
    let second = SpawnAt::Point(Vec2::new(200.0, 400.0));
    let mut t = game(&[(ObjectKind::Prospector, P1, second)]);
    assert_eq!(
        gate(&t, &[UNIT, ObjectId(2)], DEPLOY, false),
        Err(Reject::SeveralConstructors)
    );
    order(&mut t, &[UNIT], DEPLOY, false);
    let pending = t.sim().pending_builds(P1);
    assert_eq!(pending.len(), 1);
    assert_eq!((pending[0].worker, pending[0].kind), (UNIT, ObjectKind::Outpost));
    let over = OrderKind::VehicleDeployAt {
        into: ObjectKind::Outpost,
        origin: TilePos::new(11, 5),
        orientation: Default::default(),
    };
    assert!(matches!(
        gate(&t, &[ObjectId(2)], over, false),
        Err(Reject::Unplaceable(PlacementProblem::Tile(_, TileProblem::Reserved)))
    ));
    let clear = OrderKind::VehicleDeployAt {
        into: ObjectKind::Outpost,
        origin: TilePos::new(14, 4),
        orientation: Default::default(),
    };
    assert_eq!(gate(&t, &[ObjectId(2)], clear, false), Ok(()));
}

/// While it deploys: Stop doesn't interrupt it; a Move given meanwhile is held, then dropped at completion with the
/// usual feedback, the Outpost carrying out none; the footprint blocks, so a unit sent across it goes around it.
#[test]
fn while_it_deploys_it_holds_its_orders_and_its_site_blocks() {
    let walker = SpawnAt::Point(Vec2::new(5.0 * SU_PER_GU, 5.5 * SU_PER_GU));
    let mut t = game(&[(ObjectKind::Peacekeeper, P1, walker)]);
    order(&mut t, &[UNIT], DEPLOY, false);
    assert!(until_deploying(&mut t));
    order(&mut t, &[UNIT], OrderKind::Stop, false);
    assert!(deploying(&t), "Stop doesn't interrupt it");
    let away = OrderKind::Move(Target::Point(Vec2::new(200.0, 900.0)));
    order(&mut t, &[UNIT], away, false);
    assert!(deploying(&t));
    let orders = t.sim().object(UNIT).unwrap().orders.as_ref().unwrap();
    assert_eq!(
        orders.queue.iter().map(|o| o.kind).collect::<Vec<_>>(),
        vec![away],
        "held"
    );
    let across = Vec2::new(18.0 * SU_PER_GU, 5.5 * SU_PER_GU);
    order(&mut t, &[ObjectId(2)], OrderKind::Move(Target::Point(across)), false);
    let half = ObjectKind::Peacekeeper.def().half_extents().unwrap();
    for _ in 0..1200 {
        assert!(!box_overlaps_rect(t.pos(2), half, site_rect()), "around the site");
        t.step();
    }
    assert!(t.pos(2).distance(across) < SU_PER_GU, "it got across");
    assert_eq!(kind(&t), ObjectKind::Outpost);
    let dropped: Vec<OrderKind> = (t.events().iter())
        .filter_map(|(_, e)| match e {
            SimEvent::OrderDropped { unit, order } if *unit == UNIT => Some(*order),
            _ => None,
        })
        .collect();
    assert_eq!(dropped, vec![away]);
}

/// `systems/mechanics/modes.md > Archetype: Deploy (an order)`: queueable; a Move, then a Shift-queued deploy, moves
/// first. Behind a deploy into a structure the gate takes no further order.
#[test]
fn a_shift_queued_deploy_waits_for_the_move() {
    let mut t = game(&[]);
    let first = Vec2::new(200.0, 900.0);
    order(&mut t, &[UNIT], OrderKind::Move(Target::Point(first)), false);
    order(&mut t, &[UNIT], DEPLOY, true);
    let mut closest = f32::MAX;
    while !deploying(&t) && t.sim().tick() < 3000 {
        closest = closest.min(t.pos(1).distance(first));
        t.step();
    }
    assert!(closest < 2.0 * SU_PER_GU, "it went there first: {closest}");
    assert!(deploying(&t));
    let mut t = game(&[]);
    order(&mut t, &[UNIT], DEPLOY, false);
    let after = OrderKind::Move(Target::Point(first));
    assert_eq!(gate(&t, &[UNIT], after, true), Err(Reject::LacksAbility));
}

/// The unit's Unit Control, 3, counts through its walk, its braking and its turn, and is freed in the tick of its
/// deploy's first frame, not at completion (`factions/gdo/units/prospector.md > Deploy into Outpost (ability)`); the
/// Outpost counts none, and as a building from its first tick, so the player keeps a structure when their only other
/// one goes.
#[test]
fn its_unit_control_is_freed_at_its_first_frame_and_the_outpost_is_a_building() {
    let generator = SpawnAt::Tile(TilePos::new(1, 15));
    let mut t = game(&[(ObjectKind::Generator, P1, generator)]);
    let control = |t: &TestSim| unit_control_used(t.sim().objects(), P1);
    assert_eq!(control(&t), 3);
    order(&mut t, &[UNIT], DEPLOY, false);
    let mut turned = 0;
    for _ in 0..2000 {
        if frames_started(&t) {
            break;
        }
        turned += u32::from(deploying(&t));
        assert_eq!(
            control(&t),
            3,
            "counted until its first frame, at tick {}",
            t.sim().tick()
        );
        t.step();
    }
    assert!(frames_started(&t), "its first frame");
    assert!(turned > 1, "it braked or turned first: {turned} ticks deploying");
    assert_eq!(control(&t), 0, "freed in its first frame's tick");
    until_outpost(&mut t);
    assert_eq!(control(&t), 0, "the Outpost costs none");
    let tick = t.sim().tick() + 1;
    t.debug_at(tick, DebugCommand::Remove { id: ObjectId(2) });
    t.run(3);
    assert!(t.sim().object(ObjectId(2)).is_none());
    assert!(!t.sim().player(P1).unwrap().is_defeated(), "the Outpost keeps them in");
}

/// An enemy vehicle driven across the site while the Prospector deploys goes around it, and the Outpost stands on
/// schedule, its turn and its frames after the deploy's start (`systems/mechanics/modes.md > Archetype: Deploy (an
/// order)`).
#[test]
fn an_enemy_vehicle_driven_across_the_deploying_site_goes_around_it() {
    let driver = SpawnAt::Point(Vec2::new(5.0 * SU_PER_GU, 5.5 * SU_PER_GU));
    let mut t = game(&[(ObjectKind::Twister, P2, driver)]);
    order(&mut t, &[UNIT], DEPLOY, false);
    assert!(until_deploying(&mut t));
    let turn = turn_east(t.sim().object(UNIT).unwrap().facing);
    let across = Vec2::new(18.0 * SU_PER_GU, 5.5 * SU_PER_GU);
    let tick = t.sim().tick() + 1;
    t.order_at(tick, P2, &[ObjectId(2)], OrderKind::Move(Target::Point(across)), false);
    let half = ObjectKind::Twister.def().half_extents().unwrap();
    let mut ticks = 0;
    for _ in 0..1200 {
        assert!(!box_overlaps_rect(t.pos(2), half, site_rect()), "around the site");
        if kind(&t) == ObjectKind::Prospector {
            ticks += 1;
        }
        t.step();
    }
    assert_eq!(ticks, turn + FRAMES, "on schedule");
    assert!(t.pos(2).distance(across) < SU_PER_GU, "it got across");
}

/// A deploying site blocks placement as it blocks movement: another player's build that takes
/// only the site's corner tile, which the unit's box leaves empty, is refused on arrival while the deploy runs, as
/// over a structure; once the Outpost stands there, by the Outpost itself. Before the deploy starts, only the unit
/// counts, so the corner is free.
#[test]
fn a_deploying_site_blocks_another_players_placement() {
    let mut t = game(&[]);
    let corner = ORIGIN;
    let over = TilePos::new(ORIGIN.x - 2, ORIGIN.y - 2);
    let check = |t: &TestSim| {
        let arrival = t
            .sim()
            .arrival_check(None, ObjectKind::Outpost, over, BuildingOrientation::default());
        assert!(
            arrival.tiles.iter().all(|&(tile, _)| tile == corner),
            "{:?}",
            arrival.tiles
        );
        arrival.tiles.iter().map(|&(_, p)| p).collect::<Vec<_>>()
    };
    order(&mut t, &[UNIT], DEPLOY, false);
    assert_eq!(check(&t), vec![], "driving: the corner is free");
    assert!(until_deploying(&mut t));
    assert!(!box_overlaps_rect(
        t.pos(1),
        Vec2::new(32.0, 24.0),
        TileRect::new(corner, 1, 1)
    ));
    assert_eq!(check(&t), vec![TileProblem::Structure], "deploying");
    until_outpost(&mut t);
    assert_eq!(check(&t), vec![TileProblem::Structure], "the Outpost");
}

/// `factions/gdo/units/prospector.md > Deploy into Outpost (ability)`: ordered with the ghost unturned, the unit
/// arrives, turns in place till its front faces east, the Outpost's Side B, and only then takes its first frame; the
/// Outpost stands unturned, its Side B east. With the ghost turned 90° clockwise, it faces south before its first
/// frame, and the Outpost stands turned so, its Side B south.
#[test]
fn it_faces_the_ghosts_side_b_before_its_first_frame_and_the_outpost_stands_so() {
    for (rotation, facing, side) in [(Rotation::R0, 0.0, 1), (Rotation::R90, FRAC_PI_2, 2)] {
        let orientation = BuildingOrientation { rotation, ..UNTURNED };
        let mut t = game(&[]);
        let deploy = OrderKind::VehicleDeployAt {
            into: ObjectKind::Outpost,
            origin: ORIGIN,
            orientation,
        };
        assert_eq!(gate(&t, &[UNIT], deploy, false), Ok(()));
        order(&mut t, &[UNIT], deploy, false);
        assert!(until_deploying(&mut t), "{rotation:?}: it reached the site");
        until_first_frame(&mut t);
        let o = t.sim().object(UNIT).unwrap();
        assert_eq!(
            (o.kind, o.facing),
            (ObjectKind::Prospector, facing),
            "{rotation:?}: facing Side B"
        );
        until_outpost(&mut t);
        let placement = t.sim().object(UNIT).unwrap().placement.expect("placed");
        assert_eq!((placement.origin, placement.orientation()), (ORIGIN, orientation));
        let sides = crate::sides::sides(ObjectKind::Outpost, placement.orientation()).expect("lettered");
        assert_eq!(
            sides[side],
            SideLetter::B,
            "{rotation:?}: Side B {:?}",
            crate::sides::DIRECTIONS[side]
        );
    }
}

/// The turn takes ⌈angle ÷ SpinRate⌉ ticks at the Prospector's SpinRate at rest, about 135° a second
/// (`MovementAttrs::spin_rate`): standing on its site facing west, ordered with the ghost unturned, it turns 180° in
/// 43 ticks, standing, none of its frames taken, its first frame in the tick after; it is the Outpost its frames
/// later. Facing east already, it takes its first frame in the tick after its deploy starts.
#[test]
fn a_half_turn_on_its_site_takes_43_ticks_before_its_first_frame() {
    assert_eq!(turn_east(PI), 43, "180° at {}° a tick", spin().to_degrees());
    let centre = vehicle_deploy::site(ObjectKind::Outpost, ORIGIN, UNTURNED).center();
    for (facing, turn) in [(PI, 43), (0.0, 0)] {
        let mut t = game_at(centre, &[]);
        // Turned outside the rules, and the invariants started again from there.
        t.face(1, facing).check_invariants(true);
        order(&mut t, &[UNIT], DEPLOY, false);
        assert!(until_deploying(&mut t), "it deploys where it stands");
        let started = t.sim().tick();
        until_first_frame(&mut t);
        assert_eq!(
            t.sim().tick() - started,
            turn + 1,
            "facing {facing}: its turn, then its first frame"
        );
        assert_eq!(t.pos(1), centre, "it turned in place");
        assert_eq!(until_outpost(&mut t), FRAMES - 1, "its other frames");
    }
}
