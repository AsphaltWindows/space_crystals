//! Static object type definitions (`core/entities.md > Object Type`).
//!
//! One `ObjectKind` per object type in the design; its built-in numbers live in a `static` [`ObjectDef`] whose comments
//! cite the design section they come from, in a module of its own named like the type's design file: `defs/<faction>/
//! {units,structures}/<object>.rs` (`factions/<faction>/{units,structures}/<object>.md`; the economy buildings cite
//! their faction's `factions/<faction>/economy.md`, the Tunnel `factions/syndicate/tunnels.md`) and
//! `defs/map/<object>.rs` for the map's (`core/map.md`). A faction's root module, `defs/<faction>.rs`, holds the
//! faction's own rules. Unit bases and the attributes of unit types are in `defs/units.rs`, those of structure types in
//! `defs/structures.rs`.
//!
//! The statics are the built-in rules (`crate::ruleset::Ruleset::builtin`); the sim reads the current rules,
//! which a game may tune (`DebugCommand::SetRules`): [`ObjectKind::def`], `UnitBase::def`, `Tech::def` (`defs/research.rs`) and
//! `AreaAbility::def` hand out their entries, and the factions' own numbers are their rules structs
//! ([`FactionRules`]), read as `rules().factions.<faction>.<field>`.

mod colonists;
mod cults;
mod defaults;
mod gdo;
mod hold;
mod leak;
mod map;
mod research;
mod spells;
mod structures;
mod supply_run;
mod syndicate;
#[cfg(test)]
pub(crate) mod test_defs;
mod units;

use glam::Vec2;
use serde::{Deserialize, Serialize};

use crate::player::Faction;
use crate::scenario::SpawnSettings;

pub use colonists::ColonistsRules;
pub use colonists::units::drone::BEACON_DEPLOYMENT;
pub use colonists::units::weapon_conversion::CONVERT_TICKS;
pub use cults::abilities::{Abilities, AbilityArea, AbilityDef, Affects, AreaAbility, BuffEffect};
#[cfg(test)]
pub(crate) use cults::augmentation::AUGMENTATION;
pub use cults::augmentation::{AugmentationTable, IncrementEffects};
pub use cults::{CONSTRUCT_MENU, ConstructEntry, ConstructMenu, ConstructSlot, CultsRules};
pub use gdo::GdoRules;
pub use gdo::PLANNED_RECIPES;
pub use gdo::units::peacekeeper::RIOT_SHIELD_TOGGLE_TICKS;
pub use hold::{HoldDef, OnDestroyed};
pub use map::crystal_patch::DEFAULT_STARTING_AMOUNT;
pub use map::supply_delivery_station::{DEFAULT_DELIVERY_INTERVAL, DEFAULT_DELIVERY_SIZE, DEFAULT_STARTING_SUPPLIES};
pub use research::{Effect, InsightGain, Job, PoolUse, Ratio, ResearchLine, TECHS, Tech, TechDef, Techs};
pub use spells::{
    AnchorDef, CastCost, CastTargets, MirageDef, OnSelfDef, OnSelfEffect, OnUnitDef, OnUnitEffect, ShroudDef, SpellDef,
    SpellKey,
};
pub use structures::{
    AirfieldDef, AugmentRecipe, BuilderGoes, ChamberDef, DropOff, ExitRule, ExpansionDef, HealDef, HealRate, HealWho,
    HoldsDef, MiningDef, OccupantFire, PopUpDef, ProductionDef, Recipe, RecruitmentDef, ResearchDef, SiteDef,
    SitePrice, StructureDef, SymmetryType, TierDef, Transit, TunnelDef, UpgradeDef, VaultDef,
};
pub use supply_run::{SupplyChopperDef, SupplyTowerDef};
pub use syndicate::structures::tunnel::TRANSIT_DELAY_TICKS;
pub use syndicate::{EJECT_MENU_ORDER, EXPAND_MENU, ExpandEntry, SyndicateRules};
pub use units::{
    AmmoDef, AttackAttrs, AttackType, Augmentable, Between, BetweenSpeed, BlastDomain, BlightDef, CarrierArchetype,
    CarrierDef, ContactStep, DEFAULT_STRIDE_CYCLE, DEFAULT_STRIDE_PATTERN, DockSide, Domain, DropOffChoice, Falloff,
    FieldDef, FieldKind, FormAllows, FullyConnectedSubtype, LandingDef, LoadDef, MAX_STRIDE_PARTS, MELEE_CONTACT_GU,
    MidSwitch, ModeToggleDef, MovementAttrs, MovementModel, Nearest, ParadropDef, PatchKind, PayloadsDef, Places,
    PoisonPulse, PurchaseRule, RampDef, Rearm, RegenAuraDef, RelayDef, RelayingDef, RepairDef, RepairPayment,
    RepairTargets, Resource, ReverseSpeed, STRIDE_STEP_GRAIN, ServiceAboardDef, SlowDef, StockDef, StridePattern,
    SuicideChargeDef, SurgeDef, TankDef, TargetDomain, TargetLockDef, TargetType, TetherDef, ThrustDef, ToggleCommand,
    ToggleDef, TurretAttrs, UnitBase, UnitBaseDef, UnitDef, VehicleDeploy, WeaponUpgrade, WorkerDef,
};

/// The kind registry's macro: from the list of kinds below, each with its def, it makes [`ObjectKind`],
/// [`ObjectKind::ALL`] and [`ObjectKind::def`], so that a new object type is one line in the list and a def module.
macro_rules! kind_registry {
    ($($(#[$doc:meta])* $kind:ident => $def:path,)+) => {
        /// An object type (`core/entities.md > Object Type`), one per type in the design, in the registry's order.
        #[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        pub enum ObjectKind {
            $($(#[$doc])* $kind,)+
        }

        impl ObjectKind {
            /// Every object type, in declaration order, so tools such as the map editor's palette
            /// list new types automatically. A test checks that it stays complete.
            pub const ALL: &'static [ObjectKind] = &[$(ObjectKind::$kind,)+];

            /// How many object types there are.
            pub const COUNT: usize = ObjectKind::ALL.len();

            /// The type's def: all its numbers, in the current rules (`crate::ruleset::rules`).
            #[inline]
            pub fn def(self) -> &'static ObjectDef {
                // The sim's own unit tests may give a kind other numbers (`test_defs`).
                #[cfg(test)]
                if let Some(def) = test_defs::get(self) {
                    return def;
                }
                crate::ruleset::rules().def(self)
            }

            /// Every type's def in the built-in rules (`crate::ruleset::Ruleset::BUILTIN`), from its def module, in
            /// [`ObjectKind::ALL`]'s order.
            pub(crate) const BUILTIN_DEFS: [ObjectDef; ObjectKind::COUNT] = [$($def,)+];

            /// The type's def in the built-in rules (`crate::ruleset::Ruleset::builtin`): its def module's.
            pub fn builtin_def(self) -> &'static ObjectDef {
                crate::ruleset::Ruleset::builtin_ref().def(self)
            }
        }

        impl crate::ruleset::Key for ObjectKind {
            const ALL: &'static [ObjectKind] = ObjectKind::ALL;

            #[inline]
            fn index(self) -> usize {
                self as usize
            }
        }
    };
}

// The kind registry: every object type, each with the def that holds its numbers. New kinds go last: a kind's place
// in this list is part of the state hash (`hash.rs`), and its name is how saves, replays and maps store it.
kind_registry! {
    /// `core/map.md > SpaceCrystalsPatch`
    CrystalPatch => map::crystal_patch::CRYSTAL_PATCH,
    /// `core/map.md > SupplyDeliveryStation`
    SupplyDeliveryStation => map::supply_delivery_station::SUPPLY_DELIVERY_STATION,
    /// `factions/gdo/units/peacekeeper.md`
    Peacekeeper => gdo::units::peacekeeper::PEACEKEEPER,
    /// `factions/syndicate/units/guard.md`
    Guard => syndicate::units::guard::GUARD,
    /// `factions/gdo/structures/deployment_center.md`
    DeploymentCenter => gdo::structures::deployment_center::DEPLOYMENT_CENTER,
    /// `factions/gdo/economy.md > Generator`
    Generator => gdo::structures::generator::GENERATOR,
    /// `factions/gdo/structures/barracks.md`
    Barracks => gdo::structures::barracks::BARRACKS,
    /// `factions/gdo/economy.md > ExtractionFacility`
    ExtractionFacility => gdo::structures::extraction_facility::EXTRACTION_FACILITY,
    /// `factions/gdo/economy.md > ExtractionPlate`
    ExtractionPlate => gdo::structures::extraction_plate::EXTRACTION_PLATE,
    /// `factions/colonists/units/drone.md`
    Drone => colonists::units::drone::DRONE,
    /// `factions/colonists/economy.md > Beacon`
    Beacon => colonists::structures::beacon::BEACON,
    /// `factions/colonists/economy.md > Egress Node`
    EgressNode => colonists::structures::egress_node::EGRESS_NODE,
    /// `factions/colonists/structures/robo_portal.md`
    RoboPortal => colonists::structures::robo_portal::ROBO_PORTAL,
    /// `factions/colonists/structures/bio_portal.md`
    BioPortal => colonists::structures::bio_portal::BIO_PORTAL,
    /// `factions/colonists/units/legionnaire_sabre.md`
    SabreLegionnaire => colonists::units::sabre_legionnaire::SABRE_LEGIONNAIRE,
    /// `factions/colonists/units/legionnaire_rifle.md`
    RifleLegionnaire => colonists::units::rifle_legionnaire::RIFLE_LEGIONNAIRE,
    /// `factions/gdo/units/peacekeeper.md > Riot Shield > Two unit types`: the Peacekeeper
    /// with its shield up
    PeacekeeperShielded => gdo::units::peacekeeper::PEACEKEEPER_SHIELDED,
    /// `factions/syndicate/units/agent.md`
    Agent => syndicate::units::agent::AGENT,
    /// `factions/syndicate/tunnels.md > Tunnel`, at any of its tiers.
    Tunnel => syndicate::structures::tunnel::TUNNEL,
    /// `factions/syndicate/structures/hideout.md`
    Hideout => syndicate::structures::hideout::HIDEOUT,
    /// `factions/syndicate/structures/optics_lab.md`
    OpticsLab => syndicate::structures::optics_lab::OPTICS_LAB,
    /// `factions/syndicate/structures/chemical_plant.md`
    ChemicalPlant => syndicate::structures::chemical_plant::CHEMICAL_PLANT,
    /// `factions/syndicate/units/grenadier.md`
    Grenadier => syndicate::units::grenadier::GRENADIER,
    /// `factions/syndicate/structures/laser_turret.md`
    LaserTurret => syndicate::structures::laser_turret::LASER_TURRET,
    /// `factions/cults/units/recruit.md`
    Recruit => cults::units::recruit::RECRUIT,
    /// `factions/cults/units/militant.md`
    Militant => cults::units::militant::MILITANT,
    /// `factions/cults/units/gunner.md`
    Gunner => cults::units::gunner::GUNNER,
    /// `factions/cults/structures/recruitment_hall.md`
    RecruitmentHall => cults::structures::recruitment_hall::RECRUITMENT_HALL,
    /// `factions/cults/structures/storage.md`
    Storage => cults::structures::storage::STORAGE,
    /// `factions/cults/structures/armory.md`
    Armory => cults::structures::armory::ARMORY,
    /// `factions/cults/structures/gunworks.md`
    Gunworks => cults::structures::gunworks::GUNWORKS,
    /// `factions/cults/structures/garrison.md`
    Garrison => cults::structures::garrison::GARRISON,
    /// `factions/cults/structures/junkyard.md`
    #[serde(alias = "ChopShop")]
    Junkyard => cults::structures::junkyard::JUNKYARD,
    /// `factions/cults/structures/grease_pit.md`
    #[serde(alias = "MachineShop")]
    GreasePit => cults::structures::grease_pit::GREASE_PIT,
    /// `factions/cults/structures/airstrip.md`
    Airstrip => cults::structures::airstrip::AIRSTRIP,
    /// `factions/cults/structures/scrap_hangar.md`
    ScrapHangar => cults::structures::scrap_hangar::SCRAP_HANGAR,
    /// `factions/cults/augmentation.md > Altar`
    Altar => cults::structures::altar::ALTAR,
    /// `factions/cults/structures/temple.md`
    Temple => cults::structures::temple::TEMPLE,
    /// `factions/cults/structures/cathedral.md`
    Cathedral => cults::structures::cathedral::CATHEDRAL,
    /// `factions/cults/structures/shrine.md`
    Shrine => cults::structures::shrine::SHRINE,
    /// `factions/cults/units/disciple.md`
    Disciple => cults::units::disciple::DISCIPLE,
    /// `factions/cults/units/seeker.md`
    Seeker => cults::units::seeker::SEEKER,
    /// `factions/cults/units/sparrow.md`
    Sparrow => cults::units::sparrow::SPARROW,
    /// `factions/cults/units/hand_of_heaven.md`
    HandOfHeaven => cults::units::hand_of_heaven::HAND_OF_HEAVEN,
    /// `factions/cults/units/prayer_mobile.md`
    PrayerMobile => cults::units::prayer_mobile::PRAYER_MOBILE,
    /// `factions/gdo/structures/career_campus.md`
    CareerCampus => gdo::structures::career_campus::CAREER_CAMPUS,
    /// `factions/gdo/units/field_engineer.md`
    FieldEngineer => gdo::units::field_engineer::FIELD_ENGINEER,
    /// `factions/gdo/structures/arsenal.md`
    Arsenal => gdo::structures::arsenal::ARSENAL,
    /// `factions/gdo/units/rocketman.md`
    Rocketman => gdo::units::rocketman::ROCKETMAN,
    /// `factions/gdo/structures/factory.md`
    Factory => gdo::structures::factory::FACTORY,
    /// `factions/gdo/structures/airfield.md`
    Airfield => gdo::structures::airfield::AIRFIELD,
    /// `factions/gdo/structures/advanced_mechanics.md`
    AdvancedMechanics => gdo::structures::advanced_mechanics::ADVANCED_MECHANICS,
    /// `factions/gdo/structures/propulsion_labs.md`
    PropulsionLabs => gdo::structures::propulsion_labs::PROPULSION_LABS,
    /// `factions/gdo/structures/industrial_powerplant.md`
    IndustrialPowerplant => gdo::structures::industrial_powerplant::INDUSTRIAL_POWERPLANT,
    /// `factions/gdo/structures/radar_station.md`
    RadarStation => gdo::structures::radar_station::RADAR_STATION,
    /// `factions/gdo/structures/defense_system.md`
    DefenseSystem => gdo::structures::defense_system::DEFENSE_SYSTEM,
    /// `factions/gdo/structures/missile_turret.md`
    MissileTurret => gdo::structures::missile_turret::MISSILE_TURRET,
    /// `factions/gdo/structures/outpost.md`
    Outpost => gdo::structures::outpost::OUTPOST,
    /// `factions/gdo/structures/bunker.md`
    Bunker => gdo::structures::bunker::BUNKER,
    /// `factions/gdo/structures/first_aid_tent.md`
    FirstAidTent => gdo::structures::first_aid_tent::FIRST_AID_TENT,
    /// `factions/gdo/economy.md > SupplyTower`
    SupplyTower => gdo::structures::supply_tower::SUPPLY_TOWER,
    /// `factions/gdo/units/raptor.md`
    Raptor => gdo::units::raptor::RAPTOR,
    /// `factions/gdo/units/twister.md`
    Twister => gdo::units::twister::TWISTER,
    /// `factions/gdo/units/prospector.md`
    Prospector => gdo::units::prospector::PROSPECTOR,
    /// `factions/gdo/units/artillery_rig.md`
    ArtilleryRig => gdo::units::artillery_rig::ARTILLERY_RIG,
    /// `factions/gdo/units/artillery_rig.md > Modes`: the Rig deployed, a type of its own
    ArtilleryRigDeployed => gdo::units::artillery_rig::ARTILLERY_RIG_DEPLOYED,
    /// `factions/gdo/units/hornet.md`
    Hornet => gdo::units::hornet::HORNET,
    /// `factions/gdo/units/dragonfly.md`
    Dragonfly => gdo::units::dragonfly::DRAGONFLY,
    /// `factions/gdo/units/drone_operator.md`
    DroneOperator => gdo::units::drone_operator::DRONE_OPERATOR,
    /// `factions/gdo/units/drone_operator.md > Placeholder stats`: the operator's drone, shown as "Drone" (the
    /// Colonists' [`ObjectKind::Drone`] is another kind)
    OperatorDrone => gdo::units::drone_operator::OPERATOR_DRONE,
    /// `factions/gdo/units/supply_chopper.md`
    SupplyChopper => gdo::units::supply_chopper::SUPPLY_CHOPPER,
    /// `factions/gdo/units/twister.md > Mines`: what a Twister lays
    Mine => gdo::mine::MINE,
    /// `factions/syndicate/structures/vault.md`
    Vault => syndicate::structures::vault::VAULT,
    /// `factions/syndicate/structures/vehicle_assembly.md`
    VehicleAssembly => syndicate::structures::vehicle_assembly::VEHICLE_ASSEMBLY,
    /// `factions/syndicate/structures/forge.md`
    Forge => syndicate::structures::forge::FORGE,
    /// `factions/syndicate/structures/null_chamber.md`
    NullChamber => syndicate::structures::null_chamber::NULL_CHAMBER,
    /// `factions/syndicate/structures/aerospace_assembly.md`
    AerospaceAssembly => syndicate::structures::aerospace_assembly::AEROSPACE_ASSEMBLY,
    /// `factions/syndicate/structures/orbital_command.md`
    OrbitalCommand => syndicate::structures::orbital_command::ORBITAL_COMMAND,
    /// `factions/syndicate/units/assault_bike.md`
    AssaultBike => syndicate::units::assault_bike::ASSAULT_BIKE,
    /// `factions/syndicate/units/shadebringer.md`
    Shadebringer => syndicate::units::shadebringer::SHADEBRINGER,
    /// `factions/syndicate/units/laser_battery.md`
    LaserBattery => syndicate::units::laser_battery::LASER_BATTERY,
    /// `factions/syndicate/units/laser_battery.md > Deploy (ability)`: the deployed type.
    LaserBatteryDeployed => syndicate::units::laser_battery::LASER_BATTERY_DEPLOYED,
    /// `factions/syndicate/units/subterranean_transport.md`, above ground
    SubterraneanTransport => syndicate::units::subterranean_transport::SUBTERRANEAN_TRANSPORT,
    /// `factions/syndicate/units/subterranean_transport.md > Burrow (ability)`: underground
    SubterraneanTransportBurrowed => syndicate::units::subterranean_transport::SUBTERRANEAN_TRANSPORT_BURROWED,
    /// `factions/syndicate/units/phantom.md`
    Phantom => syndicate::units::phantom::PHANTOM,
    /// `factions/syndicate/units/specter.md`
    Specter => syndicate::units::specter::SPECTER,
    /// `factions/syndicate/units/prism.md`
    Prism => syndicate::units::prism::PRISM,
    /// `factions/cults/units/pilgrim.md`
    Pilgrim => cults::units::pilgrim::PILGRIM,
    /// `factions/cults/units/bastion.md`
    Bastion => cults::units::bastion::BASTION,
    /// `factions/colonists/structures/exophysics_engine.md`
    ExophysicsEngine => colonists::structures::exophysics_engine::EXOPHYSICS_ENGINE,
    /// `factions/colonists/structures/fusion_core.md`
    FusionCore => colonists::structures::fusion_core::FUSION_CORE,
    /// `factions/colonists/structures/relay_array.md`
    RelayArray => colonists::structures::relay_array::RELAY_ARRAY,
    /// `factions/colonists/structures/navigation_spire.md`
    NavigationSpire => colonists::structures::navigation_spire::NAVIGATION_SPIRE,
    /// `factions/colonists/structures/psionic_amplifier.md`
    PsionicAmplifier => colonists::structures::psionic_amplifier::PSIONIC_AMPLIFIER,
    /// `factions/colonists/structures/structural_analyzer.md`
    StructuralAnalyzer => colonists::structures::structural_analyzer::STRUCTURAL_ANALYZER,
    /// `factions/colonists/units/slinger_missile.md`
    SlingerMissile => colonists::units::slinger_missile::SLINGER_MISSILE,
    /// `factions/colonists/units/slinger_rifle.md`
    SlingerRifle => colonists::units::slinger_rifle::SLINGER_RIFLE,
    /// `factions/colonists/structures/skysling.md`
    Skysling => colonists::structures::skysling::SKYSLING,
    /// `factions/colonists/units/observer.md`
    Observer => colonists::units::observer::OBSERVER,
    /// `factions/colonists/structures/heavy_portal.md`
    HeavyPortal => colonists::structures::heavy_portal::HEAVY_PORTAL,
    /// `factions/colonists/units/lancer.md`
    Lancer => colonists::units::lancer::LANCER,
    /// `factions/colonists/units/transporter.md`
    Transporter => colonists::units::transporter::TRANSPORTER,
    /// `factions/colonists/structures/plasma_turret.md`
    PlasmaTurret => colonists::structures::plasma_turret::PLASMA_TURRET,
    /// `factions/colonists/structures/star_portal.md`
    StarPortal => colonists::structures::star_portal::STAR_PORTAL,
    /// `factions/colonists/units/talon.md`
    Talon => colonists::units::talon::TALON,
    /// `factions/colonists/units/demolisher.md`
    Demolisher => colonists::units::demolisher::DEMOLISHER,
    /// `factions/colonists/units/warden.md`
    Warden => colonists::units::warden::WARDEN,
    /// `factions/colonists/units/shield_battery.md`
    ShieldBattery => colonists::units::shield_battery::SHIELD_BATTERY,
    /// `factions/colonists/units/psion.md`
    Psion => colonists::units::psion::PSION,
    /// `factions/colonists/units/carrier.md`
    Carrier => colonists::units::carrier::CARRIER,
}

/// The factions' own rules, each faction's from its root module (`defs/<faction>.rs`): the ruleset's `factions`. The
/// menus each faction's root module also holds are structure, and stay code.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FactionRules {
    pub gdo: GdoRules,
    pub syndicate: SyndicateRules,
    pub cults: CultsRules,
    pub colonists: ColonistsRules,
}

impl FactionRules {
    /// The built-in rules of every faction.
    pub const BUILTIN: FactionRules = FactionRules {
        gdo: gdo::BUILTIN,
        syndicate: syndicate::BUILTIN,
        cults: cults::BUILTIN,
        colonists: colonists::BUILTIN,
    };
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Category {
    Unit,
    Structure,
    /// `core/map.md > Resource`: indestructible, unowned, no vision.
    Resource,
    /// The GDO's mine (`factions/gdo/units/twister.md > Mines`): a category of its own, with a Silhouette and neither
    /// unit nor structure attributes.
    Mine,
}

/// The diameter of a light infantry unit's round Silhouette, su (`systems/units.md > Infantry by faction`). Its area is
/// the FullArmor reference, [`crate::combat::LIGHT_INFANTRY_AREA`] (`systems/units.md > FullArmor`).
pub const LIGHT_INFANTRY_DIAMETER: f32 = 27.0;

/// The diameter of a heavy infantry unit's round Silhouette, su (`systems/units.md > Infantry by faction`).
pub const HEAVY_INFANTRY_DIAMETER: f32 = 41.0;

/// The Silhouette of a light infantry unit (`systems/units.md > Infantry by faction`), and of a unit whose own doc
/// gives it the same circle.
pub const LIGHT_INFANTRY_SILHOUETTE: Footprint = Footprint::Round {
    diameter: LIGHT_INFANTRY_DIAMETER,
};

/// The Silhouette of a heavy infantry unit (`systems/units.md > Infantry by faction`).
pub const HEAVY_INFANTRY_SILHOUETTE: Footprint = Footprint::Round {
    diameter: HEAVY_INFANTRY_DIAMETER,
};

#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Footprint {
    /// Structures and resources: whole tiles, `w` wide and `h` tall in the default orientation (`Size - Height x
    /// Width`, given for the default orientation: `core/entities.md > Structure Type > Side lettering convention`).
    Tiles { w: u32, h: u32 },
    /// Units: silhouette rectangle in space units (`systems/units.md > Unit > Silhouette`).
    Silhouette { w: f32, h: f32 },
    /// Units: a round Silhouette, a circle `diameter` space units across (`systems/units.md > Infantry by faction`: a
    /// near-circle is a true circle, `shape::Shape::circle`). It is the same at every facing
    /// (`systems/units.md > UnitCollision > Silhouette Rotation`).
    Round { diameter: f32 },
    /// Units: an isosceles trapezoid Silhouette in space units (`systems/units.md > Unit > Silhouette`): `length` along
    /// its facing, `front` wide at its narrow end, which leads, and `rear` wide at the other, its centre the middle of
    /// the box around it. `outline` is its corners in its own frame, counter-clockwise: build it with
    /// [`Footprint::trapezoid`]. It turns with its unit's facing (`shape::Shape::silhouette`).
    Trapezoid {
        length: f32,
        front: f32,
        rear: f32,
        outline: [Vec2; 4],
    },
    /// Units: a near-ellipse Silhouette in space units (`systems/units.md > Unit > Silhouette`): `length` along its
    /// facing, `width` across it. `outline` is the polygon of [`OVAL_VERTICES`] vertices on the ellipse in its own
    /// frame, counter-clockwise: build it with [`Footprint::oval`]. It turns with its unit's facing.
    Oval {
        length: f32,
        width: f32,
        outline: [Vec2; OVAL_VERTICES],
    },
    /// Units: a rectangle with rounded corners in space units (`systems/units.md > Unit > Silhouette`): `length` along
    /// its facing, `width` across it, each corner a quarter circle of `radius`. `outline` is its
    /// [`ROUNDED_RECT_VERTICES`] vertices in its own frame, counter-clockwise: build it with
    /// [`Footprint::rounded_rect`]. It turns with its unit's facing.
    RoundedRect {
        length: f32,
        width: f32,
        radius: f32,
        outline: [Vec2; ROUNDED_RECT_VERTICES],
    },
    /// Units: an isosceles trapezoid Silhouette with rounded corners in space units (`systems/units.md > Unit >
    /// Silhouette`): [`Footprint::Trapezoid`]'s trapezoid with each corner an arc of `radius` tangent to its two edges.
    /// `outline` is its [`ROUNDED_TRAPEZOID_VERTICES`] vertices in its own frame, counter-clockwise: build it with
    /// [`Footprint::rounded_trapezoid`]. It turns with its unit's facing.
    RoundedTrapezoid {
        length: f32,
        front: f32,
        rear: f32,
        radius: f32,
        outline: [Vec2; ROUNDED_TRAPEZOID_VERTICES],
    },
    /// Units: a square Silhouette `side` space units across, turned 45° to its unit's facing so that a corner leads
    /// (`systems/units.md > Unit > Silhouette`): `side × √2` along its facing and across it. `outline` is its corners
    /// in its own frame, counter-clockwise: build it with [`Footprint::diamond`]. It turns with its unit's facing.
    Diamond { side: f32, outline: [Vec2; 4] },
}

/// How many vertices a rounded rectangle's polygon has ([`Footprint::rounded_rect`]): one every 15° round each of its
/// four corners, the two ends of each quarter circle included.
pub const ROUNDED_RECT_VERTICES: usize = 28;

/// How many vertices a rounded trapezoid's polygon has ([`Footprint::rounded_trapezoid`]): round each corner's arc, one
/// at every multiple of 15° of its direction from the arc's centre and one at each end of the arc: seven round a front
/// corner, eight round a rear one.
pub const ROUNDED_TRAPEZOID_VERTICES: usize = 30;

/// How many vertices a near-ellipse Silhouette's polygon has ([`Footprint::oval`]): one every 15° round the ellipse,
/// two of them on each axis, so that its length and its width are the ellipse's.
pub const OVAL_VERTICES: usize = 24;

/// The cosines of 0°, 15°, …, 90°: in pairs, a quarter of the unit circle's points that a near-ellipse's vertices
/// scale ([`Footprint::oval`]). Literals (`cos 15° = (√6 + √2) / 4`, `cos 30° = √3 / 2`), so that a def builds its
/// vertices in a `const`, the same on every machine.
const QUARTER_CIRCLE: [f32; 7] = [
    1.0,
    0.965_925_8,
    0.866_025_4,
    core::f32::consts::FRAC_1_SQRT_2,
    0.5,
    0.258_819_04,
    0.0,
];

impl Footprint {
    /// The square Silhouette `side` across turned 45°, a corner leading ([`Footprint::Diamond`]): its corners from
    /// the leading one, counter-clockwise, each [`Footprint::diamond_half`] from its centre.
    pub const fn diamond(side: f32) -> Self {
        let r = Self::diamond_half(side);
        Self::Diamond {
            side,
            outline: [
                Vec2::new(r, 0.0),
                Vec2::new(0.0, r),
                Vec2::new(-r, 0.0),
                Vec2::new(0.0, -r),
            ],
        }
    }

    /// How far the corners of a square `side` across, turned 45° ([`Footprint::diamond`]), are from its centre: half
    /// its diagonal, rounded up to a 256th of a space unit. The box round the diamond, that far each way, then adds to
    /// and from tile coordinates without rounding, so that a box put touching an edge (a doorway's, a tile's) is clear
    /// of it and not a rounding inside; the diamond is larger by a thousandth of a space unit or two.
    pub const fn diamond_half(side: f32) -> f32 {
        (side * core::f32::consts::FRAC_1_SQRT_2 * 256.0).ceil() / 256.0
    }

    /// The trapezoid Silhouette `length` long, `front` wide at its front end and `rear` at its rear
    /// ([`Footprint::Trapezoid`]): its corners from its rear right, counter-clockwise, half its length each way along
    /// its facing.
    pub const fn trapezoid(length: f32, front: f32, rear: f32) -> Self {
        let (x, front_y, rear_y) = (length / 2.0, front / 2.0, rear / 2.0);
        Self::Trapezoid {
            length,
            front,
            rear,
            outline: [
                Vec2::new(-x, -rear_y),
                Vec2::new(x, -front_y),
                Vec2::new(x, front_y),
                Vec2::new(-x, rear_y),
            ],
        }
    }

    /// The near-ellipse Silhouette `length` long and `width` wide ([`Footprint::Oval`]): the [`OVAL_VERTICES`] points
    /// of the ellipse every 15° round it from its front, counter-clockwise, each the unit circle's point at that angle
    /// scaled by half the length along the facing and half the width across it.
    pub const fn oval(length: f32, width: f32) -> Self {
        let (a, b) = (length / 2.0, width / 2.0);
        let mut outline = [Vec2::ZERO; OVAL_VERTICES];
        let mut k = 0;
        while k < OVAL_VERTICES {
            let (cos, sin) = (QUARTER_CIRCLE[k % 6], QUARTER_CIRCLE[6 - k % 6]);
            // The point `k % 6` steps into its quarter of the circle, turned by `k / 6` quarter turns.
            let (x, y) = match k / 6 {
                0 => (cos, sin),
                1 => (-sin, cos),
                2 => (-cos, -sin),
                _ => (sin, -cos),
            };
            outline[k] = Vec2::new(x * a, y * b);
            k += 1;
        }
        Self::Oval { length, width, outline }
    }

    /// The rounded rectangle Silhouette `length` long and `width` wide, its corners quarter circles of `radius`
    /// ([`Footprint::RoundedRect`]): the [`ROUNDED_RECT_VERTICES`] points counter-clockwise from its front right, each
    /// corner's seven a vertex every 15° round the corner's centre, from 0° to 90° of its quarter (as the oval's).
    pub const fn rounded_rect(length: f32, width: f32, radius: f32) -> Self {
        let (a, b) = (length / 2.0 - radius, width / 2.0 - radius);
        let mut outline = [Vec2::ZERO; ROUNDED_RECT_VERTICES];
        let mut k = 0;
        while k < ROUNDED_RECT_VERTICES {
            let (cos, sin) = (QUARTER_CIRCLE[k % 7], QUARTER_CIRCLE[6 - k % 7]);
            // The point `k % 7` steps into its corner's quarter, turned by `k / 7` quarter turns, about its centre.
            let (x, y, cx, cy) = match k / 7 {
                0 => (cos, sin, a, b),
                1 => (-sin, cos, -a, b),
                2 => (-cos, -sin, -a, -b),
                _ => (sin, -cos, a, -b),
            };
            outline[k] = Vec2::new(cx + x * radius, cy + y * radius);
            k += 1;
        }
        Self::RoundedRect {
            length,
            width,
            radius,
            outline,
        }
    }

    /// The trapezoid Silhouette `length` long, `front` wide at its front end and `rear` at its rear
    /// ([`Footprint::trapezoid`]), each corner rounded to an arc of `radius` tangent to its two edges, its centre
    /// `radius` in from both ([`Footprint::RoundedTrapezoid`]): the [`ROUNDED_TRAPEZOID_VERTICES`] points
    /// counter-clockwise from its front right, as the rounded rectangle's, each arc's a vertex wherever its direction
    /// from the arc's centre is a multiple of 15° and one at each of its ends, where it meets an edge. Its front is
    /// narrower than its rear and its sides slant less than 15°, so that each arc has as many vertices as the others of
    /// its end; its corners leave a straight part of each edge.
    pub const fn rounded_trapezoid(length: f32, front: f32, rear: f32, radius: f32) -> Self {
        let (half, front_y, rear_y) = (length / 2.0, front / 2.0, rear / 2.0);
        let spread = rear_y - front_y;
        // A side's length: the root of its square by four Newton steps from the length, which this slant keeps within
        // 4% of it.
        let square = length * length + spread * spread;
        let mut side = length;
        let mut step = 0;
        while step < 4 {
            side = (side + square / side) / 2.0;
            step += 1;
        }
        // The right side's outward normal: the sine and the cosine of its slant.
        let (sin, cos) = (spread / side, length / side);
        assert!(
            spread > 0.0 && sin < QUARTER_CIRCLE[5],
            "a rounded trapezoid's front is narrower than its rear, its sides slanting less than 15°"
        );
        // The arcs' centres, `radius` in from both edges of their corners: `along` ahead of the middle or behind it,
        // and `front_across` across it at the front, `rear_across` at the rear.
        let along = half - radius;
        let front_across = front_y - radius * (1.0 - sin) / cos;
        let rear_across = rear_y - radius * (1.0 + sin) / cos;
        assert!(
            along > 0.0 && front_across > 0.0 && rear_across > 0.0,
            "a rounded trapezoid's corners leave a straight part of each edge"
        );
        let mut outline = [Vec2::ZERO; ROUNDED_TRAPEZOID_VERTICES];
        let mut k = 0;
        while k < ROUNDED_TRAPEZOID_VERTICES / 2 {
            // The right half from the front: round the front corner's arc to the side's normal, then round the rear
            // corner's from it. The left half mirrors it, from the rear.
            let (centre, (x, y)) = match k {
                0..6 => (
                    Vec2::new(along, front_across),
                    (QUARTER_CIRCLE[k], QUARTER_CIRCLE[6 - k]),
                ),
                6 => (Vec2::new(along, front_across), (sin, cos)),
                7 => (Vec2::new(-along, rear_across), (sin, cos)),
                _ => (
                    Vec2::new(-along, rear_across),
                    (-QUARTER_CIRCLE[14 - k], QUARTER_CIRCLE[k - 8]),
                ),
            };
            let (vx, vy) = (centre.x + x * radius, centre.y + y * radius);
            outline[k] = Vec2::new(vx, vy);
            outline[ROUNDED_TRAPEZOID_VERTICES - 1 - k] = Vec2::new(vx, -vy);
            k += 1;
        }
        Self::RoundedTrapezoid {
            length,
            front,
            rear,
            radius,
            outline,
        }
    }
}

/// A name in the defs, `&'static str`. Spelt so that serde's derive doesn't borrow it from the text a def is read from,
/// as it does with every field it sees spelt `&str`: [`leak::str`] reads it instead.
pub(crate) type StaticStr = &'static str;

/// Attributes shared by every object type (`core/entities.md > Object Type`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ObjectDef {
    pub kind: ObjectKind,
    #[serde(deserialize_with = "leak::str")]
    pub name: StaticStr,
    pub faction: Option<Faction>,
    /// The design's Entity Type.
    pub category: Category,
    /// The design's Size (structures, in grid units: the tiles) or Silhouette (units, in space units).
    pub footprint: Footprint,
    /// `core/entities.md > Object Type`.
    pub selectable: bool,
    pub destructible: bool,
    pub groupable: bool,
    /// Grid units. 0 = provides no vision.
    pub sight_range: f32,
    /// `None` for indestructible types.
    pub max_hp: Option<f32>,
    /// `systems/combat.md > Shields > MaxShields`: `Some` for exactly the Colonists types. The current Shields, within it, are `Object::shields`
    /// (`crate::shields`).
    pub max_shields: Option<f32>,
    /// PointArmor and FullArmor, which units and structures have alike; none for map resources.
    pub armor: Armor,
    /// The research line whose levels raise its armour (`core/tech_and_research.md > Research > Shared Rules`;
    /// `factions/gdo/structures/arsenal.md > Research > Field Armor`), applied where a hit meets it
    /// (`Object::armor_with`). `None` for a type that follows no line. Optional in files.
    #[serde(default)]
    pub armor_upgrade: Option<ArmorUpgrade>,
    /// Every footprint tile must be flat (`core/map.md > Elevation > Structures only on flat terrain`, `core/map.md >
    /// Map resources only on flat terrain`).
    pub needs_flat_ground: bool,
    /// Units only: their base, movement, attack and abilities (`systems/units.md > Unit`).
    pub unit: Option<UnitDef>,
    /// Structures only: their symmetry, BuildRadiusExtension and Power (`core/entities.md > Structure Type`).
    pub structure: Option<StructureDef>,
    /// The per-object values newly placed objects of the type get (`core/map_editor.md > Per-object Resource
    /// Values`; the map editor, debug spawns: `SpawnSettings::defaults`): the map resources'; `None` for the types
    /// without such values.
    pub default_settings: Option<SpawnSettings>,
    /// Its energy pool, which its spells spend: the Disciple's (`factions/cults/units/disciple.md > Energy`); `None`
    /// for the types without one. A unit's or a structure's alike, as `max_shields`. The current energy is
    /// `Object::energy` (`crate::energy`). Optional in files.
    #[serde(default)]
    pub energy: Option<PoolDef>,
    /// What it does as a mine, a Deployed object (`systems/mechanics/spawned_objects.md > Deployed object`,
    /// `crate::combat::mines`): the GDO's mine's; `None` for every other type.
    pub mine: Option<MineDef>,
    /// The units it holds inside, a building's or a vehicle's (`HoldDef`; `crate::holding`, `crate::carry`): its doors,
    /// how they fire from it, and what becomes of them when it is destroyed. `None` for a type that holds none.
    pub hold: Option<HoldDef>,
    /// Hidden from every player but its owner for as long as it lives, by its type alone (`crate::vision::Hiding`;
    /// `systems/mechanics/stealth_and_detection.md > Hidden`, `factions/colonists/units/observer.md > Stealth and
    /// detection`).
    pub always_invisible: bool,
    /// Grid units, from its centre to a hidden object's edge, as sight (`core/vision.md > Visible`): it reveals the
    /// hidden enemy objects within it to its owner (`crate::vision::detection`; `systems/mechanics/
    /// stealth_and_detection.md > Detection`). 0 = no detector. A detector is a sight source too: its DetectionRadius is
    /// within its SightRange (`factions/colonists/units/observer.md > Stealth and detection`).
    pub detection_radius: f32,
    /// Its DetectionRadius is its SightRange as its eye has it, research and buffs included, in place of
    /// `detection_radius` (`crate::vision::detection::radius`; `factions/syndicate/units/prism.md > Detector`).
    /// Optional in files.
    #[serde(default)]
    pub detects_to_sight: bool,
    /// Its cast source's CastArc, radians in all, centred on its facing (`systems/mechanics/energy_and_effects.md >
    /// Cast source (like a turret)`): one aimed beyond it is an order, which turns the caster first (`sim/cast_on.rs`).
    /// A full turn ([`crate::math::TAU`]) for a caster that never turns to cast, and for every type that casts nothing.
    pub cast_arc: f32,
}

impl ObjectDef {
    /// A building's doors for the units it holds (`HoldDef::doors`): `None` for a type that holds none, or a vehicle.
    pub fn doors(&self) -> Option<&HoldsDef> {
        self.hold.as_ref()?.doors.as_ref()
    }

    /// How the units it holds fire from it (`HoldDef::fire`): `None` for a type whose units don't.
    pub fn occupants_fire(&self) -> Option<&OccupantFire> {
        self.hold.as_ref()?.fire.as_ref()
    }
}

/// A mine's def (`ObjectDef::mine`, `crate::combat::mines`): how it is laid, what sets it off and its blast.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MineDef {
    /// How long its layer stands still to lay it, frames (`OrderKind::LayMine`).
    pub lay_frames: u32,
    /// How near an enemy unit's shape comes to its centre to set it off, space units.
    pub trigger_radius: f32,
    /// From its trigger to its blast, frames.
    pub delay: u32,
    /// Its blast's Damage, the total over the circle (`systems/combat.md > AoEDamage`).
    pub damage: f32,
    /// Its blast's AoERadius, space units.
    pub radius: f32,
    /// The bases of the units that pass over it without setting it off.
    #[serde(deserialize_with = "crate::defs::leak::slice")]
    pub passed_by: &'static [crate::defs::units::UnitBase],
}

/// An object type's armour: `systems/units.md > Unit > PointArmor` for units, and the same attribute in each structure
/// type's stat block. Its FullArmor follows from it and the object's area (`systems/units.md > FullArmor`;
/// `crate::combat::full_armor`), and is never listed.
#[derive(Copy, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Armor {
    /// Taken off each single-target hit (`systems/combat.md > SingleTargetDamage`), and off area damage in proportion
    /// to the area hit (`systems/combat.md > AoEDamage`, `crate::combat::full_armor`).
    pub point: f32,
}

impl Armor {
    /// No armour: map resources, which are indestructible anyway.
    pub const NONE: Armor = Armor { point: 0.0 };
}

/// The research line an object type's armour follows ([`ObjectDef::armor_upgrade`]): each completed level of `line`
/// adds `per_level` to its PointArmor (`factions/gdo/structures/arsenal.md > Research > Costs`), and so to its
/// FullArmor in proportion (`systems/units.md > FullArmor`).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ArmorUpgrade {
    pub line: ResearchLine,
    /// PointArmor per completed level; not negative (`Ruleset::check`).
    pub per_level: Armor,
}

/// A pool, in points, as the design gives them (`systems/mechanics/energy_and_effects.md > Energy pools`,
/// `systems/mechanics/energy_and_effects.md > Drain toggle`): an object type's energy pool (`ObjectDef::energy`;
/// `factions/cults/units/disciple.md > Placeholder stats`) or a unit's tank (`TankDef::pool`). The sim counts it in
/// integers (`crate::pool`), each number here converting exactly.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PoolDef {
    /// Its maximum: MaxEnergy, or a tank's capacity.
    pub max: f32,
    /// What an object of the type has as it comes into the game, or becomes of the type.
    pub start: PoolStart,
    /// How it refills.
    pub refill: Refill,
    /// The least it holds for a toggle to switch on with: 0 for any at all (a tank's; `crate::patches`). 0 for an
    /// energy pool, whose spells each need their own (`SpellDef::needs`).
    pub min: f32,
}

/// What a pool holds as its object comes into the game (`PoolDef::start`).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum PoolStart {
    /// So many points: an energy pool's start.
    At(f32),
    /// Its maximum: a tank that starts full.
    Full,
    /// None: a tank that starts empty.
    Empty,
}

/// How a pool refills, every tick, up to its maximum (`crate::pool::regenerate`).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Refill {
    /// So many points a second: the Disciple's (`factions/cults/units/disciple.md > Energy`).
    PerSecond(f32),
    /// So many points a second for each unit inside the structure, none with none inside: the Shrine's, per Recruit
    /// (`factions/cults/structures/shrine.md > Energy`).
    PerUnitInside(f32),
    /// So many points a second while a service of its owner's network serves it, else none: a Vault's, in the Tunnel
    /// Network, of a tank (`network::services`).
    Service(f32),
}

impl ObjectDef {
    /// A unit's Silhouette, space units (`systems/units.md > Unit > Silhouette`): for a trapezoid (its corners rounded
    /// or not) or a near-ellipse, the box around it, its length by its greatest width; for a round one, the square
    /// around it; for a turned square, the box around it going straight, its diagonal both ways. `None` for
    /// tile-based types.
    pub fn silhouette(&self) -> Option<Vec2> {
        match self.footprint {
            Footprint::Silhouette { w, h } => Some(Vec2::new(w, h)),
            Footprint::Round { diameter } => Some(Vec2::splat(diameter)),
            Footprint::Trapezoid {
                length, front, rear, ..
            }
            | Footprint::RoundedTrapezoid {
                length, front, rear, ..
            } => Some(Vec2::new(length, front.max(rear))),
            Footprint::Oval { length, width, .. } | Footprint::RoundedRect { length, width, .. } => {
                Some(Vec2::new(length, width))
            }
            Footprint::Diamond { outline, .. } => Some(Vec2::splat(2.0 * outline[0].x)),
            Footprint::Tiles { .. } => None,
        }
    }

    /// Its Silhouette's longer side, space units: [`ObjectDef::silhouette`]'s, but a turned square's own side, not the
    /// box around it (`systems/units.md > Air Collision > SeparationRadius` counts from it). `None` for tile-based
    /// types.
    pub fn longer_side(&self) -> Option<f32> {
        match self.footprint {
            Footprint::Diamond { side, .. } => Some(side),
            _ => self.silhouette().map(|silhouette| silhouette.max_element()),
        }
    }

    /// A round Silhouette's radius, space units ([`Footprint::Round`]); `None` for any other footprint.
    pub fn radius(&self) -> Option<f32> {
        match self.footprint {
            Footprint::Round { diameter } => Some(diameter / 2.0),
            Footprint::Tiles { .. }
            | Footprint::Silhouette { .. }
            | Footprint::Trapezoid { .. }
            | Footprint::Oval { .. }
            | Footprint::RoundedRect { .. }
            | Footprint::RoundedTrapezoid { .. }
            | Footprint::Diamond { .. } => None,
        }
    }

    /// A polygon Silhouette's vertices in its own frame (`x` along its unit's facing), counter-clockwise: a
    /// trapezoid's (its corners rounded or not), a near-ellipse's, a rounded rectangle's or a turned square's. `None`
    /// for a rectangle, a circle and tile-based types.
    pub fn outline(&self) -> Option<&[Vec2]> {
        match &self.footprint {
            Footprint::Trapezoid { outline, .. } => Some(outline),
            Footprint::Oval { outline, .. } => Some(outline),
            Footprint::RoundedRect { outline, .. } => Some(outline),
            Footprint::RoundedTrapezoid { outline, .. } => Some(outline),
            Footprint::Diamond { outline, .. } => Some(outline),
            Footprint::Tiles { .. } | Footprint::Silhouette { .. } | Footprint::Round { .. } => None,
        }
    }

    /// Its area, su², from which its FullArmor follows (`systems/units.md > FullArmor`, `crate::combat::full_armor`):
    /// its whole tiles, a rectangle's sides, a circle's `π r²`, a near-ellipse's exact area (`π` × half its length ×
    /// half its width, not its polygon's), a trapezoid's length by its mean width, a turned square's side squared, and
    /// a rounded rectangle's or a rounded trapezoid's polygon by its vertices (the shoelace formula, as
    /// `shape::Shape::area`).
    pub fn area(&self) -> f32 {
        match self.footprint {
            Footprint::Tiles { w, h } => (w * h) as f32 * (crate::units::SU_PER_GU * crate::units::SU_PER_GU),
            Footprint::Silhouette { w, h } => w * h,
            Footprint::Diamond { side, .. } => side * side,
            Footprint::Round { diameter } => crate::math::PI * (diameter / 2.0) * (diameter / 2.0),
            Footprint::Oval { length, width, .. } => crate::math::PI * (length / 2.0) * (width / 2.0),
            Footprint::Trapezoid {
                length, front, rear, ..
            } => length * (front + rear) / 2.0,
            Footprint::RoundedRect { .. } | Footprint::RoundedTrapezoid { .. } => {
                let outline = self.outline().unwrap_or_default();
                let next = (outline.iter().cycle()).skip(1);
                (outline.iter().zip(next)).map(|(a, b)| a.perp_dot(*b)).sum::<f32>() / 2.0
            }
        }
    }

    /// Half a unit's Silhouette (`docs/movement.md > 3`): half its length and half its width, its collision box facing
    /// east; one that turns with the facing ([`ObjectDef::silhouette_turns`]) lies along the unit's facing
    /// (`shape::Shape::silhouette`); a round one's is its radius, both ways. `None` for tile-based types.
    pub fn half_extents(&self) -> Option<Vec2> {
        self.silhouette().map(|s| s / 2.0)
    }

    /// Whether its Silhouette turns with its unit's facing (`systems/units.md > UnitCollision > Silhouette Rotation`):
    /// a Silhouette that isn't square, its length along the facing, a trapezoid, a near-ellipse and a turned square. A
    /// square one stays axis-aligned (`docs/movement.md` gap G6), and a round one is the same at every facing.
    pub fn silhouette_turns(&self) -> bool {
        match self.footprint {
            Footprint::Silhouette { w, h } => w != h,
            Footprint::Trapezoid { .. }
            | Footprint::Oval { .. }
            | Footprint::RoundedRect { .. }
            | Footprint::RoundedTrapezoid { .. }
            | Footprint::Diamond { .. } => true,
            Footprint::Tiles { .. } | Footprint::Round { .. } => false,
        }
    }

    /// Whether its Silhouette is a square turned 45° to its facing, a corner leading ([`Footprint::Diamond`]): the
    /// box around it is twice its area, so the client draws and picks the diamond itself.
    pub fn corner_first(&self) -> bool {
        matches!(self.footprint, Footprint::Diamond { .. })
    }

    /// A tile-based type's size in the default orientation, `(w, h)` tiles; `None` for units.
    pub fn tile_size(&self) -> Option<(u32, u32)> {
        match self.footprint {
            Footprint::Tiles { w, h } => Some((w, h)),
            Footprint::Silhouette { .. }
            | Footprint::Round { .. }
            | Footprint::Trapezoid { .. }
            | Footprint::Oval { .. }
            | Footprint::RoundedRect { .. }
            | Footprint::RoundedTrapezoid { .. }
            | Footprint::Diamond { .. } => None,
        }
    }
}

impl ObjectKind {
    /// Whether the footprints of objects of `self` and `other` may cover the same tiles. The pairs are those of
    /// `StructureDef::onto`, either way (`factions/gdo/economy.md > ExtractionPlate`; `core/entities.md > Placement
    /// Validation > Direct Placement`, `core/entities.md > All placement methods`). A patch holds one plate at most.
    /// Units have no footprint: this is about tile-based objects only.
    pub fn may_overlap(self, other: ObjectKind) -> bool {
        let onto = |kind: ObjectKind| kind.def().structure.as_ref().and_then(|s| s.onto);
        onto(self) == Some(other) || onto(other) == Some(self)
    }
}

#[cfg(test)]
mod tests;
