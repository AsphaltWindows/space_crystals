//! The Career Campus (`factions/gdo/structures/career_campus.md`): a structure, labelled "CC", its
//! initials. The Deployment Center builds it (BuildMenu\[Basic\]'s D), it lets the Barracks train Field Engineers, and
//! its panel researches its three one-off technologies and cancels the last research
//! (`crate::command_ui::interface::templates::gdo::career_campus`).

use crate::command_ui::interface::templates::gdo::career_campus::TEMPLATE;
use crate::kinds::ClientKind;
use crate::object_render::Look;

pub const KIND: ClientKind = ClientKind {
    label: "CC",
    look: Look::Structure,
    shot: None,
    slow_shot: None,
    template: TEMPLATE,
};
