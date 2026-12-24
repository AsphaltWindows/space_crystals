use super::*;
use crate::defs::ObjectKind;
use crate::map::Map;
use crate::orders::{Order, OrderGroup, OrderKind};
use crate::scenario::SpawnAt;
use crate::sim::Sim;
use crate::testing::ScenarioBuilder;

fn peacekeeper(owner: Option<PlayerId>) -> Object {
    let builder = ScenarioBuilder::new("....\n....").spawn(
        ObjectKind::Peacekeeper,
        owner,
        SpawnAt::Point(Vec2::new(100.0, 64.0)),
    );
    Sim::new(&builder.build()).objects().next().unwrap().clone()
}

fn yields(o: &Object) -> bool {
    can_yield(
        o,
        o.mover.as_ref().unwrap(),
        &o.movement(crate::augmentation::Research::NONE).unwrap(),
    )
}

/// Who yields: idle units with an owner; not on Hold or under any order, not while moving, not in
/// an attack sequence, not if they can't move, not still in a doorway. A slowing mode (Riot Shield) doesn't matter.
#[test]
fn only_idle_units_that_can_move_yield() {
    let idle = peacekeeper(Some(PlayerId(1)));
    assert!(yields(&idle));
    assert!(!yields(&peacekeeper(None)), "nobody's unit");

    let order = |kind| Order {
        kind,
        group: OrderGroup(1),
        slot: None,
    };
    let mut hold = idle.clone();
    hold.orders.as_mut().unwrap().current = Some(crate::orders::ActiveOrder {
        order: order(OrderKind::Hold),
        since: 1,
        state: crate::orders::Behaviour::Hold { target: None },
    });
    assert!(!yields(&hold), "Hold Position is a command");
    let mut queued = idle.clone();
    queued.orders.as_mut().unwrap().give(order(OrderKind::Stop), true);
    assert!(!yields(&queued));

    let mut moving = idle.clone();
    moving
        .mover
        .as_mut()
        .unwrap()
        .go_to(MoveGoal::Point(Vec2::ONE), None, 1);
    assert!(!yields(&moving));

    for (phase, busy) in [
        (AttackPhase::Aiming { target: ObjectId(9) }, true),
        (AttackPhase::AimingAt { at: Vec2::ONE }, true),
        (AttackPhase::Firing { target: None }, true),
        (
            AttackPhase::FiringAt {
                at: Vec2::ONE,
                target: Some(ObjectId(9)),
            },
            true,
        ),
        (AttackPhase::Cooldown, true),
        (AttackPhase::Reloading, false),
    ] {
        let mut attacking = idle.clone();
        attacking.attack.as_mut().unwrap().phase = Some(phase);
        assert_eq!(yields(&attacking), !busy, "{phase:?}");
    }

    // Modes don't matter, unless the unit can't move in them (the hook for a deployed Artillery Rig).
    let mut shielded = idle.clone();
    shielded.mover.as_mut().unwrap().speed_factor = 0.5;
    assert!(yields(&shielded), "a raised Riot Shield isn't a task");
    let mut deployed = idle.clone();
    deployed.mover.as_mut().unwrap().speed_factor = 0.0;
    assert!(!yields(&deployed), "a unit that can't move is a fixed obstacle");

    let mut stepping = idle.clone();
    stepping.mover.as_mut().unwrap().sidestep = Some(Sidestep::new(Vec2::ZERO, Vec2::X, 24.0, 4.0, 0, None));
    assert!(!yields(&stepping), "one sidestep per request");

    let mut leaving = idle.clone();
    leaving.mover.as_mut().unwrap().exit = Some(ObjectId(9));
    assert!(!yields(&leaving), "still in a doorway: walking out");
}

/// Only to the owner's units, and not to the group it arrived with.
#[test]
fn a_unit_yields_to_its_owners_units_but_not_to_the_group_it_arrived_with() {
    let body = |owner, arrived_with| Body {
        id: ObjectId(1),
        owner,
        pos: Vec2::ZERO,
        half: Vec2::splat(12.0),
        oriented: None,
        radius: None,
        velocity: Vec2::ZERO,
        heading: Vec2::ZERO,
        stationary: true,
        progress: None,
        arrived_with,
        yields: true,
        gathers: false,
        leads: true,
        leg_began: None,
        moved: 0,
        crushes: false,
        crushable: false,
    };
    let (p1, p2) = (Some(PlayerId(1)), Some(PlayerId(2)));
    assert!(yields_to(&body(p1, None), p1, Some(3)));
    assert!(!yields_to(&body(p1, None), p2, Some(3)), "enemies never yield");
    assert!(!yields_to(&body(None, None), None, None));
    assert!(!yields_to(&body(p1, Some(3)), p1, Some(3)), "its own group order");
    assert!(yields_to(&body(p1, Some(3)), p1, Some(4)), "another order");
    assert!(yields_to(&body(p1, Some(3)), p1, None));
    let busy = Body {
        yields: false,
        gathers: false,
        leads: true,
        leg_began: None,
        moved: 0,
        ..body(p1, None)
    };
    assert!(!yields_to(&busy, p1, None));
}

/// A 24 × 24 unit of player 1 at `pos`, idle (yields) or busy.
fn body_at(id: u32, pos: Vec2, yields: bool) -> Body {
    Body {
        id: ObjectId(id),
        owner: Some(PlayerId(1)),
        pos,
        half: Vec2::splat(12.0),
        oriented: None,
        radius: None,
        velocity: Vec2::ZERO,
        heading: Vec2::ZERO,
        stationary: true,
        progress: None,
        arrived_with: None,
        yields,
        gathers: false,
        leads: true,
        leg_began: None,
        moved: 0,
        crushes: false,
        crushable: false,
    }
}

/// A request for `bodies[1]` (the yielder) from the mover `bodies[0]`, whose goal box is at `goal`: north first, the
/// diagonal, then straight across, then the south pair, 24 su each.
fn request(goal: Vec2) -> Request {
    let diagonal = Vec2::new(1.0, -1.0).normalize();
    let south = Vec2::new(1.0, 1.0).normalize();
    Request {
        yielder: 1,
        steps: [(diagonal, 24.0), (Vec2::NEG_Y, 24.0), (south, 24.0), (Vec2::Y, 24.0)],
        goal: Some((goal, Vec2::splat(12.0))),
        depth: 0,
        for_group: Some(1),
    }
}

/// `bodies` in a layer as the collision builds one, then the spot of `request`.
fn spot_of(bodies: &[Body], request: &Request) -> Option<Step> {
    spot_on(None, bodies, &[], request)
}

/// [`spot_of`] on the tiles of `grid`, the units `leaving` (body index, sidestep's end) taking their own sidestep.
fn spot_on(grid: Option<&NavGrid>, bodies: &[Body], leaving: &[(usize, Vec2)], request: &Request) -> Option<Step> {
    let mut layer = Layer::default();
    layer.reset(32, 32);
    for (index, b) in bodies.iter().enumerate() {
        layer.insert(index as u32, b.pos, b.half, b.kinds());
    }
    spot(grid, Some((&layer, leaving)), bodies, request)
}

/// `UnitCollision > Friendly yielding`: the first step whose spot is clear, and out of the way of the mover's goal
/// box; failing all of them, the first one shortened to as far as it goes.
#[test]
fn a_spot_is_the_first_step_that_is_clear_and_out_of_the_way() {
    let mover = body_at(1, Vec2::new(300.0, 300.0), false);
    let yielder = body_at(2, Vec2::new(324.0, 300.0), true);
    let bodies = [mover, yielder];
    let far = request(Vec2::new(1000.0, 300.0));
    assert_eq!(spot_of(&bodies, &far), Some(far.steps[0]), "the first step is free");

    // The goal's box just east: the diagonal ends 5 deep in it, the unit stands clear of it: straight across.
    let near = request(Vec2::new(360.0, 300.0));
    assert_eq!(
        spot_of(&bodies, &near),
        Some(near.steps[1]),
        "the diagonal is in the goal"
    );

    // Busy units on both sides, and east over the step slid along the northern one: no whole step is clear, the first
    // goes as far as it can (bisected: 16.5 of 16.97).
    let blocked = [
        bodies[0],
        bodies[1],
        body_at(3, Vec2::new(324.0, 264.0), false),
        body_at(4, Vec2::new(324.0, 336.0), false),
        body_at(5, Vec2::new(360.0, 300.0), false),
    ];
    let (dir, dist) = spot_of(&blocked, &far).expect("a shortened step");
    assert_eq!(dir, far.steps[0].0);
    assert!((dist - 16.5).abs() < 0.01, "{dist}");
}

/// `UnitCollision > Collision Response`: a step that runs into a unit that wouldn't yield slides along its box, as
/// along a tile's face, before the other side is tried; one that would yield is asked on; a slide whose end is taken
/// too goes to the other side.
#[test]
fn a_sidestep_into_a_busy_unit_slides_along_it() {
    let mover = body_at(1, Vec2::new(300.0, 300.0), false);
    let yielder = body_at(2, Vec2::new(324.0, 300.0), true);
    let far = request(Vec2::new(1000.0, 300.0));
    // Over both northern spots, its box 12 su above the yielder's.
    let north = Vec2::new(324.0, 264.0);
    let along = far.steps[0].0.x * far.steps[0].1;
    let bodies = [mover, yielder, body_at(3, north, false)];
    assert_eq!(
        spot_of(&bodies, &far),
        Some((Vec2::X, along)),
        "busy: the first step slid east along its box"
    );
    let bodies = [mover, yielder, body_at(3, north, true)];
    assert_eq!(
        spot_of(&bodies, &far),
        Some(far.steps[0]),
        "idle: the first step, the unit asked on"
    );
    // North-east, over the slid step's end but clear of the other side's first.
    let bodies = [
        mover,
        yielder,
        body_at(3, north, false),
        body_at(4, Vec2::new(360.0, 280.0), false),
    ];
    assert_eq!(
        spot_of(&bodies, &far),
        Some(far.steps[2]),
        "the slide's end taken: the other side's first"
    );
}

/// `UnitCollision > Friendly yielding`: a unit taking its own sidestep is leaving where it stands, and counts where
/// its sidestep ends.
#[test]
fn a_sidestepping_unit_counts_where_its_sidestep_ends() {
    let mover = body_at(1, Vec2::new(300.0, 300.0), false);
    let yielder = body_at(2, Vec2::new(324.0, 300.0), true);
    let far = request(Vec2::new(1000.0, 300.0));
    let first = yielder.pos + far.steps[0].0 * far.steps[0].1;
    // Over the first step's spot, clear of the yielder.
    let there = body_at(3, first + Vec2::new(8.0, -8.0), false);
    let bodies = [mover, yielder, there];
    assert_eq!(
        spot_on(None, &bodies, &[(2, there.pos + Vec2::new(40.0, 0.0))], &far),
        Some(far.steps[0]),
        "over the first step's spot, sidestepping 40 su east: the first step"
    );
    assert_eq!(
        spot_of(&bodies, &far),
        Some(far.steps[1]),
        "standing there: straight across"
    );
    let bodies = [mover, yielder, body_at(3, first + Vec2::new(80.0, 0.0), false)];
    assert_eq!(
        spot_on(None, &bodies, &[(2, first)], &far),
        Some(far.steps[2]),
        "80 su east, sidestepping onto the first step's spot: the other side's first"
    );
}

/// `UnitCollision > Collision Response`: a unit standing against a wall, its first step into it, the step slid along it
/// ending on a busy unit and the other side taken, goes along the wall as far as it can, as its walk would.
#[test]
fn a_unit_whose_first_step_runs_into_the_wall_it_stands_against_goes_along_it() {
    // Tile row 5 is cliff, its top edge at y = 320, which the yielder's box touches.
    let mut rows = vec![".".repeat(10); 8];
    rows[5] = "c".repeat(10);
    let map = Map::from_ascii(&rows.join("\n")).unwrap();
    let grid = NavGrid::build(&map, nav::NavClass::Ground, 1, &[], nav::NavRules::default());
    let bodies = [
        body_at(1, Vec2::new(250.0, 308.0), false),
        body_at(2, Vec2::new(300.0, 308.0), true),
        // Over both northern spots; along the wall, 4 su short of where the slid step ends.
        body_at(3, Vec2::new(300.0, 272.0), false),
        body_at(4, Vec2::new(340.0, 308.0), false),
    ];
    let (south_east, north_east) = (Vec2::new(1.0, 1.0).normalize(), Vec2::new(1.0, -1.0).normalize());
    let request = Request {
        steps: [
            (south_east, 24.0),
            (Vec2::Y, 24.0),
            (north_east, 24.0),
            (Vec2::NEG_Y, 24.0),
        ],
        ..request(Vec2::new(600.0, 308.0))
    };
    let (dir, dist) = spot_on(Some(&grid), &bodies, &[], &request).expect("a step along the wall");
    assert_eq!(dir, Vec2::X);
    // Bisected: 15.91 of the 16.97 the slid step keeps, which would end 0.97 su into the unit.
    assert!((dist - 15.91).abs() < 0.01, "{dist}");
}
