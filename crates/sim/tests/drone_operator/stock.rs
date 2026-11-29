//! `factions/gdo/units/drone_operator.md > Drone Stock` (`crate::stock`): the starting stock, the replacement purchase,
//! and when Build Drone may start.

use super::*;

/// F's whole cycle for operator 1: refused with its stock full (`Reject::StockFull`); after R, refused while the drone
/// is out (`Reject::DroneOut`); once the drone has ended, accepted, paid at the press (50 Space Crystals, the
/// operator's orders kept), and refused again while the purchase runs (`Reject::PurchaseUnderWay`), R finding nothing
/// to launch (`Reject::StockEmpty`). The drone is in stock 160 frames after the press (`SimEvent::StockBought`), the
/// press's own frame the first, and the stock is full again: it never passes 1.
#[test]
fn build_drone_waits_for_the_drone_to_end() {
    let mut t = field(|builder| builder);
    assert_eq!(
        stock(t.sim(), 1),
        Stock {
            count: 1,
            buying: None,
            queued: 0
        }
    );
    assert_eq!(gate(t.sim(), P1, buy(&[1])), Err(Reject::StockFull(DRONE)));
    next(&mut t, P1, launch(&[1]));
    assert_eq!(launches(&t), [(2, id(1), id(2))]);
    assert_eq!(
        stock(t.sim(), 1),
        Stock {
            count: 0,
            buying: None,
            queued: 0
        }
    );
    assert_eq!(gate(t.sim(), P1, buy(&[1])), Err(Reject::DroneOut));

    next(&mut t, P1, Command::Debug(DebugCommand::Remove { id: id(2) }));
    assert_eq!(object(t.sim(), 1).drone, None, "the drone has ended");
    assert_eq!(gate(t.sim(), P1, buy(&[1])), Ok(()));
    next(&mut t, P1, move_to(&[1], from_home(0.0, 400.0)));
    next(&mut t, P1, buy(&[1]));
    let pressed = t.sim().tick();
    assert_eq!(crystals(t.sim()), 1000 - DRONE_PRICE);
    let operator = object(t.sim(), 1);
    assert!(operator.stock.is_some_and(|s| s.count == 0 && s.buying.is_some()));
    let walking = (operator.orders.as_ref())
        .and_then(|o| o.current.as_ref())
        .map(|o| o.order.kind);
    assert!(
        matches!(walking, Some(OrderKind::Move(_))),
        "its orders kept: {walking:?}"
    );
    assert_eq!(gate(t.sim(), P1, buy(&[1])), Err(Reject::PurchaseUnderWay));
    assert_eq!(gate(t.sim(), P1, launch(&[1])), Err(Reject::StockEmpty));

    t.run_until(pressed + DRONE_FRAMES - 2);
    assert_eq!(stock(t.sim(), 1).count, 0, "a frame to go");
    t.step();
    let bought: Vec<Tick> = (t.events().iter())
        .filter(|(_, e)| matches!(e, SimEvent::StockBought { unit } if *unit == id(1)))
        .map(|(tick, _)| *tick)
        .collect();
    assert_eq!(bought, [pressed + DRONE_FRAMES - 1]);
    assert_eq!(
        stock(t.sim(), 1),
        Stock {
            count: 1,
            buying: None,
            queued: 0
        }
    );
    assert_eq!(crystals(t.sim()), 1000 - DRONE_PRICE, "paid once");
    assert_eq!(
        gate(t.sim(), P1, buy(&[1])),
        Err(Reject::StockFull(DRONE)),
        "never past 1"
    );
    assert_eq!(gate(t.sim(), P1, launch(&[1])), Ok(()));
}

/// F's price through the bank's checked spend: refused without the 50 Space Crystals
/// (`Reject::InsufficientCrystals`); two operators given F together with 70 pay in id order as long as the bank
/// covers one, so only the first buys.
#[test]
fn build_drone_is_paid_while_the_bank_allows() {
    let mut t = field(|builder| builder.spawn(OPERATOR, Some(P1), SpawnAt::Point(from_home(64.0, 0.0))));
    next(&mut t, P1, launch(&[1, 2]));
    assert_eq!(launches(&t), [(2, id(1), id(3)), (2, id(2), id(4))], "one drone each");
    next(&mut t, P1, Command::Debug(DebugCommand::Remove { id: id(3) }));
    next(&mut t, P1, Command::Debug(DebugCommand::Remove { id: id(4) }));
    bank(&mut t, 5, 40, 0);
    t.run_until(5);
    assert_eq!(gate(t.sim(), P1, buy(&[1, 2])), Err(Reject::InsufficientCrystals));
    bank(&mut t, 6, 70, 0);
    t.run_until(6);
    next(&mut t, P1, buy(&[1, 2]));
    assert_eq!(crystals(t.sim()), 70 - DRONE_PRICE);
    assert!(stock(t.sim(), 1).buying.is_some());
    assert_eq!(
        stock(t.sim(), 2),
        Stock {
            count: 0,
            buying: None,
            queued: 0
        },
        "the bank couldn't pay"
    );
}

/// Build Drone cancelled (V) mid-build: refunded, the stock as it was; built again, the operator removed mid-build:
/// refunded again (`systems/mechanics/spawned_objects.md > Stock and purchase`).
#[test]
fn a_build_drone_cancelled_or_lost_with_its_operator_is_refunded() {
    let mut t = field(|builder| builder);
    next(&mut t, P1, launch(&[1]));
    next(&mut t, P1, Command::Debug(DebugCommand::Remove { id: id(2) }));
    assert_eq!(gate(t.sim(), P1, cancel(&[1])), Err(Reject::NothingQueued));
    next(&mut t, P1, buy(&[1]));
    assert_eq!(crystals(t.sim()), 1000 - DRONE_PRICE);
    t.run(20);
    next(&mut t, P1, cancel(&[1]));
    assert_eq!(crystals(t.sim()), 1000, "refunded");
    assert_eq!(
        stock(t.sim(), 1),
        Stock {
            count: 0,
            buying: None,
            queued: 0
        }
    );
    t.run(2 * DRONE_FRAMES);
    assert_eq!(stock(t.sim(), 1).count, 0, "never built");

    next(&mut t, P1, buy(&[1]));
    assert_eq!(crystals(t.sim()), 1000 - DRONE_PRICE);
    t.run(20);
    next(&mut t, P1, Command::Debug(DebugCommand::Remove { id: id(1) }));
    assert!(t.sim().object(id(1)).is_none());
    assert_eq!(crystals(t.sim()), 1000, "refunded with its operator gone");
}
