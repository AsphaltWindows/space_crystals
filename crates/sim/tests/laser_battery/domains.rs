//! The target domains (`factions/syndicate/units/laser_battery.md > Deploy (ability)`: mobile, ground only; deployed,
//! "**only target air units**").

use super::*;

/// Mobile, the Battery takes an Attack on a ground unit and refuses one on an aircraft (`Reject::CannotHit`: its laser
/// is at the ground); left to itself it fires at the ground and never at a Hornet beside it.
#[test]
fn mobile_it_cannot_target_an_aircraft() {
    let mut t = field(BATTERY, |b| {
        b.spawn(
            ObjectKind::Hornet,
            Some(P2),
            SpawnAt::Point(from_home(gu(5.0), gu(1.0))),
        )
        .spawn(ObjectKind::Factory, Some(P2), SpawnAt::Tile(TilePos::new(16, 13)))
    });
    let (hornet, factory) = (ObjectId(2), ObjectId(3));
    assert_eq!(gate(&t, order(attack(hornet), false)), Err(Reject::CannotHit(hornet)));
    assert_eq!(gate(&t, order(attack(factory), false)), Ok(()));
    t.debug_at(t.sim().tick() + 1, sc_sim::DebugCommand::SetAutoTargeting { on: true });
    t.run(200);
    assert!(surges_on(&t, hornet, HORNET_ARMOR).is_empty(), "never at the aircraft");
    assert!(!surges_on(&t, factory, ARMOR).is_empty(), "at the ground, by itself");
}

/// Deployed, it refuses a ground target (`Reject::CannotHit`) and takes an aircraft; given the Attack, it fires its
/// surges at the Hornet, 18.6 each (less its armour), and never at the Factory beside it, even left to itself.
#[test]
fn deployed_it_targets_only_air() {
    let mut t = field(DEPLOYED, |b| {
        b.spawn(
            ObjectKind::Hornet,
            Some(P2),
            SpawnAt::Point(from_home(gu(5.0), gu(1.0))),
        )
        .spawn(ObjectKind::Factory, Some(P2), SpawnAt::Tile(TilePos::new(16, 13)))
    });
    let (hornet, factory) = (ObjectId(2), ObjectId(3));
    assert_eq!(gate(&t, order(attack(factory), false)), Err(Reject::CannotHit(factory)));
    assert_eq!(gate(&t, order(attack(hornet), false)), Ok(()));
    give(&mut t, order(attack(hornet), false));
    let surges = until_surges(&mut t, hornet, HORNET_ARMOR, 1);
    assert!((surges[0].1 - 18.566_355).abs() < 1e-3, "18.6: {surges:?}");
    t.debug_at(t.sim().tick() + 1, sc_sim::DebugCommand::SetAutoTargeting { on: true });
    t.run(100);
    assert!(surges_on(&t, factory, ARMOR).is_empty(), "never at the ground");
}
