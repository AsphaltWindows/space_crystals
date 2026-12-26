//! The Observer (`factions/colonists/units/observer.md`): the Robo Portal trains it for 50 Space Crystals and 50
//! Essence, charged as 100 Space Crystals (`sc_sim::defs::ColonistsRules::refined_as_crystals`), over 320 frames once a
//! Relay Array stands; it leaves the portal in the air and flies to the rally point; its enemy can neither select nor
//! target it even inside their sight, and area damage still hurts it; within 10 grid units of a hidden enemy object (a
//! Twister's mine) it makes the object targetable for its owner, and loses it again once it moves away
//! (`systems/mechanics/stealth_and_detection.md`).

use sc_sim::combat::object_domain;
use sc_sim::defs::Domain;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Command, DebugCommand, Faction, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId, ProductionCommand,
    Reject, SpawnAt, Target, TilePos, Vec2,
};

use ObjectKind::{Drone, EgressNode, Mine, Observer, Peacekeeper, RelayArray, RifleLegionnaire, RoboPortal};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);

fn id(n: u32) -> ObjectId {
    ObjectId(n)
}

fn point(x: f32, y: f32) -> SpawnAt {
    SpawnAt::Point(Vec2::new(x, y))
}

/// A flat map, player 1 the Colonists', player 2 the GDO's.
fn field() -> ScenarioBuilder {
    ScenarioBuilder::new(&vec![".".repeat(40); 30].join("\n"))
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Gdo)
}

fn train(kind: ObjectKind) -> Command {
    Command::Production {
        objects: vec![id(1)],
        command: ProductionCommand::Train(kind),
    }
}

/// Robo Portal 1 and an Egress Node (Beacon Capacity) of player 1, with a Relay Array if `relay`, and 500 Space
/// Crystals.
fn portal(relay: bool) -> TestSim {
    let mut b = field()
        .spawn(RoboPortal, Some(P1), SpawnAt::Tile(TilePos::new(12, 6)))
        .spawn(EgressNode, Some(P1), SpawnAt::Tile(TilePos::new(1, 1)));
    if relay {
        b = b.spawn(RelayArray, Some(P1), SpawnAt::Tile(TilePos::new(25, 12)));
    }
    let mut t = b.start();
    t.debug_at(
        1,
        DebugCommand::SetResources {
            player: P1,
            crystals: 500,
            supplies: 0,
            alloys: 0,
            essence: 0,
            flux: 0,
        },
    );
    t
}

fn observers(t: &TestSim) -> Vec<ObjectId> {
    t.sim().objects().filter(|o| o.kind == Observer).map(|o| o.id).collect()
}

/// Without a Relay Array the Robo Portal refuses the Observer; with one, it trains it for 100 Space Crystals over 320
/// frames, a Drone still for 50 over 160; the Observer has its stats and is always invisible.
#[test]
fn the_robo_portal_trains_an_observer_only_with_a_relay_array() {
    let mut t = portal(false);
    t.step().step();
    let refused = t.sim().validate(&PlayerCommand {
        player: P1,
        command: train(Observer),
    });
    assert!(refused.is_err(), "no Relay Array");

    let mut t = portal(true);
    t.at(2, P1, train(Observer));
    t.step().step().step();
    assert_eq!(t.sim().player(P1).unwrap().crystals, 500 - 100);
    t.run_until(2 + 600);
    assert!(observers(&t).is_empty(), "not yet");
    t.run_until(2 + 640 + 40);
    let found = observers(&t);
    assert_eq!(found.len(), 1, "trained");
    let o = t.sim().object(found[0]).unwrap();
    assert_eq!((o.hp, o.owner), (Some(40.0), Some(P1)));
    assert_eq!(o.kind.def().max_shields, Some(20.0));
    assert!(o.kind.def().always_invisible && t.sim().hidden_from(o, P2) && !t.sim().hidden_from(o, P1));

    let mut t = portal(true);
    t.at(2, P1, train(Drone));
    t.step().step().step();
    assert_eq!(t.sim().player(P1).unwrap().crystals, 500 - 50);
    t.run_until(2 + 320 + 40);
    assert_eq!(
        t.sim().objects().filter(|o| o.kind == Drone).count(),
        1,
        "a Drone leaves as before"
    );
}

/// An Observer leaves the portal and flies to the rally point.
#[test]
fn an_observer_leaves_the_portal_and_flies_to_the_rally_point() {
    let rally = Vec2::new(1400.0, 1500.0);
    let mut t = portal(true);
    t.at(
        2,
        P1,
        Command::Production {
            objects: vec![id(1)],
            command: ProductionCommand::SetRally(Target::Point(rally)),
        },
    );
    t.at(3, P1, train(Observer));
    t.run_until(3 + 640 + 5);
    let observer = observers(&t)[0];
    assert_eq!(Observer.def().unit.as_ref().unwrap().domain(), Domain::Air);
    assert_eq!(
        object_domain(t.sim().object(observer).unwrap()),
        Domain::Air,
        "in the air as it leaves"
    );
    assert!(
        t.sim().object(observer).unwrap().pos.distance(rally) > 100.0,
        "just out"
    );
    t.run(800);
    let o = t.sim().object(observer).unwrap();
    assert!(o.pos.distance(rally) < 40.0, "at the rally point: {}", o.pos);
}

/// Player 2's Observer (always invisible) 2 grid units from player 1's Peacekeeper: the Peacekeeper can't take it as a
/// target and doesn't shoot it by itself, player 1 can't order it.
#[test]
fn the_enemy_can_neither_select_nor_target_an_observer() {
    let mut t = field()
        .spawn(Peacekeeper, Some(P1), point(640.0, 640.0))
        .spawn(Observer, Some(P2), point(770.0, 640.0))
        .start();
    t.run(80);
    let o = t.sim().object(id(2)).unwrap();
    let tile = TilePos::containing(o.pos);
    assert_eq!(
        t.sim().visibility(P1, tile),
        sc_sim::VisibilityState::Visible,
        "inside its sight"
    );
    assert!(t.sim().hidden_from(o, P1) && !t.sim().hidden_from(o, P2));
    let attack = PlayerCommand {
        player: P1,
        command: Command::Order {
            units: vec![id(1)],
            kind: OrderKind::Attack(id(2)),
            queue: false,
        },
    };
    assert_eq!(t.sim().validate(&attack), Err(Reject::NotVisible(id(2))));
    // Area damage still reaches a hidden unit (`vision::detection`'s tests); a ground blast leaves an air unit
    // alone by its domain, so no Grenadier is used here.
}

/// Player 2's mine (hidden) and player 1's Rifle Legionnaire near it, with player 1's Observer 14 grid units away: the
/// mine is hidden from player 1 and can't be attacked. Flown to within 10 grid units (centre to edge) the mine is
/// visible and targetable for player 1; flown away again it is hidden, and the Legionnaire's attack on it is dropped.
#[test]
fn an_observer_over_a_mine_reveals_it_and_loses_it_when_it_leaves() {
    let mine_at = Vec2::new(1000.0, 1000.0);
    let near = |gu: f32| Vec2::new(mine_at.x + gu * 64.0, mine_at.y);
    let mut t = field()
        .spawn(Mine, Some(P2), SpawnAt::Point(mine_at))
        .spawn(RifleLegionnaire, Some(P1), SpawnAt::Point(near(3.0)))
        .spawn(Observer, Some(P1), SpawnAt::Point(near(14.0)))
        .start();
    t.without_auto_targeting();
    let mine = id(1);
    let attack = |t: &TestSim| {
        t.sim().validate(&PlayerCommand {
            player: P1,
            command: Command::Order {
                units: vec![id(2)],
                kind: OrderKind::Attack(mine),
                queue: false,
            },
        })
    };
    t.run(10);
    assert!(t.sim().hidden_from(t.sim().object(mine).unwrap(), P1), "hidden");
    assert!(attack(&t).is_err(), "not targetable");

    t.order_at(11, P1, &[id(3)], OrderKind::Move(Target::Point(near(5.0))), false);
    t.run(600);
    assert!(
        !t.sim().hidden_from(t.sim().object(mine).unwrap(), P1),
        "revealed within 7 grid units: {}",
        t.sim().object(id(3)).unwrap().pos
    );
    assert_eq!(attack(&t), Ok(()), "targetable");
    let tick = t.sim().tick() + 1;
    t.at(
        tick,
        P1,
        Command::Order {
            units: vec![id(2)],
            kind: OrderKind::Attack(mine),
            queue: false,
        },
    );
    t.run(3);
    assert!(
        (t.sim().object(id(2)).unwrap().orders.as_ref()).is_some_and(|o| !o.is_idle()),
        "attacking"
    );
    assert!(t.sim().hidden_from(t.sim().object(id(3)).unwrap(), P2));

    let tick = t.sim().tick() + 1;
    t.order_at(tick, P1, &[id(3)], OrderKind::Move(Target::Point(near(20.0))), false);
    t.run(600);
    assert!(t.sim().hidden_from(t.sim().object(mine).unwrap(), P1), "hidden again");
    assert!(
        (t.sim().object(id(2)).unwrap().orders.as_ref()).is_none_or(|o| o.is_idle()),
        "the attacker dropped it"
    );
}
