//! Work speed and repair price from research (`factions/gdo/structures/career_campus.md > Mechanical Expertise`;
//! `core/tech_and_research.md > Research > Shared Rules` 1): what the technologies' [`Effect`]s do to a worker's work,
//! gathered from every player's completed technologies ([`WorkSpeeds::of`]) in each tick's steps that do work, so that
//! work under way follows a technology from the tick it completes. Nothing is stored on the units.
//!
//! - **Work** ([`Effect::Work`]): a worker's job of F frames takes F' = F × the effect's ratio, rounded to the nearest
//!   frame, at least one ([`Ratio::frames`]). Its progress, in fixed point
//!   (`crate::progress`), steps ceil(`RATIO_ONE` × F / F') a tick ([`Ratio::step`]), so that a job begun with the
//!   effect ends in exactly F' ticks, and one under way keeps what it has done and goes on at the new step. The
//!   readers: a site's builders (`Sim::step_sites`: the worker held inside, or each worker of a site built from
//!   outside, so that n of them still build n times as fast), a stock's purchase (`stock::step`), and a repair
//!   (`Sim::step_repairs`), whose rate is a speed rather than a job's end: a repairer restores the MaxHP over its
//!   repair's frames × the ratio ([`Ratio::speed`]), and several add up.
//! - **Repair price** ([`Effect::RepairPrice`]): a repairer's price per HP × the effect's ratio. The payment follows
//!   from the HP alone (`hp_restoration::repair`), so a change mid-repair is safe. With the repair's time and its price
//!   per HP × the same ratio, the spend per second stays as it was and a whole repair costs that ratio of its price
//!   (`factions/gdo/structures/career_campus.md > Mechanical Expertise`).
//! - **Whose**: the worker's owner's completed technologies. A neutral unit does no work, so its ratios are 1. Two
//!   effects on one kind's work multiply.
//! - **Cheap**: a player without technologies brings none, and with no effect among the players' technologies a
//!   lookup is one check.

#[cfg(test)]
mod tests;

use crate::defs::{Effect, Job, ObjectKind, Ratio};
use crate::ids::PlayerId;
use crate::player::Player;

/// The work effects of the players' completed technologies (module docs), as a tick's steps read them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WorkSpeeds {
    /// Each effect, beside the player whose technology it is; empty while none of the players' technologies has one.
    effects: Vec<(PlayerId, Effect)>,
}

impl WorkSpeeds {
    /// No one's: every ratio 1. For an object outside any game.
    pub const NONE: WorkSpeeds = WorkSpeeds { effects: Vec::new() };

    /// The effects of `players`' completed technologies (`Player::techs`, `TechDef::effects`).
    pub fn of(players: &[Player]) -> Self {
        let effects = (players.iter())
            .flat_map(|p| (p.techs.iter()).flat_map(move |tech| tech.def().effects.iter().map(move |&e| (p.id, e))))
            .collect();
        Self { effects }
    }

    /// These effects, each with its player's id: for tests, with test values.
    pub fn from_effects(effects: impl IntoIterator<Item = (PlayerId, Effect)>) -> Self {
        Self {
            effects: effects.into_iter().collect(),
        }
    }

    /// The ratio of the time a unit of `kind` owned by `owner` takes for its `job` ([`Effect::Work`]); 1 for a
    /// neutral unit.
    pub fn time(&self, owner: Option<PlayerId>, kind: ObjectKind, job: Job) -> Ratio {
        self.product(owner, |effect| match *effect {
            Effect::Work { kinds, job: of, time } if of == job && kinds.contains(&kind) => Some(time),
            _ => None,
        })
    }

    /// The ratio of the price per HP of a repair by a unit of `kind` owned by `owner` ([`Effect::RepairPrice`]); 1 for
    /// a neutral unit.
    pub fn repair_price(&self, owner: Option<PlayerId>, kind: ObjectKind) -> Ratio {
        self.product(owner, |effect| match *effect {
            Effect::RepairPrice { kinds, price } if kinds.contains(&kind) => Some(price),
            _ => None,
        })
    }

    /// The product of `owner`'s effects' ratios that `ratio` picks: 1 for none, and for no owner.
    fn product(&self, owner: Option<PlayerId>, ratio: impl Fn(&Effect) -> Option<Ratio>) -> Ratio {
        if self.effects.is_empty() {
            return Ratio::ONE;
        }
        let Some(owner) = owner else {
            return Ratio::ONE;
        };
        (self.effects.iter())
            .filter(|(player, _)| *player == owner)
            .filter_map(|(_, effect)| ratio(effect))
            .fold(Ratio::ONE, Ratio::then)
    }
}
