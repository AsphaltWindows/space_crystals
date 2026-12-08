//! The Machine Shop (`factions/cults/structures/machine_shop.md`): a structure, labelled with its
//! initials, "MS". Its research is not designed: no panel, and Recruits can't enter it.

use crate::command_ui::interface::templates::PanelTemplate;
use crate::kinds::ClientKind;
use crate::object_render::Look;

pub const KIND: ClientKind = ClientKind {
    label: "MS",
    look: Look::Structure,
    shot: None,
    slow_shot: None,
    template: PanelTemplate::NONE,
};
