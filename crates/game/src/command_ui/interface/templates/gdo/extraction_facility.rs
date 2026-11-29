//! The Extraction Facility's panel (`factions/gdo/economy.md > ExtractionFacility >
//! ObjectInterfaceState[ExtractionFacility]`): its DefaultState builds the Extraction Plate, then places it
//! (`super::super::state_grid`). No right-click.

use super::super::{InterfaceTemplate, PanelCommand, PanelTemplate};

/// The Extraction Facility's panel template, the Structure base, its commands its def's parts' (`super::super::PARTS`):
/// its X while it holds the plate ready is X: Cancel Ready Plate.
pub const TEMPLATE: PanelTemplate = PanelTemplate {
    names: &[(PanelCommand::CancelReady, "Cancel Ready Plate")],
    ..PanelTemplate::of(InterfaceTemplate::Structure)
};
