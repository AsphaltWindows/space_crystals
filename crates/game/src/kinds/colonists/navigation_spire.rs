//! The Navigation Spire (`factions/colonists/structures/navigation_spire.md`): no commands yet.

use crate::command_ui::interface::templates::PanelTemplate;
use crate::kinds::ClientKind;
use crate::object_render::Look;

pub const KIND: ClientKind = ClientKind {
    label: "NS",
    look: Look::Structure,
    shot: None,
    slow_shot: None,
    template: PanelTemplate::NONE,
};
