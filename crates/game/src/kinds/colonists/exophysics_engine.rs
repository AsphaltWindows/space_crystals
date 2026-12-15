//! The Exophysics Engine (`factions/colonists/structures/exophysics_engine.md`): its research keys only (`> Research`),
//! from its research list.

use crate::command_ui::interface::templates::colonists::RESEARCH_TEMPLATE;
use crate::kinds::ClientKind;
use crate::object_render::Look;

pub const KIND: ClientKind = ClientKind {
    label: "EE",
    look: Look::Structure,
    shot: None,
    slow_shot: None,
    template: RESEARCH_TEMPLATE,
};
