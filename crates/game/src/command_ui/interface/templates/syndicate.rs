//! The Syndicate's panels: the Tunnel's ([`tunnel`]), with its EjectMenu
//! ([`eject_menu`]) and its ExpandMenu ([`expand_menu`], slice M4-F), and the Hideout's ([`hideout`]), the
//! Vehicle Assembly's ([`vehicle_assembly`]) and the Aerospace Assembly's ([`aerospace_assembly`]), the
//! Production template with their units not in the game yet in their slots; and the Agent's ([`agent`], slice M4-J1),
//! with its Build Tunnel and its Drop Off, the Shadebringer's ([`shadebringer`]), with its toggles, and
//! the Subterranean Transport's ([`transport`]), with its Unload All.

pub mod aerospace_assembly;
pub mod agent;
pub mod eject_menu;
pub mod expand_menu;
pub mod hideout;
pub mod prism;
pub mod shadebringer;
pub mod transport;
pub mod tunnel;
pub mod vehicle_assembly;
