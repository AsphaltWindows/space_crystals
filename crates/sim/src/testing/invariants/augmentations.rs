//! The augmentation invariant A1: only augmentable kinds carry an augmentation. An
//! object, on the map or held off it (`Sim::held`), has an Augmentation only if its kind can be augmented
//! (`UnitDef::augmentable`, `augmentation::is_augmentable`; `factions/cults/augmentation.md > Eligibility`).
//! A unit loses its Augmentations as it changes into a kind that can't
//! have them (`Sim::change_kind`, `Sim::train`, `factions/cults/augmentation.md > Persistence`), and gets them only
//! through `augmentation::set`, which gives none to such a kind: the Altar's orders as the unit comes out
//! (`Sim::augment`), and `DebugCommand::SetAugmentation`, which refuses such a kind (`Reject::NotAugmentable`). And
//! only a neutral unit keeps a player's research, a defeated player's, and only one whose stats follow it: an
//! Augmentation, or a weapon or armour that its levels raise (`economy::defeat::keeps_research`, at that player's
//! frozen levels). It is set as a defeated player's units turn neutral (`economy::defeat`), never otherwise.

use super::{Violation, every_object};
use crate::augmentation;
use crate::economy::defeat;
use crate::sim::Sim;

/// A1: no object of a kind that can't be augmented has an Augmentation, and only a neutral unit whose stats follow it
/// keeps a defeated player's research (module docs).
pub(crate) fn augmentations(sim: &Sim) -> Result<(), Violation> {
    for (o, held) in every_object(sim) {
        if let Some(player) = o.kept_research {
            let defeated = sim.player(player).is_some_and(|p| p.is_defeated());
            let follows = defeat::keeps_research(o, sim.research().lines(Some(player)));
            if o.owner.is_some() || !defeated || !follows {
                return Err(Violation {
                    invariant: "A1",
                    message: format!(
                        "#{} ({:?}) of {:?} keeps the research of {player:?}, defeated: {defeated}, follows it: {follows}",
                        o.id.0, o.kind, o.owner
                    ),
                    at: o.pos,
                });
            }
        }
        if !o.augmentation.is_none() && !augmentation::is_augmentable(o.kind) {
            let held = if held { " (held)" } else { "" };
            return Err(Violation {
                invariant: "A1",
                message: format!(
                    "#{} ({:?}){held} has {:?}, and its kind can't be augmented",
                    o.id.0, o.kind, o.augmentation
                ),
                at: o.pos,
            });
        }
    }
    Ok(())
}
