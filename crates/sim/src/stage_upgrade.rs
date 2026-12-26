//! A building upgraded in place to its next stage (`factions/colonists/structures/README.md > Portal Upgrade Line >
//! Upgrading a portal`): the Bio Portal to the Heavy Portal, the Heavy Portal to the Star Portal. A structure type
//! with an upgrade names it in its def (`StructureDef::upgrade`: the kind it becomes, its cost and its frames); the
//! rules are `sim/stage_upgrades.rs`'s.
//!
//! - **The order** (V, `Command::Upgrade` with `UpgradeCommand::Start`): only on a finished building of the player's
//!   with an empty build queue that isn't upgrading already, and paid when ordered. Several selected: each that can,
//!   in id order, while the bank pays, as group production (`systems/controls/selection.md > SelectionGroup > No
//!   smart-casting`).
//! - **During it** ([`StageUpgrade`] on the building, `Object::stage_upgrade`): the building stays its kind, with its
//!   stats, HP and Shields, exits and panel; it takes no production command but Set Rally, so it produces nothing;
//!   its frames run one a tick, as a Tunnel's upgrade (`sim/upgrades.rs`).
//! - **Cancel** (X, `UpgradeCommand::Cancel`): what was paid goes back in full, and nothing else changes.
//! - **Completion**: the building becomes the next kind in place, on its placement (footprint and orientation), its
//!   owner, rally point and selection kept (`Sim::change_kind`); its MaxHP and MaxShields become the new kind's and
//!   the current HP and Shields move by as much (`transform::follow_max`), so the damage it took stays.
//! - **Destroyed during it**: the upgrade goes with it, and nothing is refunded.

use serde::{Deserialize, Serialize};

use crate::defs::{ObjectKind, Recipe};
use crate::economy::Price;
use crate::hash::{StateHash, StateHasher};
use crate::progress::Progress;
use crate::sim::capabilities as cap;

/// A building's upgrade under way (module docs): the kind it becomes, its frames, and what its owner paid, which a
/// cancel gives back.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageUpgrade {
    pub to: ObjectKind,
    pub progress: Progress,
    /// What its owner paid, its recipe's price as charged (`Recipe::price`, `Price::charged`).
    pub paid: Price,
}

impl StageUpgrade {
    /// The upgrade `recipe` describes, just ordered: none of its frames done, its price paid.
    pub fn new(recipe: &Recipe) -> Self {
        StageUpgrade {
            to: recipe.kind,
            progress: Progress::new(recipe.frames),
            paid: recipe.price().charged(),
        }
    }
}

impl StateHash for StageUpgrade {
    fn hash(&self, h: &mut StateHasher) {
        self.to.hash(h);
        self.progress.hash(h);
        // Its Space Crystals and Supplies alone while it paid nothing else, so that such a price hashes as the goldens
        // have it; the other banks follow once any is paid.
        let paid = self.paid;
        paid.crystals.hash(h);
        paid.supplies.hash(h);
        if (paid.flux, paid.alloys, paid.essence) != (0, 0, 0) {
            for figure in [paid.flux, paid.alloys, paid.essence] {
                figure.hash(h);
            }
        }
    }
}

/// The upgrade of a building of type `kind` (module docs): `None` for a type without one.
pub fn upgrade_of(kind: ObjectKind) -> Option<&'static Recipe> {
    kind.def().structure.as_ref()?.upgrade.as_ref()
}

/// `Object::stage_upgrade` as a capability (`crate::sim::capabilities`): set only while an upgrade is under way. An
/// upgrade belongs to the kind that ordered it, so a change of kind ends it; its completion takes it first.
pub(crate) struct StageUpgradeCapability;

impl cap::Capability for StageUpgradeCapability {
    fn tags(&self) -> &'static [u8] {
        &[40]
    }

    fn hash(&self, o: &cap::Object, h: &mut cap::StateHasher) {
        if let Some(upgrade) = &o.stage_upgrade {
            h.tag(40);
            upgrade.hash(h);
        }
    }

    fn on_change_kind(&self, o: &mut cap::Object, _fresh: &mut cap::Object, _change: &cap::KindChange) {
        o.stage_upgrade = None;
    }
}
