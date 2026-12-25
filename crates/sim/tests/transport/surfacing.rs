//! Surfacing: its spot reserved while it surfaces, an Enter while burrowed, and the orders held meanwhile, by
//! - `factions/syndicate/units/subterranean_transport.md > Surface (ability)`,
//! - `factions/syndicate/units/subterranean_transport.md > Burrowing and surfacing work like vehicle deploy`,
//! - `factions/syndicate/units/subterranean_transport.md > Entering the Tunnel Network loaded`,
//! - `systems/units.md > UnitCollision > Underground Collision`,
//! - `systems/mechanics/modes.md > Archetype: Deploy (an order)`.

use sc_sim::underground;

use super::burrowing::{FRAMES, burrow, burrowed_on, dropped, give, surface};
use super::*;

/// Whether the Transport `id` stands as an obstacle on its spot (`underground::reserves`).
fn reserves(t: &TestSim, id: ObjectId) -> bool {
    underground::reserves(object(t, id))
}

/// The passengers aboard `carrier`, by id.
fn sorted_aboard(t: &TestSim, carrier: ObjectId) -> Vec<ObjectId> {
    let mut on = aboard(t, carrier);
    on.sort_unstable();
    on
}

/// A burrowed Transport (1), facing east, surfaces onto the spot one length ahead of it
/// (`factions/syndicate/units/subterranean_transport.md > Burrowing and surfacing drive it forward one length`); a
/// Guard of its owner's (2), west of the spot, is ordered onto the middle of the spot from the Surface's first frame.
/// The spot is reserved from that frame until it is up: the Guard gets to its west edge and is held back, never
/// overlapping it, as it goes round the spot along its edges, as round any unit standing in its way
/// (`docs/movement.md > 6.3`), until its move ends by the spot's south edge. A Move held meanwhile takes the Transport
/// north once it is up, away from the Guard, and the Guard, sent again, gets onto the spot.
#[test]
fn while_it_surfaces_its_spot_holds_a_guard_back_until_it_is_up() {
    let spot = Vec2::new(736.0, 608.0);
    let mut t = burrowed_on(&flat(40, 24), spot.x - 2.0 * HALF.x, spot.y, |b| {
        b.spawn(GUARD, Some(P1), point(612.0, 608.0))
    });
    assert!(object(&t, id(1)).facing.abs() < 1e-3, "facing east");
    let given = give(&mut t, order(&[id(1)], surface()));
    assert!(!reserves(&t, id(1)), "not before its first frame");
    give(&mut t, order(&[id(2)], OrderKind::Move(Target::Point(spot))));
    give(&mut t, order(&[id(1)], move_to(spot.x, 200.0)));
    let mut closest = f32::MAX;
    while object(&t, id(1)).kind == BURROWED {
        assert!(reserves(&t, id(1)), "tick {}: reserved", t.sim().tick());
        let guard = object(&t, id(2)).pos;
        // Its Silhouette never overlaps the spot's box, on any side, but for the collision's contact step.
        assert!(!overlaps(&t, spot), "tick {}: held back, at {guard}", t.sim().tick());
        let gap = off_the_spot(guard, spot) - GUARD_RADIUS;
        closest = closest.min(gap);
        t.step();
    }
    assert_eq!(t.sim().tick(), given + FRAMES, "up after its 2 s");
    assert!(object(&t, id(1)).pos.distance(spot) < 2.0, "up on the spot");
    assert!(closest < 4.0, "it got to the edge: {closest} su off");
    assert!(!reserves(&t, id(1)), "up: a ground unit");
    // Its move ended at the edge, its goal taken; sent again, it gets there.
    t.run(60);
    give(&mut t, order(&[id(2)], OrderKind::Move(Target::Point(spot))));
    step_until(&mut t, 400, "the Guard gets onto the spot", |t| {
        object(t, id(2)).pos.distance(spot) < 8.0
    });
    assert!(
        object(&t, id(1)).pos.distance(spot) > HALF.y + GUARD_RADIUS,
        "the held Move took it away"
    );
}

/// Whether the Guard (2)'s round Silhouette overlaps the spot's box at `spot`, the Transport facing east, but for the
/// collision's contact step.
fn overlaps(t: &TestSim, spot: Vec2) -> bool {
    off_the_spot(object(t, id(2)).pos, spot) < GUARD_RADIUS - 2.0
}

/// How far `point` is from the box of the spot at `spot`, the Transport facing east: 0 inside it.
fn off_the_spot(point: Vec2, spot: Vec2) -> f32 {
    ((point - spot).abs() - HALF).max(Vec2::ZERO).length()
}

/// A Transport whose spot is reserved is an obstacle from that same tick (`underground::reserves`): a Guard of its
/// owner's (2) is sent onto the middle of a burrowed Transport's (1) spot, one length ahead of it. Without a Surface it
/// gets onto it; with one given as late as it still starts before the Guard would first overlap the spot, the spot is
/// reserved by that tick, and the Guard never overlaps it from the tick it is reserved until the Transport is up.
#[test]
fn a_reserved_spot_is_an_obstacle_from_the_same_tick() {
    let spot = Vec2::new(736.0, 608.0);
    let game = || {
        let mut t = burrowed_on(&flat(40, 24), spot.x - 2.0 * HALF.x, spot.y, |b| {
            b.spawn(GUARD, Some(P1), point(612.0, 608.0))
        });
        give(&mut t, order(&[id(2)], OrderKind::Move(Target::Point(spot))));
        t
    };
    let mut t = game();
    let mut last = None;
    while !overlaps(&t, spot) {
        if gate(&t, P1, order(&[id(1)], surface())).is_ok() {
            last = Some(t.sim().tick());
        }
        assert!(t.sim().tick() < 800, "the Guard gets onto the spot without a Surface");
        t.step();
    }
    let overlapping = t.sim().tick();
    let last = last.expect("the gate takes a Surface before the Guard gets there");
    // The latest of those ticks whose Surface starts (one given later finds the Guard on its Silhouette as it
    // starts): its spot reserved within a few ticks.
    let start = game().sim().tick();
    let surfaced = (start..=last).rev().find_map(|at| {
        let mut t = game();
        t.run(at - start);
        give(&mut t, order(&[id(1)], surface()));
        for _ in 0..5 {
            if reserves(&t, id(1)) {
                return Some(t);
            }
            t.step();
        }
        None
    });
    let mut t = surfaced.expect("a Surface given before the Guard gets there starts");
    let reserved = t.sim().tick();
    assert!(
        reserved <= overlapping,
        "reserved at tick {reserved}, the Guard over the spot at {overlapping}"
    );
    while object(&t, id(1)).kind == BURROWED {
        let tick = t.sim().tick();
        assert!(tick < reserved + FRAMES + 40, "up by tick {}", reserved + FRAMES + 40);
        assert!(reserves(&t, id(1)), "tick {tick}: reserved");
        assert!(!overlaps(&t, spot), "tick {tick}: the Guard over the reserved spot");
        t.step();
    }
}

/// A loaded burrowed Transport given an Enter onto its owner's Tier 2 Tunnel surfaces from where it is, coming up one
/// length ahead, its Surface ahead of the Enter in its orders, and then drives in with its two Guards aboard.
#[test]
fn an_enter_while_burrowed_surfaces_it_where_it_is_then_it_drives_in() {
    let (mut t, transport, guards) = network(&[], 2, 2);
    board(&mut t, &guards, transport);
    let burrowing = give(&mut t, order(&[transport], burrow()));
    t.run_until(burrowing + FRAMES);
    assert_eq!(object(&t, transport).kind, BURROWED);
    let at = object(&t, transport).pos;
    let entering = give(&mut t, order(&[transport], OrderKind::Enter(T1)));
    let orders = object(&t, transport).orders.as_ref().expect("orders");
    let current = orders.current.as_ref().map(|active| active.order.kind);
    let queue: Vec<OrderKind> = orders.queue.iter().map(|order| order.kind).collect();
    assert_eq!((current, queue), (Some(surface()), vec![OrderKind::Enter(T1)]));
    t.run_until(entering + FRAMES - 1);
    assert_eq!(object(&t, transport).kind, BURROWED, "2 s");
    t.step();
    assert_eq!(object(&t, transport).kind, TRANSPORT, "surfaced");
    let ahead = at + Vec2::new(2.0 * HALF.x, 0.0);
    assert!(
        object(&t, transport).pos.distance(ahead) < 2.0,
        "one length ahead of where it was"
    );
    step_until(&mut t, 800, "it drives in", |t| inside(t).contains(&transport));
    assert_eq!(sorted_aboard(&t, transport), guards, "loaded");
    assert!(dropped(&t, transport.0).is_empty());
}

/// Player 1's Tunnel ([`T1`]) as in [`network`], set to Tier 2 in tick 1, on `map`, then player 1's burrowed Transport
/// (2) at (`x`, `y`) and `more` from id 3: started with auto-targeting off, tick 1 run.
fn burrowed_by_a_tunnel(map: &str, x: f32, y: f32, more: impl FnOnce(ScenarioBuilder) -> ScenarioBuilder) -> TestSim {
    let scenario = ScenarioBuilder::new(map)
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Gdo)
        .spawn(TUNNEL, Some(P1), tile(12, 10))
        .spawn(BURROWED, Some(P1), point(x, y));
    let mut t = more(scenario).start();
    t.without_auto_targeting();
    t.debug_at(1, DebugCommand::SetTier { id: T1, tier: 2 });
    t.run_until(1);
    t
}

/// Burrowed under a Factory of player 2's, tiles (4, 4) to (6, 6), and given an Enter onto its owner's Tunnel, it
/// can't surface where it is: it drives off underground toward the Tunnel, surfaces at the first open ground on its
/// way, well short of the Tunnel, and then drives in. Its route, planned by its width (two tiles), runs diagonally off
/// the Factory's corner, at (448, 448). From the corner, facing south-east, the spot one length ahead, (538.5, 538.5),
/// is clear of the footprint, and Surface's check tests it against the footprints as it lies
/// (`Sim::check_unit_fits_facing`): it comes up there, 264 su (186.5 su each way) from where it was burrowed.
#[test]
fn an_enter_under_a_building_surfaces_at_the_first_open_ground_on_the_way_then_drives_in() {
    let transport = id(2);
    let mut t = burrowed_by_a_tunnel(&flat(40, 24), 352.0, 352.0, |b| {
        b.spawn(ObjectKind::Factory, Some(P2), tile(4, 4))
    });
    let at = object(&t, transport).pos;
    assert_eq!(gate(&t, P1, order(&[transport], surface())), Err(Reject::Blocked));
    let entering = give(&mut t, order(&[transport], OrderKind::Enter(T1)));
    let mut driven = 0.0f32;
    while object(&t, transport).kind == BURROWED {
        assert!(t.sim().tick() < entering + 800, "it surfaces\n{}", t.ascii(None));
        assert!(dropped(&t, transport.0).is_empty(), "nothing dropped");
        driven = driven.max(object(&t, transport).pos.distance(at));
        t.step();
    }
    let up = object(&t, transport).pos;
    assert!(driven > 96.0, "it drove off the Factory underground: {up}");
    assert!(
        up.distance(Vec2::new(538.5, 538.5)) < 1.0,
        "at the first open ground, not by the Tunnel: {up}"
    );
    step_until(&mut t, 1200, "it drives in", |t| inside(t).contains(&transport));
    assert!(dropped(&t, transport.0).is_empty());
}

/// Burrowed under a Factory of player 2's north of the Tunnel, tiles (12, 3) to (14, 5), it drives south underground;
/// the spot it would come up on from the spot it drives to taken meanwhile by a Peacekeeper of player 2's spawned at
/// the back of it, its Surface is refused there as it starts, and it drives on to the next spot further along its
/// route, 64 su on, whose spot one length ahead is clear of the Peacekeeper and lies against the Tunnel: it surfaces
/// there and drives in as it comes up.
#[test]
fn a_spot_taken_before_it_surfaces_there_sends_it_on_to_the_next_one() {
    let transport = id(2);
    let mut t = burrowed_by_a_tunnel(&flat(40, 24), 866.0, 288.0, |b| {
        b.spawn(ObjectKind::Factory, Some(P2), tile(12, 3))
    });
    let at = object(&t, transport).pos;
    let heading = |t: &TestSim| {
        let current = object(t, transport).orders.as_ref()?.current.as_ref()?;
        match current.order.kind {
            OrderKind::Move(Target::Point(spot)) => Some(spot),
            _ => None,
        }
    };
    give(&mut t, order(&[transport], OrderKind::Enter(T1)));
    step_until(&mut t, 200, "it drives off to a spot", |t| heading(t).is_some());
    let first = heading(&t).expect("a spot");
    let taken = t.sim().tick() + 1;
    let blocker = first + Vec2::new(0.0, HALF.x + 16.0);
    let pk = ObjectId(next_id(&t));
    t.debug_at(taken, spawn(ObjectKind::Peacekeeper, P2, SpawnAt::Point(blocker)));
    t.run_until(taken);
    assert!(
        t.sim().object(pk).is_some(),
        "the Peacekeeper at {blocker}, the spot {first}"
    );
    assert_eq!(object(&t, transport).kind, BURROWED, "taken before it surfaces");
    step_until(&mut t, 600, "it drives on to a next spot", |t| {
        heading(t).is_some_and(|spot| spot != first)
    });
    let next = heading(&t).expect("a next spot");
    assert!(
        next.distance(at) > first.distance(at),
        "further along: {first} then {next}"
    );
    // Its spot one length ahead lies against the Tunnel: up, it drives in the same tick.
    step_until(&mut t, 800, "it surfaces", |t| {
        sc_sim::vehicle_deploy::is_deploying(object(t, transport))
    });
    let up = sc_sim::vehicle_deploy::end_pos(object(&t, transport));
    assert!(
        up.distance(first + Vec2::new(0.0, 2.0 * HALF.x)) > 63.0,
        "not on the taken spot: {up}"
    );
    step_until(&mut t, 1200, "it drives in", |t| inside(t).contains(&transport));
    assert!(dropped(&t, transport.0).is_empty());
}

/// With no spot on its route where it can surface, the ground north of the Tunnel all Rugged, its Enter's Surface is
/// refused as it starts: both are dropped with the usual feedback, its spot was never reserved, and it stays
/// underground where it is.
#[test]
fn an_enter_with_no_spot_to_surface_on_the_way_is_dropped_and_it_stays_underground() {
    let transport = id(2);
    let mut rows = vec!["r".repeat(40); 10];
    rows.extend(vec![".".repeat(40); 14]);
    let mut t = burrowed_by_a_tunnel(&rows.join("\n"), 600.0, 300.0, |b| b);
    let at = object(&t, transport).pos;
    give(&mut t, order(&[transport], OrderKind::Enter(T1)));
    for _ in 0..FRAMES + 120 {
        assert!(!reserves(&t, transport), "tick {}: nothing reserved", t.sim().tick());
        t.step();
    }
    assert_eq!(dropped(&t, transport.0), [surface(), OrderKind::Enter(T1)]);
    assert_eq!(object(&t, transport).kind, BURROWED, "it stays underground");
    assert_eq!(object(&t, transport).pos, at, "where it is");
    assert!(is_idle(&t, transport) && inside(&t).is_empty());
}

/// Two Guards aboard: an Unload All given while it burrows is held and dropped once it is underground, with the usual
/// feedback, the Guards staying aboard; one given while it surfaces runs once it is up, and lets them out.
#[test]
fn an_unload_held_while_it_burrows_is_dropped_and_one_held_while_it_surfaces_runs() {
    let mut t = transport_and_guards(2);
    let guards = [id(2), id(3)];
    board(&mut t, &guards, id(1));
    let burrowing = give(&mut t, order(&[id(1)], burrow()));
    give(&mut t, order(&[id(1)], OrderKind::UnloadAll));
    t.run_until(burrowing + FRAMES + 2);
    assert_eq!(object(&t, id(1)).kind, BURROWED);
    assert_eq!(dropped(&t, 1), [OrderKind::UnloadAll], "dropped underground");
    assert_eq!(sorted_aboard(&t, id(1)), guards, "aboard underground");
    let surfacing = give(&mut t, order(&[id(1)], surface()));
    give(&mut t, order(&[id(1)], OrderKind::UnloadAll));
    t.run_until(surfacing + FRAMES - 1);
    assert_eq!(sorted_aboard(&t, id(1)), guards, "aboard while it surfaces");
    step_until(&mut t, 120, "they come out", |t| aboard(t, id(1)).is_empty());
    assert_eq!(object(&t, id(1)).kind, TRANSPORT);
    assert_eq!(unloaded(&t, id(1)).len(), 2);
    assert_eq!(dropped(&t, 1), [OrderKind::UnloadAll], "the second ran");
}
