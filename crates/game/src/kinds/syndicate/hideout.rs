//! The Hideout (`factions/syndicate/structures/hideout.md`): an underground structure, drawn as an
//! outline that only its owner sees (`crate::object_render`). It has the Production template (it produces
//! into the Tunnel Network), with the design's letters
//! (`crate::command_ui::interface::templates::syndicate::hideout`).

use crate::command_ui::interface::templates::syndicate;
use crate::kinds::ClientKind;
use crate::object_render::Look;

pub const KIND: ClientKind = ClientKind {
    label: "HI",
    look: Look::Structure,
    shot: None,
    slow_shot: None,
    template: syndicate::hideout::TEMPLATE,
};
