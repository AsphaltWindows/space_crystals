//! The Chemical Plant (`factions/syndicate/structures/chemical_plant.md`): an underground expansion, drawn as the
//! Hideout is, an outline that only its owner sees (`crate::object_render`). Its panel researches its line's next
//! level and its two one-offs and cancels the last research
//! (`crate::command_ui::interface::templates::syndicate::chemical_plant`). Its label is its initials, `CP`, as the
//! ExpandMenu's placeholder for it was.

use crate::command_ui::interface::templates::syndicate::chemical_plant::TEMPLATE;
use crate::kinds::ClientKind;
use crate::object_render::Look;

pub const KIND: ClientKind = ClientKind {
    label: "CP",
    look: Look::Structure,
    shot: None,
    slow_shot: None,
    template: TEMPLATE,
};
