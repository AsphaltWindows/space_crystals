//! The Forge (`factions/syndicate/structures/forge.md`): an underground expansion, drawn as the Hideout is, an outline
//! that only its owner sees (`crate::object_render`). A Tier 2 Tunnel builds it, behind a Vehicle Assembly (the
//! ExpandMenu's sixth entry, S), for the Aerospace Assembly behind it. Its panel researches its three armour lines' next
//! levels and cancels the last research (`crate::command_ui::interface::templates::syndicate::forge`). Its label is `FE`, its ExpandMenu placeholder's (`Planned::label`).

use crate::command_ui::interface::templates::syndicate::forge::TEMPLATE;
use crate::kinds::ClientKind;
use crate::object_render::Look;

pub const KIND: ClientKind = ClientKind {
    label: "FE",
    look: Look::Structure,
    shot: None,
    slow_shot: None,
    template: TEMPLATE,
};
