//! The Carrier (`factions/colonists/units/carrier.md`): the Observer's round HoverCraft body at its own silhouette's
//! size, with its own label; unarmed. Its panel is the BasicCombatUnit template without its attack commands, its F
//! Launch Talons, as every Hangar carrier's (`crate::command_ui::PanelCommand::LaunchTalons`). Its passengers show as
//! pips over its bars, to its owner, each with its Talon's health and Charged mark
//! (`crate::combat_effects::HpBar::aboard`). Placeholder (not in the design: the art direction). Its Shield
//! Regeneration Aura's ring is the Shield Battery's (`crate::combat_effects::stasis_looks`), drawn from its def.

use crate::command_ui::interface::templates::{InterfaceTemplate, PanelTemplate};
use crate::kinds::ClientKind;
use crate::object_render::{Look, UnitShape};

pub const KIND: ClientKind = ClientKind {
    label: "CA",
    look: Look::Unit {
        shape: UnitShape::Round,
        tagged: true,
    },
    shot: None,
    slow_shot: None,
    template: PanelTemplate {
        without_attacks: true,
        ..PanelTemplate::of(InterfaceTemplate::BasicCombatUnit)
    },
};
