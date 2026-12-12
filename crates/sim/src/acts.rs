//! Whether a unit can act ([`can_act`]): the one test of the states that shut it down for a while, each in its own
//! module. Not whether others may affect it: only stasis keeps that out (`crate::stasis::untouched`).

use crate::object::Object;

/// Whether `o` can act now: it isn't falling (`crate::paradrop`), in a Transport's delay (`crate::transport`), in
/// stasis (`crate::stasis`) nor disabled (`crate::disable`). One that can't runs no order (`orders::run`; it holds
/// those given meanwhile, `Object::holds_orders`), makes no move of its own (`movement::step`), attacks nothing
/// (`combat::step`), and takes no ability (`Sim::check_ability`).
#[inline]
pub fn can_act(o: &Object) -> bool {
    !crate::paradrop::falling(o)
        && !crate::transport::in_delay(o)
        && !crate::stasis::holds(o)
        && !crate::disable::holds(o)
}
