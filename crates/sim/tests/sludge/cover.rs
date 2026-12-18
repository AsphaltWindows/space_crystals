//! The Cover's toggle (`factions/syndicate/units/shadebringer.md > Cover (toggle)`, `> Both at once`, `> Trail rules`,
//! `> Charges and recharging`): F lays smoke from the one tank by the same rules as R.

use super::*;

/// The Cover's toggle switched on or off (F).
fn cover(on: bool) -> Ability {
    Ability::Cover { on }
}

/// The smoke patches on the ground that unit `id` laid.
fn smoke_by(t: &TestSim, id: ObjectId) -> Vec<Patch> {
    laid_by(t, id)
        .into_iter()
        .filter(|p| p.kind == PatchKind::Smoke)
        .collect()
}

/// With both toggles on, a parked Shadebringer's full tank drains twice as fast, 10 s, and then both go off; each
/// toggle lays its own patch where it stands, smoke 64 su across, lasting 12 s.
#[test]
fn with_both_toggles_on_a_full_tank_lasts_10_s_and_then_both_go_off() {
    let mut t = started(field().spawn(SHADEBRINGER, Some(P1), point(320.0, 800.0)));
    run_until(&mut t, 1);
    let sb = id(1);
    t.at(2, P1, press(&[sb], sludge(true)));
    t.at(2, P1, press(&[sb], cover(true)));
    let spot = Vec2::new(320.0 - HALF_LENGTH, 800.0);
    for tick in 2..2 + FULL_USE / 2 {
        t.step();
        let tanks = object(&t, sb).tanks.expect("its tank");
        let empty = tick == 1 + FULL_USE / 2;
        assert_eq!(
            (tanks.used, tanks.sludge.on, tanks.smoke.on),
            ((tick - 1) * 2 * DRAIN, !empty, !empty),
            "tick {tick}"
        );
        let [smoke] = smoke_by(&t, sb)[..] else {
            panic!("tick {tick}: one smoke patch");
        };
        assert_eq!((smoke.centre, smoke.radius, smoke.until), (spot, 32.0, tick + 384));
    }
    assert_eq!(object(&t, sb).tanks.unwrap().used, CAPACITY);
    assert_eq!(gate(&t, P1, press(&[sb], cover(true))), Err(Reject::TankEmpty));
}

/// A moving Shadebringer with Cover on lays a wall behind it, then parked it keeps laying where it stands; switched
/// off, it lays no more.
#[test]
fn a_stationary_shadebringer_with_cover_on_lays_where_it_stands() {
    let mut t = started(field().spawn(SHADEBRINGER, Some(P1), point(320.0, 800.0)));
    run_until(&mut t, 1);
    let sb = id(1);
    t.at(2, P1, press(&[sb], cover(true)));
    t.at(2, P1, order(&[sb], move_to(900.0, 800.0)));
    // Parked: near its goal and at rest for 10 ticks (its move order stays on it once it arrives).
    let mut still = 0;
    while still < 10 {
        assert!(t.sim().tick() < 800, "parks at its goal");
        t.step();
        let o = object(&t, sb);
        still = if o.pos.x > 800.0 && o.pos == o.prev_pos {
            still + 1
        } else {
            0
        };
    }
    let wall = smoke_by(&t, sb);
    assert!(wall.len() >= 10, "a wall: {wall:?}");
    // Its rear edge, along the facing it parked with, and the last patch it laid on the way, which covers it.
    let rear = sc_sim::patches::trail_point(object(&t, sb));
    let last = object(&t, sb).tanks.unwrap().smoke.laid.expect("a patch laid");
    let count = wall.len();
    for _ in 0..60 {
        t.step();
        let here: Vec<Patch> = (smoke_by(&t, sb).into_iter()).filter(|p| p.centre == last).collect();
        let [patch] = here[..] else {
            panic!("tick {}: one patch where it stands, {here:?}", t.sim().tick());
        };
        assert!(
            patch.centre.distance(rear) <= patch.radius,
            "{patch:?} covers its rear edge {rear}"
        );
        assert_eq!(patch.until, t.sim().tick() + 384, "laid again each tick");
        assert_eq!(smoke_by(&t, sb).len(), count, "and no other");
    }
    assert!(object(&t, sb).tanks.unwrap().smoke.on);
}

/// Driven into the Tunnel Network with Cover on, a Shadebringer goes in with it off, and comes out with it off.
#[test]
fn entering_the_network_switches_cover_off() {
    let (mut t, sbs) = network(&[], 1);
    let sb = sbs[0];
    t.at(2, P1, press(&[sb], cover(true)));
    let came_in = drive_in(&mut t, sb);
    let tanks = t.sim().held_unit(sb).expect("held").object.tanks.expect("its tank");
    assert_eq!(
        (tanks.smoke.on, tanks.smoke.laid, tanks.sludge.on),
        (false, None, false)
    );
    assert_eq!(tanks.used, (came_in - 2) * DRAIN, "drained until it went in");
    assert!(smoke_by(&t, sb).len() >= 10, "its wall stays on the ground");
    run_until(&mut t, came_in + sc_sim::defs::TRANSIT_DELAY_TICKS);
    eject_out(&mut t);
    assert!(!object(&t, sb).tanks.unwrap().smoke.on);
}
