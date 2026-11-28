//! The Pilgrim (`factions/cults/units/pilgrim.md`): the plain unit box, a square, with "PG" on it, drawn in flight as
//! every air unit is (`crate::object_render::flight`), and on the runway while it lands there. Unarmed, so no shots.
//! Its panel is the Pilgrim's (`crate::command_ui::interface::templates::cults::pilgrim`).

use crate::command_ui::interface::templates::{InterfaceTemplate, PanelTemplate};
use crate::kinds::ClientKind;
use crate::object_render::{Look, UnitShape};

pub const KIND: ClientKind = ClientKind {
    label: "PG",
    look: Look::Unit {
        shape: UnitShape::Square,
        tagged: true,
    },
    shot: None,
    template: PanelTemplate::of(InterfaceTemplate::Pilgrim),
};
