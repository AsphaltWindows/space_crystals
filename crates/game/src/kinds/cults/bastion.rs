//! The Bastion (`factions/cults/units/bastion.md`): a tracked vehicle with no weapon, its occupants firing out of it.
//! **Placeholder (not in the client yet: its look and panel)**: its Silhouette's rectangle on treads
//! ([`UnitShape::Tracked`]) with its initials, "BA", and the BasicCombatUnit template without attack commands.

use crate::command_ui::interface::templates::{InterfaceTemplate, PanelTemplate};
use crate::kinds::ClientKind;
use crate::object_render::{Look, UnitShape};

pub const KIND: ClientKind = ClientKind {
    label: "BA",
    look: Look::Unit {
        shape: UnitShape::Tracked,
        tagged: true,
    },
    shot: None,
    template: PanelTemplate {
        without_attacks: true,
        ..PanelTemplate::of(InterfaceTemplate::BasicCombatUnit)
    },
};
