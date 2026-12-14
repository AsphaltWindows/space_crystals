//! The state's clock (module docs): it runs out after its time, a tick an economy phase, and stands still in stasis.

use std::collections::BTreeMap;

use glam::Vec2;

use super::{RefractEnd, end, holds, start, step};
use crate::defs::ObjectKind;
use crate::events::SimEvent;
use crate::ids::{ObjectId, PlayerId};
use crate::object::Object;
use crate::vision::Hiding;

const BIKE: ObjectId = ObjectId(1);

fn bike() -> BTreeMap<ObjectId, Object> {
    let o = Object::new(BIKE, ObjectKind::AssaultBike, Some(PlayerId(1)), Vec2::ZERO);
    BTreeMap::from([(BIKE, o)])
}

#[test]
fn it_lasts_its_time_then_ends_with_an_event() {
    let mut objects = bike();
    let mut events = Vec::new();
    start(objects.get_mut(&BIKE).unwrap(), 3, &mut events);
    assert_eq!(events, [SimEvent::Refracted { unit: BIKE }]);
    events.clear();
    for _ in 0..2 {
        step(&mut objects, &mut events);
        assert!(holds(&objects[&BIKE]));
    }
    step(&mut objects, &mut events);
    assert!(!holds(&objects[&BIKE]));
    let why = RefractEnd::Time;
    assert_eq!(events, [SimEvent::RefractEnded { unit: BIKE, why }]);
}

#[test]
fn it_stands_still_in_stasis() {
    let mut objects = bike();
    let mut events = Vec::new();
    start(objects.get_mut(&BIKE).unwrap(), 1, &mut events);
    objects.get_mut(&BIKE).unwrap().stasis = Some(10);
    for _ in 0..5 {
        step(&mut objects, &mut events);
    }
    assert_eq!(objects[&BIKE].refract, Some(1));
    objects.get_mut(&BIKE).unwrap().stasis = None;
    step(&mut objects, &mut events);
    assert!(!holds(&objects[&BIKE]));
}

#[test]
fn it_hides_its_unit_from_every_other_player_until_it_ends() {
    let mut objects = bike();
    let mut events = Vec::new();
    let o = objects.get_mut(&BIKE).unwrap();
    assert_eq!(Hiding::own(o).hidden_by(), None);
    start(o, 5, &mut events);
    assert!(Hiding::own(o).hides_from(PlayerId(2)));
    assert!(!Hiding::own(o).hides_from(PlayerId(1)));
    end(o, RefractEnd::Fired, &mut events);
    assert_eq!(Hiding::own(o).hidden_by(), None);
    // Ending it again is nothing.
    end(o, RefractEnd::Fired, &mut events);
    assert_eq!(events.len(), 2);
}
