//! Aircraft that rearm at an Airfield — `factions/gdo/structures/airfield.md > Aircraft Support`. A unit whose type has
//! ammo (`UnitDef::ammo`, the Hornet) holds an [`AircraftState`]: the rounds it has left, and the Airfield it is
//! assigned to, its base.
//!
//! - **Ammo**: full as it comes into the game ([`fresh`], `Sim::new_object`). Each attack cycle spends a round as it
//!   fires or launches its first delivery, a multi-hit attack's salvo one round (`combat::phases`, phase 5e), and with none left the unit can't attack ([`armed`]), whatever weapon
//!   it holds: its behaviours give up their attacks and it acquires no target (phase 5a's and 5e's `may_attack`, as
//!   behind a raised Riot Shield), it is no threat to the others' scans (`combat::threat`), its right-click attacks
//!   nothing (`orders::resolution::Abilities::may_attack`), and the gate refuses it an Attack or an Attack Ground
//!   (`Reject::OutOfAmmo`), but for one that rearms in its network, which takes them, and flies home with one first,
//!   or drops it as it starts with no Tunnel to rearm in (`Sim::takes_attack_for_ammo`, `Sim::step_unarmed`). A
//!   sequence under way runs on to its end, firing nothing more. It stays out of ammo until
//!   it returns (`systems/mechanics/aircraft_landing.md > Assigned base`).
//! - **Assignment** (`systems/mechanics/aircraft_landing.md > Assigned base`): an aircraft is assigned to the Airfield
//!   that built it (`Sim::release_unit`). An Airfield holds at most 4 assignments (`AirfieldDef::capacity`), the
//!   aircraft in its production queue counting: its counts are derived from the game, never stored ([`taken`],
//!   [`room`]). The production gate refuses an aircraft that would pass them (`Reject::AirfieldFull`), and so does a
//!   reassignment, a Rebase (`OrderKind::Rebase`), applied as it is given: the aircraft then flies
//!   to its new base (`orders::air_base`). There is no manual unassigning. When an Airfield goes, the removal path
//!   unassigns its aircraft, with no automatic reassignment (`Sim::remove_objects`).
//! - **The return** (`systems/mechanics/aircraft_landing.md > Assigned base`): when an aircraft runs out of ammo, it
//!   automatically flies back to its assigned Airfield: its last round gone, it gets a Return to Base
//!   (`OrderKind::ReturnToBase`) once phase 5e's dead are removed, which replaces its orders and which any order
//!   replaces in turn (`Sim::send_home`). An unassigned
//!   aircraft has no base: it doesn't return automatically, and Return to Base is unavailable until it is reassigned.
//! - **The landing**: its flight home ends as it is down on a landing slot of its base, where it rearms and
//!   stays ([`AircraftState::landing`], `crate::landing`) unless an order queued behind the flight lifts it off,
//!   holding fire until an order does ([`may_fire`]).
//!
//! No type of the design gains or loses ammo by a change of kind: `Sim::change_kind` keeps the state.

use crate::sim::capabilities as cap;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::defs::{AirfieldDef, AmmoDef, ObjectKind};
use crate::hash::{StateHash, StateHasher};
use crate::ids::ObjectId;
use crate::object::Object;
use crate::production::QueueEntry;

/// An aircraft's state (module docs): its ammo and its base. Its landing is its object's (`Object::landing`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AircraftState {
    /// The rounds it has left, from none to its type's max (`AmmoDef::max`).
    pub ammo: u32,
    /// The Airfield it is assigned to (`systems/mechanics/aircraft_landing.md > Assigned base`); none while it is
    /// unassigned: one whose Airfield was destroyed, or one that no Airfield built (a debug spawn's). Left out of files
    /// while none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<ObjectId>,
    /// Ejected out of ammo while its owner had no Vault, it stays out, circling, rather than flying home
    /// (`factions/syndicate/units/specter.md > Attack`, `Sim::step_unarmed`): until a Vault is in operation, or a
    /// command gives it an order. Left out of files while false.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub stays_out: bool,
}

/// The ammo of `kind`'s type, if it has one: an aircraft that rearms at an Airfield.
pub fn def_of(kind: ObjectKind) -> Option<AmmoDef> {
    kind.def().unit.as_ref()?.ammo
}

/// What a unit of `kind` starts with (module docs): its type's full ammo, unassigned; none for a type without ammo.
pub fn fresh(kind: ObjectKind) -> Option<AircraftState> {
    def_of(kind).map(|def| AircraftState {
        ammo: def.max,
        base: None,
        stays_out: false,
    })
}

/// Whether `o` may attack for its ammo: it has a round left, or its weapon never runs out (module docs). The reads of
/// the units' weapons ask it (`combat::weapons`), every tick, for every unit.
#[inline]
pub fn armed(o: &Object) -> bool {
    o.aircraft.is_none_or(|aircraft| aircraft.ammo > 0)
}

/// Whether `o` is out of ammo and rearms in its network (`Rearm::Network`; `systems/mechanics/aircraft_landing.md >
/// Rearming archetypes > Network base`): an Attack it is given or holds means flying home first
/// (`factions/syndicate/units/specter.md > Attack`, `Sim::step_unarmed`).
pub fn unarmed_in_network(o: &Object) -> bool {
    !armed(o) && rearms_in_network(o.kind)
}

/// Whether an aircraft of `kind` rearms in its network (`AmmoDef::rearm`;
/// `systems/mechanics/aircraft_landing.md > Network base`), the Specter.
pub fn rearms_in_network(kind: ObjectKind) -> bool {
    def_of(kind).is_some_and(|def| matches!(def.rearm, crate::defs::Rearm::Network { .. }))
}

/// Whether `o` may fire for its ammo and where it is: it is [`armed`], and it isn't on a spot, such as an
/// Airfield's slot,
/// landing or down (`crate::landing`; `systems/mechanics/aircraft_landing.md > Landed aircraft (every archetype)`):
/// on a slot it holds fire, as out of ammo, until an
/// order lifts it off: phase 5e's `may_attack`, the threat it is to the others' scans (`combat::threat`) and its
/// behaviours' attacks (`orders::world::Unit::weapons`) ask it. Which orders it takes doesn't change ([`armed`]): an
/// Attack lifts it off, and it attacks.
#[inline]
pub fn may_fire(o: &Object) -> bool {
    o.aircraft.is_none_or(|aircraft| aircraft.ammo > 0) && o.landing.is_none()
}

/// The Airfield `o` is assigned to, if it is an aircraft with a base.
pub fn base_of(o: &Object) -> Option<ObjectId> {
    o.aircraft.and_then(|aircraft| aircraft.base)
}

/// The Airfield support of `o`'s type (`StructureDef::airfield`), if it is an Airfield.
pub fn airfield_def(o: &Object) -> Option<AirfieldDef> {
    o.def().structure.as_ref()?.airfield
}

/// Whether `o` is an Airfield in operation (`Object::is_operational`: complete), which aircraft are assigned to.
pub fn is_airfield(o: &Object) -> bool {
    airfield_def(o).is_some() && o.is_operational()
}

/// `o` spends a round (phase 5e, `combat::step`): returns whether it was its last, one that leaves it with none. Nothing
/// for a unit without ammo, or with none left.
pub fn spend(o: &mut Object) -> bool {
    let Some(aircraft) = &mut o.aircraft else {
        return false;
    };
    if aircraft.ammo == 0 {
        return false;
    }
    aircraft.ammo -= 1;
    aircraft.ammo == 0
}

/// The places taken at `airfield` (`factions/gdo/structures/airfield.md > Aircraft Support`): the aircraft among
/// `objects` whose base it is, and the entries of its
/// production queue that train one, the one in production included. Derived, never stored.
pub fn taken(objects: &BTreeMap<ObjectId, Object>, airfield: ObjectId) -> u32 {
    let assigned = (objects.values()).filter(|o| base_of(o) == Some(airfield)).count();
    let queued = (objects.get(&airfield).and_then(|o| o.production.as_ref())).map_or(0, |production| {
        production.queue.iter().filter(|entry| takes_place(entry)).count()
    });
    u32::try_from(assigned + queued).unwrap_or(u32::MAX)
}

/// The places left at `airfield` (`systems/mechanics/aircraft_landing.md > Assigned base`): its capacity less those
/// [`taken`], none below. None for an object that is no Airfield.
pub fn room(objects: &BTreeMap<ObjectId, Object>, airfield: ObjectId) -> u32 {
    let capacity = (objects.get(&airfield))
        .and_then(airfield_def)
        .map_or(0, |def| def.capacity);
    capacity.saturating_sub(taken(objects, airfield))
}

/// Whether a queue entry trains an aircraft that takes a place at its Airfield ([`taken`]).
pub fn takes_place(entry: &QueueEntry) -> bool {
    entry.unit().is_some_and(|kind| def_of(kind).is_some())
}

impl StateHash for AircraftState {
    fn hash(&self, h: &mut StateHasher) {
        let AircraftState { ammo, base, stays_out } = self;
        ammo.hash(h);
        base.hash(h);
        // Under a sub-tag of its own, only while set: games in which no aircraft stays out hash as before.
        if *stays_out {
            h.tag(2);
        }
    }
}

/// `Object::aircraft` as a capability (`crate::sim::capabilities`): its type's full ammo, unassigned; the Airfield
/// that releases it assigns it (`Sim::release_unit`). No type of the design gains or loses ammo by a change of kind.
pub(crate) struct AircraftCapability;

impl cap::Capability for AircraftCapability {
    fn tags(&self) -> &'static [u8] {
        &[14]
    }

    /// Its landing (`Object::landing`, `crate::landing`) after its state, under a sub-tag of its own: only while it is
    /// set.
    fn hash(&self, o: &cap::Object, h: &mut cap::StateHasher) {
        if let Some(aircraft) = &o.aircraft {
            h.tag(14);
            cap::StateHash::hash(aircraft, h);
            if let Some(landing) = &o.landing {
                h.tag(1);
                cap::StateHash::hash(landing, h);
            }
        }
    }

    fn fresh(&self, o: &mut cap::Object, _at: &cap::Fresh) {
        o.aircraft = self::fresh(o.kind);
    }

    /// An aircraft saved before it had ammo (a debug spawn's) has its type's full ammo, unassigned.
    fn load(&self, o: &mut cap::Object) {
        if o.aircraft.is_none() {
            o.aircraft = self::fresh(o.kind);
        }
    }

    /// An aircraft whose Airfield has gone is unassigned (`systems/mechanics/aircraft_landing.md > Assigned base`).
    /// A Rebase to it ends with it, and a Return to Base where the unit is, in its next tick (`orders::air_base`).
    fn forget(&self, o: &mut cap::Object, gone: &cap::Gone) {
        if let Some(aircraft) = &mut o.aircraft
            && aircraft.base.is_some_and(|id| gone.is(id))
        {
            aircraft.base = None;
        }
    }

    fn invariant(&self, sim: &cap::Sim, _checks: &cap::Checks) -> Result<(), cap::Violation> {
        crate::testing::invariants::landings::landings(sim)
    }
}

#[cfg(test)]
mod tests;
