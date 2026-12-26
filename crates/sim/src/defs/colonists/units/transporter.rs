//! The Transporter — `factions/colonists/units/transporter.md`: the Robo Portal's unarmed hover aircraft ([`RECIPE`]),
//! which carries no units but brings one of its owner's to itself with its energy (`> Transport`, `crate::transport`).

use crate::defs::structures::Recipe;
use crate::defs::units::{MovementAttrs, UnitBase, UnitDef};
use crate::defs::{
    Armor, ArmorUpgrade, CastCost, CastTargets, Category, Footprint, ObjectDef, ObjectKind, OnUnitDef, OnUnitEffect,
    PoolDef, PoolStart, Refill, ResearchLine, SpellDef,
};
use crate::math::PI;
use crate::player::Faction;
use crate::units::{per_sec, per_sec2, secs};

/// `factions/colonists/units/transporter.md > Placeholder stats`: a HoverCraft in the air, its energy (`> Energy`,
/// `crate::energy`) feeding its one spell, a targeted unit cast (`> Transport`).
pub(crate) const TRANSPORTER: ObjectDef = ObjectDef {
    kind: ObjectKind::Transporter,
    name: "Transporter",
    faction: Some(Faction::Colonists),
    category: Category::Unit,
    footprint: Footprint::Silhouette { w: 48.0, h: 48.0 },
    selectable: true,
    destructible: true,
    groupable: false,
    sight_range: 8.0,
    max_hp: Some(60.0),
    max_shields: Some(40.0),
    armor: Armor { point: 0.0 },
    // `factions/colonists/units/transporter.md`: Adaptive Spaceframes
    // (`factions/colonists/structures/structural_analyzer.md > Research`).
    armor_upgrade: Some(ArmorUpgrade {
        line: ResearchLine::AdaptiveSpaceframes,
        per_level: Armor { point: 1.0 },
    }),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::HoverCraft,
        // `> Placeholder stats`: UnitBaseAttributes[HoverCraft].
        movement: MovementAttrs::Drag {
            forward_acceleration: per_sec2(153.6),
            omni_directional_acceleration: per_sec2(51.2),
            drag_ratio: per_sec(1.6),
            turn_rate: per_sec(192.0 * PI / 180.0),
        },
        turret: None,
        attack: None,
        beacon_capacity_cost: Some(2),
        separation_radius: Some(56.0),
        spells: &[SpellDef::OnUnit(OnUnitDef {
            effect: OnUnitEffect::Transport,
            cost: CastCost::PerCapacity(25.0),
            // `> Transport`: any own unit, anywhere on the map.
            range: None,
            targets: CastTargets::Own,
            time: secs(1.0),
            amount: 0.0,
            cooldown: secs(0.0),
            bases: &[],
            gate: None,
            leash: None,
            queueable: true,
        })],
        ..UnitDef::NONE
    }),
    energy: Some(PoolDef {
        max: 200.0,
        start: PoolStart::At(50.0),
        refill: Refill::PerSecond(0.75),
        min: 0.0,
    }),
    ..ObjectDef::NONE
};

/// `factions/colonists/units/transporter.md > Placeholder stats` and `> Unit Prerequisite`: the Robo Portal's E; a
/// Relay Array and a Fusion Core must stand.
pub(crate) const RECIPE: Recipe = Recipe {
    kind: ObjectKind::Transporter,
    cost: 50,
    frames: secs(25.0),
    requires: &[ObjectKind::RelayArray, ObjectKind::FusionCore],
    supplies: 0,
    flux: 0,
    alloys: 0,
    essence: 100,
};

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec2;

    /// `factions/colonists/units/transporter.md > Placeholder stats`: its body, its HoverCraft numbers, its energy,
    /// its Transport and its recipe; no weapon, nothing carried.
    #[test]
    fn the_transporter_follows_the_design() {
        let def = ObjectKind::Transporter.def();
        assert_eq!(def.silhouette(), Some(Vec2::new(48.0, 48.0)));
        assert_eq!(
            (def.max_hp, def.max_shields, def.armor, def.sight_range, def.groupable),
            (Some(60.0), Some(40.0), Armor { point: 0.0 }, 8.0, false)
        );
        let unit = def.unit.as_ref().unwrap();
        assert_eq!(
            (
                unit.base,
                unit.attack,
                unit.beacon_capacity_cost,
                unit.separation_radius
            ),
            (UnitBase::HoverCraft, None, Some(2), Some(56.0))
        );
        assert_eq!(
            unit.movement,
            MovementAttrs::Drag {
                forward_acceleration: 0.15,
                omni_directional_acceleration: 0.05,
                drag_ratio: 0.05,
                turn_rate: 6.0 * PI / 180.0,
            }
        );
        let energy = def.energy.unwrap();
        assert_eq!(
            (energy.max, energy.start, energy.refill),
            (200.0, PoolStart::At(50.0), Refill::PerSecond(0.75))
        );
        let transport = unit.spells[0].on_unit(OnUnitEffect::Transport).unwrap();
        assert_eq!(
            (transport.cost, transport.range, transport.targets, transport.time),
            (CastCost::PerCapacity(25.0), None, CastTargets::Own, 32)
        );
        assert_eq!(unit.spells.len(), 1);
        assert_eq!(
            (RECIPE.cost, RECIPE.essence, RECIPE.frames, RECIPE.requires),
            (50, 100, 800, &[ObjectKind::RelayArray, ObjectKind::FusionCore][..])
        );
        assert_eq!((RECIPE.supplies, RECIPE.flux, RECIPE.alloys), (0, 0, 0));
    }
}
