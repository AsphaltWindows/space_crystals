//! Two abreast through a Tier 2+ Tunnel's paths when their widths fit (`factions/syndicate/tunnels.md > Tunnel > Look
//! by tier`, `factions/syndicate/tunnel_menus.md > EjectMenu`, `factions/syndicate/tunnels.md > Tunnel Network`).
//!
//! At Tier 2 [`base`]'s paths are 96 su wide: the exit path's spot is (944, 640), its halves' spots 24 su either side
//! of it, x 968 and 920; the entry path's spot is (848, 640).

use sc_sim::defs::TRANSIT_DELAY_TICKS;
use sc_sim::{MoveGoal, ProductionCommand, Target};

use super::*;

const BIKE: ObjectKind = ObjectKind::AssaultBike;
const BATTERY: ObjectKind = ObjectKind::LaserBattery;

/// The x of [`base`]'s exit path's spot at Tier 2, and of its two halves' spots.
const EXIT_X: f32 = 944.0;
const HALVES_X: [f32; 2] = [968.0, 920.0];
/// The x of [`base`]'s entry path's spot at Tier 2, and of its two halves' spots.
const ENTRY_X: f32 = 848.0;
const ENTRY_HALVES_X: [f32; 2] = [872.0, 824.0];

/// [`base`] with its Tunnel at tier `tier` from tick 1, auto-targeting off.
fn at_tier(tier: u8) -> TestSim {
    let mut t = base().start();
    t.without_auto_targeting()
        .debug_at(1, DebugCommand::SetTier { id: T1, tier });
    t
}

/// Units of `kinds`, player 1's, in a column 80 su apart, facing east, a Bike's turn radius (160 su) west and north
/// of the stand of the second half of [`base`]'s entry path at Tier 2, so that a Bike turns into it; ordered into the
/// Tunnel at tick 2; runs until all are inside and past the transit delay. Their ids, in the order they went in.
fn walk_in(t: &mut TestSim, kinds: &[ObjectKind]) -> Vec<ObjectId> {
    let first = next_id(t);
    let units: Vec<ObjectId> = (0..kinds.len() as u32).map(|i| id(first + i)).collect();
    for (i, &kind) in kinds.iter().enumerate() {
        t.spawn_unit_at(
            1,
            kind,
            P1,
            Vec2::new(ENTRY_HALVES_X[1] - 160.0, 440.0 - 80.0 * i as f32),
        );
    }
    t.at(2, P1, enter(&units, T1));
    while inside(t).len() < units.len() {
        assert!(
            t.sim().tick() < 200 + 60 * units.len() as Tick,
            "they walk in: {:?}",
            inside(t)
        );
        step_checked(t);
    }
    assert!(gave_up(t).is_empty());
    let last = entries(t).last().unwrap().0;
    run_checked(t, last + TRANSIT_DELAY_TICKS - 1);
    entries(t).iter().map(|&(_, unit)| unit).collect()
}

/// Sets the Tunnel's rally point 9 grid units north of its exit path's spot, so that the units out walk off in a
/// stream, clear of any crowd at the exit, and ejects one unit of each of `kinds`, in that order, all in the next tick;
/// runs 300 ticks more under the held store's invariants. The tick of the clicks, and each unit that came out of the
/// Tunnel, in order, with the tick it came out in and where it appeared.
fn eject_all(t: &mut TestSim, kinds: &[ObjectKind]) -> (Tick, Vec<(Tick, ObjectId, Vec2)>) {
    let tick = t.sim().tick() + 1;
    let to = paths(t, T1).exit - Vec2::new(0.0, 9.0 * 64.0);
    let rally = Command::Production {
        objects: vec![T1],
        command: ProductionCommand::SetRally(Target::Point(to)),
    };
    t.at(tick, P1, rally);
    for &kind in kinds {
        t.at(tick, P1, eject(T1, kind));
    }
    let mut out = Vec::new();
    while t.sim().tick() < tick + 300 {
        step_checked(t);
        for (at, unit) in exits(t, T1).into_iter().skip(out.len()) {
            out.push((at, unit, t.pos(unit.0)));
        }
    }
    (tick, out)
}

/// Where a unit whose box is `half_depth` deep out of Side A stands against [`base`]'s Side A, on the spot at `x`.
fn on_spot(x: f32, half_depth: f32) -> Vec2 {
    Vec2::new(x, 640.0 - half_depth - 1.0 / 64.0)
}

/// The ticks the units of `out` came out in.
fn ticks(out: &[(Tick, ObjectId, Vec2)]) -> Vec<Tick> {
    out.iter().map(|&(at, _, _)| at).collect()
}

/// The ticks from each unit of `out` to the next.
fn gaps(out: &[(Tick, ObjectId, Vec2)]) -> Vec<Tick> {
    ticks(out).windows(2).map(|w| w[1] - w[0]).collect()
}

/// Of `units`, those of `kind`, in their order; on the map or inside.
fn of_kind(t: &TestSim, units: &[ObjectId], kind: ObjectKind) -> Vec<ObjectId> {
    let kind_of = |unit: ObjectId| {
        let on_map = t.sim().object(unit).map(|o| o.kind);
        on_map.or_else(|| t.sim().held_unit(unit).map(|held| held.object.kind))
    };
    units
        .iter()
        .copied()
        .filter(|&unit| kind_of(unit) == Some(kind))
        .collect()
}

/// Six Guards walked in, then ejected at a Tunnel of tier `tier` ([`eject_all`]). The units out, the clicks' tick and
/// the ids in the order they went in.
fn six_guards_out(tier: u8) -> (Vec<(Tick, ObjectId, Vec2)>, Tick, Vec<ObjectId>) {
    let mut t = at_tier(tier);
    let guards = walk_in(&mut t, &[GUARD; 6]);
    let (tick, out) = eject_all(&mut t, &[GUARD; 6]);
    assert!(inside(&t).is_empty(), "all six out");
    (out, tick, guards)
}

/// (a) At Tier 2 six Guards come out in three pairs, each pair in one tick, side by side on the exit path's two
/// halves, in the order they went in (the one inside longest first, on the first half); each pair as soon as the one
/// before has walked off the halves. So the stream leaves about twice as fast as at Tier 1, where each Guard waits
/// for the one before it to walk off the path's spot. Measured, from the clicks: the last pair out 19 ticks later at
/// Tier 2 (a pair every 9 or 10 ticks), the last Guard 49 ticks later at Tier 1 (one every 9 or 10 ticks), so 4.75
/// ticks a unit against 9.8, 2.06 times the rate.
#[test]
fn six_guards_come_out_of_a_tier_2_tunnel_in_three_pairs_twice_as_fast() {
    let (out, tick, guards) = six_guards_out(2);
    let (single, single_tick, _) = six_guards_out(1);
    let span = |out: &[(Tick, ObjectId, Vec2)], tick: Tick| out.last().unwrap().0 - tick;
    let (pairs, one_by_one) = (span(&out, tick), span(&single, single_tick));
    let info = format!("Tier 2 {:?}, Tier 1 {:?}", ticks(&out), ticks(&single));
    let order: Vec<ObjectId> = out.iter().map(|&(_, unit, _)| unit).collect();
    assert_eq!(order, guards, "the order they went in");
    assert_eq!(ticks(&out)[0], tick, "{info}");
    for (n, pair) in out.chunks(2).enumerate() {
        assert_eq!(pair[0].0, pair[1].0, "pair {n} in one tick: {info}");
        for (i, &(_, unit, at)) in pair.iter().enumerate() {
            let spot = on_spot(HALVES_X[i], GUARD_HALF.y);
            assert!(at.distance(spot) < 1e-3, "{unit:?} on half {i}, at {at}, not {spot}");
        }
    }
    // Ticks per unit: a pair every `pairs / 2` ticks at Tier 2, a unit every `one_by_one / 5` at Tier 1.
    let rate = (one_by_one as f32 / 5.0) / (pairs as f32 / 4.0);
    assert!((1.8..=2.3).contains(&rate), "about twice as fast: {rate}; {info}");
}

/// (f) At Tier 1 the same six Guards come out single file: one a tick at most, each on the exit path's own spot,
/// (928, 640), in the order they went in, each once the one before has walked off it.
#[test]
fn a_tier_1_tunnel_lets_them_out_single_file() {
    let (out, tick, guards) = six_guards_out(1);
    let order: Vec<ObjectId> = out.iter().map(|&(_, unit, _)| unit).collect();
    assert_eq!(order, guards);
    assert_eq!(out[0].0, tick);
    assert!(gaps(&out).iter().all(|gap| (9..=10).contains(gap)), "{:?}", ticks(&out));
    for &(_, unit, at) in &out {
        assert!(at.distance(EXIT) < 1e-3, "{unit:?} on the exit spot, at {at}");
    }
}

/// (b) Two Assault Bikes pair (36 su at their widest each, 72 together), and so do a Bike and a Guard (77 su): with
/// three Bikes and a Guard inside, ejecting Bike, Bike, Bike, Guard brings out the first two Bikes side by side in one
/// tick, then the third Bike beside the Guard.
#[test]
fn two_bikes_pair_and_so_do_a_bike_and_a_guard() {
    let mut t = at_tier(2);
    let went_in = walk_in(&mut t, &[BIKE, BIKE, BIKE, GUARD]);
    let expected = [of_kind(&t, &went_in, BIKE), of_kind(&t, &went_in, GUARD)].concat();
    let (tick, out) = eject_all(&mut t, &[BIKE, BIKE, BIKE, GUARD]);
    let order: Vec<ObjectId> = out.iter().map(|&(_, unit, _)| unit).collect();
    assert_eq!(order, expected);
    let ticks = ticks(&out);
    assert_eq!(ticks[0], tick);
    assert_eq!(ticks[0], ticks[1], "two Bikes side by side");
    assert!(ticks[2] > ticks[1], "the third Bike after them");
    assert_eq!(ticks[2], ticks[3], "a Bike and a Guard side by side");
    for pair in out.chunks(2) {
        for (i, &(_, unit, at)) in pair.iter().enumerate() {
            assert!((at.x - HALVES_X[i]).abs() < 1e-3, "{unit:?} on half {i}, at {at}");
        }
    }
}

/// (c) A Laser Battery (80 su wide) pairs with nothing: between two Guards it comes out alone on the exit path's own
/// spot, its box across both halves, once the Guard before it (alone too, as it can't pair with the Battery) has
/// cleared it; the Guard after it waits until the Battery has, and comes out on that spot too, the last, odd one. One
/// unit a tick, all on the path's spot.
#[test]
fn a_laser_battery_goes_alone_and_the_unit_after_it_waits() {
    let mut t = at_tier(2);
    let went_in = walk_in(&mut t, &[GUARD, BATTERY, GUARD]);
    let (guards, battery) = (of_kind(&t, &went_in, GUARD), of_kind(&t, &went_in, BATTERY));
    let (tick, out) = eject_all(&mut t, &[GUARD, BATTERY, GUARD]);
    let order: Vec<ObjectId> = out.iter().map(|&(_, unit, _)| unit).collect();
    assert_eq!(order, [guards[0], battery[0], guards[1]]);
    let ticks = ticks(&out);
    assert_eq!(ticks[0], tick, "the first Guard at once");
    assert!(ticks[0] < ticks[1] && ticks[1] < ticks[2], "one at a time: {ticks:?}");
    for &(_, unit, at) in &out {
        assert!(
            (at.x - EXIT_X).abs() < 1e-3,
            "{unit:?} alone on the path's spot, at {at}"
        );
    }
}

/// (d) Of three Guards the first two come out side by side on the halves, and the third, the last, odd one, alone on
/// the path's own spot once they have cleared it: 8 ticks later, measured, as the round Guards on the halves need not
/// walk their whole width off the wall to clear a round one in the middle.
#[test]
fn an_odd_last_unit_goes_alone() {
    let mut t = at_tier(2);
    walk_in(&mut t, &[GUARD; 3]);
    let (tick, out) = eject_all(&mut t, &[GUARD; 3]);
    assert_eq!(ticks(&out)[..2], [tick, tick]);
    assert!(
        (8..=9).contains(&gaps(&out)[1]),
        "once they have cleared it: {:?}",
        ticks(&out)
    );
    for (i, &(_, unit, at)) in out[..2].iter().enumerate() {
        assert!(
            at.distance(on_spot(HALVES_X[i], GUARD_HALF.y)) < 1e-3,
            "{unit:?} on half {i}, at {at}"
        );
    }
    let (_, unit, at) = out[2];
    assert!(
        at.distance(on_spot(EXIT_X, GUARD_HALF.y)) < 1e-3,
        "{unit:?} alone on the path's spot, at {at}"
    );
}

/// (e) Each half's spot takes the next unit that pairs as soon as it is clear, not once both are: with an enemy Guard
/// standing on the first half's spot for good, four Guards all come out on the second half, each as soon as the one
/// before has walked off it: 8 to 10 ticks after it, measured (9 for a Guard's width from a standing start, the
/// strides of the one ahead on its way to the rally point holding it a tick more or less).
#[test]
fn each_half_takes_the_next_unit_as_soon_as_it_is_clear() {
    let mut t = at_tier(2);
    walk_in(&mut t, &[GUARD; 4]);
    let blocker = id(next_id(&t));
    let now = t.sim().tick();
    t.debug_at(
        now + 1,
        spawn(GUARD, P2, SpawnAt::Point(on_spot(HALVES_X[0], GUARD_HALF.y))),
    );
    step_checked(&mut t);
    let (tick, out) = eject_all(&mut t, &[GUARD; 4]);
    assert_eq!((out.len(), out[0].0), (4, tick));
    assert!(gaps(&out).iter().all(|gap| (8..=10).contains(gap)), "{:?}", ticks(&out));
    for &(_, unit, at) in &out {
        assert!(
            at.distance(on_spot(HALVES_X[1], GUARD_HALF.y)) < 1e-3,
            "{unit:?} on the free half, at {at}"
        );
    }
    assert!(
        t.pos(blocker.0).distance(on_spot(HALVES_X[0], GUARD_HALF.y)) < 1e-3,
        "the blocker stayed"
    );
}

/// (g) The order out stays the queue's, the one of the chosen type inside longest first, pairs or not: with Guard,
/// Bike, Guard, Bike gone in in that order, ejecting Bike, Guard, Bike, Guard brings out the first Bike beside the
/// first Guard, then the second Bike beside the second Guard, each pair's first on the first half.
#[test]
fn the_order_out_is_the_queues() {
    let mut t = at_tier(2);
    let went_in = walk_in(&mut t, &[GUARD, BIKE, GUARD, BIKE]);
    let (bikes, guards) = (of_kind(&t, &went_in, BIKE), of_kind(&t, &went_in, GUARD));
    let (tick, out) = eject_all(&mut t, &[BIKE, GUARD, BIKE, GUARD]);
    let order: Vec<ObjectId> = out.iter().map(|&(_, unit, _)| unit).collect();
    assert_eq!(order, [bikes[0], guards[0], bikes[1], guards[1]]);
    let ticks = ticks(&out);
    assert_eq!((ticks[0], ticks[1]), (tick, tick));
    assert_eq!(ticks[2], ticks[3]);
    for pair in out.chunks(2) {
        for (i, &(_, unit, at)) in pair.iter().enumerate() {
            assert!((at.x - HALVES_X[i]).abs() < 1e-3, "{unit:?} on half {i}, at {at}");
        }
    }
}

/// Two units of `kinds` side by side 200 su north of Side A, straight north of the entry path's halves at Tier 2,
/// ordered in together at tick 2 at a Tunnel of tier `tier`; runs until both are inside. The ticks they went in, by
/// unit, and the point each walked to, as its Enter set it.
fn two_walk_in(tier: u8, kinds: [ObjectKind; 2]) -> Vec<(Tick, ObjectId, Vec2)> {
    let mut t = at_tier(tier);
    let first = next_id(&t);
    let units = [id(first), id(first + 1)];
    // Each straight north of the half it walks to; a Battery 90 su west of the path's spot, its 128 su length along
    // the side clear of the other unit.
    for (kind, x) in kinds.into_iter().zip(ENTRY_HALVES_X) {
        let x = if kind == BATTERY { ENTRY_X - 90.0 } else { x };
        t.spawn_unit_at(1, kind, P1, Vec2::new(x, 440.0));
    }
    t.at(2, P1, enter(&units, T1)).run_until(2);
    let goals = units.map(|unit| match t.mover(unit.0).goal {
        MoveGoal::Point(to) => to,
        goal => panic!("{unit:?} walks to a point, not {goal:?}"),
    });
    while inside(&t).len() < 2 {
        assert!(t.sim().tick() < 400, "both walk in: {:?}", inside(&t));
        step_checked(&mut t);
    }
    assert!(gave_up(&t).is_empty());
    let went_in = entries(&t);
    went_in
        .into_iter()
        .map(|(at, unit)| (at, unit, goals[units.iter().position(|&u| u == unit).unwrap()]))
        .collect()
}

/// Entering (a): at Tier 2 two Guards ordered in side by side walk in together, each to the half of the entry path on
/// its side, and go in in the same tick.
#[test]
fn two_guards_side_by_side_walk_into_a_tier_2_tunnel_together() {
    let went_in = two_walk_in(2, [GUARD, GUARD]);
    assert_eq!(went_in[0].0, went_in[1].0, "in the same tick: {went_in:?}");
    let mut halves: Vec<f32> = went_in.iter().map(|&(_, _, to)| to.x).collect();
    halves.sort_by(f32::total_cmp);
    assert_eq!(halves, [ENTRY_HALVES_X[1], ENTRY_HALVES_X[0]], "one to each half");
    assert!(
        went_in.iter().all(|&(_, _, to)| to == on_spot(to.x, GUARD_HALF.y)),
        "against the wall"
    );
}

/// Entering (b): a Laser Battery walks in alone, to the entry path's own spot, its middle: beside a Guard ordered in
/// with it, the two go in in different ticks.
#[test]
fn a_laser_battery_walks_in_alone() {
    let went_in = two_walk_in(2, [GUARD, BATTERY]);
    assert_ne!(went_in[0].0, went_in[1].0, "one after the other: {went_in:?}");
    let battery = went_in
        .iter()
        .find(|&&(_, unit, _)| unit == id(3))
        .expect("the Battery went in");
    assert_eq!(battery.2.x, ENTRY_X, "to the path's spot");
}

/// Entering (c): at Tier 1 the same two Guards go in single file, in different ticks.
#[test]
fn a_tier_1_tunnel_takes_them_in_single_file() {
    let went_in = two_walk_in(1, [GUARD, GUARD]);
    assert_ne!(went_in[0].0, went_in[1].0, "one after the other: {went_in:?}");
}
