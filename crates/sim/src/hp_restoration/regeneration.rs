//! HP regained over time, by the object itself, at a rate a second (`systems/mechanics/hp_restoration.md > Archetype:
//! Regeneration`): one rule for every such regeneration, a share of the MaxHP or a flat amount. A unit inside the
//! Tunnel Network (`factions/syndicate/tunnels.md > Regeneration inside`: `network::Held::regenerate`) and a completed
//! Tunnel expansion while its Tunnel lives (`factions/syndicate/structures/README.md > Tunnel Expansions`:
//! `sim/expansions.rs`) regain a share; a Health buff (`crate::buffs`) and a Healing area (`super::healing`) a flat
//! amount. The decay of a neutral expansion is the same share the other way, counted out exactly so that its last tick
//! is known (`sim/tunnels.rs`); the Shields regenerate a fixed amount a tick (`crate::shields`).

use crate::augmentation::Research;
use crate::object::Object;
use crate::units::TICKS_PER_SECOND;

/// How fast an object regenerates ([`regenerate`]), a second.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(crate) enum Rate {
    /// This share of its MaxHP a second.
    Share(f32),
    /// This many HP a second.
    Flat(f32),
}

/// One tick of regeneration of `o` at `rate`, up to its MaxHP: its Augmentations' included, at its owner's levels in
/// `research` (`Object::max_hp_with`). Nothing for an object without HP.
pub(crate) fn regenerate(o: &mut Object, rate: Rate, research: Research) {
    let (Some(hp), Some(max)) = (o.hp, o.max_hp_with(research)) else {
        return;
    };
    if hp < max {
        let gain = match rate {
            Rate::Share(share_per_second) => max * (share_per_second / TICKS_PER_SECOND as f32),
            Rate::Flat(per_second) => per_second / TICKS_PER_SECOND as f32,
        };
        o.hp = Some((hp + gain).min(max));
    }
}
