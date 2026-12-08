//! The Barracks (`factions/gdo/structures/barracks.md`): the Production template, its units from its
//! `ProductionDef`, the Field Engineer in E
//! (`crate::command_ui::interface::templates::gdo::barracks`).

use crate::command_ui::interface::templates::gdo;
use crate::kinds::ClientKind;
use crate::object_render::Look;

pub const KIND: ClientKind = ClientKind {
    label: "BR",
    look: Look::Structure,
    shot: None,
    slow_shot: None,
    template: gdo::barracks::TEMPLATE,
};
