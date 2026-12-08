//! The Outpost (`factions/gdo/structures/outpost.md`): a structure, labelled "OT", the first and last
//! letters of its one-word name, with no panel yet. No recipe makes one: the Prospector deploys into
//! it.

use crate::command_ui::interface::templates::PanelTemplate;
use crate::kinds::ClientKind;
use crate::object_render::Look;

pub const KIND: ClientKind = ClientKind {
    label: "OT",
    look: Look::Structure,
    shot: None,
    slow_shot: None,
    template: PanelTemplate::NONE,
};
