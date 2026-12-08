//! The Warden (`factions/colonists/units/warden.md`): the Lancer's octagon hover body, labelled "WD" (placeholder, not
//! in the design: the look). Its homing missile salvo is drawn as missiles ([`ShotStyle::Missile`]) and its slow
//! torpedo as a plain shell ([`ShotStyle::Tracer`]'s ball; placeholder, not in the design: the look). Its panel is the BasicCombatUnit template: D, Attack
//! Ground, fires the torpedo, and a hover vehicle has no Reverse.

use crate::combat_effects::ShotStyle;
use crate::command_ui::interface::templates::{InterfaceTemplate, PanelTemplate};
use crate::kinds::ClientKind;
use crate::object_render::{Look, UnitShape};

pub const KIND: ClientKind = ClientKind {
    label: "WD",
    look: Look::Unit {
        shape: UnitShape::Octagon,
        tagged: true,
    },
    shot: Some(ShotStyle::Missile),
    slow_shot: Some(ShotStyle::Tracer),
    template: PanelTemplate::of(InterfaceTemplate::BasicCombatUnit),
};
