//! The Subterranean Transport's two types (`factions/syndicate/units/subterranean_transport.md`): the Subterranean
//! Transport, above ground, and the Subterranean Transport (Burrowed), underground. Both are a tracked hull
//! ([`UnitShape::Tracked`]), a placeholder, with `STR` on the one and `STB` on the other (its `ST` is the Scout's);
//! unarmed. Their panel is the Transport's ( `crate::command_ui::interface::templates::grid`), its R Burrow on the
//! one and Surface on the other, each a vehicle deploy into the other type; its W, Reverse, only on the surfaced
//! one, so that a Transport burrowed or surfacing shows none (`factions/syndicate/units/subterranean_transport.md >
//! Placeholder stats`). The Vehicle Assembly's R trains the surfaced one. A loaded Transport shows its passengers as
//! pips over its HP bar to its owner (`crate::combat_effects`).

use crate::command_ui::interface::PanelCommand;
use crate::command_ui::interface::templates::{InterfaceTemplate, PanelTemplate};
use crate::kinds::ClientKind;
use crate::object_render::{Look, UnitShape};

/// The Subterranean Transport, above ground.
pub const SURFACED: ClientKind = ClientKind {
    label: "STR",
    look: Look::Unit {
        shape: UnitShape::Tracked,
        tagged: true,
    },
    shot: None,
    slow_shot: None,
    template: PanelTemplate {
        slots: &[(1, PanelCommand::Reverse)],
        ..PanelTemplate::of(InterfaceTemplate::Unit)
    },
};

/// The Subterranean Transport (Burrowed): the surfaced one's, but for its label and its W.
pub const BURROWED: ClientKind = ClientKind {
    label: "STB",
    template: PanelTemplate::of(InterfaceTemplate::Unit),
    ..SURFACED
};
