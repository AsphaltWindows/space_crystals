//! The Cathedral (`factions/cults/structures/cathedral.md`): a structure, labelled with its first and last letters,
//! "CL", as its Construct menus' entry was. The Recruits build it (Advanced C, greyed
//! `Requires a Temple` while their player owns none) and it trains Disciples from its pool: its panel is the pool
//! buildings' (`crate::command_ui::interface::templates::cults::armory`; `> Placeholder stats` gives it the Armory's
//! panel, with a Train Disciple, a Release, an Eject All, a Set Rally Point and a Cancel Production), its KindMenus its
//! one recipe's, and its right-click sets the rally point.

use crate::command_ui::interface::templates::cults::armory::TEMPLATE;
use crate::kinds::ClientKind;
use crate::object_render::Look;

pub const KIND: ClientKind = ClientKind {
    label: "CL",
    look: Look::Structure,
    shot: None,
    slow_shot: None,
    template: TEMPLATE,
};
