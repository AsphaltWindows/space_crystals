//! The Prospector (`factions/gdo/units/prospector.md`): a tracked hull ([`UnitShape::Tracked`], the Hand
//! of Heaven's), with its first and last letters, "PR", on it; unarmed. Its panel is the design's
//! (`factions/gdo/units/prospector.md > Placeholder stats`): a unit's own, its Reverse in W, its targeted deploy
//! in R (`crate::command_ui::interface::templates::grid`).

use crate::command_ui::interface::PanelCommand;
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
        slots: &[(1, PanelCommand::Reverse)],
        ..PanelTemplate::of(InterfaceTemplate::Unit)
    },
};
