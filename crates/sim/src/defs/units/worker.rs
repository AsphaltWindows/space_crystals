//! What makes a unit type a worker ([`WorkerDef`], `factions/colonists/units/drone.md > Gathering`,
//! `factions/syndicate/units/agent.md > Gathering`) and what it repairs ([`RepairDef`]); `super` re-exports every item.

use serde::{Deserialize, Serialize};

use crate::defs::ObjectKind;

/// What a worker carries and delivers (`factions/syndicate/units/agent.md > Gathering`): each has its own [`LoadDef`]
/// in a [`WorkerDef`] and its own hatch at a Tunnel (`DropOff::Hatches`).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Resource {
    /// Space Crystals, mined at a Space Crystals patch (`core/map.md > SpaceCrystalsPatch`).
    #[default]
    Crystals,
    /// Supplies, picked up at a Supply Delivery Station (`core/map.md > SupplyDeliveryStation`).
    Supplies,
}

/// What a worker does with one resource (`factions/colonists/units/drone.md > Gathering`,
/// `factions/syndicate/units/agent.md > Gathering > Space Crystals` and `factions/syndicate/units/agent.md >
/// Supplies`): one load of it, from picking it up to unloading it.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LoadDef {
    /// CarryCapacity: the most it carries of the resource in one load.
    pub carry_capacity: u32,
    /// MiningDuration (PickUpDuration for Supplies), ticks.
    pub pick_up_ticks: u32,
    /// DropOffDuration, ticks.
    pub drop_off_ticks: u32,
    /// MiningReach, space units: it can pick up once its Silhouette is within this of the pick-up point's edge.
    pub pick_up_reach: f32,
    /// DropOffReach, space units: within this of the drop-off point's edge (`StructureDef::drop_off`: the whole
    /// structure, or the resource's hatch).
    pub drop_off_reach: f32,
    /// `factions/colonists/units/drone.md > Gathering`: its MiningDuration is a time per resource mined,
    /// `pick_up_ticks / carry_capacity`, so that a full load's time follows its CarryCapacity, research's included
    /// ([`LoadDef::ticks_for`]); a smaller load, a patch's last, takes a full load's time
    /// (`systems/mechanics/gathering.md > Last load of a patch`). Its size and time are fixed as its mining starts
    /// (`economy::gathering`). The Drone's. Otherwise every load takes `pick_up_ticks`, whatever its size. Optional in
    /// files.
    #[serde(default)]
    pub per_resource: bool,
}

impl LoadDef {
    /// The ticks a full load takes to mine for a load whose time is per resource ([`LoadDef::per_resource`]), at
    /// `capacity`, the worker's CarryCapacity with research's (`TechEffects::carry`), and `time`, research's ratio of
    /// it (`Effect::Work` with `Job::Mine`): `capacity` × `pick_up_ticks / carry_capacity` × `time`, in exact
    /// integers, rounded up to whole ticks, at least one. A smaller load, a patch's last, takes this time too
    /// (`systems/mechanics/gathering.md > Last load of a patch`).
    pub fn ticks_for(self, capacity: u32, time: crate::defs::Ratio) -> u32 {
        let den = u64::from(self.carry_capacity) * u64::from(time.den);
        if den == 0 {
            return self.pick_up_ticks;
        }
        let num = u64::from(capacity) * u64::from(self.pick_up_ticks) * u64::from(time.num);
        num.div_ceil(den).clamp(1, u64::from(u32::MAX)) as u32
    }
}

/// Which drop-off a worker's return trip heads for, and when it is chosen (`WorkerDef::drop_off`;
/// `orders::gather`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DropOffChoice {
    /// `factions/colonists/units/drone.md > Assigned Drop-off`: the type has an AssignedDropOff that lasts from
    /// Gather to Gather, and a Set Drop-off Location command. The Drone.
    Assigned,
    /// The own drop-off that takes loads nearest to the worker where it finished mining, chosen anew as each return
    /// starts, the earlier id among equals. [`Nearest`] is how "nearest" is measured.
    /// - The Recruit, edge to edge, to its Storage (`factions/cults/units/recruit.md > Gathering`).
    /// - The Agent, in a straight line, to the crystal hatch of its Tunnel (`factions/syndicate/units/agent.md >
    ///   Gathering rules`, Which Tunnel).
    EachReturn(Nearest),
}

/// How a worker that chooses its drop-off at every return measures "nearest" ([`DropOffChoice::EachReturn`]).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Nearest {
    /// From the worker's Silhouette to where the drop-off takes Space Crystals, edge to edge: the Recruit's Storage.
    EdgeToEdge,
    /// From the worker's centre to the centre of the drop-off's crystal point, its crystal hatch, in a straight line,
    /// whatever the load: the Agent's Tunnel (`economy::drop_off::nearest`).
    StraightLine,
}

/// `factions/colonists/units/drone.md > Gathering`, `factions/syndicate/units/agent.md > Gathering`: what makes a unit
/// type a worker (`crate::economy::gathering`). One Gather job runs every worker; these are the differences between the
/// types.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkerDef {
    /// Its loads of Space Crystals.
    pub crystals: LoadDef,
    /// Its loads of Supplies (`factions/syndicate/units/agent.md > Gathering > Supplies`), for a type that gathers
    /// them: the Agent. Such a worker takes a Gather on a Supply Delivery Station (`orders::gather`).
    pub supplies: Option<LoadDef>,
    /// `factions/syndicate/units/agent.md > Gathering > Space Crystals > Patch sharing`,
    /// `factions/syndicate/units/agent.md > Gathering rules`. Workers of such a type neither occupy a patch nor take
    /// one for occupied (`orders::gather`).
    pub shares_patches: bool,
    /// Which drop-off a return trip heads for ([`DropOffChoice`]).
    pub drop_off: DropOffChoice,
    /// `factions/colonists/units/drone.md > Patch Occupancy (one Drone per patch) > Search radius` (the design hasn't
    /// named the stat yet), grid units: a worker looks for another patch only within this distance of itself, centre to
    /// centre (`orders::gather`).
    pub search_radius: f32,
    /// `factions/colonists/units/drone.md > Gathering Drones pass through each other`:
    /// workers of this type that are on a Gather job don't collide with each other, whoever owns them
    /// (`orders::gather::on_gather_job`, `movement::space::blocks`). "Drones only": the workers of the other
    /// factions keep normal collision while they mine.
    pub pass_through: bool,
}

/// What a unit type repairs (`UnitDef::repairs`; `crate::hp_restoration::repair`): the repair rules shared by every repairer
/// (`factions/cults/units/recruit.md > Repair`, `factions/syndicate/units/agent.md > Repair`,
/// `factions/gdo/units/field_engineer.md > Abilities`). Only its owner's objects, and only those whose repair has terms
/// (`repair::terms`).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RepairDef {
    pub targets: RepairTargets,
}

/// The objects a repairer repairs ([`RepairDef`]), and whether it pays for each.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum RepairTargets {
    /// Its owner's buildings and vehicles, for Space Crystals (`factions/cults/units/recruit.md > Repair`): the
    /// Recruit's.
    /// A vehicle is a unit of neither infantry base that isn't a glider (`repair::is_vehicle`).
    OwnBuildingsAndVehicles,
    /// Its owner's objects of these kinds, each free or paid (`factions/syndicate/units/agent.md > Repair`): the
    /// Agent's.
    /// That a Tunnel's repair is free is the Agent's rule, so it is the Agent's list that says so.
    Kinds(#[serde(deserialize_with = "crate::defs::leak::slice")] &'static [(ObjectKind, RepairPayment)]),
}

/// Whether a repair costs its owner anything ([`RepairTargets`]).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RepairPayment {
    /// Repaired for free.
    Free,
    /// Half the target's price over its whole MaxHP, paid gradually as HP is restored (`tuning::repair`).
    Paid,
}

impl WorkerDef {
    /// Its loads of `resource`, if it gathers that resource.
    pub fn load(&self, resource: Resource) -> Option<LoadDef> {
        match resource {
            Resource::Crystals => Some(self.crystals),
            Resource::Supplies => self.supplies,
        }
    }
}
