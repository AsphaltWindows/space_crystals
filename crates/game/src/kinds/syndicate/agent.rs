//! The Agent (`factions/syndicate/units/agent.md`): a HeavyInfantry's square with its label; its
//! pistol's shots are tracers. Its panel is its own (`factions/syndicate/units/agent.md > Agent ObjectInterfaceState`,
//! `crate::command_ui::interface::templates::grid`).

use crate::combat_effects::ShotStyle;
use crate::command_ui::interface::templates::{InterfaceTemplate, PanelTemplate};
use crate::kinds::ClientKind;
use crate::object_render::{Look, UnitShape};

pub const KIND: ClientKind = ClientKind {
    label: "AG",
    look: Look::Unit {
        shape: UnitShape::Square,
        tagged: true,
    },
    shot: Some(ShotStyle::Tracer),
    slow_shot: None,
    template: PanelTemplate::of(InterfaceTemplate::Unit),
};
