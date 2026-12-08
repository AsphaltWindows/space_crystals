//! The Arsenal (`factions/gdo/structures/arsenal.md`): a structure, labelled "AL", the
//! first and last letters of its one-word name ("AR" being the Armory's), with no panel.
//! The Deployment Center builds it
//! (BuildMenu\[Basic\]'s S), and it lets the Barracks train Rocketmen.

use crate::command_ui::interface::templates::PanelTemplate;
use crate::kinds::ClientKind;
use crate::object_render::Look;

pub const KIND: ClientKind = ClientKind {
    label: "AL",
    look: Look::Structure,
    shot: None,
    slow_shot: None,
    template: PanelTemplate::NONE,
};
