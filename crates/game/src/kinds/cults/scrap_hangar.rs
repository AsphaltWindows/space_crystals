//! The Scrap Hangar (`factions/cults/structures/scrap_hangar.md`): a structure, labelled with its
//! initials, "SH". It has no panel commands, since it only unlocks.

use crate::command_ui::interface::templates::PanelTemplate;
use crate::kinds::ClientKind;
use crate::object_render::Look;

pub const KIND: ClientKind = ClientKind {
    label: "SH",
    look: Look::Structure,
    shot: None,
    slow_shot: None,
    template: PanelTemplate::NONE,
};
