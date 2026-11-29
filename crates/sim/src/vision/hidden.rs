//! Hidden objects: what an owned underground object keeps from the other players.
//!
//! - **The rule** ([`hidden_from`]): an object of an underground structure type (`StructureDef::underground`, the
//!   Hideout so far) that has an owner is hidden from every other player. Its owner always knows it, and a neutral one
//!   is hidden from nobody. It is a rule over objects, not over structure types: detection will add a "revealed" term
//!   here.
//! - **A unit underground**: a unit whose type's Domain is Underground (`UnitDef::domain`; the burrowed Subterranean
//!   Transport, as every DrillUnit underground: `systems/units.md > DrillUnit`), hidden the same way, by its type.
//!   Detection isn't designed yet, so nothing reveals one.
//! - **A mine** (`ObjectDef::mine`): hidden the same way, by its type, until detection exists.
//! - **A lowered pop-up turret**: hidden the same way while it is fully lowered, and seen like any structure while it
//!   rises, stands raised or retracts; a neutral one, always lowered, is hidden from nobody, as a neutral expansion.
//!   [`Hiding::of`] reads its state; [`Hiding::of_kind`], which has only a kind, never hides a turret.
//! - **Who asks it**: whether a player sees an object ([`PlayerVision::object_box_state`]: never Visible while hidden
//!   from the player), which every question of the kind comes to: the targets of the behaviours
//!   (`orders::world::World::sees`), of combat (`combat::phases`: `systems/combat.md > ValidTarget` 2) and of the
//!   command gate; the records (`super::memory`: none is taken of a hidden object); and the client's `Sight`. The
//!   snapshots that look at objects without holding them, combat's targets and the behaviours' views, take each
//!   object's [`Hiding`] with them, and so does an object's death (`SimEvent::Died::hiding`, [`Hiding::of`] as it
//!   died), for the client's filter of events (`space_crystals::viewer_events`), which shows no death to a player
//!   it was hidden from. `Sim::hidden_from` asks it for tools and tests.
//! - **Who doesn't**: damage resolution (`combat::damage`). Area damage still hits hidden objects; a hit on the tick's
//!   list lands whatever its target's owner sees.
//!
//! [`PlayerVision::object_box_state`]: super::PlayerVision::object_box_state

use serde::{Deserialize, Serialize};

use crate::defs::{Domain, ObjectKind};
use crate::ids::PlayerId;
use crate::object::Object;
use crate::popup;
use crate::sim::Sim;

/// Whom an object is hidden from, by the rule of [`hidden_from`]: every player but its owner, or nobody. Taken from the
/// object ([`Hiding::of`]) by the snapshots that look at objects without holding them, so that they ask what the
/// objects themselves would. Serialized with the death that carries it (`SimEvent::Died::hiding`).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hiding {
    /// The owner of a hidden object, the one player it isn't hidden from; `None` while it is hidden from nobody.
    owner: Option<PlayerId>,
}

impl Hiding {
    /// Whom `object` is hidden from now. **The hook of the rule**: a new arm of it goes here alone, as the
    /// pop-up turret's, hidden while fully lowered, and every reader of the rule follows: vision,
    /// targeting, the records, the command gate, the deaths (`SimEvent::Died::hiding`) and the client (its `Sight`,
    /// and its filter of the sim's events, which takes each object's `Hiding::of` for its removal).
    pub fn of(object: &Object) -> Self {
        // A pop-up turret while it is fully lowered, as an expansion: by its state, which its kind doesn't tell.
        match popup::is_lowered(object) {
            true => Self { owner: object.owner },
            false => Self::of_kind(object.kind, object.owner),
        }
    }

    /// Whom an object of `kind` that `owner` owns is hidden from, by the same rule, the one [`Hiding::of`] applies to a
    /// type and an owner. What outlives the object takes [`Hiding::of`] with it instead, as its death does
    /// (`SimEvent::Died::hiding`), so that an arm of the rule that asks more of the object than its type, as a pop-up
    /// turret's while fully lowered does (`factions/syndicate/structures/laser_turret.md > Pop-up rules`), holds there
    /// too.
    pub fn of_kind(kind: ObjectKind, owner: Option<PlayerId>) -> Self {
        let def = kind.def();
        // A mine (`ObjectDef::mine`, `factions/gdo/units/twister.md > Mines`), as an underground structure; and a unit
        // underground, by its type's Domain (`systems/units.md > DrillUnit`).
        let underground = (def.structure.as_ref()).is_some_and(|structure| structure.underground)
            || def.mine.is_some()
            || (def.unit.as_ref()).is_some_and(|unit| unit.domain() == Domain::Underground);
        Self {
            owner: owner.filter(|_| underground),
        }
    }

    /// Whether it keeps its object from `player`.
    pub fn hides_from(self, player: PlayerId) -> bool {
        self.owner.is_some_and(|owner| owner != player)
    }
}

/// Whether `object` is hidden from `player` (module docs): an owned underground structure, from
/// every player but its owner.
pub fn hidden_from(object: &Object, player: PlayerId) -> bool {
    Hiding::of(object).hides_from(player)
}

impl Sim {
    /// Whether `object` is hidden from `player` ([`hidden_from`]: an owned underground structure,
    /// from every player but its owner), the one rule that vision, the records, targeting and the client follow, and
    /// damage doesn't.
    pub fn hidden_from(&self, object: &Object, player: PlayerId) -> bool {
        hidden_from(object, player)
    }
}
