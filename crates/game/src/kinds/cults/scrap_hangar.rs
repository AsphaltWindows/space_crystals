//! The Scrap Hangar (`factions/cults/structures/scrap_hangar.md`): a structure, labelled with its
//! initials, "SH". Recruits right-clicked into it staff its research, and its panel is the Temple's
//! (`factions/cults/structures/scrap_hangar.md > Panel`): Second Chance and Reliable Frames, each a one-off, one
//! Recruit of a kind let out, or all of them, and the last research cancelled
//! (`crate::command_ui::interface::templates::cults::temple`).

use crate::command_ui::interface::templates::cults::temple::TEMPLATE;
use crate::kinds::ClientKind;
use crate::object_render::Look;

pub const KIND: ClientKind = ClientKind {
    label: "SH",
    look: Look::Structure,
    shot: None,
    slow_shot: None,
    template: TEMPLATE,
};
