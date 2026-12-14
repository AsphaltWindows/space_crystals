//! Aircraft armour following Reinforced Airframes (`factions/gdo/structures/propulsion_labs.md > Research > Reinforced
//! Airframes`: per level, the Hornet's, the Dragonfly's and the Supply Chopper's own PointArmor and FullArmor).

use super::*;

/// A Hornet, a Dragonfly, a Supply Chopper and a Peacekeeper; Reinforced Airframes 1 completes, and the Hornet reads
/// 2 / 3 (was 1 / 1), the Dragonfly 2 / 2, the Chopper 1 / 1 more than before; the Peacekeeper, infantry, is unchanged.
#[test]
fn reinforced_airframes_1_raises_each_aircrafts_armour_by_its_own_amounts() {
    let mut t = started(gdo());
    let at = |x: f32| SpawnAt::Point(Vec2::new(x, 1200.0));
    let hornet = spawn(&mut t, ObjectKind::Hornet, P1, at(1000.0));
    let dragonfly = spawn(&mut t, ObjectKind::Dragonfly, P1, at(1300.0));
    let chopper = spawn(&mut t, ObjectKind::SupplyChopper, P1, at(1600.0));
    let peacekeeper = spawn(&mut t, ObjectKind::Peacekeeper, P1, at(1900.0));
    let plain = Armor { point: 1.0, full: 1.0 };
    assert_eq!((armor(&t, hornet), armor(&t, dragonfly)), (plain, plain));
    let (chopper_before, peacekeeper_before) = (armor(&t, chopper), armor(&t, peacekeeper));

    grant(&mut t, Tech::ReinforcedAirframesL1);
    assert_eq!(armor(&t, hornet), Armor { point: 2.0, full: 3.0 });
    assert_eq!(armor(&t, dragonfly), Armor { point: 2.0, full: 2.0 });
    let chopper_after = Armor {
        point: chopper_before.point + 1.0,
        full: chopper_before.full + 1.0,
    };
    assert_eq!(armor(&t, chopper), chopper_after);
    assert_eq!(
        armor(&t, peacekeeper),
        peacekeeper_before,
        "infantry follow Field Armor"
    );
}
