//! The Arsenal (`factions/gdo/structures/arsenal.md`): a structure, labelled "AL", the
//! first and last letters of its one-word name ("AR" being the Armory's). The Deployment Center builds it
//! (BuildMenu\[Basic\]'s S), it lets the Barracks train Rocketmen, and its panel researches each of its lines' next
//! level and cancels the last research (`crate::command_ui::interface::templates::gdo::arsenal`).

use crate::command_ui::interface::templates::gdo::arsenal::TEMPLATE;
use crate::kinds::ClientKind;
use crate::object_render::Look;

pub const KIND: ClientKind = ClientKind {
    label: "AL",
    look: Look::Structure,
    shot: None,
    slow_shot: None,
    template: TEMPLATE,
};
