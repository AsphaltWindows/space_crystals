//! The start jitter of StrideMovement units (`systems/units.md > StrideMovement > Rules`, Start jitter;
//! `core/scale.md > FramesPerSecond`), while the game's option is on (`SimConfig::start_jitter`).
//!
//! A command given to a unit marks it (`sim::commands`). The next time the marked unit sets off on an order in phase 5a
//! (`orders::run::update`: the order starts and sends it somewhere), the mark clears and the unit draws a wait of 0, 1
//! or 2 ticks ([`draw`]). During the wait its order is its own, but its movement carries on as it was: phase 5d steps
//! the walk stashed when it set off in place of its new leg ([`Wait`]; [`swap_in`], [`swap_back`]), and the new path
//! starts in the tick the wait ends.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::ids::ObjectId;
use crate::mover::{MoveGoal, Mover};
use crate::object::Object;
use crate::rng::Rng;
use crate::units::Tick;

/// A unit's start jitter: its mark and the wait it is in. Clear ([`Jitter::is_clear`]) unless the game's option is
/// on, and then left out of files and of the hash while clear (`mover/hash.rs`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Jitter {
    /// A command was given to the unit since it last set off on an order.
    pub marked: bool,
    /// The unit's current order began while it was marked: its first leg is a set-off ([`Mover::go_to`]). Cleared when
    /// the unit sets off, and when it has no order left.
    pub fresh: bool,
    /// The unit set off in its turn of phase 5a ([`Mover::go_to`] while `fresh`). Phase 5a resets it before and after
    /// each unit's turn, so it is never set between turns: neither saved nor hashed.
    #[serde(skip)]
    pub went: bool,
    /// The wait the unit is in, if it drew one.
    pub wait: Option<Box<Wait>>,
}

/// A unit waiting to set off: the movement it carries on with until its new path starts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Wait {
    /// The tick the unit's new path starts in: phase 5d drops the wait at this tick, before the unit's step.
    pub until: Tick,
    /// The unit's movement as it was when it set off (its own `jitter` clear), which phase 5d steps in place of the
    /// unit's own until `until`.
    pub walk: Mover,
}

impl Jitter {
    /// No mark and no wait: the state of every unit while the option is off.
    pub fn is_clear(&self) -> bool {
        !self.marked && !self.fresh && self.wait.is_none()
    }

    /// The walk a unit carries on with if it sets off now: the one it is already waiting with, else its movement as it
    /// is, its own jitter clear (a stashed walk never holds another).
    pub fn snapshot(mover: &Mover) -> Mover {
        if let Some(wait) = &mover.jitter.wait {
            return wait.walk.clone();
        }
        let mut walk = mover.clone();
        walk.jitter = Jitter::default();
        walk
    }
}

/// The wait in ticks, 0, 1 or 2, of `unit` setting off in tick `tick`, from the game's jitter seed
/// (`Sim::jitter_seed`). A stream of its own, never the game's `Rng`, so that the option leaves the game's other draws
/// as they are.
pub fn draw(seed: u64, tick: Tick, unit: ObjectId) -> Tick {
    Rng::new(seed.wrapping_add(u64::from(tick)), u64::from(unit.0)).below(3)
}

/// A unit's own movement, held aside while phase 5d steps the walk it carries on with ([`swap_in`]): outside the walk,
/// which a stop in the step would clear.
pub(crate) struct Aside {
    id: ObjectId,
    own: Mover,
    until: Tick,
}

/// Phase 5d, before the movement step (`movement::step`): a unit whose wait ends in tick `tick` drops it, and its new
/// path starts in this step; each other waiting unit swaps in its walk, at its own speed factor, to be stepped in place
/// of its own movement, which comes back in [`swap_back`].
pub(crate) fn swap_in(objects: &mut BTreeMap<ObjectId, Object>, tick: Tick) -> Vec<Aside> {
    let mut aside = Vec::new();
    for o in objects.values_mut() {
        let Some(mover) = &mut o.mover else {
            continue;
        };
        let Some(wait) = mover.jitter.wait.take() else {
            continue;
        };
        if tick >= wait.until {
            // Its new path takes over: the stride of the walk it carried on with stops (`movement::stride`).
            mover.end_stride();
            continue;
        }
        let Wait { until, mut walk } = *wait;
        walk.speed_factor = mover.speed_factor;
        let own = std::mem::replace(mover, walk);
        aside.push(Aside { id: o.id, own, until });
    }
    aside
}

/// Phase 5d, after the movement step: each waiting unit takes back its own movement and stashes the walk again. Its
/// own takes what the step did to the walk (its motion and channels, its stride and the doorway it is in); the rest
/// waits, as a unit that waits for its path does (`movement::wait`): its stuck clock doesn't run, and what its
/// behaviour asked of this tick's step (`Mover::turn_to`, `Mover::brake`) lapses.
pub(crate) fn swap_back(objects: &mut BTreeMap<ObjectId, Object>, aside: Vec<Aside>, tick: Tick) {
    for Aside { id, mut own, until } in aside {
        let Some(mover) = objects.get_mut(&id).and_then(|o| o.mover.as_mut()) else {
            continue;
        };
        std::mem::swap(mover, &mut own);
        let walk = own;
        mover.velocity = walk.velocity;
        mover.locomotion = walk.locomotion;
        mover.orientation = walk.orientation;
        mover.stride = walk.stride;
        mover.stride_stop = walk.stride_stop;
        mover.stride_carry = walk.stride_carry;
        mover.momentum = walk.momentum;
        mover.pressed = walk.pressed;
        mover.exit = walk.exit;
        mover.exit_heading = walk.exit_heading;
        if mover.goal != MoveGoal::None {
            mover.last_progress = mover.last_progress.saturating_add(1).min(tick);
        }
        mover.turn_to = None;
        mover.creep_to = None;
        mover.brake = false;
        mover.jitter.wait = Some(Box::new(Wait { until, walk }));
    }
}
