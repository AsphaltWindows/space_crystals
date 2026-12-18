//! The GDO's mine (`factions/gdo/units/twister.md > Mines`), what a Twister lays. It is an object of a category of its
//! own ([`Category::Mine`]), with a Silhouette and neither unit nor structure attributes, so that it neither moves nor
//! collides, nor counts as a building. What it does as a mine is its [`MineDef`] (`crate::combat::mines`).

use crate::defs::units::UnitBase;
use crate::defs::{Armor, Category, Footprint, MineDef, ObjectDef, ObjectKind};
use crate::player::Faction;
use crate::units::secs;

/// `factions/gdo/units/twister.md > Placeholder stats`.
pub(crate) const MINE: ObjectDef = ObjectDef {
    kind: ObjectKind::Mine,
    name: "Mine",
    faction: Some(Faction::Gdo),
    category: Category::Mine,
    footprint: Footprint::Silhouette { w: 16.0, h: 16.0 },
    selectable: true,
    // `factions/gdo/units/twister.md > Mines`.
    destructible: true,
    groupable: true,
    sight_range: 1.0,
    max_hp: Some(40.0),
    armor: Armor {
        point: 12.0,
        full: 12.0,
    },
    needs_flat_ground: false,
    mine: Some(MineDef {
        lay_frames: secs(1.0),
        trigger_radius: 32.0,
        delay: secs(0.5),
        damage: 200.0,
        radius: 64.0,
        // `factions/gdo/units/twister.md > Mines`: hover units.
        passed_by: &[UnitBase::HoverVehicle, UnitBase::HoverCraft],
    }),
    ..ObjectDef::NONE
};

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;

    /// A GDO mine: a 16×16 su object of its own category, selectable and Groupable, MaxHP 40, armour 12/12, sight
    /// 1 GU, with neither unit nor structure attributes, and so no movement, no tile footprint and no Unit Control. Laid
    /// in 16 frames; set off within 32 su, it blasts 8 frames later, 200 over 64 su; hover units pass over it.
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
            (
                Some(40.0),
                None,
                Armor {
                    point: 12.0,
                    full: 12.0
                }
            )
        );
        assert_eq!(def.sight_range, 1.0);
        let mine = def.mine.expect("a mine");
        assert_eq!(
            (
                mine.lay_frames,
                mine.trigger_radius,
                mine.delay,
                mine.damage,
                mine.radius
            ),
            (32, 32.0, 16, 200.0, 64.0)
        );
        assert_eq!(mine.passed_by, [UnitBase::HoverVehicle, UnitBase::HoverCraft]);
        assert_eq!((def.selectable, def.destructible, def.groupable), (true, true, true));
        assert!(def.unit.is_none() && def.structure.is_none() && def.default_settings.is_none());
        let mines: Vec<ObjectKind> = (ObjectKind::ALL.iter().copied())
            .filter(|kind| kind.def().category == Category::Mine)
            .collect();
        assert_eq!(mines, [ObjectKind::Mine]);
    }

    /// `Ruleset::structural_diff`: a mine's numbers apply live; whether a type is a mine, and the bases that pass over
    /// it, are structure.
    #[test]
    fn a_mine_s_numbers_apply_live_and_its_bases_are_structure() {
        use crate::ruleset::Ruleset;
        let builtin = Ruleset::builtin();
        let changed = |change: &dyn Fn(&mut MineDef)| {
            let mut rules = Ruleset::builtin();
            change(rules.defs.get_mut(ObjectKind::Mine).mine.as_mut().unwrap());
            builtin.structural_diff(&rules).map(|at| at.field)
        };
        assert_eq!(changed(&|m| m.lay_frames = 3), None);
        assert_eq!(changed(&|m| m.trigger_radius = 10.0), None);
        assert_eq!(changed(&|m| m.delay = 2), None);
        assert_eq!(changed(&|m| m.damage = 50.0), None);
        assert_eq!(changed(&|m| m.radius = 9.0), None);
        assert_eq!(changed(&|m| m.passed_by = &[UnitBase::HoverVehicle]), Some("passed_by"));
        let mut rules = Ruleset::builtin();
        rules.defs.get_mut(ObjectKind::Mine).mine = None;
        assert_eq!(builtin.structural_diff(&rules).map(|at| at.field), Some("mine"));
    }
}
