//! The Lancer (`factions/colonists/units/lancer.md`): the Drone's octagon, a HoverVehicle's body, larger by its
//! Silhouette, labelled "LC" (placeholder, not in the design: the look). Its beam is held on its target while it
//! attacks ([`ShotStyle::HeldBeam`]). Its panel is the BasicCombatUnit template without D, Attack Ground, not even
//! greyed (`PanelTemplate::without_attacks`; a beam needs a unit).

use crate::combat_effects::ShotStyle;
use crate::command_ui::interface::templates::{InterfaceTemplate, PanelTemplate};
use crate::kinds::ClientKind;
use crate::object_render::{Look, UnitShape};

pub const KIND: ClientKind = ClientKind {
    label: "LC",
    look: Look::Unit {
        shape: UnitShape::Octagon,
        tagged: true,
    },
    shot: Some(ShotStyle::HeldBeam),
    slow_shot: None,
    template: PanelTemplate {
        without_attacks: true,
        ..PanelTemplate::of(InterfaceTemplate::BasicCombatUnit)
    },
};
