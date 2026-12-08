//! The Laser Turret (`factions/syndicate/structures/laser_turret.md`), a pop-up and nothing else: raised, a
//! structure's footprint with a barrel on it that turns to face what it fires at, and lowered, an underground outline
//! (`crate::object_render`'s turret look). Its laser is red, as every Syndicate laser-shooting unit and structure's is
//! (`factions/syndicate/units/README.md`). It has no commands (`factions/syndicate/structures/laser_turret.md >
//! Targeting`), so no panel: a selected one shows its InfoPanel alone, and its site the site's Cancel
//! (`crate::command_ui::interface::templates::SITE_GRID`). Its label is its initials, `LT`, as the Agent's D
//! placeholder's was.

use crate::combat_effects::ShotStyle;
use crate::command_ui::interface::templates::PanelTemplate;
use crate::kinds::ClientKind;
use crate::object_render::Look;

pub const KIND: ClientKind = ClientKind {
    label: "LT",
    look: Look::Turret,
    shot: Some(ShotStyle::RedLaser),
    slow_shot: None,
    template: PanelTemplate::NONE,
};
