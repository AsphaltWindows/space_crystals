//! Staffing (`factions/cults/structures/gunworks.md > Research`, `core/tech_and_research.md > Research > Faction
//! Exceptions > Cults — research is staffed by Recruits`): Recruits go into the Gunworks and speed its research up.

use super::*;

/// `count` Plain Recruits of player 1's, ordered into the Gunworks in the next tick: the game and their ids, once they
/// are all inside (within 600 ticks).
fn staffed(count: usize) -> (TestSim, Vec<ObjectId>) {
    let mut t = started(base());
    let first = next_id(&t);
    let tick = t.sim().tick() + 1;
    for i in 0..count {
        t.spawn_unit_at(tick, RECRUIT, P1, Vec2::new(1150.0, 704.0 + 32.0 * i as f32));
    }
    run_checked(&mut t, tick);
    let recruits: Vec<ObjectId> = (0..count as u32).map(|i| id(first + i)).collect();
    t.at(tick + 1, P1, enter(&recruits, G1));
    run_checked(&mut t, tick + 1);
    while inside(&t, G1).len() < count {
        assert!(t.sim().tick() < tick + 600, "{} are in", inside(&t, G1).len());
        step_checked(&mut t);
    }
    (t, recruits)
}

/// Recruits ordered into an own Gunworks enter it, all of them, and staff it.
#[test]
fn recruits_ordered_into_an_own_gunworks_enter_it() {
    let (t, recruits) = staffed(3);
    let mut held = inside(&t, G1);
    held.sort();
    assert_eq!(held, recruits);
    assert_eq!(t.sim().staff(G1), 3);
    for r in &recruits {
        assert!(t.sim().object(*r).is_none(), "{r:?} is off the map");
    }
}

/// The ticks Gun Tuning Level 1 takes with `staff` Recruits inside, from the tick it is queued to the tick it
/// completes, both counted; paid at once.
fn time_with(staff: usize) -> Tick {
    let (mut t, _) = staffed(staff);
    let start = t.sim().tick() + 1;
    let before = t.sim().player(P1).expect("in the game").crystals;
    t.at(start, P1, research(&[G1], GT1));
    run_checked(&mut t, start);
    let after = t.sim().player(P1).expect("in the game").crystals;
    assert_eq!(after, before - GT1.def().cost, "paid as it is queued");
    while completed(&t).is_empty() {
        assert!(t.sim().tick() < start + GT1_FRAMES, "{staff} Recruits: not done");
        step_checked(&mut t);
    }
    let [(done, producer, tech)] = completed(&t)[..] else {
        panic!("{:?}", completed(&t));
    };
    assert_eq!((producer, tech), (G1, GT1));
    done - start + 1
}

/// With one Recruit inside Gun Tuning Level 1 takes 1920 frames, with two half of that and with three a third.
#[test]
fn gun_tuning_1_goes_faster_with_more_recruits_inside() {
    assert_eq!(time_with(1), GT1_FRAMES);
    assert_eq!(time_with(2), GT1_FRAMES / 2);
    assert_eq!(time_with(3), GT1_FRAMES / 3);
}

/// Research pauses when empty: with two Recruits inside it makes two frames a tick; Eject All stops it, it stays at
/// the frames it had while nobody is inside, and goes on from there once a Recruit is sent back in.
#[test]
fn gun_tuning_1_pauses_without_staff() {
    let (mut t, recruits) = staffed(2);
    let start = t.sim().tick() + 1;
    t.at(start, P1, research(&[G1], GT1));
    run_checked(&mut t, start + 50);
    assert_eq!(
        progress(&t, G1),
        2 * 51,
        "two frames a tick, the command's tick counting"
    );
    let now = t.sim().tick() + 1;
    t.at(now, P1, eject_all(&[G1]));
    run_checked(&mut t, now);
    while !inside(&t, G1).is_empty() {
        assert!(t.sim().tick() < now + 300, "they leave");
        step_checked(&mut t);
    }
    run_for(&mut t, 40);
    let paused = progress(&t, G1);
    run_for(&mut t, 60);
    assert_eq!(progress(&t, G1), paused, "no progress with nobody inside");
    assert_eq!(t.sim().staff(G1), 0);
    assert!(completed(&t).is_empty());
    let now = t.sim().tick() + 1;
    t.at(now, P1, enter(&recruits[..1], G1));
    run_checked(&mut t, now);
    while inside(&t, G1).is_empty() {
        assert!(t.sim().tick() < now + 300, "one goes back in");
        step_checked(&mut t);
    }
    run_for(&mut t, 10);
    assert!(progress(&t, G1) > paused, "it goes on where it stopped");
}
