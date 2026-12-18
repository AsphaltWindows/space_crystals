//! Attack speed (`systems/combat.md > AttackSpeed`): the factor that speed effects make, as an exact fraction
//! ([`SpeedFactor`], one term per effect), and the frames of a weapon's phases at that factor ([`frames`]). The
//! Augmentations' Metabolism increments make one term (`crate::augmentation`), and Inspire another (`crate::buffs`);
//! movement speed takes the same factor, unrounded (`Object::movement`).
//!
//! How the phases share the rounded cycle is the Director's choice: first the minimums (a phase whose exact
//! proportional share is below its minimum takes its minimum and leaves the share-out, and the others share what is
//! left, until no share is below its minimum), then the largest remainders (each phase takes the floor of its exact
//! share, and the frames left go one each to the largest remainders, the earlier phase first on a tie: Aim, Firing,
//! Cooldown, Reload). All in integers, so that the halves round up exactly and the sim stays deterministic.

use crate::defs::AttackAttrs;
use crate::ruleset::rules;

/// A speed factor, `num / den`, kept in lowest terms: 1 for no effect, and the terms of several effects multiplied
/// ([`SpeedFactor::times`]).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SpeedFactor {
    num: u64,
    den: u64,
}

impl Default for SpeedFactor {
    fn default() -> Self {
        Self::ONE
    }
}

impl SpeedFactor {
    /// No change.
    pub const ONE: SpeedFactor = SpeedFactor { num: 1, den: 1 };

    /// `percent` faster (slower for a negative one): +15 is 115/100. **Placeholder (not in the design: a factor of 0
    /// or less)**: never below 1/100.
    pub fn percent(percent: i64) -> Self {
        Self::reduced((100 + percent).max(1) as u64, 100)
    }

    /// An attack cycle `percent` percent of its own: 150 is 100/150, two thirds as fast. **Placeholder (not in the
    /// design: a cycle of 0 or less)**: never below 1%.
    pub fn cycle_percent(percent: i64) -> Self {
        Self::reduced(100, percent.max(1) as u64)
    }

    /// Both factors at once, multiplied (`systems/combat.md > AttackSpeed`).
    pub fn times(self, other: SpeedFactor) -> Self {
        Self::reduced(self.num * other.num, self.den * other.den)
    }

    /// Whether it changes nothing.
    pub fn is_one(self) -> bool {
        self.num == self.den
    }

    /// `x` times it, unrounded: a top speed.
    pub fn of(self, x: f32) -> f32 {
        x * self.num as f32 / self.den as f32
    }

    fn reduced(num: u64, den: u64) -> Self {
        let (mut a, mut b) = (num, den);
        while b != 0 {
            (a, b) = (b, a % b);
        }
        let g = a.max(1);
        Self {
            num: num / g,
            den: den / g,
        }
    }
}

/// `attrs` at `factor` (module docs): its attack cycle (Aim + Firing + Cooldown + Reload) divided by `factor`, rounded
/// once to the nearest frame, halves up, and no shorter than its phases' minimums
/// (`rules().tuning.combat.min_firing_ticks`, `min_phase_ticks`); the phases sharing it in proportion to their own
/// lengths. A phase that `attrs` doesn't have (0 frames) stays without one: **Placeholder (not in the design: no
/// weapon that takes the factor has one)**. `attrs` itself at a factor of 1.
pub fn frames(attrs: &AttackAttrs, factor: SpeedFactor) -> AttackAttrs {
    if factor.is_one() {
        return *attrs;
    }
    let tuning = &rules().tuning.combat;
    let base = [
        attrs.aim_ticks,
        attrs.firing_ticks,
        attrs.cooldown_ticks,
        attrs.reload_ticks,
    ]
    .map(u64::from);
    // A multi-hit attack's Firing holds its deliveries, 1 tick apart at the least, after a tick of lead-in.
    let least = [
        tuning.min_phase_ticks,
        tuning.min_firing_ticks.max(u32::from(attrs.hit_count)),
        tuning.min_phase_ticks,
        tuning.min_phase_ticks,
    ];
    let least: [u64; 4] = std::array::from_fn(|i| u64::from(least[i]).min(base[i]));
    let total: u64 = base.iter().sum();
    let rounded = (2 * total * factor.den + factor.num) / (2 * factor.num);
    let [aim, firing, cooldown, reload] = share(base, least, rounded.max(least.iter().sum())).map(|n| n as u32);
    AttackAttrs {
        aim_ticks: aim,
        firing_ticks: firing,
        cooldown_ticks: cooldown,
        reload_ticks: reload,
        hit_interval: hit_interval(attrs, firing),
        ..*attrs
    }
}

/// The HitInterval of a multi-hit attack whose Firing takes `firing` ticks at a speed factor
/// (`systems/mechanics/multi_hit_attacks.md`): its own scaled as its Firing is, rounded to the nearest tick, halves up,
/// and at least 1; and at most what keeps its deliveries within `firing` after a tick of lead-in, as
/// `ruleset::check` holds the unscaled ones. A single-hit attack's, unchanged.
fn hit_interval(attrs: &AttackAttrs, firing: u32) -> u8 {
    let gaps = u32::from(attrs.hit_count).saturating_sub(1);
    if gaps == 0 || attrs.firing_ticks == 0 {
        return attrs.hit_interval;
    }
    let (interval, base) = (u64::from(attrs.hit_interval), u64::from(attrs.firing_ticks));
    let scaled = (2 * interval * u64::from(firing) + base) / (2 * base);
    let widest = u64::from(firing.saturating_sub(1) / gaps);
    scaled.min(widest).clamp(1, u64::from(u8::MAX)) as u8
}

/// `cycle` frames shared among phases of lengths `base` in proportion, none below its `least` (module docs). `cycle`
/// is at least the sum of `least`.
fn share(base: [u64; 4], least: [u64; 4], cycle: u64) -> [u64; 4] {
    let mut fixed = [false; 4];
    let (left, weight) = loop {
        let left = cycle - (0..4).filter(|&i| fixed[i]).map(|i| least[i]).sum::<u64>();
        let weight: u64 = (0..4).filter(|&i| !fixed[i]).map(|i| base[i]).sum();
        let below: Vec<usize> = (0..4)
            .filter(|&i| !fixed[i] && base[i] * left < least[i] * weight)
            .collect();
        if below.is_empty() || weight == 0 {
            break (left, weight);
        }
        for i in below {
            fixed[i] = true;
        }
    };
    let mut phases = least;
    if weight == 0 {
        return phases;
    }
    let mut remainders = Vec::with_capacity(4);
    for i in (0..4).filter(|&i| !fixed[i]) {
        phases[i] = base[i] * left / weight;
        remainders.push((base[i] * left % weight, i));
    }
    let spare = left - remainders.iter().map(|&(_, i)| phases[i]).sum::<u64>();
    remainders.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    for &(_, i) in remainders.iter().take(spare as usize) {
        phases[i] += 1;
    }
    phases
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::defs::ObjectKind;

    fn recruit() -> AttackAttrs {
        ObjectKind::Recruit.def().unit.as_ref().unwrap().attack.unwrap()
    }

    fn phases(attrs: &AttackAttrs) -> [u32; 4] {
        [
            attrs.aim_ticks,
            attrs.firing_ticks,
            attrs.cooldown_ticks,
            attrs.reload_ticks,
        ]
    }

    /// The Recruit's factor at `metabolism` increments, inspired or not.
    fn factor(metabolism: i64, inspired: bool) -> SpeedFactor {
        let inspire = if inspired {
            SpeedFactor::percent(25)
        } else {
            SpeedFactor::ONE
        };
        SpeedFactor::percent(15 * metabolism).times(inspire)
    }

    /// `systems/combat.md > AttackSpeed`'s example, every row, plain and inspired, with the phases the share-out gives
    /// (module docs), which sum to the cycle.
    #[test]
    fn the_recruit_s_cycle_at_each_metabolism_plain_and_inspired() {
        assert_eq!(phases(&recruit()), [4, 16, 2, 2]);
        let rows: [(i64, [u32; 4], [u32; 4]); 6] = [
            (-3, [7, 29, 4, 4], [6, 23, 3, 3]),
            (-1, [5, 19, 2, 2], [4, 15, 2, 2]),
            (0, [4, 16, 2, 2], [3, 13, 2, 1]),
            (2, [3, 12, 2, 1], [3, 10, 1, 1]),
            (4, [3, 10, 1, 1], [2, 8, 1, 1]),
            (6, [2, 9, 1, 1], [2, 6, 1, 1]),
        ];
        let cycles = [
            (-3, 44, 35),
            (-1, 28, 23),
            (0, 24, 19),
            (2, 18, 15),
            (4, 15, 12),
            (6, 13, 10),
        ];
        for ((metabolism, plain, inspired), (_, plain_cycle, inspired_cycle)) in rows.into_iter().zip(cycles) {
            for (inspire, expected, cycle) in [(false, plain, plain_cycle), (true, inspired, inspired_cycle)] {
                let attrs = frames(&recruit(), factor(metabolism, inspire));
                assert_eq!(phases(&attrs), expected, "{metabolism}, inspired {inspire}");
                assert_eq!(
                    phases(&attrs).iter().sum::<u32>(),
                    cycle,
                    "{metabolism}, inspired {inspire}"
                );
                assert_eq!(attrs.damage, recruit().damage, "only the frames");
            }
        }
    }

    /// No cycle is shorter than the minimums' sum (`systems/combat.md > AttackSpeed`), 5 frames at 32, the Firing at 2
    /// and every other phase at 1: each minimum is a time rounded to whole frames at the rate, FiringDuration's 1/16 s
    /// being 2 frames at 32 and the others' 1/32 s 1 frame. A factor of 1 changes nothing; and a top speed takes the
    /// factor unrounded: +90% and Inspire's ×1.25 on 2 su a tick.
    #[test]
    fn the_shortest_cycle_is_five_frames() {
        assert_eq!(phases(&frames(&recruit(), SpeedFactor::percent(900))), [1, 2, 1, 1]);
        assert_eq!(frames(&recruit(), SpeedFactor::ONE), recruit());
        assert_eq!(SpeedFactor::percent(90).times(SpeedFactor::percent(25)).of(2.0), 4.75);
    }

    /// A multi-hit attack's HitInterval scales with its cycle (`systems/mechanics/multi_hit_attacks.md`): 3 hits 4
    /// frames apart in a cycle of 4, 10, 4 and 2 frames. Twice as fast, the cycle is 2, 5, 2, 1 and the hits 2 apart,
    /// the first after a frame of Firing; ten times as fast, the Firing keeps the 3 frames that hold its hits 1 apart
    /// after its lead-in. A single-hit attack's stays without one.
    #[test]
    fn a_multi_hit_attack_s_interval_scales_with_its_cycle() {
        let salvo = AttackAttrs {
            aim_ticks: 4,
            firing_ticks: 10,
            cooldown_ticks: 4,
            reload_ticks: 2,
            hit_count: 3,
            hit_interval: 4,
            ..recruit()
        };
        let twice = frames(&salvo, SpeedFactor::percent(100));
        assert_eq!((phases(&twice), twice.hit_interval), ([2, 5, 2, 1], 2));
        let tenfold = frames(&salvo, SpeedFactor::percent(900));
        assert_eq!((phases(&tenfold), tenfold.hit_interval), ([1, 3, 1, 1], 1));
        assert_eq!(frames(&salvo, SpeedFactor::ONE), salvo);
        assert_eq!(frames(&recruit(), SpeedFactor::percent(100)).hit_interval, 0);
    }
}
