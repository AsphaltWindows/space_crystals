//! A Hangar carrier's service aboard (`systems/mechanics/carrying.md > Hangar carrier`; the Colonists Carrier,
//! `factions/colonists/units/carrier.md > Service aboard`): two free services, each serving one passenger at a time,
//! both every tick, by its type's numbers ([`def_of`]: `UnitDef::service_aboard`, `defs::ServiceAboardDef`).
//!
//! - **Repair** ([`repairs`]; `factions/colonists/units/carrier.md > Service aboard > Repair`): the damaged passenger
//!   longest aboard regains HP at the def's rate, up to its MaxHP (`hp_restoration::regeneration`, its Augmentations'
//!   included); once it is whole, the next damaged one.
//! - **Charging** ([`charges`], [`Charge`]; `factions/colonists/units/carrier.md > Service aboard > Charging`): one
//!   passenger at a time is charged for the def's frames, then it is Charged, and stays so aboard. The charge under way
//!   runs to its end, whoever boards meanwhile; with none under way, it takes, among the passengers not Charged, those
//!   at full HP first, then the others, each longest aboard first. The charge and the mark are the passenger's
//!   (`network::Held::charge`), so one that leaves mid-charge loses its progress, and one back aboard starts again.
//! - **Research** (`crate::tech_effects`, at the carrier's owner's technologies each tick): the repair's rate × its
//!   `Job::Repair` speed (`factions/colonists/structures/navigation_spire.md > Hangar Fabricators`), the charge's step
//!   by its `Job::Charge` time (`factions/colonists/structures/navigation_spire.md > Charge Accelerators`), so that a
//!   charge under way keeps what it has done and goes on at the new step.
//! - **One passenger for both**: each service picks by its own rule, so both may take the same passenger, a lone
//!   damaged one repaired and charged together (`factions/colonists/units/carrier.md > Service aboard`).
//! - **The Overcharge on leaving** ([`overcharge`]; `Sim::leave_hangar`, the one way out): a Charged passenger that
//!   leaves, launched or thrown out (`factions/colonists/units/carrier.md > Destroyed`), gains the Overcharge cast of
//!   the type the def names (the Shield Battery's, `factions/colonists/units/shield_battery.md > Overcharge`: its
//!   amount and time, `crate::overcharge`) from that tick for its whole time, a recast on one still overcharged
//!   (`buffs::keep`; `systems/mechanics/energy_and_effects.md > Timed effects (buffs and debuffs)`), and is Charged no
//!   more (the mark leaves with its place aboard). An Overcharge it boarded with runs on aboard and wears off there
//!   (`buffs::step` steps the held units' buffs).
//! - **Paused** while its carrier is held (`crate::acts::held`; `factions/colonists/units/carrier.md > In stasis`):
//!   neither repairs nor charges, the charge under way kept.
//! - **The step** (`Sim::step_service_aboard`, `sim/holding/service.rs`): in the economy phase after the repairs, each
//!   carrier in id order, both picks made on its passengers as the tick finds them.
//! - **State**: each passenger's [`Charge`], saved and hashed only while it has one.
//!
//! Its tests run through the whole sim: `sim/holding/service/tests.rs`.

use serde::{Deserialize, Serialize};

use crate::augmentation::Research;
use crate::defs::{ObjectKind, OnUnitEffect, ServiceAboardDef};
use crate::hash::{StateHash, StateHasher};
use crate::ids::ObjectId;
use crate::network::Held;
use crate::object::Object;
use crate::progress::Progress;

/// The service aboard of a `kind` unit's type (module docs): a Hangar carrier's, if its type gives one.
pub fn def_of(kind: ObjectKind) -> Option<&'static ServiceAboardDef> {
    let unit = kind.def().unit.as_ref()?;
    unit.carries.as_ref().filter(|hold| crate::carry::hangar(hold))?;
    unit.service_aboard.as_ref()
}

/// A passenger's charging aboard (module docs).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Charge {
    /// Not charged, nor being charged.
    #[default]
    None,
    /// Being charged: the ticks done of the def's frames.
    Charging(Progress),
    /// Charged: it gains the Overcharge as it leaves.
    Charged,
}

impl Charge {
    /// Whether it is neither charged nor being charged.
    pub fn is_none(&self) -> bool {
        *self == Charge::None
    }

    /// Whether it is Charged: the passenger pips' mark.
    pub fn is_charged(&self) -> bool {
        *self == Charge::Charged
    }

    /// One tick of its charging, `frames` long in all, `step` `RATIO_ONE`s of progress a tick (`Ratio::step`; Charge
    /// Accelerators' `Job::Charge`, so that one under way keeps what it has done and goes on at the new step): started
    /// if it wasn't under way, Charged once every tick is done.
    pub(crate) fn step(self, frames: u32, step: u32) -> Charge {
        let mut progress = match self {
            Charge::None => Progress::new(frames),
            Charge::Charging(progress) => progress,
            Charge::Charged => return Charge::Charged,
        };
        if progress.step(step) {
            Charge::Charged
        } else {
            Charge::Charging(progress)
        }
    }
}

impl StateHash for Charge {
    fn hash(&self, h: &mut StateHasher) {
        match self {
            Charge::None => h.tag(0),
            Charge::Charging(progress) => {
                h.tag(1);
                progress.hash(h);
            }
            Charge::Charged => h.tag(2),
        }
    }
}

/// Whether `o` is at its MaxHP (module docs), at its owner's levels in `research`; one without HP is.
fn whole(o: &Object, research: Research) -> bool {
    match (o.hp, o.max_hp_with(research)) {
        (Some(hp), Some(max)) => hp >= max,
        _ => true,
    }
}

/// The passenger the repair takes (module docs), of `aboard`, longest aboard first: the first damaged one.
pub(crate) fn repairs(aboard: &[&Held], research: Research) -> Option<ObjectId> {
    (aboard.iter())
        .find(|held| !whole(&held.object, research))
        .map(|held| held.object.id)
}

/// The passenger the charging takes (module docs), of `aboard`, longest aboard first: the one under way, else the
/// first not Charged at full HP, else the first not Charged.
pub(crate) fn charges(aboard: &[&Held], research: Research) -> Option<ObjectId> {
    let waiting = || aboard.iter().filter(|held| held.charge.is_none());
    (aboard.iter().find(|held| matches!(held.charge, Charge::Charging(_))))
        .or_else(|| waiting().find(|held| whole(&held.object, research)))
        .or_else(|| waiting().next())
        .map(|held| held.object.id)
}

/// The Overcharge a Charged passenger gains as it leaves a carrier whose service is `def` (module docs): the amount
/// and the time of the cast of the type it names. `None` if that type has no Overcharge cast (a ruleset's).
pub fn overcharge(def: &ServiceAboardDef) -> Option<(f32, u32)> {
    (def.overcharge.def().unit.as_ref()?.spells.iter())
        .find_map(|spell| spell.on_unit(OnUnitEffect::Overcharge))
        .map(|cast| (cast.amount, cast.time))
}
