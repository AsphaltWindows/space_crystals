//! Short feedback messages of the command flow, placeholders until the future notification system:
//! - A click on an invalid target (`systems/controls/interface.md > AwaitingTarget[CommandType] > Invalid target
//!   clicks`): the click is ignored, the target is still awaited, and the player gets a short message;
//! - A Train that some of its producers didn't queue for want of Space Crystals (`systems/controls/selection.md >
//!   SelectionGroup > No smart-casting > Group production with limited resources`). The sim tells which
//!   (`SimEvent::ProductionRefused`); a full queue is no resource, and gives none. A Train that no producer would queue
//!   is never sent: its button is disabled (`super::interface::Conditions`). The army cap is checked when production
//!   starts, not when a unit is queued, so it refuses nothing;
//! - A producer whose unit at the front waits at 0% for room under the army cap (`SimEvent::ProductionWaiting`):
//!   placeholder for that notification, the cap's name ([`army_cap_text`]: Unit Control, or the Colonists' Beacon
//!   Capacity), once as the wait begins; the producer's InfoPanel shows the wait for as long as it lasts
//!   (`crate::hud::info_panel`);
//! - A building that can't be placed (`factions/gdo/structures/deployment_center.md >
//!   ObjectInterfaceState[DeploymentCenter] > AwaitingPlacement`): a left-click where the ghost is invalid sends
//!   nothing and placement goes on (`super::InvalidPlacement`), and a Place that the sim refused as it applied it, the
//!   game having changed since the click (`SimEvent::PlacementRefused`, e.g. a unit walked onto the footprint), leaves
//!   the building ready to place and the player in DefaultState, where the valid click left them
//!   (`factions/gdo/structures/deployment_center.md > AwaitingPlacement`); the ready building's slot enters placement
//!   again. Both say why: the placement check's first problem ([`placement_text`]). Placeholders: the design gives no
//!   message for either;
//! - A Deploy that failed at the end of the Drone's walk (`SimEvent::DeployFailed`; `factions/colonists/economy.md >
//!   Beacon Deployment > Placement`), and a Build at the end of its worker's (`SimEvent::BuildFailed`): what the check
//!   found on arrival, as for a building, or that the worker didn't get to its site ([`deploy_failed_text`]).
//!   Placeholders too;
//! - An Attack whose unit can't move, or can't back off further, and whose target is inside its MinRange
//!   (`SimEvent::TargetTooClose`; `systems/controls/command_behaviors.md > AttackingObject > Target inside MinRange`):
//!   [`TARGET_TOO_CLOSE_TEXT`]; and an Attack Ground whose location is (`SimEvent::LocationTooClose`;
//!   `systems/controls/command_behaviors.md > AttackingLocation`, as AttackingObject), the same;
//! - An Enter whose unit got to a building's entrance with its pool full (`SimEvent::EnterFailed` with `full`):
//!   [`BUILDING_FULL_TEXT`];
//! - A greyed-out button pressed, or its hotkey (`systems/controls/interface.md > CommandPanel > Pressing an
//!   unavailable command`), and a Warp In whose click the sim refused (`super::CommandRefused`): the button's reason
//!   ([`unavailable_text`]), placeholder wordings;
//! - A right-click that moves nothing for the units' drones (`factions/gdo/units/drone_operator.md > Launching and
//!   piloting`): every order it gives refused, one of them for a drone out (`sc_sim::Reject::DroneOut`), said as a
//!   greyed Move is ([`DRONE_OUT_TEXT`], `super::CommandRefused`);
//! - A right-click on an own Airfield that reassigns no aircraft, the Airfield full
//!   (`systems/mechanics/aircraft_landing.md > Assigned base`; `sc_sim::Reject::AirfieldFull`): [`AIRFIELD_FULL_TEXT`],
//!   as a greyed Q says it;
//! - An order a vehicle deploy dropped as it ended (`SimEvent::OrderDropped`; `factions/gdo/units/artillery_rig.md >
//!   Modes`): the gate's refusal of that order to the unit as it is now ([`dropped_text`]), as its greyed button says
//!   it ([`CANNOT_MOVE_TEXT`] for a Move); an Attack an aircraft out of ammo dropped as it started, with no Tunnel to
//!   rearm in (`factions/syndicate/units/specter.md > Attack`), [`OUT_OF_AMMO_TEXT`]; and a right-click
//!   on the ground that moves none of the units for their types (`sc_sim::Reject::CannotMove`), the same;
//! - A queued cast dropped at its turn (`SimEvent::OrderDropped`; `systems/mechanics/energy_and_effects.md >
//!   Queueing`): the refusal its press or click would get now ([`dropped_text`]: its cooldown, the energy, no anchor
//!   in flight, its target); the orders of a unit put in stasis, dropped as it entered it, its stasis's refusal, once
//!   (`systems/mechanics/stasis.md > Rules`).
//!
//! The sim's events among these come through the filter of events (`crate::viewer_events`), which gives each to the
//! owner of its producer, constructor or unit alone.
//!
//! The message ([`INVALID_TARGET_TEXT`], [`NO_CRYSTALS_TEXT`], an [`army_cap_text`], a [`placement_text`], an
//! [`unavailable_text`], [`TARGET_TOO_CLOSE_TEXT`] or [`BUILDING_FULL_TEXT`]) shows over the world view, centred just
//! above the HUD Bar, on a dark band, for `FeedbackTuning::feedback_ticks` after the latest cause; a new one replaces
//! it. A data directory's refusal (`DataRefused`, `crate::data`) shows there too, for `FeedbackTuning::refusal_ticks`,
//! long enough to read its file and member. It ages by the sim's ticks, so a QA screenshot of a tick always shows it
//! alike. It never takes the pointer: clicks pass through it to the map.

use std::collections::BTreeMap;
use std::sync::{LazyLock, Mutex};

use bevy::picking::Pickable;
use bevy::prelude::*;
use sc_sim::{
    Ability, ArmyResource, Command, ObjectId, ObjectKind, OrderKind, PlacementCheck, PlacementProblem, PlayerCommand,
    PlayerId, Refusal, Reject, Sim, SimEvent, Tech, Tick, TileProblem, WholeProblem, aircraft,
    defs::{AbilityArea, SpellKey},
};

use super::{CommandRefused, DataRefused, InvalidPlacement, InvalidTarget, PanelCommand, WhyUnavailable};
use crate::fog::LocalSight;
use crate::hud::HUD_BAR_HEIGHT_VH;
use crate::sim_driver::SimRes;
use crate::tuning::ClientTuning;
use crate::viewer_events::ViewerEvents;
use crate::{ClientMode, ClientSystems};

/// The message of an invalid target. Placeholder wording, the design's.
pub const INVALID_TARGET_TEXT: &str = "Invalid target";
/// The message of a Train that producers didn't queue for want of Space Crystals. Placeholder
/// wording.
pub const NO_CRYSTALS_TEXT: &str = "Not enough Space Crystals";
/// The message of a Build, Construct, Warp In or Expand a fight doesn't allow (`core/arena.md > Setup`). Placeholder
/// wording.
pub const NOT_IN_ARENA_TEXT: &str = "Not in the Arena";
/// The message of a Build its player can't pay for (`factions/syndicate/tunnels.md > Cost Scaling > Construction
/// Cost`). Placeholder wording.
pub const NO_SUPPLIES_TEXT: &str = "Not enough Supplies";
/// The message of a Train its player's Flux doesn't cover (`Recipe::flux`; `factions/colonists/overview.md > Flux`).
/// Placeholder wording.
pub const NO_FLUX_TEXT: &str = "Not enough Flux";
/// The message of a Train its player's Alloys don't cover (`Recipe::alloys`). Placeholder wording.
pub const NO_ALLOYS_TEXT: &str = "Not enough Alloys";
/// The message of a Train its player's Essence doesn't cover (`Recipe::essence`; `factions/colonists/overview.md >
/// Essence`). Placeholder wording.
pub const NO_ESSENCE_TEXT: &str = "Not enough Essence";
/// The messages of a producer that waits for room under the army cap, by the faction's cap (the faction's name in the
/// feedback; [`army_cap_text`]). Placeholder wordings.
pub const UNIT_CONTROL_TEXT: &str = "Unit Control limit reached";
pub const BEACON_CAPACITY_TEXT: &str = "Beacon Capacity limit reached";
pub const TUNNEL_SPACE_TEXT: &str = "Tunnel Space limit reached";
/// The message of a building that can't be placed for no rule the check names (the sim refused the command
/// otherwise). Placeholder wording, like those of [`placement_text`].
pub const CANNOT_PLACE_TEXT: &str = "Cannot place there";
/// The message of a Deploy whose Drone stopped short of its site. Placeholder wording.
pub const SITE_UNREACHED_TEXT: &str = "Could not reach the site";
/// The message of a Train pressed with every queue it would go to full. The design's wording.
pub const QUEUE_FULL_TEXT: &str = "Queue is full";
/// The message of a Cancel pressed with nothing to cancel. Placeholder wording.
pub const NOTHING_TO_CANCEL_TEXT: &str = "Nothing to cancel";
/// The message of a building to construct pressed while its constructor constructs or holds a building ready
/// (`factions/gdo/structures/deployment_center.md > ObjectInterfaceState[DeploymentCenter]`). Placeholder wording.
pub const BUSY_TEXT: &str = "Already building";
/// The message of an Attack pressed while every recipient is a Peacekeeper (Shielded), its shield up or on its way up.
/// Placeholder wording, after `factions/gdo/units/peacekeeper.md > Riot Shield`.
pub const SHIELDS_UP_TEXT: &str = "Lower the Riot Shield first";
/// The message of another command pressed while one awaits its target or a building is placed. Placeholder wording.
pub const CANCEL_FIRST_TEXT: &str = "Cancel the current command first";
/// The message of a command the type can't carry out (Reverse, AttackGround). Placeholder wording.
pub const NOT_FOR_TYPE_TEXT: &str = "Not available for this unit";
/// The message of a command or building that isn't in the game yet. Placeholder wording.
pub const NOT_YET_TEXT: &str = "Not available yet";
/// The message of a Place button pressed while its building is under construction, greyed. Placeholder wording.
pub const UNDER_CONSTRUCTION_TEXT: &str = "Still under construction";
/// The message of a refusal the others don't name. Placeholder wording.
pub const CANNOT_DO_TEXT: &str = "Cannot do that now";
/// The message of an Eject of a unit type none of which is in the Tunnel Network free to leave
/// (`Reject::NotInNetwork`; `factions/syndicate/tunnel_menus.md > EjectMenu`). Placeholder wording.
pub const NONE_INSIDE_TEXT: &str = "None in the Tunnel Network";
/// The message of an Eject while every unit of the type only just walked in (`Reject::InTransit`;
/// `factions/syndicate/tunnel_menus.md > EjectMenu`). Placeholder wording.
pub const IN_TRANSIT_TEXT: &str = "Still in transit";
/// The message of an Eject of a unit type this Tunnel's tier doesn't let out (`Reject::NoTransit`;
/// `factions/syndicate/tunnel_menus.md > EjectMenu`). Placeholder wording.
pub const TIER_TOO_LOW_TEXT: &str = "This Tunnel's tier is too low";
/// The message of an expansion pressed or placed while its Tunnel performs an operation (`Reject::OperationUnderWay`;
/// `factions/syndicate/tunnel_menus.md > ExpandMenu`). Placeholder wording.
pub const OPERATION_UNDER_WAY_TEXT: &str = "This Tunnel is busy";
/// The message of an Attack its unit can't carry out, the target inside its MinRange and the unit unable to move
/// (`SimEvent::TargetTooClose`), and of an Attack Ground whose location is (`SimEvent::LocationTooClose`). The design's
/// wording.
pub const TARGET_TOO_CLOSE_TEXT: &str = "Target too close";
/// The message of an Enter that ended at a building's entrance with no room in its pool (`SimEvent::EnterFailed` with
/// `full`; `factions/cults/structures/README.md > Entering pool buildings`). Placeholder wording.
pub const BUILDING_FULL_TEXT: &str = "No room inside";
/// The message of a pool building's training or Release, or a kind button, pressed while no Recruit of its kind is free
/// inside (`Reject::NoRecruit`, `sc_sim::Refusal::NoRecruit`), and of an Altar's order, Release or tile while no unit
/// of its type and state is. Placeholder wording.
pub const NO_RECRUIT_TEXT: &str = "No free unit of that kind";
/// The message of an Eject All pressed with nothing in the pool (`Reject::NothingInside`;
/// `factions/cults/structures/armory.md > ObjectInterfaceState[Armory]`), of any building that holds units. Placeholder
/// wording.
pub const NOTHING_INSIDE_TEXT: &str = "No free unit inside";

/// The message of an Enter or an Unload All on a Pilgrim that isn't docked on an own Airstrip (`Reject::NotDocked`).
pub const NOT_DOCKED_TEXT: &str = "Not docked";
/// The message of an Altar's order for units that have an Augmentation it applies (`Reject::AlreadyAugmented`;
/// `factions/cults/augmentation.md > Altar > Augmentation Orders`), which the panel never shows. Placeholder wording.
pub const ALREADY_AUGMENTED_TEXT: &str = "Already has that Augmentation";
/// The message of a Temple's key while its line's next level is queued or in progress at one of the player's structures
/// (`Reject::ResearchUnderWay`; `factions/cults/structures/temple.md > Placeholder stats`).
pub const IN_PROGRESS_TEXT: &str = "In progress";
/// The message of a technology the player has completed (`Reject::Researched`; `core/tech_and_research.md > Research >
/// Shared Rules` 4), which the panel never shows. Placeholder wording.
pub const RESEARCHED_TEXT: &str = "Already researched";
/// The message of a spell pressed while none of its casters has the energy it needs (`Reject::NotEnoughEnergy`;
/// `factions/cults/units/disciple.md > Placeholder stats > Shroud numbers`). Placeholder wording.
pub const NOT_ENOUGH_ENERGY_TEXT: &str = "Not enough energy";
/// The message of a Stasis Shield or a Transport aimed at a unit in stasis (`Reject::TargetInStasis`;
/// `factions/colonists/units/shield_battery.md > Stasis Shield`). Placeholder wording.
pub const TARGET_IN_STASIS_TEXT: &str = "Target is in stasis";
/// The message of a Stasis Shield aimed at a unit being transported (`Reject::TargetBeingTransported`;
/// `factions/colonists/units/shield_battery.md > Stasis Shield`). Placeholder wording.
pub const TARGET_BEING_TRANSPORTED_TEXT: &str = "Target is being transported";
/// The message of a Scan pressed while its station cools down (`Reject::CoolingDown`;
/// `factions/gdo/structures/radar_station.md > Placeholder stats`). Placeholder wording.
pub const COOLING_DOWN_TEXT: &str = "Cooling down";
/// The message of a command of units in stasis (`Reject::InStasis`, `sc_sim::stasis`).
/// Placeholder wording.
pub const IN_STASIS_TEXT: &str = "Cannot act in stasis";
/// The message of a command of disabled units (`Reject::Disabled`, `sc_sim::disable`).
/// Placeholder wording.
pub const DISABLED_TEXT: &str = "Cannot act while disabled";
/// The message of a cast whose casters are all suppressed (`Reject::Suppressed`, `sc_sim::suppress`).
/// Placeholder (not in the design: the wording).
pub const SUPPRESSED_TEXT: &str = "Cannot cast while suppressed";
/// The message of a Disable aimed at a unit disabled already (`Reject::TargetDisabled`,
/// `sc_sim::disable`). Placeholder wording.
pub const TARGET_DISABLED_TEXT: &str = "Target is already disabled";
/// The message of a Phase Anchor while the caster's anchor flies (`Reject::AnchorInFlight`;
/// `systems/mechanics/anchored_teleport.md`). Placeholder wording.
pub const ANCHOR_IN_FLIGHT_TEXT: &str = "Anchor already in flight";
/// The message of a Phase Shift with no anchor in flight (`Reject::NoAnchor`; `systems/mechanics/anchored_teleport.md`).
/// Placeholder wording.
pub const NO_ANCHOR_TEXT: &str = "No anchor in flight";
/// The message of a Drop Off pressed while none of its workers carries a load (`Reject::NothingToDeliver`;
/// `factions/syndicate/units/agent.md > Agent ObjectInterfaceState`). Placeholder wording.
pub const NOTHING_CARRIED_TEXT: &str = "Not carrying resources";
/// The message of a Tunnel's Upgrade pressed at its top tier (`Reject::TopTier`; `factions/syndicate/tunnel_menus.md >
/// Tunnel ObjectInterfaceState`). Placeholder wording.
pub const TOP_TIER_TEXT: &str = "Already at the top tier";
/// The message of a Tunnel's Upgrade that something blocks, by the truth (`Reject::UpgradeBlocked`;
/// `factions/syndicate/tunnel_area_and_space.md > Tunnel Area Non-Overlap Rule`): it never says what, as the owner may
/// not see it. Placeholder wording.
pub const UPGRADE_BLOCKED_TEXT: &str = "Something blocks the upgrade";
/// The message of an order that would move a Drone Operator whose drone is out (`Reject::DroneOut`;
/// `factions/gdo/units/drone_operator.md > Launching and piloting`), of a second Launch Drone and of a Build Drone
/// meanwhile. Placeholder wording.
pub const DRONE_OUT_TEXT: &str = "The drone is out";
/// The message of a Build Drone with the stock full (`Reject::StockFull`; `factions/gdo/units/drone_operator.md > Drone
/// Stock`). Placeholder wording.
pub const STOCK_FULL_TEXT: &str = "Already carries a drone";
/// The message of a Buy Mine with the stock full, with those bought (`Reject::StockFull`; `factions/gdo/units/twister.md
/// > Mines`). Placeholder wording.
pub const MINES_FULL_TEXT: &str = "Already carries all its mines";
/// The message of a Buy with the stock full, by the stock's item (`Reject::StockFull`): a mine's
/// ([`MINES_FULL_TEXT`]), else a drone's ([`STOCK_FULL_TEXT`]).
pub fn stock_full_text(item: ObjectKind) -> &'static str {
    if item.def().mine.is_some() {
        MINES_FULL_TEXT
    } else {
        STOCK_FULL_TEXT
    }
}
/// The message of a Build Drone while one is bought (`Reject::PurchaseUnderWay`). Placeholder wording.
pub const PURCHASE_UNDER_WAY_TEXT: &str = "Already building a drone";
/// The message of a Launch Drone with none in stock (`Reject::StockEmpty`; `factions/gdo/units/drone_operator.md >
/// Drone Stock`). Placeholder wording.
pub const STOCK_EMPTY_TEXT: &str = "No drone to launch";
/// The message of an Airfield's Q with its assignments and its queue at its capacity, and of a Rebase onto it
/// (`Reject::AirfieldFull`, `Refusal::AirfieldFull`; `factions/gdo/structures/airfield.md > Aircraft Support`).
pub const AIRFIELD_FULL_TEXT: &str = "Airfield full";
/// The message of a Return to Base for aircraft without a base (`Reject::NoBase`;
/// `systems/mechanics/aircraft_landing.md > Assigned base`). Placeholder wording.
pub const NO_BASE_TEXT: &str = "No Airfield assigned";
/// The message of a Return to Base for aircraft that rearm in their network with no Tunnel to land in
/// (`Reject::NoNetworkBase`; `systems/mechanics/aircraft_landing.md > Network base`). Placeholder wording.
pub const NO_NETWORK_BASE_TEXT: &str = "No Tier 3 Tunnel";
/// The message of an Attack or an Attack Ground for aircraft with no ammo left (`Reject::OutOfAmmo`;
/// `factions/gdo/units/hornet.md > AttackAttributes`). Placeholder wording.
pub const OUT_OF_AMMO_TEXT: &str = "Out of ammo";
/// The message of a Rebase onto what isn't one of the player's Airfields (`Reject::NotAnAirfield`).
/// Placeholder wording; no click gives one.
pub const NOT_AN_AIRFIELD_TEXT: &str = "Not an Airfield";
/// The message of an order that would move units of a type that can't move (`Reject::CannotMove`;
/// `factions/gdo/units/artillery_rig.md > Modes`), and of such an order a deploy dropped (`SimEvent::OrderDropped`).
/// Placeholder (not in the design: the wording).
pub const CANNOT_MOVE_TEXT: &str = "Cannot move while deployed";
/// The message of a Deploy or an Undeploy while every one of its units deploys already (`Reject::Deploying`;
/// `factions/gdo/units/artillery_rig.md > Modes`). Placeholder (not in the design: the wording).
pub const DEPLOYING_TEXT: &str = "Still switching modes";
/// The message of an illusion's R or F, its spells (`Reject::IllusionsCantCast`; `factions/cults/units/disciple.md >
/// Spells > Mirage`). Placeholder wording, which only the illusion's owner, who commands it, ever reads.
pub const ILLUSIONS_CANT_CAST_TEXT: &str = "Illusions can't cast";
/// The message of a targeted unit cast on a unit it doesn't take, and of such a queued cast dropped at its turn
/// (`Reject::InvalidCastTarget`; `systems/mechanics/energy_and_effects.md > Cast archetypes > Targeted unit cast`).
/// Placeholder (not in the design: the wording).
pub const INVALID_CAST_TARGET_TEXT: &str = "Invalid target";
/// The message of a toggle switched on with its tank empty (`Reject::TankEmpty`;
/// `factions/syndicate/units/shadebringer.md > Charges and recharging`). Placeholder wording.
pub const TANK_EMPTY_TEXT: &str = "Tank empty";
/// The message of a cast only castable in flight while its aircraft descends into an air entry door or rises out of an
/// air exit door (`Reject::AtAirDoor`; `systems/mechanics/refract.md > Rules`).
/// Placeholder (not in the design: the wording).
pub const AT_AIR_DOOR_TEXT: &str = "Cannot cast at an air door";
/// The message of a Thrust pressed with every charge spent (`Reject::NoCharges`;
/// `factions/syndicate/units/prism.md > Thrust`). Placeholder wording.
pub const NO_CHARGES_TEXT: &str = "Every charge is spent";
/// The reason a Guard's Sonic Grenade is greyed while no selected Guard carries its grenade
/// (`Reject::NoSonicGrenade`; `factions/syndicate/units/guard.md > Sonic Grenade (ability)`).
pub const NO_SONIC_GRENADE_TEXT: &str = "No sonic grenade";
/// The reason a Grenadier's EMP Grenade is greyed while no selected Grenadier carries its grenade
/// (`Reject::NoEmpGrenade`; `factions/syndicate/units/grenadier.md > EMP Grenade (ability)`).
pub const NO_EMP_GRENADE_TEXT: &str = "No EMP grenade";
/// The message of a Thrust pressed with a Thrust given or queued for every charge left (`Reject::ChargesClaimed`;
/// `factions/syndicate/units/prism.md > Placeholder stats`). Placeholder wording.
pub const CHARGES_CLAIMED_TEXT: &str = "A thrust is queued for every charge left";
/// The message of a Thrust at a point the Prism stands on (`Reject::ThrustAtSelf`;
/// `factions/syndicate/units/prism.md > Placeholder stats`: its own position, "no direction"). Placeholder wording.
pub const THRUST_AT_SELF_TEXT: &str = "No direction to thrust in";
/// The message of a Schedule Deliveries pressed while none of its Supply Towers has a chopper attached
/// (`Reject::NoChopperAttached`; `factions/gdo/economy.md > SupplyTower > ObjectInterfaceState[SupplyTower]`).
/// Placeholder wording.
pub const NO_CHOPPER_TEXT: &str = "No chopper attached";
/// The messages of a chopper's supply command with units aboard (`Reject::CarriesUnits`) and of a Load with Supplies
/// aboard (`Reject::CarriesSupplies`; `factions/gdo/units/supply_chopper.md > Cargo`). Placeholder wording.
pub const CARRIES_UNITS_TEXT: &str = "The chopper carries units";
pub const CARRIES_SUPPLIES_TEXT: &str = "The chopper carries Supplies";
/// The message of a chopper's order on a Supply Tower another chopper is attached to (`Reject::TowerTaken`;
/// `factions/gdo/economy.md > SupplyTower > Landing and Attachment`), and of a Pick Up Supplies or a Drop Off Supplies
/// on what isn't a station or an own Supply Tower (`Reject::NotAStation`, `Reject::NotASupplyTower`), which no click
/// gives. Placeholder wording.
pub const TOWER_TAKEN_TEXT: &str = "Another chopper is attached";
pub const NOT_A_STATION_TEXT: &str = "Not a Supply Delivery Station";
pub const NOT_A_TOWER_TEXT: &str = "Not one of your Supply Towers";
/// Placeholder look: amber text on a dark band, this far above the HUD Bar (percent of the surface height).
const TEXT_COLOR: Color = Color::srgb(1.0, 0.80, 0.30);
const BAND_COLOR: Color = Color::srgba(0.0, 0.0, 0.0, 0.55);
const TEXT_VH: f32 = 2.4;
const ABOVE_HUD_VH: f32 = 3.0;

/// The latest message that still shows.
#[derive(Resource, Debug)]
pub struct TargetFeedback {
    /// The sim's tick of its cause; `None` while no message shows.
    pub since: Option<Tick>,
    /// What it says.
    pub text: &'static str,
    /// The `SimRes::generation` it belongs to: a replaced sim shows none.
    generation: Option<u32>,
    /// How many ticks it shows: a refusal of the data files' longer than the rest.
    lasts: u32,
    /// The player whose message it is: the local player its cause came from (their click or press, or an event of
    /// theirs, `crate::viewer_events`). It shows to them alone, so the debug player switch (F2) takes it off the line:
    /// another player's refusal is none of the new local player's. `None` for a data directory's refusal, which is
    /// nobody's and shows to whoever plays.
    owner: Option<PlayerId>,
}

impl Default for TargetFeedback {
    fn default() -> Self {
        Self {
            since: None,
            text: INVALID_TARGET_TEXT,
            generation: None,
            lasts: 0,
            owner: None,
        }
    }
}

/// The message's node, shown while [`TargetFeedback::since`] is set, in the game modes.
#[derive(Component)]
pub struct TargetFeedbackView;

/// The message's text.
#[derive(Component)]
struct FeedbackText;

pub struct FeedbackPlugin;

impl Plugin for FeedbackPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TargetFeedback>()
            .add_systems(Startup, spawn_feedback)
            .add_systems(Update, show_feedback.in_set(ClientSystems::Present));
    }
}

fn spawn_feedback(mut commands: Commands) {
    commands.spawn((
        Name::new("Target feedback"),
        TargetFeedbackView,
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            width: percent(100),
            bottom: vh(HUD_BAR_HEIGHT_VH + ABOVE_HUD_VH),
            justify_content: JustifyContent::Center,
            ..default()
        },
        Pickable::IGNORE,
        Visibility::Hidden,
        children![(
            Node {
                padding: UiRect::axes(vh(1.2), vh(0.4)),
                ..default()
            },
            BackgroundColor(BAND_COLOR),
            Pickable::IGNORE,
            children![(
                FeedbackText,
                Text::new(INVALID_TARGET_TEXT),
                TextFont::from_font_size(FontSize::Vh(TEXT_VH)),
                TextColor(TEXT_COLOR),
                Pickable::IGNORE,
            )],
        )],
    ));
}

/// The message of a producer that didn't queue a unit others of its command took: for want of Space Crystals, of
/// Supplies (the Drone Operator's), of Flux (the Psion's), or of a free Recruit of the kind at a pool building; none
/// for a full queue.
fn refusal_text(reason: Refusal) -> Option<&'static str> {
    match reason {
        Refusal::Crystals => Some(NO_CRYSTALS_TEXT),
        Refusal::Supplies => Some(NO_SUPPLIES_TEXT),
        Refusal::Flux => Some(NO_FLUX_TEXT),
        Refusal::Alloys => Some(NO_ALLOYS_TEXT),
        Refusal::Essence => Some(NO_ESSENCE_TEXT),
        Refusal::QueueFull => None,
        Refusal::NoRecruit => Some(NO_RECRUIT_TEXT),
        Refusal::AirfieldFull => Some(AIRFIELD_FULL_TEXT),
    }
}

/// The message of a producer whose unit waits for room under the army cap `resource` (`SimEvent::ProductionWaiting`;
/// placeholder for its notification), named after it: Unit Control, the Colonists' Beacon Capacity, or the Syndicate's
/// Tunnel Space. The Cults' Unit Control makes nothing wait (`ArmyResource::reserves`), and would read as the GDO's.
pub fn army_cap_text(resource: ArmyResource) -> &'static str {
    match resource {
        ArmyResource::BeaconCapacity => BEACON_CAPACITY_TEXT,
        ArmyResource::UnitControl | ArmyResource::CultsUnitControl => UNIT_CONTROL_TEXT,
        ArmyResource::TunnelSpace => TUNNEL_SPACE_TEXT,
    }
}

/// The message of a building that can't be placed, by the first rule its placement breaks
/// (`sc_sim::PlacementCheck::first_problem`; `core/entities.md > Placement Validation`). Placeholder wordings: the
/// design gives none.
pub fn placement_text(problem: Option<PlacementProblem>) -> &'static str {
    match problem {
        Some(PlacementProblem::Whole(problem)) => match problem {
            WholeProblem::NotAStructure => CANNOT_PLACE_TEXT,
            WholeProblem::OutsideBuildArea => "Outside the build area",
            WholeProblem::NotOnPatch => "Must be placed on a crystal patch",
            WholeProblem::TunnelAreaOffMap => "The Tunnel Area reaches off the map",
            WholeProblem::TunnelAreaNotDrillable => "The Tunnel Area must be drillable ground",
            WholeProblem::TunnelAreaOverlap => "The Tunnel Area overlaps another Tunnel's",
            WholeProblem::OutsideTunnelArea => "Must be inside a Tunnel Area",
        },
        Some(PlacementProblem::Tile(_, problem)) => match problem {
            TileProblem::OffMap => "Outside the map",
            TileProblem::NotBuildable => "Cannot build on this ground",
            TileProblem::NotDrillable => "Cannot drill this ground",
            TileProblem::NotFlat => "Ground is not flat",
            TileProblem::NotVisible => "Cannot build where you cannot see",
            TileProblem::Structure => "Blocked by a structure",
            TileProblem::Resource => "Blocked by a resource",
            TileProblem::Unit => "Blocked by a unit",
            TileProblem::Reserved => "A building is already ordered there",
        },
        None => CANNOT_PLACE_TEXT,
    }
}

/// The message of a greyed-out button pressed, by why it is greyed out: the gate's refusal
/// ([`reject_text`]), the Riot Shields, a command awaiting its target, the type, that it isn't in the game yet, or a
/// Place button's building under construction.
pub fn unavailable_text(why: WhyUnavailable) -> &'static str {
    match why {
        WhyUnavailable::Refused(reject) => reject_text(reject),
        WhyUnavailable::ShieldsUp => SHIELDS_UP_TEXT,
        WhyUnavailable::Waiting => CANCEL_FIRST_TEXT,
        WhyUnavailable::NotForThisType => NOT_FOR_TYPE_TEXT,
        WhyUnavailable::NotYet => NOT_YET_TEXT,
        WhyUnavailable::UnderConstruction => UNDER_CONSTRUCTION_TEXT,
        WhyUnavailable::CoolingDown(spell) => cooling_down_text(spell),
    }
}

/// The message of a spell pressed while it cools down (`systems/mechanics/ability_cooldowns.md`;
/// `systems/controls/interface.md > Pressing an unavailable command`): the spell's name and `is cooling down`, as in
/// `Disable is cooling down`. Each spell's is made once, the first time one is asked for, and lives as long as the
/// game, as [`requires_text`]'s do.
pub fn cooling_down_text(spell: SpellKey) -> &'static str {
    static TEXTS: Mutex<BTreeMap<SpellKey, &'static str>> = Mutex::new(BTreeMap::new());
    let mut texts = TEXTS.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    texts.entry(spell).or_insert_with(|| {
        let name = PanelCommand::of_spell(spell).name();
        format!("{name} is cooling down").leak()
    })
}

/// The message of a command the gate refuses (`sc_sim::Reject`), as a greyed-out button or a Warp In click says it, the
/// placement's first problem ([`placement_text`]), an EjectMenu tile's, an ExpandMenu entry's and the Tunnel's
/// Cancel's, a prerequisite missing ([`requires_text`]), the Tunnel's Upgrade's, a pool building's, a Temple's key's, a
/// Drone Operator's (its drone out, its stock full, empty or being filled; Supplies short for the Barracks' R), a
/// Scan's (its station cooling down), an Airfield's and its aircraft's (the Airfield full, no base, out of ammo, not an
/// Airfield), a vehicle's (it can't move, it deploys already), an illusion's spells' ([`ILLUSIONS_CANT_CAST_TEXT`]), a
/// tank's toggle's ([`TANK_EMPTY_TEXT`]), a Sonic Grenade's ([`NO_SONIC_GRENADE_TEXT`]), the supply run's (no chopper attached, a Tower taken, not a station, not a
/// Tower), and placeholders for the others.
pub fn reject_text(reject: Reject) -> &'static str {
    match reject {
        Reject::InsufficientCrystals => NO_CRYSTALS_TEXT,
        Reject::InsufficientSupplies => NO_SUPPLIES_TEXT,
        Reject::InsufficientFlux => NO_FLUX_TEXT,
        Reject::InsufficientAlloys => NO_ALLOYS_TEXT,
        Reject::InsufficientEssence => NO_ESSENCE_TEXT,
        Reject::QueueFull => QUEUE_FULL_TEXT,
        Reject::NothingQueued
        | Reject::NotConstructing
        | Reject::NothingReady
        | Reject::NotTransforming
        | Reject::NoOperation(_) => NOTHING_TO_CANCEL_TEXT,
        Reject::ConstructorBusy(_) => BUSY_TEXT,
        Reject::CannotAttack => SHIELDS_UP_TEXT,
        Reject::NotInArena(_) => NOT_IN_ARENA_TEXT,
        Reject::Unplaceable(problem) => placement_text(Some(problem)),
        Reject::NotInNetwork(_) => NONE_INSIDE_TEXT,
        Reject::InTransit(_) => IN_TRANSIT_TEXT,
        Reject::NoTransit { .. } | Reject::TierRequirement { .. } => TIER_TOO_LOW_TEXT,
        Reject::OperationUnderWay(_) => OPERATION_UNDER_WAY_TEXT,
        Reject::NothingToDeliver => NOTHING_CARRIED_TEXT,
        Reject::Requires(kind) => requires_text(kind),
        Reject::TopTier(_) => TOP_TIER_TEXT,
        Reject::UpgradeBlocked(_) => UPGRADE_BLOCKED_TEXT,
        Reject::NoRecruit(_) => NO_RECRUIT_TEXT,
        Reject::NothingInside => NOTHING_INSIDE_TEXT,
        Reject::NotDocked(_) => NOT_DOCKED_TEXT,
        Reject::AlreadyAugmented(_) => ALREADY_AUGMENTED_TEXT,
        Reject::ResearchUnderWay(_) => IN_PROGRESS_TEXT,
        Reject::Researched(_) => RESEARCHED_TEXT,
        Reject::RequiresTech(tech) => requires_tech_text(tech),
        Reject::RequiresTunnelTier(tier) => requires_tunnel_tier_text(tier),
        Reject::NotEnoughEnergy => NOT_ENOUGH_ENERGY_TEXT,
        Reject::TargetInStasis => TARGET_IN_STASIS_TEXT,
        Reject::TargetBeingTransported => TARGET_BEING_TRANSPORTED_TEXT,
        Reject::DroneOut => DRONE_OUT_TEXT,
        Reject::StockFull(item) => stock_full_text(item),
        Reject::PurchaseUnderWay => PURCHASE_UNDER_WAY_TEXT,
        Reject::StockEmpty => STOCK_EMPTY_TEXT,
        Reject::CoolingDown => COOLING_DOWN_TEXT,
        Reject::InStasis => IN_STASIS_TEXT,
        Reject::Disabled => DISABLED_TEXT,
        Reject::Suppressed => SUPPRESSED_TEXT,
        Reject::TargetDisabled => TARGET_DISABLED_TEXT,
        Reject::AnchorInFlight => ANCHOR_IN_FLIGHT_TEXT,
        Reject::NoAnchor => NO_ANCHOR_TEXT,
        Reject::AirfieldFull => AIRFIELD_FULL_TEXT,
        Reject::NoBase => NO_BASE_TEXT,
        Reject::NoNetworkBase => NO_NETWORK_BASE_TEXT,
        Reject::OutOfAmmo => OUT_OF_AMMO_TEXT,
        Reject::NotAnAirfield(_) => NOT_AN_AIRFIELD_TEXT,
        Reject::CannotMove => CANNOT_MOVE_TEXT,
        Reject::Deploying => DEPLOYING_TEXT,
        Reject::IllusionsCantCast => ILLUSIONS_CANT_CAST_TEXT,
        Reject::InvalidCastTarget => INVALID_CAST_TARGET_TEXT,
        Reject::TankEmpty => TANK_EMPTY_TEXT,
        Reject::NoCharges => NO_CHARGES_TEXT,
        Reject::AtAirDoor => AT_AIR_DOOR_TEXT,
        Reject::ChargesClaimed => CHARGES_CLAIMED_TEXT,
        Reject::ThrustAtSelf => THRUST_AT_SELF_TEXT,
        Reject::NoSonicGrenade => NO_SONIC_GRENADE_TEXT,
        Reject::NoEmpGrenade => NO_EMP_GRENADE_TEXT,
        Reject::NoChopperAttached => NO_CHOPPER_TEXT,
        Reject::CarriesUnits => CARRIES_UNITS_TEXT,
        Reject::CarriesSupplies => CARRIES_SUPPLIES_TEXT,
        Reject::TowerTaken(_) => TOWER_TAKEN_TEXT,
        Reject::NotAStation(_) => NOT_A_STATION_TEXT,
        Reject::NotASupplyTower(_) => NOT_A_TOWER_TEXT,
        _ => CANNOT_DO_TEXT,
    }
}

/// The message of an entry whose prerequisite the player doesn't own (`Reject::Requires`; `core/tech_and_research.md >
/// Tech Prerequisites`; `factions/syndicate/structures/hideout.md > ObjectInterfaceState[Hideout]`): `Requires`, the
/// type's name and its article, as in `Requires an Optics Lab`. Each type's is made once, the first time one is asked
/// for, and lives as long as the game, as the messages do (`TargetFeedback::text`).
pub fn requires_text(kind: ObjectKind) -> &'static str {
    static TEXTS: LazyLock<Vec<&'static str>> = LazyLock::new(|| {
        (ObjectKind::ALL.iter())
            .map(|kind| {
                let name = kind.def().name;
                let article = if name.starts_with(['A', 'E', 'I', 'O', 'U']) {
                    "an"
                } else {
                    "a"
                };
                &*format!("Requires {article} {name}").leak()
            })
            .collect()
    });
    TEXTS[kind as usize]
}

/// The message of a technology whose previous level the player hasn't completed (`Reject::RequiresTech`;
/// `core/tech_and_research.md > Tech Prerequisites > Research Prerequisites`), which the panel never shows, as its key
/// shows the previous level until then: `Requires` and the technology's name, as a building's prerequisite says it
/// ([`requires_text`]).
pub fn requires_tech_text(tech: Tech) -> &'static str {
    static TEXTS: LazyLock<Vec<&'static str>> = LazyLock::new(|| {
        (Tech::ALL.iter())
            .map(|tech| &*format!("Requires {}", tech.def().name).leak())
            .collect()
    });
    TEXTS[tech as usize]
}

/// The message of a technology whose Tunnel tier the player doesn't own (`Reject::RequiresTunnelTier`;
/// `factions/syndicate/overview.md > Research`): `Requires a Tier 2 Tunnel`.
pub fn requires_tunnel_tier_text(tier: u8) -> &'static str {
    match tier {
        2 => "Requires a Tier 2 Tunnel",
        3 => "Requires a Tier 3 Tunnel",
        _ => "Requires a higher-tier Tunnel",
    }
}

/// The message of an order of `unit`'s dropped (`SimEvent::OrderDropped`): the gate's refusal of that order, unqueued,
/// to the unit as it is now ([`reject_text`]), as the order's greyed button or a refused click says it.
///
/// - **A vehicle deploy's drops** as it ended (`factions/gdo/units/artillery_rig.md > Modes`): `Cannot move while
///   deployed` for a Move. An Attack or an Attack Ground the unit's type can't carry out (`Reject::CannotAttack`,
///   `Reject::CannotTargetGround`: a Rig undeployed) is [`NOT_FOR_TYPE_TEXT`], as a greyed Attack Ground says it, not
///   a Riot Shield's [`SHIELDS_UP_TEXT`]; so is an order the gate would take now, or one of a unit that is gone. An
///   Attack or an Attack Ground of an aircraft out of ammo, which the gate takes of one that rearms in its network but
///   which it drops as it starts with no Tunnel to rearm in (`factions/syndicate/units/specter.md > Attack`), is
///   [`OUT_OF_AMMO_TEXT`].
/// - **A queued cast dropped at its turn** (`systems/mechanics/energy_and_effects.md > Queueing`: the refusal
///   feedback): the refusal of the press or click that casts it now ([`dropped_cast`]): a cooldown as its greyed
///   button says it ([`cooling_down_text`]), the energy, no anchor in flight, a target gone, unseen or out of reach. A
///   cast the gate would take now failed for what it doesn't judge (a Suppress whose point its caster couldn't turn
///   within its CastArc, `sc_sim::orders::cast_toward`): [`CANNOT_DO_TEXT`]. **Placeholder (not in the design: the
///   message of a failure no press refuses)**.
/// - **The orders of a unit put in stasis**, dropped as it entered it (`systems/mechanics/stasis.md > Rules`; a Psion's
///   queued Preservation going off, `factions/colonists/units/psion.md > Preservation`), the unit in stasis now: its
///   stasis's refusal, [`IN_STASIS_TEXT`]. They are dropped on one tick, and the frame shows one message for its tick's
///   events (`show_feedback`), so the stasis gives it once, however many orders it dropped; a unit with none raises
///   none.
pub fn dropped_text(sim: &Sim, unit: ObjectId, order: OrderKind) -> &'static str {
    let Some(o) = sim.object(unit) else {
        return NOT_FOR_TYPE_TEXT;
    };
    if sim.stasis_of(unit).is_some() {
        return IN_STASIS_TEXT;
    }
    if matches!(order, OrderKind::Attack(_) | OrderKind::AttackGround(_)) && !aircraft::armed(o) {
        return OUT_OF_AMMO_TEXT;
    }
    let Some(player) = o.owner else {
        return NOT_FOR_TYPE_TEXT;
    };
    let (command, cast) = dropped_cast(o, order).map_or(
        (
            Command::Order {
                units: vec![unit],
                kind: order,
                queue: false,
            },
            None,
        ),
        |(command, spell)| (command, Some(spell)),
    );
    match (sim.validate(&PlayerCommand { player, command }), cast) {
        (Err(Reject::CoolingDown), Some(Some(spell))) => cooling_down_text(spell),
        (Err(Reject::CannotAttack | Reject::CannotTargetGround), _) | (Ok(()), None) => NOT_FOR_TYPE_TEXT,
        (Err(reject), _) => reject_text(reject),
        (Ok(()), Some(_)) => CANNOT_DO_TEXT,
    }
}

/// The command that casts now what the queued cast `order` of `o` would have cast at its turn, as its press or click
/// sends it unqueued (`super::interface::press`, `super::resolution`), and the spell whose cooldown it waits out, if
/// any (`PanelCommand::spell`): a self-cast, an anchor's launch or Phase Shift, a Mirage, a targeted unit cast as
/// `Command::Ability`; a Shroud as its unqueued order; a Prayer-mobile's cast as `Command::Cast`, one round its
/// caster (Inspire) where it stands now. `None` for an order that isn't a cast.
fn dropped_cast(o: &sc_sim::Object, order: OrderKind) -> Option<(Command, Option<SpellKey>)> {
    let units = vec![o.id];
    let ability = |ability| Command::Ability {
        units: units.clone(),
        ability,
    };
    Some(match order {
        OrderKind::CastSelf { spell } => (
            ability(Ability::CastSelf { spell }),
            PanelCommand::CastSelf(spell).spell(),
        ),
        OrderKind::PhaseAnchor { at } => (ability(Ability::PhaseAnchor { at }), PanelCommand::PhaseAnchor.spell()),
        OrderKind::PhaseShift => (ability(Ability::PhaseShift), None),
        OrderKind::Mirage => (ability(Ability::Mirage), None),
        OrderKind::CastOn { spell, target } => (
            ability(Ability::CastOn { spell, target }),
            PanelCommand::CastOn(spell).spell(),
        ),
        OrderKind::Shroud => (
            Command::Order {
                units: units.clone(),
                kind: order,
                queue: false,
            },
            None,
        ),
        OrderKind::CastToward { ability, at } => {
            let at = match ability.def().area {
                AbilityArea::AroundCaster => o.pos,
                _ => at,
            };
            (
                Command::Cast {
                    casters: units.clone(),
                    ability,
                    at,
                },
                None,
            )
        }
        _ => return None,
    })
}

/// The message of a Deploy or a Build that failed on arrival (`SimEvent::DeployFailed`, `SimEvent::BuildFailed`): the
/// first problem the check of its site found ([`placement_text`]), or, with none, that the worker stopped short of the
/// footprint.
pub fn deploy_failed_text(problems: &PlacementCheck) -> &'static str {
    match problems.first_problem() {
        Some(problem) => placement_text(Some(problem)),
        None => SITE_UNREACHED_TEXT,
    }
}

/// Takes the frame's invalid clicks (on a target, or a placement), its greyed-out buttons pressed, the refusals and
/// the waits of the producers, constructors and units, the orders their deploys dropped, that the local player
/// perceives (their own:
/// `crate::viewer_events`), and the data files' refusals, and shows the latest one's message for
/// `FeedbackTuning::feedback_ticks` (a data file's for `FeedbackTuning::refusal_ticks`). A message shows to
/// the player it belongs to ([`TargetFeedback::owner`]): once F2 switches to another player, an earlier one of the
/// player before goes, and doesn't come back on the switch back.
#[expect(clippy::too_many_arguments, reason = "a system's parameters")]
fn show_feedback(
    mode: Res<ClientMode>,
    sim: Res<SimRes>,
    sight: LocalSight,
    tuning: Res<ClientTuning>,
    mut invalid: MessageReader<InvalidTarget>,
    mut unplaceable: MessageReader<InvalidPlacement>,
    mut unavailable: MessageReader<CommandRefused>,
    mut data: MessageReader<DataRefused>,
    events: Res<ViewerEvents>,
    mut feedback: ResMut<TargetFeedback>,
    mut views: Query<&mut Visibility, With<TargetFeedbackView>>,
    mut texts: Query<&mut Text, With<FeedbackText>>,
) {
    let clicks = invalid.read().map(|click| (click.tick, INVALID_TARGET_TEXT));
    let placements = unplaceable
        .read()
        .map(|click| (click.tick, placement_text(click.problem)));
    let presses = unavailable
        .read()
        .map(|press| (press.tick, unavailable_text(press.why)));
    let refusals = (events.perceived_by(sight.sim(), sight.get())).filter_map(|(tick, event, _)| match event {
        SimEvent::ProductionRefused { reason, .. } => Some((tick, refusal_text(*reason)?)),
        SimEvent::ProductionWaiting { reason, .. } => Some((tick, army_cap_text(*reason))),
        SimEvent::PlacementRefused { problems, .. } => Some((tick, placement_text(problems.first_problem()))),
        SimEvent::DeployFailed { problems, .. } | SimEvent::BuildFailed { problems, .. } => {
            Some((tick, deploy_failed_text(problems)))
        }
        SimEvent::TargetTooClose { .. } | SimEvent::LocationTooClose { .. } => Some((tick, TARGET_TOO_CLOSE_TEXT)),
        SimEvent::EnterFailed { full: true, .. } => Some((tick, BUILDING_FULL_TEXT)),
        SimEvent::OrderDropped { unit, order } => Some((tick, dropped_text(&sim, *unit, *order))),
        _ => None,
    });
    let lasts = tuning.feedback.feedback_ticks;
    let local = Some(sight.get().player());
    let files = (data.read()).map(|refused| (refused.tick, refused.text, tuning.feedback.refusal_ticks, None));
    let latest = (clicks.chain(placements).chain(presses).chain(refusals))
        .map(|(tick, text)| (tick, text, lasts, local))
        .chain(files)
        .max_by_key(|&(tick, _, _, _)| tick);
    let generation = Some(sim.generation());
    let earlier = feedback
        .since
        .filter(|_| feedback.generation == generation && feedback.owner.is_none_or(|owner| Some(owner) == local))
        .map(|since| (since, feedback.text, feedback.lasts, feedback.owner));
    let shown = latest
        .or(earlier)
        .filter(|&(tick, _, lasts, _)| sim.tick().saturating_sub(tick) < lasts);
    let (since, text, lasts, owner) = shown.map_or(
        (None, feedback.text, feedback.lasts, feedback.owner),
        |(tick, text, lasts, owner)| (Some(tick), text, lasts, owner),
    );
    if feedback.since != since
        || feedback.text != text
        || feedback.generation != generation
        || feedback.lasts != lasts
        || feedback.owner != owner
    {
        feedback.since = since;
        feedback.text = text;
        feedback.generation = generation;
        feedback.lasts = lasts;
        feedback.owner = owner;
    }
    for mut shown_text in &mut texts {
        if shown_text.0 != text {
            shown_text.0 = text.to_string();
        }
    }
    let visibility = if since.is_some() && mode.is_game() {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for mut view in &mut views {
        view.set_if_neq(visibility);
    }
}
