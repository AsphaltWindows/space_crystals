//! The Hideout's panel (`factions/syndicate/structures/hideout.md > ObjectInterfaceState[Hideout]`): the Production
//! template, Q: Build Agent, W: Build Guard, E: Build Grenadier, X: Cancel Production and C: Set Rally Point; its
//! right-click sets the rally point. Q, W and E are its recipes, in their order, each greyed while the gate refuses it,
//! with the gate's reason: the Guard's while the player owns no Optics Lab, the Grenadier's while they own no Chemical
//! Plant.

use super::super::{InterfaceTemplate, PanelTemplate};

/// The Hideout's panel template: the Production template, its recipes in Q, W and E (`> Produces`).
pub const TEMPLATE: PanelTemplate = PanelTemplate::of(InterfaceTemplate::Production);
