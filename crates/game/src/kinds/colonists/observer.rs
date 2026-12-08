//! The Observer (`factions/colonists/units/observer.md`): a round body, a HoverCraft's, with its label; unarmed. Its
//! panel is the BasicCombatUnit template without its attack commands. Being always invisible, it is drawn as its
//! owner's outline, and as a refraction to an enemy that hasn't detected it (`crate::object_render`).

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
