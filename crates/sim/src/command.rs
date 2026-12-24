//! Player input to the simulation.
//!
//! The client never mutates sim state directly: every player action becomes a
//! [`PlayerCommand`], collected into the [`TickInputs`] for the next tick. The sim
//! validates each command (ownership, cost, …) and ignores invalid ones. Recording
//! the `TickInputs` of every tick is a complete replay.

use glam::Vec2;
use serde::{Deserialize, Serialize};

use crate::augmentation::{Augmentation, RecruitKind};
use crate::construction::ConstructionCommand;
use crate::defs::{AreaAbility, ObjectKind, PatchKind, Tech};
use crate::ids::{ObjectId, PlayerId};
use crate::orders::OrderKind;
use crate::production::ProductionCommand;
use crate::ruleset::Ruleset;
use crate::scenario::{BuildingOrientation, SpawnAt};
use crate::units::TilePos;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Command {
    /// `systems/controls/commands.md > Unit Command`: the player orders their own `units` (`docs/movement.md >
    /// 3`). With `queue` (Shift) the order is appended to each unit's queue; without, it replaces the queue. Ids
    /// that no longer exist and repeated ids are dropped; the command is rejected if no unit remains or one
    /// belongs to someone else.
    Order {
        units: Vec<ObjectId>,
        kind: OrderKind,
        queue: bool,
    },
    /// The player's `units` use `ability` at once (`factions/gdo/units/peacekeeper.md > Riot Shield (toggled
    /// ability)`). An ability is not an order: it doesn't enter or replace a unit's command queue, Shift means nothing
    /// to it, and the unit goes on with its orders meanwhile (a mode isn't a task). Ids that no
    /// longer exist, repeated ids and units without the ability are dropped; the command is rejected if no unit
    /// remains or one belongs to someone else.
    Ability { units: Vec<ObjectId>, ability: Ability },
    /// The player's producing structures among `objects` take `command` (`factions/gdo/structures/barracks.md >
    /// ObjectInterfaceState[Barracks]`; `production`): train a unit, cancel the last one queued, or set the rally
    /// point. Every producer of the selection receives it (`systems/controls/selection.md > SelectionGroup >
    /// No smart-casting`). Ids that no longer exist, repeated ids and the player's objects that produce nothing are
    /// dropped; the command is rejected if no producer remains or one belongs to someone else.
    Production {
        objects: Vec<ObjectId>,
        command: ProductionCommand,
    },
    /// The player's constructors `objects` (the Deployment Center, the Extraction Facility) carry out `command`
    /// (`crate::construction`; `factions/gdo/structures/deployment_center.md`, `factions/gdo/economy.md >
    /// ExtractionFacility`), each in id order that can. Ids that no longer exist, repeated ids and objects that
    /// construct nothing are dropped; the command is rejected if none of the rest can carry it out, or one of the
    /// objects belongs to someone else. A Place names one constructor.
    Construction {
        objects: Vec<ObjectId>,
        command: ConstructionCommand,
    },
    /// The player's Tunnel `tunnel` carries out `command` (`factions/syndicate/tunnel_menus.md > Tunnel
    /// ObjectInterfaceState`; `crate::network`). Rejected if it doesn't exist, belongs to someone
    /// else, isn't a Tunnel in operation, or can't carry the command out.
    Tunnel { tunnel: ObjectId, command: TunnelCommand },
    /// The player's buildings that hold units among `objects` take `command` (`crate::holding`;
    /// `factions/cults/structures/armory.md > ObjectInterfaceState[Armory]`). Every one of the
    /// selection receives it (`systems/controls/selection.md > SelectionGroup > No smart-casting`). Ids that no
    /// longer exist, repeated ids and the player's objects that hold no units are dropped; the command is rejected if
    /// none of the rest can carry it out, or one of the objects belongs to someone else.
    Holding {
        objects: Vec<ObjectId>,
        command: HoldCommand,
    },
    /// One of the player's `casters` casts the area ability `ability` at `at`, space units (a
    /// command, not an order, as a structure has no order queue; `factions/cults/structures/shrine.md > Abilities`;
    /// `crate::buffs`). The first of them in id order that casts it now does (`Sim::can_cast`): each press casts from
    /// one Shrine. Ids that no longer exist and repeated ids are dropped; the command is rejected if none of
    /// the rest can cast it, one of them belongs to someone else, or the player doesn't see `at` now. A unit's
    /// Shift-queued cast (the Prayer-mobile's) is the order `OrderKind::CastToward` instead (`orders::cast_toward`); a
    /// structure has no queue.
    Cast {
        casters: Vec<ObjectId>,
        ability: AreaAbility,
        at: Vec2,
    },
    /// `factions/gdo/economy.md > SupplyTower > AwaitingTarget[ScheduleDeliveries] resolution`: the player's Supply
    /// Towers among `towers` that have a chopper attached schedule their deliveries from
    /// `station` (`Object::schedule`, `Sim::step_schedules`). Every one of the selection receives it, as a production
    /// command does. Ids that no longer exist, repeated ids and the player's objects that are no such tower are
    /// dropped; the command is rejected if none remains, one belongs to someone else, or the player knows no station
    /// by that id.
    Schedule { towers: Vec<ObjectId>, station: ObjectId },
    /// Development / QA only — never offered to players in a real match.
    Debug(DebugCommand),
    /// The player's buildings among `objects` take `command` (`crate::stage_upgrade`;
    /// `factions/colonists/structures/README.md > Portal Upgrade Line > Upgrading a portal`): V upgrades each one that
    /// can, while the bank pays; X cancels each one's upgrade. Ids that no longer exist, repeated ids and the player's
    /// objects without an upgrade are dropped; the command is rejected if none can carry it out, or one of the objects
    /// belongs to someone else.
    Upgrade {
        objects: Vec<ObjectId>,
        command: UpgradeCommand,
    },
    /// `core/game_rules.md > End of Game` (leaving a game is a defeat): the player leaves the game, by the playtest
    /// menu's Quit or Restart, and is defeated in this tick, structures or not (`economy::defeat`).
    Leave,
}

/// A command to upgrade buildings in place ([`Command::Upgrade`], `crate::stage_upgrade`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum UpgradeCommand {
    /// V: start the upgrade to the next stage.
    Start,
    /// X: cancel the upgrade under way, for a full refund.
    Cancel,
}

/// A command to a Tunnel ([`Command::Tunnel`]).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TunnelCommand {
    /// `factions/syndicate/tunnel_menus.md > EjectMenu`: ejects one unit of `kind` from this Tunnel's Side A, the
    /// longest-held of those free to leave. The click reserves that unit on the Tunnel's eject queue, and it comes out
    /// of the exit path once the units queued before it are out and the exit spot is clear.
    Eject { kind: ObjectKind },
    /// `factions/syndicate/tunnel_menus.md > AwaitingPlacement (Expansion)`: the Tunnel builds an expansion of `kind`
    /// with the top-left tile of its footprint at `origin`, turned by `orientation`, in its Tunnel Area, as its one
    /// operation, paid at once (`sim/expansions.rs`).
    Expand {
        kind: ObjectKind,
        origin: TilePos,
        orientation: BuildingOrientation,
    },
    /// `factions/syndicate/tunnel_menus.md > Tunnel ObjectInterfaceState`: the Tunnel upgrades to the tier above its
    /// own as its one operation, paid at once (`factions/syndicate/tunnels.md > Cost Scaling > Upgrade Costs`), if its
    /// larger area is clear by the truth (`sim/upgrades.rs`).
    Upgrade,
    /// `factions/syndicate/tunnel_menus.md > Tunnel ObjectInterfaceState`: cancels whatever operation the Tunnel is
    /// running: an expansion under construction is cancelled as by its own Cancel Construction, an upgrade refunded at
    /// the current top price.
    Cancel,
}

/// A command to buildings that hold units ([`Command::Holding`]).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HoldCommand {
    /// `factions/cults/structures/armory.md > Eject All`: every unit of each building's pool
    /// comes out through its exit doorway, one at a time (`sim/holding.rs`), unchanged. It only affects the unreserved
    /// pool, and is only available if that is not empty (`factions/cults/structures/armory.md >
    /// ObjectInterfaceState[Armory]`).
    EjectAll,
    /// A tech building's A/S/D/F (`factions/cults/structures/README.md > Choosing Recruits, Release and Eject All`):
    /// the unit of this kind that entered first leaves through the exit doorway at once, as an ejected one does
    /// (`sim/holding.rs`). A pool building releases by its queue instead (`ProductionCommand::Release`).
    ReleaseOne(RecruitKind),
}

/// An ability a unit uses at once ([`Command::Ability`]).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Ability {
    /// `factions/gdo/units/peacekeeper.md > Riot Shield`: raise the shield (`raise`) or lower it
    /// (`crate::riot_shield`), which makes the unit a Peacekeeper (Shielded) or a Peacekeeper at once, its shield then
    /// working toward it. The command says which, rather than "toggle", so that it
    /// means the same to every unit of a group and when it arrives twice: the Peacekeeper's panel sends Raise Shield,
    /// the Peacekeeper (Shielded)'s Lower Shield.
    RiotShield { raise: bool },
    /// `factions/colonists/units/drone.md > Assigned Drop-off > Set Drop-off Location command`: the workers'
    /// AssignedDropOff becomes this drop-off of their owner's, an Egress Node. It doesn't interrupt the Drone's
    /// current action: a return trip under way turns to it (`crate::orders::gather`).
    SetDropOff(ObjectId),
    /// `factions/colonists/units/weapon_conversion.md > Convert Command`: each unit's target form flips, a Sabre
    /// Legionnaire's to the Rifle Legionnaire and the other way round, and the unit converts in place to it over 4
    /// frames (`crate::conversion`). Its orders stay (`factions/colonists/units/weapon_conversion.md > Orders are
    /// kept`).
    Convert,
    /// `factions/gdo/units/drone_operator.md > Drone Stock`: each unit buys one item more for its stock
    /// (`crate::stock`), paid at the press, over its type's frames. Its orders stay. Refused while its stock is full,
    /// while it buys one, and while its drone is out.
    Buy,
    /// `factions/cults/units/disciple.md > Spells > Mirage`: an instant spell (`crate::mirage`): each unit pays its
    /// cost, ends its Shroud channel and makes its new illusions, its old ones vanishing. Its other orders stay.
    /// Refused for a unit that can't pay and for an illusion, which can't cast.
    Mirage,
    /// `factions/syndicate/units/shadebringer.md > Sludge (toggle)`: switch the Sludge on (`on`) or off
    /// (`crate::patches`): on, each unit lays its trail of sludge and drains its tank, until it is switched off or its
    /// tank is empty. The command says which, as the Riot Shield's does, so that it means the same to every unit of a
    /// group: the panel sends on unless every unit it goes to has it on already. A toggle keeps orders and isn't
    /// queueable. Switching on is refused for a unit whose tank is empty; any charge left in the tank is enough.
    Sludge { on: bool },
    /// `factions/syndicate/units/shadebringer.md > Cover (toggle)`: switch the Cover on or off, by the
    /// Sludge's rule (`crate::patches`), with its own tank. No unit has that tank yet, and the gate refuses the press
    /// (`Reject::LacksAbility`).
    Cover { on: bool },
    /// `factions/syndicate/units/laser_battery.md > Amplify (ability)`: each unit's next surge uses its whole energy
    /// pool (`crate::surge`); it does not fire at once. Usable mobile and deployed, not queueable
    /// (`factions/syndicate/units/laser_battery.md > Placeholder stats`): its orders stay.
    Amplify,
    /// `factions/cults/units/hand_of_heaven.md > Payloads: Smite and Blight`: each unit's next missile takes the Blight
    /// payload (`blight`) or the Smite one (`crate::blight`), from its next launch on; one in flight keeps its own. The
    /// command says which, as the Riot Shield's does, so that it means the same to every unit of a group. A toggle: it
    /// keeps orders and isn't queueable. Blight is refused until its owner has the payload's technology
    /// (`Reject::RequiresTech`).
    Payload { blight: bool },
    /// `systems/mechanics/spawned_objects.md > Stock and purchase`: each unit's last purchase for its stock
    /// (`crate::stock`), waiting or under way, is cancelled, and its price refunded in full. Its orders stay. Refused
    /// while none of them buys anything.
    CancelPurchase,
    /// `systems/mechanics/energy_and_effects.md > Cast archetypes > Targeted unit cast`: one of the units casts its
    /// targeted unit cast whose effect is `spell` (`defs::OnUnitDef`) on the unit `target` (`sim/cast_on.rs`): the
    /// first in id order that may, one cast a press (`systems/controls/selection.md > No smart-casting`). Within its
    /// range, or with none, it casts at once and its orders stay; out of range it is given the cast as its order
    /// (`OrderKind::CastOn`), which replaces its others. Refused for a target the cast may not take and for a caster
    /// without the energy it costs on that target.
    CastOn {
        spell: crate::defs::OnUnitEffect,
        target: ObjectId,
    },
    /// `systems/mechanics/energy_and_effects.md > Cast archetypes > Instant cast`, on itself: each unit casts its cast
    /// on itself whose effect is `spell` (`defs::OnSelfDef`), at once (`sim/cast_self.rs`): a self-cast stasis
    /// (`factions/colonists/units/psion.md > Preservation`), its orders kept, but for a Stasis, whose stasis drops them
    /// (`Sim::stasis`), so that the unit is idle when it ends. Its Shift-queued form is the order
    /// `OrderKind::CastSelf`. Refused for a unit whose cooldown of it is under way and for one without the energy it
    /// costs.
    CastSelf { spell: crate::defs::OnSelfEffect },
    /// `systems/mechanics/anchored_teleport.md > Stage 1: launch`: each unit launches its anchor (`defs::AnchorDef`)
    /// from where it is toward the point `at`, at once (`crate::anchor`; `sim/anchor.rs`), the gate clamping the point
    /// onto the map, the unit's orders kept. Its Shift-queued form is the order `OrderKind::PhaseAnchor`. Refused for a
    /// unit whose cooldown of it is under way, then for one whose anchor is still in flight, and for one without the
    /// energy it costs.
    PhaseAnchor { at: Vec2 },
    /// `systems/mechanics/anchored_teleport.md > Stage 2: teleport`: each unit teleports to where its anchor is now
    /// (`crate::anchor`; `sim/anchor.rs`), at once, its anchor gone, the unit's orders kept and carried on from where
    /// it arrives. Its Shift-queued form is the order `OrderKind::PhaseShift`. Refused for a unit without an anchor in
    /// flight.
    PhaseShift,
}

impl Ability {
    /// The kind of patch a toggle lays, and whether it switches it on: the Sludge's and the Cover's
    /// (`crate::patches`, one rule for both). `None` for the abilities that aren't a tank's toggle.
    pub fn toggle(self) -> Option<(PatchKind, bool)> {
        match self {
            Ability::Sludge { on } => Some((PatchKind::Sludge, on)),
            Ability::Cover { on } => Some((PatchKind::Smoke, on)),
            Ability::RiotShield { .. }
            | Ability::SetDropOff(_)
            | Ability::Convert
            | Ability::Buy
            | Ability::CancelPurchase
            | Ability::Mirage
            | Ability::Amplify
            | Ability::Payload { .. }
            | Ability::CastOn { .. }
            | Ability::CastSelf { .. }
            | Ability::PhaseAnchor { .. }
            | Ability::PhaseShift => None,
        }
    }

    /// The toggle of the tank that lays `kind`'s patches, switching it on (`on`) or off: [`Ability::Sludge`] or
    /// [`Ability::Cover`], whose [`Ability::toggle`] this is the other way round. The client's panel sends it.
    pub fn switching(kind: PatchKind, on: bool) -> Ability {
        match kind {
            PatchKind::Sludge => Ability::Sludge { on },
            PatchKind::Smoke => Ability::Cover { on },
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum DebugCommand {
    /// Spawn an object for any owner, bypassing costs and placement rules. A unit's box must be clear of blocked
    /// tiles and of the other units of its layer; a blocking footprint must not cover a unit; a footprint must not
    /// overlap another, except a plate's its patch's (`ObjectKind::may_overlap`); a structure needs flat ground,
    /// but for an underground expansion (`ObjectDef::needs_flat_ground`).
    Spawn {
        kind: ObjectKind,
        owner: Option<PlayerId>,
        at: SpawnAt,
        /// How a tile-based object is turned (`core/entities.md > Structure Type`); units ignore it. Optional in
        /// files, so that the replays recorded before it existed still load.
        #[serde(default, skip_serializing_if = "BuildingOrientation::is_default")]
        orientation: BuildingOrientation,
    },
    /// Remove an object outright.
    Remove { id: ObjectId },
    /// Teleport an object (units only make sense; tile objects keep their placement). A unit's box must be clear
    /// there, as for a spawn; a moving unit plans its path again from there.
    SetPosition { id: ObjectId, pos: Vec2 },
    /// Turn auto-targeting off or on for every unit in the game (`Sim::auto_targeting`; on when a game starts).
    /// While it is off no unit acquires a target by itself: not when idle, on Hold Position, on an AttackMove or on
    /// a Patrol (`systems/controls/behaviors.md > BaseAutoTargeting`). Attack orders work as ever, and a target a
    /// unit already engaged stays engaged. For tests and QA runs that look at movement between the units of
    /// different players without the fight that would follow.
    SetAutoTargeting { on: bool },
    /// Set `player`'s banks: Space Crystals and Supplies (`factions/gdo/overview.md > GDOResources`), and Alloys,
    /// Essence and Flux (`factions/colonists/overview.md > ColonistResources`), whoever issues it.
    /// For tests and QA runs of the economy; a game's starting banks come from the Starting Conditions.
    SetResources {
        player: PlayerId,
        crystals: u32,
        supplies: u32,
        /// Optional in files (0), as are `essence` and `flux`, so that the replays recorded before they existed still
        /// load.
        #[serde(default)]
        alloys: u32,
        #[serde(default)]
        essence: u32,
        #[serde(default)]
        flux: u32,
    },
    /// Set the tier of `id`, a Tunnel (`factions/syndicate/tunnels.md > Tunnel > Tiers`, `crate::tunnel::set_tier`):
    /// its MaxHP becomes the tier's, and its HP follows, the damage it has taken staying. For
    /// tests and QA runs of the tiers, without an upgrade's price or time; an upgrade under way ends,
    /// unrefunded, as the Tunnel is then at the tier asked for. Rejected for an object that isn't a Tunnel, or a tier
    /// its table hasn't.
    SetTier { id: ObjectId, tier: u8 },
    /// Set the augmentations of `id`, a unit on the map (`Object::augmentation`,
    /// `factions/cults/augmentation.md > AugmentationState (per unit instance)`), whoever owns it, and with them the
    /// kind a building that trains it counts it as. For tests and QA runs of the Armory's kinds
    /// and of the augmented stats until the Altar augments. They take effect at once, at its
    /// owner's levels (`crate::augmentation`), its HP following its MaxHP (`augmentation::follow_max`: the damage
    /// stays as MaxHP goes up, HP drops to a lower MaxHP only if above it). Rejected for an object that isn't a unit,
    /// and for Augmentations to a unit that can't have them (`Reject::NotAugmentable`).
    SetAugmentation { id: ObjectId, augmentation: Augmentation },
    /// Play on with `rules` from the next tick on (`crate::ruleset`): their numbers apply
    /// as the tick of the command ends, every object keeping its state, its HP and Shields following their new maxima
    /// with the damage kept (`transform::follow_max`) and its energy at most its new MaxEnergy; what is under way goes
    /// on by the new numbers (a refund, for one, at the new price), and what is fixed as it starts (a shot in flight, a
    /// path planned) stays as it started. [`crate::SimEvent::RulesChanged`] tells it. The ruleset travels in the
    /// command, so that a replay plays a tuned game back. Rejected for rules whose structure differs from the game's
    /// (`Ruleset::structural_diff`: `Reject::RulesStructural`), which need a new game, for rules with a number that
    /// isn't finite (`Reject::RulesNotFinite`), for rules with a number the game isn't made for
    /// (`Ruleset::check`: `Reject::RulesInvalid`), and when the process has no generation left for them
    /// (`Reject::RulesFull`). For the data files' tuning, which the client reads and sends, and the tests
    /// of tuned rules.
    SetRules(Box<Ruleset>),
    /// Give `player` `tech` at once, whoever issues it, without a queue, a price or a time: from then on it has it as
    /// if a structure of its had completed it (`core/tech_and_research.md > Research`), its units taking the new
    /// amounts, but no `SimEvent::ResearchCompleted` tells it (no structure completed it). For tests and QA runs of
    /// a technology's effects. Rejected for a player not in the game, and for a technology it has
    /// (`Reject::Researched`).
    CompleteResearch { player: PlayerId, tech: Tech },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlayerCommand {
    pub player: PlayerId,
    pub command: Command,
}

/// Everything players did that the sim applies at the start of one tick, in order.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TickInputs {
    pub commands: Vec<PlayerCommand>,
}

impl TickInputs {
    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }
}
