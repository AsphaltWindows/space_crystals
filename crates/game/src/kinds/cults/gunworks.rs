//! The Gunworks (`factions/cults/structures/gunworks.md`): a structure, labelled with its name's first letter and its
//! last, "GS". Recruits right-clicked into it staff its research, and its panel is the Temple's: Gun Tuning's next
//! level and Long Barrels, one Recruit of a kind let out, or all of them, and the last research cancelled
//! (`crate::command_ui::interface::templates::cults::temple`). It unlocks the Armory's Gunner.

use crate::command_ui::interface::templates::cults::temple::TEMPLATE;
use crate::kinds::ClientKind;
use crate::object_render::Look;

pub const KIND: ClientKind = ClientKind {
    label: "GS",
    look: Look::Structure,
    shot: None,
    slow_shot: None,
    template: TEMPLATE,
};
