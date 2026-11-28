//! Amplify as an ability (`factions/syndicate/units/laser_battery.md > Amplify (ability)`): it "isn't an order", so it
//! neither fires nor drops the unit's orders, and only a unit with surges has it.

use super::*;

/// Amplify given to a Battery driving to a point, or attacking, leaves its current order and its queue as they were
/// and fires nothing by itself: the mark waits for the next surge.
#[test]
fn amplify_neither_fires_nor_drops_the_orders() {
    let mut t = against_a_factory(BATTERY);
    let goal = from_home(0.0, gu(5.0));
    give(&mut t, order(move_to(goal), false));
    give(&mut t, order(deploy(), true));
    let orders = (current(&t), queued(&t));
    assert_eq!(orders, (Some(move_to(goal)), vec![deploy()]));
    give(&mut t, amplify());
    assert_eq!((current(&t), queued(&t)), orders, "kept");
    assert!(object(&t, UNIT).amplified);
    assert_eq!(charge(&t), 100.0, "nothing fired: the battery is full");
    t.run(5);
    assert!(surges_on(&t, TARGET, ARMOR).is_empty());
    assert!(dropped(&t).is_empty());
}

/// The gate refuses Amplify to a unit whose attack has no surges (`Reject::LacksAbility`), a Guard, and takes it for a
/// Battery of either type.
#[test]
fn only_a_unit_with_a_surge_has_amplify() {
    let t = field(BATTERY, |b| {
        b.spawn(ObjectKind::Guard, Some(P1), SpawnAt::Point(from_home(0.0, gu(3.0))))
            .spawn(DEPLOYED, Some(P1), SpawnAt::Point(from_home(0.0, gu(-3.0))))
    });
    let amplify = |n: u32| Command::Ability {
        units: vec![ObjectId(n)],
        ability: Ability::Amplify,
    };
    assert_eq!(gate(&t, amplify(2)), Err(Reject::LacksAbility));
    assert_eq!(gate(&t, amplify(1)), Ok(()));
    assert_eq!(gate(&t, amplify(3)), Ok(()));
}
