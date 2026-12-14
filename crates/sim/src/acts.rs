//! Whether a unit can act ([`can_act`]): the one test of the states that shut it down for a while, each in its own
//! module. Not whether others may affect it: only stasis keeps that out (`crate::stasis::untouched`). And whether a
//! process of its under way holds where it is ([`held`]).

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
        && !crate::disabled::holds(o)
}

/// Whether `o`'s process under way holds where it is: it is in stasis (`crate::stasis`) or disabled (`crate::disable`;
/// `systems/mechanics/disable.md > Rules`, A process under way pauses). Its deploy, undeploy, burrow or surface
/// (`vehicle_deploy::step`) and its transformation (`Sim::step_transforms`) hold their frames; as a carrier it takes no
/// passenger in (`Sim::board`), sends none for (`Sim::step_loads`) and lets none out (`Sim::step_unloads`); it relays
/// nothing (`relay::step`). Each goes on from where it was once neither holds. Only stasis also holds its clocks
/// (`crate::stasis`): a disabled unit's buffs, cooldowns, reloads and energy run on.
#[inline]
pub fn held(o: &Object) -> bool {
    crate::stasis::holds(o) || crate::disabled::holds(o)
}
