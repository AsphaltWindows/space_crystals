//! The Slinger (Rifle) (`factions/colonists/units/slinger_rifle.md`): the BasicCombatUnit template, plus a Convert to
//! Slinger (Missile) in R (`crate::command_ui::interface::templates::grid`). Placeholder (not in the design): the
//! Legionnaire's square.

use crate::combat_effects::ShotStyle;
use crate::command_ui::interface::templates::{InterfaceTemplate, PanelTemplate};
use crate::kinds::ClientKind;
use crate::object_render::{Look, UnitShape};

pub const KIND: ClientKind = ClientKind {
    label: "SLR",
    look: Look::Unit {
        shape: UnitShape::Square,
        tagged: true,
    },
    shot: Some(ShotStyle::Tracer),
    slow_shot: None,
    template: PanelTemplate::of(InterfaceTemplate::BasicCombatUnit),
};
