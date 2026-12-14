//! The Optics Lab (`factions/syndicate/structures/optics_lab.md`): an underground expansion, drawn as the Hideout is,
//! an outline that only its owner sees (`crate::object_render`). Its panel researches its line's next level and its
//! three one-offs and cancels the last research (`crate::command_ui::interface::templates::syndicate::optics_lab`). Its label is its initials, `OL`, as the ExpandMenu's placeholder
//! for it was.

use crate::command_ui::interface::templates::syndicate::optics_lab::TEMPLATE;
use crate::kinds::ClientKind;
use crate::object_render::Look;

pub const KIND: ClientKind = ClientKind {
    label: "OL",
    look: Look::Structure,
    shot: None,
    slow_shot: None,
    template: TEMPLATE,
};
