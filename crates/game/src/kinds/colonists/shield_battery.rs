//! The Shield Battery (`factions/colonists/units/shield_battery.md`): a tracked hull, labelled "SB" (placeholder, not in
//! the design: the look). Its panel is the BasicCombatUnit template without its attack commands, with Overcharge in R,
//! the Regeneration Field in D and the Stasis Shield in F (`command_ui::interface::templates::parts`).

use crate::command_ui::interface::templates::{InterfaceTemplate, PanelTemplate};
use crate::kinds::ClientKind;
use crate::object_render::{Look, UnitShape};

pub const KIND: ClientKind = ClientKind {
    label: "SB",
    look: Look::Unit {
        shape: UnitShape::Tracked,
        tagged: true,
    },
    shot: None,
    slow_shot: None,
    template: PanelTemplate {
        without_attacks: true,
        ..PanelTemplate::of(InterfaceTemplate::BasicCombatUnit)
    },
};
