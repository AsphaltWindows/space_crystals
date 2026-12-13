//! The right-click on an own Carrier (`factions/colonists/units/carrier.md > Carrying Talons`), the sim's one rule: a
//! Talon's is Enter, full or not (a Talon at a full Carrier follows it and boards once a place is free); another
//! unit's, which can't board, is its usual right-click on it, Follow.

use super::*;

const CARRIER: ObjectKind = ObjectKind::Carrier;

fn caps(kind: ObjectKind) -> UnitCapabilities {
    UnitCapabilities::of(id(1), kind, &Modes::default())
}

/// An own Carrier (4) as the sim aims it, `full` or not.
fn carrier(full: bool) -> MapTarget {
    let mut target = on(CursorTarget::FriendlyObject(id(4)), true, Domain::Air);
    target.aimed = target.aimed.map(|aimed| Aimed {
        carrier: CARRIER.def().unit.as_ref().and_then(|unit| unit.carries.as_ref()),
        full,
        ..aimed
    });
    target
}

#[test]
fn a_talon_enters_an_own_carrier_and_a_lancer_follows_it() {
    for full in [false, true] {
        assert_eq!(
            object_right_click(caps(ObjectKind::Talon), &carrier(full)),
            Some(Resolved::Order(OrderKind::Enter(id(4)))),
            "full: {full}"
        );
    }
    assert_eq!(
        object_right_click(caps(ObjectKind::Lancer), &carrier(false)),
        Some(Resolved::Order(OrderKind::Move(Target::Object(id(4)))))
    );
}
