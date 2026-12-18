//! The Laser Turret — `factions/syndicate/structures/laser_turret.md`: a structure that attacks, always a pop-up
//! (`crate::popup`), which only a Tunnel builds, from the ExpandMenu's tenth slot (`StructureDef::expansion`). It is
//! hidden, and only active inside its Tunnel's area: there is no upright form.

use crate::defs::structures::{ExpansionDef, PopUpDef, StructureDef, SymmetryType};
use crate::defs::units::{AttackAttrs, AttackType, FullyConnectedSubtype, TargetDomain, TargetType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::defs::{ResearchLine, WeaponUpgrade};
use crate::player::Faction;
use crate::units::secs;

/// `factions/syndicate/structures/laser_turret.md`: a pop-up (`> Pop-up turret`, `> Pop-up rules`). It has no commands:
/// it picks its own targets (`combat::structures`).
pub(crate) const LASER_TURRET: ObjectDef = ObjectDef {
    kind: ObjectKind::LaserTurret,
    name: "Laser Turret",
    faction: Some(Faction::Syndicate),
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 1, h: 1 },
    selectable: true,
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    // Not listed: `core/entities.md > Object Type > Groupable` makes only casters and the workers used up by a build
    // Ungroupable.
    groupable: true,
    sight_range: 6.0,
    max_hp: Some(300.0),
    // `factions/syndicate/structures/README.md`'s n = 1 for a 1x1 structure. The underground armour is the pop-up's
    // (`LASER_TURRET_POPUP`).
    armor: Armor { point: 1.0, full: 1.0 },
    // `> Pop-up turret`: it needs ground that is Buildable, flat and Drillable, to be able to rise: a surface
    // structure's flat ground (`core/map.md > Elevation > Structures only on flat terrain`), and an expansion's
    // Drillable (`placement::check`).
    needs_flat_ground: true,
    structure: Some(StructureDef {
        // Not given: AAAA, since none of its sides has a function.
        symmetry: SymmetryType::AAAA,
        build_radius_extension: 0,
        power: 0,
        production: None,
        // Raised, a surface structure that blocks movement like any building on its footprint (`> Pop-up rules`). No
        // underground structure by its type: it is underground while lowered, by its state (`crate::popup`).
        underground: false,
        // No worker builds it.
        site: None,
        expansion: Some(LASER_TURRET_EXPANSION),
        requires: &[ObjectKind::OpticsLab],
        attack: Some(LASER_TURRET_ATTACK),
        popup: Some(LASER_TURRET_POPUP),
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

/// `factions/syndicate/structures/laser_turret.md`'s placeholder AttackAttributes.
pub(crate) const LASER_TURRET_ATTACK: AttackAttrs = AttackAttrs {
    // FullyConnected; its Range of 5 grid units makes it the Ranged subtype (`systems/combat.md > FullyConnected >
    // Melee` is adjacent contact).
    attack_type: AttackType::FullyConnected(FullyConnectedSubtype::Ranged),
    target_domain: TargetDomain::Universal,
    target_type: TargetType::SingleTarget,
    damage: 24.0,
    range: 5.0,
    aim_ticks: secs(0.25),
    firing_ticks: secs(0.0625),
    cooldown_ticks: secs(0.1875),
    reload_ticks: secs(1.0),
    // `factions/syndicate/structures/optics_lab.md > Research > Laser Weapons`.
    upgrade: Some(WeaponUpgrade {
        line: ResearchLine::LaserWeapons,
        per_level: 2.0,
    }),
    ..AttackAttrs::BASE
};

/// The Laser Turret's construction by a Tunnel (`StructureDef::expansion`;
/// `factions/syndicate/structures/laser_turret.md > Construction`). It takes the Tunnel's one operation slot.
pub(crate) const LASER_TURRET_EXPANSION: ExpansionDef = ExpansionDef {
    // `> Pop-up turret`: from Tier 1 (no Tier Requirement), which a reclaiming Tunnel meets too (`> When its Tunnel is
    // lost`).
    tier: 1,
    cost: 100,
    frames: secs(20.0),
    // `factions/syndicate/tunnel_menus.md > Expansions under construction`.
    start_hp: 0.1,
};

/// The Laser Turret's pop-up form (`StructureDef::popup`; `factions/syndicate/structures/laser_turret.md`'s
/// placeholder stats): it rises already facing its target, retracts after a time with no target, and has the
/// expansions' underground armour on its one square.
pub(crate) const LASER_TURRET_POPUP: PopUpDef = PopUpDef {
    rise_frames: secs(0.5),
    idle_frames: secs(2.0),
    retract_frames: secs(0.5),
    lowered_armor: Armor { point: 6.0, full: 6.0 },
};

#[cfg(test)]
mod tests {
    use super::*;

    /// The placeholder stats: a 1x1 structure of 300 HP on flat ground that sees 6 grid units, at the building armour
    /// rule's 1 / 1 raised, requiring an Optics Lab; its red laser hits ground and air for 24 at 5 grid units, one shot
    /// in 24 frames. A Tunnel builds it in 320 frames for 100 Space Crystals, from 10% of its HP, at any tier, and no
    /// worker does. It rises in 8 frames, retracts after 32 with no target, in 8, and has 6 / 6 underground. Not given,
    /// so placeholders: Groupable, SymmetryType AAAA.
    #[test]
    fn the_laser_turret_follows_the_design() {
        let def = ObjectKind::LaserTurret.def();
        let structure = def.structure.as_ref().unwrap();
        assert_eq!(
            (def.name, def.category, def.faction, def.tile_size(), structure.symmetry),
            (
                "Laser Turret",
                Category::Structure,
                Some(Faction::Syndicate),
                Some((1, 1)),
                SymmetryType::AAAA
            )
        );
        let armor = Armor { point: 1.0, full: 1.0 };
        assert_eq!(
            (def.max_hp, def.max_shields, def.armor, def.sight_range),
            (Some(300.0), None, armor, 6.0)
        );
        assert_eq!(
            (def.selectable, def.destructible, def.groupable, def.needs_flat_ground),
            (true, true, true, true)
        );
        assert_eq!(
            (structure.underground, structure.production, structure.requires),
            (false, None, &[ObjectKind::OpticsLab][..])
        );
        let by_a_tunnel = ExpansionDef {
            tier: 1,
            cost: 100,
            frames: 640,
            start_hp: 0.1,
        };
        assert_eq!(structure.expansion, Some(by_a_tunnel));
        let popup = PopUpDef {
            rise_frames: 16,
            idle_frames: 64,
            retract_frames: 16,
            lowered_armor: Armor { point: 6.0, full: 6.0 },
        };
        assert_eq!(structure.popup, Some(popup));
        let attack = structure.attack.unwrap();
        assert_eq!(
            (attack.attack_type, attack.target_domain, attack.target_type),
            (
                AttackType::FullyConnected(FullyConnectedSubtype::Ranged),
                TargetDomain::Universal,
                TargetType::SingleTarget
            )
        );
        assert_eq!(
            (attack.damage, attack.range, attack.min_range, attack.projectile_speed),
            (24.0, 5.0, 0.0, None)
        );
        let cycle = [
            attack.aim_ticks,
            attack.firing_ticks,
            attack.cooldown_ticks,
            attack.reload_ticks,
        ];
        assert_eq!(cycle, [8, 2, 6, 32]);
        assert_eq!(cycle.iter().sum::<u32>(), 48, "one shot per 24 frames");
        // 24 damage in 24 frames at 16 frames a second, against no armour.
        let per_second = attack.damage * crate::units::TICKS_PER_SECOND as f32 / 24.0;
        assert_eq!(per_second, 32.0, "16 damage per second");
        assert_eq!(structure.site, None, "only Tunnels build it");
        let agent = ObjectKind::Agent.def().unit.as_ref().unwrap();
        assert!(
            !agent.builds.contains(&ObjectKind::LaserTurret),
            "Agents no longer build it"
        );
    }
}
