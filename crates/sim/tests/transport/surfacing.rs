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

/// A burrowed Transport (1), facing east, surfaces where it stands; a Guard of its owner's (2), west of it, is ordered
/// onto the middle of its spot from the Surface's first frame. The spot is reserved from that frame until it is up:
/// the Guard is held back at its edge, never overlapping it. A Move held meanwhile takes the Transport south once
/// it is up, and the Guard, sent again, gets onto the spot.
#[test]
fn while_it_surfaces_its_spot_holds_a_guard_back_until_it_is_up() {
    let spot = Vec2::new(736.0, 608.0);
    let mut t = burrowed_on(&flat(40, 24), spot.x, spot.y, |b| {
        b.spawn(GUARD, Some(P1), point(640.0, 608.0))
    });
    assert!(object(&t, id(1)).facing.abs() < 1e-3, "facing east");
    let given = give(&mut t, order(&[id(1)], surface()));
    assert!(!reserves(&t, id(1)), "not before its first frame");
    give(&mut t, order(&[id(2)], OrderKind::Move(Target::Point(spot))));
    give(&mut t, order(&[id(1)], move_to(spot.x, 1000.0)));
    let mut closest = f32::MAX;
    while object(&t, id(1)).kind == BURROWED {
        assert!(reserves(&t, id(1)), "tick {}: reserved", t.sim().tick());
        let guard = object(&t, id(2)).pos;
        let gap = spot.x - guard.x;
        // Its box never overlaps the spot's, but for the collision's contact step.
        let clear = gap >= HALF.x + GUARD_HALF - 2.0 || (guard.y - spot.y).abs() >= HALF.y + GUARD_HALF - 2.0;
        assert!(clear, "tick {}: held back, at {guard}", t.sim().tick());
        closest = closest.min(gap);
        t.step();
    }
    assert_eq!(t.sim().tick(), given + FRAMES, "up after its 48 frames");
    assert!(
        closest < HALF.x + GUARD_HALF + 4.0,
        "it got to the edge: {closest} su off"
    );
    assert!(!reserves(&t, id(1)), "up: a ground unit");
    // Its move ended at the edge, its goal taken; sent again, it gets there.
    t.run(30);
    give(&mut t, order(&[id(2)], OrderKind::Move(Target::Point(spot))));
    step_until(&mut t, 200, "the Guard gets onto the spot", |t| {
        object(t, id(2)).pos.distance(spot) < 8.0
    });
    assert!(
        object(&t, id(1)).pos.distance(spot) > HALF.y + GUARD_HALF,
        "the held Move took it away"
    );
}

/// A loaded burrowed Transport given an Enter onto its owner's Tier 2 Tunnel surfaces where it is, its Surface ahead
/// of the Enter in its orders, and then drives in with its two Guards aboard.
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
    assert_eq!(object(&t, transport).kind, BURROWED, "48 frames");
    t.step();
    assert_eq!(object(&t, transport).kind, TRANSPORT, "surfaced");
    assert_eq!(object(&t, transport).pos, at, "where it was");
    step_until(&mut t, 400, "it drives in", |t| inside(t).contains(&transport));
    assert_eq!(sorted_aboard(&t, transport), guards, "loaded");
    assert!(dropped(&t, transport.0).is_empty());
}

/// Where it can't surface, a Peacekeeper of player 2's standing over it, the Enter's Surface is refused as it starts:
/// both are dropped with the usual feedback, its spot was never reserved, and it stays underground where it is.
/// Placeholder (not in the design: what an Enter does whose Surface is refused).
#[test]
fn an_enter_whose_surface_is_refused_is_dropped_and_it_stays_underground() {
    let (mut t, transport, _) = network(&[], 0, 2);
    let burrowing = give(&mut t, order(&[transport], burrow()));
    t.run_until(burrowing + FRAMES);
    let at = object(&t, transport).pos;
    let over = t.sim().tick() + 1;
    t.debug_at(
        over,
        spawn(ObjectKind::Peacekeeper, P2, SpawnAt::Point(at + Vec2::new(20.0, 0.0))),
    );
    t.run_until(over);
    give(&mut t, order(&[transport], OrderKind::Enter(T1)));
    for _ in 0..FRAMES + 60 {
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
    step_until(&mut t, 60, "they come out", |t| aboard(t, id(1)).is_empty());
    assert_eq!(object(&t, id(1)).kind, TRANSPORT);
    assert_eq!(unloaded(&t, id(1)).len(), 2);
    assert_eq!(dropped(&t, 1), [OrderKind::UnloadAll], "the second ran");
}
