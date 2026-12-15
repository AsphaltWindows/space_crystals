//! The Grease Pit (`factions/cults/structures/grease_pit.md`): a structure, labelled with its
//! initials, "GP". Recruits right-clicked into it staff its research, and its panel is the Temple's: Welded Armor's
//! next level and Aircraft Plating's, one Recruit of a kind let out, or all of them, and the last research cancelled
//! (`crate::command_ui::interface::templates::cults::temple`).

use crate::command_ui::interface::templates::cults::temple::TEMPLATE;
use crate::kinds::ClientKind;
use crate::object_render::Look;

pub const KIND: ClientKind = ClientKind {
    label: "GP",
    look: Look::Structure,
    shot: None,
    slow_shot: None,
    template: TEMPLATE,
};
