//! The behaviours' working state — the design's BaseBehaviorState (`systems/controls/behaviors.md >
//! BaseBehaviorState`): what a behaviour keeps from tick to tick. It is state like any other: serialized and
//! hashed, so a save loaded in the middle of a fight continues identically ([`hash`]).

mod hash;

use glam::Vec2;
use serde::{Deserialize, Serialize};

use super::Target;
use crate::ids::ObjectId;
use crate::progress::Progress;
use crate::units::Tick;

/// An enemy a unit engages on its own (`> AttackingObject` as a sub-behaviour of idle auto-targeting and of
/// AttackMove).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pursuit {
    pub target: ObjectId,
    /// The unit's current move is the approach to `target` (`MoveGoal::Object`), so the mover's status is this
    /// approach's outcome.
    pub chasing: bool,
    /// Per `> AttackingObject > Can't aim from where it stands`: the unit couldn't bring its
    /// weapon to bear on `target` from where it stood, and its current move takes it to this spot, from which it can
    /// (`orders::aim`). Left out of files while unset, and out of the hash, as [`AttackOrder`]'s fields.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repositioning: Option<Vec2>,
}

impl Pursuit {
    /// The pursuit of `target` as it starts: no move of its own yet.
    pub fn new(target: ObjectId) -> Self {
        Self {
            target,
            chasing: false,
            repositioning: None,
        }
    }
}

/// A target a unit gave up on, and the tick until which it doesn't pick it again
/// (`tuning::orders::Orders::give_up_retry_ticks`).
pub type Ignored = Option<(ObjectId, Tick)>;

/// `> BaseAutoTargeting > Active during Idle`: what a unit without an order is doing.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Auto {
    /// Scanning for ValidTarget enemies within SightRange.
    Watching { ignored: Ignored },
    /// Attacking an enemy it acquired; `origin` is the IdleOrigin, where it stood when it acquired it. `answering`: the
    /// enemy hit it (`> BaseAutoTargeting > Responding to attack while idle`), which it keeps beyond its acquisition
    /// reach (`orders::engage::idle`). Left out of files while unset, and out of the hash, as `Pursuit::repositioning`.
    Engaging {
        pursuit: Pursuit,
        origin: Vec2,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        answering: bool,
    },
    /// Beyond IdleLeashDistance: walking back to the IdleOrigin (`> MovingToLocation`, so without scanning).
    Returning,
}

impl Default for Auto {
    fn default() -> Self {
        Auto::Watching { ignored: None }
    }
}

/// `> AttackingObject`: the state of an Attack order.
///
/// The fields later added (`remembered`, `on_hold`, `backing_off`, `too_close`, `repositioning`, `shut_down`)
/// are left out of files while they are unset, and out of the hash ([`hash`]), so that states saved before they existed
/// still load.
#[derive(Copy, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AttackOrder {
    /// The unit's current move is the approach to the target.
    pub chasing: bool,
    /// The unit's owner has seen the target while the order ran. From then on, the target no longer visible to it
    /// ends the order at once (`> AttackingObject` 6); until then, a target it remembers is
    /// walked to (`remembered`). Optional in files.
    #[serde(default)]
    pub seen: bool,
    /// The owner doesn't see the target but remembers it (a structure), and the unit's current
    /// move is its walk to the target's last-known position. It engages nothing meanwhile, and engages the target
    /// again once the owner sees it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub remembered: bool,
    /// The unit may not attack now (its Riot Shield is up), so the order is on hold: the unit
    /// follows the target as a Move to it would (`orders::travel::approach`), with this state, and attacks again once
    /// it may.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_hold: Option<Approach>,
    /// Per `> AttackingObject > Target inside MinRange`: the target came inside the unit's MinRange,
    /// and the unit's current move is its back-off from it (`orders::engage::too_close`), given when the target stood
    /// here, to MinRange + 1 grid unit (which replaced's middle of the band). The
    /// unit engages nothing meanwhile, and engages the target again as the back-off ends.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backing_off: Option<Vec2>,
    /// The target is inside the unit's MinRange and the unit can't move to back off, or can't
    /// back off further, so it can't carry the order out. The step right after phase 5a
    /// ends the order, with the `Target too close` feedback (`Sim::step_too_close`).
    #[serde(default, skip_serializing_if = "is_false")]
    pub too_close: bool,
    /// Per `> AttackingObject > Can't aim from where it stands`: as
    /// [`Pursuit::repositioning`], the spot the unit's current move takes it to, from which it can bring its weapon to
    /// bear on the target.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repositioning: Option<Vec2>,
    /// The unit is out of ammo and rearms in its network, so the Attack standing means flying home to rearm
    /// (`factions/syndicate/units/specter.md > Attack`): the Tunnel it flies to and its flight there,
    /// an Enter's (`orders::enter`). Set by the step right after phase 5a (`Sim::step_unarmed`); its descent and its
    /// going in are the entries' (`Sim::step_entries`), and going in wipes its orders. Left out of files and of the
    /// hash while `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub home: Option<Home>,
    /// The unit was disabled while the order ran (`Sim::shut_down`), which dropped what it engaged: the order engages
    /// its target again as it next runs, once the unit is released (`crate::disabled`). Left out of files and of the
    /// hash while unset.
    #[serde(default, skip_serializing_if = "is_false")]
    pub shut_down: bool,
}

/// [`AttackOrder::home`]: the Tunnel an unarmed unit flies home to with its Attack standing, whether its flight
/// there has begun, and the flight and descent as an Enter's.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Home {
    pub tunnel: ObjectId,
    pub flying: bool,
    pub entry: Enter,
}

/// `> MovingToObject`: the state of a Move to an object. A followed unit that goes out of the owner's sight ends it
/// at once, so nothing of where it was is kept.
///
/// Its `remembered` is left out of files while unset, and out of the hash, as [`AttackOrder`]'s.
#[derive(Copy, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Approach {
    /// The unit's current move is the approach to the object.
    pub moving: bool,
    /// `> Completion`, Follow: the followed unit's position when this unit last stood within proximity of it, or
    /// stopped behind the units around it. It follows again once the unit has left proximity and that spot.
    pub parked: Option<Vec2>,
    /// The owner doesn't see the object but remembers it (a structure or a resource), and the
    /// unit's current move is its walk to the object's last-known position.
    #[serde(default, skip_serializing_if = "is_false")]
    pub remembered: bool,
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// `> AttackMovingToLocation`: one leg towards a point, engaging enemies on the way. An AttackMove order is one
/// leg; a Patrol is one after another.
///
/// The fields later added (`walking`, `resumed`, `rejected`, `chase`) are left out of files while they are
/// unset, and out of the hash ([`hash`]), as [`AttackOrder`]'s.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Leg {
    /// TargetLocation: this unit's own destination.
    pub to: Vec2,
    /// PathReference: the route planned when the leg began, from where it began; the leash is
    /// measured from it. Until the path is there (`planned`), the straight line. Kept after a fight (the walking path
    /// is planned again, `walking`), and replaced by the new path when the leg's own move re-routes, a detour.
    pub reference: Vec<Vec2>,
    /// `reference` is the planned path.
    pub planned: bool,
    /// The unit's current move is the leg's own, to `to`, so the mover's status is the leg's outcome.
    pub marching: bool,
    /// CurrentTarget.
    pub engaged: Option<Pursuit>,
    /// The path of the leg's own move while that isn't `reference`: the one planned after a fight,
    /// which doesn't replace the reference. Empty while the move's path is the reference, or has yet to come.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub walking: Vec<Vec2>,
    /// The leg's own move was given again after a fight, and its path is yet to come: it will be `walking`.
    #[serde(default, skip_serializing_if = "is_false")]
    pub resumed: bool,
    /// The reach rule (`orders::reach`): the enemies judged out of the unit's reach on this leg, by ascending id, at
    /// most `orders::reach::MAX_REJECTED`. Not a memory of them: each stands only while nothing its judgement depends
    /// on has changed (for a rejection by the reach rule, where the unit stands included), and saves judging the enemy
    /// again meanwhile.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rejected: Vec<Judged>,
    /// The judgement by which the unit goes after `engaged`, out of its weapon range: it is judged again once it
    /// no longer stands (`orders::travel::march`). `None` while the unit has only fought it within range.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chase: Option<Judged>,
}

/// What a judgement of an enemy by AttackMove's reach rule depended on, besides the leg's
/// PathReference (`orders::reach`).
///
/// Its `from` is left out of files while unset, and out of the hash, as [`AttackOrder`]'s fields.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Judged {
    pub target: ObjectId,
    /// Where the enemy stood.
    pub at: Vec2,
    /// The version of what the unit's owner knew of the obstacles (`PlayerKnowledge::version`; the sim's
    /// `nav_version` for a unit without an owner).
    pub knowledge: u32,
    /// Where the unit stood when it judged, for a rejection its own
    /// movement re-checks: one by the reach rule, the leash included (`tuning::orders::Orders::rejudge_self_su`).
    /// `None` for the judgement a chase goes by, and for the rejection of a chase given up by the Failure rule or lost
    /// to the fog, which keep the design's triggers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<Vec2>,
}

/// `> Patrolling`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Patrol {
    /// PatrolOrigin: where the unit was when the Patrol started executing.
    pub origin: Vec2,
    /// PatrolDestination: this unit's own destination.
    pub destination: Vec2,
    /// CurrentLeg: origin-to-destination (`true`) or destination-to-origin.
    pub outbound: bool,
    /// ConsecutiveFailedLegs (`> Failed legs`).
    pub failed_legs: u8,
    pub leg: Leg,
}

/// Where a worker is in its job (`factions/colonists/units/drone.md > Gathering`; `orders::gather`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GatherPhase {
    /// On its way to the order's patch, or to its spot ([`Gather::spot`]).
    ToPatch,
    /// At an occupied patch with no other patch free, or as close as it got to a patch it can't reach, since tick
    /// `since` (`factions/colonists/units/drone.md > Patch Occupancy (one Drone per patch)`). It looks again every
    /// `tuning::gathering::Gathering::recheck_ticks`, in the ticks that are multiples of it.
    Waiting { since: Tick },
    /// Mining the order's patch, which it occupies: `done` of MiningDuration frames
    /// (`economy::gathering::step` counts them and takes the load). `load`: for a load whose time is per resource
    /// (`LoadDef::per_resource`), its size and time as its first frame fixed them, while they differ from the type's
    /// full load (`LoadDef::carry_capacity` in `LoadDef::pick_up_ticks`), which `None` stands for. Optional in files.
    Mining {
        done: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        load: Option<MiningLoad>,
    },
    /// Carrying its load to the drop-off.
    ToDropOff,
    /// Within DropOffReach of the hatch of [`Gather::node`] since tick `since`, waiting for its turn there
    /// (`factions/syndicate/units/agent.md > Gathering rules > Waiting at the hatch`): the first to arrive delivers
    /// next, and a waiting worker waits as long as it takes and never gives up. Only at a drop-off with hatches
    /// (`defs::DropOff::Hatches`), which takes one worker at a time.
    AtHatch { since: Tick },
    /// Unloading at [`Gather::node`]: `done` of DropOffDuration frames (`economy::gathering::step` counts them and
    /// credits the bank).
    DroppingOff { done: u32 },
    /// The load was delivered in the last tick's economy phase: the behaviour decides what comes next.
    Delivered,
}

/// A load's size and time, fixed as its mining starts (`GatherPhase::Mining`; `factions/colonists/units/drone.md >
/// Gathering`): a research that completes in the middle changes the next load.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MiningLoad {
    /// What it takes from the patch, at most: the patch may have less left when its mining ends.
    pub amount: u32,
    /// Its mining's frames.
    pub ticks: u32,
}

/// The state of a Gather or a Drop Off order (`orders::gather`).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Gather {
    pub phase: GatherPhase,
    /// The drop-off the worker is returning to, or unloading at: its AssignedDropOff as the return leg read it
    /// (`factions/colonists/units/drone.md > Assigned Drop-off`), or a Drop Off order's own.
    pub node: Option<ObjectId>,
    /// The unit's current move is this phase's leg, so the mover's status is the leg's outcome.
    pub moving: bool,
    /// The leg to the drop-off ended short of it: the next one begins no sooner than this tick
    /// (`tuning::gathering::Gathering::leg_retry_ticks`). 0 while no leg has.
    pub retry_at: Tick,
    /// Where the order's patch is, its centre, while the worker can't go by the patch itself: out of its owner's sight,
    /// where the owner remembers it, and once it has left the game, where it was (`factions/colonists/units/drone.md >
    /// Patch Occupancy > A patch that runs out`). Gone to the owner, the
    /// patch counts as an occupied one: the worker heads for its spot and looks for another patch there.
    /// Meanwhile the order may name a patch that is gone (`orders::Order::outlives_target`). `None` while the owner
    /// sees the patch. Optional in files.
    #[serde(default)]
    pub spot: Option<Vec2>,
    /// Per `systems/mechanics/gathering.md > When a Gather ends`: the worker found no patch left
    /// within its search radius. It delivers the load it carries, and then the order is complete. Optional in files.
    #[serde(default)]
    pub ending: bool,
}

impl Gather {
    /// A job that begins in `phase`.
    pub fn new(phase: GatherPhase) -> Self {
        Self {
            phase,
            node: None,
            moving: false,
            retry_at: 0,
            spot: None,
            ending: false,
        }
    }

    /// The job goes on in `phase`, whose leg hasn't begun.
    pub fn enter(&mut self, phase: GatherPhase) {
        self.phase = phase;
        self.moving = false;
        self.retry_at = 0;
    }
}

/// The state of a worker's walk to its site (`orders::build`): a Deploy order's (`crate::deploy`) and a Build order's
/// (`crate::construction::site`).
///
/// Its `spot` is left out of files while unset, and out of the hash, as [`AttackOrder`]'s later fields.
#[derive(Copy, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SiteWalk {
    /// The worker's walk to its site is over: the step right after phase 5a starts its deployment
    /// or its site, or fails the order (`Sim::step_deployments`).
    pub arrived: bool,
    /// A worker that shares builds (`UnitDef::shares_builds`, the Recruit): its own spot beside the footprint,
    /// where its walk goes, once the spots' step gave it one (`crate::spot_work`). `None` for a
    /// worker that walks to the footprint's centre (a Drone, an Agent). Optional in files.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spot: Option<Vec2>,
}

/// The state of an order a unit carries out from its own spot beside a footprint (`crate::spot_work`): an
/// Assist's (`orders::assist`).
#[derive(Copy, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SpotWork {
    /// Its spot beside the footprint, where it walks, once the spots' step gave it one: one that no
    /// other unit working there claims.
    pub spot: Option<Vec2>,
}

/// The state of a Repair order (`orders::repair`), by what it repairs: a building from a spot beside it, a
/// vehicle by following it.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum RepairWork {
    /// A building's repairer: its own spot beside the footprint, as an Assist's ([`SpotWork`], `crate::spot_work`).
    Spot(SpotWork),
    /// A vehicle's repairer: its Follow of the vehicle, as a Move to a unit's ([`Approach`], `orders::travel`).
    Follow(Approach),
}

/// The state of an Enter order (`orders::enter`, `crate::network`).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Enter {
    /// The unit's walk to the entry path is over, wherever it ended: the step right after phase 5a takes the unit
    /// into the structure being entered if it got there, and ends the order if it didn't (`Sim::step_entries`).
    /// Never set for an air unit, whose flight to the air entry door goes on until it is in
    /// (`orders::enter`).
    pub walked: bool,
    /// An air unit's descent into the air entry door (it **descends** into the entry door
    /// over **16 frames (1 s)**, `UnitDef::air_door_ticks`): the ticks of it done. It stays on the map
    /// meanwhile, an air target, flying on to the door's centre, and goes in once the descent is over, wherever a push
    /// of the air units' separation left it (`Sim::step_entries`). A new order ends the Enter and its descent with it:
    /// **Placeholder (not in the design: an order during the descent)**. Left out of files and of the hash while
    /// `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub descent: Option<Progress>,
}

/// The state of an Attack Ground order (`orders::attack_ground`).
///
/// The fields later added (`backing_off`, `too_close`, `repositioning`) are left out of files while
/// they are unset, and out of the hash ([`hash`]), as [`AttackOrder`]'s, so that states saved before they existed still
/// load.
#[derive(Copy, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AttackGround {
    /// The unit's current move is this order's walk into range. While it is, the mover's status is the move's
    /// outcome.
    pub moving: bool,
    /// For a location (`> AttackingLocation`, as `> AttackingObject > Target inside
    /// MinRange`): as [`AttackOrder::backing_off`], the location came inside the unit's MinRange, and the unit's
    /// current move is its back-off from it (`orders::engage::too_close`, an Attack's own), the location itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backing_off: Option<Vec2>,
    /// As [`AttackOrder::too_close`], for a location: it is inside the unit's MinRange and the unit can't move
    /// to back off, or can't back off further, so it can't carry the order out. The step
    /// right after phase 5a ends the order, with the `Target too close` feedback (`Sim::step_too_close`).
    #[serde(default, skip_serializing_if = "is_false")]
    pub too_close: bool,
    /// Per `> AttackingLocation` (Can't aim from where it stands applies): as
    /// [`AttackOrder::repositioning`], the spot the unit's current move takes it to, from which it can bring its
    /// weapon to bear on the location (`orders::aim`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repositioning: Option<Vec2>,
}

/// The state of the current order's behaviour.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Behaviour {
    /// `> MovingToLocation`, `> StoppingBehavior`: the mover's status says it all.
    #[default]
    Plain,
    Attack(AttackOrder),
    Approach(Approach),
    AttackMove(Leg),
    Patrol(Patrol),
    /// `> HoldingPosition`: the enemy the unit engages from where it stands.
    Hold {
        target: Option<ObjectId>,
    },
    /// A worker's job, for a Gather and a Drop Off order alike (`factions/colonists/units/drone.md > Gathering`).
    Gather(Gather),
    /// A Drone on its way to deploy (`factions/colonists/economy.md > Beacon Deployment > Deploy Command`).
    Deploy(SiteWalk),
    /// A unit on its way into the structure being entered, a Tunnel or a building that holds units
    /// (`systems/controls/commands.md > Enter`).
    Enter(Enter),
    /// A unit attacking a location (`systems/controls/command_behaviors.md > AttackingLocation`).
    AttackGround(AttackGround),
    /// A worker on its way to build (`core/entities.md > Placement Validation > Worker-Built Structures`).
    Build(SiteWalk),
    /// A worker building a site from outside, from its own spot beside it (`factions/cults/economy.md > Assist
    /// Construction Command`).
    Assist(SpotWork),
    /// A repairer at a damaged own building or vehicle (`factions/cults/units/recruit.md > Repair`).
    Repair(RepairWork),
    /// A vehicle deploying into its pair's other type (`crate::vehicle_deploy`): the
    /// progress is the order's behaviour state, hashed with the orders; its frames done of the type's, which the
    /// step right before phase 5a counts.
    VehicleDeploy(Progress),
    /// A unit's thrust (`crate::thrust`; `factions/syndicate/units/prism.md > Movement`): whether it has spent its
    /// charge and started its burst, which its order waits out.
    Thrust {
        fired: bool,
    },
    /// A Landing carrier's Load (`crate::carry`, `super::unload`): whether its unit has been sent onto it, once
    /// it was down beside it (`Sim::step_loads`).
    Load {
        called: bool,
    },
    /// A carrier's Drop (`crate::paradrop`, `super::unload`): whether its flight to the point was sent; once it got
    /// there, the tick its next passenger jumps at (`Sim::step_drops`); how many stayed aboard, with no spot to land on.
    Drop {
        sent: bool,
        next: Option<crate::units::Tick>,
        skipped: u32,
    },
    /// A unit's Lay Mine (`super::lay_mine`): once its drive has ended, the tick its laying is done, which the step right
    /// after phase 5a lays the mine in (`Sim::step_lays`).
    LayMine {
        until: Option<crate::units::Tick>,
    },
    /// A Hangar carrier's Launch Talons (`super::launch_talons`, `Sim::step_launch_talons`).
    LaunchTalons(LaunchStream),
}

/// A Launch Talons under way (`super::launch_talons`): set by the step's first look at it, in the tick it started.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LaunchStream {
    /// The passengers aboard as it started, longest aboard first: the only ones it launches.
    pub units: Vec<ObjectId>,
    /// How many of them have left.
    pub out: u32,
    /// The tick the next one leaves at; `None` before the step's first look.
    pub next: Option<crate::units::Tick>,
    /// What each is sent at: an enemy to Attack, or a point to Attack-move to; `None` before the step's first look.
    pub target: Option<Target>,
}

impl Leg {
    /// The object ids the leg refers to.
    fn targets(&self) -> impl Iterator<Item = ObjectId> + '_ {
        let rejected = self.rejected.iter().map(|judged| judged.target);
        let chase = self.chase.iter().map(|judged| judged.target);
        (self.engaged.iter().map(|p| p.target)).chain(rejected).chain(chase)
    }

    fn forget(&mut self, is_gone: &impl Fn(ObjectId) -> bool) {
        if self.engaged.is_some_and(|p| is_gone(p.target)) {
            self.engaged = None;
        }
        self.rejected.retain(|judged| !is_gone(judged.target));
        if self.chase.is_some_and(|judged| is_gone(judged.target)) {
            self.chase = None;
        }
    }
}

fn forget_ignored(ignored: &mut Ignored, is_gone: &impl Fn(ObjectId) -> bool) {
    if ignored.is_some_and(|(id, _)| is_gone(id)) {
        *ignored = None;
    }
}

impl Behaviour {
    /// The objects the state refers to, besides the order's own target.
    pub(crate) fn targets(&self) -> Vec<ObjectId> {
        match self {
            Behaviour::Plain | Behaviour::Approach(_) => Vec::new(),
            Behaviour::Attack(state) => state.home.iter().map(|home| home.tunnel).collect(),
            Behaviour::AttackMove(leg) => leg.targets().collect(),
            Behaviour::Patrol(patrol) => patrol.leg.targets().collect(),
            Behaviour::Hold { target } => target.iter().copied().collect(),
            Behaviour::Gather(gather) => gather.node.iter().copied().collect(),
            Behaviour::Deploy(_) | Behaviour::Enter(_) | Behaviour::Build(_) | Behaviour::AttackGround(_) => Vec::new(),
            Behaviour::Assist(_) | Behaviour::Repair(_) | Behaviour::VehicleDeploy(_) => Vec::new(),
            Behaviour::Thrust { .. } | Behaviour::Load { .. } | Behaviour::Drop { .. } => Vec::new(),
            Behaviour::LayMine { .. } | Behaviour::LaunchTalons(_) => Vec::new(),
        }
    }

    /// The removal path (`Sim::remove_objects`): drops every reference to an object that is gone. The behaviour
    /// carries on without it in its next tick.
    pub(crate) fn forget(&mut self, is_gone: &impl Fn(ObjectId) -> bool) {
        match self {
            Behaviour::Plain | Behaviour::Approach(_) | Behaviour::Deploy(_) => {}
            // Its Tunnel gone, the step right after phase 5a finds it another (`Sim::step_unarmed`).
            Behaviour::Attack(state) => {
                if state.home.is_some_and(|home| is_gone(home.tunnel)) {
                    state.home = None;
                }
            }
            Behaviour::Enter(_) | Behaviour::Build(_) | Behaviour::AttackGround(_) | Behaviour::Assist(_) => {}
            Behaviour::Repair(_)
            | Behaviour::VehicleDeploy(_)
            | Behaviour::Thrust { .. }
            | Behaviour::Load { .. }
            | Behaviour::Drop { .. }
            | Behaviour::LayMine { .. }
            | Behaviour::LaunchTalons(_) => {}
            Behaviour::AttackMove(leg) => leg.forget(is_gone),
            Behaviour::Patrol(patrol) => patrol.leg.forget(is_gone),
            Behaviour::Hold { target } => {
                if target.is_some_and(is_gone) {
                    *target = None;
                }
            }
            // The drop-off is gone: the return leg picks another, and an unloading starts over there
            // (`orders::gather`, `economy::gathering::step`).
            Behaviour::Gather(gather) => {
                if gather.node.is_some_and(is_gone) {
                    gather.node = None;
                    gather.moving = false;
                    gather.retry_at = 0;
                }
            }
        }
    }
}

impl Auto {
    pub(crate) fn targets(&self) -> Vec<ObjectId> {
        match self {
            Auto::Watching { ignored } => ignored.iter().map(|&(id, _)| id).collect(),
            Auto::Engaging { pursuit, .. } => vec![pursuit.target],
            Auto::Returning => Vec::new(),
        }
    }

    pub(crate) fn forget(&mut self, is_gone: &impl Fn(ObjectId) -> bool) {
        match self {
            Auto::Watching { ignored } => forget_ignored(ignored, is_gone),
            Auto::Engaging { pursuit, .. } if is_gone(pursuit.target) => *self = Auto::default(),
            Auto::Engaging { .. } | Auto::Returning => {}
        }
    }
}
