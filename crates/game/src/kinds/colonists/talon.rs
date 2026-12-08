//! The Talon (`factions/colonists/units/talon.md`): a glider's look, the plain unit box with its label "TA" on it,
//! drawn in flight as every air unit is (`crate::object_render::flight`). Its plasma bolt is drawn as a streak
//! ([`ShotStyle::Streak`]). Its panel is the BasicCombatUnit template (the BasicCombatUnitInterfaceState).

use crate::combat_effects::ShotStyle;
use crate::command_ui::interface::templates::{InterfaceTemplate, PanelTemplate};
use crate::kinds::ClientKind;
use crate::object_render::{Look, UnitShape};

pub const KIND: ClientKind = ClientKind {
    label: "TA",
    look: Look::Unit {
        shape: UnitShape::Square,
        tagged: true,
    },
    shot: Some(ShotStyle::Streak),
    slow_shot: None,
    template: PanelTemplate::of(InterfaceTemplate::BasicCombatUnit),
};

#[cfg(test)]
mod tests {
    use super::*;
    use sc_sim::ObjectKind;

    /// The Talon's bolt is drawn as a streak.
    #[test]
    fn its_shot_is_a_streak() {
        assert_eq!(ShotStyle::of(Some(ObjectKind::Talon)), ShotStyle::Streak);
    }
}
