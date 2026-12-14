//! Propulsion Labs (`factions/gdo/structures/propulsion_labs.md`): a structure, labelled `PL`, the initials of its
//! name; its panel researches its line's next level and its two one-offs and cancels the last research
//! (`crate::command_ui::interface::templates::gdo::propulsion_labs`). The Deployment Center's BuildMenu\[Advanced\] constructs it, its R, greyed while the player
//! owns no Airfield (`crate::command_ui::interface::templates::gdo::deployment_center`). The Airfield's W, the
//! Dragonfly, is greyed while the player owns none (`crate::command_ui::interface::templates::gdo::airfield`).

use crate::command_ui::interface::templates::gdo::propulsion_labs::TEMPLATE;
use crate::kinds::ClientKind;
use crate::object_render::Look;

pub const KIND: ClientKind = ClientKind {
    label: "PL",
    look: Look::Structure,
    shot: None,
    slow_shot: None,
    template: TEMPLATE,
};
