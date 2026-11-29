//! `factions/gdo/units/twister.md > Mines`: the stock, Buy Mine and Lay Mine (`OrderKind::LayMine`, `crate::stock`).

use super::*;

/// The Twister (1) starts with 3 mines. R 5 tiles east in tick 2: it drives there, stops, and 16 ticks after it
/// stopped a mine of player 1's (2) stands where it stands, by the point, and its stock holds 2; the Move queued
/// behind the Lay Mine then takes it on.
#[test]
fn the_twister_drives_to_the_point_stops_and_lays_a_mine() {
    let mut t = field(TWISTER, |builder| builder);
    assert_eq!(stock(t.sim(), 1).count, 3);
    let point = from_home(320.0, 0.0);
    next(&mut t, P1, lay(&[1], point, false));
    let on = from_home(320.0, 400.0);
    next(&mut t, P1, move_to(&[1], on, true));
    let mut track = Vec::new();
    while mines(t.sim()).is_empty() {
        assert!(t.sim().tick() < 300, "no mine by tick 300");
        track.push(t.pos(1));
        t.step();
    }
    let laid = t.sim().tick();
    let [(mine, owner, at)] = mines(t.sim())[..] else {
        panic!("one mine: {:?}", mines(t.sim()));
    };
    assert_eq!((mine, owner), (id(2), Some(P1)));
    assert_eq!(at, t.pos(1), "where the Twister stands");
    assert!(at.distance(point) < 32.0, "by the point: {at}");
    assert_eq!(stock(t.sim(), 1).count, 2);
    let stood = &track[track.len() - 16..];
    assert!(
        stood.iter().all(|&pos| pos == at),
        "stopped for 16 ticks before tick {laid}"
    );
    assert_ne!(track[track.len() - 18], at, "it drove there");
    t.run(80);
    assert!(
        t.pos(1).distance(on) < t.pos(1).distance(at),
        "the queued Move went on: {}",
        t.pos(1)
    );
}

/// Three queued Lay Mines empty the stock, and a fourth is refused (`Reject::StockEmpty`); one queued past the stock
/// ends with no lay. Then F three times in one tick, from none: 25 Space Crystals each, paid at the presses, and the
/// mines come 80, 160 and 240 frames on (5, 10 and 15 s), one after another; a fourth press is refused
/// (`Reject::StockFull`).
#[test]
fn three_presses_from_none_buy_three_mines_one_after_another() {
    let mut t = field(TWISTER, |builder| builder);
    next(&mut t, P1, lay(&[1], from_home(128.0, 0.0), false));
    for dx in [256.0, 384.0, 512.0] {
        next(&mut t, P1, lay(&[1], from_home(dx, 0.0), true));
    }
    t.run(400);
    assert_eq!(mines(t.sim()).len(), 3, "the fourth had no mine left");
    assert_eq!(stock(t.sim(), 1).count, 0);
    assert_eq!(gate(t.sim(), P1, lay(&[1], HOME, false)), Err(Reject::StockEmpty));

    let before = crystals(t.sim());
    let pressed = t.sim().tick() + 1;
    for _ in 0..3 {
        t.at(pressed, P1, buy(&[1]));
    }
    t.step();
    assert_eq!(crystals(t.sim()), before - 75, "paid at the presses");
    assert_eq!(gate(t.sim(), P1, buy(&[1])), Err(Reject::StockFull));
    let mut arrived = Vec::new();
    for _ in 0..260 {
        let count = stock(t.sim(), 1).count;
        t.step();
        if stock(t.sim(), 1).count > count {
            arrived.push(t.sim().tick() - pressed);
        }
    }
    assert_eq!(
        arrived,
        [79, 159, 239],
        "5, 10 and 15 s, counting the press's own frame"
    );
    assert_eq!(stock(t.sim(), 1).count, 3);
}

/// A unit without a stock of mines can't lay one (`Reject::LacksAbility`), a Drone Operator's stock of drones
/// included.
#[test]
fn only_a_unit_carrying_mines_lays_one() {
    let mut t = field(ObjectKind::Peacekeeper, |builder| {
        builder.spawn(
            ObjectKind::DroneOperator,
            Some(P1),
            SpawnAt::Point(from_home(64.0, 0.0)),
        )
    });
    assert_eq!(gate(t.sim(), P1, lay(&[1, 2], HOME, false)), Err(Reject::LacksAbility));
    t.step();
}
