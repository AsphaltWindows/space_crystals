//! A unit's thrusts (`factions/syndicate/units/prism.md > Movement`): its charges, which never come back. A unit whose
//! type has thrusts (`UnitDef::thrust`, a `ThrustDef`) has them from the start, none spent ([`Thrust`],
//! `Object::thrust`).
//!
//! - **The order** (`OrderKind::Thrust`, [`run`]; `factions/syndicate/units/prism.md > Placeholder stats`): a point
//!   clicked, toward which the unit thrusts. It queues
//!   with Shift, and each thrust spends its charge as it starts; each given or queued claims one of the charges left
//!   till then, its orders' Thrusts that haven't spent theirs
//!   ([`claimed`]), so that one its orders drop releases its claim. The gate refuses it, queued or not, to a unit
//!   without thrusts (`Reject::LacksAbility`), to one with every charge spent (`Reject::NoCharges`, [`charges_left`])
//!   or claimed (`Reject::ChargesClaimed`, [`unclaimed`]), and at a point the unit stands on, which gives it no
//!   direction (`Reject::ThrustAtSelf`, [`stands_on`]): no charge is spent or claimed. A queued thrust whose point
//!   the unit stands on as it starts ends at once, its charge unspent: **Placeholder (not in the design: a queued
//!   thrust at the point the unit stands on as it starts)**. A thrust that starts while the burst of another is under
//!   way waits for it to end before spending its charge, and the burst itself runs its course whatever the orders.
//! - **The burst** ([`Burst`], [`burst_step`]): the def's distance spread evenly over its frames, toward the point from
//!   where the unit stands as its thrust starts. The movement step adds it after the unit's own move, apart from it:
//!   the
//!   unit's velocity and momentum stay its own move's, so that the drift after a burst is its movement's alone
//!   (`Mover::velocity`). On the map and against what blocks it as its own move is (`movement::step`).
//! - **Its charges**: its own number, fixed as it is made ([`charges`]): its type's (`ThrustDef::charges`) and what
//!   its owner's completed research adds then (`Thrust::extra`, `tech_effects::TechEffects::thrusts`;
//!   `factions/syndicate/structures/orbital_command.md > Reserve Boosters`). Research completed later changes none
//!   already made, held in the network or not.
//! - **The store**: `Object::thrust`, hashed and saved only while present (Object tag 17), its extra charges only
//!   while there are some (tag 50), so that a unit without them hashes as before they existed.

/// `Object::thrust` as a capability (`crate::sim::capabilities`): its type's thrusts, none spent, with the extra
/// charges its owner's research gives it as it is made (module docs). No type of the design gains or loses thrusts by a
/// change of kind.
pub(crate) struct ThrustCapability;

impl cap::Capability for ThrustCapability {
    fn tags(&self) -> &'static [u8] {
        &[17, 50]
    }

    fn hash(&self, o: &cap::Object, h: &mut cap::StateHasher) {
        cap::tagged(h, 17, &o.thrust);
        cap::tagged(h, 50, &o.thrust.map(|t| t.extra).filter(|&extra| extra > 0));
    }

    fn fresh(&self, o: &mut cap::Object, at: &cap::Fresh) {
        o.thrust = self::fresh(o.kind);
        if let Some(thrust) = &mut o.thrust
            && !at.players.is_empty()
        {
            thrust.extra = TechEffects::of(at.players).thrusts(o.owner, o.kind);
        }
    }

    /// One saved before it had thrusts has every charge.
    fn load(&self, o: &mut cap::Object) {
        if o.thrust.is_none() {
            o.thrust = self::fresh(o.kind);
        }
    }

    fn invariant(&self, sim: &cap::Sim, _checks: &cap::Checks) -> Result<(), cap::Violation> {
        crate::testing::invariants::thrusts::thrusts(sim)
    }
}

#[cfg(test)]
mod tests;

use crate::sim::capabilities as cap;
use glam::Vec2;
use serde::{Deserialize, Serialize};

use crate::defs::{ObjectKind, ThrustDef};
use crate::hash::{StateHash, StateHasher};
use crate::object::Object;
use crate::orders::{Behaviour, OrderKind};
use crate::shape::Shape;
use crate::tech_effects::TechEffects;
use crate::units::gu;

/// A unit's thrusts (`Object::thrust`, module docs): its extra charges, the charges it has spent, and its burst under
/// way.
#[derive(Copy, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Thrust {
    /// The charges it was made with beyond its type's, from its owner's research then (module docs); fixed.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub extra: u32,
    /// The charges it has spent, one as each thrust starts; none ever comes back.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub used: u32,
    /// Its burst under way, if one is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub burst: Option<Burst>,
}

/// A thrust's burst (module docs): the unit's move in each of its ticks, on top of its own.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Burst {
    /// Its move in each tick, space units.
    pub step: Vec2,
    /// The ticks it has left, the one under way among them.
    pub left: u32,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

impl StateHash for Thrust {
    fn hash(&self, h: &mut StateHasher) {
        // Its extra charges are hashed by the capability, under their own tag.
        let Thrust { extra: _, used, burst } = self;
        used.hash(h);
        burst.hash(h);
    }
}

impl StateHash for Burst {
    fn hash(&self, h: &mut StateHasher) {
        let Burst { step, left } = self;
        step.hash(h);
        left.hash(h);
    }
}

/// The thrusts of a new object of `kind` (module docs): none spent for a type with thrusts, `None` for every other.
pub(crate) fn fresh(kind: ObjectKind) -> Option<Thrust> {
    def_of(kind).map(|_| Thrust::default())
}

/// The thrust def of the type `kind`, if its units thrust (`UnitDef::thrust`).
pub fn def_of(kind: ObjectKind) -> Option<ThrustDef> {
    kind.def().unit.as_ref()?.thrust
}

/// Whether `o` thrusts: its type has thrusts, and so has it. The gate's [`Reject::LacksAbility`] for the others.
///
/// [`Reject::LacksAbility`]: crate::Reject::LacksAbility
pub fn thrusts(o: &Object) -> bool {
    o.thrust.is_some() && def_of(o.kind).is_some()
}

/// The charges `o` was made with (module docs): its type's and its extra ones, 0 for a unit that doesn't thrust.
pub fn charges(o: &Object) -> u32 {
    match (def_of(o.kind), &o.thrust) {
        (Some(def), Some(thrust)) => thrust.charges(&def),
        _ => 0,
    }
}

impl Thrust {
    /// The charges of a unit of these thrusts whose type's are `def`: its type's and its extra ones.
    pub fn charges(&self, def: &ThrustDef) -> u32 {
        def.charges.saturating_add(self.extra)
    }
}

/// The charges `o` has left: those it was made with ([`charges`]) less those it has spent, 0 for a unit that doesn't
/// thrust. None left is the gate's [`Reject::NoCharges`], and what greys its Thrust.
///
/// [`Reject::NoCharges`]: crate::Reject::NoCharges
pub fn charges_left(o: &Object) -> u32 {
    charges(o).saturating_sub(o.thrust.map_or(0, |thrust| thrust.used))
}

/// The charges `o`'s orders claim (module docs; `factions/syndicate/units/prism.md > Placeholder stats`): one for each
/// of its Thrusts that hasn't spent its charge, queued or under way unfired (`Behaviour::Thrust`). A Thrust its
/// orders drop, to a new order without Shift or to Stop, takes its claim with it.
pub fn claimed(o: &Object) -> u32 {
    let Some(orders) = &o.orders else {
        return 0;
    };
    let unfired = (orders.current.as_ref()).is_some_and(|active| {
        matches!(
            (active.order.kind, &active.state),
            (OrderKind::Thrust(_), Behaviour::Thrust { fired: false })
        )
    });
    let queued = (orders.queue.iter()).filter(|order| matches!(order.kind, OrderKind::Thrust(_)));
    queued.count() as u32 + u32::from(unfired)
}

/// The charges `o` has left that no Thrust of its orders claims ([`claimed`]). None, with a charge left, is the gate's
/// [`Reject::ChargesClaimed`], and greys its Thrust too.
///
/// [`Reject::ChargesClaimed`]: crate::Reject::ChargesClaimed
pub fn unclaimed(o: &Object) -> u32 {
    charges_left(o).saturating_sub(claimed(o))
}

/// Whether `o` stands on `at`, which gives a thrust there no direction ([`direction`]): the gate's
/// [`Reject::ThrustAtSelf`].
///
/// [`Reject::ThrustAtSelf`]: crate::Reject::ThrustAtSelf
pub fn stands_on(o: &Object, at: Vec2) -> bool {
    direction(o.kind, o.pos, o.facing, at).is_none()
}

/// Which way a thrust toward `at` of a unit of type `kind` at `pos`, facing `facing`, goes: none at a point it stands
/// on, inside its Silhouette (`Shape::silhouette`; `factions/syndicate/units/prism.md > Placeholder stats`: its own
/// position, "no direction").
fn direction(kind: ObjectKind, pos: Vec2, facing: f32, at: Vec2) -> Option<Vec2> {
    if Shape::silhouette(kind, pos, facing).distance_to(at) <= 0.0 {
        return None;
    }
    (at - pos).try_normalize()
}

/// A burst along `toward`, a unit vector (module docs): `def`'s distance spread evenly over its frames.
fn burst_along(def: &ThrustDef, toward: Vec2) -> Burst {
    let frames = def.frames.max(1);
    Burst {
        step: toward * (gu(def.distance) / frames as f32),
        left: frames,
    }
}

/// One tick of a Thrust toward `at` (`OrderKind::Thrust`, module docs) of a unit of type `kind` at `pos`, facing
/// `facing`, whose thrusts are `thrust`; `fired` is its behaviour's (`Behaviour::Thrust`): whether it has spent its
/// charge. Returns whether the order is complete: once its burst is over; at once, its charge unspent, at a point the
/// unit stands on as it starts (module docs); and at once for a unit that doesn't thrust or with no charge left (a
/// save edited by hand: the gate leaves each Thrust its orders hold a charge it claims).
pub(crate) fn run(
    thrust: Option<&mut Thrust>,
    kind: ObjectKind,
    pos: Vec2,
    facing: f32,
    at: Vec2,
    fired: &mut bool,
) -> bool {
    let (Some(thrust), Some(def)) = (thrust, def_of(kind)) else {
        return true;
    };
    if *fired {
        return thrust.burst.is_none();
    }
    // Another thrust's burst runs its course first.
    if thrust.burst.is_some() {
        return false;
    }
    // Placeholder (not in the design: a queued thrust at the point the unit stands on as it starts).
    let Some(toward) = direction(kind, pos, facing, at) else {
        return true;
    };
    if thrust.used >= thrust.charges(&def) {
        return true;
    }
    thrust.used += 1;
    thrust.burst = Some(burst_along(&def, toward));
    *fired = true;
    false
}

/// One tick of `thrust`'s burst, if one is under way (module docs): its move in this tick, which the movement step adds
/// to the unit's own. Its last tick ends it.
pub(crate) fn burst_step(thrust: &mut Option<Thrust>) -> Option<Vec2> {
    let thrust = thrust.as_mut()?;
    let burst = thrust.burst.as_mut()?;
    let step = burst.step;
    burst.left = burst.left.saturating_sub(1);
    if burst.left == 0 {
        thrust.burst = None;
    }
    Some(step)
}

/// How far a burst may have moved a unit of type `kind` in the tick between its thrusts `before` and `after`, if one
/// did: a burst was under way at either end, or a charge was spent in between (a burst of one tick). The movement
/// invariants' allowance for it (`testing::invariants`, I3 and I5/I7).
pub fn burst_moved(kind: ObjectKind, before: Option<&Thrust>, after: Option<&Thrust>) -> Option<f32> {
    let used = |thrust: Option<&Thrust>| thrust.map_or(0, |thrust| thrust.used);
    let bursts = [before, after].map(|thrust| thrust.and_then(|thrust| thrust.burst));
    if bursts.iter().all(Option::is_none) && used(before) == used(after) {
        return None;
    }
    let def = def_of(kind).map_or(0.0, |def| gu(def.distance) / def.frames.max(1) as f32);
    Some(
        bursts
            .iter()
            .flatten()
            .map(|burst| burst.step.length())
            .fold(def, f32::max),
    )
}
