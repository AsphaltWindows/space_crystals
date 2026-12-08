//! The Star Portal (`factions/colonists/structures/star_portal.md`): the Production template (Q Talon, X, C), with no
//! upgrade.

use crate::command_ui::interface::templates::{InterfaceTemplate, PanelTemplate};
use crate::kinds::ClientKind;
use crate::object_render::Look;

pub const KIND: ClientKind = ClientKind {
    label: "SP",
    look: Look::Structure,
    shot: None,
    slow_shot: None,
    template: PanelTemplate::of(InterfaceTemplate::Production),
};
