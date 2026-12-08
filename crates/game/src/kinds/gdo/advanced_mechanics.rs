//! Advanced Mechanics (`factions/gdo/structures/advanced_mechanics.md`): a structure, labelled "AM", the
//! initials of its name, with no panel. The Deployment Center constructs it, its BuildMenu\[Advanced\]'s
//! W (`crate::command_ui::interface::templates::gdo::deployment_center`).

use crate::command_ui::interface::templates::PanelTemplate;
use crate::kinds::ClientKind;
use crate::object_render::Look;

pub const KIND: ClientKind = ClientKind {
    label: "AM",
    look: Look::Structure,
    shot: None,
    slow_shot: None,
    template: PanelTemplate::NONE,
};
