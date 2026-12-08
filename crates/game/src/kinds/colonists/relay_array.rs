//! The Relay Array (`factions/colonists/structures/relay_array.md`): no commands yet.

use crate::command_ui::interface::templates::PanelTemplate;
use crate::kinds::ClientKind;
use crate::object_render::Look;

pub const KIND: ClientKind = ClientKind {
    label: "RA",
    look: Look::Structure,
    shot: None,
    slow_shot: None,
    template: PanelTemplate::NONE,
};
