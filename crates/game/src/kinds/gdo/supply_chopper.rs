//! The Supply Chopper (`factions/gdo/units/supply_chopper.md`): the plain unit box, a square, with its label on it,
//! `SCR`, the initials of its name and its last letter (`SC` being the crystal patch's), drawn in flight as every air
//! unit is (`crate::object_render::flight`), and down on a Tower's or a station's spot (`sc_sim::landing::of`);
//! unarmed. Its panel is the design's (`factions/gdo/units/supply_chopper.md > ObjectInterfaceState[SupplyChopper]`,
//! `crate::command_ui::interface::templates::grid`) without the Unit Transport's commands, as it
//! carries Supplies alone (`sc_sim::supply_run::Cargo`).

use crate::command_ui::interface::PanelCommand;
use crate::command_ui::interface::templates::{InterfaceTemplate, PanelTemplate};
use crate::kinds::ClientKind;
use crate::object_render::{Look, UnitShape};

pub const KIND: ClientKind = ClientKind {
    label: "SCR",
    look: Look::Unit {
        shape: UnitShape::Square,
        tagged: true,
    },
    shot: None,
    slow_shot: None,
    // Hold Position in E, which its design gives it (`factions/gdo/units/supply_chopper.md >
    // ObjectInterfaceState[SupplyChopper]`) though it doesn't glide.
    template: PanelTemplate {
        slots: &[(2, PanelCommand::HoldPosition)],
        ..PanelTemplate::of(InterfaceTemplate::Unit)
    },
};
