//! The Pilgrim's clicks (`factions/cults/units/pilgrim.md > On the runway`,
//! `factions/cults/units/pilgrim.md > Carrying`; `factions/cults/units/recruit.md > Right-Click Resolution`), the sim's
//! one rule: Land on an own Airstrip; Enter on an
//! own Pilgrim for the Cults' infantry (the gate refuses it unless it is docked); a Recruit's Enter on a damaged,
//! landed Pilgrim while it has room, its Repair once it is full, and D's Repair always.

use super::*;

const PILGRIM: ObjectKind = ObjectKind::Pilgrim;

fn caps(kind: ObjectKind) -> UnitCapabilities {
    UnitCapabilities::of(id(1), kind, &Modes::default())
}

/// An own Pilgrim (4) as the sim aims it: a carrier, damaged and landed (`repair`) or not, `full` or not.
fn pilgrim(repair: bool, full: bool) -> MapTarget {
    let mut target = on(CursorTarget::FriendlyObject(id(4)), true, Domain::Air);
    target.aimed = target.aimed.map(|aimed| Aimed {
        carrier: PILGRIM.def().unit.as_ref().and_then(|unit| unit.carries.as_ref()),
        repair: repair.then_some(PILGRIM),
        full,
        ..aimed
    });
    target
}

#[test]
fn a_pilgrim_lands_on_an_own_airstrip() {
    let mut airstrip = on(CursorTarget::FriendlyObject(id(5)), true, Domain::Ground);
    airstrip.aimed = airstrip.aimed.map(|aimed| Aimed { runway: true, ..aimed });
    let land = Some(Resolved::Order(OrderKind::Land(id(5))));
    assert_eq!(object_right_click(caps(PILGRIM), &airstrip), land);
    let moved = Some(Resolved::Order(OrderKind::Move(Target::Object(id(5)))));
    assert_eq!(
        object_right_click(caps(ObjectKind::Sparrow), &airstrip),
        moved,
        "a Sparrow never lands"
    );
}

#[test]
fn cults_infantry_enter_an_own_pilgrim_and_others_follow_it() {
    let enter = Some(Resolved::Order(OrderKind::Enter(id(4))));
    for kind in [
        ObjectKind::Militant,
        ObjectKind::Recruit,
        ObjectKind::Gunner,
        ObjectKind::Disciple,
    ] {
        assert_eq!(
            object_right_click(caps(kind), &pilgrim(false, false)),
            enter,
            "{kind:?}"
        );
    }
    let follow = Some(Resolved::Order(OrderKind::Move(Target::Object(id(4)))));
    assert_eq!(
        object_right_click(caps(ObjectKind::Seeker), &pilgrim(false, false)),
        follow
    );
}

#[test]
fn recruits_enter_a_damaged_pilgrim_while_it_has_room_and_repair_it_once_it_is_full() {
    let recruit = caps(ObjectKind::Recruit);
    let order = |kind| Some(Resolved::Order(kind));
    assert_eq!(
        object_right_click(recruit, &pilgrim(true, false)),
        order(OrderKind::Enter(id(4)))
    );
    assert_eq!(
        object_right_click(recruit, &pilgrim(true, true)),
        order(OrderKind::Repair(id(4)))
    );
    // D, Repair, always repairs a damaged one.
    for full in [false, true] {
        assert_eq!(
            target_order(PanelCommand::Repair, &pilgrim(true, full)),
            Some(OrderKind::Repair(id(4)))
        );
    }
    // Undamaged, or in the air (the sim aims no repair there): D takes no target.
    assert_eq!(target_order(PanelCommand::Repair, &pilgrim(false, false)), None);
}
