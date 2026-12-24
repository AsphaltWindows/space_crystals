//! The Shroud order's behaviour (`OrderKind::Shroud`; `factions/cults/units/disciple.md > Spells > Shroud`). The cloud
//! of a unit that channels is `crate::shroud`'s, from the units this phase leaves channelling (`super::update`).
//!
//! - **It stands**: the order's start stops the unit, as every order's but a Move to a point does
//!   (`super::run::start`), and nothing gives it a goal while it channels, so it stays Stationary where it stood. With
//!   an order it never yields (`movement::yielding::can_yield`: no active command).
//! - **The drain** is the order's, each tick from its first ([`run`]): 5 energy per second, its type's Shroud's
//!   (`defs::ShroudDef::drain`), 10,240 of `Object::energy`'s units a tick (`energy::per_tick`), spent through
//!   `energy::spend`. The regeneration stays `energy::step`'s, later in the tick, so the net drain is below the drain
//!   itself.
//! - **Running dry**: the order completes in the first tick whose whole drain its energy can't pay, and pays nothing
//!   then. From full, 200 points, it pays 1,422 ticks, 9,216 units net each, and completes in the 1,423rd with 3,072
//!   units left: 1,422 ticks, 44.4 s, after it started.
//! - **The start**: at least 10 energy: the gate refuses the order below that (`Reject::NotEnoughEnergy`), and from a
//!   suppressed unit (`crate::suppress`: `Reject::Suppressed`). Shift-queued
//!   (`systems/mechanics/energy_and_effects.md > Queueing`), it is judged at its turn instead: one that starts below
//!   it, or suppressed, is dropped in its first tick, before any drain, with a `SimEvent::OrderDropped`, the refusal
//!   feedback (`Unit::dropped`), and the orders behind it go on in the same tick. The channel's start is the order's.
//! - **A new Shroud order** while the unit channels counts as any other order to the channel under way: that one ends
//!   and the new one starts its own, with its own start check (`crate::shroud`: a member is a channel, the unit and its
//!   order's start).
//! - **An illusion's** Shroud order mirrors its parent's channel (`crate::mirage`, `super::run::update`, which gives
//!   it): it stands, as a channel does, drains nothing, the illusion having no energy, and casts no cloud
//!   (`crate::shroud::member`). It completes in the first tick its parent channels no more, and before that, as a
//!   channel does, by Stop or another order.

use super::state::Behaviour;
use super::steps::{OrderGate, Run, Steps};
use super::world::Unit;
use super::{Order, OrderKind, kinds};
use crate::defs::SpellDef;
use crate::defs::UnitDef;
use crate::energy;
use crate::ids::ObjectId;
use crate::sim::Reject;

/// One tick of a Shroud order (module docs), `first` in the tick it started: whether it is complete. A unit whose type
/// casts no Shroud or has no energy pool (only a save edited by hand gives it the order) completes it at once.
/// An illusion's completes once its parent's channel has ended ([`Unit::mirrors`]).
pub(super) fn run(unit: &mut Unit, first: bool) -> bool {
    if let Some(parent_channels) = unit.mirrors {
        return !parent_channels;
    }
    let Some(shroud) = unit.unit_def().and_then(UnitDef::shroud) else {
        return true;
    };
    let Some(energy) = unit.energy.as_deref_mut() else {
        return true;
    };
    if first && (unit.suppressed || !energy::enough(*energy, shroud.needs)) {
        unit.dropped.push(OrderKind::Shroud);
        return true;
    }
    !energy::spend(energy, energy::per_tick(shroud.drain))
}

/// `factions/cults/units/disciple.md > Spells > Shroud`: the units whose type casts it, but illusions, take it, with
/// the energy it needs to start unless it is queued, and then judged at its turn (module docs); the others ignore it. It stands, in the plain state: nothing to keep from tick to tick but the
/// order's start (`ActiveOrder::since`).
impl Steps for kinds::Shroud {
    fn check(&self, gate: &OrderGate, units: Vec<ObjectId>, _: ()) -> Result<Vec<ObjectId>, Reject> {
        let is_shroud = |spell: &SpellDef| matches!(spell, SpellDef::Shroud(_));
        match gate.queue {
            true => gate.sim.check_caster(units, is_shroud),
            false => gate.sim.check_spell(units, is_shroud),
        }
    }

    fn run(&self, _order: &mut Order, _: (), _state: &mut Behaviour, cx: &mut Run) -> bool {
        run(cx.unit, cx.first)
    }
}
