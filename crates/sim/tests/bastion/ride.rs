//! Its occupants (`factions/cults/units/bastion.md > Garrisoning`).

use sc_sim::{DebugCommand, HoldCommand, Target};

use super::*;

/// Where riders wait in a column west of the Bastion, in the order of the kinds.
fn column() -> [Vec2; 4] {
    [-150.0, -190.0, -230.0, -270.0].map(|dx| START + Vec2::new(dx, 0.0))
}

/// Player 1's `kinds` spawned at tick 1 at `at`, in order; ordered into the Bastion at tick 2. Their ids.
fn board(t: &mut TestSim, kinds: &[ObjectKind], at: &[Vec2]) -> Vec<ObjectId> {
    let first = next_id(t);
    for (&kind, &pos) in kinds.iter().zip(at) {
        t.spawn_unit_at(1, kind, P1, pos);
    }
    let units: Vec<ObjectId> = (0..kinds.len() as u32).map(|i| id(first + i)).collect();
    t.at(2, P1, enter(&units, B1));
    units
}

/// A scene with the Bastion holding `kinds`, already aboard, and the tick after it.
fn loaded(kinds: &[ObjectKind]) -> (TestSim, Vec<ObjectId>, Tick) {
    let mut t = base().start();
    let units = board(&mut t, kinds, &column());
    step_to(&mut t, 400, "aboard", |t| aboard(t, B1).len() == kinds.len());
    let now = t.sim().tick() + 1;
    (t, units, now)
}

/// Infantry board from every side, one from each of the four.
#[test]
fn infantry_board_it_from_any_side() {
    let mut t = base().start();
    t.without_auto_targeting();
    let at = [
        START + Vec2::new(200.0, 0.0),
        START + Vec2::new(-200.0, 0.0),
        START + Vec2::new(0.0, 200.0),
        START + Vec2::new(0.0, -200.0),
    ];
    let units = board(&mut t, &[MILITANT, RECRUIT, GUNNER, DISCIPLE], &at);
    step_to(&mut t, 400, "all four board", |t| aboard(t, B1).len() == 4);
    let mut inside = aboard(&t, B1);
    inside.sort();
    assert_eq!(inside, units);
    assert!(units.iter().all(|&unit| t.sim().object(unit).is_none()), "off the map");
}

/// They board while it drives: it is sent east, and the riders catch it up from behind and from its side. It gathers
/// speed from rest at 0.104 su a tick², and they walk at 4.5 su a tick: it has driven about 5 su as the second boards
/// (a measure, pinned with 2 su to spare).
#[test]
fn infantry_board_it_while_it_drives() {
    let mut t = base().start();
    t.without_auto_targeting();
    t.order_at(
        1,
        P1,
        &[B1],
        OrderKind::Move(Target::Point(START + Vec2::new(1200.0, 0.0))),
        false,
    );
    let at = [START + Vec2::new(-90.0, 90.0), START + Vec2::new(60.0, -100.0)];
    let _ = board(&mut t, &[MILITANT, MILITANT], &at);
    step_to(&mut t, 600, "both board", |t| aboard(t, B1).len() == 2);
    assert!(t.pos(1).x > START.x + 2.0, "it has been driving: {}", t.pos(1));
}

/// A P2 Recruit holding position at `offset` from `centre`, and P1's spotter 2 grid units beyond it, so that what the
/// occupants fire at is decided by their range, not by sight.
fn target(t: &mut TestSim, tick: Tick, centre: Vec2, offset: Vec2) -> ObjectId {
    let first = next_id(t);
    t.spawn_unit_at(tick, RECRUIT, P2, centre + offset);
    t.spawn_unit_at(tick, RECRUIT, P1, centre + offset + offset.normalize() * 2.0 * GU);
    t.order_at(tick + 1, P2, &[id(first)], OrderKind::Hold, false);
    t.order_at(tick + 1, P1, &[id(first + 1)], OrderKind::Hold, false);
    id(first)
}

/// Range is from the hull's centre to the target's edge, each kind its weapon and bonus
/// (`factions/cults/units/bastion.md > Garrisoning > Weapons inside`): a Recruit fires the Militant's weapon with half
/// the hull's width more, reaching 246 su; a Militant 310 su; a Gunner (Range 5) 438 su, 118 su (1.84 grid units)
/// beyond its 320 on foot. Each target is alone in its own game, so that who fires at it is its range's: 200 su off
/// the centre (all three), 260 (the Militant and the Gunner, to the east and straight out of the side alike), 330 (the
/// Gunner), 450 (none), and the Gunner's reach straight out of its side: 436 su, and not 440.
#[test]
fn its_occupants_fire_from_its_centre_each_with_its_own_weapon() {
    // The targets are round light infantry: their edge a radius off their centre.
    let radius = sc_sim::defs::LIGHT_INFANTRY_DIAMETER / 2.0;
    let east = |d: f32| Vec2::new(d + radius, 0.0);
    let north = |d: f32| Vec2::new(0.0, -(d + radius));
    let shooters = |offset: Vec2| {
        let (mut t, units, now) = loaded(&[RECRUIT, MILITANT, GUNNER, DISCIPLE]);
        let target = target(&mut t, now, START, offset);
        t.run_until(now + 150);
        let mut by: Vec<ObjectId> = hits_on(&t, target).iter().map(|&(_, a, _)| a).collect();
        by.sort();
        by.dedup();
        let named: Vec<ObjectKind> = units
            .iter()
            .filter(|u| by.contains(u))
            .map(|&u| t.sim().held_unit(u).expect("inside").object.kind)
            .collect();
        assert_eq!(aboard(&t, B1).len(), 4, "they fire from inside");
        named
    };
    assert_eq!(shooters(east(200.0)), [RECRUIT, MILITANT, GUNNER], "all three");
    assert_eq!(shooters(east(260.0)), [MILITANT, GUNNER], "past the Recruit's 246");
    assert_eq!(shooters(north(260.0)), [MILITANT, GUNNER], "out of the side alike");
    assert_eq!(shooters(east(330.0)), [GUNNER], "past the Militant's 310");
    assert_eq!(shooters(east(450.0)), [], "past the Gunner's 438");
    assert_eq!(shooters(north(436.0)), [GUNNER], "within 438 out of its side");
    assert_eq!(shooters(north(440.0)), [], "just beyond it");
}

/// They fire while it moves, from where it is each tick: sent east past a line of enemy Recruits 3 grid units off its
/// north edge, at least three riders shoot, in ticks the hull is moving, from more than one place.
#[test]
fn its_occupants_fire_while_it_moves() {
    let (mut t, units, now) = loaded(&[RECRUIT, MILITANT, MILITANT, GUNNER]);
    let first = next_id(&t);
    for i in 0..12 {
        let at = Vec2::new(START.x + 200.0 + 40.0 * i as f32, START.y - HALF_WID - 3.0 * GU - 12.0);
        t.spawn_unit_at(now, RECRUIT, P2, at);
        t.order_at(now + 1, P2, &[id(first + i)], OrderKind::Hold, false);
    }
    t.order_at(
        now + 1,
        P1,
        &[B1],
        OrderKind::Move(Target::Point(START + Vec2::new(1400.0, 0.0))),
        false,
    );
    let mut shots: Vec<(ObjectId, i32)> = Vec::new();
    while t.sim().tick() < now + 320 {
        t.step();
        let tick = t.sim().tick();
        let moving = (t.sim().object(B1).and_then(|o| o.mover.as_ref())).is_some_and(|m| m.momentum != Vec2::ZERO);
        let x = t.pos(1).x as i32;
        for (when, e) in t.events().iter() {
            if let SimEvent::Attacked { attacker, .. } = e
                && *when == tick
                && moving
                && units.contains(attacker)
            {
                shots.push((*attacker, x));
            }
        }
    }
    let shooters: std::collections::BTreeSet<ObjectId> = shots.iter().map(|s| s.0).collect();
    assert!(shooters.len() >= 3, "riders firing on the move: {shooters:?}");
    let places: std::collections::BTreeSet<i32> = shots.iter().map(|s| s.1).collect();
    assert!(places.len() >= 2, "from more than one place: {places:?}");
}

/// Enemies can't target an occupant, and its sight is the Bastion's: with only Recruits inside, whose own SightRange is
/// less, player 1 sees an enemy 5.5 grid units from the hull's centre.
#[test]
fn occupants_cant_be_targeted_and_see_with_its_sight() {
    let (mut t, units, now) = loaded(&[RECRUIT, RECRUIT]);
    let enemy = id(next_id(&t));
    t.spawn_unit_at(now, MILITANT, P2, START + Vec2::new(0.0, 5.5 * GU));
    t.run_until(now + 1);
    let attack = |target| Command::Order {
        units: vec![enemy],
        kind: OrderKind::Attack(target),
        queue: false,
    };
    for &unit in &units {
        assert!(validate(&t, P2, attack(unit)).is_err(), "{unit:?} can't be targeted");
    }
    let o = t.sim().object(enemy).expect("alive");
    assert!(
        t.sim().is_visible(P1, o),
        "seen at 5.5 grid units, with the Bastion's sight"
    );
}

/// Eject All brings all four out around it at once, alive, none on its hull; with no one inside it is refused.
#[test]
fn eject_all_brings_them_out_around_it() {
    let (mut t, units, now) = loaded(&[RECRUIT, MILITANT, GUNNER, DISCIPLE]);
    let eject = Command::Holding {
        objects: vec![B1],
        command: HoldCommand::EjectAll,
    };
    assert_eq!(validate(&t, P1, eject.clone()), Ok(()));
    t.at(now, P1, eject.clone());
    t.run_until(now);
    assert_eq!(aboard(&t, B1), []);
    let hull = t.pos(1);
    for &unit in &units {
        let o = t.sim().object(unit).expect("out, alive");
        let off = (o.pos - hull).abs();
        assert!(
            off.x > HALF_LEN || off.y > HALF_WID,
            "{unit:?} outside its hull: {}",
            o.pos
        );
        assert!(off.x < 250.0 && off.y < 250.0, "{unit:?} round it: {}", o.pos);
    }
    assert_eq!(validate(&t, P1, eject), Err(Reject::NothingInside));
}

/// Destroyed, everyone comes out alive on the area it occupied.
#[test]
fn destroyed_they_come_out_alive_where_it_stood() {
    let (mut t, units, now) = loaded(&[RECRUIT, MILITANT, GUNNER, DISCIPLE]);
    let hull = t.pos(1);
    t.debug_at(now, DebugCommand::Remove { id: B1 });
    t.run_until(now);
    for &unit in &units {
        let o = t.sim().object(unit).expect("alive, on the map");
        assert_eq!(o.hp, Some(45.0), "{unit:?}");
        let off = (o.pos - hull).abs();
        assert!(
            off.x <= HALF_LEN && off.y <= HALF_WID,
            "{unit:?} where it stood: {}",
            o.pos
        );
    }
}
