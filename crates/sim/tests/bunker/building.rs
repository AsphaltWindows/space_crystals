//! How a Field Engineer builds (`factions/gdo/units/field_engineer.md > Building`): inside its site, one per site.

use super::*;

/// Where the Engineers stand in [`engineers`]: 2 grid units west and east of the footprint, level with its middle.
const WEST: Vec2 = Vec2::new(640.0, 704.0);
const EAST: Vec2 = Vec2::new(1024.0, 704.0);

/// The Bunker's and the Tent's prices, Space Crystals (`factions/gdo/structures/bunker.md`,
/// `factions/gdo/structures/first_aid_tent.md`).
const PRICES: [(ObjectKind, u32); 2] = [(BUNKER, 100), (TENT, 75)];

/// A Build of `kind` at [`ORIGIN`], unturned, to `engineers`.
fn build(engineers: &[ObjectId], kind: ObjectKind) -> Command {
    let orientation = BuildingOrientation::default();
    let origin = ORIGIN;
    order(
        engineers,
        OrderKind::Build {
            kind,
            origin,
            orientation,
        },
    )
}

fn cancel(site: ObjectId) -> Command {
    let command = ConstructionCommand::CancelConstruction;
    Command::Construction {
        objects: vec![site],
        command,
    }
}

/// [`gdo`] with player 1's Field Engineers 3 at `from` and 4 3 grid units south of it.
fn engineers(from: Vec2) -> TestSim {
    let second = from + Vec2::new(0.0, 3.0 * GU);
    gdo(|s| (s.spawn(ENGINEER, Some(P1), SpawnAt::Point(from))).spawn(ENGINEER, Some(P1), SpawnAt::Point(second)))
}

/// The site in the game, if any.
fn site(t: &TestSim) -> Option<ObjectId> {
    t.sim().objects().find(|o| o.is_site()).map(|o| o.id)
}

/// [`engineers`] at `from`, Engineer 3 ordered at tick 2 to build `kind`; stepped until its site starts: the site.
fn started(kind: ObjectKind, from: Vec2) -> (TestSim, ObjectId) {
    let mut t = engineers(from);
    t.at(2, P1, build(&[id(3)], kind));
    step_until(&mut t, 300, "the site starts", |t| site(t).is_some());
    let site = site(&t).expect("started");
    (t, site)
}

/// Whether `event` happened so far.
fn happened(t: &TestSim, event: &SimEvent) -> bool {
    t.events().iter().any(|(_, e)| e == event)
}

/// One Engineer per site, no help: a Build naming two is refused.
#[test]
fn a_second_engineer_cant_join_a_site() {
    let t = engineers(WEST);
    for (kind, _) in PRICES {
        assert_eq!(
            validate(&t, P1, build(&[id(3), id(4)], kind)),
            Err(Reject::SeveralConstructors)
        );
        assert_eq!(validate(&t, P1, build(&[id(3)], kind)), Ok(()));
    }
}

/// `> Building`, point 1: the price goes when the order is given, and all of it comes back when the order ends before
/// construction starts.
#[test]
fn the_price_is_paid_on_the_order_and_refunded_in_full_before_the_start() {
    for (kind, price) in PRICES {
        let mut t = engineers(WEST);
        t.at(2, P1, build(&[id(3)], kind));
        run_for(&mut t, 1);
        assert_eq!(crystals(&t), BANK - price, "{kind:?}");
        let now = t.sim().tick() + 1;
        t.at(now, P1, order(&[id(3)], OrderKind::Stop));
        run_for(&mut t, 1);
        assert_eq!((crystals(&t), site(&t)), (BANK, None), "{kind:?}");
        let refunded = (t.events().iter()).any(
            |(_, e)| matches!(*e, SimEvent::BuildRefunded { worker, refund, .. } if worker == id(3) && refund == price),
        );
        assert!(refunded, "{kind:?}");
    }
}

/// `> Building`, point 2: while it builds the Engineer is held inside, off the map, so that no enemy can target it, and
/// the site starts at 10% of the Bunker's 500 HP.
#[test]
fn the_engineer_builds_from_inside_out_of_reach_and_the_site_starts_at_10_percent() {
    let (t, site) = started(BUNKER, WEST);
    assert!(t.sim().object(id(3)).is_none(), "off the map");
    assert!(t.sim().held_unit(id(3)).is_some(), "held");
    assert_eq!(t.sim().object(site).and_then(|o| o.hp), Some(50.0));
    assert!(validate(&t, P2, order(&[id(2)], OrderKind::Attack(id(3)))).is_err());
    assert_eq!(crystals(&t), BANK - 100);
}

/// `> Building`, point 3: the completed Bunker lets its Engineer out through its door, on side B, rather than keep it
/// inside, and it idles there.
#[test]
fn the_bunkers_engineer_comes_out_through_its_door_and_idles() {
    let (mut t, site) = started(BUNKER, EAST);
    step_until(&mut t, 400, "the Bunker completes and lets it out", |t| {
        t.sim().object(id(3)).is_some()
    });
    assert!(t.sim().object(site).is_some_and(|o| !o.is_site()), "complete");
    let pos = t.sim().object(id(3)).expect("out").pos;
    assert!(
        pos.x <= LO.x && (pos.y - DOOR.y).abs() < GU,
        "through the door on the west: {pos}"
    );
    run_for(&mut t, 40);
    assert_eq!(inside(&t, site), [], "not an occupant");
    assert!(idle(&t, id(3)));
}

/// `> Building`, point 3: the completed Tent lets its Engineer out at its edge, on the side it walked in from (a
/// designer placeholder there), and it idles.
#[test]
fn the_tents_engineer_comes_out_at_its_edge_on_the_side_it_came_from() {
    for from in [WEST, EAST] {
        let (mut t, site) = started(TENT, from);
        step_until(&mut t, 400, "the Tent completes and lets it out", |t| {
            t.sim().object(id(3)).is_some()
        });
        assert!(t.sim().object(site).is_some_and(|o| !o.is_site()), "complete");
        let pos = t.sim().object(id(3)).expect("out").pos;
        let side = if from == WEST {
            pos.x + HALF.x <= LO.x
        } else {
            pos.x - HALF.x >= HI.x
        };
        assert!(side, "from {from}: out at {pos}");
        run_for(&mut t, 2);
        assert!(idle(&t, id(3)), "from {from}");
    }
}

/// `> Building`, point 4: a destroyed site lets its Engineer out alive at its footprint's centre, and its price is lost.
#[test]
fn a_destroyed_site_lets_the_engineer_out_at_its_centre_and_its_price_is_lost() {
    let (mut t, site) = started(BUNKER, WEST);
    let now = t.sim().tick() + 1;
    t.debug_at(now, DebugCommand::Remove { id: site });
    run_for(&mut t, 1);
    assert!(t.sim().object(site).is_none());
    assert!(happened(&t, &SimEvent::LeftSite { worker: id(3), site }));
    assert_eq!(t.pos(3), CENTRE);
    assert!(idle(&t, id(3)));
    assert_eq!(crystals(&t), BANK - 100);
    assert!(!(t.events().iter()).any(|(_, e)| matches!(e, SimEvent::SiteCancelled { .. })));
}

/// `> Building`, point 5: Cancel lets the Engineer out at the centre, with 75% of the price back, rounded down.
#[test]
fn a_cancelled_site_refunds_75_percent_and_lets_the_engineer_out_at_its_centre() {
    for ((kind, price), refund) in PRICES.into_iter().zip([75, 56]) {
        let (mut t, site) = started(kind, WEST);
        let now = t.sim().tick() + 1;
        t.at(now, P1, cancel(site));
        run_for(&mut t, 1);
        assert!(
            happened(&t, &SimEvent::SiteCancelled { site, kind, refund }),
            "{kind:?}"
        );
        assert!(happened(&t, &SimEvent::LeftSite { worker: id(3), site }));
        assert_eq!(crystals(&t), BANK - price + refund, "{kind:?}");
        assert_eq!(t.pos(3), CENTRE);
        assert!(idle(&t, id(3)));
    }
}
