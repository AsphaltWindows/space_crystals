//! The Network base in a game (`systems/mechanics/aircraft_landing.md > Network base`), on a Specter that the tests
//! give ammo that rearms in the network, a landing and a time at the air doors (`defs::test_defs`); and a Glider's
//! approach to an air entry door (`systems/mechanics/aircraft_landing.md > Vertical`).

use glam::Vec2;

use crate::command::{Command, DebugCommand, TunnelCommand};
use crate::defs::test_defs::TestDef;
use crate::defs::{AmmoDef, LandingDef, ObjectKind, Rearm, VaultDef};
use crate::events::SimEvent;
use crate::ids::{ObjectId, PlayerId};
use crate::network::{self, Paths};
use crate::orders::OrderKind;
use crate::orders::state::Behaviour;
use crate::player::Faction;
use crate::scenario::SpawnAt;
use crate::testing::{ScenarioBuilder, TestSim};
use crate::units::{Tick, TilePos, secs};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
/// Player 1's Tunnels, west and east.
const WEST: ObjectId = ObjectId(1);
const EAST: ObjectId = ObjectId(2);
const REARM: u32 = secs(1.25);
const DOOR: u32 = secs(1.0);

/// The Specter with `max` rounds that rearm at the Vault's queue, a vertical landing and a second at the air doors.
fn specter(max: u32) -> TestDef {
    TestDef::unit(ObjectKind::Specter, |unit| {
        unit.ammo = Some(AmmoDef {
            max,
            rearm_ticks_per_ammo: REARM,
            rearm: Rearm::Network {
                service: ObjectKind::Vault,
            },
        });
        unit.landing = Some(LandingDef {
            landing_ticks: DOOR,
            takeoff_ticks: DOOR,
            runway: false,
        });
        unit.air_door_ticks = DOOR;
    })
}

/// Player 1's Tunnels (1, 2) on tiles (4, 8) and (30, 8) of a 50 × 24 map, at `tier`, with what `more` adds.
fn game(tier: u8, more: impl FnOnce(ScenarioBuilder) -> ScenarioBuilder) -> TestSim {
    let builder = ScenarioBuilder::new(&"..................................................\n".repeat(24))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Gdo)
        .spawn(ObjectKind::Tunnel, Some(P1), SpawnAt::Tile(TilePos::new(4, 8)))
        .spawn(ObjectKind::Tunnel, Some(P1), SpawnAt::Tile(TilePos::new(30, 8)));
    let mut t = more(builder).start();
    t.without_auto_targeting();
    for id in [WEST, EAST] {
        t.debug_at(1, DebugCommand::SetTier { id, tier });
    }
    t
}

/// The centre of `tunnel`'s air entry door, where a Specter flies to.
fn door(t: &TestSim, tunnel: ObjectId) -> Vec2 {
    let paths = Paths::of_object(t.sim().object(tunnel).unwrap()).unwrap();
    let half = ObjectKind::Specter.def().half_extents().unwrap();
    network::door_spot(&t.sim().map, paths.air_entry, half)
}

fn ammo(t: &TestSim, id: ObjectId) -> u32 {
    let o = (t.sim().object(id)).unwrap_or_else(|| &t.sim().held_unit(id).expect("inside").object);
    o.aircraft.expect("ammo").ammo
}

fn set_ammo(t: &mut TestSim, id: ObjectId, ammo: u32) {
    t.sim_mut()
        .objects
        .get_mut(&id)
        .unwrap()
        .aircraft
        .as_mut()
        .unwrap()
        .ammo = ammo;
}

/// `id` spends its last round now: phase 5e's emptied aircraft go home (`Sim::send_home`).
fn empty(t: &mut TestSim, id: ObjectId) {
    set_ammo(t, id, 0);
    t.sim_mut().send_home(&[id]);
}

fn entered(t: &TestSim, unit: ObjectId) -> Option<(Tick, ObjectId)> {
    t.events().iter().find_map(|(tick, e)| match *e {
        SimEvent::EnteredNetwork { unit: u, tunnel } if u == unit => Some((*tick, tunnel)),
        _ => None,
    })
}

fn current(t: &TestSim, id: ObjectId) -> Option<OrderKind> {
    let orders = t.sim().object(id)?.orders.as_ref()?;
    orders.current.as_ref().map(|active| active.order.kind)
}

fn descending(t: &TestSim, id: ObjectId) -> bool {
    let active = (t.sim().object(id)).and_then(|o| o.orders.as_ref()?.current.as_ref());
    active.is_some_and(|active| matches!(active.state, Behaviour::Enter(state) if state.descent.is_some()))
}

/// Its last round gone (`Sim::send_home`, as phase 5e's emptied aircraft; its bomb isn't built) on its way east,
/// the Specter is given an Enter into the nearer of the two Tunnels, in place of its Move; it flies its landing approach to the air entry door, at IdleSpeed for its last
/// ticks, stops over the door, holds still there for its descent of 16 ticks, and goes in: with no Vault in the game.
#[test]
fn out_of_ammo_it_lands_into_the_nearest_tunnel_by_its_air_door() {
    let _specter = specter(1);
    let mut t = game(3, |b| b);
    t.spawn_unit_at(1, ObjectKind::Specter, P1, Vec2::new(1200.0, 1300.0)); // 3
    let specter = ObjectId(3);
    let east = OrderKind::Move(crate::orders::Target::Point(Vec2::new(2900.0, 1300.0)));
    t.order_at(2, P1, &[specter], east, false);
    t.run_until(80);
    empty(&mut t, specter);
    // The next tick's phase 5a starts it.
    t.step();
    let pos = t.pos(3);
    assert!(pos.distance(door(&t, EAST)) < pos.distance(door(&t, WEST)));
    assert_eq!(
        current(&t, specter),
        Some(OrderKind::Enter(EAST)),
        "home, in place of its Move"
    );
    let at = door(&t, EAST);
    let mut speeds: Vec<f32> = Vec::new();
    let mut held: Vec<Vec2> = Vec::new();
    while entered(&t, specter).is_none() {
        assert!(t.sim().tick() < 2000, "it goes in");
        let before = t.pos(3);
        t.step();
        let Some(o) = t.sim().object(specter) else {
            continue;
        };
        if descending(&t, specter) {
            held.push(o.pos);
        } else {
            speeds.push(o.pos.distance(before));
        }
    }
    assert_eq!(entered(&t, specter).unwrap().1, EAST);
    let last = speeds.iter().rev().take_while(|&&v| v > 1e-3).take(5);
    assert!(last.clone().all(|&v| v <= 6.0 + 1e-3), "at IdleSpeed: {speeds:?}");
    assert_eq!(held.len() as u32, DOOR, "its descent's ticks on the map");
    assert!(
        held.iter().all(|&p| p == held[0] && network::over_door(at, p)),
        "still over the door: {held:?}"
    );
}

/// With no Tunnel that lets it in (Tier 1 lets no aircraft through), out of ammo it is given nothing, and circles.
#[test]
fn out_of_ammo_with_no_tunnel_it_circles() {
    let _specter = specter(1);
    let mut t = game(1, |b| b);
    t.spawn_unit_at(1, ObjectKind::Specter, P1, Vec2::new(2600.0, 1300.0)); // 3
    let specter = ObjectId(3);
    t.run_until(40);
    empty(&mut t, specter);
    assert_eq!(current(&t, specter), None, "given nothing");
    let tick = t.sim().tick();
    assert_eq!(t.sim().network_base(t.sim().object(specter).unwrap()), None);
    t.run_until(tick + 200);
    assert!(!matches!(current(&t, specter), Some(OrderKind::Enter(_))));
    assert!(t.mover(3).orbit.is_some(), "it circles: {:?}", t.mover(3));
    assert!(entered(&t, specter).is_none());
}

/// A Specter with `ammo` rounds, spawned in the next tick and ordered into the west Tunnel in the one after; once it
/// has gone in.
fn fly_in_empty(t: &mut TestSim, ammo: u32) -> ObjectId {
    let tick = t.sim().tick() + 1;
    t.spawn_unit_at(tick, ObjectKind::Specter, P1, Vec2::new(900.0, 1000.0));
    t.run_until(tick);
    let specter = ObjectId(t.sim().next_id - 1);
    set_ammo(t, specter, ammo);
    t.order_at(tick + 1, P1, &[specter], OrderKind::Enter(WEST), false);
    while entered(t, specter).is_none() {
        assert!(t.sim().tick() < 1000, "it goes in");
        t.step();
    }
    specter
}

/// The tick `specter`, inside, has its ammo full (3).
fn rearmed(t: &mut TestSim, specter: ObjectId, by: Tick) -> Tick {
    while ammo(t, specter) < 3 {
        assert!(t.sim().tick() < by, "rearmed by {by}");
        t.step();
    }
    t.sim().tick()
}

/// How many times `unit` has gone into the network.
fn entries(t: &TestSim, unit: ObjectId) -> usize {
    (t.events().iter())
        .filter(|(_, e)| matches!(*e, SimEvent::EnteredNetwork { unit: u, .. } if u == unit))
        .count()
}

/// With no Vault, `specter` (inside, unarmed) is ejected from the east Tunnel 80 ticks later; 600 ticks after that, it is
/// out, circling where it came out, given nothing.
fn ejected_unarmed(t: &mut TestSim, specter: ObjectId) {
    let at = t.sim().tick() + 80;
    let eject = Command::Tunnel {
        tunnel: EAST,
        command: TunnelCommand::Eject {
            kind: ObjectKind::Specter,
        },
    };
    t.at(at, P1, eject);
    t.run_until(at + 600);
    let o = t.sim().object(specter).expect("out");
    assert!(o.aircraft.is_some_and(|state| state.stays_out && state.ammo == 0));
    assert_eq!(current(t, specter), None, "given nothing");
    assert!(
        t.mover(specter.0).orbit.is_some(),
        "it circles: {:?}",
        t.mover(specter.0)
    );
    assert!(o.pos.distance(door(t, EAST)) < 400.0, "where it came out");
    assert_eq!(entries(t, specter), 1, "it stays out");
}

/// Ejected unarmed with no Vault, it stays out, circling; a Vault built, it flies home by itself and goes in.
#[test]
fn ejected_unarmed_with_no_vault_it_stays_out_until_a_vault_is_built() {
    let _specter = specter(3);
    let mut t = game(3, |b| b);
    let specter = fly_in_empty(&mut t, 0);
    ejected_unarmed(&mut t, specter);
    t.run(400);
    assert_eq!(entries(&t, specter), 1, "still out");
    let at = t.sim().tick() + 1;
    t.debug_at(
        at,
        DebugCommand::Spawn {
            kind: ObjectKind::Vault,
            owner: Some(P1),
            at: SpawnAt::Tile(TilePos::new(8, 6)),
            orientation: Default::default(),
        },
    );
    t.run_until(at + 1);
    assert!(matches!(current(&t, specter), Some(OrderKind::Enter(_))), "home");
    while entries(&t, specter) < 2 {
        assert!(t.sim().tick() < at + 1200, "it goes in");
        t.step();
    }
    rearmed(&mut t, specter, at + 1600);
}

/// Ejected unarmed with no Vault, then given a Move: it flies it, and then, idle and unarmed, flies home (its Out of
/// ammo rule), Vault or not.
#[test]
fn ejected_unarmed_and_given_an_order_it_carries_it_out_then_flies_home() {
    let _specter = specter(3);
    let mut t = game(3, |b| b);
    let specter = fly_in_empty(&mut t, 0);
    ejected_unarmed(&mut t, specter);
    let to = Vec2::new(1500.0, 1300.0);
    let at = t.sim().tick() + 1;
    t.order_at(
        at,
        P1,
        &[specter],
        OrderKind::Move(crate::orders::Target::Point(to)),
        false,
    );
    t.run_until(at + 1);
    let state = t.sim().object(specter).and_then(|o| o.aircraft);
    assert!(state.is_some_and(|state| !state.stays_out));
    while !matches!(current(&t, specter), Some(OrderKind::Enter(_))) {
        assert!(t.sim().tick() < at + 1200, "home after the Move");
        t.step();
    }
    assert!(
        t.sim().object(specter).unwrap().pos.distance(to) < 200.0,
        "after the Move"
    );
    while entries(&t, specter) < 2 {
        assert!(t.sim().tick() < at + 2400, "it goes in");
        t.step();
    }
}

/// Inside, with a Vault, it is rearmed in 1.25 seconds a round: 3.75 for its 3 missing rounds; its round under way is held
/// (`Service::rearm`) and gone once it is full.
#[test]
fn inside_a_vault_rearms_it_by_the_round() {
    let _specter = specter(3);
    let mut t = game(3, |b| {
        b.spawn(ObjectKind::Vault, Some(P1), SpawnAt::Tile(TilePos::new(8, 6)))
    });
    let specter = fly_in_empty(&mut t, 0);
    let (tick, _) = entered(&t, specter).unwrap();
    t.step();
    assert!(
        t.sim().held_unit(specter).unwrap().service.rearm.is_some(),
        "a round under way"
    );
    let done = rearmed(&mut t, specter, tick + 200);
    assert_eq!(
        done - tick + 1,
        3 * REARM,
        "rearm time × missing ammo, from the tick it went in"
    );
    assert_eq!(t.sim().held_unit(specter).unwrap().service.rearm, None);
    assert!(t.sim().object(specter).is_none(), "it stays inside");
}

/// With no Vault it lands anyway and waits inside unarmed; a Vault spawned later rearms it.
#[test]
fn with_no_vault_it_waits_inside_until_one_is_built() {
    let _specter = specter(3);
    let mut t = game(3, |b| b);
    let specter = fly_in_empty(&mut t, 0);
    t.run(200);
    assert_eq!(ammo(&t, specter), 0, "unarmed");
    assert_eq!(t.sim().held_unit(specter).unwrap().service.rearm, None);
    let at = t.sim().tick() + 1;
    t.debug_at(
        at,
        DebugCommand::Spawn {
            kind: ObjectKind::Vault,
            owner: Some(P1),
            at: SpawnAt::Tile(TilePos::new(8, 6)),
            orientation: Default::default(),
        },
    );
    let done = rearmed(&mut t, specter, at + 200);
    assert_eq!(done - at + 1, 3 * REARM, "from the tick the Vault came");
}

/// A Vault of one slot: a Shadebringer in first, its tank 100 short, takes the slot until it is full; the Specter in
/// after it waits, then is rearmed. Both are in the one queue, first come first served.
#[test]
fn a_shadebringer_and_the_specter_share_the_vaults_slots_in_arrival_order() {
    let _specter = specter(3);
    let _vault = TestDef::structure(ObjectKind::Vault, |s| s.vault = Some(VaultDef { slots: 1 }));
    let mut t = game(3, |b| {
        b.spawn(ObjectKind::Vault, Some(P1), SpawnAt::Tile(TilePos::new(8, 6)))
    });
    // The Tunnel is at Tier 3 from tick 1, when the Shadebringer appears, far enough out to line up with its path.
    let west = t.sim().object(WEST).unwrap();
    let paths = Paths::of(west.kind, west.placement.as_ref().unwrap(), 3).unwrap();
    t.spawn_unit_at(1, ObjectKind::Shadebringer, P1, paths.entry + paths.outward * 250.0);
    t.run_until(1);
    let sb = ObjectId(t.sim().next_id - 1);
    t.sim_mut().objects.get_mut(&sb).unwrap().tanks.as_mut().unwrap().used = 100;
    t.order_at(2, P1, &[sb], OrderKind::Enter(WEST), false);
    while entered(&t, sb).is_none() {
        assert!(t.sim().tick() < 800, "it walks in");
        t.step();
    }
    let specter = fly_in_empty(&mut t, 0);
    let full = |t: &TestSim| t.sim().held_unit(sb).unwrap().object.tanks.unwrap().used == 0;
    while !full(&t) {
        assert_eq!(ammo(&t, specter), 0, "it waits its turn");
        assert!(t.sim().tick() < 4000, "the tank fills");
        t.step();
    }
    let from = t.sim().tick();
    let done = rearmed(&mut t, specter, from + 400);
    assert!(
        (3 * REARM - 1..=3 * REARM + 1).contains(&(done - from)),
        "{} ticks",
        done - from
    );
}

/// Descending through the air entry door when its Tunnel is destroyed, it is destroyed with it (`SimEvent::Died`);
/// rising out of the air exit door, it escapes.
#[test]
fn descending_it_dies_with_its_tunnel_and_rising_out_it_escapes() {
    let _specter = specter(3);
    let mut t = game(3, |b| b);
    t.spawn_unit_at(1, ObjectKind::Specter, P1, Vec2::new(900.0, 1000.0));
    let specter = ObjectId(3);
    t.order_at(2, P1, &[specter], OrderKind::Enter(WEST), false);
    while !descending(&t, specter) {
        assert!(t.sim().tick() < 2000, "it descends");
        t.step();
    }
    let tick = t.sim().tick() + 1;
    t.debug_at(tick, DebugCommand::Remove { id: WEST });
    t.run_until(tick);
    assert!(t.sim().object(specter).is_none() && t.sim().held_unit(specter).is_none());
    assert!(
        t.events()
            .iter()
            .any(|(_, e)| matches!(*e, SimEvent::Died { id, .. } if id == specter))
    );

    // A second, in and out of the east Tunnel, which goes as it rises.
    let mut t = game(3, |b| b);
    t.spawn_unit_at(1, ObjectKind::Specter, P1, Vec2::new(2000.0, 1000.0));
    t.order_at(2, P1, &[specter], OrderKind::Enter(EAST), false);
    while entered(&t, specter).is_none() {
        assert!(t.sim().tick() < 2000, "it goes in");
        t.step();
    }
    let out = t.sim().tick() + 80;
    let eject = Command::Tunnel {
        tunnel: EAST,
        command: TunnelCommand::Eject {
            kind: ObjectKind::Specter,
        },
    };
    t.at(out, P1, eject);
    t.run_until(out + 2);
    assert!(t.mover(3).rise.is_some(), "rising");
    t.debug_at(out + 3, DebugCommand::Remove { id: EAST });
    t.run_until(out + 80);
    let o = t.sim().object(specter).expect("it escapes");
    assert_eq!(o.mover.as_ref().unwrap().rise, None);
}
