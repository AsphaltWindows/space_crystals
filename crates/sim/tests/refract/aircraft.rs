//! Refract on the Syndicate's aircraft (`factions/syndicate/units/phantom.md > Refract (ability)`,
//! `factions/syndicate/units/specter.md > Refract (ability)`): hidden as the Assault Bike is, ended by the Phantom's
//! laser and the Specter's bomb drop at their Firing, revealed by a detector, refused at a Tier 3 Tunnel's air doors
//! (`defs::OnSelfDef::flying_only`, `Reject::AtAirDoor`) and ended by entering the network.

use sc_sim::defs::{TRANSIT_DELAY_TICKS, Tech};
use sc_sim::network::door_lift;
use sc_sim::{DebugCommand, Faction, SpawnAt, TilePos, TunnelCommand};

use super::*;

const PHANTOM: ObjectKind = ObjectKind::Phantom;
const SPECTER: ObjectKind = ObjectKind::Specter;

/// Player 1's Phantom at [`AT`], refracted in tick 2, its Attack on player 2's Guard 3 grid units off given in tick
/// 3: hidden from player 2 (whose Guard may not attack it) while it aims, its Refract ends in the tick its laser
/// reaches Firing, and the Guard may attack it then.
#[test]
fn a_refracted_phantom_is_hidden_and_its_first_laser_shot_ends_it_at_the_firing() {
    let guard = ObjectId(2);
    let mut t = game(&[(PHANTOM, P1, AT), (ObjectKind::Guard, P2, EAST)], true, false);
    t.ability_at(2, P1, &[UNIT], REFRACT).at(3, P1, attack(UNIT, guard));
    t.run_until(2);
    assert!(refracted(&t, UNIT) && hidden(&t, UNIT), "hidden from player 2");
    let fired = loop {
        assert!(
            t.sim().tick() < 2 + TIME - 1,
            "it fires while refracted\n{}",
            t.ascii(None)
        );
        if !refracted(&t, UNIT) {
            break t.sim().tick();
        }
        assert!(validate(&t, P2, attack(guard, UNIT)).is_err(), "untargetable");
        t.step();
    };
    assert_eq!(ends(&t), [(fired, UNIT, RefractEnd::Fired)]);
    let phase = (t.sim().object(UNIT).and_then(|o| o.attack.as_ref())).and_then(|a| a.phase);
    assert!(
        matches!(phase, Some(AttackPhase::Firing { .. } | AttackPhase::FiringAt { .. })),
        "firing in tick {fired}: {phase:?}"
    );
    assert!(!hidden(&t, UNIT));
    assert_eq!(validate(&t, P2, attack(guard, UNIT)), Ok(()));
}

/// The Specter's bombing ground 8 grid units east of it.
const BOMBED: Vec2 = Vec2::new(800.0, 320.0);

/// Player 1's Specter, 9 grid units west of player 2's deployed Laser Battery (which targets only air units; Range 8),
/// refracted in tick 2 and sent in tick 3 to bomb the ground beside the Battery, auto-targeting on: it flies into the
/// Battery's Range unseen, never hit and never a target player 2 may attack, until its drop's Firing ends its Refract:
/// visible from then, the bomb launched from a visible Specter.
#[test]
fn a_refracted_specter_flies_over_anti_air_unseen_and_its_bomb_drop_reveals_it() {
    let battery = ObjectId(2);
    let at = Vec2::new(256.0, 320.0);
    let mut t = game(
        &[
            (SPECTER, P1, at),
            (ObjectKind::LaserBatteryDeployed, P2, at + Vec2::new(576.0, 64.0)),
        ],
        true,
        true,
    );
    let order = Command::Order {
        units: vec![UNIT],
        kind: OrderKind::AttackGround(BOMBED),
        queue: false,
    };
    t.ability_at(2, P1, &[UNIT], REFRACT).at(3, P1, order);
    t.run_until(3);
    let hit =
        |t: &TestSim| (t.events().iter()).any(|(_, e)| matches!(*e, SimEvent::Hit { target, .. } if target == UNIT));
    let mut within_range = false;
    let dropped = loop {
        assert!(
            t.sim().tick() < 2 + TIME - 1,
            "it drops while refracted\n{}",
            t.ascii(None)
        );
        if !refracted(&t, UNIT) {
            break t.sim().tick();
        }
        within_range |= t.pos(UNIT.0).distance(t.pos(battery.0)) < 8.0 * 64.0;
        assert!(hidden(&t, UNIT) && !hit(&t), "unseen, unhit");
        assert!(validate(&t, P2, attack(battery, UNIT)).is_err(), "untargetable");
        t.step();
    };
    assert!(within_range, "it flew within the Battery's Range");
    assert_eq!(ends(&t), [(dropped, UNIT, RefractEnd::Fired)]);
    assert!(!hidden(&t, UNIT), "visible from its drop");
    assert_eq!(validate(&t, P2, attack(battery, UNIT)), Ok(()));
    let launch = |t: &TestSim| {
        (t.events().iter()).find_map(|(tick, e)| match *e {
            SimEvent::ProjectileLaunched { shooter, .. } if shooter == UNIT => Some(*tick),
            _ => None,
        })
    };
    while launch(&t).is_none() {
        assert!(t.sim().tick() < dropped + 10, "it launches its bomb");
        t.step();
    }
    let launch = launch(&t);
    assert!(
        launch.is_some_and(|tick| tick >= dropped),
        "the bomb falls from a visible Specter: {launch:?}"
    );
}

/// Player 1's two Specters, refracted in tick 2, one 2 grid units from player 2's Prism (a detector: 5 grid units),
/// the other 12 off: the near one is revealed to player 2, the far one stays hidden.
#[test]
fn an_enemy_prism_reveals_a_refracted_specter_within_its_detection() {
    let (near, far) = (UNIT, ObjectId(2));
    let mut t = game(
        &[
            (SPECTER, P1, AT),
            (SPECTER, P1, AT + Vec2::new(640.0, 0.0)),
            (ObjectKind::Prism, P2, AT - Vec2::new(128.0, 0.0)),
        ],
        true,
        false,
    );
    t.ability_at(2, P1, &[near, far], REFRACT).run_until(3);
    assert!(refracted(&t, near) && refracted(&t, far));
    assert!(!hidden(&t, near), "revealed by the Prism");
    assert!(hidden(&t, far), "beyond the Prism's detection");
}

/// Player 1's Tunnel.
const TUNNEL: ObjectId = ObjectId(1);
/// Player 1's aircraft, spawned in tick 1 at (500, 500).
const CRAFT: ObjectId = ObjectId(2);

/// Player 1 (granted Refract) and player 2, both the Syndicate, on a flat 40 × 24 map, with player 1's Tunnel
/// ([`TUNNEL`]), unturned, on tiles (12, 10) to (15, 13), at Tier 3 from tick 1 (its air entry door west of its
/// centre, its exit east), and player 1's `kind` ([`CRAFT`]) spawned in tick 1 at `at`, auto-targeting off; run to
/// tick 1.
fn hangar(kind: ObjectKind, at: Vec2) -> TestSim {
    let mut t = ScenarioBuilder::new(&vec![".".repeat(40); 24].join("\n"))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Syndicate)
        .spawn(ObjectKind::Tunnel, Some(P1), SpawnAt::Tile(TilePos::new(12, 10)))
        .start();
    t.without_auto_targeting();
    t.debug_at(1, DebugCommand::SetTier { id: TUNNEL, tier: 3 });
    t.spawn_unit_at(1, kind, P1, at);
    t.grant_at(1, P1, Tech::Refract);
    t.run_until(1);
    t
}

/// Whether [`CRAFT`] descends into or rises out of an air door now.
fn at_door(t: &TestSim) -> bool {
    t.sim().object(CRAFT).is_some_and(|o| door_lift(o).is_some())
}

/// Runs until [`CRAFT`], on its Enter, is inside, at most 600 ticks, checking the gate on its cast in each tick: allowed
/// while it flies, refused at the air entry door (`Reject::AtAirDoor`); returns the tick it went in and the ticks of
/// its descent.
fn fly_in(t: &mut TestSim) -> (Tick, u32) {
    let mut descent = 0;
    while t.sim().held_unit(CRAFT).is_none() {
        assert!(t.sim().tick() < 600, "it goes in: at {:?}", t.pos(CRAFT.0));
        let door = at_door(t);
        let want = if door { Err(Reject::AtAirDoor) } else { Ok(()) };
        assert_eq!(validate(t, P1, cast(&[CRAFT])), want, "tick {}", t.sim().tick());
        descent += u32::from(door);
        t.step();
    }
    (t.sim().held_unit(CRAFT).expect("inside").since, descent)
}

/// Ejects [`CRAFT`] of `kind` past the transit delay after `came`, and runs until it is out.
fn eject(t: &mut TestSim, kind: ObjectKind, came: Tick) {
    let out = (came + TRANSIT_DELAY_TICKS).max(t.sim().tick() + 1);
    let eject = Command::Tunnel {
        tunnel: TUNNEL,
        command: TunnelCommand::Eject { kind },
    };
    t.at(out, P1, eject).run_until(out);
    assert!(t.sim().held_unit(CRAFT).is_none(), "out");
}

/// `kind`, ordered into the Tier 3 Tunnel in tick 2: its cast is allowed as it flies to the air entry door, refused
/// through its descent; ejected, refused through its rise out of the exit door, and allowed once it flies, where it
/// refracts.
fn refused_at_the_air_doors(kind: ObjectKind) {
    let mut t = hangar(kind, Vec2::new(500.0, 500.0));
    t.order_at(2, P1, &[CRAFT], OrderKind::Enter(TUNNEL), false);
    t.run_until(2);
    let (came, descent) = fly_in(&mut t);
    assert!(descent > 0, "it descended");
    eject(&mut t, kind, came);
    let mut rise = 0;
    while at_door(&t) {
        assert!(rise < 100, "it rises out");
        assert_eq!(validate(&t, P1, cast(&[CRAFT])), Err(Reject::AtAirDoor), "rising");
        rise += 1;
        t.step();
    }
    assert!(rise > 0, "it rose");
    assert_eq!(validate(&t, P1, cast(&[CRAFT])), Ok(()), "flying");
    let now = t.sim().tick() + 1;
    t.ability_at(now, P1, &[CRAFT], REFRACT).run_until(now);
    assert!(refracted(&t, CRAFT) && hidden(&t, CRAFT));
}

#[test]
fn a_specter_s_cast_is_refused_while_it_descends_and_rises_at_the_air_doors() {
    refused_at_the_air_doors(SPECTER);
}

#[test]
fn a_phantom_s_cast_is_refused_while_it_descends_and_rises_at_the_air_doors() {
    refused_at_the_air_doors(PHANTOM);
}

/// A Phantom refracted in tick 2, 2 grid units west of the Tunnel's air entry door, and ordered in in tick 3: still
/// refracted as it descends, its Refract ends in the tick it goes in (`RefractEnd::Entered`), and it comes out visible.
#[test]
fn a_refracted_phantom_landing_in_a_tier_3_tunnel_comes_out_visible() {
    let mut t = hangar(PHANTOM, Vec2::new(716.0, 768.0));
    t.ability_at(2, P1, &[CRAFT], REFRACT);
    t.order_at(3, P1, &[CRAFT], OrderKind::Enter(TUNNEL), false);
    t.run_until(3);
    let mut descended_refracted = false;
    while t.sim().held_unit(CRAFT).is_none() {
        assert!(t.sim().tick() < 2 + TIME - 1, "in before its Refract would end");
        descended_refracted |= at_door(&t) && refracted(&t, CRAFT);
        t.step();
    }
    assert!(descended_refracted, "refracted as it descends");
    let came = t.sim().held_unit(CRAFT).expect("inside").since;
    assert_eq!(ends(&t), [(came, CRAFT, RefractEnd::Entered)]);
    eject(&mut t, PHANTOM, came);
    assert!(!refracted(&t, CRAFT) && !hidden(&t, CRAFT), "out visible");
}
