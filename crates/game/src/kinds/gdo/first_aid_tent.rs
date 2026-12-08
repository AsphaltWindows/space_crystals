//! The First Aid Tent (`factions/gdo/structures/first_aid_tent.md`): a structure, labelled "FAT". A Field Engineer sets
//! it up, and once complete it heals the infantry round it; its panel is the Structure base's
//! (`crate::command_ui::interface::templates::gdo::first_aid_tent`).

use crate::command_ui::interface::templates::gdo::first_aid_tent::TEMPLATE;
use crate::kinds::ClientKind;
use crate::object_render::Look;

pub const KIND: ClientKind = ClientKind {
    label: "FAT",
    look: Look::Structure,
    shot: None,
    slow_shot: None,
    template: TEMPLATE,
};
