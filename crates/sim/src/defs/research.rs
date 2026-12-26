//! Research for every faction (`core/tech_and_research.md > Research`): the technologies ([`Tech`]), the level lines
//! some of them form ([`ResearchLine`]) and each one's numbers ([`TechDef`]), data only. Every faction's technologies
//! are one list and one table (`Ruleset::techs`); each faction's numbers are in its own module
//! (`defs/cults/research.rs`). A structure type offers some (`StructureDef::research`), a player holds the completed
//! ones (`Player::techs`), and what they change follows them where it is read (`augmentation::Levels::of`).

use serde::{Deserialize, Serialize};

use crate::augmentation::Augmentation;
use crate::defs::colonists::research as colonists;
use crate::defs::cults::research as cults;
use crate::defs::gdo::campus_research as campus;
use crate::defs::gdo::labs_research as labs;
use crate::defs::gdo::mechanics_research as mechanics;
use crate::defs::gdo::research as gdo;
use crate::defs::syndicate::research as syndicate;
use crate::defs::{AreaAbility, Armor, ObjectKind};
use crate::economy::RATIO_ONE;
use crate::hash::{StateHash, StateHasher};

/// A technology (`core/tech_and_research.md > Research`). Its numbers are its [`TechDef`] ([`Tech::def`]). In files by
/// its name, hashed by its place in the list, so the list is append-only: a new technology goes at its end, and none
/// moves or leaves (`saved_names_and_hashes_stay`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Tech {
    EnhancedConstitutionL1,
    EnhancedConstitutionL2,
    ImprovedMetabolismL1,
    ImprovedMetabolismL2,
    MissileWeaponsL1,
    MissileWeaponsL2,
    MissileWeaponsL3,
    BarrelWeaponsL1,
    BarrelWeaponsL2,
    BarrelWeaponsL3,
    FieldArmorL1,
    FieldArmorL2,
    FieldArmorL3,
    ShieldTraining,
    MechanicalExpertise,
    ImprovedCommunications,
    VehiclePlatingL1,
    VehiclePlatingL2,
    VehiclePlatingL3,
    ReinforcedStructuresL1,
    ReinforcedStructuresL2,
    ReinforcedStructuresL3,
    ReinforcedBarrels,
    AdvancedMinelaying,
    ReinforcedAirframesL1,
    ReinforcedAirframesL2,
    ReinforcedAirframesL3,
    AutomatedRearming,
    ExpandedCargoBay,
    LaserWeaponsL1,
    LaserWeaponsL2,
    LaserWeaponsL3,
    Refract,
    HighDensityBatteries,
    PrecisionCollimators,
    ExplosiveWeaponsL1,
    ExplosiveWeaponsL2,
    ExplosiveWeaponsL3,
    PressurizedTanks,
    ConcussiveCharges,
    CombatSuitsL1,
    CombatSuitsL2,
    CombatSuitsL3,
    ArmoredChassisL1,
    ArmoredChassisL2,
    ArmoredChassisL3,
    HardenedFuselagesL1,
    HardenedFuselagesL2,
    HardenedFuselagesL3,
    Premonition,
    Urgency,
    ReserveBoosters,
    WideFieldOptics,
    GunTuningL1,
    GunTuningL2,
    GunTuningL3,
    LongBarrels,
    WeldedArmorL1,
    WeldedArmorL2,
    WeldedArmorL3,
    AircraftPlatingL1,
    AircraftPlatingL2,
    AircraftPlatingL3,
    EnhancedConstitutionL3,
    ImprovedMetabolismL3,
    SecondChance,
    ReliableFrames,
    ShieldGeneratorsL1,
    ShieldGeneratorsL2,
    ShieldGeneratorsL3,
    EnergyWeaponsL1,
    EnergyWeaponsL2,
    EnergyWeaponsL3,
    AntimatterGeneratorsL1,
    AntimatterGeneratorsL2,
    AntimatterGeneratorsL3,
    AdaptiveSuitsL1,
    AdaptiveSuitsL2,
    AdaptiveSuitsL3,
    AdaptivePlatingL1,
    AdaptivePlatingL2,
    AdaptivePlatingL3,
    AdaptiveSpaceframesL1,
    AdaptiveSpaceframesL2,
    AdaptiveSpaceframesL3,
    PlasmaDrills,
    CompactStorage,
    FieldCatalysts,
    ChargeAccelerators,
    HangarFabricators,
    LowLatencyControl,
    PsionicResonance,
    Preservation,
    PowerCells,
    StasisShield,
    WidebandSensors,
    Fervor,
    Empowerment,
    LastResort,
    BlightPayload,
}

impl Tech {
    /// Every technology, in declaration order.
    pub const ALL: [Tech; 100] = [
        Tech::EnhancedConstitutionL1,
        Tech::EnhancedConstitutionL2,
        Tech::ImprovedMetabolismL1,
        Tech::ImprovedMetabolismL2,
        Tech::MissileWeaponsL1,
        Tech::MissileWeaponsL2,
        Tech::MissileWeaponsL3,
        Tech::BarrelWeaponsL1,
        Tech::BarrelWeaponsL2,
        Tech::BarrelWeaponsL3,
        Tech::FieldArmorL1,
        Tech::FieldArmorL2,
        Tech::FieldArmorL3,
        Tech::ShieldTraining,
        Tech::MechanicalExpertise,
        Tech::ImprovedCommunications,
        Tech::VehiclePlatingL1,
        Tech::VehiclePlatingL2,
        Tech::VehiclePlatingL3,
        Tech::ReinforcedStructuresL1,
        Tech::ReinforcedStructuresL2,
        Tech::ReinforcedStructuresL3,
        Tech::ReinforcedBarrels,
        Tech::AdvancedMinelaying,
        Tech::ReinforcedAirframesL1,
        Tech::ReinforcedAirframesL2,
        Tech::ReinforcedAirframesL3,
        Tech::AutomatedRearming,
        Tech::ExpandedCargoBay,
        Tech::LaserWeaponsL1,
        Tech::LaserWeaponsL2,
        Tech::LaserWeaponsL3,
        Tech::Refract,
        Tech::HighDensityBatteries,
        Tech::PrecisionCollimators,
        Tech::ExplosiveWeaponsL1,
        Tech::ExplosiveWeaponsL2,
        Tech::ExplosiveWeaponsL3,
        Tech::PressurizedTanks,
        Tech::ConcussiveCharges,
        Tech::CombatSuitsL1,
        Tech::CombatSuitsL2,
        Tech::CombatSuitsL3,
        Tech::ArmoredChassisL1,
        Tech::ArmoredChassisL2,
        Tech::ArmoredChassisL3,
        Tech::HardenedFuselagesL1,
        Tech::HardenedFuselagesL2,
        Tech::HardenedFuselagesL3,
        Tech::Premonition,
        Tech::Urgency,
        Tech::ReserveBoosters,
        Tech::WideFieldOptics,
        Tech::GunTuningL1,
        Tech::GunTuningL2,
        Tech::GunTuningL3,
        Tech::LongBarrels,
        Tech::WeldedArmorL1,
        Tech::WeldedArmorL2,
        Tech::WeldedArmorL3,
        Tech::AircraftPlatingL1,
        Tech::AircraftPlatingL2,
        Tech::AircraftPlatingL3,
        Tech::EnhancedConstitutionL3,
        Tech::ImprovedMetabolismL3,
        Tech::SecondChance,
        Tech::ReliableFrames,
        Tech::ShieldGeneratorsL1,
        Tech::ShieldGeneratorsL2,
        Tech::ShieldGeneratorsL3,
        Tech::EnergyWeaponsL1,
        Tech::EnergyWeaponsL2,
        Tech::EnergyWeaponsL3,
        Tech::AntimatterGeneratorsL1,
        Tech::AntimatterGeneratorsL2,
        Tech::AntimatterGeneratorsL3,
        Tech::AdaptiveSuitsL1,
        Tech::AdaptiveSuitsL2,
        Tech::AdaptiveSuitsL3,
        Tech::AdaptivePlatingL1,
        Tech::AdaptivePlatingL2,
        Tech::AdaptivePlatingL3,
        Tech::AdaptiveSpaceframesL1,
        Tech::AdaptiveSpaceframesL2,
        Tech::AdaptiveSpaceframesL3,
        Tech::PlasmaDrills,
        Tech::CompactStorage,
        Tech::FieldCatalysts,
        Tech::ChargeAccelerators,
        Tech::HangarFabricators,
        Tech::LowLatencyControl,
        Tech::PsionicResonance,
        Tech::Preservation,
        Tech::PowerCells,
        Tech::StasisShield,
        Tech::WidebandSensors,
        Tech::Fervor,
        Tech::Empowerment,
        Tech::LastResort,
        Tech::BlightPayload,
    ];

    /// Its numbers, in the current rules (`crate::ruleset::rules`).
    #[inline]
    pub fn def(self) -> &'static TechDef {
        &crate::ruleset::rules().techs[self]
    }

    /// The technologies of its line, its first level first, or itself alone for a one-off technology: those a
    /// research key steps through (`factions/cults/structures/temple.md > Placeholder stats`).
    pub fn line_techs(self) -> &'static [Tech] {
        match self.def().line {
            Some(line) => line.techs(),
            None => std::slice::from_ref(&EVERY[self as usize]),
        }
    }
}

/// [`Tech::ALL`] in a static, which a one-off's [`Tech::line_techs`] borrows from.
static EVERY: [Tech; Tech::ALL.len()] = Tech::ALL;

impl crate::ruleset::Key for Tech {
    const ALL: &'static [Tech] = &Tech::ALL;

    #[inline]
    fn index(self) -> usize {
        self as usize
    }
}

/// Every technology's numbers, by technology (`Ruleset::techs`).
pub type Techs = crate::ruleset::Table<Tech, TechDef, 100>;

/// The built-in technologies' numbers, in [`Tech::ALL`]'s order, from each faction's module.
pub const TECHS: Techs = Techs::from_static(&[
    cults::ENHANCED_CONSTITUTION_L1,
    cults::ENHANCED_CONSTITUTION_L2,
    cults::IMPROVED_METABOLISM_L1,
    cults::IMPROVED_METABOLISM_L2,
    gdo::MISSILE_WEAPONS_L1,
    gdo::MISSILE_WEAPONS_L2,
    gdo::MISSILE_WEAPONS_L3,
    gdo::BARREL_WEAPONS_L1,
    gdo::BARREL_WEAPONS_L2,
    gdo::BARREL_WEAPONS_L3,
    gdo::FIELD_ARMOR_L1,
    gdo::FIELD_ARMOR_L2,
    gdo::FIELD_ARMOR_L3,
    campus::SHIELD_TRAINING,
    campus::MECHANICAL_EXPERTISE,
    campus::IMPROVED_COMMUNICATIONS,
    mechanics::VEHICLE_PLATING_L1,
    mechanics::VEHICLE_PLATING_L2,
    mechanics::VEHICLE_PLATING_L3,
    mechanics::REINFORCED_STRUCTURES_L1,
    mechanics::REINFORCED_STRUCTURES_L2,
    mechanics::REINFORCED_STRUCTURES_L3,
    mechanics::REINFORCED_BARRELS,
    mechanics::ADVANCED_MINELAYING,
    labs::REINFORCED_AIRFRAMES_L1,
    labs::REINFORCED_AIRFRAMES_L2,
    labs::REINFORCED_AIRFRAMES_L3,
    labs::AUTOMATED_REARMING,
    labs::EXPANDED_CARGO_BAY,
    syndicate::LASER_WEAPONS_L1,
    syndicate::LASER_WEAPONS_L2,
    syndicate::LASER_WEAPONS_L3,
    syndicate::REFRACT,
    syndicate::HIGH_DENSITY_BATTERIES,
    syndicate::PRECISION_COLLIMATORS,
    syndicate::EXPLOSIVE_WEAPONS_L1,
    syndicate::EXPLOSIVE_WEAPONS_L2,
    syndicate::EXPLOSIVE_WEAPONS_L3,
    syndicate::PRESSURIZED_TANKS,
    syndicate::CONCUSSIVE_CHARGES,
    syndicate::COMBAT_SUITS_L1,
    syndicate::COMBAT_SUITS_L2,
    syndicate::COMBAT_SUITS_L3,
    syndicate::ARMORED_CHASSIS_L1,
    syndicate::ARMORED_CHASSIS_L2,
    syndicate::ARMORED_CHASSIS_L3,
    syndicate::HARDENED_FUSELAGES_L1,
    syndicate::HARDENED_FUSELAGES_L2,
    syndicate::HARDENED_FUSELAGES_L3,
    syndicate::PREMONITION,
    syndicate::URGENCY,
    syndicate::RESERVE_BOOSTERS,
    syndicate::WIDE_FIELD_OPTICS,
    cults::GUN_TUNING_L1,
    cults::GUN_TUNING_L2,
    cults::GUN_TUNING_L3,
    cults::LONG_BARRELS,
    cults::WELDED_ARMOR_L1,
    cults::WELDED_ARMOR_L2,
    cults::WELDED_ARMOR_L3,
    cults::AIRCRAFT_PLATING_L1,
    cults::AIRCRAFT_PLATING_L2,
    cults::AIRCRAFT_PLATING_L3,
    cults::ENHANCED_CONSTITUTION_L3,
    cults::IMPROVED_METABOLISM_L3,
    cults::SECOND_CHANCE,
    cults::RELIABLE_FRAMES,
    colonists::SHIELD_GENERATORS_L1,
    colonists::SHIELD_GENERATORS_L2,
    colonists::SHIELD_GENERATORS_L3,
    colonists::ENERGY_WEAPONS_L1,
    colonists::ENERGY_WEAPONS_L2,
    colonists::ENERGY_WEAPONS_L3,
    colonists::ANTIMATTER_GENERATORS_L1,
    colonists::ANTIMATTER_GENERATORS_L2,
    colonists::ANTIMATTER_GENERATORS_L3,
    colonists::ADAPTIVE_SUITS_L1,
    colonists::ADAPTIVE_SUITS_L2,
    colonists::ADAPTIVE_SUITS_L3,
    colonists::ADAPTIVE_PLATING_L1,
    colonists::ADAPTIVE_PLATING_L2,
    colonists::ADAPTIVE_PLATING_L3,
    colonists::ADAPTIVE_SPACEFRAMES_L1,
    colonists::ADAPTIVE_SPACEFRAMES_L2,
    colonists::ADAPTIVE_SPACEFRAMES_L3,
    colonists::PLASMA_DRILLS,
    colonists::COMPACT_STORAGE,
    colonists::FIELD_CATALYSTS,
    colonists::CHARGE_ACCELERATORS,
    colonists::HANGAR_FABRICATORS,
    colonists::LOW_LATENCY_CONTROL,
    colonists::PSIONIC_RESONANCE,
    colonists::PRESERVATION,
    colonists::POWER_CELLS,
    colonists::STASIS_SHIELD,
    colonists::WIDEBAND_SENSORS,
    cults::FERVOR,
    cults::EMPOWERMENT,
    cults::LAST_RESORT,
    cults::BLIGHT_PAYLOAD,
]);

impl StateHash for Tech {
    fn hash(&self, h: &mut StateHasher) {
        // Fieldless enum: the discriminant is the declaration index.
        (*self as u32).hash(h);
    }
}

/// A research line (`core/tech_and_research.md > Research > Shared Rules` 5): a chain of technologies, each a level
/// requiring the previous one. The Cults' two each raise an Augmentation's amounts
/// (`factions/cults/structures/temple.md > Research (first set)`; `factions/cults/augmentation.md > Augmentation
/// Effects`, a row of the table). The GDO's raise what follows them: the Arsenal's a weapon's damage or an infantry
/// unit's armour (`factions/gdo/structures/arsenal.md > Research`), Advanced Mechanics' a vehicle's or a building's
/// armour (`factions/gdo/structures/advanced_mechanics.md > Research`), the Propulsion Labs' an aircraft's armour
/// (`factions/gdo/structures/propulsion_labs.md > Reinforced Airframes`). The Gunworks' Gun Tuning raises the Cults'
/// guns' damage (`factions/cults/structures/gunworks.md > Gun Tuning`), the Grease Pit's Welded Armor and Aircraft
/// Plating their vehicles' and aircraft's armour (`factions/cults/structures/grease_pit.md > Research`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ResearchLine {
    EnhancedConstitution,
    ImprovedMetabolism,
    MissileWeapons,
    BarrelWeapons,
    FieldArmor,
    VehiclePlating,
    ReinforcedStructures,
    ReinforcedAirframes,
    LaserWeapons,
    ExplosiveWeapons,
    CombatSuits,
    ArmoredChassis,
    HardenedFuselages,
    GunTuning,
    WeldedArmor,
    AircraftPlating,
    ShieldGenerators,
    EnergyWeapons,
    AntimatterGenerators,
    AdaptiveSuits,
    AdaptivePlating,
    AdaptiveSpaceframes,
}

impl ResearchLine {
    /// Every line, in declaration order.
    pub const ALL: [ResearchLine; 22] = [
        ResearchLine::EnhancedConstitution,
        ResearchLine::ImprovedMetabolism,
        ResearchLine::MissileWeapons,
        ResearchLine::BarrelWeapons,
        ResearchLine::FieldArmor,
        ResearchLine::VehiclePlating,
        ResearchLine::ReinforcedStructures,
        ResearchLine::ReinforcedAirframes,
        ResearchLine::LaserWeapons,
        ResearchLine::ExplosiveWeapons,
        ResearchLine::CombatSuits,
        ResearchLine::ArmoredChassis,
        ResearchLine::HardenedFuselages,
        ResearchLine::GunTuning,
        ResearchLine::WeldedArmor,
        ResearchLine::AircraftPlating,
        ResearchLine::ShieldGenerators,
        ResearchLine::EnergyWeapons,
        ResearchLine::AntimatterGenerators,
        ResearchLine::AdaptiveSuits,
        ResearchLine::AdaptivePlating,
        ResearchLine::AdaptiveSpaceframes,
    ];

    /// Its technologies, Level 1 first: the one at index `i` is its level `i + 1` (`TechDef::level`, which
    /// `Ruleset::check` holds to this).
    pub fn techs(self) -> &'static [Tech] {
        match self {
            ResearchLine::EnhancedConstitution => &[
                Tech::EnhancedConstitutionL1,
                Tech::EnhancedConstitutionL2,
                Tech::EnhancedConstitutionL3,
            ],
            ResearchLine::ImprovedMetabolism => &[
                Tech::ImprovedMetabolismL1,
                Tech::ImprovedMetabolismL2,
                Tech::ImprovedMetabolismL3,
            ],
            ResearchLine::MissileWeapons => &[Tech::MissileWeaponsL1, Tech::MissileWeaponsL2, Tech::MissileWeaponsL3],
            ResearchLine::BarrelWeapons => &[Tech::BarrelWeaponsL1, Tech::BarrelWeaponsL2, Tech::BarrelWeaponsL3],
            ResearchLine::FieldArmor => &[Tech::FieldArmorL1, Tech::FieldArmorL2, Tech::FieldArmorL3],
            ResearchLine::VehiclePlating => &[Tech::VehiclePlatingL1, Tech::VehiclePlatingL2, Tech::VehiclePlatingL3],
            ResearchLine::ReinforcedStructures => &[
                Tech::ReinforcedStructuresL1,
                Tech::ReinforcedStructuresL2,
                Tech::ReinforcedStructuresL3,
            ],
            ResearchLine::ReinforcedAirframes => &[
                Tech::ReinforcedAirframesL1,
                Tech::ReinforcedAirframesL2,
                Tech::ReinforcedAirframesL3,
            ],
            ResearchLine::LaserWeapons => &[Tech::LaserWeaponsL1, Tech::LaserWeaponsL2, Tech::LaserWeaponsL3],
            ResearchLine::ExplosiveWeapons => &[
                Tech::ExplosiveWeaponsL1,
                Tech::ExplosiveWeaponsL2,
                Tech::ExplosiveWeaponsL3,
            ],
            ResearchLine::CombatSuits => &[Tech::CombatSuitsL1, Tech::CombatSuitsL2, Tech::CombatSuitsL3],
            ResearchLine::ArmoredChassis => &[Tech::ArmoredChassisL1, Tech::ArmoredChassisL2, Tech::ArmoredChassisL3],
            ResearchLine::HardenedFuselages => &[
                Tech::HardenedFuselagesL1,
                Tech::HardenedFuselagesL2,
                Tech::HardenedFuselagesL3,
            ],
            ResearchLine::GunTuning => &[Tech::GunTuningL1, Tech::GunTuningL2, Tech::GunTuningL3],
            ResearchLine::WeldedArmor => &[Tech::WeldedArmorL1, Tech::WeldedArmorL2, Tech::WeldedArmorL3],
            ResearchLine::AircraftPlating => &[
                Tech::AircraftPlatingL1,
                Tech::AircraftPlatingL2,
                Tech::AircraftPlatingL3,
            ],
            ResearchLine::ShieldGenerators => &[
                Tech::ShieldGeneratorsL1,
                Tech::ShieldGeneratorsL2,
                Tech::ShieldGeneratorsL3,
            ],
            ResearchLine::EnergyWeapons => &[Tech::EnergyWeaponsL1, Tech::EnergyWeaponsL2, Tech::EnergyWeaponsL3],
            ResearchLine::AntimatterGenerators => &[
                Tech::AntimatterGeneratorsL1,
                Tech::AntimatterGeneratorsL2,
                Tech::AntimatterGeneratorsL3,
            ],
            ResearchLine::AdaptiveSuits => &[Tech::AdaptiveSuitsL1, Tech::AdaptiveSuitsL2, Tech::AdaptiveSuitsL3],
            ResearchLine::AdaptivePlating => &[
                Tech::AdaptivePlatingL1,
                Tech::AdaptivePlatingL2,
                Tech::AdaptivePlatingL3,
            ],
            ResearchLine::AdaptiveSpaceframes => &[
                Tech::AdaptiveSpaceframesL1,
                Tech::AdaptiveSpaceframesL2,
                Tech::AdaptiveSpaceframesL3,
            ],
        }
    }

    /// Whether a unit with `augmentation` has the line's Augmentation: the units whose amounts a level of it changes
    /// (`factions/cults/augmentation.md > Research applies to everyone`).
    pub fn improves(self, augmentation: Augmentation) -> bool {
        match self {
            ResearchLine::EnhancedConstitution => augmentation.constitution,
            ResearchLine::ImprovedMetabolism => augmentation.metabolism,
            // The GDO's lines raise weapons and armour, not an Augmentation's amounts.
            ResearchLine::MissileWeapons
            | ResearchLine::BarrelWeapons
            | ResearchLine::FieldArmor
            | ResearchLine::VehiclePlating
            | ResearchLine::ReinforcedStructures
            | ResearchLine::ReinforcedAirframes => false,
            // Nor do the Syndicate's.
            ResearchLine::LaserWeapons
            | ResearchLine::ExplosiveWeapons
            | ResearchLine::CombatSuits
            | ResearchLine::ArmoredChassis
            | ResearchLine::HardenedFuselages => false,
            // Nor do the Cults' weapon and armour lines, the Gunworks' and the Grease Pit's.
            ResearchLine::GunTuning | ResearchLine::WeldedArmor | ResearchLine::AircraftPlating => false,
            // Nor do the Colonists'.
            ResearchLine::ShieldGenerators
            | ResearchLine::EnergyWeapons
            | ResearchLine::AntimatterGenerators
            | ResearchLine::AdaptiveSuits
            | ResearchLine::AdaptivePlating
            | ResearchLine::AdaptiveSpaceframes => false,
        }
    }

    /// Its name, its Augmentation's.
    pub fn name(self) -> &'static str {
        match self {
            ResearchLine::EnhancedConstitution => "Enhanced Constitution",
            ResearchLine::ImprovedMetabolism => "Improved Metabolism",
            ResearchLine::MissileWeapons => "Missile Weapons",
            ResearchLine::BarrelWeapons => "Barrel Weapons",
            ResearchLine::FieldArmor => "Field Armor",
            ResearchLine::VehiclePlating => "Vehicle Plating",
            ResearchLine::ReinforcedStructures => "Reinforced Structures",
            ResearchLine::ReinforcedAirframes => "Reinforced Airframes",
            ResearchLine::LaserWeapons => "Laser Weapons",
            ResearchLine::ExplosiveWeapons => "Explosive Weapons",
            ResearchLine::CombatSuits => "Combat Suits",
            ResearchLine::ArmoredChassis => "Armored Chassis",
            ResearchLine::HardenedFuselages => "Hardened Fuselages",
            ResearchLine::GunTuning => "Gun Tuning",
            ResearchLine::WeldedArmor => "Welded Armor",
            ResearchLine::AircraftPlating => "Aircraft Plating",
            ResearchLine::ShieldGenerators => "Shield Generators",
            ResearchLine::EnergyWeapons => "Energy Weapons",
            ResearchLine::AntimatterGenerators => "Antimatter Generators",
            ResearchLine::AdaptiveSuits => "Adaptive Suits",
            ResearchLine::AdaptivePlating => "Adaptive Plating",
            ResearchLine::AdaptiveSpaceframes => "Adaptive Spaceframes",
        }
    }
}

/// A technology's numbers (`core/tech_and_research.md > Research > Shared Rules` 2; a row of its faction's table).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TechDef {
    /// Its name, as the table has it.
    #[serde(deserialize_with = "crate::defs::leak::str")]
    pub name: crate::defs::StaticStr,
    /// The line it is a level of; `None` for a one-off technology, of no line.
    pub line: Option<ResearchLine>,
    /// The level of its line it gives once completed, from 1, its place in `ResearchLine::techs`; 0 for a one-off.
    pub level: u8,
    /// Space Crystals, deducted when the technology is queued (`core/tech_and_research.md > Research > Shared Rules`),
    /// refunded in full by a cancel or the structure's destruction.
    pub cost: u32,
    /// Supplies, paid and refunded with its Space Crystals; 0 for none.
    pub supplies: u32,
    /// Flux, paid and refunded with its Space Crystals as its Supplies are (`economy::price::tech_price`); 0 for none.
    /// Optional in files (0).
    #[serde(default)]
    pub flux: u32,
    /// Alloys, paid and refunded as its Flux; 0 for none. Optional in files (0).
    #[serde(default)]
    pub alloys: u32,
    /// Essence, paid and refunded as its Flux; 0 for none. Optional in files (0).
    #[serde(default)]
    pub essence: u32,
    /// Its research time in frames: at full speed, or with one Recruit inside for the Cults
    /// (`core/tech_and_research.md > Faction Exceptions > Cults — research is staffed by Recruits`).
    pub frames: u32,
    /// The technology it requires, the previous level of its line (`core/tech_and_research.md > Research > Shared
    /// Rules`), which must have completed before it can be queued (`core/tech_and_research.md > Tech Prerequisites >
    /// Research Prerequisites`). `None` for a Level 1 and a one-off.
    pub requires: Option<Tech>,
    /// The structure types its player must own when it is queued, each at least once (`core/tech_and_research.md > Tech
    /// Prerequisites > Research Prerequisites`; `crate::tech`'s counting rule).
    /// Empty for none.
    #[serde(deserialize_with = "crate::defs::leak::slice")]
    pub requires_structures: &'static [ObjectKind],
    /// The Tunnel tier its player must own when it is queued, at least one Tunnel of the player's at that tier or
    /// higher (`factions/syndicate/overview.md > Research`; `Sim::owns_tunnel_tier`): the tier the Tunnel has finished,
    /// not one an upgrade under way reserves. 0 for none, every faction's but the Syndicate's levels.
    #[serde(default)]
    pub requires_tunnel_tier: u8,
    /// What it changes once completed beside its line's Augmentation amounts, read where each is used
    /// (`crate::tech_effects`). Empty for none.
    #[serde(deserialize_with = "crate::defs::leak::slice")]
    pub effects: &'static [Effect],
}

/// An effect of a completed technology on its player's units (`core/tech_and_research.md > Research > Shared Rules` 1:
/// read where the stat is used, so units already there and work under way follow it). Data only; `crate::tech_effects`
/// reads them.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Effect {
    /// Units of `kinds` do their `job` in its time × `time` (`factions/gdo/structures/career_campus.md > Mechanical
    /// Expertise`).
    Work {
        #[serde(deserialize_with = "crate::defs::leak::slice")]
        kinds: &'static [ObjectKind],
        job: Job,
        time: Ratio,
    },
    /// Units of `kinds` pay the price per HP of their repairs × `price` (`systems/mechanics/hp_restoration.md >
    /// Archetype: Repair`; `factions/gdo/structures/career_campus.md > Mechanical Expertise`).
    RepairPrice {
        #[serde(deserialize_with = "crate::defs::leak::slice")]
        kinds: &'static [ObjectKind],
        price: Ratio,
    },
    /// Units of `kinds` see `gu` grid units farther than their type's SightRange
    /// (`factions/gdo/structures/career_campus.md > Improved Communications`).
    Sight {
        #[serde(deserialize_with = "crate::defs::leak::slice")]
        kinds: &'static [ObjectKind],
        gu: f32,
    },
    /// Drones of `kinds` fly on a leash `gu` grid units longer than their type's
    /// (`factions/gdo/structures/career_campus.md > Improved Communications`; `factions/gdo/units/drone_operator.md >
    /// Research upgrades`).
    Leash {
        #[serde(deserialize_with = "crate::defs::leak::slice")]
        kinds: &'static [ObjectKind],
        gu: f32,
    },
    /// The weapons of units whose form is one of `kinds` (`toggle::form`) reach `gu` grid units farther than their
    /// type's Range; their MinRange is as it was (`factions/gdo/structures/advanced_mechanics.md > Reinforced
    /// Barrels`).
    Range {
        #[serde(deserialize_with = "crate::defs::leak::slice")]
        kinds: &'static [ObjectKind],
        gu: f32,
    },
    /// Objects of `kinds` have `armor` more than their type's PointArmor
    /// (`factions/gdo/structures/advanced_mechanics.md > Advanced Minelaying`).
    Armor {
        #[serde(deserialize_with = "crate::defs::leak::slice")]
        kinds: &'static [ObjectKind],
        armor: Armor,
    },
    /// Carriers of `kinds` have `places` more places than their hold's capacity; a unit that takes every place of the
    /// type's hold takes every place of the larger one, so that a vehicle still fills a Supply Chopper alone
    /// (`factions/gdo/structures/propulsion_labs.md > Expanded Cargo Bay`; `carry::capacity`, `carry::places_in`).
    Places {
        #[serde(deserialize_with = "crate::defs::leak::slice")]
        kinds: &'static [ObjectKind],
        places: u32,
    },
    /// Objects of `kinds` have a `pool` that holds `points` more than their type's (`core/tech_and_research.md >
    /// Research > Shared Rules`; `factions/syndicate/structures/chemical_plant.md > Pressurized Tanks`): those there
    /// at its completion gain the room empty, new ones start as their pool's def says at the larger maximum
    /// (`crate::tech_effects`, `patches::Tank::raised`).
    Capacity {
        #[serde(deserialize_with = "crate::defs::leak::slice")]
        kinds: &'static [ObjectKind],
        pool: PoolUse,
        points: f32,
    },
    /// The thrown abilities of `abilities` (`AbilityArea::Thrown`) burst in a circle `gu` grid units wider than their
    /// def's radius, at their thrower's owner's technologies as they burst
    /// (`factions/syndicate/structures/chemical_plant.md > Concussive Charges`; `crate::grenades::burst`).
    Radius {
        #[serde(deserialize_with = "crate::defs::leak::slice")]
        abilities: &'static [AreaAbility],
        gu: f32,
    },
    /// Units of `kinds` made after it completes have `charges` thrust charges more than their type's; those already
    /// made keep theirs (`factions/syndicate/structures/orbital_command.md > Reserve Boosters`, an exception to Shared
    /// Rules 1; `crate::thrust`).
    Thrusts {
        #[serde(deserialize_with = "crate::defs::leak::slice")]
        kinds: &'static [ObjectKind],
        charges: u32,
    },
    /// The Prisms of `kinds` link to each other `gu` grid units farther than their relay part's link range, at their
    /// owner's technologies, so at once on completion (`factions/syndicate/structures/optics_lab.md > Research`,
    /// Precision Collimators; `crate::relay`, `crate::tech_effects::link`).
    Link {
        #[serde(deserialize_with = "crate::defs::leak::slice")]
        kinds: &'static [ObjectKind],
        gu: f32,
    },
    /// Objects of `kinds` have `hp` more than their type's MaxHP (`factions/cults/structures/scrap_hangar.md > Reliable
    /// Frames`): those there at its completion gain as much HP (`factions/cults/augmentation.md > Increments`,
    /// `Sim::give_tech`), new ones are made full at the larger maximum (`Sim::new_object`; `crate::tech_effects`,
    /// `Object::max_hp_with`).
    MaxHp {
        #[serde(deserialize_with = "crate::defs::leak::slice")]
        kinds: &'static [ObjectKind],
        hp: f32,
    },
    /// Insight, the Null Chamber exit buff (`crate::network::services`), gains `gain` on every unit of its owner's that
    /// holds it, those holding it as it completes included (`core/tech_and_research.md > Research > Shared Rules`;
    /// `factions/syndicate/structures/null_chamber.md > Research`).
    Insight { gain: InsightGain },
    /// The passengers of carriers of `kinds` survive their carrier's destruction, at its owner's technologies then:
    /// they bail out and fall as in its Drop in flight, and come out as its Unload All on the ground
    /// (`factions/cults/structures/scrap_hangar.md > Second Chance`, an exception to `systems/mechanics/carrying.md >
    /// Carrier destroyed`; `crate::tech_effects::bails_out`, `sim/holding/drops.rs`).
    BailOut {
        #[serde(deserialize_with = "crate::defs::leak::slice")]
        kinds: &'static [ObjectKind],
    },
    /// Units of `kinds` have their type's ForwardAcceleration and OmniDirectionalAcceleration × `factor`, their
    /// DragRatio and TurnRate as they were, so that a drag model's top speed rises by as much, read wherever their
    /// movement is, so at once on completion (`factions/colonists/structures/relay_array.md > Research > Low-Latency
    /// Control`; `crate::tech_effects::acceleration`, `Object::movement_ref`).
    Acceleration {
        #[serde(deserialize_with = "crate::defs::leak::slice")]
        kinds: &'static [ObjectKind],
        factor: Ratio,
    },
    /// Workers of `kinds` carry `extra` more than their type's CarryCapacity, of every resource, from the next load
    /// whose size is fixed after it completes (`factions/colonists/structures/structural_analyzer.md > Compact
    /// Storage`; `economy::gathering`): a load being mined as it completes keeps its size.
    Carry {
        #[serde(deserialize_with = "crate::defs::leak::slice")]
        kinds: &'static [ObjectKind],
        extra: u32,
    },
}

/// What a technology adds to Insight ([`Effect::Insight`]); its numbers are the buff's (`ChamberDef`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum InsightGain {
    /// The damage-taken reduction before armour (`ChamberDef::reduction`).
    Reduction,
    /// The infantry's MaxSpeed factor (`ChamberDef::speed`).
    Speed,
}

/// The pool whose capacity research raises ([`Effect::Capacity`]; `crate::pool`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PoolUse {
    /// A unit's tank, which its toggles drain (`crate::patches::tank`).
    Tank,
    /// An object's energy pool (`crate::energy`), stored as the room it has gained (`Object::energy_raised`).
    Energy,
}

/// A worker's work that research can speed up ([`Effect::Work`]).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Job {
    /// Building a site (`crate::construction::site`).
    Build,
    /// Repairing (`crate::hp_restoration::repair`).
    Repair,
    /// A stock's purchase (`crate::stock`).
    Purchase,
    /// The stop to lay a mine (`MineDef::lay_frames`, `orders::lay_mine`).
    LayMine,
    /// An aircraft's round of ammo at its Airfield (`AmmoDef::rearm_ticks_per_ammo`, `landing::rearm`).
    Rearm,
    /// A Hangar carrier's charging of a passenger aboard (`ServiceAboardDef::charge_frames`, `crate::service_aboard`).
    /// A Hangar carrier's repair aboard is its `Repair` (`ServiceAboardDef::repair_per_second`).
    Charge,
    /// Mining a load whose time is per resource (`LoadDef::per_resource`, `economy::gathering`): read as the load's
    /// mining starts, so a load under way keeps its time.
    Mine,
}

impl Job {
    /// Whether units of a type with unit def `unit` do this work: build sites (`UnitDef::builds`), repair
    /// (`UnitDef::repairs`, or aboard: `UnitDef::service_aboard`), buy for a stock (`UnitDef::stock`), lay the mines
    /// their stock holds, rearm (`UnitDef::ammo`), or charge aboard (`UnitDef::service_aboard`).
    pub fn done_by(self, unit: &crate::defs::UnitDef) -> bool {
        match self {
            Job::Build => !unit.builds.is_empty(),
            Job::Repair => unit.repairs.is_some() || unit.service_aboard.is_some(),
            Job::Purchase => unit.stock.is_some(),
            Job::LayMine => (unit.stock.as_ref()).is_some_and(|stock| stock.item.def().mine.is_some()),
            Job::Rearm => unit.ammo.is_some(),
            Job::Charge => unit.service_aboard.is_some(),
            Job::Mine => (unit.worker.as_ref()).is_some_and(|worker| worker.crystals.per_resource),
        }
    }
}

/// An exact fraction, `num / den`, both positive in a valid ruleset (`Ruleset::check`): research's ratios are
/// integers, so that the sim stays deterministic.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ratio {
    pub num: u32,
    pub den: u32,
}

impl Ratio {
    /// 1, which changes nothing.
    pub const ONE: Ratio = Ratio::new(1, 1);

    pub const fn new(num: u32, den: u32) -> Self {
        Self { num, den }
    }

    /// Whether it is 1.
    pub fn is_one(self) -> bool {
        self.num == self.den
    }

    /// It and `other` one after the other: their product, reduced (and halved until it fits, for a ruleset's extreme
    /// numbers).
    pub fn then(self, other: Ratio) -> Ratio {
        let (mut num, mut den) = (
            u64::from(self.num) * u64::from(other.num),
            u64::from(self.den) * u64::from(other.den),
        );
        let gcd = gcd(num, den).max(1);
        (num, den) = (num / gcd, den / gcd);
        while num > u64::from(u32::MAX) || den > u64::from(u32::MAX) {
            (num, den) = ((num >> 1).max(1), (den >> 1).max(1));
        }
        // Both fit a u32 now.
        Ratio::new(num as u32, den as u32)
    }

    /// A job of `frames` frames at this ratio of its time (`crate::tech_effects`): rounded to the nearest frame, a half
    /// up, and at least one for a job of any frames.
    pub fn frames(self, frames: u32) -> u32 {
        if frames == 0 || self.den == 0 {
            return frames;
        }
        let twice = 2 * u64::from(frames) * u64::from(self.num) + u64::from(self.den);
        (twice / (2 * u64::from(self.den))).clamp(1, u64::from(u32::MAX)) as u32
    }

    /// The step a tick, in `RATIO_ONE`s, of a job of `frames` at this ratio of its time (`crate::tech_effects`):
    /// ceil(`RATIO_ONE` × `frames` / F'), F' its [`Ratio::frames`], so that it ends in exactly F' ticks; `RATIO_ONE`
    /// at 1. Exact while `RATIO_ONE` × `frames` ≥ F' × (F' − 1): for a job made faster, any of at most 65536 frames.
    pub fn step(self, frames: u32) -> u32 {
        let at = self.frames(frames);
        if self.is_one() || at == 0 {
            return RATIO_ONE;
        }
        let work = u64::from(RATIO_ONE) * u64::from(frames);
        work.div_ceil(u64::from(at)).min(u64::from(u32::MAX)) as u32
    }

    /// The speed at this ratio of a job's time, its inverse `den / num`, as a repair's rate takes it
    /// (`Sim::step_repairs`): 1.0 at 1.
    pub fn speed(self) -> f32 {
        match self.is_one() {
            true => 1.0,
            false => self.den as f32 / self.num as f32,
        }
    }

    /// `x` × this ratio, as a repair's price takes it (`Sim::step_repairs`): `x` itself at 1.
    pub fn of(self, x: f32) -> f32 {
        match self.is_one() {
            true => x,
            false => x * self.num as f32 / self.den as f32,
        }
    }

    /// The greater of it and `other`.
    pub fn max(self, other: Ratio) -> Ratio {
        let (mine, theirs) = (
            u64::from(self.num) * u64::from(other.den),
            u64::from(other.num) * u64::from(self.den),
        );
        if theirs > mine { other } else { self }
    }
}

/// The greatest common divisor of `a` and `b`; `b` for an `a` of 0.
fn gcd(mut a: u64, mut b: u64) -> u64 {
    while a != 0 {
        (a, b) = (b % a, a);
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Saves name a technology and the state hash takes its place in the list, so the Cults' four keep their names and
    /// their places 0 to 3, the Arsenal's nine theirs 4 to 12, the Career Campus's three 13 to 15 and
    /// Advanced Mechanics' six 16 to 21, the Propulsion Labs', the Syndicate's, the Gunworks', the Grease Pit's, the
    /// Temple's Level 3s and the Scrap Hangar's after them, whatever technologies come after them.
    #[test]
    fn saved_names_and_hashes_stay() {
        let cults = [
            (Tech::EnhancedConstitutionL1, 0, "\"EnhancedConstitutionL1\""),
            (Tech::EnhancedConstitutionL2, 1, "\"EnhancedConstitutionL2\""),
            (Tech::ImprovedMetabolismL1, 2, "\"ImprovedMetabolismL1\""),
            (Tech::ImprovedMetabolismL2, 3, "\"ImprovedMetabolismL2\""),
            (Tech::MissileWeaponsL1, 4, "\"MissileWeaponsL1\""),
            (Tech::MissileWeaponsL2, 5, "\"MissileWeaponsL2\""),
            (Tech::MissileWeaponsL3, 6, "\"MissileWeaponsL3\""),
            (Tech::BarrelWeaponsL1, 7, "\"BarrelWeaponsL1\""),
            (Tech::BarrelWeaponsL2, 8, "\"BarrelWeaponsL2\""),
            (Tech::BarrelWeaponsL3, 9, "\"BarrelWeaponsL3\""),
            (Tech::FieldArmorL1, 10, "\"FieldArmorL1\""),
            (Tech::FieldArmorL2, 11, "\"FieldArmorL2\""),
            (Tech::FieldArmorL3, 12, "\"FieldArmorL3\""),
            (Tech::ShieldTraining, 13, "\"ShieldTraining\""),
            (Tech::MechanicalExpertise, 14, "\"MechanicalExpertise\""),
            (Tech::ImprovedCommunications, 15, "\"ImprovedCommunications\""),
            (Tech::VehiclePlatingL1, 16, "\"VehiclePlatingL1\""),
            (Tech::VehiclePlatingL2, 17, "\"VehiclePlatingL2\""),
            (Tech::VehiclePlatingL3, 18, "\"VehiclePlatingL3\""),
            (Tech::ReinforcedStructuresL1, 19, "\"ReinforcedStructuresL1\""),
            (Tech::ReinforcedStructuresL2, 20, "\"ReinforcedStructuresL2\""),
            (Tech::ReinforcedStructuresL3, 21, "\"ReinforcedStructuresL3\""),
            (Tech::ReinforcedBarrels, 22, "\"ReinforcedBarrels\""),
            (Tech::AdvancedMinelaying, 23, "\"AdvancedMinelaying\""),
            (Tech::ReinforcedAirframesL1, 24, "\"ReinforcedAirframesL1\""),
            (Tech::ReinforcedAirframesL2, 25, "\"ReinforcedAirframesL2\""),
            (Tech::ReinforcedAirframesL3, 26, "\"ReinforcedAirframesL3\""),
            (Tech::AutomatedRearming, 27, "\"AutomatedRearming\""),
            (Tech::ExpandedCargoBay, 28, "\"ExpandedCargoBay\""),
            (Tech::LaserWeaponsL1, 29, "\"LaserWeaponsL1\""),
            (Tech::LaserWeaponsL2, 30, "\"LaserWeaponsL2\""),
            (Tech::LaserWeaponsL3, 31, "\"LaserWeaponsL3\""),
            (Tech::Refract, 32, "\"Refract\""),
            (Tech::HighDensityBatteries, 33, "\"HighDensityBatteries\""),
            (Tech::PrecisionCollimators, 34, "\"PrecisionCollimators\""),
            (Tech::ExplosiveWeaponsL1, 35, "\"ExplosiveWeaponsL1\""),
            (Tech::ExplosiveWeaponsL2, 36, "\"ExplosiveWeaponsL2\""),
            (Tech::ExplosiveWeaponsL3, 37, "\"ExplosiveWeaponsL3\""),
            (Tech::PressurizedTanks, 38, "\"PressurizedTanks\""),
            (Tech::ConcussiveCharges, 39, "\"ConcussiveCharges\""),
            (Tech::CombatSuitsL1, 40, "\"CombatSuitsL1\""),
            (Tech::CombatSuitsL2, 41, "\"CombatSuitsL2\""),
            (Tech::CombatSuitsL3, 42, "\"CombatSuitsL3\""),
            (Tech::ArmoredChassisL1, 43, "\"ArmoredChassisL1\""),
            (Tech::ArmoredChassisL2, 44, "\"ArmoredChassisL2\""),
            (Tech::ArmoredChassisL3, 45, "\"ArmoredChassisL3\""),
            (Tech::HardenedFuselagesL1, 46, "\"HardenedFuselagesL1\""),
            (Tech::HardenedFuselagesL2, 47, "\"HardenedFuselagesL2\""),
            (Tech::HardenedFuselagesL3, 48, "\"HardenedFuselagesL3\""),
            (Tech::Premonition, 49, "\"Premonition\""),
            (Tech::Urgency, 50, "\"Urgency\""),
            (Tech::ReserveBoosters, 51, "\"ReserveBoosters\""),
            (Tech::WideFieldOptics, 52, "\"WideFieldOptics\""),
            (Tech::GunTuningL1, 53, "\"GunTuningL1\""),
            (Tech::GunTuningL2, 54, "\"GunTuningL2\""),
            (Tech::GunTuningL3, 55, "\"GunTuningL3\""),
            (Tech::LongBarrels, 56, "\"LongBarrels\""),
            (Tech::WeldedArmorL1, 57, "\"WeldedArmorL1\""),
            (Tech::WeldedArmorL2, 58, "\"WeldedArmorL2\""),
            (Tech::WeldedArmorL3, 59, "\"WeldedArmorL3\""),
            (Tech::AircraftPlatingL1, 60, "\"AircraftPlatingL1\""),
            (Tech::AircraftPlatingL2, 61, "\"AircraftPlatingL2\""),
            (Tech::AircraftPlatingL3, 62, "\"AircraftPlatingL3\""),
            (Tech::EnhancedConstitutionL3, 63, "\"EnhancedConstitutionL3\""),
            (Tech::ImprovedMetabolismL3, 64, "\"ImprovedMetabolismL3\""),
            (Tech::SecondChance, 65, "\"SecondChance\""),
            (Tech::ReliableFrames, 66, "\"ReliableFrames\""),
            (Tech::ShieldGeneratorsL1, 67, "\"ShieldGeneratorsL1\""),
            (Tech::ShieldGeneratorsL2, 68, "\"ShieldGeneratorsL2\""),
            (Tech::ShieldGeneratorsL3, 69, "\"ShieldGeneratorsL3\""),
            (Tech::EnergyWeaponsL1, 70, "\"EnergyWeaponsL1\""),
            (Tech::EnergyWeaponsL2, 71, "\"EnergyWeaponsL2\""),
            (Tech::EnergyWeaponsL3, 72, "\"EnergyWeaponsL3\""),
            (Tech::AntimatterGeneratorsL1, 73, "\"AntimatterGeneratorsL1\""),
            (Tech::AntimatterGeneratorsL2, 74, "\"AntimatterGeneratorsL2\""),
            (Tech::AntimatterGeneratorsL3, 75, "\"AntimatterGeneratorsL3\""),
            (Tech::AdaptiveSuitsL1, 76, "\"AdaptiveSuitsL1\""),
            (Tech::AdaptiveSuitsL2, 77, "\"AdaptiveSuitsL2\""),
            (Tech::AdaptiveSuitsL3, 78, "\"AdaptiveSuitsL3\""),
            (Tech::AdaptivePlatingL1, 79, "\"AdaptivePlatingL1\""),
            (Tech::AdaptivePlatingL2, 80, "\"AdaptivePlatingL2\""),
            (Tech::AdaptivePlatingL3, 81, "\"AdaptivePlatingL3\""),
            (Tech::AdaptiveSpaceframesL1, 82, "\"AdaptiveSpaceframesL1\""),
            (Tech::AdaptiveSpaceframesL2, 83, "\"AdaptiveSpaceframesL2\""),
            (Tech::AdaptiveSpaceframesL3, 84, "\"AdaptiveSpaceframesL3\""),
            (Tech::PlasmaDrills, 85, "\"PlasmaDrills\""),
            (Tech::CompactStorage, 86, "\"CompactStorage\""),
            (Tech::FieldCatalysts, 87, "\"FieldCatalysts\""),
            (Tech::ChargeAccelerators, 88, "\"ChargeAccelerators\""),
            (Tech::HangarFabricators, 89, "\"HangarFabricators\""),
            (Tech::LowLatencyControl, 90, "\"LowLatencyControl\""),
            (Tech::PsionicResonance, 91, "\"PsionicResonance\""),
            (Tech::Preservation, 92, "\"Preservation\""),
            (Tech::PowerCells, 93, "\"PowerCells\""),
            (Tech::StasisShield, 94, "\"StasisShield\""),
            (Tech::WidebandSensors, 95, "\"WidebandSensors\""),
            (Tech::Fervor, 96, "\"Fervor\""),
            (Tech::Empowerment, 97, "\"Empowerment\""),
            (Tech::LastResort, 98, "\"LastResort\""),
            (Tech::BlightPayload, 99, "\"BlightPayload\""),
        ];
        for (tech, index, name) in cults {
            assert_eq!(tech as u32, index, "{tech:?}");
            assert_eq!(Tech::ALL[index as usize], tech);
            assert_eq!(serde_json::to_string(&tech).unwrap(), name);
            assert_eq!(serde_json::from_str::<Tech>(name).unwrap(), tech);
        }
        for (i, tech) in Tech::ALL.into_iter().enumerate() {
            assert_eq!(tech as usize, i, "Tech::ALL in declaration order");
        }
    }

    /// Each line's technologies are its levels in order, each requiring the one before it, and a technology's line
    /// lists it.
    #[test]
    fn lines_list_their_levels_in_order() {
        for line in ResearchLine::ALL {
            let mut previous = None;
            for (i, &tech) in line.techs().iter().enumerate() {
                let def = tech.def();
                assert_eq!((def.line, usize::from(def.level)), (Some(line), i + 1), "{tech:?}");
                assert_eq!(def.requires, previous, "{tech:?}");
                assert_eq!(tech.line_techs(), line.techs());
                previous = Some(tech);
            }
        }
        for tech in Tech::ALL {
            match tech.def().line {
                Some(line) => assert!(line.techs().contains(&tech), "{tech:?}"),
                None => assert_eq!(tech.line_techs(), [tech]),
            }
        }
    }
}
