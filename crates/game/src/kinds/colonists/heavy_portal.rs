//! The Heavy Portal (`factions/colonists/structures/heavy_portal.md`): the Production template, with its vehicles not
//! in the game yet in their slots
//! (`crate::command_ui::interface::templates::colonists::heavy_portal`).

use crate::command_ui::interface::templates;
use crate::kinds::ClientKind;
use crate::object_render::Look;

pub const KIND: ClientKind = ClientKind {
    label: "HV",
    look: Look::Structure,
    shot: None,
    slow_shot: None,
    template: templates::colonists::heavy_portal::TEMPLATE,
};
