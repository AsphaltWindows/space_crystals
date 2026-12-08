//! The Bastion (`factions/cults/units/bastion.md`): a tracked vehicle with no weapon, its occupants firing out of it.
//! Its panel is the BasicCombatUnit template without attack commands and without Patrol, with F: Eject All
//! (`factions/cults/units/bastion.md > Placeholder stats > Panel`). **Placeholder (not in the design: its look)**: its
//! Silhouette's rectangle on treads ([`UnitShape::Tracked`]) with its initials, "BA", as the other vehicles have.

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
    slow_shot: None,
    template: PanelTemplate {
        without_attacks: true,
        // S, the BasicCombatUnit's Patrol (`CommandSlot::all` order).
        without: &[5],
        ..PanelTemplate::of(InterfaceTemplate::BasicCombatUnit)
    },
};
