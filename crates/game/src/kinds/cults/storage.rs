//! The Storage (`factions/cults/structures/storage.md`): a structure, labelled with its first and last letters, "SE".
//! It has no panel, only an info display.

use crate::command_ui::interface::templates::PanelTemplate;
use crate::kinds::ClientKind;
use crate::object_render::Look;

pub const KIND: ClientKind = ClientKind {
    label: "SE",
    look: Look::Structure,
    shot: None,
    slow_shot: None,
    template: PanelTemplate::NONE,
};
