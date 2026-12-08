//! The Transport (`factions/colonists/units/transporter.md > Transport`): a targeted unit cast
//! (`OnUnitEffect::Transport`, `sim/cast_on.rs`) that freezes its target for its delay (`OnUnitDef::time`), then
//! brings it to its caster.
//!
//! - **The targets**: any of the caster's own units but the caster, one already in a Transport's delay
//!   ([`in_delay`]) and one whose vehicle deploy is under way (`crate::vehicle_deploy::is_deploying`) ([`takes`]).
//! - **The delay** ([`Transport`], `Object::transport`): from the cast to its tick, the target neither moves nor turns
//!   (`movement`; nor does another aircraft push it, `movement::air`) nor attacks (`combat::step`): its orders end at
//!   the cast, as its attack sequence but for a cooldown or a reload, which run on (`Sim::freeze`). Orders given to
//!   it meanwhile are held (`Object::holds_orders`; `orders::run` runs none) and start the tick after it arrives, and
//!   the gate gives it no ability (`Sim::check_ability`). Not stopped: a Weapon Conversion under way
//!   (`crate::toggle`), its reloads, the damage it takes.
//! - **The arrival** (`Sim::step_transports`, in the economy phase): at its caster's position then, an aircraft in
//!   the air beside it, a ground unit on the ground below it, else at the nearest spot where it fits, as a Paradrop's
//!   landing spot (`sim/holding/drops.rs`, `nearest_spot`); with `SimEvent::Transported`.
//! - **Interrupted**: its caster gone from the map, it stays where it is, idle: at once on its caster's removal
//!   ([`TransportCapability`]'s `forget`), and whatever took the caster off the map, in the next arrivals' check
//!   (`Sim::step_transports`). Gone itself, the transport goes with it.
//! - The caster isn't held: each cast is its own, and its transports run side by side.

use serde::{Deserialize, Serialize};

use crate::hash::{StateHash, StateHasher};
use crate::ids::ObjectId;
use crate::object::Object;
use crate::sim::capabilities as cap;
use crate::units::Tick;

/// A unit in a Transport's delay (module docs): who cast it, and the tick it arrives in.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Transport {
    pub caster: ObjectId,
    pub arrives: Tick,
}

impl StateHash for Transport {
    fn hash(&self, h: &mut StateHasher) {
        self.caster.hash(h);
        self.arrives.hash(h);
    }
}

/// Whether `o` is in a Transport's delay (module docs).
#[inline]
pub fn in_delay(o: &Object) -> bool {
    o.transport.is_some()
}

/// Whether a Transport by `caster` may take `target`, one of its owner's units (module docs).
pub(crate) fn takes(caster: ObjectId, target: &Object) -> bool {
    target.id != caster && !in_delay(target) && !crate::vehicle_deploy::is_deploying(target)
}

/// `Object::transport` as a capability (`crate::sim::capabilities`): set only during a delay.
pub(crate) struct TransportCapability;

impl cap::Capability for TransportCapability {
    fn tags(&self) -> &'static [u8] {
        &[41]
    }

    fn hash(&self, o: &cap::Object, h: &mut cap::StateHasher) {
        cap::tagged(h, 41, &o.transport);
    }

    /// Its caster gone, the transport fails: the unit stays where it is, idle (module docs).
    fn forget(&self, o: &mut cap::Object, gone: &cap::Gone) {
        if o.transport.is_some_and(|transport| gone.is(transport.caster)) {
            o.transport = None;
            if let Some(orders) = &mut o.orders {
                orders.current = None;
                orders.queue.clear();
            }
        }
    }
}
