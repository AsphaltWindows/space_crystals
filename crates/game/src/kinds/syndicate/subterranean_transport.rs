//! The Subterranean Transport's two types (`factions/syndicate/units/subterranean_transport.md`): the Subterranean
//! Transport, above ground, and the Subterranean Transport (Burrowed), underground. Both are a tracked hull
//! ([`UnitShape::Tracked`]), a placeholder, with `STR` on the one and `STB` on the other (its `ST` is the Scout's);
//! unarmed. Their panel is the Transport's (Q Move, X Stop, R Burrow / Surface, F Unload All;
//! `crate::command_ui::interface::templates::grid`), its R held until burrowing is built; the Vehicle
//! Assembly's R trains the surfaced one, and the burrowed one is the debug spawn's alone until then. A loaded
//! Transport shows its passengers as pips over its HP bar to its owner (`crate::combat_effects`).

use crate::command_ui::interface::templates::{InterfaceTemplate, PanelTemplate, Planned};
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
    template: PanelTemplate {
        planned: &[(R, Planned::Burrow)],
        ..PanelTemplate::of(InterfaceTemplate::Unit)
    },
};

/// The Subterranean Transport (Burrowed): the surfaced one's, but for its label and its R.
pub const BURROWED: ClientKind = ClientKind {
    label: "STB",
    template: PanelTemplate {
        planned: &[(R, Planned::Surface)],
        ..PanelTemplate::of(InterfaceTemplate::Unit)
    },
    ..SURFACED
};

/// R, which its burrowing will hold (`factions/syndicate/units/subterranean_transport.md > Placeholder stats`).
const R: usize = 3;
