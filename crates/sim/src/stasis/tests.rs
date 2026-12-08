//! Stasis on one object (module docs): its targets and its last tick.

use glam::Vec2;

use super::*;
use crate::defs::ObjectKind;
use crate::ids::{ObjectId, PlayerId};
use crate::transport::Transport;

fn unit() -> Object {
    Object::new(ObjectId(1), ObjectKind::RifleLegionnaire, Some(PlayerId(1)), Vec2::ZERO)
}

#[test]
fn a_unit_in_stasis_or_in_a_transports_delay_is_no_target() {
    let mut o = unit();
    assert!(takes(&o).is_ok() && untouched(&o).is_ok() && !holds(&o));
    o.stasis = Some(10);
    assert!(holds(&o), "in stasis");
    assert_eq!(untouched(&o), Err(Reject::TargetInStasis), "already in stasis");
    o.stasis = None;
    o.transport = Some(Transport {
        caster: ObjectId(2),
        arrives: 10,
    });
    assert_eq!(takes(&o), Err(Reject::TargetBeingTransported), "in a delay");
}

/// Cast in tick 5 for 3 ticks: in stasis in ticks 5, 6 and 7, released at the end of 7.
#[test]
fn it_ends_with_the_tick_before_its_own() {
    let mut o = unit();
    assert!(!ends(&o, 7), "not in stasis");
    o.stasis = Some(8);
    assert!(!ends(&o, 5) && !ends(&o, 6));
    assert!(ends(&o, 7));
}
