//! A pool: what an object fills and spends, of one kind for its two uses (`systems/mechanics/energy_and_effects.md >
//! Energy pools`, `systems/mechanics/energy_and_effects.md > Drain toggle`): an object's energy, which its spells
//! spend (`crate::energy`), and a unit's tank, which its toggles drain (`crate::patches::tank`).
//!
//! - **The def**: `defs::PoolDef`, in points: its maximum, its start (`defs::PoolStart`), how it refills
//!   (`defs::Refill`: a rate, a rate for each unit inside, or a service of its owner's network) and the least it holds
//!   for a toggle to switch on with.
//! - **The fixed point**: one for both uses, [`ONE`] (`economy::RATIO_ONE`, `ARCHITECTURE.md > Determinism`) to a
//!   point, so that every rate of the design adds up exactly and a threshold compares exactly: 0.5 a second is 2048 a
//!   tick ([`per_tick`]). Each use rounds its def's numbers its own way: the energy to the nearest, the tank to the
//!   nearest but at least 1, so that a tank always drains and fills (`patches::capacity`).
//! - **The state**: [`Pool`], its level and its maximum. Each use keeps its own number in its object, which the state
//!   hash and the saves write as they are: the energy its level (`Object::energy`), the tank how much of it is used
//!   (`patches::Tank::used`, 0 full); each makes a [`Pool`] of it to fill, spend or drain it.
//! - **Regeneration** ([`Pool::regenerate`]): the one step of both, a tick's refill up to the maximum, with what each
//!   use adds as its parameters ([`Regen`]): the units inside a structure, the network's service, the factor research
//!   gives its own rate (`crate::energy::rate_factor`), and the timed effects' boost (`crate::buffs::energy_bonus`).

use crate::defs::{PoolDef, PoolStart, Ratio, Refill};
use crate::economy::RATIO_ONE;
use crate::units::per_sec;

/// A point of a pool, in fixed point.
pub const ONE: u32 = RATIO_ONE;

/// `points` in fixed point, to the nearest: exact for every number of the design (a whole number of points, or a rate
/// such as 0.5 or 0.25 a second, [`per_tick`]); none below 0.
pub fn units(points: f32) -> u32 {
    (points * ONE as f32).round() as u32
}

/// `units` in fixed point in points: for what shows a pool (the client's bars and InfoPanel).
pub fn points(units: u32) -> f32 {
    units as f32 / ONE as f32
}

/// What `per_second` points a second come to in a tick, in fixed point: per second × `RATIO_ONE` /
/// [`TICKS_PER_SECOND`](crate::units::TICKS_PER_SECOND), through [`per_sec`].
pub fn per_tick(per_second: f32) -> u32 {
    units(per_sec(per_second))
}

/// What a pool of `def` with a maximum of `max` (fixed point) holds as its object comes into the game, or becomes of
/// its type.
pub fn start(def: &PoolDef, max: u32) -> u32 {
    match def.start {
        PoolStart::At(points) => units(points),
        PoolStart::Full => max,
        PoolStart::Empty => 0,
    }
}

/// What a tick's regeneration of a pool takes besides its def ([`Pool::regenerate`]): each use's own.
pub struct Regen<F> {
    /// How many units are inside its structure: asked only of a pool that refills by them (`Refill::PerUnitInside`).
    pub inside: F,
    /// Whether a service of its owner's network serves it this tick (`Refill::Service`: a Vault's, of a tank).
    pub serviced: bool,
    /// What its own rate a tick (for one that refills by the units inside, each one's) is multiplied by, rounded down,
    /// before the boost: 1, or what research gives an energy pool (`crate::energy::rate_factor`).
    pub factor: Ratio,
    /// What its timed effects add a tick, fixed point (`crate::buffs::energy_bonus`).
    pub boost: u32,
}

/// A pool as it is, in fixed point (module docs): its level, from 0 (empty) to its maximum (full).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Pool {
    /// What it holds.
    pub level: u32,
    /// The most it holds.
    pub max: u32,
}

impl Pool {
    /// Whether it holds nothing.
    pub fn is_empty(&self) -> bool {
        self.level == 0
    }

    /// What it holds, the share of its maximum, from 0 (empty) to 1 (full): what a gauge shows.
    pub fn fraction(&self) -> f32 {
        self.level as f32 / self.max as f32
    }

    /// Whether it holds at least `need` (fixed point).
    pub fn holds(&self, need: u32) -> bool {
        self.level >= need
    }

    /// It spends `cost` (fixed point), if it holds that much, and says whether it did: all of it or nothing.
    pub fn spend(&mut self, cost: u32) -> bool {
        match self.level.checked_sub(cost) {
            Some(left) => {
                self.level = left;
                true
            }
            None => false,
        }
    }

    /// It drains `by` (fixed point), down to empty at most.
    pub fn drain(&mut self, by: u32) {
        self.level = self.level.saturating_sub(by);
    }

    /// It gains `gain` (fixed point), up to its maximum: never above it.
    pub fn fill(&mut self, gain: u32) {
        self.level = self.level.saturating_add(gain).min(self.max);
    }

    /// A tick's regeneration (module docs): its def's refill ([`gain`]) and its timed effects' boost, up to its
    /// maximum.
    pub fn regenerate(&mut self, refill: Refill, by: Regen<impl FnOnce() -> u32>) {
        self.fill(gain(refill, by));
    }
}

/// What a pool that refills by `refill` gains in a tick, fixed point, with `by` (module docs): its rate by its factor
/// (for each unit inside, for one that refills by them; while its owner's network serves it, at least 1, for one that
/// refills by a service), and its timed effects' boost.
pub fn gain(refill: Refill, by: Regen<impl FnOnce() -> u32>) -> u32 {
    let factor = by.factor;
    let own = |rate: f32| times(per_tick(rate), factor);
    let rate = match refill {
        Refill::PerSecond(rate) => own(rate),
        Refill::PerUnitInside(rate) => own(rate).saturating_mul((by.inside)()),
        Refill::Service(rate) if by.serviced => own(rate).max(1),
        Refill::Service(_) => 0,
    };
    rate.saturating_add(by.boost)
}

/// `rate` × `factor`, rounded down: `rate` itself at 1.
fn times(rate: u32, factor: Ratio) -> u32 {
    if factor.is_one() || factor.den == 0 {
        return rate;
    }
    let scaled = u64::from(rate) * u64::from(factor.num) / u64::from(factor.den);
    scaled.min(u64::from(u32::MAX)) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rates of each kind of refill, a tick: the rate itself, by the units inside, and a service's only while it
    /// serves, at least 1; the boost on top of each; up to the maximum.
    #[test]
    fn a_pool_regenerates_by_its_refill_and_its_boost_up_to_its_maximum() {
        let by = |inside: u32, serviced, boost| Regen {
            inside: move || inside,
            serviced,
            factor: Ratio::ONE,
            boost,
        };
        assert_eq!(gain(Refill::PerSecond(0.5), by(3, true, 0)), 2048);
        assert_eq!(gain(Refill::PerUnitInside(0.25), by(3, false, 0)), 3 * 1024);
        assert_eq!(gain(Refill::PerUnitInside(0.25), by(0, false, 0)), 0);
        assert_eq!(gain(Refill::Service(10.0), by(0, true, 0)), 40_960);
        assert_eq!(gain(Refill::Service(10.0), by(0, false, 0)), 0);
        assert_eq!(gain(Refill::Service(1e-9), by(0, true, 0)), 1, "at least 1");
        assert_eq!(gain(Refill::PerSecond(0.5), by(0, false, 4096)), 2048 + 4096);
        let mut pool = Pool { level: 99, max: 100 };
        pool.regenerate(Refill::PerSecond(0.5), by(0, false, 0));
        assert_eq!(pool, Pool { level: 100, max: 100 }, "never above the maximum");
    }

    /// A factor scales its own rate, each unit's for one that refills by the units inside, rounded down, and never the
    /// boost.
    #[test]
    fn a_factor_scales_the_own_rate_and_not_the_boost() {
        let by = |inside: u32, boost, factor| Regen {
            inside: move || inside,
            serviced: false,
            factor,
            boost,
        };
        let quarter = Ratio::new(5, 4);
        assert_eq!(gain(Refill::PerSecond(0.5), by(0, 0, quarter)), 2560);
        assert_eq!(gain(Refill::PerSecond(0.75), by(0, 0, quarter)), 3840);
        assert_eq!(gain(Refill::PerSecond(0.5), by(0, 4096, quarter)), 2560 + 4096);
        assert_eq!(gain(Refill::PerUnitInside(0.25), by(3, 0, quarter)), 3 * 1280);
        let third = Ratio::new(1, 3);
        assert_eq!(gain(Refill::PerSecond(0.5), by(0, 0, third)), 682, "rounded down");
    }

    /// Spending is all of a cost or nothing; draining stops at empty.
    #[test]
    fn a_pool_spends_all_or_nothing_and_drains_to_empty() {
        let mut pool = Pool { level: 10, max: 20 };
        assert!(!pool.spend(11) && pool.level == 10);
        assert!(pool.spend(10) && pool.is_empty());
        pool.fill(5);
        pool.drain(8);
        assert!(pool.is_empty() && pool.holds(0) && !pool.holds(1));
    }
}
