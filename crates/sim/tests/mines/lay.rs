//! `factions/gdo/units/twister.md > Mines`: the stock, Buy Mine and Lay Mine (`OrderKind::LayMine`, `crate::stock`).

use super::*;

/// The Twister (1) starts with 3 mines. R 5 tiles east in tick 2: it drives there, stops, and 32 ticks after it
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
        assert!(t.sim().tick() < 600, "no mine by tick 600");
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
    let stood = &track[track.len() - 32..];
    assert!(
        stood.iter().all(|&pos| pos == at),
        "stopped for 32 ticks before tick {laid}"
    );
    assert_ne!(track[track.len() - 34], at, "it drove there");
    t.run(160);
    assert!(
        t.pos(1).distance(on) < t.pos(1).distance(at),
        "the queued Move went on: {}",
        t.pos(1)
    );
}

/// Three queued Lay Mines empty the stock, and a fourth is refused (`Reject::StockEmpty`); one queued past the stock
/// ends with no lay. Then F three times in one tick, from none: 25 Space Crystals each, paid at the presses, and the
/// mines come 160, 320 and 480 frames on (5, 10 and 15 s), one after another; a fourth press is refused
/// (`Reject::StockFull`).
#[test]
fn three_presses_from_none_buy_three_mines_one_after_another() {
    let mut t = field(TWISTER, |builder| builder);
    next(&mut t, P1, lay(&[1], from_home(128.0, 0.0), false));
    for dx in [256.0, 384.0, 512.0] {
        next(&mut t, P1, lay(&[1], from_home(dx, 0.0), true));
    }
    t.run(800);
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
    assert_eq!(gate(t.sim(), P1, buy(&[1])), Err(Reject::StockFull(MINE)));
    let mut arrived = Vec::new();
    for _ in 0..520 {
        let count = stock(t.sim(), 1).count;
        t.step();
        if stock(t.sim(), 1).count > count {
            arrived.push(t.sim().tick() - pressed);
        }
    }
    assert_eq!(
        arrived,
        [159, 319, 479],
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

/// Twisters 1, 2 and 3 in a line, north to south, 96 su apart, from [`HOME`].
fn three_in_a_line() -> TestSim {
    field(TWISTER, |builder| {
        (1..3).fold(builder, |builder, k| {
            builder.spawn(TWISTER, Some(P1), SpawnAt::Point(from_home(0.0, 96.0 * k as f32)))
        })
    })
}

/// Where `n`'s Lay Mine sends it: its current order's destination, else its first queued one's.
fn lay_destination(sim: &Sim, n: u32) -> Option<Vec2> {
    let orders = object(sim, n).orders.as_ref()?;
    let order = (orders.current.as_ref().map(|active| &active.order)).or(orders.queue.front())?;
    matches!(order.kind, OrderKind::LayMine(_)).then(|| order.destination())?
}

/// Runs until `count` mines are in the game, each one laid where one of `layers` stands as it comes; their centres.
fn laid_by(t: &mut TestSim, layers: &[u32], count: usize) -> Vec<Vec2> {
    let mut seen = mines(t.sim()).len();
    while mines(t.sim()).len() < count {
        assert!(t.sim().tick() < 2400, "{} mines by tick 2400", mines(t.sim()).len());
        t.step();
        let now = mines(t.sim());
        for &(_, _, at) in &now[seen..] {
            let stands = layers.iter().any(|&n| t.pos(n) == at);
            assert!(stands, "the mine at {at} is where a layer stands");
        }
        seen = now.len();
    }
    mines(t.sim()).into_iter().map(|(_, _, at)| at).collect()
}

/// Three Twisters in a line (1, 2, 3, 96 su apart) lay a mine each well ahead of them, east of the line's middle:
/// outside the box, so each is given its own point at the click, the click plus its offset, and the three mines lie in
/// a line with the same spacing, each by its Twister's point.
#[test]
fn a_line_clicked_ahead_lays_a_line_of_mines() {
    let mut t = three_in_a_line();
    let click = from_home(640.0, 96.0);
    next(&mut t, P1, lay(&[1, 2, 3], click, false));
    let spots: Vec<Option<Vec2>> = (1..=3).map(|n| lay_destination(t.sim(), n)).collect();
    let expected: Vec<Option<Vec2>> = (0..3).map(|k| Some(from_home(640.0, 96.0 * k as f32))).collect();
    assert_eq!(spots, expected, "stored at the click");
    let mut laid = laid_by(&mut t, &[1, 2, 3], 3);
    laid.sort_by(|a, b| a.y.total_cmp(&b.y));
    for (at, spot) in laid.iter().zip(&expected) {
        assert!(at.distance(spot.unwrap()) < 32.0, "{at} by its point {spot:?}");
    }
    for pair in laid.windows(2) {
        let step = pair[1] - pair[0];
        assert!(
            (step - Vec2::new(0.0, 96.0)).length() < 16.0,
            "the same spacing: {laid:?}"
        );
    }
    assert!((1..=3).all(|n| stock(t.sim(), n).count == 2));
}

/// The same line given Lay Mine on the middle Twister's point: inside the box, so all three converge on the click, as
/// the same group's Move there does. Each lays where it stops, which is where that Move leaves it: three mines round
/// the point, none on another.
#[test]
fn a_group_clicked_among_itself_lays_where_a_move_stops_it() {
    let click = from_home(0.0, 96.0);
    let mut moved = three_in_a_line();
    next(&mut moved, P1, move_to(&[1, 2, 3], click, false));
    moved.run(600);
    let stops: Vec<Vec2> = (1..=3).map(|n| moved.pos(n)).collect();

    let mut t = three_in_a_line();
    next(&mut t, P1, lay(&[1, 2, 3], click, false));
    let spots: Vec<Option<Vec2>> = (1..=3).map(|n| lay_destination(t.sim(), n)).collect();
    assert_eq!(spots, [Some(click); 3], "the clicked point itself");
    let laid = laid_by(&mut t, &[1, 2, 3], 3);
    for (n, stop) in (1..=3).zip(&stops) {
        assert!(
            t.pos(n).distance(*stop) < 1.0,
            "#{n} lays where the Move stops it: {laid:?}, {stops:?}"
        );
    }
    assert!(laid.contains(&click), "the one standing on the point lays there");
    for (i, a) in laid.iter().enumerate() {
        for b in &laid[i + 1..] {
            assert!(a.distance(*b) >= 32.0, "not stacked: {laid:?}");
        }
    }
}

/// Twister 3 lays its three mines where it stands first. Then the line's Lay Mine ahead of it: the gate leaves 3 out,
/// so it lays none and stays put, and 1 and 2 lay theirs.
#[test]
fn a_twister_with_no_mine_left_takes_no_part() {
    let mut t = three_in_a_line();
    let start = t.pos(3);
    next(&mut t, P1, lay(&[3], start, false));
    for _ in 0..2 {
        next(&mut t, P1, lay(&[3], start, true));
    }
    laid_by(&mut t, &[3], 3);
    assert_eq!(stock(t.sim(), 3).count, 0);
    t.step();
    next(&mut t, P1, lay(&[1, 2, 3], from_home(640.0, 96.0), false));
    assert_eq!(lay_destination(t.sim(), 3), None, "no Lay Mine for 3");
    laid_by(&mut t, &[1, 2], 5);
    t.run(80);
    assert_eq!(mines(t.sim()).len(), 5);
    assert_eq!(t.pos(3), start, "it stayed put");
    assert_eq!((stock(t.sim(), 1).count, stock(t.sim(), 2).count), (2, 2));
}

/// From none, F three times pays 75 Space Crystals; V gives 25 back, two purchases left; the Twister removed
/// mid-purchase refunds the other 50 (`systems/mechanics/spawned_objects.md > Stock and purchase`). V with nothing
/// bought is refused (`Reject::NothingQueued`).
#[test]
fn cancel_and_death_refund_the_queued_mines() {
    let mut t = field(TWISTER, |builder| builder);
    for dx in [128.0, 256.0, 384.0] {
        next(&mut t, P1, lay(&[1], from_home(dx, 0.0), true));
    }
    t.run(600);
    assert_eq!(stock(t.sim(), 1).count, 0);
    assert_eq!(gate(t.sim(), P1, cancel(&[1])), Err(Reject::NothingQueued));

    let before = crystals(t.sim());
    let pressed = t.sim().tick() + 1;
    for _ in 0..3 {
        t.at(pressed, P1, buy(&[1]));
    }
    t.step();
    assert_eq!(crystals(t.sim()), before - 75, "paid at the presses");
    next(&mut t, P1, cancel(&[1]));
    assert_eq!(crystals(t.sim()), before - 50, "25 back");
    let left = stock(t.sim(), 1);
    assert!(left.buying.is_some() && left.queued == 1, "two left: {left:?}");

    next(&mut t, P1, Command::Debug(DebugCommand::Remove { id: id(1) }));
    assert!(t.sim().object(id(1)).is_none());
    assert_eq!(crystals(t.sim()), before, "the other 50 back");
}
