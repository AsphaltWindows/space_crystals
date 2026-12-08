//! The Airfield (`factions/gdo/structures/airfield.md`): a structure, labelled "AD", the first and last
//! letters of its one-word name. It trains the Hornet, its panel the Production
//! template with the Dragonfly held in W (`crate::command_ui::interface::templates::gdo::airfield`). Its aircraft
//! land on its 4 landing slots, each drawn as a pad on its roof (`Look::Pads`), and the Deployment Center
//! constructs it, its BuildMenu\[Advanced\]'s E, greyed while the player owns no Advanced Mechanics
//! (`crate::command_ui::interface::templates::gdo::deployment_center`).

use crate::command_ui::interface::templates::gdo;
use crate::kinds::ClientKind;
use crate::object_render::Look;

pub const KIND: ClientKind = ClientKind {
    label: "AD",
    look: Look::Pads,
    shot: None,
    slow_shot: None,
    template: gdo::airfield::TEMPLATE,
};
