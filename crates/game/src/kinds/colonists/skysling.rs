//! The Skysling (`factions/colonists/structures/skysling.md`): a structure, labelled `SK`, with no commands beyond
//! selection. It fires homing missiles at aircraft (`sc_sim::defs::StructureDef::attack`): a turret's look, a barrel
//! that turns to face what it fires at (`Look::Turret`), its missiles drawn as the Missile Turret's are
//! ([`ShotStyle::Missile`]), along the path the sim steers them.

use crate::combat_effects::ShotStyle;
use crate::command_ui::interface::templates::PanelTemplate;
use crate::kinds::ClientKind;
use crate::object_render::Look;

pub const KIND: ClientKind = ClientKind {
    label: "SK",
    look: Look::Turret,
    shot: Some(ShotStyle::Missile),
    slow_shot: None,
    template: PanelTemplate::NONE,
};
