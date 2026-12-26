//! Unit type definitions — `systems/units.md`, `systems/combat.md > AttackAttributes`.
//!
//! [`UnitBase`] has one static [`UnitBaseDef`] per base (`systems/units.md > UnitBase`, [`bases`]). A unit type's own
//! numbers are a [`UnitDef`] on its `ObjectDef` (`ObjectDef::unit`): its base, the attributes of the base's movement
//! model, its turret and attack; its armour is on the `ObjectDef` itself (`ObjectDef::armor`), as structures have
//! armour too. The faction modules (`defs/gdo.rs`, …) hold the unit types themselves. A unit's attack is in [`attack`],
//! what a worker gathers and a repairer repairs in [`worker`]; this module re-exports both.
//!
//! Units of measure follow `core/scale.md`: speeds in space units per tick, accelerations in space units per tick²,
//! turn rates in radians per tick, ranges in grid units, durations in ticks (the design's "frames").

mod attack;
mod bases;
mod movement_attrs;
mod tanks;
mod worker;

pub use attack::{
    AttackAttrs, AttackType, BlastDomain, Falloff, FullyConnectedSubtype, MELEE_CONTACT_GU, RampDef, SurgeDef,
    TargetDomain, TargetLockDef, TargetType, WeaponUpgrade,
};
pub use bases::{ContactStep, Domain, MovementModel, UnitBase, UnitBaseDef};
pub use movement_attrs::{
    DEFAULT_SPIN_FACTOR, DEFAULT_STRIDE_CYCLE, DEFAULT_STRIDE_PATTERN, MAX_STRIDE_PARTS, MovementAttrs, ReverseSpeed,
    STRIDE_STEP_GRAIN, StridePattern,
};
pub use tanks::{FieldDef, FieldKind, PatchKind, SlowDef, TankDef, ToggleDef};
pub use worker::{DropOffChoice, LoadDef, Nearest, RepairDef, RepairPayment, RepairTargets, Resource, WorkerDef};

use serde::{Deserialize, Serialize};

use super::{MirageDef, ObjectKind, Recipe, ShroudDef, SpellDef, SupplyChopperDef};
use crate::nav::NavClass;

/// `systems/units.md > TurretAttributes`; see `UnitBaseDef::can_have_turret`.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TurretAttrs {
    /// `systems/units.md > TurnAngle`: the full arc, radians, at most a full turn.
    pub turn_angle: f32,
    /// `systems/units.md > TurnRate`, radians per tick.
    pub turn_rate: f32,
}

/// `systems/mechanics/modes.md > Archetype: Toggle (a mode switch)`: a unit with two forms, a type each, that a press
/// switches between, the same on both of its types (`crate::toggle`): the Peacekeeper's Riot Shield and the
/// Legionnaires' Weapon Conversion.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ModeToggleDef {
    /// The unit's two forms, a type each: the Peacekeeper and the Peacekeeper (Shielded), its shield down and up; the
    /// Sabre and the Rifle Legionnaire.
    pub forms: [ObjectKind; 2],
    /// How long a switch takes, either way, ticks (`factions/gdo/units/peacekeeper.md > Toggle time`,
    /// `factions/colonists/units/weapon_conversion.md > Convert Command`).
    pub ticks: u32,
    /// What a press mid-switch does (`systems/mechanics/modes.md > Archetype: Toggle (a mode switch)`).
    pub mid_switch: MidSwitch,
    /// The commands that press it.
    pub command: ToggleCommand,
    /// What the unit may do between its forms (`systems/mechanics/modes.md > Archetype: Toggle (a mode switch)`).
    pub between: Between,
    /// What each of `forms` allows once the unit is all the way in it, its type being that form.
    pub at: [FormAllows; 2],
    /// Whether each form's weapon keeps its own reload through a switch (`crate::kept_reloads`), as the Slinger's do
    /// (`factions/colonists/units/weapon_conversion.md > Slinger (Missile ↔ Rifle)`): a reload under way as the
    /// switch starts keeps running while the weapon is away. Otherwise the new weapon starts ready
    /// (`factions/colonists/units/weapon_conversion.md > Orders are kept`). Only a switch that runs to its end
    /// changes the weapon.
    pub keeps_reloads: bool,
    /// Its Tech gate (`core/tech_and_research.md > Tech Gates`), if it has one: the technology its owner must have
    /// for a press toward its second form, `forms[1]` (a raise of the Riot Shield, a Convert from the first form),
    /// checked at each press (`Sim::check_ability`). A press toward the first form is never gated, so a unit can always
    /// leave the gated form.
    pub gate: Option<crate::defs::Tech>,
}

/// What a press mid-switch does (`ModeToggleDef::mid_switch`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MidSwitch {
    /// The switch reverses from the point it has reached (`factions/gdo/units/peacekeeper.md > Riot Shield`).
    Reverse,
    /// The switch under way runs to its end, then the unit switches back
    /// (`factions/colonists/units/weapon_conversion.md > Completion`).
    FinishThenBack,
}

/// The commands that press a toggle (`ModeToggleDef::command`; `crate::Ability`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ToggleCommand {
    /// One command per form, which asks for that form: Raise Shield and Lower Shield (`Ability::RiotShield`).
    PerForm,
    /// One command that flips the target form: Convert (`Ability::Convert`).
    Flip,
}

/// What a unit may do between its forms (`ModeToggleDef::between`): from a press until it is all the way in its type's
/// form.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Between {
    /// How it moves while a switch is under way.
    pub speed: BetweenSpeed,
    /// Incoming damage is multiplied by this, before armour (`systems/combat.md > DamageModifierOrder`, step 1).
    pub damage_factor: f32,
    /// Whether it picks and keeps targets (`crate::toggle::allows_attack`); one that holds still fires at none.
    pub engages: bool,
}

/// How a unit moves while a switch is under way (`Between::speed`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BetweenSpeed {
    /// It holds still: it neither moves nor turns nor fires (`crate::toggle::holds_still`).
    Still,
    /// It moves at this type's MaxSpeed.
    Of(ObjectKind),
}

/// What a form allows once a unit is all the way in it (`ModeToggleDef::at`).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FormAllows {
    /// Incoming damage is multiplied by this, before armour (`systems/combat.md > DamageModifierOrder`, step 1).
    pub damage_factor: f32,
    /// Whether it attacks, and takes Attack orders (`crate::toggle::takes_attack_orders`).
    pub attacks: bool,
}

impl FormAllows {
    /// A form that changes nothing.
    pub const PLAIN: FormAllows = FormAllows {
        damage_factor: 1.0,
        attacks: true,
    };
}

/// A unit type's own attributes (`systems/units.md > Unit`); the attributes every object type has are on its
/// `ObjectDef`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UnitDef {
    /// `systems/units.md > UnitBase`.
    pub base: UnitBase,
    /// `systems/units.md > UnitBaseAttributes[UnitBase]`: the attributes of the base's movement model.
    pub movement: MovementAttrs,
    /// `systems/units.md > LightInfantry > RuggedTerrainDefenseBonus`: the fraction of damage taken off on Rugged
    /// tiles. Light infantry only.
    pub rugged_terrain_defense_bonus: Option<f32>,
    /// `systems/units.md > TurretAttributes[UnitBase]`: `None` without a turret. A unit with one and no attack casts
    /// from it (`crate::cast_source`).
    pub turret: Option<TurretAttrs>,
    /// `systems/units.md > AttackAttributes`.
    pub attack: Option<AttackAttrs>,
    /// `factions/gdo/overview.md > Unit Control`, a unit's `UnitControlCost`. A Cults unit's cost is the Recruits
    /// consumed to produce it (`factions/cults/structures/recruitment_hall.md > Unit Control Tracking`).
    pub unit_control_cost: Option<u32>,
    /// `factions/syndicate/tunnels.md`, a unit's `TunnelSpaceCost`: Syndicate units only.
    pub tunnel_space_cost: Option<u32>,
    /// `factions/colonists/units/README.md`, a unit's `BeaconCapacityCost` (`factions/colonists/overview.md > Beacon
    /// Capacity`): Colonists units only.
    pub beacon_capacity_cost: Option<u32>,
    /// `systems/mechanics/modes.md > Archetype: Toggle (a mode switch)`: the two forms it switches between, for a
    /// unit that has another form (`crate::toggle`).
    pub mode_toggle: Option<ModeToggleDef>,
    /// `factions/colonists/units/drone.md > Deploying`: what it deploys into, in place, for a unit that deploys
    /// (`crate::deploy`): the structure, the frames it takes, and its cost.
    pub deploy: Option<Recipe>,
    /// `factions/colonists/units/drone.md > Gathering`: `None` for units that gather nothing.
    pub worker: Option<WorkerDef>,
    /// `factions/cults/augmentation.md > Eligibility`. `None` for every other type: a unit whose kind changes to one
    /// loses its Augmentations (`Sim::change_kind`). What they do: `crate::augmentation`.
    #[serde(default)]
    pub augmentable: Option<Augmentable>,
    /// What it repairs (`crate::hp_restoration::repair`): the Recruit and the Field Engineer their owner's buildings and vehicles, the
    /// Agent its owner's Tunnels and Laser Turrets. `None` for a type that repairs nothing. A unit's, not a worker's:
    /// the Field Engineer repairs but gathers nothing (`factions/gdo/units/field_engineer.md > Abilities`). Optional in
    /// files: none.
    #[serde(default)]
    pub repairs: Option<RepairDef>,
    /// The spells it casts on its energy pool (`ObjectDef::energy`, `crate::energy`), in its panel's order:
    /// the Disciple's Shroud (`factions/cults/units/disciple.md > Spells > Shroud`, `crate::shroud`). Empty for a type
    /// that casts none. Optional in files: none.
    #[serde(default, deserialize_with = "super::leak::slice")]
    pub spells: &'static [SpellDef],
    /// `systems/units.md > Air Collision > SeparationRadius` (`movement::air`). `None` for every other type.
    #[serde(default)]
    pub separation_radius: Option<f32>,
    /// Its Target Lock (`factions/gdo/units/rocketman.md > Target Lock`, `combat::target_lock`): the
    /// Rocketman's. `None` for every other type. Optional in files: none.
    #[serde(default)]
    pub target_lock: Option<TargetLockDef>,
    /// Its stock (`crate::stock`): the Drone Operator's drones. `None` for every other type.
    pub stock: Option<StockDef>,
    /// Its leash and battery, for a unit its launcher keeps on a leash (`crate::tether`): the operator's drone. `None`
    /// for every other type.
    pub tether: Option<TetherDef>,
    /// How long the unit takes to rise out of a Tier 3 Tunnel's air exit door, and to descend into its air entry door,
    /// ticks (`Mover::rise`, `orders::state::Enter::descent`): the Phantom's 16
    /// (`factions/syndicate/units/phantom.md > Placeholder stats`). 0 for every other type: an air unit with none comes
    /// out at once, and goes in once it is over the door.
    pub air_door_ticks: u32,
    /// Its ammo, for an aircraft that rearms at its Airfield (`crate::aircraft`;
    /// `factions/gdo/structures/airfield.md > Aircraft Support`): the Hornet's missiles. `None` for every other type,
    /// whose weapon never runs out.
    pub ammo: Option<AmmoDef>,
    /// Its deploy into its pair's other type, for a unit of a vehicle deploy pair (`crate::vehicle_deploy`): the
    /// Artillery Rig's two types (`factions/gdo/units/artillery_rig.md > Modes`), one row on each. `None` for every
    /// other type.
    pub vehicle_deploy: Option<VehicleDeploy>,
    /// Its tank and its drain toggles, for a unit that lays fields on the ground while a toggle is on
    /// (`crate::patches`): the Shadebringer's (`factions/syndicate/units/shadebringer.md > Charges and recharging`).
    /// `None` for every other type.
    pub tank: Option<TankDef>,
    /// Its part in the supply loop, for a Supply Chopper (`crate::supply_run`): it carries Supplies, and lands
    /// on Supply Towers and Supply Delivery Stations. `None` for every other type.
    pub supply_chopper: Option<SupplyChopperDef>,
    /// Its own Domain, in place of its base's (read through [`UnitDef::domain()`]): the Subterranean Transport's
    /// above-ground type (`systems/units.md > DrillUnit`; `factions/syndicate/units/subterranean_transport.md >
    /// Above-ground mode`). `None` for every other type, the burrowed one among them.
    pub domain: Option<Domain>,
    /// Whether its moves crush, in place of its base's `UnitBaseDef::crushes` (read through [`UnitDef::crushes()`]):
    /// the Transport's above-ground type (`factions/syndicate/units/subterranean_transport.md > Above-ground mode`).
    /// `None` for every other type.
    pub crushes: Option<bool>,
    /// Whether it yields, in place of its base's `UnitBaseDef::yields` (read through [`UnitDef::yields()`]): the
    /// Transport's above-ground type stands as a TrackedVehicle does: it doesn't yield and doesn't take the idle
    /// push-apart nudge. `None` for every other type, the burrowed Transport's among them.
    pub yields: Option<bool>,
    /// Its hold, for a carrier (`crate::carry`): the Subterranean Transport's, both of its types, whose passengers
    /// travel along inside it and stay aboard (`factions/syndicate/units/subterranean_transport.md > Entering the
    /// Tunnel Network loaded`). `None` for every other type.
    pub carries: Option<CarrierDef>,
    /// Whether it is a satellite: unmanned, so no Null Chamber buff (`network::services::manned`;
    /// `factions/syndicate/units/prism.md > Manned`), and seeing through smoke
    /// (`factions/syndicate/units/prism.md > Sight`). `false` for every type but the Prism.
    pub satellite: bool,
    /// Whether it never goes back into the Tunnel Network once out of it (`network::lets_in`;
    /// `factions/syndicate/units/prism.md > One way only`). `false` for every type but the Prism.
    pub one_way: bool,
    /// How long it unfolds after its rise out of the air exit door, ticks (`Mover::unfold`;
    /// `factions/syndicate/units/prism.md > Launch`), its orders held until it has unfolded. 0 for every type but the
    /// Prism.
    pub unfold_ticks: u32,
    /// Its thrusts (`crate::thrust`, `OrderKind::Thrust`; `factions/syndicate/units/prism.md > Movement`). `None` for
    /// every type but the Prism.
    pub thrust: Option<ThrustDef>,
    /// Its own landing and take-off times, for an aircraft that lands on a spot in them (`crate::landing`): the Supply
    /// Chopper's. `None` for every other type, the Airfield's aircraft among them, which land on its slots in the
    /// Airfield's times (`AirfieldDef::landing_ticks`).
    pub landing: Option<LandingDef>,
    /// Its relaying part, for a unit that relays its attack through its owner's Prisms (`crate::relay`;
    /// `factions/syndicate/units/laser_battery.md > Relay (ability, deployed only)`). `None` for every type but the
    /// Laser Battery (Deployed): only a deployed Laser Battery can relay.
    pub relaying: Option<RelayingDef>,
    /// Its relay part, for a unit that relays the relaying units' attack and is armed as a relay's target
    /// (`crate::relay`; `factions/syndicate/units/prism.md`). `None` for every type but the Prism.
    pub relay: Option<RelayDef>,
    /// The structures it builds on their sites with a Build order (`core/entities.md > Placement Validation >
    /// Worker-Built Structures`; `OrderKind::Build`, `crate::construction::site`), each of a type with a
    /// `StructureDef::site`: the Agent's Tunnel (`factions/syndicate/units/agent.md > Building`). A unit's, not a
    /// worker's: a unit may build and gather nothing. Empty for a unit that builds nothing so: the Drone deploys instead
    /// (`UnitDef::deploy`).
    #[serde(deserialize_with = "super::leak::slice")]
    pub builds: &'static [ObjectKind],
    /// Units of this type share a build. A Build order given to several of them is one order, paid once, and they
    /// build its one site together from outside it, each from its own spot beside the footprint
    /// (`factions/cults/economy.md > Build Command`; `factions/cults/units/recruit.md > Building`; `crate::spot_work`):
    /// the Recruit. A unit of another type builds alone, one to a Build, from inside its site (the Agent:
    /// `Reject::SeveralConstructors`). Optional in files: false.
    #[serde(default)]
    pub shares_builds: bool,
    /// `systems/mechanics/multiple_weapons.md`: a second weapon beside [`UnitDef::attack`], whose TargetDomain
    /// doesn't overlap the first's (`ruleset/check.rs`); `combat::weapons` holds it as `Weapons::second`. `None` for a
    /// unit with one weapon or none.
    pub second_attack: Option<AttackAttrs>,
    /// `systems/mechanics/shield_regeneration_aura.md`: a passive aura that speeds its owner's Shields' regeneration
    /// round the unit (`crate::regeneration_aura`), such as the Shield Battery's Regeneration Field. `None` for a unit
    /// without one.
    pub regeneration_aura: Option<RegenAuraDef>,
    /// `systems/mechanics/carrying.md > Hangar carrier`: the service a Hangar carrier gives its passengers aboard
    /// (`crate::service_aboard`), the Carrier's repair and charging. `None` for every other type; read only on a
    /// Hangar carrier (`carry::hangar`). Optional in files.
    #[serde(default)]
    pub service_aboard: Option<ServiceAboardDef>,
    /// `systems/mechanics/suicide_charge.md`: its suicide charge (`OrderKind::SuicideCharge`, `crate::suicide_charge`),
    /// the Seeker's and the Sparrow's Last Resort. `None` for every other type. Optional in files.
    #[serde(default)]
    pub suicide_charge: Option<SuicideChargeDef>,
    /// `factions/cults/units/hand_of_heaven.md > Payloads: Smite and Blight`: the payloads its missile toggles between
    /// (`Ability::Payload`, `crate::blight`), the Hand of Heaven's. `None` for every other type. Optional in files.
    #[serde(default)]
    pub payloads: Option<PayloadsDef>,
}

/// A missile's two payloads (`crate::blight`): Smite, its attack as it is, and Blight, which lays a blight patch over
/// a circle of its own round the landing spot in place of its blast.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PayloadsDef {
    /// The technology its owner needs to switch to Blight (`Reject::RequiresTech`).
    pub gate: super::Tech,
    /// What its Blight missile lays.
    pub blight: BlightDef,
}

/// A blight patch's parameters (`systems/mechanics/blight.md`; `crate::blight`).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BlightDef {
    /// The radius of the patch's circle, grid units: its own, whatever the attack's AoERadius.
    pub radius: f32,
    /// The patch's lifetime X, ticks from its landing (`systems/mechanics/blight.md > The patch`).
    pub lifetime: u32,
    /// What a poisoned object loses, and how often (`systems/mechanics/blight.md > Poisoned`).
    pub pulse: PoisonPulse,
}

/// A poison's ticks (`systems/mechanics/blight.md > Poisoned`; `crate::blight::poison`): `damage` HP straight from a
/// poisoned object's HP every `every` ticks of its blight timer's run, the first `every` after it starts, and a share
/// of `damage` for what is left of a pulse when the timer runs out between two.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PoisonPulse {
    /// The HP of a whole pulse.
    pub damage: f32,
    /// The ticks from one pulse to the next.
    pub every: u32,
}

/// A suicide charge's parameters (`systems/mechanics/suicide_charge.md > Rules`, its Parameters;
/// `crate::suicide_charge`): the unit charges an object of `targets`' domain and, on touching it, is destroyed in an
/// area hit centred on the point of the target nearest to it.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SuicideChargeDef {
    /// The technology its owner needs to give the order (`Reject::RequiresTech`).
    pub gate: super::Tech,
    /// The domain of the objects it charges: Ground, ground and underground objects and buildings; Air, air units.
    pub targets: TargetDomain,
    /// Its blast's Damage, in all (`systems/combat.md > AoEDamage`).
    pub damage: f32,
    /// Its blast's AoERadius, space units.
    pub radius: f32,
    /// The domain its blast hits (`combat::area::hits_domain`), whoever owns what is there.
    pub blast: TargetDomain,
}

/// A Hangar carrier's service aboard (`crate::service_aboard`): its repair and its charging, both free.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ServiceAboardDef {
    /// What the passenger it repairs regains, HP a second.
    pub repair_per_second: f32,
    /// How long it charges one passenger, ticks.
    pub charge_frames: u32,
    /// The type whose Overcharge cast (`defs::OnUnitEffect::Overcharge`) a Charged passenger gains as it leaves: that
    /// cast's amount and time (`service_aboard::overcharge`).
    pub overcharge: ObjectKind,
}

/// A Shield Regeneration Aura's parameters, its source's (`systems/mechanics/shield_regeneration_aura.md > Parameters
/// (per source)`; `crate::regeneration_aura`): a passive aura's, with no energy and no cost.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RegenAuraDef {
    /// How far from the unit's centre an object's centre may be for the aura to take it in, grid units.
    pub radius: f32,
    /// What it adds to the Shields' regeneration of an object it takes in, Shields a second.
    pub bonus: f32,
    /// Who it affects among its owner's objects, by their type's domain (`regeneration_aura::affects`): Ground, its
    /// owner's ground units and buildings; Air, its owner's air units; Universal, all of them.
    pub affects: TargetDomain,
}

/// A relaying unit's part (`UnitDef::relaying`, `crate::relay`): it reaches a Prism within its weapon's Range, edge to
/// edge, with its owner's research (`factions/syndicate/units/laser_battery.md > Relay (ability, deployed only) > The
/// relay`).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RelayingDef {}

/// A Prism's relay part (`UnitDef::relay`, `crate::relay`).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RelayDef {
    /// How far two Prisms may be from each other for a chain to link them, grid units, centre to centre.
    pub link_range: f32,
    /// Its attack while it is armed: each of its surges deals its relaying units' (`crate::relay::Feed`), not its
    /// Damage.
    pub attack: AttackAttrs,
}

/// An aircraft's own landing and take-off times (`crate::landing`; `systems/mechanics/aircraft_landing.md > Vertical`:
/// its parameters are the landing time and the take-off time, in frames). Where the design gives them as its base
/// structure's parameters instead, they are the base's: an Airfield's slots' (`AirfieldDef::landing_ticks`,
/// `factions/gdo/structures/airfield.md > Aircraft Support`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LandingDef {
    /// The frames it takes to land on a spot: landing until all are done, then down (`landing::Landing::descent`).
    /// Positive, and short enough for its progress to fit (`Ruleset::check`).
    pub landing_ticks: u32,
    /// The frames it takes to take off from a spot, rising (`Mover::rise`, `landing::rise_from`). Positive, and short
    /// enough for its progress to fit (`Ruleset::check`).
    pub takeoff_ticks: u32,
    /// It lands on runways (`landing::Spot::Runway`; `systems/mechanics/aircraft_landing.md > Runway`): on an own
    /// runway it is ordered onto (`OrderKind::Land`), touching down along it in its landing time, and, made at one, it
    /// appears landed on it (`factions/cults/units/pilgrim.md > On the runway`). It takes off from one on its take-off
    /// run, never straight up.
    pub runway: bool,
}

/// A unit's thrusts (`crate::thrust`; `factions/syndicate/units/prism.md > Placeholder stats`).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ThrustDef {
    /// The charges it starts with, one spent as each thrust starts; none ever comes back.
    pub charges: u32,
    /// How far each thrust moves it toward the point aimed at, on top of its drift, grid units, whatever that point's
    /// distance.
    pub distance: f32,
    /// How long each thrust lasts, ticks, its distance spread evenly over them.
    pub frames: u32,
}

/// A carrier's hold (`crate::carry`): how many places it has, and the bases of the units it takes with the places one
/// takes. The Subterranean Transport carries infantry only, 4 heavy infantry (Syndicate infantry are Heavy Infantry;
/// `factions/syndicate/units/subterranean_transport.md > Placeholder stats`): 4 places, an infantry unit of either
/// base taking one.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CarrierDef {
    /// How many places it has: as many units as fit in them are aboard at most.
    pub capacity: u32,
    /// The bases whose units board it, each with the places a unit of it takes. A unit of a base not listed doesn't.
    #[serde(deserialize_with = "super::leak::slice")]
    pub places: &'static [Places],
    /// The kinds that board it, if only some of its bases' (`systems/mechanics/carrying.md > Parameters (every
    /// carrier)`: who can board is unit types): a unit of another kind doesn't, whatever its base. Empty: every unit of
    /// a base it lists. Optional in files.
    #[serde(default, deserialize_with = "super::leak::slice")]
    pub only: &'static [ObjectKind],
    /// How it takes units in and lets them out (`systems/mechanics/carrying.md > Archetypes`, `crate::carry`).
    pub archetype: CarrierArchetype,
    /// `systems/mechanics/carrying.md > Paradrop (an addition to an aircraft carrier)`: its Drop's numbers, if it has
    /// one (`OrderKind::Drop`, `crate::paradrop`). `None` for every other carrier. Optional in files.
    #[serde(default)]
    pub paradrop: Option<ParadropDef>,
    /// Whether its passengers board it and leave it through its back alone (`crate::carry`, the rear hatch;
    /// `factions/syndicate/units/subterranean_transport.md > Rear hatch`): a unit boards on reaching its rear edge,
    /// and Unload All puts them behind it. `false` for one boarded from any side and unloaded all round. Optional in
    /// files.
    #[serde(default)]
    pub rear: bool,
}

/// A carrier's archetype (`systems/mechanics/carrying.md > Archetypes`), with its own parameters: what the carrier
/// logic reads (`crate::carry`), never the carrier's kind.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CarrierArchetype {
    /// `systems/mechanics/carrying.md > Ground carrier`: it loads and unloads where it stands, its Unload All
    /// untargeted (`OrderKind::UnloadAll`). `loading_state`, the Domain it loads in, if only one: the Subterranean
    /// Transport's Ground, above ground only (`carry::loads`); `None` loads always.
    Ground { loading_state: Option<Domain> },
    /// `systems/mechanics/carrying.md > Landing carrier`: an aircraft with its own landing times (`UnitDef::landing`)
    /// that lands in the field to load and to unload, and takes off by itself once done: an Enter lands it where it is,
    /// its Unload All is targeted (`OrderKind::UnloadAllAt`). `load`: whether it takes the Load input
    /// (`OrderKind::Load`).
    Landing { load: bool },
    /// `systems/mechanics/carrying.md > Docked carrier`: loads and unloads only while docked, down on a structure of
    /// its owner's of a kind `on` lists (`carry::docked`). The gate refuses an Enter onto it, and its Unload All, while
    /// it isn't (`Reject::NotDocked`), and a unit on its way to it stops once it isn't (`Sim::board`). Its Unload All
    /// is untargeted (`OrderKind::UnloadAll`), and the one order that doesn't take it off (`landing::take_off`):
    /// everyone comes out along the structure's side `side` (`carry::side_spots`).
    Docked {
        #[serde(deserialize_with = "super::leak::slice")]
        on: &'static [ObjectKind],
        side: DockSide,
    },
    /// `systems/mechanics/carrying.md > Hangar carrier`: a carrier in the air, boarded there as passengers
    /// reach it (`carry::loads`: always), that lets them out only by its Launch, never by an Unload All
    /// (`carry::unloads`). A unit on its way to it that finds it full, or held, follows it until it can board
    /// (`Sim::board`). `launch_interval`: the frames between two passengers its Launch lets out. `passengers_survive`:
    /// whether its passengers are thrown out alive when it is destroyed (`Sim::throw_out`), rather than die with it
    /// (`systems/mechanics/carrying.md > Carrier destroyed`, the default).
    Hangar {
        launch_interval: u32,
        passengers_survive: bool,
    },
}

/// The side of a Docked carrier's structure that its passengers come out along ([`CarrierArchetype::Docked`];
/// `systems/mechanics/carrying.md > Docked carrier`), by the way the carrier takes off from it: to the left or to the
/// right of its runway's take-off direction (`production::Runway::along`), or of the carrier's facing on a structure
/// without a runway. The footprint's side facing nearest that way.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DockSide {
    Left,
    Right,
}

/// A carrier's Paradrop (`systems/mechanics/carrying.md > Paradrop (an addition to an aircraft carrier)`,
/// `crate::paradrop`): its Drop's parameters.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParadropDef {
    /// The frames between passengers: a passenger jumps every `interval` frames.
    pub interval: u32,
    /// The frames each passenger falls for before it lands.
    pub fall: u32,
}

/// The places a unit of `base` takes aboard a carrier ([`CarrierDef::places`]).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Places {
    pub base: UnitBase,
    pub places: u32,
}

impl CarrierDef {
    /// The defaults a carrier's def is written over: no places, a Ground carrier's archetype, no Paradrop.
    pub const NONE: CarrierDef = CarrierDef {
        capacity: 0,
        places: &[],
        only: &[],
        archetype: CarrierArchetype::Ground { loading_state: None },
        paradrop: None,
        rear: false,
    };

    /// Whether a unit of kind `kind` may board, by its kind alone ([`CarrierDef::only`]).
    pub fn admits_kind(&self, kind: ObjectKind) -> bool {
        self.only.is_empty() || self.only.contains(&kind)
    }

    /// The places a unit of base `base` takes aboard, if it boards at all.
    pub fn places_of(&self, base: UnitBase) -> Option<u32> {
        (self.places.iter()).find_map(|places| (places.base == base).then_some(places.places))
    }
}

/// An aircraft's ammo (`crate::aircraft`): the ammo per unit is on each aircraft, and the rearm time is per unit of
/// ammo and differs per aircraft type (`factions/gdo/structures/airfield.md > Aircraft Support`,
/// `systems/mechanics/aircraft_landing.md > Assigned base`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AmmoDef {
    /// The rounds it carries, full, as it comes into the game: each attack cycle spends one as it fires or launches
    /// (`systems/mechanics/multi_hit_attacks.md`: a salvo one), and at none it can't attack until it rearms. The Hornet's missiles, which it reloads at its assigned Airfield
    /// (`factions/gdo/units/hornet.md > AttackAttributes`).
    pub max: u32,
    /// RearmTimePerAmmo, frames: rearming an aircraft takes RearmTimePerAmmo × missing ammo
    /// (`systems/mechanics/aircraft_landing.md > Assigned base`; the Hornet's, `factions/gdo/units/hornet.md >
    /// Placeholder stats`).
    pub rearm_ticks_per_ammo: u32,
    /// Where it rearms: its rearming archetype (`systems/mechanics/aircraft_landing.md > Rearming archetypes`).
    pub rearm: Rearm,
}

/// An aircraft's rearming archetype (`AmmoDef::rearm`; `systems/mechanics/aircraft_landing.md > Rearming archetypes`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Rearm {
    /// At the one Airfield it is assigned to (`systems/mechanics/aircraft_landing.md > Assigned base`): it flies home
    /// and lands on a slot (`OrderKind::ReturnToBase`, `crate::landing`).
    Assigned,
    /// Inside its owner's network, which it lands into by a Tunnel's air door, by the network service of the structure
    /// type `service` (`systems/mechanics/aircraft_landing.md > Network base`; `crate::network::services`). The one
    /// service that rearms is the Vault's queue (`StructureDef::vault`): a type without one rearms no one.
    Network {
        /// The structure type whose service rearms it.
        service: ObjectKind,
    },
}

/// A unit's stock (`crate::stock`): items it carries, buys one at a time and spends one at a time. The Drone
/// Operator's drones (`factions/gdo/units/drone_operator.md > Drone Stock`); the Twister's mines.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StockDef {
    /// What it holds: the type of the unit it launches, one at a time (`OrderKind::Launch`, `crate::tether`): the
    /// operator's drone.
    pub item: ObjectKind,
    /// The most it holds.
    pub max: u32,
    /// What it holds as it comes into the game.
    pub start: u32,
    /// What one more costs, Space Crystals, paid as its purchase starts (`Ability::Buy`).
    pub price: u32,
    /// How long a purchase takes, frames.
    pub frames: u32,
    /// When a purchase may run (`systems/mechanics/spawned_objects.md > Stock and purchase`).
    pub purchase: PurchaseRule,
}

/// When a stock's purchase may run (`crate::stock::refusal`; `systems/mechanics/spawned_objects.md > Stock and
/// purchase`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PurchaseRule {
    /// Presses queue up to the free stock: each is paid at its press and waits for those before it, while the items
    /// held, the purchase under way and those waiting stay within the max. The Twister's Buy Mine.
    Queued,
    /// Only once the previous item has ended: no purchase while one runs or while the unit's item is out (its drone,
    /// `Object::drone`). The Drone Operator's Build Drone.
    OnceEnded,
}

/// A unit on its launcher's leash (`crate::tether`): the operator's drone
/// (`factions/gdo/units/drone_operator.md > Drone limits — how a drone ends`). Its attack is its explosion, which it
/// uses once: using its attack destroys it (`crate::combat`).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TetherDef {
    /// Its leash range, grid units, from its operator's centre: past it, it falls and explodes.
    pub leash: f32,
    /// Its battery, frames: as it runs out, it falls without exploding.
    pub battery: u32,
}

/// A vehicle deploy (`crate::vehicle_deploy`): the unit becomes a unit of type `into` in place, an order that takes
/// `frames` frames and can't be cancelled (`factions/gdo/units/artillery_rig.md > Modes`): the deploying process is
/// what actually changes the unit, which stays the mobile type until the process completes. Each type of a pair has
/// its row, which names the other: the Artillery Rig's Deploy into the Artillery Rig (Deployed), whose Undeploy leads
/// back.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VehicleDeploy {
    /// The type the unit becomes once its frames are done: its pair's other type.
    pub into: ObjectKind,
    /// How long the deploy takes, frames.
    pub frames: u32,
    /// Whether it is the targeted form (`systems/mechanics/modes.md > Archetype: Deploy (an order)`, its parameters):
    /// the order names a site (`OrderKind::VehicleDeployAt`), which the unit drives to and checks on arrival as a
    /// worker-built structure's, and `into` is a structure placed there at completion, the damage taken carried over.
    /// `false` for a deploy in place (`OrderKind::VehicleDeploy`).
    pub targeted: bool,
    /// Whether the unit drives one of its lengths (its Silhouette's) straight ahead over the frames, evenly, and ends
    /// its deploy there (`crate::vehicle_deploy`, the drive; `factions/syndicate/units/subterranean_transport.md >
    /// Burrowing and surfacing drive it forward one length`). `false` for a deploy where the unit stands.
    #[serde(default)]
    pub advances: bool,
}

/// How an augmentable unit type takes its Augmentations' increments (`UnitDef::augmentable`,
/// `factions/cults/augmentation.md > Increments`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Augmentable {
    /// Whether the unit is unarmed: currently only the Recruit. The Disciple, which has no weapon, counts as armed for
    /// Augmentation (`factions/cults/units/disciple.md > AttackAttributes`).
    pub unarmed: bool,
}

impl UnitDef {
    pub fn base_def(&self) -> &'static UnitBaseDef {
        self.base.def()
    }

    /// Its Domain (`systems/units.md > UnitBase > Domain`): its own (its field `domain`), else its base's. Every reader
    /// of a type's domain asks this: targeting (`combat::kind_domain`), the collision layers, the grids and the gate's
    /// spots; a landed aircraft is a Ground target by its object (`combat::object_domain`), and stays on its type's air
    /// layer.
    pub fn domain(&self) -> Domain {
        self.domain.unwrap_or(self.base_def().domain)
    }

    /// Whether its moves crush (`systems/units.md > UnitCollision > Crushing`, `movement::crush`): its own
    /// (its field `crushes`), else its base's (`UnitBaseDef::crushes`).
    pub fn crushes(&self) -> bool {
        self.crushes.unwrap_or(self.base_def().crushes)
    }

    /// Whether it yields (`systems/units.md > UnitCollision > Ground Collision > Friendly yielding`,
    /// `movement::yielding`): its own (its field `yields`), else its base's (`UnitBaseDef::yields`).
    pub fn yields(&self) -> bool {
        self.yields.unwrap_or(self.base_def().yields)
    }

    /// The class of the grid it walks on (`UnitBaseDef::nav_class`), by its own Domain
    /// ([`UnitDef::domain()`]): the Transport's above-ground type a ground vehicle's, its burrowed one its base's
    /// drillable ground.
    pub fn nav_class(&self) -> Option<NavClass> {
        bases::nav_class(self.domain(), self.base_def().rugged_terrain)
    }

    /// Whether the unit has a turret: its TurretAttributes are set (`systems/units.md > CanHaveTurret`). Its attack
    /// source is then the turret, otherwise its base (`systems/combat.md > AttackAttributes`).
    pub fn has_turret(&self) -> bool {
        self.turret.is_some()
    }

    /// Its Shroud's numbers, if it casts Shroud ([`UnitDef::spells`]).
    pub fn shroud(&self) -> Option<&'static ShroudDef> {
        self.spells.iter().find_map(SpellDef::shroud)
    }

    /// Its Mirage's numbers, if it casts Mirage ([`UnitDef::spells`]; `crate::mirage`).
    pub fn mirage(&self) -> Option<&'static MirageDef> {
        self.spells.iter().find_map(SpellDef::mirage)
    }

    /// Its toggle that lays `kind`'s field, if it has one ([`UnitDef::tank`]; `crate::patches`).
    pub fn toggle(&self, kind: PatchKind) -> Option<&'static ToggleDef> {
        self.tank.as_ref()?.toggles.iter().find(|toggle| toggle.lays == kind)
    }

    /// Whether it takes the Reverse order (`systems/controls/commands.md > Reverse`): its base can reverse, it is not
    /// underground (`systems/units.md > DrillUnit > CanReverse`), and its movement model knows how
    /// ([`MovementAttrs::reverse_speed`]). The gate and the client's command card ask this.
    pub fn can_reverse(&self) -> bool {
        self.base_def().can_reverse && self.domain() != Domain::Underground && self.movement.reverse_speed().is_some()
    }

    /// Whether it moves by GliderMovement (`systems/units.md > GliderMovement`): it never stops
    /// (`movement::glider`). Its kind's movement model, which no Augmentation changes.
    pub fn glides(&self) -> bool {
        matches!(self.movement, MovementAttrs::Glider { .. })
    }
}

#[cfg(test)]
mod tests;
