//! The Prayer-mobile (`factions/cults/units/prayer_mobile.md`): a wheeled vehicle with a megaphone and no weapon: its
//! Silhouette's rectangle, turned with its facing as its Silhouette
//! is, on four wheels, with a megaphone at its front ([`UnitShape::Megaphone`], a placeholder)
//! and its initials, "PM", on it; unarmed. The Chop
//! Shop builds it (E, greyed `Requires a Temple` until one stands) and its panel is the BasicCombatUnit template
//! without attack commands, plus Inspire in R and Suppress in F:
//! without its D, Attack Ground (`PanelTemplate::without_attacks`), and alone without its A, as an
//! unarmed unit's, its W Reverse the Seeker's (it CanReverse); its two casts in R and F
//! (`command_ui::interface::templates::grid`), issued at once, each greyed while it lacks the energy
//! (`sc_sim::Reject::NotEnoughEnergy`).

use crate::command_ui::interface::templates::{InterfaceTemplate, PanelTemplate};
use crate::kinds::ClientKind;
use crate::object_render::{Look, UnitShape};

pub const KIND: ClientKind = ClientKind {
    label: "PM",
    look: Look::Unit {
        shape: UnitShape::Megaphone,
        tagged: true,
    },
    shot: None,
    slow_shot: None,
    template: PanelTemplate {
        without_attacks: true,
        ..PanelTemplate::of(InterfaceTemplate::BasicCombatUnit)
    },
};
