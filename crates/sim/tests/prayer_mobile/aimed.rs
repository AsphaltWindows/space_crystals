//! Suppress aimed at a point (`systems/mechanics/energy_and_effects.md > Cast archetypes > Targeted direction cast`,
//! `systems/mechanics/energy_and_effects.md > Cast source (like a turret)`; `factions/cults/units/prayer_mobile.md >
//! Abilities`): within its CastArc it screeches toward the point at once and keeps its orders; outside it, the cast is
//! its order (`OrderKind::CastToward`), which drives it round until the point is within its arc, screeches, and leaves
//! it standing.

use sc_sim::math::{degrees_to_radians, facing_vector, vector_angle, wrap_angle};
use sc_sim::{OrderKind, SpawnAt, Target};

use super::*;

/// Half the vehicle's CastArc, its 90° in all.
pub(super) const HALF_ARC: f32 = std::f32::consts::FRAC_PI_4;
/// North, as a facing: toward -y.
const NORTH: f32 = -std::f32::consts::FRAC_PI_2;

/// A game of `w` × `h` tiles with player 2 the Cults, in which player 1's Prayer-mobile (1) stands at `at`, facing
/// east, charged to 100; auto-targeting off.
fn charged(w: usize, h: usize, at: Vec2) -> TestSim {
    let mut t = versus(Faction::Cults, w, h)
        .spawn(PRAYER_MOBILE, Some(P1), SpawnAt::Point(at))
        .start();
    t.without_auto_targeting();
    charge(&mut t, id(1), 100);
    t
}

/// Player 1's F from `caster`, aimed at `at`.
fn suppress_at(caster: ObjectId, at: Vec2) -> Command {
    Command::Cast {
        casters: vec![caster],
        ability: SUPPRESS,
        at,
    }
}

/// The point `distance` su from `from`, `degrees` off `facing` (positive clockwise, toward +y).
fn off(from: Vec2, facing: f32, degrees: f32, distance: f32) -> Vec2 {
    from + distance * facing_vector(facing + degrees_to_radians(degrees))
}

/// The Suppress casts so far: their ticks and the direction each arc was centred on.
pub(super) fn screeches(t: &TestSim) -> Vec<(Tick, f32)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::Cast {
                ability: SUPPRESS,
                facing,
                ..
            } => Some((*tick, facing)),
            _ => None,
        })
        .collect()
}

/// The orders `id` has now, its current one first.
pub(super) fn orders(t: &TestSim, id: ObjectId) -> Vec<OrderKind> {
    let Some(orders) = t.sim().object(id).and_then(|o| o.orders.as_ref()) else {
        return vec![];
    };
    let current = orders.current.as_ref().map(|active| active.order.kind);
    current.into_iter().chain(orders.queue.iter().map(|o| o.kind)).collect()
}

/// How far the direction from `id` to `at` is off its facing, in radians.
pub(super) fn off_facing(t: &TestSim, id: ObjectId, at: Vec2) -> f32 {
    let o = t.sim().object(id).expect("on the map");
    wrap_angle(vector_angle(at - o.pos) - o.facing).abs()
}

/// Aimed within its arc: a Prayer-mobile driving north is given a Suppress at a point north-east, 40° off its facing
/// (within its 45°): it screeches toward the point in that tick, its arc centred on the direction to it, and drives on
/// north, its Move kept. Player 2's Recruits 20° (2) and 60° (3) clockwise of north, within 5 grid units, are in the
/// 90° toward the point, and can't attack for 4 s; its Recruit 30° anticlockwise of north (4), ahead of the vehicle but
/// outside that arc, can.
#[test]
fn driving_north_it_screeches_north_east_at_once_and_drives_on() {
    let mut t = charged(30, 40, Vec2::new(640.0, 2300.0));
    let pm = id(1);
    let tick = t.sim().tick() + 1;
    t.order_at(
        tick,
        P1,
        &[pm],
        OrderKind::Move(Target::Point(Vec2::new(700.0, 100.0))),
        false,
    );
    let start = t.sim().tick();
    // Round to north, then straight on: its heading, within 3° of north, the same from a tick to the next.
    let facing = |t: &TestSim| t.sim().object(pm).expect("driving").facing;
    let mut last = facing(&t);
    loop {
        assert!(t.sim().tick() < start + 400, "it turns north");
        t.step();
        let now = facing(&t);
        if (now - NORTH).abs() < degrees_to_radians(3.0) && now == last {
            break;
        }
        last = now;
    }
    let heading = last;
    // Two ticks on, as it drives on north: the Recruits come in in the next, the cast is the one after.
    let here = t.sim().object(pm).expect("driving").pos;
    let then = |degrees: f32, distance: f32| off(here + 6.0 * facing_vector(heading), heading, degrees, distance);
    let tick = t.sim().tick() + 1;
    for (degrees, distance) in [(20.0, 200.0), (60.0, 250.0), (-30.0, 150.0)] {
        t.spawn_unit_at(tick, RECRUIT, P2, then(degrees, distance));
    }
    t.run_until(tick);
    let (in_arc, in_arc_too, ahead) = (id(2), id(3), id(4));
    let pos = t.sim().object(pm).expect("driving").pos;
    let at = off(pos, heading, 40.0, 400.0);
    let c = t.sim().tick() + 1;
    assert_eq!(validate(&t, suppress_at(pm, at)), Ok(()));
    t.at(c, P1, suppress_at(pm, at));
    t.run_until(c);
    assert_eq!(screeches(&t).len(), 1, "one screech");
    let (tick, facing) = screeches(&t)[0];
    assert_eq!(tick, c, "at once");
    assert!(
        (facing - vector_angle(at - pos)).abs() < 1e-4,
        "toward the point: {facing}"
    );
    for unit in [in_arc, in_arc_too] {
        assert_eq!(buffs(&t, unit), buff(SUPPRESS, c, SUPPRESS_TICKS), "{unit:?}");
        assert!(sc_sim::suppress::holds_fire(t.sim().object(unit).unwrap()), "{unit:?}");
    }
    assert_eq!(buffs(&t, ahead), [], "ahead of it, outside the arc");
    assert!(
        off_facing(&t, pm, t.sim().object(ahead).unwrap().pos) < HALF_ARC,
        "#4 is ahead of it"
    );
    assert_eq!(
        orders(&t, pm),
        [OrderKind::Move(Target::Point(Vec2::new(700.0, 100.0)))],
        "its Move kept"
    );
    t.run_until(c + 20);
    let o = t.sim().object(pm).expect("driving");
    assert!(
        o.pos.y < pos.y - 30.0 && (o.facing - heading).abs() < 0.01,
        "drives on north: {}",
        o.pos
    );
}

/// A point behind it: the cast is its order, which curves it round, its facing turning as it drives, until the point
/// is within 45° of its facing; then it screeches, its arc centred on the direction to the point, its energy spent
/// once then, and it brakes to a stop with no order left.
#[test]
fn a_point_behind_it_curves_it_round_to_screech_then_it_stands() {
    let vehicle = Vec2::new(960.0, 640.0);
    let mut t = charged(30, 20, vehicle);
    let pm = id(1);
    let at = off(vehicle, 0.0, 170.0, 300.0);
    let c = t.sim().tick() + 1;
    assert_eq!(validate(&t, suppress_at(pm, at)), Ok(()));
    t.at(c, P1, suppress_at(pm, at));
    t.run_until(c);
    assert_eq!(screeches(&t), [], "not at once");
    assert_eq!(
        orders(&t, pm),
        [OrderKind::CastToward { ability: SUPPRESS, at }],
        "its order"
    );
    let mut track: Vec<(Tick, Vec2, f32, u32)> = vec![];
    while screeches(&t).is_empty() {
        assert!(t.sim().tick() < c + 800, "it comes round");
        let o = t.sim().object(pm).expect("on the map");
        track.push((t.sim().tick(), o.pos, o.facing, energy(&t, pm)));
        t.step();
    }
    let (tick, facing) = screeches(&t)[0];
    let &(before, pos, last_facing, charged) = track.last().unwrap();
    assert_eq!(before + 1, tick);
    // It drove: its facing turned through more than 90° while it moved.
    let turned = wrap_angle(last_facing - track[0].2).abs();
    assert!(turned > std::f32::consts::FRAC_PI_2, "turned {turned}");
    assert!(track.windows(2).any(|w| w[0].1 != w[1].1), "it drove");
    let moving_and_turning = track.windows(2).filter(|w| w[0].1 != w[1].1 && w[0].2 != w[1].2);
    assert!(moving_and_turning.count() > 20, "it turns as it drives");
    // The screech came as the direction came within 45° of its facing, not before.
    let off = |pos: Vec2, facing: f32| wrap_angle(vector_angle(at - pos) - facing).abs();
    assert!(off(pos, last_facing) <= HALF_ARC, "within its arc then");
    let (_, earlier_pos, earlier_facing, _) = track[track.len() - 2];
    assert!(off(earlier_pos, earlier_facing) > HALF_ARC, "outside it a tick before");
    assert!(
        (facing - vector_angle(at - pos)).abs() < 1e-4,
        "toward the point: {facing}"
    );
    // The energy: kept through the turn, spent once at the screech.
    assert!(track.windows(2).all(|w| w[1].3 >= w[0].3), "not spent at the order");
    assert_eq!(energy(&t, pm) + 100 * ONE, charged + A_TICK, "spent at the screech");
    // It stands, its order over.
    assert_eq!(orders(&t, pm), [], "no order left");
    t.run_until(tick + 60);
    let stopped = t.sim().object(pm).expect("on the map").pos;
    t.run_until(tick + 80);
    assert_eq!(t.sim().object(pm).expect("on the map").pos, stopped, "standing");
    assert_eq!(orders(&t, pm), []);
    assert_eq!(screeches(&t).len(), 1, "once");
}

/// A point 20 grid units off within its arc: the screech at once, the point setting the direction only: player 2's
/// Recruit 4 grid units off in that direction (2) is suppressed, its Recruit 6 grid units off (3) isn't.
#[test]
fn a_point_20_grid_units_off_within_its_arc_sets_only_the_direction() {
    let vehicle = Vec2::new(300.0, 640.0);
    let mut t = charged(30, 20, vehicle);
    let pm = id(1);
    let at = off(vehicle, 0.0, 30.0, 1280.0);
    let near = spawn(&mut t, RECRUIT, P2, off(vehicle, 0.0, 30.0, 256.0));
    let far = spawn(&mut t, RECRUIT, P2, off(vehicle, 0.0, 30.0, 384.0));
    let c = t.sim().tick() + 1;
    t.at(c, P1, suppress_at(pm, at));
    t.run_until(c);
    assert_eq!(screeches(&t).iter().map(|s| s.0).collect::<Vec<_>>(), [c], "at once");
    assert_eq!(orders(&t, pm), [], "no order");
    assert_eq!(buffs(&t, near), buff(SUPPRESS, c, SUPPRESS_TICKS), "4 grid units off");
    assert_eq!(buffs(&t, far), [], "6 grid units off");
}

/// Its energy gone before its turn: player 1 casts Suppress behind it (its order) and, in the next tick, Inspire,
/// which leaves it 25 and keeps the order; when it has come round, the point within its arc as the tick before the
/// drop left it (what its turn judges, `Sim::step_casts`: braking in the drop's tick, it may drift past the arc's edge
/// by a fraction of a degree), the order is dropped with an `OrderDropped`, with no screech and nothing more spent,
/// and it stands.
#[test]
fn the_order_is_dropped_when_its_energy_is_gone_before_its_turn() {
    let vehicle = Vec2::new(960.0, 640.0);
    let mut t = charged(30, 20, vehicle);
    let pm = id(1);
    let at = off(vehicle, 0.0, 180.0, 300.0);
    let c = t.sim().tick() + 1;
    t.at(c, P1, suppress_at(pm, at));
    t.run_until(c);
    let order = OrderKind::CastToward { ability: SUPPRESS, at };
    assert_eq!(orders(&t, pm), [order]);
    let inspired = cast_now(&mut t, pm, INSPIRE);
    assert_eq!(orders(&t, pm), [order], "kept");
    let left = energy(&t, pm);
    assert!(left < 100 * ONE, "{left}");
    let dropped = |t: &TestSim| {
        (t.events().iter())
            .filter(|(_, e)| *e == SimEvent::OrderDropped { unit: pm, order })
            .map(|(tick, _)| *tick)
            .collect::<Vec<_>>()
    };
    let mut judged = off_facing(&t, pm, at);
    while dropped(&t).is_empty() {
        assert!(t.sim().tick() < c + 800, "it comes round");
        judged = off_facing(&t, pm, at);
        t.step();
    }
    let tick = dropped(&t)[0];
    assert!(judged <= HALF_ARC, "dropped at its turn: {judged}");
    assert_eq!(screeches(&t), [], "no screech");
    assert_eq!(
        energy(&t, pm),
        left + (tick - inspired) as u32 * A_TICK,
        "nothing more spent"
    );
    assert_eq!(orders(&t, pm), [], "it stands");
}

/// The gate: a `CastToward` sent as an order without Shift is refused (only the cast gives it), and Shift-queued taken
/// (`queued`); a Suppress at a point that isn't finite is refused, cast or queued.
#[test]
fn the_gate_refuses_the_order_sent_alone_and_a_point_not_finite() {
    let t = charged(30, 20, Vec2::new(960.0, 640.0));
    let pm = id(1);
    let order = |at: Vec2, queue: bool| Command::Order {
        units: vec![pm],
        kind: OrderKind::CastToward { ability: SUPPRESS, at },
        queue,
    };
    let behind = Vec2::new(100.0, 640.0);
    assert_eq!(validate(&t, order(behind, false)), Err(Reject::LacksAbility), "alone");
    assert_eq!(validate(&t, order(behind, true)), Ok(()), "queued");
    let nan = Vec2::new(f32::NAN, 640.0);
    assert_eq!(
        validate(&t, order(nan, true)),
        Err(Reject::OffMap),
        "queued, not finite"
    );
    for at in [Vec2::new(f32::NAN, 640.0), Vec2::new(100.0, f32::INFINITY)] {
        assert_eq!(validate(&t, suppress_at(pm, at)), Err(Reject::OffMap), "{at}");
    }
    assert_eq!(
        validate(&t, suppress_at(pm, Vec2::new(-5000.0, 640.0))),
        Ok(()),
        "off the map: a direction"
    );
}
