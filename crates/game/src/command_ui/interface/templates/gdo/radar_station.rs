//! The Radar Station's panel (`factions/gdo/structures/radar_station.md > Placeholder stats`)
//! - Q awaits its point (`PanelCommand::Cast`), where a left-click anywhere on the map, seen or not, scans there from
//!   this station (`sc_sim::Command::Cast`, `sc_sim::AbilityArea::AnyPoint`); a click off the map is an invalid target
//!   (`crate::command_ui::resolution::target_resolution`). The cursor's circle shows the scan's 6 grid units round the
//!   point (`crate::command_ui::indicators`).
//! - Q is greyed while the station cools down (`sc_sim::Sim::can_cast`: `sc_sim::Reject::CoolingDown`), and pressed
//!   then says so (`crate::command_ui::feedback::COOLING_DOWN_TEXT`).
//!
//! It is Ungroupable: the ActiveGroup is the one station Tabbed to, whose cooldown a Scan starts. No rally point, so no
//! C and no right-click (`crate::command_ui::resolution::object_right_click`).

use sc_sim::AreaAbility;

use super::super::{InterfaceTemplate, PanelCommand, PanelTemplate};

/// The Radar Station's panel template.
pub const TEMPLATE: PanelTemplate = PanelTemplate::of(InterfaceTemplate::RadarStation);

/// Its DefaultState, slot by slot (`CommandSlot::all` order): Scan in Q.
#[rustfmt::skip]
pub const GRID: [Option<PanelCommand>; 12] = [
    Some(PanelCommand::Cast(AreaAbility::Scan)), None, None, None,
    None,                                        None, None, None,
    None,                                        None, None, None,
];
