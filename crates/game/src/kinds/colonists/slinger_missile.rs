//! The Slinger (Missile) (`factions/colonists/units/slinger_missile.md`): the BasicCombatUnit template (its panel
//! shows no D, since a HeadDisjointed attack can't target the ground), plus a Convert to Slinger (Rifle) in R
//! (`crate::command_ui::interface::templates::grid`). Placeholder (not in the design): the Legionnaire's square.

use crate::combat_effects::ShotStyle;
use crate::command_ui::interface::templates::{InterfaceTemplate, PanelTemplate};
use crate::kinds::ClientKind;
use crate::object_render::{Look, UnitShape};

pub const KIND: ClientKind = ClientKind {
    label: "SLM",
    look: Look::Unit {
        shape: UnitShape::Square,
        tagged: true,
    },
    shot: Some(ShotStyle::Tracer),
    slow_shot: None,
    template: PanelTemplate::of(InterfaceTemplate::BasicCombatUnit),
};
