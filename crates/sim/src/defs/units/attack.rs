//! A unit type's attack (`systems/combat.md > AttackAttributes`, [`AttackAttrs`]), read by the attack sequence
//! (`crate::combat`), and its Target Lock (`factions/gdo/units/rocketman.md > Target Lock`, [`TargetLockDef`]). A
//! structure that attacks has the same attributes (`StructureDef::attack`); `super` re-exports every item.

use serde::{Deserialize, Serialize};

use crate::defs::ResearchLine;
use crate::units::{SU_PER_GU, secs};

/// `systems/combat.md > AttackType`.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AttackType {
    /// `systems/combat.md > FullyConnected`, with its subtype.
    FullyConnected(FullyConnectedSubtype),
    /// `systems/combat.md > HeadDisjointed`.
    HeadDisjointed,
    /// `systems/combat.md > TailDisjointed`.
    TailDisjointed,
    /// `systems/combat.md > DoublyDisjointed`.
    DoublyDisjointed,
}

/// `systems/combat.md > FullyConnected > Subtype`.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FullyConnectedSubtype {
    Ranged,
    /// `systems/combat.md > Melee`: a fixed short range (adjacent contact): its Range is always [`MELEE_CONTACT_GU`],
    /// and the ElevationModifier never adds to it (`combat::max_range`).
    Melee,
}

/// The Range of every melee attack, grid units: `systems/combat.md > FullyConnected > Melee` and `systems/combat.md >
/// Range Measurement`, as the Sabre Legionnaire's melee range. **Placeholder**: a gap of 8 space units, the one that
/// counts as Proximity (`tuning::orders::Orders::proximity_su`). Exactly 0 would be fragile: two boxes the movement
/// step brings together may end a rounding error apart. A test keeps every melee attack at this Range, with no MinRange
/// (`defs_are_consistent`).
pub const MELEE_CONTACT_GU: f32 = 8.0 / SU_PER_GU;

/// `systems/combat.md > AttackAttributes > TargetDomain`.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TargetDomain {
    Ground,
    Air,
    Universal,
}

/// `systems/combat.md > AttackAttributes > TargetType`.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum TargetType {
    SingleTarget,
    /// With its `AoERadius`, grid units, and the domain its blast hits ([`BlastDomain`]).
    AoE {
        radius: f32,
        blast: BlastDomain,
    },
}

/// Which objects an area attack's blast hits, by their domain (`systems/combat.md > AoEDamage`; `combat::area`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlastDomain {
    /// The attack's TargetDomain (`systems/combat.md > AoEDamage`). Every area attack's but the Rocketman's.
    Attack,
    /// Fixed as it is fired (`factions/gdo/units/rocketman.md > AttackAttributes (normal attack)`). The Rocketman's
    /// rule, not AoEDamage's.
    Target,
}

/// `systems/combat.md > AttackAttributes`, read by the attack sequence (`combat`).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AttackAttrs {
    pub attack_type: AttackType,
    pub target_domain: TargetDomain,
    pub target_type: TargetType,
    pub damage: f32,
    /// Grid units.
    pub range: f32,
    /// Grid units.
    pub min_range: f32,
    /// Space units per tick; only for `HeadDisjointed` and `DoublyDisjointed`.
    pub projectile_speed: Option<f32>,
    /// `systems/combat.md > AttackPhase`: the phases' durations, ticks.
    pub aim_ticks: u32,
    pub firing_ticks: u32,
    pub cooldown_ticks: u32,
    pub reload_ticks: u32,
    /// An attack whose hits spend from its object's energy pool, in surges (`crate::surge`;
    /// `factions/syndicate/units/laser_battery.md > Attack: constant beam with surges`): each hit deals what the charge
    /// it uses comes to, each surge one attack of the normal cycle, and its unit has Amplify. `None` for every other
    /// attack, whose hits deal its Damage.
    #[serde(default)]
    pub surge: Option<SurgeDef>,
    /// A DoublyDisjointed projectile's fixed fall, ticks: it lands this long after its release whatever the distance,
    /// in place of a flight at a ProjectileSpeed (`crate::combat::flight_ticks`), so its attack has no
    /// `projectile_speed`. The Specter's bomb (`factions/syndicate/units/specter.md > Placeholder stats`) and the Hand
    /// of Heaven's missile (`systems/combat.md > ProjectileSpeed`). `None` for every other attack.
    pub fall_ticks: Option<u32>,
    /// HitCount (`systems/mechanics/multi_hit_attacks.md`): the deliveries of one cycle's Firing, the last at its end
    /// (`crate::combat`'s phases). 1 for a single-hit attack.
    pub hit_count: u8,
    /// HitInterval (`systems/mechanics/multi_hit_attacks.md`): ticks between two deliveries of one Firing. 0 for a
    /// single-hit attack, which has none.
    pub hit_interval: u8,
    /// Damage by distance (`systems/mechanics/damage_by_distance.md`): its hit deals less the farther its target,
    /// down to the falloff's MinDamage at its base Range, and its Damage is its MaxDamage (`crate::combat`'s
    /// `falloff_damage`). For a single-target hit delivered at once (FullyConnected, TailDisjointed), whose gap
    /// `Ruleset::check` asks for. `None` for every other attack, whose hits deal its Damage at any distance.
    pub falloff: Option<Falloff>,
    /// A damage ramp (`systems/mechanics/damage_ramp.md`): its Damage is its first hit's on a target, and each further
    /// hit on that target deals one step more, up to the ramp's cap if it has one (`crate::combat`'s `ramp`). For a
    /// single-target hit delivered at once, as a falloff, which `Ruleset::check` asks for. `None` for every other
    /// attack.
    pub ramp: Option<RampDef>,
    /// The research line whose levels raise its Damage (`core/tech_and_research.md > Research > Shared Rules`;
    /// `factions/gdo/structures/arsenal.md > Research`), applied where its weapons are read (`crate::combat::weapons`).
    /// `None` for an attack that follows no line.
    pub upgrade: Option<WeaponUpgrade>,
}

impl AttackAttrs {
    /// The values an attack has unless its literal says otherwise: every literal ends with `..AttackAttrs::BASE`
    /// and lists the fields it sets. A field most attacks share has its usual value here (no MinRange, projectile
    /// speed, surges or fixed fall; a single hit). The fields every attack sets for itself (its type, domains,
    /// Damage, Range and phase ticks) have neutral values, and each literal keeps them so a def reads as its design.
    /// A new field goes at the end of the struct, with its usual value here.
    pub const BASE: AttackAttrs = AttackAttrs {
        attack_type: AttackType::FullyConnected(FullyConnectedSubtype::Ranged),
        target_domain: TargetDomain::Ground,
        target_type: TargetType::SingleTarget,
        damage: 0.0,
        range: 0.0,
        min_range: 0.0,
        projectile_speed: None,
        aim_ticks: secs(0.0),
        firing_ticks: secs(0.0),
        cooldown_ticks: secs(0.0),
        reload_ticks: secs(0.0),
        surge: None,
        fall_ticks: None,
        hit_count: 1,
        hit_interval: secs(0.0) as u8,
        falloff: None,
        ramp: None,
        upgrade: None,
    };
}

/// An attack's damage by distance ([`AttackAttrs::falloff`], `systems/mechanics/damage_by_distance.md`).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Falloff {
    /// MinDamage: a hit's damage at a gap of the attack's base Range, and beyond it.
    pub min_damage: f32,
}

/// The research line an attack follows ([`AttackAttrs::upgrade`]): each completed level of `line` adds `per_level` to
/// its Damage (`factions/gdo/structures/arsenal.md > Research`), its MinDamage too for damage by distance, and its total
/// over the circle for an area attack (`systems/combat.md > AoEDamage`).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WeaponUpgrade {
    pub line: ResearchLine,
    /// Damage per completed level; never negative (`Ruleset::check`).
    pub per_level: f32,
}

/// An attack's damage ramp ([`AttackAttrs::ramp`], `systems/mechanics/damage_ramp.md > Rules`), counted in hits from
/// the attack's Damage, its starting damage.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RampDef {
    /// The step per hit: what each hit after the first on a target adds to the one before it.
    pub step: f32,
    /// The cap: the most a hit deals, `None` for a ramp without one.
    pub cap: Option<f32>,
}

/// The surges of an attack ([`AttackAttrs::surge`], `crate::surge`; `factions/syndicate/units/laser_battery.md >
/// Battery`, `factions/syndicate/units/laser_battery.md > Attack: constant beam with surges`).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SurgeDef {
    /// Points of energy a normal surge uses if the pool holds them, else whatever is left.
    pub draw: f32,
    /// A surge's damage is `constant × used^(2/3)`, `used` in points (`crate::surge::damage`).
    pub constant: f32,
}

/// `factions/gdo/units/rocketman.md > Target Lock (targeted ability)`: the numbers of a unit's Target Lock
/// ([`UnitDef::target_lock`]). Its locked missiles are its weapon's, homing (`combat::target_lock`).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TargetLockDef {
    /// LockOnDuration, ticks.
    pub lock_on_ticks: u32,
    /// LockRange, grid units, measured as a Range is (`systems/combat.md > Range Measurement`).
    pub lock_range: f32,
}
