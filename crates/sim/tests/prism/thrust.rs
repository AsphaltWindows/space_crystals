use super::*;

/// "R, click a point 10 GU away: it thrusts 3 GU toward it" (design change 0434's Verification), and as far for a point
/// 1 grid unit away ("always the full 3 grid units whatever the distance"): fired in its tick's orders phase, the burst
/// moves the Prism 12 su a tick for 16 ticks, the order ends in the tick after, and the Prism stays where the burst
/// left it, at rest, nothing of the burst in its velocity or momentum.
#[test]
fn a_thrust_moves_it_three_grid_units_toward_its_point_whatever_its_distance() {
    for far in [10.0, 1.0] {
        let mut t = started(field().spawn(PRISM, Some(P1), point(640.0, 640.0)));
        let prism = id(1);
        assert_eq!(charges(&t, prism), CHARGES);
        t.at(2, P1, thrust(&[prism], Vec2::new(640.0 + 64.0 * far, 640.0), false));
        t.run_until(2);
        assert_eq!(t.pos(1), Vec2::new(652.0, 640.0), "{far} GU: its first tick");
        assert_eq!(charges(&t, prism), CHARGES - 1, "spent as it starts");
        t.run_until(1 + THRUST_TICKS);
        assert_eq!(t.pos(1), Vec2::new(640.0 + THRUST_SU, 640.0), "{far} GU away");
        assert!(
            object(&t, prism).orders.as_ref().unwrap().current.is_some(),
            "its burst over"
        );
        t.run_until(2 + THRUST_TICKS);
        assert!(
            object(&t, prism).orders.as_ref().unwrap().is_idle(),
            "the order ends after its burst"
        );
        t.run(32);
        assert_eq!(t.pos(1), Vec2::new(640.0 + THRUST_SU, 640.0), "where the burst left it");
        let mover = t.mover(1);
        assert_eq!((mover.velocity, mover.momentum), (Vec2::ZERO, Vec2::ZERO));
    }
}

/// The drift after a thrust is the Prism's own: a Prism flying east whose Move a thrust north replaces drifts exactly
/// as one whose Move a Stop replaces, its velocity and momentum the same in every tick, and ends 3 grid units north of
/// it.
#[test]
fn the_drift_during_and_after_a_thrust_is_its_movement_s_own() {
    let run = |thrusts: bool| {
        let mut t = started(field().spawn(PRISM, Some(P1), point(640.0, 640.0)));
        t.order_at(
            2,
            P1,
            &[id(1)],
            OrderKind::Move(sc_sim::Target::Point(Vec2::new(1600.0, 640.0))),
            false,
        );
        t.run_until(40);
        assert!(t.mover(1).momentum.x > 0.5, "under way: {:?}", t.mover(1).momentum);
        let at = t.pos(1);
        let command = match thrusts {
            true => thrust(&[id(1)], Vec2::new(at.x, at.y - 640.0), false),
            false => Command::Order {
                units: vec![id(1)],
                kind: OrderKind::Stop,
                queue: false,
            },
        };
        t.at(41, P1, command);
        let mut seen = Vec::new();
        for _ in 0..(THRUST_TICKS + 30) {
            t.step();
            let mover = t.mover(1);
            seen.push((t.pos(1), mover.velocity, mover.momentum));
        }
        seen
    };
    let (thrusted, stopped) = (run(true), run(false));
    for (tick, (with, without)) in thrusted.iter().zip(&stopped).enumerate() {
        assert_eq!(
            (with.1, with.2),
            (without.1, without.2),
            "tick {}: its drift",
            41 + tick
        );
        let north = (tick as f32 + 1.0).min(THRUST_TICKS as f32) * 12.0;
        assert_eq!(without.0 - with.0, Vec2::new(0.0, north), "tick {}", 41 + tick);
    }
}

/// "Three thrusts in a row, then R greys out": each spends a charge, and with all three spent the gate refuses a
/// fourth ([`Reject::NoCharges`]), the charges never coming back. A unit without thrusts is refused one
/// ([`Reject::LacksAbility`]), and ignores one given with a Prism that has a charge.
#[test]
fn three_thrusts_spend_the_three_charges_and_the_gate_then_refuses_one() {
    let mut t = started(field().spawn(PRISM, Some(P1), point(640.0, 640.0)).spawn(
        ObjectKind::Guard,
        Some(P1),
        point(640.0, 1100.0),
    ));
    let (prism, guard) = (id(1), id(2));
    let east = Vec2::new(4000.0, 640.0);
    assert_eq!(gate(&t, thrust(&[guard], east, false)), Err(Reject::LacksAbility));
    assert_eq!(gate(&t, thrust(&[guard, prism], east, false)), Ok(()));
    for n in 0..CHARGES {
        let at = t.sim().tick() + 1;
        t.at(at, P1, thrust(&[guard, prism], east, false));
        t.run_until(at + THRUST_TICKS);
        assert_eq!(charges(&t, prism), CHARGES - 1 - n);
        assert_eq!(t.pos(1).x, 640.0 + THRUST_SU * (n + 1) as f32, "thrust {}", n + 1);
    }
    assert_eq!(t.pos(2), Vec2::new(640.0, 1100.0), "the Guard ignored them");
    assert_eq!(gate(&t, thrust(&[prism], east, false)), Err(Reject::NoCharges));
    assert_eq!(
        gate(&t, thrust(&[prism], east, true)),
        Err(Reject::NoCharges),
        "queued too"
    );
    assert_eq!(gate(&t, thrust(&[guard, prism], east, false)), Err(Reject::NoCharges));
    t.run(200);
    assert_eq!(charges(&t, prism), 0, "never coming back");
}

/// "With 3 charges, R + Shift-click three points: R greys at once, and a fourth Shift-click is refused"
/// (`factions/syndicate/units/prism.md > Placeholder stats`): each Thrust given or queued claims a charge, and with the
/// three claimed the gate refuses another, queued or not ([`Reject::ChargesClaimed`]), though two are still unspent.
/// The three run one after another: each starts in the tick after the burst before it ended, spends its charge then,
/// and goes toward its own point from where the one before left the Prism; the Move queued behind them starts as the
/// last ends.
#[test]
fn three_thrusts_queued_claim_the_three_charges_and_run_one_after_another() {
    let mut t = started(field().spawn(PRISM, Some(P1), point(640.0, 640.0)));
    let prism = id(1);
    t.at(2, P1, thrust(&[prism], Vec2::new(1280.0, 640.0), false));
    t.at(2, P1, thrust(&[prism], Vec2::new(832.0, 1280.0), true));
    t.at(2, P1, thrust(&[prism], Vec2::new(0.0, 832.0), true));
    t.at(2, P1, thrust(&[prism], Vec2::new(640.0, 0.0), true));
    let away = Vec2::new(900.0, 832.0);
    t.order_at(2, P1, &[prism], OrderKind::Move(sc_sim::Target::Point(away)), true);
    t.run_until(2);
    let queue = &object(&t, prism).orders.as_ref().unwrap().queue;
    assert_eq!(queue.len(), 3, "the fourth refused: {queue:?}");
    let legs = [
        Vec2::new(832.0, 640.0),
        Vec2::new(832.0, 832.0),
        Vec2::new(640.0, 832.0),
    ];
    for (n, leg) in legs.into_iter().enumerate() {
        let start = 2 + THRUST_TICKS * n as Tick;
        t.run_until(start);
        let left = CHARGES - 1 - n as u32;
        assert_eq!(charges(&t, prism), left, "thrust {} spent as it starts", n + 1);
        assert_eq!(unclaimed(&t, prism), 0, "thrust {}", n + 1);
        let refused = if left > 0 {
            Reject::ChargesClaimed
        } else {
            Reject::NoCharges
        };
        for queue in [false, true] {
            assert_eq!(gate(&t, thrust(&[prism], away, queue)), Err(refused), "R greyed");
        }
        t.run_until(start + THRUST_TICKS - 1);
        assert_eq!(t.pos(1), leg, "thrust {}", n + 1);
    }
    t.run_until(2 + 3 * THRUST_TICKS);
    let orders = object(&t, prism).orders.as_ref().unwrap();
    let current = orders.current.as_ref().expect("the Move");
    assert_eq!(
        (current.order.kind, current.since),
        (OrderKind::Move(sc_sim::Target::Point(away)), t.sim().tick())
    );
    assert!(orders.queue.is_empty());
    assert!(t.pos(1).distance(legs[2]) <= 1.0, "no fourth burst: {}", t.pos(1));
}

/// "Thrust, then press Stop at once: the Prism still travels the full 3 GU", and "press Stop after the first burst:
/// R is available again, with 2 charges left" (`factions/syndicate/units/prism.md > Placeholder stats`): the Stop
/// drops the Thrusts queued, and their claims with them, but not the burst under way. A new order without Shift
/// releases them too.
#[test]
fn a_stop_or_a_new_order_releases_the_claims_and_the_burst_runs_its_course() {
    let south = sc_sim::Target::Point(Vec2::new(640.0, 1400.0));
    for (order, what) in [(OrderKind::Stop, "Stop"), (OrderKind::Move(south), "a Move")] {
        let mut t = started(field().spawn(PRISM, Some(P1), point(640.0, 640.0)));
        let prism = id(1);
        t.at(2, P1, thrust(&[prism], Vec2::new(1280.0, 640.0), false));
        t.at(2, P1, thrust(&[prism], Vec2::new(832.0, 1280.0), true));
        t.at(2, P1, thrust(&[prism], Vec2::new(0.0, 832.0), true));
        t.order_at(3, P1, &[prism], order, false);
        t.run_until(3);
        assert_eq!((charges(&t, prism), unclaimed(&t, prism)), (2, 2), "{what}");
        assert_eq!(
            gate(&t, thrust(&[prism], Vec2::new(640.0, 0.0), true)),
            Ok(()),
            "{what}"
        );
        t.run_until(2 + THRUST_TICKS - 1);
        if order == OrderKind::Stop {
            assert_eq!(t.pos(1), Vec2::new(640.0 + THRUST_SU, 640.0), "the full 3 GU");
        }
        t.run_until(2 + 3 * THRUST_TICKS);
        assert_eq!(charges(&t, prism), 2, "{what}: no thrust after it");
    }
}

/// "Thrust again mid-burst: the second thrust starts when the first ends" (`factions/syndicate/units/prism.md >
/// Placeholder stats`): given without Shift, it replaces the first's order but not its burst, claims a charge, and
/// waits for the burst to end before it spends it, so that each carries the Prism its full 3 GU.
#[test]
fn a_thrust_given_mid_burst_starts_when_the_burst_ends() {
    let mut t = started(field().spawn(PRISM, Some(P1), point(640.0, 640.0)));
    let prism = id(1);
    t.at(2, P1, thrust(&[prism], Vec2::new(1280.0, 640.0), false));
    t.at(10, P1, thrust(&[prism], Vec2::new(832.0, 1280.0), false));
    t.run_until(10);
    assert_eq!((charges(&t, prism), unclaimed(&t, prism)), (2, 1), "claimed, unspent");
    t.run_until(2 + THRUST_TICKS - 1);
    assert_eq!(
        (t.pos(1), charges(&t, prism)),
        (Vec2::new(832.0, 640.0), 2),
        "the first's full 3 GU"
    );
    t.run_until(2 + THRUST_TICKS);
    assert_eq!(charges(&t, prism), 1, "the second starts as the first ends");
    t.run_until(2 + 2 * THRUST_TICKS - 1);
    assert_eq!(t.pos(1), Vec2::new(832.0, 832.0));
}

/// "Click R on the Prism itself: you get the refusal feedback, and the charge count is unchanged"
/// (`factions/syndicate/units/prism.md > Placeholder stats`): a Thrust at a point the Prism stands on, inside its
/// Silhouette (40 su square), is refused, queued or not ([`Reject::ThrustAtSelf`]), and neither spends nor claims a
/// charge. Placeholder (not in the design: a queued thrust at the point the unit stands on as it starts): one queued
/// at the point where the thrust before it leaves the Prism ends at once as it starts, its charge unspent, and the
/// Move behind it starts in that tick.
#[test]
fn a_thrust_at_its_own_position_is_refused_and_spends_no_charge() {
    let mut t = started(field().spawn(PRISM, Some(P1), point(640.0, 640.0)));
    let prism = id(1);
    for at in [Vec2::new(640.0, 640.0), Vec2::new(659.0, 621.0)] {
        for queue in [false, true] {
            assert_eq!(gate(&t, thrust(&[prism], at, queue)), Err(Reject::ThrustAtSelf), "{at}");
        }
        let now = t.sim().tick() + 1;
        t.at(now, P1, thrust(&[prism], at, false));
        t.run_until(now + 1);
    }
    assert_eq!(
        gate(&t, thrust(&[prism], Vec2::new(661.0, 640.0), false)),
        Ok(()),
        "off its Silhouette"
    );
    assert_eq!((charges(&t, prism), unclaimed(&t, prism)), (CHARGES, CHARGES));
    assert_eq!(t.pos(1), Vec2::new(640.0, 640.0));
    let now = t.sim().tick() + 1;
    t.at(now, P1, thrust(&[prism], Vec2::new(1280.0, 640.0), false));
    t.at(now, P1, thrust(&[prism], Vec2::new(832.0, 640.0), true));
    let away = sc_sim::Target::Point(Vec2::new(832.0, 1200.0));
    t.order_at(now, P1, &[prism], OrderKind::Move(away), true);
    t.run_until(now + THRUST_TICKS);
    let current = object(&t, prism)
        .orders
        .as_ref()
        .unwrap()
        .current
        .as_ref()
        .expect("the Move");
    assert_eq!(
        (current.order.kind, current.since),
        (OrderKind::Move(away), now + THRUST_TICKS)
    );
    assert_eq!(
        (charges(&t, prism), unclaimed(&t, prism)),
        (CHARGES - 1, CHARGES - 1),
        "its charge unspent"
    );
}
