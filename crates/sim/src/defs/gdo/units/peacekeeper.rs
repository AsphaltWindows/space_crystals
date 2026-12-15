//! The Peacekeeper — `factions/gdo/units/peacekeeper.md` — and its two unit types, shield down and shield up.

use crate::defs::units::{
    AttackAttrs, AttackType, Between, BetweenSpeed, FormAllows, FullyConnectedSubtype, MidSwitch, ModeToggleDef,
    MovementAttrs, TargetDomain, TargetType, ToggleCommand, UnitBase, UnitDef,
};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::defs::{ArmorUpgrade, ResearchLine, Tech, WeaponUpgrade};
use crate::math::PI;
use crate::player::Faction;
use crate::units::{per_sec, secs};

/// The Peacekeeper's toggle time, ticks, as its Riot Shield gives it (`ModeToggleDef::ticks`): its name for
/// the tests that count the frames of a toggle.
pub const RIOT_SHIELD_TOGGLE_TICKS: u32 = PEACEKEEPER_RIOT_SHIELD.ticks;

/// `factions/gdo/units/peacekeeper.md > Riot Shield`: the Peacekeeper's, on both of its types.
const PEACEKEEPER_RIOT_SHIELD: ModeToggleDef = ModeToggleDef {
    forms: [ObjectKind::Peacekeeper, ObjectKind::PeacekeeperShielded],
    // A placeholder.
    ticks: secs(0.375),
    mid_switch: MidSwitch::Reverse,
    command: ToggleCommand::PerForm,
    // `factions/gdo/units/peacekeeper.md > During the toggle`
    between: Between {
        speed: BetweenSpeed::Of(ObjectKind::PeacekeeperShielded),
        damage_factor: 1.0,
        engages: false,
    },
    at: [
        FormAllows::PLAIN,
        // `factions/gdo/units/peacekeeper.md > Riot Shield`
        FormAllows {
            damage_factor: 0.5,
            attacks: false,
        },
    ],
    keeps_reloads: false,
    // `factions/gdo/units/peacekeeper.md > Riot Shield`: its Tech gate.
    gate: Some(Tech::ShieldTraining),
};

/// `factions/gdo/units/peacekeeper.md`, shield down.
pub(crate) const PEACEKEEPER: ObjectDef = PEACEKEEPER_DEF;

/// `factions/gdo/units/peacekeeper.md > Riot Shield > Two unit types`: the Peacekeeper (Shielded), the Peacekeeper
/// with its shield up or on its way up, like the Sabre and Rifle Legionnaire. Its MaxSpeed is halved; that it can't
/// attack is the shield's (`crate::toggle::allows_attack`), so its weapon is the Peacekeeper's, whose reload goes
/// on through a toggle (`Sim::change_kind`), as do its cost and its Unit Control. The Barracks produces the unshielded
/// type only.
pub(crate) const PEACEKEEPER_SHIELDED: ObjectDef = ObjectDef {
    kind: ObjectKind::PeacekeeperShielded,
    name: "Peacekeeper (Shielded)",
    unit: Some(UnitDef {
        movement: MovementAttrs::TurnRate {
            turn_rate: per_sec(16.0 * PI),
            acceleration: None,
            deceleration: None,
            max_speed: per_sec(32.0),
        },
        ..PEACEKEEPER_UNIT
    }),
    ..PEACEKEEPER_DEF
};

/// `factions/gdo/units/peacekeeper.md`: what both of its types are.
const PEACEKEEPER_DEF: ObjectDef = ObjectDef {
    kind: ObjectKind::Peacekeeper,
    name: "Peacekeeper",
    faction: Some(Faction::Gdo),
    category: Category::Unit,
    footprint: Footprint::Silhouette { w: 24.0, h: 24.0 },
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 5.0,
    max_hp: Some(50.0),
    armor: Armor { point: 1.0, full: 1.0 },
    armor_upgrade: Some(ArmorUpgrade {
        line: ResearchLine::FieldArmor,
        per_level: Armor { point: 1.0, full: 1.0 },
    }),
    needs_flat_ground: false,
    unit: Some(PEACEKEEPER_UNIT),
    ..ObjectDef::NONE
};

/// `factions/gdo/units/peacekeeper.md`: its unit attributes, the Shielded type's but for its MaxSpeed.
const PEACEKEEPER_UNIT: UnitDef = UnitDef {
    base: UnitBase::LightInfantry,
    // UnitBaseAttributes[LightInfantry]
    movement: MovementAttrs::TurnRate {
        turn_rate: per_sec(16.0 * PI),
        acceleration: None,
        deceleration: None,
        max_speed: per_sec(64.0),
    },
    rugged_terrain_defense_bonus: Some(0.5),
    turret: None,
    attack: Some(AttackAttrs {
        // FullyConnected; its Range of 4 grid units makes it the Ranged subtype (`systems/combat.md >
        // FullyConnected > Melee` is adjacent contact).
        attack_type: AttackType::FullyConnected(FullyConnectedSubtype::Ranged),
        target_domain: TargetDomain::Ground,
        target_type: TargetType::SingleTarget,
        damage: 10.0,
        range: 4.0,
        aim_ticks: secs(0.125),
        firing_ticks: secs(0.0625),
        cooldown_ticks: secs(0.125),
        reload_ticks: secs(0.75),
        // `factions/gdo/structures/arsenal.md > Research`: Barrel Weapons.
        upgrade: Some(WeaponUpgrade {
            line: ResearchLine::BarrelWeapons,
            per_level: 1e+00,
        }),
        ..AttackAttrs::BASE
    }),
    unit_control_cost: Some(1),
    mode_toggle: Some(PEACEKEEPER_RIOT_SHIELD),
    ..UnitDef::NONE
};

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;

    /// `factions/gdo/units/peacekeeper.md`: the M1 unit.
    #[test]
    fn the_peacekeeper_follows_the_design() {
        let peacekeeper = ObjectKind::Peacekeeper.def();
        assert_eq!(peacekeeper.silhouette(), Some(Vec2::new(24.0, 24.0)));
        assert_eq!(peacekeeper.max_hp, Some(50.0));
        let one = Armor { point: 1.0, full: 1.0 };
        assert_eq!(peacekeeper.armor, one, "PointArmor - 1, FullArmor - 1");
        assert_eq!(peacekeeper.faction, Some(Faction::Gdo));
        let pk = peacekeeper.unit.as_ref().unwrap();
        assert_eq!(pk.base, UnitBase::LightInfantry);
        let MovementAttrs::TurnRate {
            turn_rate,
            acceleration,
            deceleration,
            ..
        } = pk.movement
        else {
            panic!("{:?} is not TurnRateMovement", pk.base);
        };
        assert_eq!(turn_rate, PI);
        assert_eq!((acceleration, deceleration), (None, None), "infinite");
        assert_eq!(pk.movement.max_speed(), 4.0);
        let attack = pk.attack.unwrap();
        assert_eq!((attack.damage, attack.range, attack.reload_ticks), (10.0, 4.0, 12));
        let shield = pk.mode_toggle.unwrap();
        assert_eq!(shield.at[1].damage_factor, 0.5);
        assert!(shield.ticks < 8, "under half a second (8 ticks)");
        assert_eq!(pk.unit_control_cost, Some(1));
    }

    /// `factions/gdo/units/peacekeeper.md > Riot Shield > Two unit types`: the Peacekeeper (Shielded) is the
    /// Peacekeeper but for its name and what the shield changes: its MaxSpeed is halved. Its weapon is the same, which
    /// its shield keeps it from using (`toggle::allows_attack`); its Unit Control is the same, and so is its
    /// shield, which names both types. The Barracks produces the Peacekeeper only.
    #[test]
    fn the_shielded_peacekeeper_is_the_peacekeeper_at_half_speed() {
        use ObjectKind as K;
        let (peacekeeper, shielded) = (K::Peacekeeper.def(), K::PeacekeeperShielded.def());
        assert_eq!(
            (shielded.kind, shielded.name),
            (K::PeacekeeperShielded, "Peacekeeper (Shielded)")
        );
        let (pk, sh) = (peacekeeper.unit.as_ref().unwrap(), shielded.unit.as_ref().unwrap());
        assert_eq!((pk.movement.max_speed(), sh.movement.max_speed()), (4.0, 2.0));
        let unit = UnitDef {
            movement: pk.movement,
            ..sh.clone()
        };
        assert_eq!(&unit, pk, "the same unit but for its MaxSpeed");
        let object = ObjectDef {
            kind: K::Peacekeeper,
            name: peacekeeper.name,
            unit: Some(unit),
            ..shielded.clone()
        };
        // `ObjectDef` has no `PartialEq`: its fields, all of them, as `Debug` shows them.
        assert_eq!(
            format!("{object:?}"),
            format!("{peacekeeper:?}"),
            "the same object but for its kind and name"
        );
        let shield = sh.mode_toggle.unwrap();
        assert_eq!(
            (shield.forms[0], shield.forms[1]),
            (K::Peacekeeper, K::PeacekeeperShielded)
        );
        // `factions/gdo/units/peacekeeper.md > Riot Shield`: its Tech gate, on both types.
        assert_eq!(shield.gate, Some(Tech::ShieldTraining));
        assert_eq!(pk.mode_toggle.unwrap().gate, Some(Tech::ShieldTraining));
        let barracks = K::Barracks.def().structure.as_ref().unwrap().production.unwrap();
        let trained: Vec<ObjectKind> = barracks.recipes.iter().map(|recipe| recipe.kind).collect();
        assert!(trained.contains(&K::Peacekeeper) && !trained.contains(&K::PeacekeeperShielded));
    }
}
