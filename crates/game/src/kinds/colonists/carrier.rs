//! The Carrier (`factions/colonists/units/carrier.md`): the Observer's round HoverCraft body with its own label;
//! unarmed. Its panel is the BasicCombatUnit template without its attack commands.
//! Placeholder (not in the design: its own look and its Launch Talons button come with the client's step).

use crate::command_ui::interface::templates::{InterfaceTemplate, PanelTemplate};
use crate::kinds::ClientKind;
use crate::object_render::{Look, UnitShape};

pub const KIND: ClientKind = ClientKind {
    label: "CA",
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
