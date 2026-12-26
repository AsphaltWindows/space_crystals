//! The Bike's way out of the network and back in (`factions/syndicate/tunnels.md > Tunnel Network`;
//! `factions/syndicate/tunnel_menus.md > EjectMenu`): only a Tier 2+ Tunnel lets it out, facing out of Side A, its box
//! turned with it, whichever way the Tunnel is turned; and it walks back in through the entry path. The 72 × 48 box of
//! the Transport is the sim's own test (`sim/network/tests.rs`), since only a test can give a ground vehicle that box.

use sc_sim::{Rotation, math};

use super::*;

/// [`assembly`]'s game with its Tunnel turned by `rotation`, about its centre: Side A faces north unturned, then, a
/// quarter turn clockwise at a time, east, south and west.
fn turned(rotation: Rotation) -> TestSim {
    let mut scenario = plant().spawn(ASSEMBLY, Some(P1), SpawnAt::Tile(VA_AT)).build();
    scenario.map.spawns[0].orientation = BuildingOrientation {
        rotation,
        flip_h: false,
        flip_v: false,
    };
    let mut t = TestSim::new(scenario);
    t.without_auto_targeting();
    t.debug_at(1, crystals(P1, BANK));
    t.debug_at(1, DebugCommand::SetTier { id: T1, tier: 2 });
    run_checked(&mut t, 1);
    t
}

/// Where a Bike stands once out of `tunnel`'s exit path: on its spot, facing out, its box against the wall.
fn bike_out(t: &TestSim, tunnel: ObjectId) -> Vec2 {
    let paths = paths(t, tunnel);
    paths.exit + paths.outward * (BIKE_LENGTH / 2.0 + 1.0 / 64.0)
}

/// Whether `unit`'s shape overlaps that of any other unit on the map.
fn overlaps_a_unit(t: &TestSim, unit: ObjectId) -> bool {
    let own = shape(t, unit);
    (t.sim().objects()).any(|o| o.id != unit && o.mover.is_some() && Shape::of(o).overlaps(&own))
}

/// The exit spot, for a vehicle too, in the four rotations of the Tunnel (`factions/syndicate/tunnel_menus.md >
/// EjectMenu`): a Bike ejected comes out facing out of Side A, its 72 × 36 box turned with it, so 72 su deep out
/// of the side and 36 su along it, its box against the wall, a sixty-fourth of a su clear of the footprint, on the exit
/// path's spot. It then drives straight out, never turning, to its stop point 1 grid unit and 3 more out, clear of the
/// exit path (`factions/syndicate/tunnels.md > SymmetryType`).
#[test]
fn a_bike_comes_out_of_side_a_facing_out_whichever_way_the_tunnel_faces() {
    let mut ways = Vec::new();
    for rotation in [Rotation::R0, Rotation::R90, Rotation::R180, Rotation::R270] {
        let mut t = turned(rotation);
        let [bike] = bikes_inside(&mut t, 1)[..] else {
            panic!("one Bike");
        };
        let paths = paths(&t, T1);
        ways.push(paths.outward);
        let start = t.sim().tick() + 1;
        t.at(start, P1, eject(T1, BIKE));
        run_checked(&mut t, start);
        assert_eq!(exits(&t, T1), [(start, bike)], "{rotation:?}");
        let o = object(&t, bike);
        let out = bike_out(&t, T1);
        assert!(o.pos.distance(out) < 1e-3, "{rotation:?}: at {}, not {out}", o.pos);
        assert!(
            math::facing_vector(o.facing).distance(paths.outward) < 1e-6,
            "{rotation:?}: facing out"
        );
        let half = shape(&t, bike).bound_half();
        let along = paths.outward.abs();
        let (deep, across) = (half.dot(along), half.dot(Vec2::ONE - along));
        assert!(
            (deep - BIKE_LENGTH / 2.0).abs() < 1e-3 && (across - BIKE_WIDTH / 2.0).abs() < 1e-3,
            "{rotation:?}: 72 su out of the side, 36 along it: {half}"
        );
        let footprint = Shape::footprint(object(&t, T1).placement.as_ref().expect("placed"));
        assert!(
            !shape(&t, bike).overlaps(&footprint),
            "{rotation:?}: clear of the Tunnel"
        );
        assert!(shape(&t, bike).gap(&footprint) < 0.1, "{rotation:?}: against the wall");
        run_for(&mut t, 200);
        let o = object(&t, bike);
        let parked = out + paths.outward * (4.0 * sc_sim::SU_PER_GU);
        assert!(
            o.pos.distance(parked) < 1.0,
            "{rotation:?}: 4 grid units out, at {}",
            o.pos
        );
        assert!(
            math::facing_vector(o.facing).distance(paths.outward) < 1e-4,
            "{rotation:?}: never turning"
        );
    }
    let mut sorted: Vec<(i32, i32)> = ways.iter().map(|v| (v.x.round() as i32, v.y.round() as i32)).collect();
    sorted.sort_unstable();
    assert_eq!(
        sorted,
        [(-1, 0), (0, -1), (0, 1), (1, 0)],
        "Side A faced each way: {ways:?}"
    );
}

/// `factions/syndicate/units/assault_bike.md`: UnitBase is WheeledVehicle, which exits only through Tier 2+ Tunnels
/// (`factions/syndicate/tunnels.md > Tunnel Network > Transit Tier Requirements`;
/// `factions/syndicate/tunnel_menus.md > EjectMenu`). With a Bike inside, player 1's second Tunnel (5), at Tier 1,
/// refuses its Eject ([`Reject::NoTransit`]) and lets nothing out when sent one anyway, and refuses a Bike's Enter,
/// where the Tier 2 Tunnel takes both: the Bike comes out of it.
#[test]
fn only_a_tier_2_tunnel_lets_a_bike_out() {
    let mut t = started(
        plant()
            .spawn(ASSEMBLY, Some(P1), SpawnAt::Tile(VA_AT))
            .spawn(TUNNEL, Some(P1), tile(30, 4)),
        2,
    );
    let tier_1 = id(4);
    assert_eq!(object(&t, tier_1).tunnel.as_ref().map(|state| state.tier), Some(1));
    let [bike] = bikes_inside(&mut t, 1)[..] else {
        panic!("one Bike");
    };
    let refused = Reject::NoTransit {
        tunnel: tier_1,
        kind: Some(BIKE),
    };
    assert_eq!(gate(&t, P1, eject(tier_1, BIKE)), Err(refused));
    assert_eq!(gate(&t, P1, eject(T1, BIKE)), Ok(()), "the Tier 2 Tunnel lets it out");
    let start = t.sim().tick() + 1;
    t.at(start, P1, eject(tier_1, BIKE));
    run_for(&mut t, 40);
    assert_eq!(
        (exits(&t, tier_1), inside(&t)),
        (vec![], vec![bike]),
        "nothing comes out"
    );
    t.at(t.sim().tick() + 1, P1, eject(T1, BIKE));
    run_for(&mut t, 1);
    assert_eq!(exits(&t, T1).len(), 1);
    assert_eq!(object(&t, bike).pos, bike_out(&t, T1));
    let refused = Reject::NoTransit {
        tunnel: tier_1,
        kind: None,
    };
    assert_eq!(gate(&t, P1, order(&[bike], OrderKind::Enter(tier_1))), Err(refused));
    assert_eq!(gate(&t, P1, order(&[bike], OrderKind::Enter(T1))), Ok(()));
}

/// From a Tier 2 Tunnel, five queued Bikes come out of the exit path without overlapping, by the Vehicle Assembly's
/// rally point on the surface (`factions/syndicate/structures/README.md > Tunnel Expansions > Rally Point Behavior`):
/// five Bikes queued at once come out one by one, each in the tick it is finished, 240 frames apart, on the exit path's
/// spot, overlapping no unit, and drive to the rally point north of the Tunnel, where they stop one behind another,
/// none left in the network or on the spot.
#[test]
fn five_bikes_trained_with_a_surface_rally_come_out_one_by_one() {
    let mut t = assembly();
    let to = Vec2::new(944.0, 160.0);
    let start = t.sim().tick() + 1;
    t.at(start, P1, rally(VA, Target::Point(to)));
    for _ in 0..5 {
        t.at(start, P1, train_bike(VA));
    }
    let mut out = Vec::new();
    while out.len() < 5 {
        assert!(t.sim().tick() < start + 5 * BIKE_FRAMES + 2, "{out:?}");
        step_checked(&mut t);
        let now = exits(&t, T1);
        if now.len() > out.len() {
            let (tick, bike) = now[out.len()];
            assert_eq!(tick, t.sim().tick());
            assert_eq!(object(&t, bike).pos, BIKE_OUT, "on the exit path's spot");
            assert!(!overlaps_a_unit(&t, bike), "clear of every unit");
            out.push((tick, bike));
        }
    }
    let finished: Vec<(Tick, ObjectId)> = produced(&t, VA);
    assert_eq!(out, finished, "each out in the tick it is finished");
    let ticks: Vec<Tick> = out.iter().map(|&(tick, _)| tick).collect();
    assert_eq!(ticks, [1, 2, 3, 4, 5].map(|n| start + n * BIKE_FRAMES - 1));
    run_for(&mut t, 600);
    assert!(inside(&t).is_empty() && queued(&t, T1).is_empty());
    for &(_, bike) in &out {
        let o = object(&t, bike);
        assert!(o.pos.distance(to) < 6.0 * sc_sim::SU_PER_GU, "{bike:?} at {}", o.pos);
        assert!(o.pos.y < 400.0, "{bike:?} off the exit path: {}", o.pos);
    }
}

/// Five Bikes ejected at once (`factions/syndicate/tunnel_menus.md > EjectMenu`), each sent on by its player as it
/// comes out: they come out two abreast, as two Bikes fit side by side on a Tier 2 path
/// (`factions/syndicate/tunnels.md > Tunnel > Look by tier`), in the order they went in: each pair in one tick, on the
/// exit path's two halves, 24 su either side of its spot, once the two before have driven off them, and the fifth,
/// the last, odd one, alone on the spot; overlapping no unit.
#[test]
fn five_ejected_bikes_come_out_two_abreast_as_each_is_sent_on() {
    let mut t = assembly();
    let bikes = bikes_inside(&mut t, 5);
    let start = t.sim().tick() + 1;
    for _ in 0..5 {
        t.at(start, P1, eject(T1, BIKE));
    }
    let mut out: Vec<(Tick, ObjectId)> = Vec::new();
    while out.len() < 5 {
        assert!(t.sim().tick() < start + 400, "{out:?}\n{}", t.ascii(None));
        step_checked(&mut t);
        for (tick, bike) in exits(&t, T1).into_iter().skip(out.len()) {
            let spot = match out.len() {
                4 => BIKE_OUT,
                n if n % 2 == 0 => BIKE_OUT + Vec2::new(24.0, 0.0),
                _ => BIKE_OUT - Vec2::new(24.0, 0.0),
            };
            assert_eq!(object(&t, bike).pos, spot, "on its spot of the exit path");
            assert!(!overlaps_a_unit(&t, bike), "clear of every unit");
            // Away north, out to the side of the half it came out on, so that the two of a pair don't cross.
            let away = Vec2::new(spot.x + (spot.x - BIKE_OUT.x) * (8.0 + 4.0 * out.len() as f32), 160.0);
            t.order_at(tick + 1, P1, &[bike], OrderKind::Move(Target::Point(away)), false);
            out.push((tick, bike));
        }
    }
    let order: Vec<ObjectId> = out.iter().map(|&(_, bike)| bike).collect();
    assert_eq!(order, bikes, "longest inside first");
    let ticks: Vec<Tick> = out.iter().map(|&(tick, _)| tick).collect();
    assert!(
        ticks[0] == ticks[1] && ticks[1] < ticks[2] && ticks[2] == ticks[3] && ticks[3] < ticks[4],
        "two by two, then the fifth: {out:?}"
    );
}

/// An idle wheeled or tracked vehicle doesn't make way (`systems/units.md`), so a vehicle with nowhere to go drives
/// clear of the exit (`factions/syndicate/tunnels.md > SymmetryType`): five Bikes ejected at once
/// with no order, as the EjectMenu leaves them (`factions/syndicate/tunnel_menus.md > EjectMenu`), all come out, two
/// abreast and the fifth alone, and cluster about 3 grid units beyond the end of the exit path: the first on its stop
/// point, beyond the half of the path it came out on, the others parked round it (`core/entities.md > Entrance and exit
/// > Exit Doorway` point 7). None is left in the network or over the exit path's spot.
#[test]
fn five_bikes_ejected_with_no_order_drive_clear_of_the_exit_path() {
    let mut t = assembly();
    let bikes = bikes_inside(&mut t, 5);
    let start = t.sim().tick() + 1;
    for _ in 0..5 {
        t.at(start, P1, eject(T1, BIKE));
    }
    run_for(&mut t, 1200);
    let out: Vec<ObjectId> = exits(&t, T1).iter().map(|&(_, bike)| bike).collect();
    assert_eq!(out, bikes, "all five come out");
    assert_eq!((queued(&t, T1), inside(&t)), (Vec::new(), Vec::new()));
    let stop = BIKE_OUT - Vec2::new(0.0, 4.0 * sc_sim::SU_PER_GU);
    let first = object(&t, bikes[0]).pos;
    let its_stop = stop + Vec2::new(24.0, 0.0);
    assert!(
        first.distance(its_stop) < 1.0,
        "the first on its stop point {its_stop}: {first}"
    );
    let next_out = Shape::silhouette(BIKE, BIKE_OUT, -std::f32::consts::FRAC_PI_2);
    for &bike in &bikes {
        let pos = object(&t, bike).pos;
        assert!(
            pos.distance(stop) < 2.0 * sc_sim::SU_PER_GU,
            "{bike:?} round the stop point {stop}: {pos}; all {:?}",
            bikes.iter().map(|&b| object(&t, b).pos).collect::<Vec<_>>()
        );
        assert!(
            !shape(&t, bike).overlaps(&next_out),
            "{bike:?} off the exit path's spot"
        );
        assert!(!overlaps_a_unit(&t, bike), "{bike:?} clear of every unit");
    }
}

/// Tier and transit (`factions/syndicate/tunnels.md > Tunnel Network`), the way in being a walk to the structure's
/// entrance side (`systems/controls/commands.md > Enter`): a Bike north of the Tier 2 Tunnel, ordered in, drives into
/// the entry path, its box turned with it (72 su deep against the north-facing side), and goes into the network; and
/// once the transit delay has passed it comes out again.
#[test]
fn a_bike_drives_into_a_tier_2_tunnel_through_the_entry_path() {
    let mut t = assembly();
    let paths = paths(&t, T1);
    assert_eq!(
        (paths.entry, paths.exit, paths.outward),
        (ENTRY_SPOT, EXIT_SPOT, Vec2::NEG_Y)
    );
    assert_eq!((paths.entry + paths.exit) / 2.0, SIDE_A);
    let bike = id(next_id(&t));
    t.spawn_unit_at(2, BIKE, P1, Vec2::new(700.0, 400.0));
    run_checked(&mut t, 2);
    assert_eq!(gate(&t, P1, order(&[bike], OrderKind::Enter(T1))), Ok(()));
    t.at(3, P1, order(&[bike], OrderKind::Enter(T1)));
    step_until(&mut t, 400, "the Bike drives in", |t| t.sim().held_unit(bike).is_some());
    let entered = (t.events().iter()).any(|(_, e)| *e == SimEvent::EnteredNetwork { unit: bike, tunnel: T1 });
    assert!(entered);
    assert!(!(t.events().iter()).any(|(_, e)| matches!(e, SimEvent::EnterFailed { .. })));
    let delay = sc_sim::network::rules().transit_delay;
    t.at(t.sim().tick() + delay + 1, P1, eject(T1, BIKE));
    run_for(&mut t, delay + 1);
    assert_eq!(exits(&t, T1).last().map(|&(_, unit)| unit), Some(bike));
    assert_eq!(object(&t, bike).pos, BIKE_OUT);
}
