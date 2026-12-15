//! The Psionic Amplifier (`factions/colonists/structures/psionic_amplifier.md`): its research keys only (`> Research`),
//! from its research list.

use crate::command_ui::interface::templates::colonists::RESEARCH_TEMPLATE;
use crate::kinds::ClientKind;
use crate::object_render::Look;

pub const KIND: ClientKind = ClientKind {
    label: "PA",
    look: Look::Structure,
    shot: None,
    slow_shot: None,
    template: RESEARCH_TEMPLATE,
};
