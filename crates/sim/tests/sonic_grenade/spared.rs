//! The units a burst spares though in its circle (`factions/syndicate/units/guard.md > Sonic Grenade (ability)`):
//! one in stasis, which nothing affects (`systems/mechanics/stasis.md`), and one inside the Tunnel Network, off the
//! map, as one inside a building or a carrier is.

use sc_sim::defs::OnUnitEffect;
use sc_sim::network::Place;
use sc_sim::{Ability, Faction, SpawnAt, TilePos};

use super::*;

/// Player 1's Shield Battery (4), north of the point, with its 100 energy by tick 2185, holds player 2's Grenadier (2)
/// at the point in stasis by tick 2201, its cabin turned to it; the burst of a grenade thrown at the point in tick 2202
/// spares it, and slows player 2's Guard (3) beside it, 1 su off it.
#[test]
fn a_unit_in_stasis_is_spared() {
    let (grenadier, guard) = (ObjectId(2), ObjectId(3));
    let mut t = game(&[
        (GRENADIER, P2, AT),
        (GUARD, P2, AT + Vec2::new(0.0, 42.0)),
        (ObjectKind::ShieldBattery, P1, AT - Vec2::new(0.0, 150.0)),
    ]);
    let battery = ObjectId(4);
    let stasis = Command::Ability {
        units: vec![battery],
        ability: Ability::CastOn {
            spell: OnUnitEffect::Stasis,
            target: grenadier,
        },
    };
    t.at(2185, P1, stasis).at(2202, P1, throw(&[THROWER], AT));
    t.run_until(2201);
    assert!(
        sc_sim::stasis::holds(t.sim().object(grenadier).expect("alive")),
        "in stasis"
    );
    let burst = until_burst(&mut t);
    assert!(
        sc_sim::stasis::holds(t.sim().object(grenadier).expect("alive")),
        "still in stasis"
    );
    assert_eq!(buffs(&t, grenadier), [], "in stasis");
    assert_eq!(buffs(&t, guard), slowed(burst + SLOW));
}

/// On 30 × 22 open tiles, player 1's Tier 1 Tunnel (1) on tiles (12, 10) to (15, 13), its entry path's spot at (866,
/// 640) (as in `tests/grenadier.rs`). Player 1's Guard (2) throws at (866, 600), 240 su south of it, once its
/// other Guard (3) has walked in, held in the Tunnel Network; its third (4), 40 su from the point, is slowed, the
/// one held isn't. Player 1's Vault (5) stands on tiles (0, 0) to (1, 1).
#[test]
fn a_unit_inside_the_tunnel_network_is_spared() {
    let spot = Vec2::new(866.0, 600.0);
    let map = vec![".".repeat(30); 22].join("\n");
    let mut t = ScenarioBuilder::new(&map)
        .faction(P1, Faction::Syndicate)
        .spawn(ObjectKind::Tunnel, Some(P1), SpawnAt::Tile(TilePos::new(12, 10)))
        .start();
    let (tunnel, thrower, inside, outside) = (ObjectId(1), ObjectId(2), ObjectId(3), ObjectId(4));
    t.without_auto_targeting()
        .spawn_unit_at(1, GUARD, P1, spot - Vec2::new(0.0, 240.0))
        .spawn_unit_at(1, GUARD, P1, Vec2::new(866.0, 580.0))
        .spawn_unit_at(1, GUARD, P1, spot + Vec2::new(-40.0, 0.0))
        .debug_at(1, vault(TilePos::new(0, 0)))
        .order_at(2, P1, &[inside], OrderKind::Enter(tunnel), false);
    t.run_until(2);
    for _ in 0..200 {
        if t.sim().held_unit(inside).is_some() {
            break;
        }
        t.step();
    }
    let held = t.sim().held_unit(inside).expect("walked in in 200 ticks");
    assert_eq!(held.place, Place::Network);
    let next = t.sim().tick() + 1;
    t.at(next, P1, throw(&[thrower], spot));
    let burst = until_burst(&mut t);
    assert_eq!(buffs(&t, outside), slowed(burst + SLOW));
    let held = t.sim().held_unit(inside).expect("still inside");
    assert!(held.object.buffs.is_empty(), "spared: {:?}", held.object.buffs);
}
