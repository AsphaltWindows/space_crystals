//! Tech and unit prerequisites — `core/tech_and_research.md > Tech Prerequisites`: one rule for every faction. A
//! structure type may declare a TechPrerequisite (`StructureDef::requires`), and an entry of a producer's or a
//! constructor's list one of its own (`Recipe::requires`: a unit's Unit Prerequisite, a "Requires" clause): structure
//! types its player must own, each at least once.
//!
//! - **What counts** ([`counts`]; `core/tech_and_research.md > Tech Prerequisites > Counting Rule`): a structure counts
//!   toward a TechPrerequisite once it is an object of the player's in operation (`Object::is_operational`): not a site
//!   (a Syndicate expansion must have finished construction, a worker's building alike), nor transforming (a Colonists
//!   building). A GDO building ready in its constructor's slot is no object yet, and doesn't count. A neutral expansion
//!   is no one's, so it counts for no player. For the Syndicate, any fully constructed structure of its own anywhere in
//!   the Tunnel Network satisfies it (`factions/syndicate/structures/README.md > Tunnel Expansions > Expansion
//!   Requirements`), whichever Tunnel built it.
//! - **When** (`core/tech_and_research.md > Tech Prerequisites > Check Timing`): checked when construction starts, and
//!   a unit's when it is queued (`core/tech_and_research.md > Tech Prerequisites > Unit Prerequisites`): by the command
//!   gate ([`Sim::check_requires`]), for a Train (`sim/producers.rs`), a constructor's Construct
//!   (`sim/construction.rs`), a Warp In (`sim/transform.rs`), an Expand (`Sim::can_expand`) and a worker's Build
//!   (`sim/builds.rs`, as the order is given and paid). A refusal names the first type missing, [`Reject::Requires`],
//!   which the panel greys the entry with.
//! - **Losing one** (`core/tech_and_research.md > Tech Prerequisites > Losing a Prerequisite`,
//!   `core/tech_and_research.md > Tech Prerequisites > Research Prerequisites`): nothing checks again, so only new
//!   orders are refused: what is queued, started or done goes on, and a completed structure counts for the types that
//!   require it as before ([`counts`] looks at no prerequisite of its own). An order given and paid whose work hasn't
//!   started, a builder on its way to its site or a Build queued behind another order, goes on as started.
//!   `tech/tests/losing.rs` is the table of these cases, every faction's.

use crate::defs::{ObjectKind, Recipe};
use crate::ids::PlayerId;
use crate::object::Object;
use crate::sim::{Reject, Sim};

/// Whether `object` counts toward `player`'s prerequisites of its kind (module docs): the player's, and in operation.
pub fn counts(object: &Object, player: PlayerId) -> bool {
    object.owner == Some(player) && object.is_operational()
}

/// A type's TechPrerequisite (`StructureDef::requires`): empty for a type that has none, a unit's among them.
pub fn structure_requires(kind: ObjectKind) -> &'static [ObjectKind] {
    kind.def()
        .structure
        .as_ref()
        .map_or(&[], |structure| structure.requires)
}

/// What starting `recipe` requires: the entry's own (`Recipe::requires`), then its type's TechPrerequisite
/// ([`structure_requires`]), which a building has wherever it is built.
pub fn recipe_requires(recipe: &Recipe) -> impl Iterator<Item = ObjectKind> + use<> {
    let (own, its_type) = (recipe.requires, structure_requires(recipe.kind));
    own.iter().chain(its_type).copied()
}

impl Sim {
    /// `core/tech_and_research.md > Tech Prerequisites`: whether `player` meets the requirement `kind`, owning at least
    /// one object of the kind that counts ([`counts`]: complete, and the player's).
    pub fn requirement_met(&self, player: PlayerId, kind: ObjectKind) -> bool {
        self.objects().any(|o| o.kind == kind && counts(o, player))
    }

    /// The first of `requires` that `player` doesn't meet ([`Sim::requirement_met`]), if any.
    pub fn unmet_requirement(
        &self,
        player: PlayerId,
        requires: impl IntoIterator<Item = ObjectKind>,
    ) -> Option<ObjectKind> {
        requires.into_iter().find(|&kind| !self.requirement_met(player, kind))
    }

    /// Whether `player` owns a Tunnel of tier `tier` or higher that counts ([`counts`]): the tier it has finished
    /// (`TunnelState::tier`), an upgrade under way counting at the tier it upgrades from
    /// (`factions/syndicate/overview.md > Research`). Always for tier 0.
    pub fn owns_tunnel_tier(&self, player: PlayerId, tier: u8) -> bool {
        tier == 0
            || self
                .objects()
                .any(|o| counts(o, player) && o.tunnel.as_ref().is_some_and(|tunnel| tunnel.tier >= tier))
    }

    /// The command gate's check of `requires` for `player` (module docs): [`Reject::Requires`] the first type it
    /// doesn't meet.
    pub(crate) fn check_requires(
        &self,
        player: PlayerId,
        requires: impl IntoIterator<Item = ObjectKind>,
    ) -> Result<(), Reject> {
        match self.unmet_requirement(player, requires) {
            Some(kind) => Err(Reject::Requires(kind)),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests;
