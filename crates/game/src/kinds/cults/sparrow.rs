//! The Sparrow (`factions/cults/units/sparrow.md`): the plain unit box, a square, with its first and last letters,
//! "SW", on it, drawn in flight as every air unit is (`crate::object_render::flight`: raised, its shadow
//! on the ground under it). Its machine gun's shots are tracers. Its panel is the BasicCombatUnit template
//! (the BasicCombatUnitInterfaceState). It flies; the Airstrip
//! builds it, and it takes off along the Airstrip's runway, on which it is drawn where it appears, at
//! the B end, rolling into the air toward C (`crate::object_render::flight::object_lift`).

use crate::combat_effects::ShotStyle;
use crate::command_ui::interface::templates::{InterfaceTemplate, PanelTemplate};
use crate::kinds::ClientKind;
use crate::object_render::{Look, UnitShape};

pub const KIND: ClientKind = ClientKind {
    label: "SW",
    look: Look::Unit {
        shape: UnitShape::Square,
        tagged: true,
    },
    shot: Some(ShotStyle::Tracer),
    slow_shot: None,
    template: PanelTemplate::of(InterfaceTemplate::BasicCombatUnit),
};
