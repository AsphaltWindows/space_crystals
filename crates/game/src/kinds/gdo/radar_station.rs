//! The Radar Station (`factions/gdo/structures/radar_station.md`): a structure, labelled "RS", the
//! initials of its name. Its panel scans: Q awaits a point anywhere on the map
//! (`crate::command_ui::interface::templates::gdo::radar_station`), its Deployment Center entry live.

use crate::command_ui::interface::templates;
use crate::kinds::ClientKind;
use crate::object_render::Look;

pub const KIND: ClientKind = ClientKind {
    label: "RS",
    look: Look::Structure,
    shot: None,
    slow_shot: None,
    template: templates::gdo::radar_station::TEMPLATE,
};
