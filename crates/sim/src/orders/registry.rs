//! The order registry: every order kind, one row each, with its payload, its hash tag and its facts ([`OrderSpec`]).
//! From the rows, [`order_registry!`] makes [`OrderKind`], [`OrderKind::spec`], [`OrderKind::SPECS`], the payload
//! accessors ([`OrderKind::target`], [`OrderKind::point`]), the kind's state hash, and its type in [`kinds`], whose
//! [`Steps`] the kind's check, start and run dispatch to ([`OrderKind::check`], `Order::start_kind`,
//! `Order::run_kind`), so that a new order kind is a row here and its own module (`docs/architecture/behaviours.md > Adding an order kind`).
//!
//! A row is `Kind(binding: Payload)`, `Kind { field: Type, .. }` or `Kind`, then `=> tag N { fact: value, .. }`: the
//! facts it leaves out are [`OrderSpec::BASE`]'s. The enum's variants are the rows' in their order, with the same serde
//! form (the binding names only the payload in the generated code), so replays and goldens load unchanged.

use glam::Vec2;
use serde::{Deserialize, Serialize};

use super::state::Behaviour;
use super::steps::{Kind, OrderGate, Run, Steps};
use super::world::{Unit, World};
use super::{Order, Target};
use crate::defs::{AreaAbility, ObjectKind, OnSelfEffect, OnUnitEffect};
use crate::ids::ObjectId;
use crate::scenario::BuildingOrientation;
use crate::sim::Reject;
use crate::units::TilePos;

/// Where the orders before a Shift-queued location order leave its unit, as this kind ends (`destinations`).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum EndsAt {
    /// At its destination ([`super::Order::destination`]).
    Destination,
    /// Where the orders before it left the unit: it stands.
    Stands,
    /// Nowhere the orders know of: an object's place, a spot, a range, or no unit on the map at all.
    Unknown,
}

/// The facts about one order kind, written in its row of the registry.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct OrderSpec {
    /// The kind's name, its serde name.
    pub name: &'static str,
    /// Its tag in the state hash (`crate::hash`). Unique, and never reused: a new kind takes the next number above
    /// the highest.
    pub tag: u8,
    /// Its payload, as `name: Type`, in order; empty for a kind without one.
    pub fields: &'static [&'static str],
    /// A location order (`systems/controls/commands.md > Group Destinations (Magic Box)`): a group's gives each unit
    /// its own destination round the point (`Order::slot`, `Sim::give_order`), and [`super::Order::destination`] is
    /// that, else the point.
    pub to_point: bool,
    /// Where it leaves its unit for the orders queued behind it ([`EndsAt`]).
    pub ends_at: EndsAt,
    /// It goes by what its holder's owner knows of its target once the target is out of sight
    /// (`super::Order::outlives_target`).
    pub by_knowledge: bool,
    /// A unit that holds still for its drone takes it (`crate::tether::allows`): it stands where the unit is.
    pub tethered_ok: bool,
    /// It takes its unit somewhere, so a unit that can't move can't carry it out (`crate::vehicle_deploy::moves`).
    pub moves: bool,
}

impl OrderSpec {
    /// The facts a row leaves out. The name, the tag and the fields are always the row's.
    pub const BASE: OrderSpec = OrderSpec {
        name: "",
        tag: 0,
        fields: &[],
        to_point: false,
        ends_at: EndsAt::Unknown,
        by_knowledge: false,
        tethered_ok: false,
        moves: false,
    };
}

/// What an order's payload field is to the accessors: an object it names, a point it goes to.
pub trait Payload: Copy {
    /// The object it names, if any.
    fn target(self) -> Option<ObjectId> {
        None
    }

    /// The point it holds, if any.
    fn point(self) -> Option<Vec2> {
        None
    }

    /// Its point, to change.
    fn point_mut(&mut self) -> Option<&mut Vec2> {
        None
    }
}

impl Payload for ObjectId {
    fn target(self) -> Option<ObjectId> {
        Some(self)
    }
}

impl Payload for Vec2 {
    fn point(self) -> Option<Vec2> {
        Some(self)
    }

    fn point_mut(&mut self) -> Option<&mut Vec2> {
        Some(self)
    }
}

impl Payload for Target {
    fn target(self) -> Option<ObjectId> {
        match self {
            Target::Object(id) => Some(id),
            Target::Point(_) => None,
        }
    }

    fn point(self) -> Option<Vec2> {
        match self {
            Target::Point(p) => Some(p),
            Target::Object(_) => None,
        }
    }

    fn point_mut(&mut self) -> Option<&mut Vec2> {
        match self {
            Target::Point(p) => Some(p),
            Target::Object(_) => None,
        }
    }
}

impl Payload for TilePos {}
impl Payload for ObjectKind {}
impl Payload for OnUnitEffect {}
impl Payload for OnSelfEffect {}
impl Payload for AreaAbility {}
impl Payload for BuildingOrientation {}

/// The first of a payload's answers.
fn first<T, const N: usize>(answers: [Option<T>; N]) -> Option<T> {
    answers.into_iter().flatten().next()
}

/// The registry's macro (module docs).
macro_rules! order_registry {
    ($(
        $(#[$doc:meta])*
        $kind:ident
        $(($bind:ident : $payload:ty))?
        $({ $($(#[$fattr:meta])* $field:ident : $fty:ty),+ $(,)? })?
        => tag $tag:literal { $($fact:ident : $value:expr),* $(,)? },
    )+) => {
        /// The orders of `systems/controls/commands.md` that units have so far (`docs/movement.md > 3`), one per row
        /// of the registry.
        #[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
        pub enum OrderKind {
            $(
                $(#[$doc])*
                $kind $(($payload))? $({ $($(#[$fattr])* $field: $fty),+ })?,
            )+
        }

        impl OrderKind {
            /// Every kind's facts, in the registry's order.
            pub const SPECS: &'static [OrderSpec] = &[$(order_registry!(@spec $kind $tag
                [$(concat!(stringify!($bind), ": ", stringify!($payload)))? $($(concat!(stringify!($field), ": ", stringify!($fty))),+)?]
                $($fact: $value),*),)+];

            /// The kind's facts, its row's.
            pub fn spec(self) -> &'static OrderSpec {
                match self {
                    $(OrderKind::$kind { .. } => const { &order_registry!(@spec $kind $tag
                        [$(concat!(stringify!($bind), ": ", stringify!($payload)))? $($(concat!(stringify!($field), ": ", stringify!($fty))),+)?]
                        $($fact: $value),*) },)+
                }
            }

            /// The object the order names, if any: the first its payload names ([`Payload::target`]).
            pub fn target(self) -> Option<ObjectId> {
                match self {
                    $(OrderKind::$kind $(($bind))? $({ $($field),+ })? =>
                        first([$(Payload::target($bind))? $($(Payload::target($field)),+)?]),)+
                }
            }

            /// The point the order holds, if any ([`Payload::point`]): where it goes, or where it aims.
            pub fn point(self) -> Option<Vec2> {
                match self {
                    $(OrderKind::$kind $(($bind))? $({ $($field),+ })? =>
                        first([$(Payload::point($bind))? $($(Payload::point($field)),+)?]),)+
                }
            }

            /// The order's point, to change ([`OrderKind::point`]).
            pub fn point_mut(&mut self) -> Option<&mut Vec2> {
                match self {
                    $(OrderKind::$kind $(($bind))? $({ $($field),+ })? =>
                        first([$(Payload::point_mut($bind))? $($(Payload::point_mut($field)),+)?]),)+
                }
            }
        }

        /// Its row's tag, then its payload's fields in order.
        impl crate::hash::StateHash for OrderKind {
            fn hash(&self, h: &mut crate::hash::StateHasher) {
                h.tag(self.spec().tag);
                match self {
                    $(OrderKind::$kind $(($bind))? $({ $($field),+ })? => {
                        $($bind.hash(h);)?
                        $($($field.hash(h);)+)?
                    })+
                }
            }
        }

        /// One type per order kind, named as its variant: its steps are its [`Steps`] impl, in the kind's module.
        pub(crate) mod kinds {
            $(
                #[doc = concat!("[`", stringify!($kind), "`](super::OrderKind::", stringify!($kind), ")'s steps.")]
                pub(crate) struct $kind;
            )+
        }

        $(impl Kind for kinds::$kind {
            type Payload = order_registry!(@payload $($payload)? $($($fty),+)?);
        })+

        impl OrderKind {
            /// The kind's check at the gate ([`Steps::check`]): the units of `units` that take it, or why none does.
            pub(crate) fn check(self, gate: &OrderGate, units: Vec<ObjectId>) -> Result<Vec<ObjectId>, Reject> {
                match self {
                    $(OrderKind::$kind $(($bind))? $({ $($field),+ })? =>
                        kinds::$kind.check(gate, units, order_registry!(@bind $($bind)? $($($field),+)?)),)+
                }
            }
        }

        impl Order {
            /// Its kind's start ([`Steps::start`]): its goal and its first state.
            pub(super) fn start_kind(&self, unit: &mut Unit, world: &World) -> Behaviour {
                match self.kind {
                    $(OrderKind::$kind $(($bind))? $({ $($field),+ })? =>
                        kinds::$kind.start(self, order_registry!(@bind $($bind)? $($($field),+)?), unit, world),)+
                }
            }

            /// One tick of its kind's run ([`Steps::run`]): whether it is complete.
            pub(super) fn run_kind(&mut self, state: &mut Behaviour, cx: &mut Run) -> bool {
                let kind = self.kind;
                match kind {
                    $(OrderKind::$kind $(($bind))? $({ $($field),+ })? =>
                        kinds::$kind.run(self, order_registry!(@bind $($bind)? $($($field),+)?), state, cx),)+
                }
            }
        }
    };
    (@payload) => { () };
    (@payload $t:ty) => { $t };
    (@payload $($t:ty),+) => { ($($t),+) };
    (@bind) => { () };
    (@bind $b:ident) => { $b };
    (@bind $($b:ident),+) => { ($($b),+) };
    (@spec $kind:ident $tag:literal [$($fields:expr),*] $($fact:ident : $value:expr),*) => {
        OrderSpec {
            name: stringify!($kind),
            tag: $tag,
            fields: &[$($fields),*],
            $($fact: $value,)*
            ..OrderSpec::BASE
        }
    };
}

// The registry: every order kind. New kinds go last, each with the next hash tag above the highest (58 is the highest
// now); a tag is never reused. A kind's name is how replays store it.
order_registry! {
    /// `systems/controls/commands.md > Move`.
    Move(target: Target) => tag 0 { to_point: true, ends_at: EndsAt::Destination, by_knowledge: true, moves: true },
    /// `systems/controls/commands.md > Attack`: a destructible object.
    Attack(target: ObjectId) => tag 1 { by_knowledge: true },
    /// `systems/controls/commands.md > AttackMove`: a point.
    AttackMove(at: Vec2) => tag 2 { to_point: true, ends_at: EndsAt::Destination, moves: true },
    /// `systems/controls/commands.md > Patrol`: the far end of the patrol, a point.
    Patrol(at: Vec2) => tag 3 { to_point: true, moves: true },
    /// `systems/controls/commands.md > HoldPosition`.
    Hold => tag 4 { ends_at: EndsAt::Stands, tethered_ok: true },
    /// `systems/controls/commands.md > Stop`.
    Stop => tag 5 { ends_at: EndsAt::Stands, tethered_ok: true },
    /// `factions/colonists/units/drone.md > Unit Commands > Gather`: a worker gathers from a Space Crystals patch
    /// and delivers to its AssignedDropOff, again and again ([`gather`](super::gather)). The patch is the one the worker heads for
    /// now: the order follows it to another when its patch is occupied, out of reach or gone. A patch that is gone
    /// stays named while the worker heads for where it was (`state::Gather::spot`).
    Gather(patch: ObjectId) => tag 6 { by_knowledge: true, moves: true },
    /// `factions/colonists/units/drone.md > Unit Commands > Drop Off Resources`: a worker delivers the load it carries
    /// to this drop-off of its owner's, an Egress Node ([`gather`](super::gather)).
    DropOff(drop_off: ObjectId) => tag 7 { moves: true },
    /// `factions/colonists/economy.md > Beacon Deployment > Deploy Command`: a Drone walks to the site of a Beacon
    /// whose footprint's top-left tile is `origin` and deploys into it there (`crate::deploy`, [`build`](super::build)).
    Deploy { origin: TilePos } => tag 8 { moves: true },
    /// `systems/controls/commands.md > Enter`: the unit enters this structure of its owner's, through its
    /// entry path ([`enter`](super::enter)). A Tunnel takes the unit into the network (`factions/syndicate/tunnels.md > Tunnel
    /// Network > Walking in`; `crate::network`), a building that holds units into its pool (`crate::holding`).
    Enter(structure: ObjectId) => tag 9 { moves: true },
    /// `systems/controls/commands.md > AttackGround`: the point clicked, space units, with no snapping. Only units
    /// whose attack can target the ground take it (`combat::can_target_ground`, the gate); [`attack_ground`](super::attack_ground) runs it.
    AttackGround(at: Vec2) => tag 10 {},
    /// `core/entities.md > Placement Validation > Worker-Built Structures`: a worker
    /// walks to the site of a structure of `kind` whose footprint's top-left tile is `origin`, turned by `orientation`,
    /// and builds it there (`crate::construction::site`, [`build`](super::build)): an Agent's Tunnel
    /// (`factions/syndicate/units/agent.md > Building > Tunnel Construction Flow`). Its price is paid when it is given
    /// (`factions/syndicate/tunnels.md > Cost Scaling > Construction Cost`).
    Build {
        kind: ObjectKind,
        origin: TilePos,
        #[serde(default, skip_serializing_if = "BuildingOrientation::is_default")]
        orientation: BuildingOrientation,
    } => tag 11 { moves: true },
    /// `factions/cults/economy.md > Assist Construction Command`: the unit walks to its own spot beside this site's
    /// footprint and builds it while it stands within reach of the
    /// footprint's edge ([`assist`](super::assist), `crate::spot_work`), until the site is complete or gone. Each Build of a group's
    /// becomes one as its site starts (`sim/builds/shared.rs`).
    Assist(site: ObjectId) => tag 12 { moves: true },
    /// `factions/cults/units/recruit.md > Recruit ObjectInterfaceState > DefaultState commands`: a targeted command
    /// on a damaged own building or vehicle (the Agent's: a damaged own Tunnel or Laser Turret).
    /// The unit repairs this object (`crate::hp_restoration::repair`): from its own spot
    /// beside a building's footprint, as an Assist, or within reach of a vehicle, which it follows ([`repair`](super::repair)), until
    /// the object is at full HP, gone or no longer its owner's, or its owner runs out of Space Crystals for it.
    Repair(target: ObjectId) => tag 13 { moves: true },
    /// `factions/cults/units/disciple.md > Spells > Shroud`: an order, so that a cancel command ends it and
    /// Shift-queued orders wait behind it. The unit stands and pays its drain each tick until another order replaces it
    /// or its energy can't pay a tick's drain ([`shroud`](super::shroud)); its cloud is `crate::shroud`'s. Only a unit
    /// whose type casts Shroud takes it (`UnitDef::spells`), with the energy it needs to start (the gate).
    Shroud => tag 14 { ends_at: EndsAt::Stands, tethered_ok: true },
    /// `systems/controls/commands.md > Reverse`: the unit reverses to a target location, a point.
    /// Only units that can back up take it (`UnitDef::can_reverse`,
    /// the gate). Its behaviour is `systems/controls/command_behaviors.md > ReversingToLocation`: a Move to the point
    /// whose leg drives backwards ([`run`](super::run), `Mover::reverses`). A location-targeted movement order, so a group's takes
    /// the magic box as a Move's does ([`Order::slot`](super::Order::slot)).
    Reverse(at: Vec2) => tag 15 { to_point: true, ends_at: EndsAt::Destination, moves: true },
    /// `factions/gdo/units/rocketman.md > Target Lock (targeted ability)`: an order, so that any order given without
    /// Shift breaks it. The unit stands and locks onto this object, then fires its homing missiles at it, until the
    /// lock breaks (`crate::combat::target_lock`), which ends the order ([`target_lock`](super::target_lock)). Only a
    /// unit whose type has a Target Lock takes it (`UnitDef::target_lock`, the gate).
    TargetLock(target: ObjectId) => tag 16 { ends_at: EndsAt::Stands, tethered_ok: true },
    /// `factions/gdo/units/drone_operator.md > Launching and piloting`: the operator's R launches a drone from its
    /// stock; an order, untargeted and queueable, so that it waits behind
    /// a Move. The unit stops, and the step right after phase 5a launches its drone over it, ending the order
    /// ([`launch`](super::launch), `crate::tether`). Only a unit whose stock holds drones takes it, with one in stock and none out
    /// (the gate).
    Launch => tag 17 { ends_at: EndsAt::Stands, tethered_ok: true },
    /// `systems/mechanics/aircraft_landing.md > Assigned base`: the player moves an
    /// aircraft's assignment to another Airfield, by right-clicking it.
    /// Applied as it is given (`Sim::give_order`): this Airfield is the aircraft's base from then on
    /// (`crate::aircraft`), and the order flies it there ([`air_base`](super::air_base)). Only an aircraft that rearms at an Airfield
    /// takes it, to an own Airfield in operation that has room for it (the gate).
    Rebase(airfield: ObjectId) => tag 18 { moves: true },
    /// `systems/mechanics/aircraft_landing.md > Assigned base`: sends the aircraft to its assigned Airfield to land and
    /// rearm; right-clicking its own Airfield does the same. It is also pushed by itself as the aircraft's ammo reaches
    /// 0, an order that any new order replaces (`crate::aircraft`). The aircraft
    /// flies to its base ([`air_base`](super::air_base)), and lands there and rearms (`crate::landing`). Only an aircraft with
    /// a base takes it (the gate): an unassigned aircraft has none.
    ReturnToBase => tag 19 { moves: true },
    /// `factions/gdo/units/artillery_rig.md > Modes`: Deploy is an order, not a mode switch: the
    /// deploying process is what actually changes the unit, which stays the mobile type until the process completes
    /// (`crate::vehicle_deploy`): the unit stands for its type's frames
    /// (`UnitDef::vehicle_deploy`), then becomes a unit of type `into`, its pair's other type: the Artillery Rig's
    /// Deploy into the Artillery Rig (Deployed), whose Undeploy is this order into the Artillery Rig. Queueable:
    /// Shift queues it behind the unit's orders; not cancellable: once it has started, the orders given meanwhile are
    /// held behind it (`Orders::give`), and checked against the new type as it completes. Only a unit whose type
    /// deploys into `into` takes it, and not one deploying already (the gate). `into` names the type, so that a Deploy
    /// pressed twice doesn't undeploy, and the panel's Deploy and Undeploy are two commands.
    VehicleDeploy { into: ObjectKind } => tag 21 { ends_at: EndsAt::Stands, tethered_ok: true },
    /// `factions/syndicate/units/subterranean_transport.md > Placeholder stats`: Unload All, above ground only
    /// (`crate::carry`): an order, untargeted and queueable, as the Launch is, so that it waits behind a Move. The
    /// carrier stops, and the economy phase's step puts its passengers on the map round it once it is at rest, ending
    /// the order ([`unload`](super::unload)). Only a carrier that loads now takes it (`carry::loads`: the Transport above ground),
    /// with a passenger aboard (the gate).
    UnloadAll => tag 25 { ends_at: EndsAt::Stands, tethered_ok: true },
    /// `systems/mechanics/carrying.md > Landing carrier` (`crate::carry`). It flies to the free
    /// spot nearest the point and lands there by Field landing (`Mover::land_at`); down, the economy phase's step lets
    /// its passengers out as an Unload All's and ends the order, and it takes off by itself ([`unload`](super::unload)). Queueable.
    /// Only a carrier whose Unload All is targeted takes it (`carry::unloads_at_a_point`, a Landing carrier), with a
    /// passenger aboard (the gate).
    UnloadAllAt(at: Vec2) => tag 37 { moves: true },
    /// `systems/mechanics/carrying.md > Landing carrier`: Load, an optional input (`crate::carry`). It lands at the
    /// free spot nearest the unit by Field landing; down, the economy phase's step sends the unit onto it (an Enter),
    /// and ends the order once the unit is aboard or no longer on its way, and it takes off by itself ([`unload`](super::unload)).
    /// Only a carrier that takes the Load (`carry::loads_by_order`) takes it, on an own unit its hold takes (the gate).
    Load(unit: ObjectId) => tag 36 { moves: true },
    /// `systems/mechanics/carrying.md > Paradrop (an addition to an aircraft carrier)`: Drop, targeted
    /// (`crate::paradrop`). The carrier flies there; there, the economy phase's step lets its
    /// passengers out one per interval as it flies on and ends the order ([`unload`](super::unload)). Queueable. Only a carrier with a
    /// Paradrop takes it, with passengers or without (the gate).
    Drop(at: Vec2) => tag 43 { moves: true },
    /// `factions/gdo/units/supply_chopper.md > ObjectInterfaceState[SupplyChopper]`: PickUpSupplies, on a
    /// SupplyDeliveryStation (`crate::supply_run`).
    /// The chopper flies to the station's spot and lands on it once Supplies are there or due by
    /// the time it is down; down, it takes all the Supplies no worker's pick-up has claimed, and lifts off
    /// ([`supply_run`](super::supply_run), `economy::supply_run`). Only a Supply Chopper takes it, on a station its owner knows (the
    /// gate).
    PickUpSupplies(station: ObjectId) => tag 33 { moves: true },
    /// `factions/gdo/units/supply_chopper.md > ObjectInterfaceState[SupplyChopper]`: DropOffSupplies, on an own
    /// SupplyTower: the chopper flies to the tower, lands, drops off all carried supplies and lifts off at once, unless
    /// this is its attached tower. Only a chopper that carries
    /// Supplies takes it, on an own Supply Tower in operation with no other chopper attached (the gate).
    DropOffSupplies(tower: ObjectId) => tag 34 { moves: true },
    /// `factions/gdo/units/supply_chopper.md > ObjectInterfaceState[SupplyChopper]`: AttachToTower, on an own
    /// SupplyTower. The chopper is attached as the order starts, evicting any other chopper down on the tower
    /// (`factions/gdo/economy.md > SupplyTower > Landing and Attachment`; `Sim::step_supply_runs`), flies there and
    /// lands; the order ends once it is down. Only a Supply Chopper takes it, on an own Supply Tower in operation with
    /// no other chopper attached (the gate).
    AttachToTower(tower: ObjectId) => tag 35 { moves: true },
    /// `factions/syndicate/units/prism.md > Movement`: directional thrust, the Prism's R, always the full distance
    /// toward the clicked point: the unit spends a charge as the order starts, and its burst
    /// moves it its type's distance toward this point, space units, whatever the point's distance (`crate::thrust`,
    /// [`run`](super::run)); the order ends with the burst. Queueable, each queued thrust spending its charge as it starts. Only a
    /// unit whose type has thrusts takes it (`UnitDef::thrust`), with a charge left (the gate).
    Thrust(at: Vec2) => tag 24 { moves: true },
    /// `factions/syndicate/units/laser_battery.md > Relay (ability, deployed only)`: the unit relays its attack
    /// through its owner's Prisms to the Prism `prism`, which is armed while a chain leads there (`crate::relay`). The
    /// unit is locked in: it attacks nothing of its own, and the relay step ends the order when its chain breaks
    /// ([`relay`](super::relay)). Only a unit whose type relays takes it, if `prism` is reachable from every one of them (the gate).
    Relay { prism: ObjectId } => tag 40 { ends_at: EndsAt::Stands, tethered_ok: true },
    /// `factions/cults/units/pilgrim.md > On the runway`: the landing step flies the unit to the Airstrip and lands it
    /// (`landing::Spot::Runway`, `sim/landing/runway.rs`); the order ends once it is down. Only a unit whose type lands
    /// on runways takes it, on a runway of its owner's (the gate).
    Land(runway: ObjectId) => tag 44 { moves: true },
    /// `factions/gdo/units/twister.md > Mines`: Lay Mine, the Twister's R, at this point, space units, anywhere on the
    /// map: the unit drives there, stops for its mine's laying frames and lays a mine from its stock where it stands
    /// ([`lay_mine`](super::lay_mine), `crate::combat::mines`). Queueable. Only a unit whose stock holds mines takes
    /// it, with one in stock (the gate). A location order, so a group's takes the magic box as a Move's does
    /// ([`Order::slot`](super::Order::slot)), and each unit lays where it stops.
    LayMine(at: Vec2) => tag 45 { to_point: true, ends_at: EndsAt::Destination, moves: true },
    /// `systems/mechanics/modes.md > Archetype: Deploy (an order)`, its targeted form (`crate::vehicle_deploy`): the
    /// unit drives to the site of the structure of type `into` whose footprint's top-left tile is `origin`, turned by
    /// `orientation`, checks it on arrival as a worker-built structure's, turns in place to face the structure's Side
    /// B, then deploys there for its type's frames, standing, and becomes that structure on the site, turned so.
    /// Queueable; not cancellable once the deploy has started, as the deploy in place. Only a unit whose type deploys
    /// into `into` at a site takes it, exactly one, if the site is allowed as far as its owner knows (the gate).
    VehicleDeployAt {
        into: ObjectKind,
        origin: TilePos,
        #[serde(default, skip_serializing_if = "BuildingOrientation::is_default")]
        orientation: BuildingOrientation,
    } => tag 49 { moves: true },
    /// `factions/cults/units/disciple.md > Spells > Mirage` (Shift-queueing): a Mirage as a step of the queue, which
    /// casts when its turn comes, if its unit has the energy, else is dropped ([`mirage`](super::mirage)). Plain F
    /// casts at once instead (`Command::Ability`). Only a unit whose type casts Mirage takes it, not an illusion (the
    /// gate), whatever its energy at the press.
    Mirage => tag 50 { ends_at: EndsAt::Stands, tethered_ok: true },
    /// `systems/mechanics/energy_and_effects.md > Cast archetypes > Targeted unit cast` and
    /// `systems/mechanics/energy_and_effects.md > Queueing`: the unit casts its targeted unit cast whose effect is `spell` on the unit `target`, closing in first to the cast's range
    /// if it has one, and following a target that moves ([`cast_on`](super::cast_on)). It casts if it has the energy
    /// and the target is still one the cast takes, paying then, else it is dropped. The first unit in id order that may
    /// cast it takes it, its energy judged at the press unless it is queued (the gate).
    CastOn { spell: OnUnitEffect, target: ObjectId } => tag 51 {},
    /// `systems/mechanics/energy_and_effects.md > Cast archetypes > Targeted direction cast`: the unit turns until the
    /// direction to `at`, space units, is within its CastArc, then casts the area ability `ability` aimed toward it and
    /// stands ([`cast_toward`](super::cast_toward)); dropped if it may no longer cast it then, its energy judged then.
    /// An ability cast round its caster (Inspire) has no turn: cast where the unit stands at its turn. Given by a
    /// `Command::Cast` aimed outside its caster's CastArc, or replacing a cast order (`Sim::casts_at_once`), or as
    /// the Shift-queued form of a unit's area ability (`systems/mechanics/energy_and_effects.md > Queueing`): a
    /// `Command::Order` of it without Shift is refused (the gate).
    CastToward { ability: AreaAbility, at: Vec2 } => tag 52 { moves: true },
    /// `systems/mechanics/energy_and_effects.md > Queueing` and `systems/mechanics/ability_cooldowns.md`: the unit's
    /// cast on itself whose effect is `spell` as a step of the queue, cast where it stands when its turn comes if it
    /// may then (its cooldown and its energy judged then), else dropped ([`cast_self`](super::cast_self)). A Stasis
    /// that goes off drops the orders behind it (`factions/colonists/units/psion.md > Preservation`). Only a unit whose
    /// type has the cast takes it, not an illusion (the gate); without Shift, only one that may cast it now.
    CastSelf { spell: OnSelfEffect } => tag 53 { ends_at: EndsAt::Stands, tethered_ok: true },
    /// `systems/mechanics/anchored_teleport.md > Stage 2: teleport` (both stages Shift-queueable): the unit's anchor
    /// launch toward `at` as a step of the queue, from where it stands when its turn comes if it may launch then, else
    /// dropped ([`anchor`](super::anchor)). Only a unit whose type launches one takes it, not an illusion (the gate);
    /// without Shift, only one that may launch now.
    PhaseAnchor { at: Vec2 } => tag 54 { ends_at: EndsAt::Stands, tethered_ok: true },
    /// `systems/mechanics/anchored_teleport.md > Stage 2: teleport`: the unit's teleport to its anchor as a step of the
    /// queue, if its anchor still flies when its turn comes, else dropped ([`anchor`](super::anchor)). Only a unit
    /// whose anchor flies at the press takes it, Shift or not (the gate).
    PhaseShift => tag 55 {},
    /// `factions/colonists/units/carrier.md > Launch Talons`: a Hangar carrier stands and launches the passengers
    /// aboard as it starts, one at a time, each sent to Attack the enemy `target` or Attack-move to its point (any
    /// other object's position) ([`launch_talons`](super::launch_talons), `Sim::step_launch_talons`). Only a Hangar
    /// carrier with a passenger aboard takes it (the gate).
    LaunchTalons(target: Target) => tag 56 { ends_at: EndsAt::Stands },
    /// `factions/syndicate/units/guard.md > Sonic Grenade (ability)`, `factions/syndicate/units/grenadier.md > EMP
    /// Grenade (ability)`: the unit walks into its weapon's Range of `at`, space units, if it is out of it, then
    /// throws its grenade there
    /// ([`throw_grenade`](super::throw_grenade), `crate::grenades`); dropped if it no longer carries one then.
    /// Every unit that carries one takes it, Shift or not (the gate), from a `Command::Cast` of the ability or a
    /// `Command::Order` of it.
    ThrowGrenade { at: Vec2 } => tag 57 { moves: true },
    /// `systems/mechanics/suicide_charge.md > Rules`: the unit charges the object `target`, following it as it moves,
    /// and is destroyed in its blast on touching it ([`suicide_charge`](super::suicide_charge),
    /// `crate::suicide_charge`); the order ends, the unit standing, once its owner no longer sees the target, unless it
    /// remembers it (a structure). Every unit whose charge reaches the target takes it, if its owner has the charge's
    /// technology (the gate).
    SuicideCharge(target: ObjectId) => tag 58 { by_knowledge: true, moves: true },
}

#[cfg(test)]
pub(super) mod tests {
    use std::collections::BTreeSet;

    use super::*;

    /// One order of each kind.
    pub(crate) fn one_of_each() -> Vec<OrderKind> {
        let point = Vec2::new(48.5, 80.25);
        vec![
            OrderKind::Move(Target::Point(point)),
            OrderKind::Move(Target::Object(ObjectId(3))),
            OrderKind::Attack(ObjectId(3)),
            OrderKind::AttackMove(point),
            OrderKind::Patrol(point),
            OrderKind::Hold,
            OrderKind::Stop,
            OrderKind::Gather(ObjectId(4)),
            OrderKind::DropOff(ObjectId(5)),
            OrderKind::Deploy {
                origin: TilePos::new(7, 3),
            },
            OrderKind::Enter(ObjectId(6)),
            OrderKind::AttackGround(point),
            OrderKind::Build {
                kind: ObjectKind::Tunnel,
                origin: TilePos::new(9, 4),
                orientation: BuildingOrientation {
                    rotation: crate::object::Rotation::R90,
                    flip_h: false,
                    flip_v: true,
                },
            },
            OrderKind::Build {
                kind: ObjectKind::Tunnel,
                origin: TilePos::new(9, 4),
                orientation: BuildingOrientation::default(),
            },
            OrderKind::Assist(ObjectId(7)),
            OrderKind::Repair(ObjectId(8)),
            OrderKind::Shroud,
            OrderKind::Reverse(point),
            OrderKind::TargetLock(ObjectId(9)),
            OrderKind::Launch,
            OrderKind::Rebase(ObjectId(10)),
            OrderKind::ReturnToBase,
            OrderKind::VehicleDeploy {
                into: ObjectKind::ArtilleryRigDeployed,
            },
            OrderKind::UnloadAll,
            OrderKind::UnloadAllAt(Vec2::new(7.0, 8.0)),
            OrderKind::Load(ObjectId(13)),
            OrderKind::Drop(Vec2::new(9.0, 10.0)),
            OrderKind::PickUpSupplies(ObjectId(11)),
            OrderKind::DropOffSupplies(ObjectId(12)),
            OrderKind::AttachToTower(ObjectId(12)),
            OrderKind::Thrust(Vec2::new(70.0, 80.0)),
            OrderKind::LayMine(Vec2::new(90.0, 100.0)),
            OrderKind::VehicleDeployAt {
                into: ObjectKind::Outpost,
                origin: TilePos::new(3, 4),
                orientation: BuildingOrientation::default(),
            },
            OrderKind::VehicleDeployAt {
                into: ObjectKind::Outpost,
                origin: TilePos::new(3, 4),
                orientation: BuildingOrientation {
                    rotation: crate::object::Rotation::R90,
                    flip_h: false,
                    flip_v: false,
                },
            },
            OrderKind::Relay { prism: ObjectId(14) },
            OrderKind::Land(ObjectId(15)),
            OrderKind::Mirage,
            OrderKind::CastOn {
                spell: OnUnitEffect::Mark,
                target: ObjectId(16),
            },
            OrderKind::CastToward {
                ability: AreaAbility::Suppress,
                at: Vec2::new(11.0, 12.0),
            },
            OrderKind::CastSelf {
                spell: OnSelfEffect::Stasis,
            },
            OrderKind::PhaseAnchor {
                at: Vec2::new(13.0, 14.0),
            },
            OrderKind::PhaseShift,
            OrderKind::LaunchTalons(Target::Object(ObjectId(17))),
            OrderKind::ThrowGrenade {
                at: Vec2::new(15.0, 16.0),
            },
            OrderKind::SuicideCharge(ObjectId(18)),
        ]
    }

    #[test]
    fn every_kind_has_its_own_tag_and_name() {
        let tags: BTreeSet<u8> = OrderKind::SPECS.iter().map(|spec| spec.tag).collect();
        let names: BTreeSet<&str> = OrderKind::SPECS.iter().map(|spec| spec.name).collect();
        assert_eq!(tags.len(), OrderKind::SPECS.len());
        assert_eq!(names.len(), OrderKind::SPECS.len());
    }

    /// Each kind's place in an exhaustive match: a new kind doesn't compile until it has an arm here, and then
    /// [`no_two_kinds_hash_under_one_tag`] asks [`one_of_each`] for one of it.
    fn variant(kind: OrderKind) -> usize {
        match kind {
            OrderKind::Move { .. } => 0,
            OrderKind::Attack { .. } => 1,
            OrderKind::AttackMove { .. } => 2,
            OrderKind::Patrol { .. } => 3,
            OrderKind::Hold => 4,
            OrderKind::Stop => 5,
            OrderKind::Gather { .. } => 6,
            OrderKind::DropOff { .. } => 7,
            OrderKind::Deploy { .. } => 8,
            OrderKind::Enter { .. } => 9,
            OrderKind::AttackGround { .. } => 10,
            OrderKind::Build { .. } => 11,
            OrderKind::Assist { .. } => 12,
            OrderKind::Repair { .. } => 13,
            OrderKind::Shroud => 14,
            OrderKind::Reverse { .. } => 15,
            OrderKind::TargetLock { .. } => 16,
            OrderKind::Launch => 17,
            OrderKind::Rebase { .. } => 18,
            OrderKind::ReturnToBase => 19,
            OrderKind::VehicleDeploy { .. } => 20,
            OrderKind::UnloadAll => 21,
            OrderKind::UnloadAllAt { .. } => 22,
            OrderKind::Load { .. } => 23,
            OrderKind::Drop { .. } => 24,
            OrderKind::PickUpSupplies { .. } => 25,
            OrderKind::DropOffSupplies { .. } => 26,
            OrderKind::AttachToTower { .. } => 27,
            OrderKind::Thrust { .. } => 28,
            OrderKind::LayMine { .. } => 29,
            OrderKind::VehicleDeployAt { .. } => 30,
            OrderKind::Relay { .. } => 31,
            OrderKind::Land { .. } => 32,
            OrderKind::Mirage => 33,
            OrderKind::CastOn { .. } => 34,
            OrderKind::CastToward { .. } => 35,
            OrderKind::CastSelf { .. } => 36,
            OrderKind::PhaseAnchor { .. } => 37,
            OrderKind::PhaseShift => 38,
            OrderKind::LaunchTalons(_) => 39,
            OrderKind::ThrowGrenade { .. } => 40,
            OrderKind::SuicideCharge(_) => 41,
        }
    }

    const VARIANTS: usize = 42;

    /// The state hash of `kind` (`impl StateHash for OrderKind`).
    fn hashed(kind: &OrderKind) -> u64 {
        let mut h = crate::hash::StateHasher::new();
        crate::hash::StateHash::hash(kind, &mut h);
        h.finish()
    }

    /// No two kinds hash under one tag (`artifacts/director/hash-tags.md`): every variant is in [`one_of_each`], each
    /// hashes its row's tag first, a payload-less one that tag alone, and no two variants' tags are one.
    #[test]
    fn no_two_kinds_hash_under_one_tag() {
        let kinds = one_of_each();
        let covered: BTreeSet<usize> = kinds.iter().map(|&kind| variant(kind)).collect();
        assert_eq!(covered, (0..VARIANTS).collect(), "one_of_each lacks a variant");
        assert_eq!(OrderKind::SPECS.len(), VARIANTS);
        let mut tags = std::collections::BTreeMap::new();
        for kind in &kinds {
            let tag = kind.spec().tag;
            let other = *tags.entry(tag).or_insert(variant(*kind));
            assert_eq!(
                other,
                variant(*kind),
                "{kind:?} hashes under tag {tag}, as another kind"
            );
        }
        for kind in [
            OrderKind::Hold,
            OrderKind::Stop,
            OrderKind::Shroud,
            OrderKind::Launch,
            OrderKind::Mirage,
            OrderKind::PhaseShift,
        ] {
            let mut h = crate::hash::StateHasher::new();
            h.tag(kind.spec().tag);
            assert_eq!(hashed(&kind), h.finish(), "{kind:?} hashes its tag alone");
        }
        for (i, a) in kinds.iter().enumerate() {
            for b in &kinds[..i] {
                assert_ne!(hashed(a), hashed(b), "{a:?} and {b:?} hash alike");
            }
        }
    }

    /// Each kind's value comes back from its JSON form, which carries its name, and its spec is its row's.
    #[test]
    fn one_of_each_kind_survives_json() {
        let kinds = one_of_each();
        let named: BTreeSet<&str> = kinds.iter().map(|kind| kind.spec().name).collect();
        let all: BTreeSet<&str> = OrderKind::SPECS.iter().map(|spec| spec.name).collect();
        assert_eq!(named, all, "one_of_each lacks a kind");
        for kind in kinds {
            let json = serde_json::to_string(&kind).unwrap();
            assert!(json.contains(&format!("\"{}\"", kind.spec().name)), "{json}");
            assert_eq!(serde_json::from_str::<OrderKind>(&json).unwrap(), kind, "{json}");
            assert!(OrderKind::SPECS.contains(kind.spec()));
        }
    }

    /// The accessors read the payload: a Move names its object or holds its point, a Relay names its Prism.
    #[test]
    fn the_accessors_read_the_payload() {
        let at = Vec2::new(1.0, 2.0);
        assert_eq!(OrderKind::Move(Target::Point(at)).point(), Some(at));
        assert_eq!(OrderKind::Move(Target::Object(ObjectId(2))).target(), Some(ObjectId(2)));
        assert_eq!(OrderKind::Relay { prism: ObjectId(3) }.target(), Some(ObjectId(3)));
        assert_eq!(OrderKind::Thrust(at).target(), None);
        let mut drop = OrderKind::Drop(at);
        *drop.point_mut().unwrap() = Vec2::ZERO;
        assert_eq!(drop, OrderKind::Drop(Vec2::ZERO));
        assert_eq!(OrderKind::Hold.point(), None);
    }
}
