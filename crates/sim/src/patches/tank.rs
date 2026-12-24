//! A unit's tank and its drain toggles (`Object::tanks`; `systems/mechanics/energy_and_effects.md > Drain toggle`,
//! `factions/syndicate/units/shadebringer.md > Charges and recharging`).
//!
//! - **The tank** ([`Tank`]): one charge that every toggle of its unit's type (`TankDef::toggles`) drains, a pool
//!   (`crate::pool`; `TankDef::pool`). A unit whose type has a tank (`UnitDef::tank`) has it from the start, full or
//!   empty as its def says (`PoolDef::start`). In the pools' fixed point, `pool::ONE` to a unit of charge, so that
//!   it drains and fills exactly: a tank of 200 holds 13 107 200; a refill of 10 a second fills 20 480 a tick, 640
//!   ticks from empty (`network::services`; [`Pool::regenerate`]). Research can raise its capacity
//!   (`Effect::Capacity`; [`Tank::raised`], [`Tank::raise`], `crate::tech_effects`).
//! - **The drain** ([`drain`]; `factions/syndicate/units/shadebringer.md > Charges and recharging`): each toggle on
//!   drains every tick by how much of its trail it lays (`crate::patches::lay`): a grid unit's worth for the spot it
//!   lays again, and as much again for each grid unit its unit moved in the tick (`Mover::velocity`), its def's rate
//!   a second (`ToggleDef::drain`) being the parked one. At 12.5 a second a toggle drains 25 600 a tick parked, so one
//!   lasts 512 ticks from full and two 256, and 400 more for each su moved: 28 600 a tick at 7.5 su a tick, so one
//!   empties the tank in its 459th tick.
//! - **The toggles** ([`switch`]; `Ability::Sludge` and `Ability::Cover`: one rule for both). Switching on is refused
//!   while the tank holds no more than its def's least charge (`PoolDef::min`; `Reject::TankEmpty`). A toggle keeps
//!   orders and isn't queueable: a press applies in the commands phase of its tick (`Sim::use_ability`) and leaves the
//!   unit's orders be. Each toggle on drains every tick ([`drain`]), whether its unit moves or not, and an empty tank
//!   switches every toggle off. A unit comes out of the Tunnel Network with every toggle off
//!   ([`Tank::switch_off`], `Sim::take_off_map`).

#[cfg(test)]
mod tests;

use glam::Vec2;
use serde::{Deserialize, Serialize};

use crate::defs::{ObjectKind, PatchKind, Ratio, TankDef, ToggleDef};
use crate::hash::{StateHash, StateHasher};
use crate::object::Object;
use crate::pool::{self, Pool, Regen};
use crate::sim::capabilities as cap;
use crate::units::{SU_PER_GU, per_sec};

/// `Object::tanks` as a capability (`crate::sim::capabilities`): its type's tank, as it starts, its toggles off. No
/// type of the design gains or loses a tank by a change of kind.
pub(crate) struct TanksCapability;

impl cap::Capability for TanksCapability {
    fn tags(&self) -> &'static [u8] {
        &[24]
    }

    fn hash(&self, o: &cap::Object, h: &mut cap::StateHasher) {
        cap::tagged(h, 24, &o.tanks);
    }

    fn fresh(&self, o: &mut cap::Object, _at: &cap::Fresh) {
        o.tanks = self::fresh(o.kind);
    }

    /// One saved before it had a tank (a debug spawn's) has it as it starts.
    fn load(&self, o: &mut cap::Object) {
        if o.tanks.is_none() {
            o.tanks = self::fresh(o.kind);
        }
    }

    fn invariant(&self, sim: &cap::Sim, _checks: &cap::Checks) -> Result<(), cap::Violation> {
        crate::testing::invariants::tanks::tanks(sim)
    }
}

/// One of a tank's toggles, as it is (module docs): on or off, and its trail.
#[derive(Copy, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Toggle {
    /// Whether it is on: it lays its field and drains.
    #[serde(default, skip_serializing_if = "is_false")]
    pub on: bool,
    /// While on, the centre of its trail's newest piece, the head, laid again every tick at the point behind the unit
    /// (`crate::patches::lay`). `None` while off, and before the first piece.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub laid: Option<Vec2>,
    /// While on, the centre of the piece the head last left behind, which the head moves on within the patches'
    /// spacing of (`crate::patches::lay`). `None` while off, and until the head has left one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub behind: Option<Vec2>,
}

impl Toggle {
    /// Whether it is off, with no trail.
    pub fn is_default(&self) -> bool {
        *self == Toggle::default()
    }

    /// It goes off, and its trail ends.
    pub(crate) fn off(&mut self) {
        *self = Toggle::default();
    }
}

/// A unit's tank (`Object::tanks`, module docs): how much of it is used, and its toggles, one of each kind of field, in
/// [`PatchKind::ALL`]'s order, of which its type's def has those it lays (`TankDef::toggles`); the others stay off.
#[derive(Copy, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tank {
    /// How much of it is used, in fixed point (`economy::RATIO_ONE` to a unit of charge): 0 full, its capacity's
    /// ([`capacity`]) empty.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub used: u32,
    /// The room research has added to its type's capacity, in fixed point (`Effect::Capacity`, `crate::tech_effects`):
    /// 0 for none.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub raised: u32,
    /// Its Sludge's toggle (R).
    #[serde(default, skip_serializing_if = "Toggle::is_default")]
    pub sludge: Toggle,
    /// Its Cover's toggle (F).
    #[serde(default, skip_serializing_if = "Toggle::is_default")]
    pub smoke: Toggle,
}

fn is_zero(value: &u32) -> bool {
    *value == 0
}

fn is_false(value: &bool) -> bool {
    !*value
}

impl Tank {
    /// Whether it is full with every toggle off, which its unit's hash and file leave out.
    pub fn is_default(&self) -> bool {
        *self == Tank::default()
    }

    /// Its toggle that lays `kind`.
    pub fn get(&self, kind: PatchKind) -> &Toggle {
        match kind {
            PatchKind::Sludge => &self.sludge,
            PatchKind::Smoke => &self.smoke,
        }
    }

    /// Its toggle that lays `kind`, to change.
    pub fn get_mut(&mut self, kind: PatchKind) -> &mut Toggle {
        match kind {
            PatchKind::Sludge => &mut self.sludge,
            PatchKind::Smoke => &mut self.smoke,
        }
    }

    /// Whether a toggle of its is on.
    pub fn any_on(&self) -> bool {
        self.sludge.on || self.smoke.on
    }

    /// Whether it isn't full: a Vault refills it (`network::services`).
    pub fn any_used(&self) -> bool {
        self.used > 0
    }

    /// It as a pool of its tank def `def` ([`Pool`]): what is left of its capacity, its type's and the room it has
    /// gained.
    pub fn pool(&self, def: &TankDef) -> Pool {
        let max = capacity(def).saturating_add(self.raised);
        Pool {
            level: max.saturating_sub(self.used),
            max,
        }
    }

    /// It holds what `pool`, of its def, holds.
    fn set(&mut self, pool: Pool) {
        self.used = pool.max - pool.level;
    }

    /// How much of it is left, the share of its tank def `def`'s capacity, from 0 (empty) to 1 (full): what its gauge
    /// shows.
    pub fn fraction(&self, def: &TankDef) -> f32 {
        self.pool(def).fraction()
    }

    /// Whether it is empty, of a tank def `def`.
    pub fn is_empty(&self, def: &TankDef) -> bool {
        self.pool(def).is_empty()
    }

    /// Whether a toggle of it switches on, of a tank def `def` (module docs): with more than its least charge left, and
    /// any at all.
    pub fn switches_on(&self, def: &TankDef) -> bool {
        let pool = self.pool(def);
        !pool.is_empty() && pool.holds(pool::units(def.pool.min))
    }

    /// It gains `room` more capacity, in fixed point, the room empty (`Sim::give_tech`, `crate::tech_effects`).
    pub(crate) fn raise(&mut self, room: u32) {
        self.raised = self.raised.saturating_add(room);
        self.used = self.used.saturating_add(room);
    }

    /// Every toggle goes off (module docs): its unit enters the Tunnel Network, or its tank is empty.
    pub(crate) fn switch_off(&mut self) {
        self.sludge.off();
        self.smoke.off();
    }
}

impl StateHash for Tank {
    fn hash(&self, h: &mut StateHasher) {
        // Nothing while full with every toggle off: a unit whose tank is never used hashes as before it.
        if self.is_default() {
            return;
        }
        let Tank {
            used,
            raised,
            sludge,
            smoke,
        } = self;
        used.hash(h);
        for Toggle { on, laid, behind } in [sludge, smoke] {
            on.hash(h);
            laid.hash(h);
            behind.hash(h);
        }
        // Nothing without research's room: a tank without it hashes as before it.
        if *raised > 0 {
            raised.hash(h);
        }
    }
}

/// The tank of a new object of `kind` (module docs): full or empty as its type's def says, every toggle off, for a
/// type with a tank; `None` for every other.
pub(crate) fn fresh(kind: ObjectKind) -> Option<Tank> {
    raised(kind, 0.0)
}

/// The tank of a new object of `kind` whose owner's research adds `points` to its capacity (`Effect::Capacity`,
/// `Sim::new_object`): as [`fresh`], at the larger capacity.
pub(crate) fn raised(kind: ObjectKind, points: f32) -> Option<Tank> {
    let def = kind.def().unit.as_ref()?.tank.as_ref()?;
    let raised = pool::units(points);
    let max = capacity(def).saturating_add(raised);
    let mut tank = Tank {
        raised,
        ..Tank::default()
    };
    tank.set(Pool {
        level: pool::start(&def.pool, max),
        max,
    });
    Some(tank)
}

/// The tank def of a unit of type `of`, if it has a tank.
pub fn tank_def(of: ObjectKind) -> Option<&'static TankDef> {
    of.def().unit.as_ref()?.tank.as_ref()
}

/// The toggle def of a unit of type `of` that lays `kind`, if it has one.
pub fn toggle_def(of: ObjectKind, kind: PatchKind) -> Option<&'static ToggleDef> {
    of.def().unit.as_ref()?.toggle(kind)
}

/// `amount` units of charge in fixed point (`pool::ONE` to the unit), to the nearest, and at least 1, so that a tank
/// always drains and fills (`Ruleset::check` bounds a capacity to what fits: `ruleset/check.rs`).
fn fixed(amount: f32) -> u32 {
    pool::units(amount).max(1)
}

/// A tank's capacity, of tank def `def`, in fixed point: 200 units, 13 107 200.
pub fn capacity(def: &TankDef) -> u32 {
    fixed(def.pool.max)
}

/// What the toggle `def` drains in a tick in which its unit moved `moved` space units, in fixed point (module docs):
/// its rate's tick (`ToggleDef::drain`) for the spot it lays again, and as much for each grid unit moved. At 12.5 a
/// second, 25 600 parked and 28 600 at 7.5 su a tick.
pub fn drain(def: &ToggleDef, moved: f32) -> u32 {
    fixed(per_sec(def.drain) * (1.0 + moved / SU_PER_GU))
}

/// What a Vault refills a tank of `def` a tick, in fixed point: 10 per second, 20 480 ([`pool::gain`]).
pub fn refill(def: &TankDef) -> u32 {
    pool::gain(def.pool.refill, served())
}

/// A tick's regeneration of a tank, which a Vault serves ([`Regen`]): no units inside it, no timed effects.
fn served() -> Regen<fn() -> u32> {
    Regen {
        inside: || 0,
        serviced: true,
        factor: Ratio::ONE,
        boost: 0,
    }
}

/// `o` switches its toggle of `kind` on or `off` (module docs; `Ability::Sludge`, `Ability::Cover`): on, if its tank
/// switches it on ([`Tank::switches_on`]; the gate has refused the press otherwise); off, its trail ends. A unit
/// without the toggle is left be.
pub(crate) fn switch(o: &mut Object, kind: PatchKind, on: bool) {
    let (Some(def), Some(_)) = (tank_def(o.kind), toggle_def(o.kind, kind)) else {
        return;
    };
    // A mode change ends a damage ramp under way (`systems/mechanics/damage_ramp.md > Rules`).
    if let Some(attack) = &mut o.attack {
        attack.end_ramp();
    }
    let Some(tank) = &mut o.tanks else {
        return;
    };
    match on {
        true if tank.switches_on(def) => tank.get_mut(kind).on = true,
        true => {}
        false => tank.get_mut(kind).off(),
    }
}

/// A Vault's tick for `o` (`network::services`): its tank fills a tick's refill ([`Pool::regenerate`]), up to full.
pub(crate) fn refill_tanks(o: &mut Object) {
    let (Some(tank), Some(def)) = (&mut o.tanks, tank_def(o.kind)) else {
        return;
    };
    let mut pool = tank.pool(def);
    pool.regenerate(def.pool.refill, served());
    tank.set(pool);
}

/// `tank`, of a tank def `def`, drains `drained` (the tick's drain of its toggles on), every toggle going off once it
/// is empty (module docs).
pub(crate) fn drain_by(tank: &mut Tank, def: &TankDef, drained: u32) {
    let mut pool = tank.pool(def);
    pool.drain(drained);
    tank.set(pool);
    if pool.is_empty() {
        tank.switch_off();
    }
}
