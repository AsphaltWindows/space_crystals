//! The Hand of Heaven (`factions/cults/units/hand_of_heaven.md`): a tracked hull, its Silhouette's 128 × 68 rectangle
//! turned with its facing as its Silhouette is, with a dark tread down each long side ([`UnitShape::Tracked`]) and its
//! initials, "HOH", on it, as the Supply Delivery Station's "SDS" are its three words'. Its launcher is the barrel
//! every unit turret has (`crate::object_render::turret`), drawn at the turret's facing, which the sim turns 180° a
//! second within its 20° (`sc_sim::combat::turret`): to aim at most targets the hull turns, and the barrel barely
//! moves on it. Its missile is drawn in flight as a missile, nose first, on a parabola from its launcher to the ground
//! it lands on, as high halfway at every distance, its flight a fixed 3 s ([`ShotStyle::Ballistic`],
//! `crate::combat_effects::projectiles::BALLISTIC_PEAK`), its shadow under it, a placeholder; its blast is the ring of
//! every blast, of its AoERadius, 48 su (`crate::combat_effects::blasts`). Its panel is the BasicCombatUnit template
//! plus CanTargetGround (its Attack Ground), with W: Reverse, its CanReverse. The Junkyard builds it of three Recruits.

use crate::combat_effects::ShotStyle;
use crate::command_ui::interface::templates::{InterfaceTemplate, PanelTemplate};
use crate::kinds::ClientKind;
use crate::object_render::{Look, UnitShape};

pub const KIND: ClientKind = ClientKind {
    label: "HOH",
    look: Look::Unit {
        shape: UnitShape::Tracked,
        tagged: true,
    },
    shot: Some(ShotStyle::Ballistic),
    slow_shot: None,
    template: PanelTemplate::of(InterfaceTemplate::BasicCombatUnit),
};
