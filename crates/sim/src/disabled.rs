//! Disabled (`systems/mechanics/disabled.md`): a ground vehicle completely shut down for a time, by one source or more.
//! Its sources: the tether (`crate::disable`, the Psion's Disable), and a timed source with no caster
//! ([`Sim::disable_for`](crate::sim::Sim::disable_for)).
//!
//! - **Who** ([`can_be`]; `systems/mechanics/disabled.md > Who can be disabled`): a unit of a ground vehicle's base
//!   ([`VEHICLES`]), not below ground (`crate::underground::below_ground`: a DrillUnit surfacing or burrowing is on the
//!   surface), not in stasis (`crate::stasis::untouched`). A source may narrow it (the tether's bases).
//! - **The state** (`Object::disabled`, [`Disabled`]): its sources, each with the tick it ends in: the tether
//!   (`crate::disable::Tether`) and the timed sources' (`Disabled::timed`). Set only while one of them holds.
//! - **Stopped dead** as it is disabled (`Sim::shut_down`; `systems/mechanics/disabled.md > What it does`): its
//!   velocity and momentum gone where it is, its attack sequence abandoned but for a cooldown or a reload, which run
//!   on, as a Transport's freeze does (`Sim::freeze`). **Its orders are kept**, and its mover's goal and path with
//!   them, for afterwards.
//! - **It can't act** ([`crate::acts::can_act`]): its orders don't run (`orders::run`), so it acquires nothing; the
//!   movement step holds it where it is, waiting, its goal and path kept (`movement::step`), so it neither moves nor
//!   turns; phase 5e drops what its attack engages and locks (`combat::step`), so it fires at nothing and its turret,
//!   with nothing to aim at, holds its facing (`combat::turret`); the gate gives it no ability, a press on it alone
//!   refused with `Reject::Disabled` (`Sim::check_ability`). An order given meanwhile is given as usual and held
//!   (`Object::holds_orders`), and runs from its release.
//! - **Held** (`systems/mechanics/disabled.md > What it does`; it can't be pushed): in movement its body is an idle
//!   vehicle's that doesn't yield, as one in stasis is (`movement::scratch::body_of`, `movement::yielding::can_yield`):
//!   no push, no sidestep, not crushable; the others path around it.
//! - **Not in stasis** (`systems/mechanics/disabled.md > What it does`): it takes damage, is attacked and cast on, its
//!   clocks run (its Shields regenerate, its cooldowns and reloads count down).
//! - **Its process under way paused** ([`crate::acts::held`]; `systems/mechanics/disabled.md > What it does`), as in
//!   stasis, but for its clocks: a vehicle deploy, undeploy, burrow or surface (`vehicle_deploy::step`) and a
//!   transformation (`Sim::step_transforms`) hold their frames; as a carrier it takes no one in, the unit waiting
//!   beside it (`Sim::board`), sends for no one (`Sim::step_loads`) and lets no one out (`Sim::step_unloads`); it
//!   relays nothing, its lock dropped and its Relay kept (`relay::step`); on an Enter it goes in nowhere
//!   (`Sim::step_entries`); a Load of it waits to send for it. Each goes on from where it was once it is released. No
//!   source is refused for a process under way, a DrillUnit's surfacing included.
//! - **Its passive auras stop** (`systems/mechanics/disabled.md > What it does`): a Regeneration Field gives nothing
//!   while it is disabled, and gives again once it is released (`crate::regeneration_aura::gives`).
//! - **Two sources at once** (`systems/mechanics/disabled.md > Duration and overlap`): each source's time runs on its
//!   own, and it is released only when the last ends ([`left`] counts to that tick). A timed source on a vehicle
//!   already disabled adds its time: the timed sources' end is the latest of theirs, since nothing but stasis and
//!   death ends one early. The tether ending leaves it disabled by a timed source still running, and the other way.
//! - **Its ends**: a timed source at the end of its last tick (`Sim::step_disables`, in the economy phase, with a
//!   `SimEvent::TimedDisableEnded`); the tether's (`crate::disable`); every source at once when it is put in stasis
//!   (`Sim::stasis`; `systems/mechanics/disabled.md > Duration and overlap`), each with its event. Released, it acts
//!   again from the next tick, its orders resuming where they were. A unit removed takes its state with it.

use serde::{Deserialize, Serialize};

use crate::defs::UnitBase;
use crate::disable::Tether;
use crate::object::Object;
use crate::sim::capabilities as cap;
use crate::units::Tick;

/// The ground vehicles' bases (`systems/mechanics/disabled.md > Who can be disabled`).
pub const VEHICLES: [UnitBase; 5] = [
    UnitBase::WheeledVehicle,
    UnitBase::TrackedVehicle,
    UnitBase::HoverVehicle,
    UnitBase::Mech,
    UnitBase::DrillUnit,
];

/// A vehicle disabled (module docs): its sources, at least one of them set. In files, a tether alone is its tether's
/// fields, as it was before there were other sources, and a timed source adds its own field.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "DisabledFile", into = "DisabledFile")]
pub struct Disabled {
    /// The tether holding it, while it lasts (`crate::disable`).
    pub tether: Option<Tether>,
    /// The tick its timed sources release it in, the latest of their ends, while one runs.
    pub timed: Option<Tick>,
}

impl Disabled {
    /// The tick it is released in, the last of its sources' ends (module docs).
    pub fn until(&self) -> Tick {
        let tether = self.tether.map(|t| t.until);
        tether.max(self.timed).unwrap_or_default()
    }

    /// The state left once `self`'s tether ends: `None` if nothing else holds it.
    pub(crate) fn without_tether(self) -> Option<Disabled> {
        self.timed.map(|timed| Disabled {
            tether: None,
            timed: Some(timed),
        })
    }

    /// The state left once `self`'s timed sources end: `None` if nothing else holds it.
    pub(crate) fn without_timed(self) -> Option<Disabled> {
        self.tether.map(|tether| Disabled {
            tether: Some(tether),
            timed: None,
        })
    }
}

/// [`Disabled`] in a file (its docs).
#[derive(Serialize, Deserialize)]
struct DisabledFile {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    caster: Option<crate::ids::ObjectId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    until: Option<Tick>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    timed: Option<Tick>,
}

impl TryFrom<DisabledFile> for Disabled {
    type Error = &'static str;

    fn try_from(file: DisabledFile) -> Result<Self, Self::Error> {
        let tether = match (file.caster, file.until) {
            (Some(caster), Some(until)) => Some(Tether { caster, until }),
            (None, None) => None,
            _ => return Err("a tether needs both its caster and its end"),
        };
        match (tether, file.timed) {
            (None, None) => Err("disabled by no source"),
            (tether, timed) => Ok(Disabled { tether, timed }),
        }
    }
}

impl From<Disabled> for DisabledFile {
    fn from(d: Disabled) -> Self {
        DisabledFile {
            caster: d.tether.map(|t| t.caster),
            until: d.tether.map(|t| t.until),
            timed: d.timed,
        }
    }
}

impl From<Tether> for Disabled {
    fn from(tether: Tether) -> Self {
        Disabled {
            tether: Some(tether),
            timed: None,
        }
    }
}

/// Whether `o` is disabled now, by any source (module docs).
#[inline]
pub fn holds(o: &Object) -> bool {
    o.disabled.is_some()
}

/// Whether `o` is a unit that can be disabled now (module docs): a ground vehicle on the surface, not in stasis.
pub fn can_be(o: &Object) -> bool {
    let vehicle = (o.def().unit.as_ref()).is_some_and(|unit| VEHICLES.contains(&unit.base));
    vehicle && !crate::underground::below_ground(o) && crate::stasis::untouched(o).is_ok()
}

/// The ticks `o` stays disabled from `tick` on, this one included, until it is released (module docs): `None` for a
/// unit not disabled.
pub fn left(o: &Object, tick: Tick) -> Option<u32> {
    Some(o.disabled?.until().saturating_sub(tick))
}

/// `Disabled::timed` as a capability (`crate::sim::capabilities`), hashed only while a timed source runs; the
/// tether's is `crate::disable::TetherCapability`.
pub(crate) struct TimedDisabledCapability;

impl cap::Capability for TimedDisabledCapability {
    fn tags(&self) -> &'static [u8] {
        &[48]
    }

    fn hash(&self, o: &cap::Object, h: &mut cap::StateHasher) {
        cap::tagged(h, 48, &o.disabled.and_then(|d| d.timed));
    }
}
