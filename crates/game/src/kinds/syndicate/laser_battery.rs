//! The Laser Battery's two types (`factions/syndicate/units/laser_battery.md`, design change 0367): the Laser Battery
//! and the Laser Battery (Deployed) ("**Two unit types**"). Both are a tracked hull ([`UnitShape::Tracked`],
//! "Treaded"),
//! their Silhouette's rectangle turned with their facing, with "LB" on the mobile one and "LBD" on the deployed one;
//! both fire a red laser (design change 0207: "every Syndicate laser-shooting unit and structure (Guard, Laser Battery,
//! Laser Turret) fires a **red** laser"). Both panels are the BasicCombatUnit template, "used by combat units"
//! (`systems/controls/interface.md > BasicCombatUnitInterfaceState`), as the Artillery Rig's
//! (`factions/gdo/units/artillery_rig.md > Placeholder stats`), "plus **R: Deploy** (mobile) / **R: Undeploy**
//! (deployed)" (the grid adds R for a type that deploys) and F: Amplify
//! (`factions/syndicate/units/laser_battery.md > Amplify (ability)`; the grid adds it for a type whose attack has
//! surges). The mobile one has W: Reverse, as it CanReverse; a deployed one's movement commands are greyed by the gate
//! (plan decision T87), as the deployed Rig's. The deployed one never enters the Tunnel Network.

use crate::combat_effects::ShotStyle;
use crate::command_ui::interface::templates::{InterfaceTemplate, PanelTemplate};
use crate::kinds::ClientKind;
use crate::object_render::{Look, UnitShape};

/// The Laser Battery.
pub const MOBILE: ClientKind = ClientKind {
    label: "LB",
    look: Look::Unit {
        shape: UnitShape::Tracked,
        tagged: true,
    },
    shot: Some(ShotStyle::RedLaser),
    template: PanelTemplate::of(InterfaceTemplate::BasicCombatUnit),
};

/// The Laser Battery (Deployed): the Laser Battery's, but for its label.
pub const DEPLOYED: ClientKind = ClientKind { label: "LBD", ..MOBILE };
