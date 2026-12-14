//! Ability cooldowns (`systems/mechanics/ability_cooldowns.md`): the wait after a cast of a spell with a Cooldown
//! (`SpellDef::cooldown`), each spell's own on each caster (`Object::ability_cooldowns`), named by what the spell is
//! (`SpellKey`), so that a caster's timers stay its spells' when the rules are replaced between ticks.
//!
//! - **The start** ([`start`]): the cast, at once in the commands phase or when an order reaches it in the step after
//!   phase 5a (`Sim::cast_on`). Never the press: a cast refused, or a queued step dropped, starts nothing. A unit is
//!   born with none under way, every ability ready.
//! - **Refused while it runs** ([`ready`]): the gate refuses the spell with `Reject::CoolingDown`, as a queued step
//!   is dropped at its turn (`Sim::may_cast_on`). Each spell its own: a cast of one leaves the others as they are.
//! - **The wait** ([`step`]): every tick's economy phase, the tick of the cast's included, takes each one tick off, and
//!   drops it once none is left. So a cast in tick `t` with a Cooldown of `n` waits ticks `t` to `t + n - 1`, and its
//!   caster casts it again from tick `t + n`, as the Radar Station's Scan (`crate::cooldown`).
//! - **Paused in stasis** (`systems/mechanics/stasis.md`): a caster in stasis in a tick's economy phase
//!   (`crate::stasis::holds`) keeps its timers as they are, so a stasis of `s` ticks puts readiness off by `s`.
//! - **Off the map too** (`systems/mechanics/ability_cooldowns.md`): a unit held off the map (`Sim::held`: inside the
//!   Tunnel Network, among others) waits as one on it, the same phase stepping its timers (`Sim::step`, after
//!   `economy::step`). Stasis is the only pause.
//!
//! Unlike the Radar Station's cooldown, no Power slows these. The client's query is `Sim::ability_cooldown`
//! (`sim/ability_cooldown.rs`).

use serde::{Deserialize, Serialize};

use crate::defs::SpellKey;
use crate::hash::{StateHash, StateHasher};
use crate::object::Object;
use crate::sim::Reject;
use crate::sim::capabilities as cap;
use crate::units::Tick;

/// One spell's cooldown under way on its caster (module docs).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AbilityCooldown {
    /// The spell.
    pub spell: SpellKey,
    /// The ticks left before it may be cast again, at least 1.
    pub left: Tick,
}

impl StateHash for AbilityCooldown {
    fn hash(&self, h: &mut StateHasher) {
        self.spell.hash(h);
        self.left.hash(h);
    }
}

/// `o` casts `spell`, whose Cooldown is `ticks` (module docs): its wait starts, none for 0.
pub(crate) fn start(o: &mut Object, spell: SpellKey, ticks: Tick) {
    if ticks == 0 {
        return;
    }
    let timers = &mut o.ability_cooldowns;
    match timers.binary_search_by_key(&spell, |c| c.spell) {
        Ok(i) => timers[i].left = ticks,
        Err(i) => timers.insert(i, AbilityCooldown { spell, left: ticks }),
    }
}

/// The ticks left of `o`'s cooldown of `spell`, if one is under way.
pub fn left(o: &Object, spell: SpellKey) -> Option<Tick> {
    let timers = &o.ability_cooldowns;
    (timers.binary_search_by_key(&spell, |c| c.spell).ok()).map(|i| timers[i].left)
}

/// Whether `o` may cast `spell` now as far as its cooldown goes, or [`Reject::CoolingDown`] (module docs).
pub(crate) fn ready(o: &Object, spell: SpellKey) -> Result<(), Reject> {
    match left(o, spell) {
        Some(_) => Err(Reject::CoolingDown),
        None => Ok(()),
    }
}

/// The economy phase (module docs): each timer under way of `objects` one tick on, but a caster's in stasis.
pub(crate) fn step<'a>(objects: impl IntoIterator<Item = &'a mut Object>) {
    for o in objects {
        if o.ability_cooldowns.is_empty() || crate::stasis::holds(o) {
            continue;
        }
        for timer in &mut o.ability_cooldowns {
            timer.left -= 1;
        }
        o.ability_cooldowns.retain(|timer| timer.left > 0);
    }
}

/// `Object::ability_cooldowns` as a capability (`crate::sim::capabilities`): set by a cast, kept through a change of
/// kind.
pub(crate) struct AbilityCooldownsCapability;

impl cap::Capability for AbilityCooldownsCapability {
    fn tags(&self) -> &'static [u8] {
        &[44]
    }

    fn hash(&self, o: &cap::Object, h: &mut cap::StateHasher) {
        if !o.ability_cooldowns.is_empty() {
            h.tag(44);
            o.ability_cooldowns.hash(h);
        }
    }
}
