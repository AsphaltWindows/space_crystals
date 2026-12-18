//! The Sonic Grenade rearmed at a Vault (`factions/syndicate/units/grenadier.md > Sonic Grenade (ability)`,
//! `factions/syndicate/units/grenadier.md > Sonic Grenade placeholders`): a Grenadier that has thrown it, held in
//! its owner's Tunnel Network while they own a Vault, takes one of the Vault's places
//! (`factions/syndicate/structures/vault.md > Throughput`) and carries its grenade again after its rearm time;
//! without a Vault it stays empty, and one that carries its grenade takes no place.

use sc_sim::defs::TRANSIT_DELAY_TICKS;
use sc_sim::grenades::carries;
use sc_sim::network::Place;
use sc_sim::{Faction, PlayerCommand, Reject, SpawnAt, TilePos, TunnelCommand};

use super::*;

/// `factions/syndicate/units/grenadier.md > Sonic Grenade placeholders`: the Vault rearm, frames.
const REARM: Tick = 160;
/// Player 1's Tunnel.
const TUNNEL: ObjectId = ObjectId(1);
/// Player 1's Vault.
const VAULT: ObjectId = ObjectId(2);
/// Where a Grenadier (36 × 36) stands on the Tunnel's entry path: its spot (866, 640), the box against Side A.
const ENTRY: Vec2 = Vec2::new(866.0, 640.0 - 18.0 - 1.0 / 64.0);
/// Where the Grenadiers throw at in tick 2: within 5 grid units of each, more than 1 grid unit from all of them.
const AWAY: Vec2 = Vec2::new(700.0, 450.0);

/// Player 1 (the Syndicate) and player 2 (the GDO) on a flat 64 × 24 map, with player 1's Tunnel ([`TUNNEL`]),
/// unturned, on tiles (12, 10) to (15, 13), Side A north, and player 1's Vault ([`VAULT`]), finished, on tiles (16, 14)
/// to (17, 15), which the throw needs, removed in tick 3 unless `vault`; `count` Grenadiers of player 1 spawned in
/// tick 1 in a line north of the entry path (the nearest first), auto-targeting off. Those of them `throwing` (from 0)
/// throw at [`AWAY`] in tick 2; all are sent in in tick 3, and the game runs until all are inside. Returns the
/// Grenadiers' ids.
fn inside(vault: bool, count: u32, throwing: &[u32]) -> (TestSim, Vec<ObjectId>) {
    let mut t = ScenarioBuilder::new(&vec![".".repeat(64); 24].join("\n"))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Gdo)
        .spawn(ObjectKind::Tunnel, Some(P1), SpawnAt::Tile(TilePos::new(12, 10)))
        .spawn(ObjectKind::Vault, Some(P1), SpawnAt::Tile(TilePos::new(16, 14)))
        .start();
    t.without_auto_targeting();
    if !vault {
        t.debug_at(3, DebugCommand::Remove { id: VAULT });
    }
    let units: Vec<ObjectId> = (0..count).map(|i| ObjectId(3 + i)).collect();
    for i in 0..count {
        t.spawn_unit_at(1, GRENADIER, P1, ENTRY - Vec2::new(0.0, 42.0 + 40.0 * i as f32));
    }
    t.run_until(1);
    let throwers: Vec<ObjectId> = throwing.iter().map(|&i| units[i as usize]).collect();
    if !throwers.is_empty() {
        t.at(2, P1, throw(&throwers, AWAY));
    }
    t.order_at(3, P1, &units, OrderKind::Enter(TUNNEL), false);
    t.run_until(3);
    assert_eq!(launches(&t).len(), throwers.len(), "each thrower threw");
    while !units.iter().all(|&id| t.sim().held_unit(id).is_some()) {
        assert!(t.sim().tick() < 600, "they file in\n{}", t.ascii(None));
        t.step();
    }
    (t, units)
}

/// The tick `id` came into the network.
fn since(t: &TestSim, id: ObjectId) -> Tick {
    let held = t.sim().held_unit(id).expect("inside");
    assert_eq!(held.place, Place::Network);
    held.since
}

/// Whether held unit `id` carries its grenade.
fn armed(t: &TestSim, id: ObjectId) -> bool {
    carries(&t.sim().held_unit(id).expect("inside").object)
}

/// Whether held unit `id` has its Vault turn at its grenade under way.
fn rearming(t: &TestSim, id: ObjectId) -> bool {
    t.sim().held_unit(id).expect("inside").service.grenade.is_some()
}

/// Runs until every one of `units` carries its grenade, at most to tick `by`: the tick in which each came to.
fn rearmed(t: &mut TestSim, units: &[ObjectId], by: Tick) -> Vec<Tick> {
    let mut at: Vec<Option<Tick>> = vec![None; units.len()];
    for (i, &id) in units.iter().enumerate() {
        if armed(t, id) {
            at[i] = Some(t.sim().tick());
        }
    }
    while at.iter().any(Option::is_none) {
        assert!(t.sim().tick() < by, "rearmed by tick {by}: {at:?}");
        t.step();
        for (i, &id) in units.iter().enumerate() {
            if at[i].is_none() && armed(t, id) {
                at[i] = Some(t.sim().tick());
            }
        }
    }
    at.into_iter().flatten().collect()
}

/// After its throw, a Grenadier that enters a Tunnel with player 1's Vault carries its grenade again in its 160th
/// tick inside (from the tick it came in), its turn then over; ejected after the transit delay, its R passes the gate
/// and it throws again.
#[test]
fn a_grenadier_inside_with_a_vault_is_rearmed_in_160_frames_and_throws_again() {
    let (mut t, units) = inside(true, 1, &[0]);
    let unit = units[0];
    let came = since(&t, unit);
    assert!(!armed(&t, unit));
    t.run_until(came + REARM - 2);
    assert!(!armed(&t, unit) && rearming(&t, unit), "still at it");
    assert_eq!(rearmed(&mut t, &units, came + REARM + 10), [came + REARM - 1]);
    assert!(!rearming(&t, unit), "its turn is over");
    let eject = Command::Tunnel {
        tunnel: TUNNEL,
        command: TunnelCommand::Eject { kind: GRENADIER },
    };
    let out = (came + TRANSIT_DELAY_TICKS).max(t.sim().tick() + 1);
    t.at(out, P1, eject).run_until(out);
    assert!(t.sim().held_unit(unit).is_none(), "out");
    let at = t.pos(unit.0) - Vec2::new(0.0, 200.0);
    let again = throw(&[unit], at);
    let player = PlayerCommand {
        player: P1,
        command: again.clone(),
    };
    assert_eq!(t.sim().validate(&player), Ok(()));
    t.at(out + 1, P1, again).run_until(out + 1);
    assert_eq!(launches(&t).last().map(|l| (l.0, l.1)), Some((out + 1, unit)));
}

/// Without a Vault, a Grenadier that has thrown its grenade stays empty inside, and no turn starts; out again, its
/// throw is refused for the Vault it lacks (`Reject::Requires`), which the gate checks first.
#[test]
fn without_a_vault_it_stays_empty() {
    let (mut t, units) = inside(false, 1, &[0]);
    let unit = units[0];
    t.run_until(since(&t, unit) + 3 * REARM);
    assert!(!armed(&t, unit) && !rearming(&t, unit));
    let eject = Command::Tunnel {
        tunnel: TUNNEL,
        command: TunnelCommand::Eject { kind: GRENADIER },
    };
    let out = t.sim().tick() + 1;
    t.at(out, P1, eject).run_until(out);
    let player = PlayerCommand {
        player: P1,
        command: throw(&[unit], AWAY),
    };
    assert!(!carries(t.sim().object(unit).expect("out")), "still empty");
    assert_eq!(t.sim().validate(&player), Err(Reject::Requires(ObjectKind::Vault)));
}

/// Three Grenadiers in without their grenades, one Vault's two places: the first two in are served from the tick each
/// came in, and the third waits, its turn not begun, until the first's is over, then takes its place: rearmed 160
/// ticks after the first.
#[test]
fn with_both_places_taken_the_third_waits_its_turn() {
    let (mut t, units) = inside(true, 3, &[0, 1, 2]);
    let mut order = units.clone();
    order.sort_by_key(|&id| (since(&t, id), id));
    let came: Vec<Tick> = order.iter().map(|&id| since(&t, id)).collect();
    assert!(
        came[2] < came[0] + REARM - 1,
        "the third is in before the first is rearmed"
    );
    t.run_until(came[2]);
    assert!(!rearming(&t, order[2]), "the third waits");
    let done = rearmed(&mut t, &order[..1], came[0] + REARM + 10)[0];
    assert_eq!(done, came[0] + REARM - 1);
    assert!(!rearming(&t, order[2]) && !armed(&t, order[2]), "still waiting");
    let all = rearmed(&mut t, &order, came[0] + 3 * REARM);
    assert_eq!(
        all,
        [came[0] + REARM - 1, came[1] + REARM - 1, came[0] + 2 * REARM - 1],
        "the third in the first's place"
    );
}

/// A Grenadier that still carries its grenade, in first, takes no place: the two after it without theirs are served
/// at once, both rearmed in their 160th tick inside, and it never has a turn.
#[test]
fn one_that_carries_its_grenade_takes_no_place() {
    let (mut t, units) = inside(true, 3, &[1, 2]);
    let mut order = units.clone();
    order.sort_by_key(|&id| (since(&t, id), id));
    assert_eq!(order[0], units[0], "the carrier came in first");
    assert!(armed(&t, units[0]));
    let came: Vec<Tick> = order.iter().map(|&id| since(&t, id)).collect();
    let all = rearmed(&mut t, &order[1..], came[2] + REARM + 10);
    assert_eq!(all, [came[1] + REARM - 1, came[2] + REARM - 1]);
    assert!(armed(&t, units[0]) && !rearming(&t, units[0]));
}
