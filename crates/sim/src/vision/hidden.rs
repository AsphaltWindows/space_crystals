//! Hidden objects (`systems/mechanics/stealth_and_detection.md`): what an owned hidden object keeps from the other
//! players, and what detection gives back.
//!
//! - **Its own rule** ([`Hiding::own`]): an object of an underground structure type (`StructureDef::underground`, the
//!   Hideout so far) that has an owner is hidden from every other player. Its owner always knows it, and a neutral one
//!   is hidden from nobody.
//! - **A unit underground**: a unit whose type's Domain is Underground (`UnitDef::domain`; the burrowed Subterranean
//!   Transport, as every DrillUnit underground: `systems/units.md > DrillUnit`), hidden the same way, by its type,
//!   until it starts surfacing (`crate::underground::reserves`): from then on it is on the surface, hidden from
//!   nobody (`systems/mechanics/stealth_and_detection.md > Hidden`). [`Hiding::own`] reads its state;
//!   [`Hiding::of_kind`] hides it by its type alone.
//! - **A mine** (`ObjectDef::mine`): hidden the same way, by its type.
//! - **An always invisible type** (`ObjectDef::always_invisible`): hidden the same way, by its type.
//! - **A lowered pop-up turret**: hidden the same way while it is fully lowered, and seen like any structure while it
//!   rises, stands raised or retracts; a neutral one, always lowered, is hidden from nobody, as a neutral expansion.
//!   [`Hiding::own`] reads its state; [`Hiding::of_kind`], which has only a kind, never hides a turret.
//! - **A refracted unit** (`crate::refract`; `systems/mechanics/refract.md > Rules`): hidden the same way while its
//!   Refract lasts. [`Hiding::own`] reads its state; [`Hiding::of_kind`] never hides it.
//! - **Detection** (`super::detection`): an object its own rule hides from a player isn't hidden from them while one
//!   of their detectors reveals it, which phase 5f works out into each player's revealed objects
//!   (`PlayerVision::detects`). [`Hiding::of`] is the whole answer, its own rule and the players it is revealed to; it
//!   asks the vision of the last phase 5f.
//! - **Who asks it**: whether a player sees an object ([`PlayerVision::object_box_state`]: never Visible while hidden
//!   from the player), which every question of the kind comes to: the targets of the behaviours
//!   (`orders::world::World::sees`), of combat (`combat::phases`: `systems/combat.md > ValidTarget` 2) and of the
//!   command gate; the records (`super::memory`: none is taken of an object hidden from the player, and a revealed
//!   one's goes as it hides again, `super::detection`); and the client's `Sight`. The snapshots that look at objects
//!   without holding them, combat's targets and the behaviours' views, take each object's [`Hiding`] with them, and so
//!   does an object's death (`SimEvent::Died::hiding`, [`Hiding::of`] as it died), for the client's filter of events
//!   (`space_crystals::viewer_events`), which shows no death to a player it was hidden from. `Sim::hidden_from` asks
//!   it for tools and tests.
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
use crate::underground;

use super::Vision;

/// A few players, one bit each by number (`PlayerId`): those an object is revealed to. Numbers from 1 to 63; a game
/// has at most `scenario::MAX_SLOTS` players. A player numbered beyond is never in it, so nothing is revealed to them.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerSet(u64);

impl PlayerSet {
    pub const EMPTY: PlayerSet = PlayerSet(0);

    /// The set with `player` in it too.
    pub fn with(self, player: PlayerId) -> Self {
        match player.0 < 64 {
            true => Self(self.0 | 1 << player.0),
            false => self,
        }
    }

    pub fn contains(self, player: PlayerId) -> bool {
        player.0 < 64 && (self.0 >> player.0) & 1 == 1
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }
}

/// Whom an object is hidden from (module docs): every player but its owner and those it is revealed to, or nobody.
/// Taken from the object ([`Hiding::of`]) by the snapshots that look at objects without holding them, so that they ask
/// what the objects themselves would. Serialized with the death that carries it (`SimEvent::Died::hiding`).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hiding {
    /// The owner of a hidden object, the one player its own rule doesn't hide it from; `None` while it is hidden from
    /// nobody.
    owner: Option<PlayerId>,
    /// The players a detector of theirs reveals it to (`super::detection`); empty for an object hidden from nobody.
    #[serde(default)]
    revealed: PlayerSet,
}

impl Hiding {
    /// Whom `object` is hidden from now: its own rule ([`Hiding::own`]), but for the players `vision` says one of
    /// their detectors reveals it to (`PlayerVision::detects`, as of the last phase 5f). **The hook of the rule**:
    /// every reader of the rule follows it: vision, targeting, the records, the command gate, the deaths
    /// (`SimEvent::Died::hiding`) and the client (its `Sight`, and its filter of the sim's events).
    pub fn of(object: &Object, vision: &Vision) -> Self {
        let own = Self::own(object);
        match own.owner {
            Some(_) => own.revealed(vision.revealed_to(object.id)),
            None => own,
        }
    }

    /// Whom `object`'s own rule hides it from now, before detection (module docs). A new arm of the rule goes here
    /// alone, as the pop-up turret's, hidden while fully lowered.
    pub fn own(object: &Object) -> Self {
        // A pop-up turret while it is fully lowered, as an expansion: by its state, which its kind doesn't tell.
        if popup::is_lowered(object) {
            return Self {
                owner: object.owner,
                revealed: PlayerSet::EMPTY,
            };
        }
        // A refracted unit, by its state as a lowered turret.
        if crate::refract::holds(object) {
            return Self {
                owner: object.owner,
                revealed: PlayerSet::EMPTY,
            };
        }
        // A DrillUnit that has started surfacing, on the surface though its type is still the underground one.
        if underground::reserves(object) {
            return Self::default();
        }
        Self::of_kind(object.kind, object.owner)
    }

    /// Whom an object of `kind` that `owner` owns is hidden from by its own rule, the one [`Hiding::own`] applies to a
    /// type and an owner. What outlives the object takes [`Hiding::of`] with it instead, as its death does
    /// (`SimEvent::Died::hiding`), so that an arm of the rule that asks more of the object than its type, as a pop-up
    /// turret's while fully lowered does (`factions/syndicate/structures/laser_turret.md > Pop-up rules`), and
    /// detection hold there too.
    pub fn of_kind(kind: ObjectKind, owner: Option<PlayerId>) -> Self {
        let def = kind.def();
        // A mine (`ObjectDef::mine`, `factions/gdo/units/twister.md > Mines`), as an underground structure; a unit
        // underground, by its type's Domain (`systems/units.md > DrillUnit`); and an always invisible type.
        let hidden = (def.structure.as_ref()).is_some_and(|structure| structure.underground)
            || def.mine.is_some()
            || (def.unit.as_ref()).is_some_and(|unit| unit.domain() == Domain::Underground)
            || def.always_invisible;
        Self {
            owner: owner.filter(|_| hidden),
            revealed: PlayerSet::EMPTY,
        }
    }

    /// The same, revealed to `players` too.
    pub(super) fn revealed(self, players: PlayerSet) -> Self {
        Self {
            revealed: players,
            ..self
        }
    }

    /// The owner of an object its own rule hides from the other players; `None` for one it hides from nobody.
    pub fn hidden_by(self) -> Option<PlayerId> {
        self.owner
    }

    /// Whether it keeps its object from `player`.
    pub fn hides_from(self, player: PlayerId) -> bool {
        self.owner.is_some_and(|owner| owner != player) && !self.revealed.contains(player)
    }
}

/// Whether `object` is hidden from `player` (module docs, [`Hiding::of`]): from every player but its owner and those
/// a detector of theirs reveals it to (`vision`'s).
pub fn hidden_from(object: &Object, vision: &Vision, player: PlayerId) -> bool {
    Hiding::of(object, vision).hides_from(player)
}

impl Sim {
    /// Whether `object` is hidden from `player` now ([`hidden_from`], with the sim's vision), the one rule that
    /// vision, the records, targeting and the client follow, and damage doesn't.
    pub fn hidden_from(&self, object: &Object, player: PlayerId) -> bool {
        hidden_from(object, self.vision(), player)
    }
}
