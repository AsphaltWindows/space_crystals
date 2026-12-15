//! The operator's drone on its leash — `factions/gdo/units/drone_operator.md > Launching and piloting`: the drone is a
//! separate flying unit the player controls.
//!
//! - **The launch** (`OrderKind::Launch`, `orders::launch`): the step right after phase 5a takes a drone out of the
//!   operator's stock (`crate::stock`) and spawns it over the operator (launching doesn't change the selection), a unit
//!   of the stock's kind, with a [`Tether`] naming its operator, whose `Object::drone` names
//!   it (`SimEvent::DroneLaunched`). It is a new object: it moves and attacks from the next tick on.
//! - **The operator holds still** while its drone is out ([`holds`]): it doesn't move (`combat::may_move`), and the
//!   gate refuses it every order that would move it (`Reject::DroneOut`, [`allows`]), with feedback.
//! - **How a drone ends** (`factions/gdo/units/drone_operator.md > Drone limits — how a drone ends`), the tether's
//!   step ([`ends`]), right after phase 5d, for the drones before the tick's new objects, in id order, the first that
//!   applies:
//!   1. **Its operator dies** ([`Fall::Operator`]): the drone falls, with no explosion. The removal path takes the
//!      drone with its operator, in the same call (`Sim::remove_objects`); the step catches an operator that has left
//!      the map some other way.
//!   2. **The leash** ([`Fall::Leash`]): its Silhouette more than its leash ([`leash`]: its type's, and what its
//!      owner's research adds, read in every step so that a drone in flight follows it) from its operator's centre,
//!      like every range (`systems/combat.md > Range Measurement`), as phase 5d left them: it falls and explodes. Its
//!      explosion, its attack's blast (`combat::Projectile::dropped`), lands where it fell, in this tick's phase 5e, at
//!      the leash's edge, give or take a tick's flight: on the ground units there, whoever owns them
//!      (`systems/combat.md > AoEDamage`, friendly fire), never on air units (the explosion targets ground units only).
//!   3. **The battery** ([`Fall::Battery`]): its type's frames after the launch (20 s, 320 frames), it falls
//!      without exploding, in the tick [`Tether::battery_until`].
//!
//!   Falling is instant: the drone leaves the game in the tick its end comes,
//!   with a `SimEvent::DroneFell` saying why and a `SimEvent::Died`, before phase 5e, so it attacks nothing then.
//!   Placeholder (not in the design: which end comes first when two come in one tick): the order above.
//! - **Its explosion on enemies** is its attack, a melee-range attack that it uses once (`combat`: a
//!   FullyConnected area attack bursts round its attacker, and a tethered unit's spends it, `UnitDef::tether`): the
//!   drone leaves with phase 5e's dead, with a `SimEvent::Died`.
//!
//! Every end frees the operator: the removal path clears its `Object::drone` (`Sim::forget_references`), and its
//! Build Drone waits for it (`crate::stock`). There is no recall.

use crate::sim::capabilities as cap;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::defs::{ObjectKind, TetherDef};
use crate::hash::{StateHash, StateHasher};
use crate::ids::ObjectId;
use crate::object::Object;
use crate::orders::OrderKind;
use crate::shape::Shape;
use crate::tech_effects::TechEffects;
use crate::units::{Tick, gu};

/// A launched drone's leash (module docs).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tether {
    /// The operator that launched it, whose `Object::drone` it is.
    pub operator: ObjectId,
    /// The tick its battery runs out in: the launch's, plus its type's battery (`TetherDef::battery`).
    pub battery_until: Tick,
}

/// Why a drone fell (module docs, `SimEvent::DroneFell`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Fall {
    /// Its operator died, or left the map: no explosion.
    Operator,
    /// It went past its leash: it explodes where it falls.
    Leash,
    /// Its battery ran out: no explosion.
    Battery,
}

impl Fall {
    /// Whether the drone explodes as it falls: only past its leash.
    pub fn explodes(self) -> bool {
        self == Fall::Leash
    }
}

/// The leash and battery of `kind`'s type, if it has one.
pub fn def_of(kind: ObjectKind) -> Option<TetherDef> {
    kind.def().unit.as_ref()?.tether
}

/// Whether `o` holds still for its drone (module docs): an operator with its drone out "**cannot move**".
pub fn holds(o: &Object) -> bool {
    o.drone.is_some()
}

/// Whether a unit that holds still for its drone ([`holds`]) takes an order of `kind` (module docs): only one that
/// doesn't move it, a Stop, a Hold Position, a channel or a Target Lock, which stand where the unit
/// is; a Launch has its own refusal while the drone is out (`Reject::DroneOut`); and a vehicle deploy, which
/// stands too (no operator deploys). Every other order moves the unit, to a point, an object or within range.
pub fn allows(kind: OrderKind) -> bool {
    kind.spec().tethered_ok
}

/// The tether's step (module docs): the drones before `first_new` whose end comes in `tick`, in id order, each with its
/// operator and why it falls, as phase 5d left them, their leashes with the players' research (`effects`).
pub fn ends(
    objects: &BTreeMap<ObjectId, Object>,
    first_new: ObjectId,
    tick: Tick,
    effects: &TechEffects,
) -> Vec<(ObjectId, ObjectId, Fall)> {
    let mut ends = Vec::new();
    for (&drone, o) in objects.range(..first_new) {
        let Some(tether) = o.tether else {
            continue;
        };
        let operator = objects.get(&tether.operator).filter(|op| op.drone == Some(drone));
        let fall = match operator {
            None => Some(Fall::Operator),
            Some(operator) if past_leash(o, operator, effects) => Some(Fall::Leash),
            Some(_) if tick >= tether.battery_until => Some(Fall::Battery),
            Some(_) => None,
        };
        ends.extend(fall.map(|fall| (drone, tether.operator, fall)));
    }
    ends
}

/// `drone`'s leash, grid units (module docs): its type's (`TetherDef::leash`), and what its owner's completed research
/// adds (`effects`, [`TechEffects::leash`]: none for a neutral drone). None for a type without one.
pub fn leash(drone: &Object, effects: &TechEffects) -> Option<f32> {
    Some(def_of(drone.kind)?.leash + effects.leash(drone.owner, drone.kind))
}

/// Whether drone `drone` is beyond its leash from `operator` (module docs): from the operator's centre to the drone's
/// shape as it lies (`Shape::range_to`, as Range is measured) longer than its [`leash`] with the players' research
/// (`effects`). A drone of a type without one (a hand-edited save's) is on no leash. A leash range is measured as
/// weapon Range is (`systems/combat.md > Range Measurement`, `systems/mechanics/spawned_objects.md`).
pub fn past_leash(drone: &Object, operator: &Object, effects: &TechEffects) -> bool {
    let Some(leash) = leash(drone, effects) else {
        return false;
    };
    Shape::of(operator).range_to(&Shape::of(drone)) > gu(leash)
}

impl StateHash for Tether {
    fn hash(&self, h: &mut StateHasher) {
        let Tether {
            operator,
            battery_until,
        } = self;
        operator.hash(h);
        battery_until.hash(h);
    }
}

/// `Object::tether` as a capability (`crate::sim::capabilities`): a drone a debug command spawns is on no leash, and
/// a launch tethers it.
pub(crate) struct TetherCapability;

impl cap::Capability for TetherCapability {
    fn tags(&self) -> &'static [u8] {
        &[12]
    }

    fn hash(&self, o: &cap::Object, h: &mut cap::StateHasher) {
        cap::tagged(h, 12, &o.tether);
    }

    fn invariant(&self, sim: &cap::Sim, checks: &cap::Checks) -> Result<(), cap::Violation> {
        crate::testing::invariants::tethers::tethers(sim, checks.seen, checks.teleported)
    }
}

/// `Object::drone` as a capability (`crate::sim::capabilities`): no drone is out on a new object. No type of the
/// design gains or loses a drone by a change of kind.
pub(crate) struct DroneCapability;

impl cap::Capability for DroneCapability {
    fn tags(&self) -> &'static [u8] {
        &[13]
    }

    fn hash(&self, o: &cap::Object, h: &mut cap::StateHasher) {
        cap::tagged(h, 13, &o.drone);
    }

    /// An operator whose drone has gone is free. A drone goes with its operator (`Sim::drones_of`); one whose operator
    /// has left the map some other way falls in the tether's next step.
    fn forget(&self, o: &mut cap::Object, gone: &cap::Gone) {
        if o.drone.is_some_and(|id| gone.is(id)) {
            o.drone = None;
        }
    }
}

#[cfg(test)]
mod tests;
