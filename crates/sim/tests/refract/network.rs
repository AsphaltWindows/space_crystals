//! Refract and the Tunnel Network (`systems/mechanics/refract.md > Rules`; `systems/mechanics/ability_cooldowns.md`):
//! entering ends a running Refract, so its unit comes out visible; its cooldown keeps running inside.

use sc_sim::defs::{TRANSIT_DELAY_TICKS, Tech};
use sc_sim::{DebugCommand, Faction, SpawnAt, TilePos, TunnelCommand};

use super::*;

/// Player 1's Tunnel.
const TUNNEL: ObjectId = ObjectId(1);
/// Player 1's Assault Bike, north of the Tunnel's entry path.
const RIDER: ObjectId = ObjectId(2);

/// Player 1 (the Syndicate, granted Refract) and player 2 (the GDO) on a flat 64 × 24 map, with player 1's Tunnel
/// ([`TUNNEL`]), unturned, on tiles (12, 10) to (15, 13), Side A north, at Tier 2 from tick 1, which a wheeled
/// vehicle comes out of (`factions/syndicate/units/assault_bike.md`), and player 1's Assault Bike ([`RIDER`]) spawned
/// in tick 1 facing east, north of its entry path and 160 su (its turn radius) west of the path's half on its side,
/// which it drives into (`network::EntryPath::walk_to`), auto-targeting off; run to tick 1.
fn game() -> TestSim {
    let mut t = ScenarioBuilder::new(&vec![".".repeat(64); 24].join("\n"))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Gdo)
        .spawn(ObjectKind::Tunnel, Some(P1), SpawnAt::Tile(TilePos::new(12, 10)))
        .start();
    t.without_auto_targeting();
    t.debug_at(1, DebugCommand::SetTier { id: TUNNEL, tier: 2 });
    t.spawn_unit_at(1, BIKE, P1, Vec2::new(664.0, 360.0));
    t.grant_at(1, P1, Tech::Refract);
    t.run_until(1);
    t
}

/// Sends [`RIDER`] in at `at`, runs until it is inside, at most 300 ticks, and returns the tick it came in.
fn drive_in(t: &mut TestSim, at: Tick) -> Tick {
    t.order_at(at, P1, &[RIDER], OrderKind::Enter(TUNNEL), false);
    t.run_until(at);
    while t.sim().held_unit(RIDER).is_none() {
        let (pos, orders) = (t.pos(RIDER.0), t.sim().object(RIDER).map(|o| o.orders.clone()));
        assert!(t.sim().tick() < at + 300, "it drives in: at {pos:?}, {orders:?}");
        t.step();
    }
    t.sim().held_unit(RIDER).expect("inside").since
}

/// Ejects [`RIDER`] at `at`, or as soon after as the transit delay allows, and runs until then.
fn eject(t: &mut TestSim, came: Tick, at: Tick) {
    let out = at.max(came + TRANSIT_DELAY_TICKS).max(t.sim().tick() + 1);
    let eject = Command::Tunnel {
        tunnel: TUNNEL,
        command: TunnelCommand::Eject { kind: BIKE },
    };
    t.at(out, P1, eject).run_until(out);
    assert!(t.sim().held_unit(RIDER).is_none(), "out");
}

/// An Assault Bike refracted in tick 2 and driven straight into the Tunnel: its Refract ends in the tick it enters
/// (`RefractEnd::Entered`), and it comes straight out visible.
#[test]
fn a_refracted_bike_driven_through_a_tunnel_comes_out_visible() {
    let mut t = game();
    t.ability_at(2, P1, &[RIDER], REFRACT);
    let came = drive_in(&mut t, 3);
    assert!(came < 2 + TIME - 1, "in before its Refract would end");
    assert_eq!(ends(&t), [(came, RIDER, RefractEnd::Entered)]);
    eject(&mut t, came, came);
    assert!(!refracted(&t, RIDER) && !hidden(&t, RIDER), "out visible");
}

/// An Assault Bike refracted in tick 2, then inside the network to tick 961: its cooldown ran out inside (the cast's
/// tick and 959 more), so out in tick 961, it may refract again in tick 962, at once.
#[test]
fn its_cooldown_runs_out_inside_the_network() {
    let mut t = game();
    t.ability_at(2, P1, &[RIDER], REFRACT);
    let came = drive_in(&mut t, 3);
    eject(&mut t, came, 2 + COOLDOWN - 1);
    assert_eq!(t.sim().tick(), 2 + COOLDOWN - 1, "out in tick 961");
    assert_eq!(
        validate(&t, P1, cast(&[RIDER])),
        Ok(()),
        "ready in tick {}",
        t.sim().tick() + 1
    );
}
