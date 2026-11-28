//! The Twister (`factions/gdo/units/twister.md`): the plain unit box, its Silhouette's rectangle turned with its
//! facing, as every vehicle's, with its first and last letters, `TR`, on it. Its machine gun's shots are tracers, from
//! the barrel every unit turret has (`crate::object_render::turret`). Its panel is the BasicCombatUnit template plus
//! the Lay Mine (targeted) command in R and Buy Mine in F (`factions/gdo/units/twister.md > Placeholder stats`), which
//! are not built yet: each holds its slot, greyed, as unavailable ([`Planned::LayMine`], [`Planned::BuyMine`]). The
//! Factory trains it, its W.

use crate::combat_effects::ShotStyle;
use crate::command_ui::interface::templates::{InterfaceTemplate, PanelTemplate, Planned};
use crate::kinds::ClientKind;
use crate::object_render::{Look, UnitShape};

pub const KIND: ClientKind = ClientKind {
    label: "TR",
    look: Look::Unit {
        shape: UnitShape::Square,
        tagged: true,
    },
    shot: Some(ShotStyle::Tracer),
    template: PanelTemplate {
        planned: &[(3, Planned::LayMine), (7, Planned::BuyMine)],
        ..PanelTemplate::of(InterfaceTemplate::BasicCombatUnit)
    },
};
