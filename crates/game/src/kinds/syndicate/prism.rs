//! The Prism (`factions/syndicate/units/prism.md`): the plain unit box, a square, with `PRM` on it, its first and last
//! letters with its R (its `PM` is the Prayer-mobile's), drawn in flight as every air unit; its own panel (Move,
//! Thrust, Stop; `factions/syndicate/units/prism.md > Panel`) is
//! `crate::command_ui::interface::templates::grid`. Its unfold is drawn as a growing body
//! (`crate::object_render`).

use crate::combat_effects::ShotStyle;
use crate::command_ui::interface::templates::{InterfaceTemplate, PanelTemplate};
use crate::kinds::ClientKind;
use crate::object_render::{Look, UnitShape};

pub const KIND: ClientKind = ClientKind {
    label: "PRM",
    look: Look::Unit {
        shape: UnitShape::Square,
        tagged: true,
    },
    shot: Some(ShotStyle::RedLaser),
    slow_shot: None,
    template: PanelTemplate::of(InterfaceTemplate::Unit),
};
