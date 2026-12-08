//! The Plasma Turret (`factions/colonists/structures/plasma_turret.md`): a structure, labelled `PT`, with no commands
//! beyond selection. It fires an instant plasma streak at ground units (`sc_sim::defs::StructureDef::attack`): a
//! turret's look, a barrel that turns to face what it fires at (`Look::Turret`), its shot drawn as a short streak
//! travelling to the target ([`ShotStyle::Streak`]).

use crate::combat_effects::ShotStyle;
use crate::command_ui::interface::templates::PanelTemplate;
use crate::kinds::ClientKind;
use crate::object_render::Look;

pub const KIND: ClientKind = ClientKind {
    label: "PT",
    look: Look::Turret,
    shot: Some(ShotStyle::Streak),
    slow_shot: None,
    template: PanelTemplate::NONE,
};

#[cfg(test)]
mod tests {
    use super::*;
    use sc_sim::ObjectKind;

    /// The Plasma Turret's shot is drawn as a streak.
    #[test]
    fn its_shot_is_a_streak() {
        assert_eq!(ShotStyle::of(Some(ObjectKind::PlasmaTurret)), ShotStyle::Streak);
    }
}
