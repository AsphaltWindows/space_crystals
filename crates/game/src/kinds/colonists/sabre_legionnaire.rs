//! The Sabre Legionnaire (`factions/colonists/units/legionnaire_sabre.md`): a HeavyInfantry's square, the Rifle
//! Legionnaire's too, as the Legionnaire's two forms share one silhouette
//! (`factions/colonists/units/weapon_conversion.md`), which their labels tell apart. Its panel is
//! the BasicCombatUnitInterfaceState, plus a Convert to Rifle Legionnaire in R
//! (`crate::command_ui::interface::templates::grid`).

use crate::combat_effects::ShotStyle;
use crate::command_ui::interface::templates::{InterfaceTemplate, PanelTemplate};
use crate::kinds::ClientKind;
use crate::object_render::{Look, UnitShape};

pub const KIND: ClientKind = ClientKind {
    label: "SL",
    look: Look::Unit {
        shape: UnitShape::Square,
        tagged: true,
    },
    shot: Some(ShotStyle::Tracer),
    slow_shot: None,
    template: PanelTemplate::of(InterfaceTemplate::BasicCombatUnit),
};
