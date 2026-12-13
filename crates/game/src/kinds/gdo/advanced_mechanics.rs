//! Advanced Mechanics (`factions/gdo/structures/advanced_mechanics.md`): a structure, labelled "AM", the
//! initials of its name. The Deployment Center constructs it, its BuildMenu\[Advanced\]'s W
//! (`crate::command_ui::interface::templates::gdo::deployment_center`), and its panel researches each of its lines'
//! next level and cancels the last research (`crate::command_ui::interface::templates::gdo::advanced_mechanics`).

use crate::command_ui::interface::templates::gdo::advanced_mechanics::TEMPLATE;
use crate::kinds::ClientKind;
use crate::object_render::Look;

pub const KIND: ClientKind = ClientKind {
    label: "AM",
    look: Look::Structure,
    shot: None,
    slow_shot: None,
    template: TEMPLATE,
};
