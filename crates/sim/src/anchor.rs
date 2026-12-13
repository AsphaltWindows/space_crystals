//! Anchored Teleport (`systems/mechanics/anchored_teleport.md`): an anchor launched by its caster
//! (`defs::AnchorDef`, `SpellDef::Anchor`), flying in a straight line until its flight ends. It is its caster's state
//! (`Object::anchor`), not a projectile of the store: it hits nothing, nothing blocks it, and a caster has one at most.
//!
//! - **The launch** (`Ability::PhaseAnchor`, `Sim::launch_anchor` in `sim/anchor.rs`): at once in the commands phase,
//!   from the caster's position toward the point, the caster keeping its orders (a CastArc of a full turn,
//!   `systems/mechanics/energy_and_effects.md > Cast source`). Its end ([`Anchor::to`]) is the point, or the point at
//!   its MaxDistance along that line if the point is farther (`systems/mechanics/anchored_teleport.md > Stage 1:
//!   launch`). It starts the spell's cooldown (`crate::ability_cooldown`).
//! - **The flight** ([`Anchor::at`]): its position at a tick is derived, never stepped: from the launch's position in
//!   the launch's tick to its end in [`Anchor::lands_at`], in proportion to the ticks elapsed, its flight
//!   `ceil(distance / speed)` ticks. So a moved caster leaves it flying on unchanged (`systems/mechanics/
//!   anchored_teleport.md > Stage 2: teleport`, The caster is moved during the flight).
//! - **The fizzle** (`Sim::step_anchors`): it is in flight through the commands phase of its [`Anchor::lands_at`],
//!   where it is at its end, and fizzles in that tick's economy phase (`SimEvent::AnchorFizzled`), the cooldown
//!   staying spent (`systems/mechanics/anchored_teleport.md > Stage 2: teleport`, Not used before the flight ends).
//! - **Its caster gone**: it goes with it at once, being its state (`systems/mechanics/anchored_teleport.md > Stage 2:
//!   teleport`, The caster dies during the flight), with no event.
//!
//! - **The teleport** (`Ability::PhaseShift`, `Sim::phase_shift` in `sim/anchor.rs`): while it flies, its caster, if
//!   it can act, teleports at once in the commands phase to where it is in that tick, else to the nearest spot where
//!   the caster fits (as a Transport's arrival, `sim/transport.rs`), keeping its orders, and the anchor is gone
//!   (`SimEvent::PhaseShifted`; `systems/mechanics/anchored_teleport.md > Stage 2: teleport`).
//!
//! **Shift-queueable** (`systems/mechanics/anchored_teleport.md > Stage 2: teleport`): each stage has its step of the
//! queue (`OrderKind::PhaseAnchor`, `OrderKind::PhaseShift`; `orders::anchor`), launched from where the unit stands at
//! its turn if it may then, or teleporting if its anchor still flies then, else dropped; a teleport step is given only
//! while the anchor flies. The client's query is `Sim::anchor_of`.

use glam::Vec2;
use serde::{Deserialize, Serialize};

use crate::defs::AnchorDef;
use crate::hash::{StateHash, StateHasher};
use crate::sim::capabilities as cap;
use crate::units::{Tick, gu};

/// An anchor in flight (module docs).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Anchor {
    /// Where it was launched from: its caster's position at the launch.
    pub from: Vec2,
    /// Where its flight ends.
    pub to: Vec2,
    /// The tick of its launch, in which it is at [`Anchor::from`].
    pub launched: Tick,
    /// The tick in which it reaches [`Anchor::to`] and fizzles, unless used first.
    pub lands_at: Tick,
}

impl Anchor {
    /// An anchor of `def` launched in tick `tick` from `from` toward `at` (module docs): to `at`, or to its
    /// MaxDistance along the line if `at` is farther.
    pub(crate) fn launch(def: &AnchorDef, from: Vec2, at: Vec2, tick: Tick) -> Anchor {
        let max = gu(def.max_distance);
        let line = at - from;
        let length = line.length();
        let (to, reach) = match length > max {
            true => (from + line * (max / length), max),
            false => (at, length),
        };
        // The flight from the reach, not from `to`'s distance, which rounding may put a hair past it.
        let flight = (reach / def.speed).ceil() as Tick;
        Anchor {
            from,
            to,
            launched: tick,
            lands_at: tick.saturating_add(flight),
        }
    }

    /// Where it is in tick `tick` (module docs): on its line at the share of its flight elapsed, at its end from
    /// [`Anchor::lands_at`] on.
    pub fn at(&self, tick: Tick) -> Vec2 {
        if tick >= self.lands_at {
            return self.to;
        }
        let elapsed = tick.saturating_sub(self.launched) as f32;
        let flight = (self.lands_at - self.launched) as f32;
        self.from + (self.to - self.from) * (elapsed / flight)
    }
}

impl StateHash for Anchor {
    fn hash(&self, h: &mut StateHasher) {
        self.from.hash(h);
        self.to.hash(h);
        self.launched.hash(h);
        self.lands_at.hash(h);
    }
}

/// [`crate::object::Object::anchor`]: an anchor in flight, hashed only while set. It names no other object, and its
/// caster's removal takes it.
pub(crate) struct AnchorCapability;

impl cap::Capability for AnchorCapability {
    fn tags(&self) -> &'static [u8] {
        &[46]
    }

    fn hash(&self, o: &cap::Object, h: &mut cap::StateHasher) {
        cap::tagged(h, 46, &o.anchor);
    }
}

#[cfg(test)]
mod tests;
