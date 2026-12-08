//! The Demolisher (`factions/colonists/units/demolisher.md`): a tracked hull, labelled "DM" (placeholder, not in the
//! design: the look). Its beam is held on its target while it attacks ([`ShotStyle::HeldBeam`]). Its panel is the
//! BasicCombatUnit template without D, Attack Ground (a beam needs a unit).

use crate::combat_effects::ShotStyle;
use crate::command_ui::interface::templates::{InterfaceTemplate, PanelTemplate};
use crate::kinds::ClientKind;
use crate::object_render::{Look, UnitShape};

pub const KIND: ClientKind = ClientKind {
    label: "DM",
    look: Look::Unit {
        shape: UnitShape::Tracked,
        tagged: true,
    },
    shot: Some(ShotStyle::HeldBeam),
    slow_shot: None,
    template: PanelTemplate {
        without_attacks: true,
        ..PanelTemplate::of(InterfaceTemplate::BasicCombatUnit)
    },
};
