//! The Seeker (`factions/cults/units/seeker.md`): the plain unit box, its
//! Silhouette's rectangle, turned with its facing as its Silhouette is, with its label on it, "SKR": its
//! first and last letters, "SR", are the Shrine's, "SE" the Storage's and "SK" the Skysling's. Its machine gun's shots
//! are tracers. Its panel is the BasicCombatUnit template (the BasicCombatUnitInterfaceState),
//! with W: Reverse available, its CanReverse. The Chop
//! Shop trains it of two Recruits.

use crate::combat_effects::ShotStyle;
use crate::command_ui::interface::templates::{InterfaceTemplate, PanelTemplate};
use crate::kinds::ClientKind;
use crate::object_render::{Look, UnitShape};

pub const KIND: ClientKind = ClientKind {
    label: "SKR",
    look: Look::Unit {
        shape: UnitShape::Square,
        tagged: true,
    },
    shot: Some(ShotStyle::Tracer),
    slow_shot: None,
    template: PanelTemplate::of(InterfaceTemplate::BasicCombatUnit),
};
