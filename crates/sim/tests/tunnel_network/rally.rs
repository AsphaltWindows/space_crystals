//! The Tunnel's rally point (`factions/syndicate/tunnel_menus.md > Tunnel ObjectInterfaceState`, Rally point): set
//! through the gate as a production building's; each unit a player's Eject brings out takes its order on it as it
//! comes out; a unit an expansion produces follows that expansion's rally point instead
//! (`factions/syndicate/structures/README.md > Rally Point Behavior`).

use sc_sim::defs::TRANSIT_DELAY_TICKS;
use sc_sim::scenario::BuildingOrientation;
use sc_sim::{PlayerCommand, ProductionCommand, Rally, Reject, Target};

use super::*;

/// The Hideout of [`hideout_base`].
const H1: ObjectId = ObjectId(2);

/// [`base`] with player 1's Hideout (2) inside the Tunnel's Tier 1 area, on tiles (16, 11) to (17, 12).
fn hideout_base() -> ScenarioBuilder {
    base().spawn(HIDEOUT, Some(P1), tile(16, 11))
}

fn validate(t: &TestSim, player: PlayerId, command: Command) -> Result<(), Reject> {
    t.sim().validate(&PlayerCommand { player, command })
}

/// `objects` set their rally point on `target`.
fn set_rally(objects: &[ObjectId], target: Target) -> Command {
    Command::Production {
        objects: objects.to_vec(),
        command: ProductionCommand::SetRally(target),
    }
}

fn rally(t: &TestSim, building: ObjectId) -> Option<Rally> {
    t.sim().object(building).expect("the building").rally()
}

/// The order `unit` is carrying out, if it is on the map and has one.
fn order_of(t: &TestSim, unit: ObjectId) -> Option<OrderKind> {
    let orders = t.sim().object(unit)?.orders.as_ref()?;
    orders.current.as_ref().map(|current| current.order.kind)
}

fn is_idle(t: &TestSim, unit: ObjectId) -> bool {
    let orders = t.sim().object(unit).and_then(|o| o.orders.as_ref());
    orders.is_some_and(|orders| orders.is_idle())
}

/// 1000 Space Crystals and 10 Supplies for player 1.
fn resources() -> DebugCommand {
    DebugCommand::SetResources {
        player: P1,
        crystals: 1000,
        supplies: 10,
        alloys: 0,
        essence: 0,
        flux: 0,
    }
}

/// Starts `scenario` with [`resources`], no auto-targeting, and a `kind` trained at `H1` in tick 3.
fn training(scenario: ScenarioBuilder, kind: ObjectKind) -> TestSim {
    let mut t = scenario.start();
    let train = Command::Production {
        objects: vec![H1],
        command: ProductionCommand::Train(kind),
    };
    t.without_auto_targeting().debug_at(1, resources()).at(3, P1, train);
    t
}

/// `count` Guards of player 1's in a column north of [`base`]'s entry path, ordered into the Tunnel at tick 2; runs
/// until all are inside and past the transit delay.
fn guards_inside(t: &mut TestSim, count: u32) -> Vec<ObjectId> {
    let first = next_id(t);
    let guards: Vec<ObjectId> = (0..count).map(|i| id(first + i)).collect();
    for i in 0..count {
        t.spawn_unit_at(1, GUARD, P1, Vec2::new(866.0, 580.0 - 40.0 * i as f32));
    }
    t.at(2, P1, enter(&guards, T1));
    while inside(t).len() < count as usize {
        assert!(t.sim().tick() < 100 + 20 * count, "they file in: {:?}", inside(t));
        step_checked(t);
    }
    let last = entries(t).last().unwrap().0;
    run_checked(t, last + TRANSIT_DELAY_TICKS - 1);
    guards
}

/// Runs `t` until the first unit comes out of `tunnel`, by tick `limit`.
fn first_out(t: &mut TestSim, tunnel: ObjectId, limit: Tick) -> (Tick, ObjectId) {
    while exits(t, tunnel).is_empty() {
        assert!(t.sim().tick() < limit, "a unit comes out of {tunnel:?} by tick {limit}");
        step_checked(t);
    }
    exits(t, tunnel)[0]
}

/// Runs `t` until `unit` stands idle, by tick `limit`.
fn until_idle(t: &mut TestSim, unit: ObjectId, limit: Tick) {
    while !is_idle(t, unit) {
        assert!(
            t.sim().tick() < limit,
            "{unit:?} stops by tick {limit}: at {}",
            t.pos(unit.0)
        );
        step_checked(t);
    }
}

/// Ten Guards ejected with the Tunnel's rally point at (926, 320), straight out of the exit spot: each comes out with
/// its default order on the rally point as it is then, a Move there, and walks on to it, clearing the exit spot for
/// the next. Once the fifth is out the rally point moves to (700, 320), and the last five, queued before, go there.
#[test]
fn ejected_units_take_the_tunnels_rally_point_as_they_come_out() {
    let (first, second) = (Vec2::new(926.0, 320.0), Vec2::new(700.0, 320.0));
    let mut t = base().start();
    t.without_auto_targeting();
    let guards = guards_inside(&mut t, 10);
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, set_rally(&[T1], Target::Point(first)));
    for _ in 0..10 {
        t.at(tick, P1, eject(T1, GUARD));
    }
    // Each one's order, given as it comes out, read in the next tick (as a produced unit's).
    let mut out: Vec<(ObjectId, Vec2)> = Vec::new();
    let mut just_out: Vec<(ObjectId, Vec2)> = Vec::new();
    while out.len() < guards.len() || !just_out.is_empty() {
        assert!(t.sim().tick() < tick + 300, "the ten come out: {:?}", exits(&t, T1));
        step_checked(&mut t);
        for (unit, point) in just_out.drain(..) {
            assert_eq!(
                order_of(&t, unit),
                Some(OrderKind::Move(Target::Point(point))),
                "{unit:?}"
            );
        }
        let now = t.sim().tick();
        for (at, unit) in exits(&t, T1).into_iter().skip(out.len()) {
            assert_eq!(at, now);
            let point = if out.len() < 5 { first } else { second };
            out.push((unit, point));
            just_out.push((unit, point));
            if out.len() == 5 {
                t.at(now + 1, P1, set_rally(&[T1], Target::Point(second)));
            }
        }
    }
    assert!(inside(&t).is_empty());
    // Each walks on to its rally point.
    let end = t.sim().tick() + 300;
    run_checked(&mut t, end);
    let far: Vec<(ObjectId, Vec2)> = out
        .iter()
        .map(|&(unit, point)| (unit, t.pos(unit.0) - point))
        .filter(|&(_, off)| off.length() > 2.0 * 64.0)
        .collect();
    assert_eq!(far, [], "every Guard within 2 grid units of its rally point");
}

/// `factions/syndicate/structures/README.md > Rally Point Behavior`: a unit an expansion produces follows that
/// expansion's rally point, not the Tunnel's. A Guard the Hideout trains (an Optics Lab (3) standing), its rally point
/// at (500, 300), comes out of the parent Tunnel with a Move there and walks there; the Tunnel's rally point, at
/// (1400, 300), is not for it.
#[test]
fn a_produced_unit_follows_its_expansions_rally_point_not_the_tunnels() {
    let (hideout, tunnel) = (Vec2::new(500.0, 300.0), Vec2::new(1400.0, 300.0));
    let lab = hideout_base().spawn(ObjectKind::OpticsLab, Some(P1), tile(2, 2));
    let mut t = training(lab, GUARD);
    t.at(2, P1, set_rally(&[H1], Target::Point(hideout)))
        .at(2, P1, set_rally(&[T1], Target::Point(tunnel)));
    let (at, guard) = first_out(&mut t, T1, 600);
    assert_eq!(guard, id(4));
    step_checked(&mut t);
    assert_eq!(order_of(&t, guard), Some(OrderKind::Move(Target::Point(hideout))));
    until_idle(&mut t, guard, at + 600);
    assert_eq!(t.pos(guard.0), hideout);
}

/// A produced unit whose rally target leaves the game while it waits to come out walks 1 grid unit straight out and
/// idles, as with no rally point (`factions/syndicate/tunnel_menus.md > EjectMenu`); it doesn't take the Tunnel's rally
/// point, which is not for the units an expansion produces (`factions/syndicate/structures/README.md > Rally Point
/// Behavior`). The Hideout's rally point is on a patch, and player 2's Guard holds the exit spot while the patch goes.
#[test]
fn a_produced_unit_whose_rally_target_left_walks_out_and_idles() {
    // A patch (3) on tile (19, 11), east of the Tunnel's Side B, and player 2's Guard (4) on the exit spot.
    let scenario = hideout_base().spawn(ObjectKind::CrystalPatch, None, tile(19, 11));
    let mut t = training(scenario, AGENT);
    let (patch, blocker, agent) = (id(3), id(4), id(5));
    t.spawn_unit_at(1, GUARD, P2, EXIT)
        .at(2, P1, set_rally(&[H1], Target::Object(patch)))
        .at(2, P1, set_rally(&[T1], Target::Point(Vec2::new(1400.0, 300.0))));
    // The Agent, trained, waits to come out with its Gather on the patch.
    let queue = |t: &TestSim| t.sim().object(T1).unwrap().tunnel.as_ref().unwrap().eject.clone();
    while queue(&t).is_empty() {
        assert!(t.sim().tick() < 1000, "the Agent is trained");
        step_checked(&mut t);
    }
    let entry = queue(&t)[0];
    let gather = Some(OrderKind::Gather(patch));
    assert_eq!((entry.unit, entry.order, entry.order_dropped), (agent, gather, false));
    // The patch goes: so does the order.
    let now = t.sim().tick() + 1;
    t.debug_at(now, DebugCommand::Remove { id: patch });
    run_checked(&mut t, now);
    let entry = queue(&t)[0];
    assert_eq!((entry.unit, entry.order, entry.order_dropped), (agent, None, true));
    // The blocker walks off; the Agent comes out, walks 1 grid unit straight out and idles there.
    let away = OrderKind::Move(Target::Point(Vec2::new(1300.0, 500.0)));
    t.order_at(now + 1, P2, &[blocker], away, false);
    let (at, unit) = first_out(&mut t, T1, now + 120);
    assert_eq!(unit, agent);
    step_checked(&mut t);
    let out = EXIT + Vec2::new(0.0, -64.0);
    assert_eq!(order_of(&t, agent), Some(OrderKind::Move(Target::Point(out))));
    until_idle(&mut t, agent, at + 120);
    assert_eq!(t.pos(agent.0), out);
}

/// The gate takes the Tunnel's rally point as a production building's (`factions/syndicate/tunnel_menus.md > Tunnel
/// ObjectInterfaceState`): none at first; a point off the map is refused; a selection of the Tunnel and a Hideout sets
/// both; one on the Tunnel itself clears it; one on a Guard follows the Guard and is lost as it leaves the game.
#[test]
fn the_gate_takes_the_tunnels_rally_point_as_a_producers() {
    let mut t = hideout_base().start();
    t.without_auto_targeting();
    assert_eq!(rally(&t, T1), None, "none at first");
    let off = Target::Point(Vec2::new(-10.0, 300.0));
    assert_eq!(validate(&t, P1, set_rally(&[T1], off)), Err(Reject::OffMap));
    let point = Vec2::new(1400.0, 300.0);
    t.at(1, P1, set_rally(&[T1, H1], Target::Point(point)));
    run_checked(&mut t, 1);
    assert_eq!(
        (rally(&t, T1), rally(&t, H1)),
        (Some(Rally::Point(point)), Some(Rally::Point(point)))
    );
    t.at(2, P1, set_rally(&[T1], Target::Object(T1)));
    run_checked(&mut t, 2);
    assert_eq!((rally(&t, T1), rally(&t, H1)), (None, Some(Rally::Point(point))));
    // On a Guard (3): it follows the Guard, and goes with it.
    let (guard, from, to) = (id(3), Vec2::new(600.0, 400.0), Vec2::new(600.0, 200.0));
    t.spawn_unit_at(3, GUARD, P1, from)
        .at(4, P1, set_rally(&[T1], Target::Object(guard)));
    run_checked(&mut t, 4);
    assert_eq!(rally(&t, T1), Some(Rally::Object { id: guard, at: from }));
    t.order_at(5, P1, &[guard], OrderKind::Move(Target::Point(to)), false);
    run_checked(&mut t, 5);
    until_idle(&mut t, guard, 400);
    let end = t.sim().tick() + 2;
    run_checked(&mut t, end);
    assert_eq!(t.pos(guard.0), to);
    assert_eq!(rally(&t, T1), Some(Rally::Object { id: guard, at: to }));
    t.debug_at(end + 1, DebugCommand::Remove { id: guard });
    run_checked(&mut t, end + 1);
    assert_eq!(rally(&t, T1), None);
}

/// A Tunnel under construction takes no rally point, as it takes no command but Cancel
/// (`factions/syndicate/units/agent.md > While the Tunnel is under construction`): refused alone, dropped beside the
/// Tunnel in operation; completed, it takes one. An Agent builds a Tunnel at tile (23, 9).
#[test]
fn a_tunnel_site_refuses_the_rally_point_and_the_completed_tunnel_takes_it() {
    let agent_at = SpawnAt::Point(Vec2::new(1312.0, 416.0));
    let mut t = base().spawn(AGENT, Some(P1), agent_at).start();
    t.without_auto_targeting().debug_at(1, resources());
    let build = OrderKind::Build {
        kind: TUNNEL,
        origin: TilePos::new(23, 9),
        orientation: BuildingOrientation::default(),
    };
    t.order_at(2, P1, &[id(2)], build, false);
    let site = |t: &TestSim, completed: bool| {
        let mut events = t.events().iter();
        events.find_map(|(_, e)| match *e {
            SimEvent::SiteStarted { site, .. } if !completed => Some(site),
            SimEvent::SiteCompleted { site, .. } if completed => Some(site),
            _ => None,
        })
    };
    while site(&t, false).is_none() {
        assert!(t.sim().tick() < 600, "the Agent starts the site");
        step_checked(&mut t);
    }
    let tunnel = site(&t, false).unwrap();
    let point = Vec2::new(1400.0, 300.0);
    let refused = validate(&t, P1, set_rally(&[tunnel], Target::Point(point)));
    assert_eq!(refused, Err(Reject::NotATunnel(tunnel)), "the site alone");
    let now = t.sim().tick() + 1;
    t.at(now, P1, set_rally(&[T1, tunnel], Target::Point(point)));
    run_checked(&mut t, now);
    assert_eq!(
        rally(&t, T1),
        Some(Rally::Point(point)),
        "the Tunnel in operation beside it"
    );
    assert_eq!(rally(&t, tunnel), None, "the site, dropped");
    while site(&t, true).is_none() {
        assert!(t.sim().tick() < now + 20_000, "the site is completed");
        step_checked(&mut t);
    }
    assert_eq!(site(&t, true), Some(tunnel));
    assert_eq!(rally(&t, tunnel), None, "none at first");
    assert_eq!(validate(&t, P1, set_rally(&[tunnel], Target::Point(point))), Ok(()));
    let now = t.sim().tick() + 1;
    t.at(now, P1, set_rally(&[tunnel], Target::Point(point)));
    run_checked(&mut t, now);
    assert_eq!(rally(&t, tunnel), Some(Rally::Point(point)), "the completed Tunnel");
}
