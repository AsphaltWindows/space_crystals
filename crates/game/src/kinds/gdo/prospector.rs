//! The Prospector (`factions/gdo/units/prospector.md`): a tracked hull ([`UnitShape::Tracked`], the Hand
//! of Heaven's), with its first and last letters, "PR", on it; unarmed. Its panel, **placeholder** until
//! the design's is built and its Factory entry made live, is the BasicCombatUnit template without its
//! attack commands (the Prayer-mobile's).

use crate::command_ui::interface::templates::{InterfaceTemplate, PanelTemplate};
use crate::kinds::ClientKind;
use crate::object_render::{Look, UnitShape};

pub const KIND: ClientKind = ClientKind {
    label: "PR",
    look: Look::Unit {
        shape: UnitShape::Tracked,
        tagged: true,
    },
    shot: None,
    slow_shot: None,
    template: PanelTemplate {
        without_attacks: true,
        ..PanelTemplate::of(InterfaceTemplate::BasicCombatUnit)
    },
};
