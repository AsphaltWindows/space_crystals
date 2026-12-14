//! The Null Chamber (`factions/syndicate/structures/null_chamber.md`): an underground expansion, drawn as the Hideout
//! is, an outline that only its owner sees (`crate::object_render`). A Tier 2 Tunnel builds it, behind a Hideout (the
//! ExpandMenu's seventh entry, D). Its panel researches its two one-offs and cancels the last research
//! (`crate::command_ui::interface::templates::syndicate::null_chamber`). What it does to units is the sim's (`sc_sim::network::services`): the units that leave the network buffed show the buff's mark beside their HP
//! bar (`crate::combat_effects::buffs`). Its label is `NC`, its ExpandMenu placeholder's (`Planned::label`).

use crate::command_ui::interface::templates::syndicate::null_chamber::TEMPLATE;
use crate::kinds::ClientKind;
use crate::object_render::Look;

pub const KIND: ClientKind = ClientKind {
    label: "NC",
    look: Look::Structure,
    shot: None,
    slow_shot: None,
    template: TEMPLATE,
};
