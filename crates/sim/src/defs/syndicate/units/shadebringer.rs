//! The Shadebringer — `factions/syndicate/units/shadebringer.md`: the Vehicle Assembly trains it, and its Sludge.

use crate::defs::units::{FieldDef, MovementAttrs, PatchKind, SlowDef, TankDef, ToggleDef, UnitBase, UnitDef};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind, PoolDef, PoolStart, Refill};
use crate::defs::{ArmorUpgrade, ResearchLine};
use crate::defs::{CastCost, OnSelfDef, OnSelfEffect, SpellDef, Tech};
use crate::player::Faction;
use crate::units::{per_sec, per_sec2, secs};

/// `factions/syndicate/units/shadebringer.md`: the Syndicate support vehicle. Wheeled, with no attack and no turret,
/// and its two toggles, Sludge and Cover. It drives by its FixedTurnRadiusMovement as any wheeled unit does; the
/// Vehicle Assembly trains it behind a Vault (`SHADEBRINGER_RECIPE`), and it carries its tank ([`TANK`],
/// `crate::patches`: `> Charges and recharging`) with its two toggles (`> Sludge (toggle)`, `> Cover (toggle)`). Its numbers, and its fields' ([`SLUDGE`], [`SMOKE`]), are the design's "Placeholder
/// stats".
pub(crate) const SHADEBRINGER: ObjectDef = ObjectDef {
    kind: ObjectKind::Shadebringer,
    name: "Shadebringer",
    faction: Some(Faction::Syndicate),
    category: Category::Unit,
    // Silhouette 56x40 space units: its length along its facing, turned with the facing, as every vehicle's
    // (`ObjectDef::silhouette_turns`).
    footprint: Footprint::Silhouette { w: 56.0, h: 40.0 },
    selectable: true,
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    groupable: true,
    sight_range: 6.0,
    max_hp: Some(160.0),
    armor: Armor { point: 2.0, full: 2.0 },
    // `factions/syndicate/structures/forge.md > Research`.
    armor_upgrade: Some(ArmorUpgrade {
        line: ResearchLine::ArmoredChassis,
        per_level: Armor { point: 1.0, full: 1.0 },
    }),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::WheeledVehicle,
        movement: MovementAttrs::FixedTurnRadius {
            minimum_turn_radius: 80.0,
            forward_acceleration: Some(per_sec2(256.0)),
            forward_max_speed: per_sec(128.0),
            reverse_acceleration: Some(per_sec2(128.0)),
            reverse_max_speed: per_sec(48.0),
            deceleration: Some(per_sec2(256.0)),
        },
        rugged_terrain_defense_bonus: None,
        turret: None,
        attack: None,
        // Refract (`factions/syndicate/units/shadebringer.md > Refract (ability)`; `crate::refract`), its numbers
        // placeholders (`factions/syndicate/units/shadebringer.md > Placeholder stats`).
        spells: &[SpellDef::OnSelf(OnSelfDef {
            effect: OnSelfEffect::Refract,
            cost: CastCost::Free,
            time: secs(5.0),
            cooldown: secs(30.0),
            gate: Some(Tech::Refract),
            flying_only: false,
        })],
        tunnel_space_cost: Some(2),
        tank: Some(TANK),
        ..UnitDef::NONE
    }),
    ..ObjectDef::NONE
};

/// Its tank (`UnitDef::tank`, `crate::patches`; `> Charges and recharging`, `> Placeholder stats`).
pub(crate) const TANK: TankDef = TankDef {
    pool: PoolDef {
        max: 200.0,
        start: PoolStart::Full,
        refill: Refill::Service(10.0),
        min: 0.0,
    },
    toggles: &[
        ToggleDef {
            lays: PatchKind::Sludge,
            drain: 10.0,
        },
        ToggleDef {
            lays: PatchKind::Smoke,
            drain: 10.0,
        },
    ],
};

/// The sludge's field (`Ruleset::fields`, `crate::patches`; `> Placeholder stats`): half the trail's width, and its
/// slow. The bases it slows are `> Sludge (toggle)`'s.
pub(crate) const SLUDGE: FieldDef = FieldDef {
    radius: 24.0,
    life: 10.0,
    linger: None,
    slow: Some(SlowDef {
        by: 0.4,
        after: 2.0,
        // Drill Units are slowed only while on the surface (`patches::slows`).
        bases: &[
            UnitBase::LightInfantry,
            UnitBase::HeavyInfantry,
            UnitBase::WheeledVehicle,
            UnitBase::TrackedVehicle,
            UnitBase::DrillUnit,
            UnitBase::Mech,
        ],
    }),
    blocks_sight: false,
};

/// The smoke's field (`Ruleset::fields`; `> Cover (toggle)`, `> Placeholder stats`): half the wall's width, and
/// it blocks sight (`crate::vision`).
pub(crate) const SMOKE: FieldDef = FieldDef {
    radius: 32.0,
    life: 12.0,
    linger: None,
    slow: None,
    blocks_sight: true,
};

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;

    #[test]
    fn the_shadebringer_follows_the_design() {
        let def = ObjectKind::Shadebringer.def();
        assert_eq!(
            (def.name, def.category, def.faction),
            ("Shadebringer", Category::Unit, Some(Faction::Syndicate))
        );
        assert_eq!(def.silhouette(), Some(Vec2::new(56.0, 40.0)));
        let two = Armor { point: 2.0, full: 2.0 };
        assert_eq!(
            (def.max_hp, def.max_shields, def.armor, def.sight_range),
            (Some(160.0), None, two, 6.0)
        );
        assert_eq!((def.selectable, def.destructible, def.groupable), (true, true, true));
        let unit = def.unit.as_ref().unwrap();
        assert_eq!(unit.base, UnitBase::WheeledVehicle);
        let movement = MovementAttrs::FixedTurnRadius {
            minimum_turn_radius: 80.0,
            forward_acceleration: Some(0.25),
            forward_max_speed: 4.0,
            reverse_acceleration: Some(0.125),
            reverse_max_speed: 1.5,
            deceleration: Some(0.25),
        };
        assert_eq!(unit.movement, movement);
        assert_eq!((unit.turret, unit.attack), (None, None), "no attack and no turret");
        assert_eq!(
            (
                unit.tunnel_space_cost,
                unit.unit_control_cost,
                unit.beacon_capacity_cost
            ),
            (Some(2), None, None)
        );
        assert_eq!((unit.worker, unit.deploy, unit.separation_radius), (None, None, None));
        let tank = unit.tank.expect("its tank");
        assert_eq!(
            (tank.pool.max, tank.pool.start, tank.pool.refill, tank.pool.min),
            (200.0, PoolStart::Full, Refill::Service(10.0), 0.0)
        );
        let sludge = unit.toggle(PatchKind::Sludge).expect("its Sludge's toggle");
        assert_eq!(sludge.drain, 10.0);
        let field = PatchKind::Sludge.def();
        assert_eq!((field.radius, field.life, field.linger), (24.0, 10.0, None));
        let slow = field.slow.expect("sludge slows");
        assert_eq!((slow.by, slow.after), (0.4, 2.0));
        let slowed: Vec<UnitBase> = (UnitBase::ALL.into_iter())
            .filter(|base| slow.bases.contains(base))
            .collect();
        let hover_or_air = [UnitBase::HoverVehicle, UnitBase::HoverCraft, UnitBase::Glider];
        let ground: Vec<UnitBase> = (UnitBase::ALL.into_iter())
            .filter(|base| !hover_or_air.contains(base))
            .collect();
        assert_eq!(slowed, ground, "infantry, non-hover vehicles, Mechs and Drill Units");
        assert!(!field.blocks_sight);
        assert_eq!(tank.toggles.len(), 2, "Sludge's and Cover's");
        let cover = unit.toggle(PatchKind::Smoke).expect("its Cover's toggle");
        assert_eq!(cover.drain, 10.0);
        let smoke = PatchKind::Smoke.def();
        assert_eq!(
            (smoke.radius, smoke.life, smoke.linger, smoke.slow, smoke.blocks_sight),
            (32.0, 12.0, None, None, true)
        );
    }
}
