//! The refunds of a group's Build (`factions/cults/economy.md > Build Command`, `> Cancel Construction`,
//! `factions/cults/economy.md > Cults Building Mechanics > Group construction refunds`): paid once as it is
//! given, it comes back once, as the last Recruit holding it drops it before its site starts, and never after the
//! start; X on the site refunds 75% of it. A failed order is refunded once in full
//! (`factions/cults/economy.md > Cults Building Mechanics > Group construction rules`): those that fail on arrival
//! are `footprint`'s.

use super::*;

/// `factions/cults/economy.md > Cults Building Mechanics > Group construction refunds`
#[test]
fn two_of_three_reordered_give_nothing_back_and_the_third_the_full_price() {
    let mut t = world(3);
    let group = recruits(3);
    t.at(2, P1, build(&group, STORAGE, SITE, false));
    t.at(8, P1, move_to(&group[..2], Vec2::new(900.0, 700.0)));
    run(&mut t, 10);
    assert_eq!(
        crystals(&t),
        BANK - STORAGE_PRICE,
        "no refund: the third still holds it"
    );
    assert_eq!((refunds(&t), t.sim().pending_builds(P1).len()), (vec![], 1));
    t.at(12, P1, move_to(&group[2..], Vec2::new(900.0, 1300.0)));
    run(&mut t, 2);
    assert_eq!(crystals(&t), BANK, "the full price");
    assert_eq!(
        refunds(&t),
        [(12, (id(4), STORAGE_PRICE))],
        "once, as the last drops it"
    );
    assert!(t.sim().pending_builds(P1).is_empty());
    run(&mut t, WALK);
    assert!(sites(&t).is_empty());
}

/// `factions/cults/economy.md > Cults Building Mechanics > Group construction refunds`
#[test]
fn the_group_killed_before_the_start_is_refunded_once() {
    let mut t = world(4);
    let group = recruits(4);
    t.at(2, P1, build(&group, STORAGE, SITE, false));
    for (i, &n) in group.iter().enumerate() {
        t.debug_at(8 + i as Tick, DebugCommand::Remove { id: id(n) });
    }
    run(&mut t, 7);
    assert_eq!(crystals(&t), BANK - STORAGE_PRICE);
    run(&mut t, 4);
    assert_eq!(crystals(&t), BANK);
    assert_eq!(refunds(&t).len(), 1);
    assert!(t.sim().pending_builds(P1).is_empty());
}

/// `factions/cults/economy.md > Build Command`
#[test]
fn after_the_start_nothing_comes_back() {
    let mut t = world(4);
    let group = recruits(4);
    t.at(2, P1, build(&group, STORAGE, SITE, false));
    run_to(&mut t, WALK, "the site starts", |t| !sites(t).is_empty());
    let site = sites(&t)[0];
    let now = t.sim().tick() + 1;
    t.at(now, P1, move_to(&group[..2], Vec2::new(900.0, 700.0)));
    t.debug_at(now, DebugCommand::Remove { id: id(4) });
    t.debug_at(now, DebugCommand::Remove { id: id(5) });
    run(&mut t, 20);
    assert_eq!(crystals(&t), BANK - STORAGE_PRICE);
    assert!(refunds(&t).is_empty());
    assert!(object(&t, site).is_site());
}

/// `factions/cults/economy.md > Cults Building Mechanics > Group construction refunds`
#[test]
fn a_queued_building_dropped_by_its_last_holder_is_refunded_in_full() {
    let mut t = world(3);
    let group = recruits(3);
    t.at(2, P1, build(&group, STORAGE, SITE, false));
    t.at(3, P1, build(&group, STORAGE, SITE_2, true));
    run_to(&mut t, WALK, "the first site starts", |t| !sites(t).is_empty());
    let now = t.sim().tick() + 1;
    t.at(now, P1, move_to(&group[..2], Vec2::new(900.0, 700.0)));
    run(&mut t, 2);
    assert!(refunds(&t).is_empty(), "the third still holds the queued one");
    let now = t.sim().tick() + 1;
    t.at(now, P1, move_to(&group[2..], Vec2::new(900.0, 1300.0)));
    run(&mut t, 2);
    assert_eq!(
        refunds(&t),
        [(now, (id(4), STORAGE_PRICE))],
        "the queued one, in full, once"
    );
    assert_eq!(crystals(&t), BANK - STORAGE_PRICE, "the started one stays paid");
    assert!(t.sim().pending_builds(P1).is_empty());
}

/// `> Cancel Construction`: X on the site refunds 75% of its price, 75 of a Storage's 100; the site goes, and its
/// builders are idle.
#[test]
fn cancelling_the_site_refunds_75_of_100() {
    let mut t = world(4);
    let group = recruits(4);
    t.at(2, P1, build(&group, STORAGE, SITE, false));
    run_to(&mut t, WALK, "the site starts", |t| !sites(t).is_empty());
    let site = sites(&t)[0];
    run(&mut t, 20);
    let now = t.sim().tick() + 1;
    t.at(now, P1, cancel(&[site]));
    run(&mut t, 2);
    assert_eq!(crystals(&t), BANK - STORAGE_PRICE + 75);
    assert!(t.sim().object(site).is_none());
    for &n in &group {
        assert!(idle(&t, n), "#{n}");
    }
}

/// `factions/cults/economy.md > Cults Building Mechanics > Group construction refunds`
#[test]
fn after_a_cancel_the_group_goes_on_to_its_queued_building() {
    let mut t = world(4);
    let group = recruits(4);
    t.at(2, P1, build(&group, STORAGE, SITE, false));
    t.at(3, P1, build(&group, STORAGE, SITE_2, true));
    run_to(&mut t, WALK, "the first site starts", |t| !sites(t).is_empty());
    let first = sites(&t)[0];
    let now = t.sim().tick() + 1;
    t.at(now, P1, cancel(&[first]));
    run_to(&mut t, WALK, "the second site starts", |t| started(t).len() == 2);
    run_to(&mut t, 600 * 2, "the second is complete", |t| !built(t).is_empty());
    assert_eq!(building_at(&t, SITE_2), Some(built(&t)[0].1));
    assert_eq!(crystals(&t), BANK - 2 * STORAGE_PRICE + 75);
    assert!(refunds(&t).is_empty());
}
