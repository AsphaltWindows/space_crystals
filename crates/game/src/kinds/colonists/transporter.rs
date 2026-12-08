//! The Transporter (`factions/colonists/units/transporter.md`): a round body, larger than the Observer's by its def's
//! silhouette, drawn raised as any aircraft, with its label; unarmed. Its panel is the BasicCombatUnit template
//! without its attack commands, with its Transport in F.

use crate::command_ui::interface::templates::{InterfaceTemplate, PanelTemplate};
use crate::kinds::ClientKind;
use crate::object_render::{Look, UnitShape};

pub const KIND: ClientKind = ClientKind {
    label: "TP",
    look: Look::Unit {
        shape: UnitShape::Round,
        tagged: true,
    },
    shot: None,
    slow_shot: None,
    template: PanelTemplate {
        without_attacks: true,
        ..PanelTemplate::of(InterfaceTemplate::BasicCombatUnit)
    },
};
