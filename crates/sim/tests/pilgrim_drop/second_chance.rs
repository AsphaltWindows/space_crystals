//! Second Chance (`factions/cults/structures/scrap_hangar.md > Second Chance`; `factions/cults/units/pilgrim.md >
//! Carrying`, Destroyed): without it a Pilgrim destroyed with passengers aboard kills them all; with its owner's,
//! read as it is destroyed, its passengers survive. Destroyed in flight, they all bail out at once where it was and
//! fall as in its Drop; landed on its Airstrip or on its take-off run, they come out round it at once as its Unload
//! All puts them. Its Unit Control is freed, theirs kept.

use super::*;
use sc_sim::{DebugCommand, Tech};

/// Where the Pilgrim is sent in flight: over open ground south-west of the runway.
const OVER: Vec2 = Vec2::new(600.0, 1300.0);

/// Destroys the Pilgrim in the next tick; returns that tick and where it was.
fn destroy(t: &mut TestSim) -> (u32, Vec2) {
    let pos = object(t, PILGRIM).pos;
    let tick = t.sim().tick() + 1;
    t.debug_at(tick, DebugCommand::Remove { id: PILGRIM });
    t.run_until(tick);
    assert!(t.sim().object(PILGRIM).is_none(), "destroyed");
    (tick, pos)
}

/// The units that came out of the Pilgrim in this tick.
fn out(t: &TestSim) -> Vec<ObjectId> {
    (t.sim().events().iter())
        .filter_map(|e| match *e {
            SimEvent::Unloaded { unit, carrier } if carrier == PILGRIM => Some(unit),
            _ => None,
        })
        .collect()
}

/// Sends the loaded Pilgrim to [`OVER`] and steps until it is there, its take-off run over.
fn fly_over(t: &mut TestSim, at: Vec2) {
    command(t, order(&[PILGRIM], OrderKind::Move(Target::Point(at))));
    step_until(t, 2000, "it flies there", |t| {
        let o = object(t, PILGRIM);
        !o.holds_orders() && o.landing.is_none() && o.pos.distance(at) < 128.0
    });
}

#[test]
fn without_it_a_pilgrim_shot_down_kills_everyone_aboard() {
    let mut t = loaded(&map(None), 4);
    fly_over(&mut t, OVER);
    destroy(&mut t);
    assert!(out(&t).is_empty(), "no one comes out");
    for id in 4..8 {
        assert!(t.sim().object(ObjectId(id)).is_none(), "{id} died");
        assert!(
            t.sim()
                .events()
                .iter()
                .any(|e| matches!(*e, SimEvent::Died { id: died, .. } if died == ObjectId(id))),
            "{id}'s death told"
        );
    }
}

/// Researched after the take-off, it counts: read as the Pilgrim is destroyed.
#[test]
fn shot_down_in_flight_all_bail_out_at_once_where_it_was_and_fall_as_in_a_drop() {
    let mut t = loaded(&map(None), 16);
    let used = |t: &TestSim| t.sim().army_cap(P1).unwrap().used;
    fly_over(&mut t, OVER);
    let tick = t.sim().tick() + 1;
    t.grant_at(tick, P1, Tech::SecondChance);
    t.run_until(tick);
    let before = used(&t);
    let (_, from) = destroy(&mut t);
    let units = out(&t);
    assert_eq!(units.len(), 16, "all at once");
    assert_eq!(object(&t, units[0]).pos, from, "the first right below where it was");
    for &unit in &units {
        let o = object(&t, unit);
        assert!(sc_sim::paradrop::falling(o), "falls");
        assert_eq!(sc_sim::combat::object_domain(o), Domain::Air, "an air target");
        assert!(
            o.pos.distance(from) < 3.0 * 64.0,
            "below where it was: {} from {from}",
            o.pos
        );
    }
    assert_eq!(
        used(&t),
        before - 2,
        "the Pilgrim's Unit Control freed, the passengers' kept"
    );
    // Its orders held through the fall, carried out once it lands.
    let (unit, at) = (units[0], from);
    let to = at + Vec2::new(300.0, 0.0);
    command(&mut t, order(&[unit], OrderKind::Move(Target::Point(to))));
    let mut ticks = 0;
    while sc_sim::paradrop::falling(object(&t, unit)) {
        assert_eq!(object(&t, unit).pos, at, "it doesn't act while it falls");
        assert!(ticks < 96, "lands within its 96 frames");
        t.step();
        ticks += 1;
    }
    for &unit in &units {
        let o = object(&t, unit);
        assert!(
            !sc_sim::paradrop::falling(o) && sc_sim::combat::object_domain(o) == Domain::Ground,
            "landed"
        );
    }
    t.step();
    t.step();
    assert!(
        object(&t, unit).pos.distance(to) < at.distance(to),
        "it walks off once it lands"
    );
}

/// An enemy that shoots air units hits a passenger while it falls.
#[test]
fn an_enemy_anti_air_unit_hits_a_bailed_out_passenger_while_it_falls() {
    let mut t = loaded(&map(None), 2);
    fly_over(&mut t, OVER);
    let pos = object(&t, PILGRIM).pos + Vec2::new(0.0, 120.0);
    let tick = t.sim().tick() + 1;
    t.grant_at(tick, P1, Tech::SecondChance);
    t.debug_at(
        tick,
        DebugCommand::Spawn {
            kind: ObjectKind::Guard,
            owner: Some(P2),
            at: SpawnAt::Point(pos),
            orientation: Default::default(),
        },
    );
    t.run_until(tick);
    let guard = (t.sim().objects())
        .find(|o| o.kind == ObjectKind::Guard)
        .expect("the Guard")
        .id;
    destroy(&mut t);
    let unit = out(&t)[0];
    let hp = object(&t, unit).hp;
    let at = t.sim().tick() + 1;
    t.at(at, P2, order(&[guard], OrderKind::Attack(unit)));
    t.run_until(at);
    step_until(&mut t, 40, "the Guard hits it while it falls", |t| {
        let o = object(t, unit);
        assert!(sc_sim::paradrop::falling(o), "still falling");
        o.hp < hp
    });
}

/// Over ground they can't all land below (the blocked rows 10 to 12, y 640 to 832), each lands on the nearest spot
/// where it fits, off them.
#[test]
fn over_unwalkable_ground_they_land_on_the_nearest_spots_where_they_fit() {
    let mut t = loaded(&map(Some((10, 13))), 6);
    fly_over(&mut t, Vec2::new(380.0, 736.0));
    let tick = t.sim().tick() + 1;
    t.grant_at(tick, P1, Tech::SecondChance);
    t.run_until(tick);
    let (_, from) = destroy(&mut t);
    let units = out(&t);
    assert_eq!(units.len(), 6);
    assert!(
        (128.0..640.0).contains(&from.x) && (640.0..832.0).contains(&from.y),
        "destroyed over them: {from}"
    );
    for &unit in &units {
        let at = object(&t, unit).pos;
        assert!(!(640.0..832.0).contains(&at.y), "off them: {at}");
        assert!(at.distance(from) < 4.0 * 64.0, "near: {at} from {from}");
    }
}

/// Every passenger that comes out on the ground does so at once, standing (not falling), round the Pilgrim.
fn come_out_round(t: &TestSim, from: Vec2, count: usize) {
    let units = out(t);
    assert_eq!(units.len(), count, "all at once");
    for &unit in &units {
        let o = object(t, unit);
        assert!(!sc_sim::paradrop::falling(o), "no fall");
        assert_eq!(sc_sim::combat::object_domain(o), Domain::Ground);
        assert!(o.pos.distance(from) < 4.0 * 64.0, "round it: {} from {from}", o.pos);
    }
}

#[test]
fn destroyed_landed_on_its_airstrip_they_come_out_round_it() {
    let mut t = loaded(&map(None), 6);
    let tick = t.sim().tick() + 1;
    t.grant_at(tick, P1, Tech::SecondChance);
    t.run_until(tick);
    let (_, from) = destroy(&mut t);
    come_out_round(&t, from, 6);
}

#[test]
fn destroyed_on_its_take_off_run_they_come_out_round_it() {
    let mut t = loaded(&map(None), 6);
    let tick = t.sim().tick() + 1;
    t.grant_at(tick, P1, Tech::SecondChance);
    t.run_until(tick);
    command(&mut t, order(&[PILGRIM], OrderKind::Move(Target::Point(OVER))));
    for _ in 0..8 {
        t.step();
    }
    let o = object(&t, PILGRIM);
    assert!(o.holds_orders() && o.landing.is_none(), "on its take-off run");
    let (_, from) = destroy(&mut t);
    come_out_round(&t, from, 6);
}

/// A Disciple's illusions aboard bail out with it.
#[test]
fn a_disciple_s_illusions_aboard_bail_out_too() {
    let mut t = game_of(&map(None), &[ObjectKind::Disciple]);
    let disciple = ObjectId(4);
    command(&mut t, order(&[PILGRIM], OrderKind::Land(A1)));
    step_until(&mut t, 3000, "it docks", |t| sc_sim::landing::down(object(t, PILGRIM)));
    let cast = Command::Ability {
        units: vec![disciple],
        ability: Ability::Mirage,
    };
    command(&mut t, cast);
    let illusions: Vec<ObjectId> = (t.sim().events().iter())
        .find_map(|e| match e {
            SimEvent::Mirage { illusions, .. } => Some(illusions.clone()),
            _ => None,
        })
        .expect("the Mirage");
    let mut boarding = illusions.clone();
    boarding.push(disciple);
    command(&mut t, order(&boarding, OrderKind::Enter(PILGRIM)));
    step_until(&mut t, 900, "they board", |t| aboard(t) == boarding.len());
    fly_over(&mut t, OVER);
    let tick = t.sim().tick() + 1;
    t.grant_at(tick, P1, Tech::SecondChance);
    t.run_until(tick);
    destroy(&mut t);
    let units = out(&t);
    for illusion in illusions {
        assert!(units.contains(&illusion), "{illusion:?} bails out");
        assert!(sc_sim::paradrop::falling(object(&t, illusion)));
    }
}
