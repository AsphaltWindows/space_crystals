//! Structures work with no power (`core/arena.md > Setup`, What can be placed): complete and working, powered where
//! power applies; a Laser Turret still fires only inside a placed Tunnel's area of its side.

use super::*;
use sc_sim::{OrderKind, SimEvent};

/// Whether a `kind` turret of `faction` on tile (32, 32) fires at a Peacekeeper on Hold 3 tiles east in 120 ticks,
/// with a Tunnel of its side to its north (area x 30 to 37, y 25 to 32) if `tunnel`.
fn turret_fires(kind: ObjectKind, faction: Faction, power_free: bool, tunnel: bool) -> bool {
    let mut objects = vec![structure(kind, 32, 32)];
    if tunnel {
        objects.push(structure(ObjectKind::Tunnel, 32, 27));
    }
    let scenario = fight(
        side(faction, objects),
        side(
            Faction::Gdo,
            vec![unit(ObjectKind::Peacekeeper, 35.0 * 64.0, 32.5 * 64.0)],
        ),
    );
    let mut t = started_without(scenario, |c| c.power_free = power_free);
    let peacekeeper = id_of(t.sim(), ObjectKind::Peacekeeper);
    t.order_at(1, P2, &[peacekeeper], OrderKind::Hold, false);
    t.run_until(120);
    let turret = id_of(t.sim(), kind);
    t.events()
        .iter()
        .any(|(_, e)| matches!(e, SimEvent::Attacked { attacker, .. } | SimEvent::Hit { attacker, .. } if *attacker == turret))
}

#[test]
fn a_missile_turret_fires_with_no_generator() {
    assert!(turret_fires(ObjectKind::MissileTurret, Faction::Gdo, true, false));
}

#[test]
fn a_missile_turret_needs_power_without_the_flag() {
    assert!(!turret_fires(ObjectKind::MissileTurret, Faction::Gdo, false, false));
}

/// The Laser Turret needs a parent Tunnel (`core/arena.md > Setup`, What can be placed): without a Tunnel of its side
/// it doesn't fire in the fight.
#[test]
fn a_laser_turret_without_a_tunnel_does_not_fire() {
    assert!(!turret_fires(ObjectKind::LaserTurret, Faction::Syndicate, true, false));
}

/// With a Tunnel whose area encloses it, it fires with no power plant.
#[test]
fn a_laser_turret_inside_a_tunnels_area_fires_with_no_power() {
    assert!(turret_fires(ObjectKind::LaserTurret, Faction::Syndicate, true, true));
}

/// A GDO Bunker holding two Rocketmen and a Syndicate Laser Turret in range of each other, with no power plant and
/// a Tunnel enclosing the turret (`core/arena.md > Setup`), both fire.
#[test]
fn a_bunker_and_a_laser_turret_fire_at_each_other_with_no_power() {
    let mut bunker = structure(ObjectKind::Bunker, 28, 32);
    bunker.occupants = vec![
        sc_sim::ArenaOccupant::new(ObjectKind::Rocketman),
        sc_sim::ArenaOccupant::new(ObjectKind::Rocketman),
    ];
    let mut t = started(fight(
        side(Faction::Gdo, vec![bunker]),
        side(
            Faction::Syndicate,
            vec![
                structure(ObjectKind::LaserTurret, 33, 32),
                structure(ObjectKind::Tunnel, 33, 27),
            ],
        ),
    ));
    let (laser, bunker) = (
        id_of(t.sim(), ObjectKind::LaserTurret),
        id_of(t.sim(), ObjectKind::Bunker),
    );
    t.run_until(200);
    // Either may be gone by now, so the shooters are told by id: the Bunker's occupants are neither of the two.
    let attackers: Vec<ObjectId> = t
        .events()
        .iter()
        .filter_map(|(_, e)| match e {
            SimEvent::Attacked { attacker, .. } | SimEvent::Hit { attacker, .. } => Some(*attacker),
            _ => None,
        })
        .collect();
    assert!(attackers.contains(&laser), "the Laser Turret fires");
    assert!(
        attackers.iter().any(|&a| a != laser && a != bunker),
        "the Bunker's occupants fire"
    );
}
