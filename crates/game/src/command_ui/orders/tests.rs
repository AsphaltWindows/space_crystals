use sc_sim::OrderKind;

use super::{Mark, ROWS};

/// Every kind of the sim's registry has exactly one row, and every row names one of its kinds.
#[test]
fn every_kind_has_one_row() {
    for spec in OrderKind::SPECS {
        let rows = ROWS.iter().filter(|row| row.kind == spec.name).count();
        assert_eq!(rows, 1, "{} has {rows} client rows", spec.name);
    }
    for row in ROWS {
        assert!(
            OrderKind::SPECS.iter().any(|spec| spec.name == row.kind),
            "the row {} names no order kind",
            row.kind
        );
    }
}

/// A row's mark has what it is drawn at in its kind's payload: an object for one around an object, a point or an
/// object for a Location.
#[test]
fn every_mark_has_its_place_in_the_payload() {
    for spec in OrderKind::SPECS {
        let row = ROWS.iter().find(|row| row.kind == spec.name).unwrap();
        let has = |ty: &str| spec.fields.iter().any(|field| field.ends_with(ty));
        let placed = match row.indicator.map(|look| look.mark) {
            Some(Mark::At) => has(": Vec2") || has(": Target"),
            Some(Mark::Around | Mark::Gathering(_)) => has(": ObjectId"),
            Some(Mark::Site(_)) | None => true,
        };
        assert!(
            placed,
            "{}'s mark has nothing to stand at in {:?}",
            spec.name, spec.fields
        );
    }
}

/// Lay Mine marks its point in the Move's green; a targeted vehicle deploy marks none (its ghost shows).
#[test]
fn lay_mine_marks_its_point_in_green_and_a_vehicle_deploy_marks_none() {
    use bevy::prelude::Vec2;
    use sc_sim::ObjectKind;

    let point = Vec2::new(100.0, 200.0);
    let look = super::row(OrderKind::LayMine(point)).indicator.expect("an indicator");
    assert!(matches!(look.mark, Mark::At));
    assert_eq!(look.color, crate::command_ui::indicators::MOVE_COLOR);
    let deploy = OrderKind::VehicleDeployAt {
        into: ObjectKind::Outpost,
        origin: sc_sim::TilePos::new(3, 4),
        orientation: Default::default(),
    };
    assert!(super::row(deploy).indicator.is_none());
}
