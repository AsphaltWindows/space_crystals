//! The Assault Bike (`factions/syndicate/units/assault_bike.md`): the plain unit box, the 72 × 36 box round its
//! Silhouette's trapezoid, turned with its facing as its Silhouette is, with its initials, `AB`, on it, and its
//! turret's barrel, which turns within its 40°. Its mortar is like the Grenadier's grenade, a slow, dodgeable explosive
//! projectile with area damage: drawn in flight as the grenade is ([`ShotStyle::Grenade`],
//! `crate::combat_effects::projectiles`), a placeholder, with its blast where it lands. Its panel is the
//! BasicCombatUnit template, which gives it Attack Ground and, as it CanReverse, W: Reverse. The Vehicle Assembly
//! trains it into the Tunnel Network, and a Tier 2+ Tunnel's EjectMenu lets it out, as it exits only through such
//! Tunnels: a Tier 1 Tunnel's shows its tile greyed, with the message `This Tunnel's tier is too low`.

use crate::combat_effects::ShotStyle;
use crate::command_ui::interface::templates::{InterfaceTemplate, PanelTemplate};
use crate::kinds::ClientKind;
use crate::object_render::{Look, UnitShape};

pub const KIND: ClientKind = ClientKind {
    label: "AB",
    look: Look::Unit {
        shape: UnitShape::Square,
        tagged: true,
    },
    shot: Some(ShotStyle::Grenade),
    slow_shot: None,
    template: PanelTemplate::of(InterfaceTemplate::BasicCombatUnit),
};
