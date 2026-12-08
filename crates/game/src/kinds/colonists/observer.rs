//! The Observer (`factions/colonists/units/observer.md`): a round body, a HoverCraft's, with its label; unarmed. Its
//! panel is the BasicCombatUnit template without its attack commands. Its owner's outline and the enemy's refraction
//! are not drawn: it is drawn as any own unit.

use crate::command_ui::interface::templates::{InterfaceTemplate, PanelTemplate};
use crate::kinds::ClientKind;
use crate::object_render::{Look, UnitShape};

pub const KIND: ClientKind = ClientKind {
    label: "OB",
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
