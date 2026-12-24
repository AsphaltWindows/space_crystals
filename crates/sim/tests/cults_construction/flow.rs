//! A group builds a building from outside (`factions/cults/economy.md > Build Command`, `> Cults Building Mechanics`,
//! `> BaseConstructionTime Scaling`).

use super::*;

/// Four Recruits build a Storage, paid once as the order is given. One off each of its sides ([`four_round`]), they get
/// there within 3 ticks of each other: its site starts as the first gets within reach of its footprint, at 10% of its
/// MaxHP, three of them at work and the fourth 2 ticks later, gains a frame a tick for each, and is complete about 160
/// ticks later (640 frames over 4). They stand round it, each on its own spot, never on it, and are idle and on the map
/// once it is complete. Coming from one side, they get there one after the other, and the site gains a frame a tick
/// for each that has.
#[test]
fn four_recruits_build_a_storage_in_about_160_frames_paid_once() {
    let mut t = four_round();
    let group = recruits(4);
    t.at(2, P1, build(&group, STORAGE, SITE, false));
    step(&mut t);
    step(&mut t);
    assert_eq!(crystals(&t), BANK - STORAGE_PRICE, "paid as the order is given");
    let ghosts = t.sim().pending_builds(P1);
    assert_eq!(ghosts.len(), 1, "one ghost for the group: {ghosts:?}");
    assert_eq!((ghosts[0].worker, ghosts[0].site.origin), (id(2), SITE));

    let start = run_to(&mut t, WALK, "the site starts", |t| !sites(t).is_empty());
    let site = sites(&t)[0];
    assert_eq!(object(&t, site).owner, Some(P1));
    assert_eq!(object(&t, site).hp, Some(25.0), "10% of 250");
    assert_eq!(started(&t).len(), 1);
    assert!(
        t.sim().pending_builds(P1).is_empty(),
        "the ghost goes as the site starts"
    );
    for &n in &group {
        assert_eq!(current(&t, n), Some(OrderKind::Assist(site)), "#{n}");
        assert!(spot(&t, n).is_some(), "#{n} has its spot");
    }
    let spots: Vec<Vec2> = group.iter().map(|&n| spot(&t, n).unwrap()).collect();
    for (i, a) in spots.iter().enumerate() {
        for b in &spots[i + 1..] {
            let apart = (*a - *b).abs().max_element();
            assert!(
                apart >= sc_sim::defs::LIGHT_INFANTRY_DIAMETER,
                "each its own spot: {spots:?}"
            );
        }
    }

    // Their walks' ends ([`four_round`]): #2's first, and the site starts in the next tick, as #4's and #5's end; #3's
    // 2 ticks after the start. From then, four frames a tick.
    assert_eq!(builders(&t, site), [id(2), id(4), id(5)], "within reach as it starts");
    let all = run_to(&mut t, 2, "all four within reach", |t| builders(t, site).len() == 4);
    assert_eq!(all, start + 2, "#3, turned about, 2 ticks after the start");
    let left = STORAGE_FRAMES - frames(&t, site);
    let done = run_to(&mut t, 200 * 2, "the Storage is complete", |t| !built(t).is_empty());
    assert_eq!(built(&t), [(done, site)]);
    assert_eq!(done - all, left.div_ceil(4), "four frames a tick");

    let storage = object(&t, site);
    assert!(!storage.is_site() && storage.is_operational());
    assert_eq!(storage.hp, Some(250.0));
    assert_eq!(crystals(&t), BANK - STORAGE_PRICE, "paid once");
    step(&mut t);
    for &n in &group {
        assert!(idle(&t, n), "#{n} is free for new orders");
    }
}

/// [`cults`] with `count` Recruits of player 1's, ids 2 on, in a file west of [`SITE`] on the row of its middle, the
/// first at x = 1100 and each next one 32 su further west; player 1's bank is [`BANK`] from tick 1.
fn file(count: u32) -> TestSim {
    let mut scenario = cults();
    for i in 0..count {
        let at = Vec2::new(1100.0 - 32.0 * i as f32, 960.0);
        scenario = scenario.spawn(RECRUIT, Some(P1), SpawnAt::Point(at));
    }
    let mut t = scenario.start();
    t.debug_at(1, crystals_of(P1, BANK));
    t
}

/// `factions/cults/economy.md > Cults Building Mechanics > Group construction rules`
#[test]
fn five_recruits_from_one_side_the_first_builds_at_once_and_the_others_spread_along_the_wall() {
    let mut t = file(5);
    let group = recruits(5);
    t.at(2, P1, build(&group, STORAGE, SITE, false));
    run(&mut t, 2);
    // The builders' wall on the west: x = 1280 less a radius and the standoff, 4 su; the middle of the side, y = 960,
    // and then 36 su apart, the first of the search's steps clear of the room each keeps.
    let spots: Vec<Vec2> = group.iter().map(|&n| spot(&t, n).expect("a spot")).collect();
    let x = 1280.0 - sc_sim::defs::LIGHT_INFANTRY_DIAMETER / 2.0 - 4.0;
    let wall = [960.0, 924.0, 996.0, 888.0, 1032.0].map(|y| Vec2::new(x, y));
    assert_eq!(spots, wall, "the nearest free part each, north first");

    let start = run_to(&mut t, WALK, "the site starts", |t| !sites(t).is_empty());
    let site = sites(&t)[0];
    assert_eq!(started(&t), [(start, (site, id(2)))], "as the first gets there");
    step(&mut t);
    assert_eq!(
        (frames(&t, site), builders(&t, site)),
        (1, vec![id(2)]),
        "the first builds at once"
    );
    assert!(group[1..].iter().all(|&n| moving(&t, n)), "while the others walk");
    let mut at_work = 1;
    while at_work < 5 {
        step(&mut t);
        let now = builders(&t, site).len();
        assert!(now >= at_work, "each adds its frame as it arrives, and keeps building");
        at_work = now;
        assert!(t.sim().tick() < start + WALK, "all five at work");
    }
    for &n in &group {
        let o = object(&t, id(n));
        assert!(o.pos.x < 1280.0, "#{n} builds from the west side: {}", o.pos);
    }
}

/// With two builders the progress rate doubles while both work (`> Group construction rules`): two Recruits on a
/// Storage, one off each side, build it two frames a tick while both are
/// at work, and one frame a tick once one of them is pulled off.
#[test]
fn two_builders_double_the_rate_while_both_work() {
    let mut t = four_round();
    t.at(2, P1, build(&[2, 3], STORAGE, SITE, false));
    run_to(&mut t, WALK, "the site starts", |t| !sites(t).is_empty());
    let site = sites(&t)[0];
    run_to(&mut t, WALK, "both at work", |t| builders(t, site).len() == 2);
    let both = frames(&t, site);
    run(&mut t, 10);
    assert_eq!(frames(&t, site) - both, 20, "two frames a tick with two");
    let now = t.sim().tick() + 1;
    t.at(now, P1, move_to(&[3], Vec2::new(1800.0, 960.0)));
    step(&mut t);
    let one = frames(&t, site);
    run(&mut t, 10);
    assert_eq!(frames(&t, site) - one, 10, "one frame a tick with one");
}

#[test]
fn a_single_recruit_builds_alone() {
    let mut t = world(1);
    t.at(2, P1, build(&[2], STORAGE, SITE, false));
    run_to(&mut t, WALK, "the site starts", |t| !sites(t).is_empty());
    let site = sites(&t)[0];
    let there = run_to(&mut t, WALK, "within reach", |t| builders(t, site).len() == 1);
    let from = frames(&t, site);
    let done = run_to(&mut t, 400 * 2, "complete", |t| !built(t).is_empty());
    assert_eq!(done - there, STORAGE_FRAMES - from);
    assert!(idle(&t, 2));
}

/// Shift with two buildings: the group builds one, then the other, each paid as it is given:
/// the group's second Build waits in its queue until the first building is complete, and then
/// the second site starts.
#[test]
fn a_shift_chain_of_two_is_built_one_after_the_other() {
    let mut t = world(4);
    let group = recruits(4);
    t.at(2, P1, build(&group, STORAGE, SITE, false));
    t.at(3, P1, build(&group, STORAGE, SITE_2, true));
    run(&mut t, 3);
    assert_eq!(crystals(&t), BANK - 2 * STORAGE_PRICE, "each paid as it is given");
    assert_eq!(t.sim().pending_builds(P1).len(), 2, "a ghost for each");
    let first = run_to(&mut t, 600 * 2, "the first is complete", |t| built(t).len() == 1);
    assert_eq!(building_at(&t, SITE), Some(built(&t)[0].1));
    assert_eq!(building_at(&t, SITE_2), None, "the second waits for the first");
    assert_eq!(t.sim().pending_builds(P1).len(), 1);
    let second = run_to(&mut t, WALK, "the second starts", |t| started(t).len() == 2);
    assert!(second > first);
    run_to(&mut t, 600 * 2, "the second is complete", |t| built(t).len() == 2);
    assert_eq!(building_at(&t, SITE_2), Some(built(&t)[1].1));
    assert_eq!(crystals(&t), BANK - 2 * STORAGE_PRICE, "paid once each");
    step(&mut t);
    for &n in &group {
        assert!(idle(&t, n), "#{n}");
    }
}

#[test]
fn builders_pulled_off_slow_or_stall_the_site_and_assist_brings_them_back() {
    let mut t = four_round();
    let group = recruits(4);
    t.at(2, P1, build(&group, STORAGE, SITE, false));
    run_to(&mut t, WALK, "the site starts", |t| !sites(t).is_empty());
    let site = sites(&t)[0];
    run_to(&mut t, WALK, "all four stand within reach", |t| {
        builders(t, site).len() == 4 && group.iter().all(|&n| !moving(t, n))
    });
    let now = t.sim().tick() + 1;
    t.at(now, P1, move_to(&[2], Vec2::new(900.0, 700.0)));
    step(&mut t);
    let before = frames(&t, site);
    run(&mut t, 10);
    assert_eq!(builders(&t, site).len(), 3);
    assert_eq!(frames(&t, site), before + 30, "three frames a tick");

    let now = t.sim().tick() + 1;
    t.at(now, P1, move_to(&group[1..], Vec2::new(900.0, 1300.0)));
    step(&mut t);
    let (stalled, hp) = (frames(&t, site), object(&t, site).hp);
    assert!(
        stalled < STORAGE_FRAMES && hp.is_some_and(|hp| hp > 25.0),
        "{stalled} frames, {hp:?} HP"
    );
    run(&mut t, 200);
    assert!(builders(&t, site).is_empty());
    assert_eq!(
        (frames(&t, site), object(&t, site).hp),
        (stalled, hp),
        "stalled, its progress and HP kept"
    );
    assert!(object(&t, site).is_site());

    let now = t.sim().tick() + 1;
    t.at(now, P1, assist(&group, site));
    run_to(&mut t, WALK, "they build on", |t| !builders(t, site).is_empty());
    run_to(&mut t, WALK, "complete", |t| !built(t).is_empty());
    assert_eq!(crystals(&t), BANK - STORAGE_PRICE, "an Assist costs nothing");
}

/// The right-click (`orders::resolution`): a Recruit's default order on its owner's site built from outside is an
/// Assist of it, and not on a finished building.
#[test]
fn the_right_click_on_an_own_site_is_an_assist() {
    let mut t = world(2);
    t.at(2, P1, build(&[2], STORAGE, SITE, false));
    run_to(&mut t, WALK, "the site starts", |t| !sites(t).is_empty());
    let site = sites(&t)[0];
    let on = |t: &TestSim, n: u32, target: ObjectId| t.sim().default_order(id(n), sc_sim::Target::Object(target));
    assert_eq!(on(&t, 3, site), Some(OrderKind::Assist(site)));
    assert_ne!(on(&t, 3, S1), Some(OrderKind::Assist(S1)), "a finished building");
    let now = t.sim().tick() + 1;
    t.at(now, P1, assist(&[3], site));
    run_to(&mut t, WALK, "it builds too", |t| builders(t, site).len() == 2);
}
