//! The GDO's mine (`factions/gdo/units/twister.md > Mines`): near enough a permanently deployed unit, so drawn as a
//! unit's body, small and untagged: an octagon of its 16 su Silhouette, its label, `ME`, the first and last letters of
//! its one-word name, on its portrait only. **Placeholder**: its look and its hiding underground are not drawn yet, as
//! no Twister lays it; it has no panel.

use crate::command_ui::interface::templates::PanelTemplate;
use crate::kinds::ClientKind;
use crate::object_render::{Look, UnitShape};

pub const KIND: ClientKind = ClientKind {
    label: "ME",
    look: Look::Unit {
        shape: UnitShape::Octagon,
        tagged: false,
    },
    shot: None,
    slow_shot: None,
    template: PanelTemplate::NONE,
};
