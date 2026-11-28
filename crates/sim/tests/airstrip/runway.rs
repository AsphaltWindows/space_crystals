//! The runway's occupancy (`systems/mechanics/aircraft_landing.md > Runway`, `factions/cults/structures/airstrip.md`):
//! "While a Pilgrim is on the runway, production carries on but a finished aircraft **waits at 100%** until the runway
//! is free (as a blocked exit)".

use super::*;

const PILGRIM: ObjectKind = ObjectKind::Pilgrim;

#[test]
fn while_a_pilgrim_is_landed_on_the_runway_a_finished_sparrow_waits_inside() {
    let (mut t, recruits) = filled(1);
    let pilgrim = id(next_id(&t));
    let tick = t.sim().tick() + 1;
    t.spawn_unit_at(tick, PILGRIM, P1, Vec2::new(1400.0, 300.0));
    let land = Command::Order {
        units: vec![pilgrim],
        kind: OrderKind::Land(A1),
        queue: false,
    };
    t.at(tick + 1, P1, land);
    run_checked(&mut t, tick + 1);
    while !t.sim().object(pilgrim).is_some_and(sc_sim::landing::down) {
        assert!(t.sim().tick() < tick + 3000, "it lands");
        step_checked(&mut t);
    }
    let start = t.sim().tick() + 1;
    t.at(start, P1, train(&[A1], RecruitKind::Plain));
    run_checked(&mut t, start + FRAMES + 60);
    assert!(produced(&t).is_empty(), "the finished Sparrow waits");
    assert_eq!(inside(&t, A1), recruits, "inside, at 100%");
    let away = start + FRAMES + 61;
    let mv = Command::Order {
        units: vec![pilgrim],
        kind: OrderKind::Move(Target::Point(Vec2::new(300.0, 300.0))),
        queue: false,
    };
    t.at(away, P1, mv);
    run_checked(&mut t, away + 1);
    let out: Vec<ObjectId> = produced(&t).iter().map(|&(_, _, unit)| unit).collect();
    assert_eq!(out, recruits, "it takes off once the Pilgrim has left the runway");
}
