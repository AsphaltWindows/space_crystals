//! The Orbital Command (`factions/syndicate/structures/orbital_command.md`): an underground expansion,
//! drawn as the Hideout is, an outline that only its owner sees (`crate::object_render`). No Tunnel
//! builds one yet: the ExpandMenu holds its slot with a placeholder (`Planned`), and what it does
//! for the Prism (`factions/syndicate/structures/orbital_command.md`) is still to come. Its panel researches its two one-offs
//! and cancels the last research (`crate::command_ui::interface::templates::syndicate::orbital_command`). Its label is its placeholder's, "OC"
//! (`Planned::label`), which it takes into the game.

use crate::command_ui::interface::templates::syndicate::orbital_command::TEMPLATE;
use crate::kinds::ClientKind;
use crate::object_render::Look;

pub const KIND: ClientKind = ClientKind {
    label: "OC",
    look: Look::Structure,
    shot: None,
    slow_shot: None,
    template: TEMPLATE,
};
