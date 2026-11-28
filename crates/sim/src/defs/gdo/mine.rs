//! The GDO's mine — `factions/gdo/units/twister.md > Mines`: what a Twister lays. A mine is closer to a permanently
//! deployed unit than to a structure: it is not a structure and it can be selected by its owner, like a unit. It is an
//! object of a category of its own ([`Category::Mine`]), with a Silhouette and neither unit nor structure attributes,
//! so that it neither moves nor collides, nor counts as a building. Its numbers are the design's "Placeholder stats".
//! Its trigger and its blast (activation radius, delay, explosion damage and radius), its hiding and its Unit Control
//! of 0 are in the design's numbers.

use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::player::Faction;

/// `factions/gdo/units/twister.md > Mines`: its placeholder stats.
pub(crate) const MINE: ObjectDef = ObjectDef {
    kind: ObjectKind::Mine,
    name: "Mine",
    faction: Some(Faction::Gdo), // the GDO's Twister lays it
    category: Category::Mine,
    footprint: Footprint::Silhouette { w: 16.0, h: 16.0 }, // "mine Size: a 16x16 su object, hidden underground"
    selectable: true, // "it **can be selected** by its owner, like a unit" (design change 0426)
    // Enemies can attack and kill mines; one destroyed by damage doesn't explode.
    destructible: true,
    groupable: true, // "Designer's placeholders: Unit Control 0, Groupable true, no commands in its panel yet."
    // **Placeholder (not in the design: a mine's SightRange)**: 0, as a map resource's: it is hidden underground.
    sight_range: 0.0,
    max_hp: Some(40.0), // "mine HP 40"
    // **Placeholder (not in the design: a mine's armour)**: none.
    armor: Armor::NONE,
    needs_flat_ground: false,
    ..ObjectDef::NONE
};

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;

    /// A GDO mine: a 16×16 su object of its own category, selectable and Groupable, MaxHP 40, with neither unit nor
    /// structure attributes, and so no movement, no tile footprint and no Unit Control.
    #[test]
    fn the_mine_follows_the_design() {
        let def = ObjectKind::Mine.def();
        assert_eq!(
            (def.name, def.category, def.faction),
            ("Mine", Category::Mine, Some(Faction::Gdo))
        );
        assert_eq!((def.silhouette(), def.tile_size()), (Some(Vec2::new(16.0, 16.0)), None));
        assert_eq!(
            (def.max_hp, def.max_shields, def.armor),
            (Some(40.0), None, Armor::NONE)
        );
        assert_eq!((def.selectable, def.destructible, def.groupable), (true, true, true));
        assert!(def.unit.is_none() && def.structure.is_none() && def.default_settings.is_none());
        let mines: Vec<ObjectKind> = (ObjectKind::ALL.iter().copied())
            .filter(|kind| kind.def().category == Category::Mine)
            .collect();
        assert_eq!(mines, [ObjectKind::Mine]);
    }
}
