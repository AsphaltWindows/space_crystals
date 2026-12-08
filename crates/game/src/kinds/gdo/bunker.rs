//! The Bunker (`factions/gdo/structures/bunker.md`): a structure, labelled "BKR" ("BR" being the Barracks'). A Field
//! Engineer builds it, and its panel lets everyone inside out (`crate::command_ui::interface::templates::gdo::bunker`).
//! Its occupants fire from it, their shots drawn from its footprint's edge (`crate::combat_effects`), as the Garrison's.

use crate::command_ui::interface::templates::gdo::bunker::TEMPLATE;
use crate::kinds::ClientKind;
use crate::object_render::Look;

pub const KIND: ClientKind = ClientKind {
    label: "BKR",
    look: Look::Structure,
    shot: None,
    slow_shot: None,
    template: TEMPLATE,
};
