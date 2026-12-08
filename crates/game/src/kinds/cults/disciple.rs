//! The Disciple (`factions/cults/units/disciple.md`): a LightInfantry's round body, the Militant's, with its first and
//! last letters, "DE", on it; unarmed (placeholder), so it fires no shots. The Cathedral
//! trains it, which brings its panel (`> Placeholder stats`: the BasicCombatUnitInterfaceState, plus Shroud in R and
//! Mirage in F): the BasicCombatUnit template, its attack
//! commands greyed, Shroud in R, and Mirage in F
//! (`crate::command_ui::interface::templates::cults::disciple`); its clouds are drawn by `crate::shroud_view`, and its
//! channelling stance too (`crate::shroud_view::stance`). Its energy shows in a bar under its HP bar
//! (`crate::combat_effects`) and in the InfoPanel (`crate::hud::info_panel`).
//!
//! Its illusions (`sc_sim::mirage`) are Disciples to every enemy: this kind, this look, this name. Their owner
//! alone sees them washed out (`crate::object_render::illusion_color`) and reads `Disciple (illusion)` in the
//! InfoPanel (`factions/cults/units/disciple.md > Spells > Mirage`); their energy bar and line show their parent's
//! energy, to everyone.

use crate::command_ui::interface::templates::cults::disciple::TEMPLATE;
use crate::kinds::ClientKind;
use crate::object_render::{Look, UnitShape};

pub const KIND: ClientKind = ClientKind {
    label: "DE",
    look: Look::Unit {
        shape: UnitShape::Round,
        tagged: true,
    },
    shot: None,
    slow_shot: None,
    template: TEMPLATE,
};
