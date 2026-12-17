//! Things that happened during a tick, for the client (effects, sounds, UI
//! notifications). Events are informational output only: the sim never reads them.

use glam::Vec2;
use serde::{Deserialize, Serialize};

use crate::augmentation::AugmentOrder;
use crate::defs::{AreaAbility, ObjectKind, Resource, Tech};
use crate::economy::ArmyResource;
use crate::ids::{ObjectId, PlayerId};
use crate::orders::OrderKind;
use crate::placement::PlacementCheck;
use crate::production::Refusal;
use crate::scenario::BuildingOrientation;
use crate::tether::Fall;
use crate::units::{Tick, TilePos};
use crate::vision::Hiding;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum SimEvent {
    Spawned(ObjectId),
    /// The object left the game (`Sim::remove_objects`), after its `Died` event if it was destroyed (or its
    /// `Crushed`).
    Removed(ObjectId),
    /// A Supply Delivery Station received a delivery.
    SuppliesDelivered {
        station: ObjectId,
        amount: u32,
    },
    /// A pick-up took the last Supply from `station` (`factions/syndicate/units/agent.md > Gathering > Supplies`):
    /// one event for each player whose workers gather there, `owner`, in id order. The client shows a
    /// placeholder for the notification (`crate::economy::stations`).
    SupplyStationEmpty {
        station: ObjectId,
        owner: PlayerId,
    },
    /// A unit gave up a move: it found no path (`docs/movement.md > 4`,
    /// `systems/controls/command_behaviors.md > MovingToLocation > Failure`).
    MoveFailed {
        unit: ObjectId,
    },
    /// An attack took effect: `attacker`'s Firing phase ended on `target` (`systems/combat.md > Firing`). The
    /// positions of both, space units, for drawing the shot. Its damage follows as a [`SimEvent::Hit`]. A single-target
    /// attack's only: a projectile's launch and its blast have events of their own ([`SimEvent::ProjectileLaunched`],
    /// [`SimEvent::Blast`]). A TailDisjointed shot's `to` is the location it locked, not where `target` stands
    /// (`systems/combat.md > TailDisjointed`): `target` is whatever was there at the end of Firing, the object it was
    /// aimed at or another in its place (`crate::combat`); one that hit nothing is a [`SimEvent::Missed`].
    Attacked {
        attacker: ObjectId,
        target: ObjectId,
        from: Vec2,
        to: Vec2,
    },
    /// `target` lost `damage` HP and `shield_damage` Shields to `attacker`'s attack (`systems/combat.md >
    /// SingleTargetDamage`, `systems/combat.md > Shields > Shield Damage Resolution`; `combat::resolve`): Shields that
    /// take all of it leave the HP untouched (`damage` 0).
    Hit {
        attacker: ObjectId,
        target: ObjectId,
        damage: f32,
        /// Optional in files (0), so that the states saved before it existed still load.
        #[serde(default)]
        shield_damage: f32,
    },
    /// The object was destroyed: its HP reached 0, or it was a drone that ended (`crate::tether`): it fell
    /// ([`SimEvent::DroneFell`]), or its explosion spent it, or it was an aircraft landed on an Airfield that
    /// was destroyed (`crate::landing`, `Sim::landed_on`). What it was and where, since its `Removed` event follows
    /// in the same tick.
    Died {
        id: ObjectId,
        kind: ObjectKind,
        owner: Option<PlayerId>,
        pos: Vec2,
        /// Whom it was hidden from as it died (`Hiding::of`), so that the client shows its death
        /// to none of them. Optional in files (hidden from nobody).
        #[serde(default)]
        hiding: Hiding,
    },
    /// `plate`'s last load emptied its Space Crystals patch: from now on it mines the residual rate, and the patch
    /// stays under it with 0 left until the plate is gone (`factions/gdo/economy.md > ExtractionPlate > Depleted
    /// patch under a plate`).
    PatchDepleted {
        patch: ObjectId,
        plate: ObjectId,
    },
    /// `producer` took a `Train` command: a unit of `kind` was paid for and joined its BuildQueue
    /// (`factions/gdo/structures/barracks.md`).
    ProductionQueued {
        producer: ObjectId,
        kind: ObjectKind,
    },
    /// `producer` received a `Train` command that other producers took, and didn't queue the unit itself (for the
    /// "insufficient resources" feedback).
    ProductionRefused {
        producer: ObjectId,
        kind: ObjectKind,
        reason: Refusal,
    },
    /// A unit of `kind` left `producer`'s BuildQueue unbuilt and `refund` Space Crystals went back to its owner:
    /// cancelled by a command, or refunded as the producer left the game.
    ProductionCancelled {
        producer: ObjectId,
        kind: ObjectKind,
        refund: u32,
    },
    /// `producer`'s unit at the front of its queue can't start: its owner's army cap, `reason` (the GDO's Unit
    /// Control, the Colonists' Beacon Capacity), has no room for it, and the producer waits at 0% until there is.
    /// Placeholder for the notification: raised once, in the tick the wait begins (`sim/producers/step.rs`).
    ProductionWaiting {
        producer: ObjectId,
        reason: ArmyResource,
    },
    /// `producer` released `unit` into its exit doorway (`core/entities.md > Structure Type > Exit Doorway`), after
    /// the unit's `Spawned` event; or, at a producer that trains the units inside it (`sim/producers/pool.rs`), let
    /// out `unit`, one of them, trained into its new type, after its `KindChanged`, or augmented by the order it
    /// finished (an Altar's): the same object, with no `Spawned`.
    UnitProduced {
        producer: ObjectId,
        unit: ObjectId,
    },
    /// `constructor` finished its CurrentConstruction, a `kind`: it now holds it ready to place (ReadyToPlace;
    /// `factions/gdo/structures/deployment_center.md`, `crate::construction`).
    ConstructionCompleted {
        constructor: ObjectId,
        kind: ObjectKind,
    },
    /// `constructor` gave up its CurrentConstruction or its ReadyToPlace, a `kind`, and `refund` Space Crystals went
    /// back to its owner (`factions/gdo/structures/deployment_center.md > Cancellation`): cancelled by a command (in
    /// full while constructing, 75% rounded down once ready), or refunded as the constructor left the game (before
    /// its `Removed` event).
    ConstructionCancelled {
        constructor: ObjectId,
        kind: ObjectKind,
        refund: u32,
    },
    /// `constructor` placed its ready building, which is now the object `structure` (its `Spawned` event comes
    /// first).
    StructurePlaced {
        constructor: ObjectId,
        structure: ObjectId,
    },
    /// A Place that the placement check refused when it was applied: `constructor` keeps its
    /// ready `kind`, which was to go with the top-left tile of its footprint at `origin`, turned by `orientation`,
    /// and `problems` says why. The one command the sim reports refusing (`Sim::validate` gives
    /// `Reject::Unplaceable`); the client validates a Place before it sends it, so this tells it that the game
    /// changed in between, e.g. a unit walked onto the footprint. A Warp In refused the same way says so too: its
    /// Beacon is the `constructor`, and stays a Beacon, and `origin` is that of the footprint derived from it
    /// (`crate::transform::warp_in_footprint`; `Sim::warp_in_check`).
    PlacementRefused {
        constructor: ObjectId,
        kind: ObjectKind,
        origin: TilePos,
        orientation: BuildingOrientation,
        problems: PlacementCheck,
    },
    /// `player` was defeated in this tick: they own no structure any more (`core/game_rules.md > Defeat Condition`),
    /// and their remaining units became neutral (`core/game_rules.md > On Defeat`). Under
    /// `SimConfig::defeat_when_nothing_left` (the Arena's) they own no unit either, held ones included, and illusions,
    /// launched drones and mines don't count (`core/arena.md > After a fight`).
    PlayerDefeated {
        player: PlayerId,
    },
    /// The game ended in this tick, after its `PlayerDefeated` events (`core/game_rules.md > End of Game`):
    /// `winners` see Victory, every other player Defeat; none for a draw, which everyone sees
    /// (`crate::Sim::outcome`, [`crate::economy::Outcome`]).
    GameOver {
        winners: Vec<PlayerId>,
    },
    /// `worker` finished unloading at `drop_off`, and `amount` of `resource` entered its owner's bank
    /// (`factions/colonists/economy.md > Egress Node > Drop Off`; `crate::economy::gathering`): Space Crystals, or
    /// Supplies at a Tunnel's Supplies hatch.
    ResourcesDelivered {
        worker: ObjectId,
        drop_off: ObjectId,
        amount: u32,
        #[serde(default)]
        resource: Resource,
    },
    /// Object `id` changed its kind in place, from `from` to `to`, and is still the same object
    /// (`Sim::change_kind`): a Drone deploying into a Beacon, a Beacon warping in a building, a Legionnaire converting
    /// its weapon, or one of these cancelled. The client draws the object anew and keeps it selected as its new kind
    /// (`docs/architecture/client-architecture-visuals.md > Client architecture`).
    KindChanged {
        id: ObjectId,
        from: ObjectKind,
        to: ObjectKind,
    },
    /// Object `id` finished transforming into its kind `kind` (`crate::transform`): a building warped in from a
    /// Beacon (`factions/colonists/economy.md > Warp In`) now works, a Beacon deployed from a Drone
    /// (`factions/colonists/economy.md > Beacon Deployment`, `crate::deploy`) is one for good.
    TransformCompleted {
        id: ObjectId,
        kind: ObjectKind,
    },
    /// Object `id` gave up transforming into a `kind` by a command, and `refund` Space Crystals went back to its
    /// owner (`factions/colonists/economy.md > Warp In > Cancel Warp In`). Its `KindChanged` back
    /// to what it was follows.
    TransformCancelled {
        id: ObjectId,
        kind: ObjectKind,
        refund: u32,
    },
    /// Drone `drone`'s Deploy failed at the end of its walk (`factions/colonists/economy.md > Beacon Deployment >
    /// Placement`; `crate::deploy`): the Beacon was to go on the footprint whose top-left tile is `origin`.
    /// `problems` are those the check of the site found on arrival, on the truth (a structure
    /// hidden in the fog, say, or a ground unit on the footprint), and none if the Drone stopped short of the
    /// footprint. For the feedback line (a placeholder until notifications are designed).
    DeployFailed {
        drone: ObjectId,
        origin: TilePos,
        problems: PlacementCheck,
    },
    /// `unit` walked into `tunnel`'s entry path and left the map for its owner's Tunnel Network
    /// (`factions/syndicate/tunnels.md > Tunnel Network > Walking in`; `crate::network`, `Sim::step_entries`). It
    /// keeps its id, and is no longer among the sim's objects: no `Removed` follows. The client drops it from the
    /// selection and keeps it in its control groups.
    EnteredNetwork {
        unit: ObjectId,
        tunnel: ObjectId,
    },
    /// `unit` came out of the Tunnel Network on `tunnel`'s exit path, and is among the sim's objects again, with the
    /// id it had (`factions/syndicate/tunnel_menus.md > EjectMenu`; `Sim::step_ejections`): ejected by its player, or
    /// sent out by a surface rally point (`factions/syndicate/structures/README.md > Rally Point Behavior`). No
    /// `Spawned` comes with it.
    LeftNetwork {
        unit: ObjectId,
        tunnel: ObjectId,
    },
    /// `unit`'s Enter order on `target`, a Tunnel or a building that holds units, ended without it going in
    /// (`factions/syndicate/tunnels.md > Tunnel Network > Walking in`): its walk ended short of the entry path, or the
    /// target no longer suits it, or (`full`) the unit got to a building's entry path with no room in its pool
    /// (`factions/cults/structures/README.md > Entering pool buildings`). For the
    /// feedback line, and for counting those that give up.
    EnterFailed {
        unit: ObjectId,
        target: ObjectId,
        full: bool,
    },
    /// `unit` walked into `building`'s entry path and went inside, into its pool (`crate::holding`;
    /// `systems/controls/commands.md > Enter`). It keeps its id, and is held off the map (`network::Place::Building`),
    /// as in a Tunnel Network: no `Removed` follows.
    EnteredBuilding {
        unit: ObjectId,
        building: ObjectId,
    },
    /// `unit`, ejected (`HoldCommand::EjectAll`) or released (`ProductionCommand::Release`), came
    /// out of `building` into its exit doorway, and is among the sim's objects again, with the id it had
    /// (`factions/cults/structures/armory.md > Eject All`; `Sim::step_holding`). No `Spawned` comes with it.
    LeftBuilding {
        unit: ObjectId,
        building: ObjectId,
    },
    /// `unit` was inside `building` as the building left the game, and came out alive inside its former
    /// footprint, idle (`factions/cults/economy.md > Cults Building Mechanics > Evacuation on Destruction`;
    /// `Sim::evacuate`), a unit whose training had finished as its new type, after its `KindChanged`, and
    /// one whose augmentation had finished augmented. It follows the building's `Removed`, in the same
    /// tick, with the id it had.
    Evacuated {
        unit: ObjectId,
        building: ObjectId,
    },
    /// `unit`'s Attack order on `target` failed: the target is inside the unit's MinRange and the unit can't move to
    /// back off (`systems/controls/command_behaviors.md > AttackingObject > Target inside MinRange`;
    /// `Sim::step_too_close`). The unit stands, with its next queued order, if any, from the next tick.
    TargetTooClose {
        unit: ObjectId,
        target: ObjectId,
    },
    /// `worker`'s Build of a `kind` at `origin`, turned by `orientation`, failed at the end of its walk
    /// (`core/entities.md > Placement Validation > Worker-Built Structures`; `sim/builds.rs`):
    /// `problems` is what the check on arrival found on the truth (a unit on the site, an enemy Tunnel's
    /// area upgraded unseen, undrillable ground never explored), empty if the worker stopped short of the footprint.
    /// The order ends and the worker idles, its queued orders going on; a [`SimEvent::BuildRefunded`] follows.
    BuildFailed {
        worker: ObjectId,
        kind: ObjectKind,
        origin: TilePos,
        orientation: BuildingOrientation,
        problems: PlacementCheck,
    },
    /// A Build order of `worker`'s for a `kind` went before its site started, and its owner got `refund` back in the
    /// resource of its price (`construction::site::BuildPrice`): a Tunnel's in Supplies, the current top price
    /// (`factions/syndicate/tunnels.md > Cost Scaling > Construction Cost`), a Cults building's in
    /// Space Crystals, all of it, its price having no scaling (`sim/builds.rs`): replaced by a new order,
    /// failed on arrival, or gone with its worker (which may have left the game).
    BuildRefunded {
        worker: ObjectId,
        kind: ObjectKind,
        refund: u32,
    },
    /// `worker` got to its site and went inside `site`, which came into the game under construction
    /// (`factions/syndicate/units/agent.md > Building > Tunnel Construction Flow`; `sim/sites.rs`). The worker keeps
    /// its id and is held off the map (`network::Place::Site`): no `Removed` follows. A `Spawned` comes with the site.
    ///
    /// Or `site`, a Cults building, came into the game under construction as a group's Build began there, which
    /// its Recruits build from outside, staying on the map (`factions/cults/economy.md > Cults Building Mechanics`;
    /// `sim/builds/shared.rs`): `worker` is the first of them within reach of its footprint.
    SiteStarted {
        worker: ObjectId,
        site: ObjectId,
    },
    /// `site` is complete, a structure in operation from now on, and `worker`, which built it, is in its owner's
    /// Tunnel Network (`factions/syndicate/units/agent.md > Building > Tunnel Construction Flow`).
    SiteCompleted {
        site: ObjectId,
        worker: ObjectId,
    },
    /// `site`, a Cults building that Recruits built from outside, is complete, a structure in operation from
    /// now on, and its builders are free for their next orders (`factions/cults/economy.md > Cults Building
    /// Mechanics`; `sim/sites.rs`).
    SiteBuilt {
        site: ObjectId,
    },
    /// `site`, a `kind` under construction, was cancelled (`ConstructionCommand::CancelConstruction`), and its owner
    /// got `refund` back in the resource of its price: a Tunnel's Supplies, the current top price,
    /// a Cults building's Space Crystals, 75% of them rounded down (`factions/cults/economy.md > Cancel Construction`).
    /// It left the game (`Removed`), and its worker, if one was inside, came out ([`SimEvent::LeftSite`]).
    SiteCancelled {
        site: ObjectId,
        kind: ObjectKind,
        refund: u32,
    },
    /// `worker` came out of `site`, which left the game while under construction (cancelled or destroyed), at the
    /// centre of its footprint, and is among the sim's objects again, with the id it had, idle. No `Spawned` comes with
    /// it.
    LeftSite {
        worker: ObjectId,
        site: ObjectId,
    },
    /// Tunnel `tunnel` started building the expansion `site`, which came into the game under construction in its
    /// Tunnel Area as the Tunnel's operation, paid for (`factions/syndicate/tunnel_menus.md > Expansions under
    /// construction`; `sim/expansions.rs`). A `Spawned` comes with the site. Hidden from the other
    /// players as the expansion is (`vision::hidden_from`): the client shows it to the owner alone.
    ExpansionStarted {
        tunnel: ObjectId,
        site: ObjectId,
    },
    /// Expansion `site` is complete, a structure in operation from now on, and Tunnel `tunnel`'s operation is over
    /// .
    ExpansionCompleted {
        tunnel: ObjectId,
        site: ObjectId,
    },
    /// Expansion `site`, a `kind` that Tunnel `tunnel` was building, was cancelled (the Tunnel's X or the site's own
    /// Cancel Construction), and its owner got `refund` Space Crystals back (75% of its cost, rounded down). It left
    /// the game (`Removed`), and the Tunnel's operation with it.
    ExpansionCancelled {
        tunnel: ObjectId,
        site: ObjectId,
        kind: ObjectKind,
        refund: u32,
    },
    /// Tunnel `tunnel` started upgrading to tier `to` as its operation, and its owner paid `price` Supplies
    /// (`factions/syndicate/tunnels.md > Cost Scaling > Upgrade Costs`; `sim/upgrades.rs`). The upgrade events are
    /// the owner's business: no other player is shown a Tunnel's
    /// upgrade (`placement::Occupant::as_seen`).
    UpgradeStarted {
        tunnel: ObjectId,
        to: u8,
        price: u32,
    },
    /// Tunnel `tunnel`'s upgrade is complete: it is at `tier` from now on, and its operation is over.
    UpgradeCompleted {
        tunnel: ObjectId,
        tier: u8,
    },
    /// Tunnel `tunnel`'s upgrade to tier `to` was cancelled (its X), and its owner got `refund` Supplies back, the
    /// current top price.
    UpgradeCancelled {
        tunnel: ObjectId,
        to: u8,
        refund: u32,
    },
    /// `shooter`'s disjointed attack launched a projectile from `from` (its centre) to `to`, the location locked at the
    /// end of its Aiming phase, where it lands in phase 5e of tick `lands_at` (`systems/combat.md > DoublyDisjointed`,
    /// `crate::combat::projectiles`). `target`: the object it was aimed at, none for a shot at the
    /// ground (Attack Ground). For drawing it in flight, which the client clips to what each player sees:
    /// the event says nothing about who stands where it lands. `homing`: a HeadDisjointed attack's, which
    /// tracks `target` (`systems/combat.md > HeadDisjointed`, `crate::combat::projectiles::Homing`), so that `to` is
    /// only where the target stood as it left and `lands_at` when it would land if the target stood still: its flight
    /// is in the store (`Sim::projectiles`).
    ProjectileLaunched {
        shooter: ObjectId,
        target: Option<ObjectId>,
        from: Vec2,
        to: Vec2,
        lands_at: Tick,
        /// Optional in files (false), so that the states saved before it existed still load.
        #[serde(default)]
        homing: bool,
    },
    /// An area attack took effect: a circle of `radius` space units around `at` (`systems/combat.md > AoEDamage`,
    /// `crate::combat::area`), a projectile's that landed. Its damage follows as a [`SimEvent::Hit`] on each object in
    /// it, those hidden from some players included (`crate::vision::hidden`): the client shows a player only what they
    /// see.
    Blast {
        at: Vec2,
        radius: f32,
        /// The object whose attack it is, which may be gone (a projectile's shooter), so that the client draws
        /// it in its shooter's style (a missile's burst in its shooter's colour). Optional in files (none), so that the
        /// states saved before it existed still load.
        #[serde(default)]
        attacker: Option<ObjectId>,
    },
    /// `attacker`'s TailDisjointed attack took effect on nothing: its Firing phase ended with no object at
    /// `to`, the location locked at the end of its Aiming (`systems/combat.md > TailDisjointed`;
    /// `systems/combat.md > CanMiss`), and its damage is lost. `from` is its
    /// centre, for drawing the shot as an [`SimEvent::Attacked`]'s is drawn, to the spot. `target`: the object it was
    /// aimed at, while it is in the game; none for a shot at the ground (Attack Ground).
    Missed {
        attacker: ObjectId,
        target: Option<ObjectId>,
        from: Vec2,
        to: Vec2,
    },
    /// `unit`'s Attack Ground order on the location `at` failed as a [`SimEvent::TargetTooClose`] Attack does:
    /// the location is inside the unit's MinRange and the unit can't move to back off, or can't back off further
    /// (`systems/controls/command_behaviors.md > AttackingLocation`, as `systems/controls/command_behaviors.md >
    /// AttackingObject > Target inside MinRange`; `Sim::step_too_close`). The client's feedback line says `Target too
    /// close` for both. The unit stands, with its next queued order, if any, from the next tick.
    LocationTooClose {
        unit: ObjectId,
        at: Vec2,
    },
    /// `producer`, a building that trains the units inside it (`sim/producers/pool.rs`), queued a Release of
    /// `unit`, one of them, which it reserves from then on (`ProductionCommand::Release`;
    /// `factions/cults/structures/README.md > Choosing Recruits, Release and Eject All`): free, it lets the unit out
    /// as it is once it completes, with a [`SimEvent::LeftBuilding`].
    ReleaseQueued {
        producer: ObjectId,
        unit: ObjectId,
    },
    /// `producer`'s Release of `unit` left its queue before the unit came out: X took it off
    /// (`ProductionCommand::CancelProduction`), or the building left the game. The unit is back in the pool, or comes
    /// out as the building's units do then (`Sim::evacuate`). A Release is free, so nothing is refunded.
    ReleaseCancelled {
        producer: ObjectId,
        unit: ObjectId,
    },
    /// `producer`, an Altar, queued `order` for `unit`, one of the units inside, which it reserves from then on
    /// (`ProductionCommand::Augment`; `factions/cults/augmentation.md > Altar > Augmentation Orders`): its Space
    /// Crystals cost is deducted at once. Once the order completes the unit comes out augmented, with a
    /// [`SimEvent::UnitProduced`].
    AugmentQueued {
        producer: ObjectId,
        unit: ObjectId,
        order: AugmentOrder,
    },
    /// `producer`'s `order` for `unit` left its queue before the unit came out, and `refund` Space Crystals
    /// went back to its owner: X took it off (a full refund, the reserved unit returning to the pool), or the building
    /// left the game. The unit is back in the pool, unaugmented by it, or comes out as
    /// the building's units do then (`Sim::evacuate`).
    AugmentCancelled {
        producer: ObjectId,
        unit: ObjectId,
        order: AugmentOrder,
        refund: u32,
    },
    /// `producer`, a Temple, queued `tech` and its owner paid for it (`ProductionCommand::Research`).
    ResearchQueued {
        producer: ObjectId,
        tech: Tech,
    },
    /// `producer`'s `tech` left its queue unfinished, `refund` Space Crystals back: X took it off, or the
    /// building left the game (`core/tech_and_research.md > Research > Shared Rules` 6 and 7).
    ResearchCancelled {
        producer: ObjectId,
        tech: Tech,
        refund: u32,
    },
    /// `producer` completed `tech` for its owner, whose units with the line's Augmentation took the new
    /// amounts at once (`Sim::complete_research`).
    ResearchCompleted {
        producer: ObjectId,
        tech: Tech,
    },
    /// `disciple` channels Shroud, standing at `at`, from this tick on: its circle is part of a cloud
    /// (`factions/cults/units/disciple.md > Spells > Shroud`, `crate::shroud`).
    ShroudStarted {
        disciple: ObjectId,
        at: Vec2,
    },
    /// `disciple`'s channel ended in this tick (its death, a cancel command (Stop or any other order), running out
    /// of energy, or its player's defeat): its circle is no cloud's any more.
    ShroudEnded {
        disciple: ObjectId,
    },
    /// A cloud's buffer, `damage`, was released as a single area hit, over the
    /// circles `circles` (centres and radii, space units; as the cloud was, for one that ended). Its shares follow as
    /// [`SimEvent::Hit`]s. Every player sees it over their Visible tiles, as the cloud.
    ShroudReleased {
        circles: Vec<(Vec2, f32)>,
        damage: f32,
    },
    /// `caster`, a Shrine, cast `ability` at `at`, space units, and paid its energy (`Command::Cast`): its
    /// owner's units in the circle hold its buff from this tick on (`crate::buffs`). Seen where it was cast, as a
    /// blast is. A Prayer-mobile's Inspire or Suppress, `at` its centre as it cast, `facing` (radians) its facing
    /// then for Inspire, and for Suppress the direction its arc is centred on, toward the point it was aimed at
    /// (`AbilityArea::Toward`, `crate::suppress`); a Shrine's facing, which nothing reads.
    Cast {
        caster: ObjectId,
        ability: AreaAbility,
        at: Vec2,
        facing: f32,
    },
    /// `crusher`'s move in phase 5d crushed `id`, a crushable enemy its Silhouette overlapped or swept
    /// (`movement::crush`; `systems/units.md > UnitCollision > Crushing`). A death in place of a [`SimEvent::Died`],
    /// told as one: what it was, whose, where it died and whom it was
    /// hidden from as it died. It is no damage: no [`SimEvent::Hit`] comes with it. Its `Removed` follows in the tick.
    Crushed {
        id: ObjectId,
        kind: ObjectKind,
        owner: Option<PlayerId>,
        pos: Vec2,
        hiding: Hiding,
        crusher: ObjectId,
    },
    /// The game's rules changed, as the tick ended, to those of a `DebugCommand::SetRules` of the tick
    /// (`crate::ruleset`): the next tick plays by them, and every object's HP, Shields and energy already follow their
    /// new maxima. Told to everyone.
    RulesChanged,
    /// `operator` launched `drone` from its stock, over itself (`crate::tether`): its `Spawned` came first.
    DroneLaunched {
        operator: ObjectId,
        drone: ObjectId,
    },
    /// `drone`, which `operator` launched, fell (`crate::tether`; `factions/gdo/units/drone_operator.md >
    /// Drone limits — how a drone ends`): its operator died, it went past its leash (its explosion, a
    /// [`SimEvent::Blast`], lands where it fell in this tick's phase 5e) or its battery ran out. Its `Died` and its
    /// `Removed` follow in the tick.
    DroneFell {
        drone: ObjectId,
        operator: ObjectId,
        why: Fall,
    },
    /// `unit`'s purchase is done: its stock holds one item more (`crate::stock`, the Drone Operator's Build
    /// Drone).
    StockBought {
        unit: ObjectId,
    },
    /// `unit`'s vehicle deploy completed in this tick, and its type can't carry out `order`, which was held or
    /// queued behind it (`crate::vehicle_deploy`; `factions/gdo/units/artillery_rig.md > Modes`): the order is
    /// dropped from its queue, with the usual unavailable-command feedback. After its `KindChanged`. Or `unit` is
    /// out of ammo with no Tunnel to rearm in, and drops the Attack `order` as it would start (`Sim::step_unarmed`;
    /// `factions/syndicate/units/specter.md > Attack`).
    OrderDropped {
        unit: ObjectId,
        order: OrderKind,
    },
    /// `disciple` cast Mirage (`crate::mirage`): its old illusions vanished, their `Removed` first, and these
    /// are its new ones, in id order, each after its `Spawned`. Told to its owner only, as only its owner may tell an
    /// illusion from a Disciple (`factions/cults/units/disciple.md > Spells > Mirage`).
    Mirage {
        disciple: ObjectId,
        illusions: Vec<ObjectId>,
    },
    /// `unit` boarded `carrier`, its owner's (`crate::carry`): it keeps its id, held off the map aboard it
    /// (`network::Place::Carrier`), as in a building: no `Removed` follows.
    Boarded {
        unit: ObjectId,
        carrier: ObjectId,
    },
    /// `unit` came out of `carrier` as the carrier unloaded (`crate::carry`, Unload All), back on the map
    /// round it, the object it was.
    Unloaded {
        unit: ObjectId,
        carrier: ObjectId,
    },
    /// Building `id` started its upgrade in place to a `to` (`crate::stage_upgrade`), and its owner paid for it. It
    /// stays its kind until the upgrade completes.
    StageUpgradeStarted {
        id: ObjectId,
        to: ObjectKind,
    },
    /// Building `id`'s upgrade is complete: it is a `kind` from now on, after its `KindChanged`.
    StageUpgradeCompleted {
        id: ObjectId,
        kind: ObjectKind,
    },
    /// Building `id`'s upgrade to a `to` was cancelled (its X), and its owner got back what it paid: `crystals` Space
    /// Crystals and `supplies` Supplies.
    StageUpgradeCancelled {
        id: ObjectId,
        to: ObjectKind,
        crystals: u32,
        supplies: u32,
    },
    /// `caster` cast its targeted unit cast whose effect is `spell` on `target`, and paid it (`sim/cast_on.rs`).
    CastOn {
        caster: ObjectId,
        target: ObjectId,
        spell: crate::defs::OnUnitEffect,
    },
    /// `unit` arrived at `caster` at the end of its Transport's delay (`crate::transport`).
    Transported {
        unit: ObjectId,
        caster: ObjectId,
    },
    /// `caster`'s Disable shut `unit` down until the tick `until`, its release's (`crate::disable`), with the cast's
    /// `SimEvent::CastOn`.
    Disabled {
        unit: ObjectId,
        caster: ObjectId,
        until: crate::units::Tick,
    },
    /// `unit`'s tether ended for `why` (`crate::disable`): it acts again from the next tick, unless a timed source
    /// still holds it (`crate::disabled`).
    DisableEnded {
        unit: ObjectId,
        why: crate::disable::DisableEnd,
    },
    /// A timed source with no caster disabled `unit` until the tick `until`, its timed sources' end
    /// (`crate::disabled`); on a vehicle already disabled, the tick its time now runs to.
    TimedDisable {
        unit: ObjectId,
        until: crate::units::Tick,
    },
    /// `unit`'s timed sources ended for `why` (`crate::disabled`): it acts again from the next tick, unless a tether
    /// still holds it.
    TimedDisableEnded {
        unit: ObjectId,
        why: crate::disable::DisableEnd,
    },
    /// `unit` launched its anchor from `from`, to fly to `to` by the tick `lands_at` (`crate::anchor`).
    AnchorLaunched {
        unit: ObjectId,
        from: Vec2,
        to: Vec2,
        lands_at: crate::units::Tick,
    },
    /// `unit`'s anchor reached the end of its flight at `at` unused, and is gone (`crate::anchor`).
    AnchorFizzled {
        unit: ObjectId,
        at: Vec2,
    },
    /// `unit` teleported from `from` to `to`, at or beside where its anchor was, and the anchor is gone
    /// (`crate::anchor`).
    PhaseShifted {
        unit: ObjectId,
        from: Vec2,
        to: Vec2,
    },
    /// `unit` was thrown out of Hangar carrier `carrier` alive as the carrier was destroyed
    /// (`factions/colonists/units/carrier.md > Destroyed`, `sim/holding/hangar.rs`): back on the map where the carrier
    /// was, the object it was, idle. It follows the carrier's `Removed`, in the same tick.
    ThrownOut {
        unit: ObjectId,
        carrier: ObjectId,
    },
    /// `unit` was launched out of Hangar carrier `carrier` by its Launch Talons
    /// (`factions/colonists/units/carrier.md > Launch Talons`, `sim/holding/launches.rs`): back on the map at the
    /// carrier, the object it was, with its Attack or Attack-move.
    TalonLaunched {
        unit: ObjectId,
        carrier: ObjectId,
    },
    /// `unit` cast Refract and is hidden from the other players (`crate::refract`), with its cast's toggles off.
    Refracted {
        unit: ObjectId,
    },
    /// `unit`'s Refract ended for `why` (`crate::refract`): it is seen again, unless something else hides it.
    RefractEnded {
        unit: ObjectId,
        why: crate::refract::RefractEnd,
    },
}
