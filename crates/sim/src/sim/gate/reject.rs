//! Why the sim ignores a command ([`Reject`]), and how it says so. Moved out of `sim/gate.rs` whole.

use std::fmt;

use crate::augmentation::{AugmentOrder, RecruitKind};
use crate::defs::{ObjectKind, Tech};
use crate::economy::Price;
use crate::ids::{ObjectId, PlayerId};
use crate::orders::MAX_ORDER_UNITS;
use crate::placement::PlacementProblem;
use crate::ruleset::RuleField;
use crate::scenario::SpawnProblem;

/// Why the sim ignores a command (`Sim::validate`).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Reject {
    /// The issuing player, or the player a debug command names, is not in the game.
    UnknownPlayer(PlayerId),
    /// The game is over (`core/game_rules.md > End of Game`, `Sim::outcome`): the sim accepts no command any more.
    GameOver,
    /// The issuing player is defeated, and nothing they had can be commanded again (`core/game_rules.md > On
    /// Defeat`); or a debug spawn would give a defeated player an object.
    Defeated(PlayerId),
    /// Debug commands are off in this game ([`crate::sim::SimConfig::debug`]).
    DebugDisabled,
    /// No object has this id: it never existed, or it is gone.
    UnknownObject(ObjectId),
    /// The object belongs to someone else, and only its owner may order it.
    NotOwned(ObjectId),
    /// The object can't be created as asked.
    Spawn(SpawnProblem),
    /// Every object id is used up.
    OutOfIds,
    /// A tile-based object keeps its placement: only units move.
    TileObject(ObjectId),
    /// The position is not finite or lies off the map.
    OffMap,
    /// None of the units an order names exists any more (or takes orders).
    NoUnits,
    /// An order names more than [`MAX_ORDER_UNITS`] units.
    TooManyUnits,
    /// The order's target can't be attacked: it is indestructible
    /// (`systems/controls/commands.md > Attack`: a destructible object).
    NotAttackable(ObjectId),
    /// The order's target isn't in the issuing player's sight (`core/vision.md > Explored Selectability`).
    NotVisible(ObjectId),
    /// None of the units an ability names has that ability.
    LacksAbility,
    /// None of the units an Attack order names can attack now: their Riot Shields are up
    /// (`factions/gdo/units/peacekeeper.md > Riot Shield`: it allows no attack orders), or they have no
    /// weapon (the Disciple's "AttackAttributes - None"; `combat::takes_attack_orders`).
    CannotAttack,
    /// A unit's box there would overlap a blocked tile, a blocking footprint or the map's edge
    /// (`docs/movement.md > 3`).
    Blocked,
    /// A unit's box there would overlap this unit of its layer, or a blocking footprint would cover this unit
    /// (`docs/movement.md > 3`).
    Occupied(ObjectId),
    /// A footprint there would overlap this object's (`core/entities.md > Placement Validation`): only a plate
    /// shares its tile, with the uncovered patch it is placed onto (`ObjectKind::may_overlap`).
    Overlaps(ObjectId),
    /// None of the objects a production command names produces units (or exists any more).
    NoProducers,
    /// None of the producers can produce a unit of this kind (`factions/gdo/structures/barracks.md > Produces`).
    CannotProduce(ObjectKind),
    /// The BuildQueue of every producer that could train the unit is full (20 with the unit in
    /// production).
    QueueFull,
    /// The player's Space Crystals don't cover the unit, or the building to construct
    /// (`factions/gdo/structures/deployment_center.md >
    /// ObjectInterfaceState[DeploymentCenter]`). The army cap refuses nothing: it is checked when
    /// production starts (`Production::blocked`), and M2's `UnitControlCap` went with the check at queue time.
    InsufficientCrystals,
    /// The player's Supplies don't cover a Build order's price (`factions/syndicate/tunnels.md > Cost Scaling >
    /// Construction Cost`; `Sim::build_price`), or a unit's (`Recipe::supplies`; `factions/gdo/structures/barracks.md >
    /// ObjectInterfaceState[Barracks]`: only with sufficient Space Crystals and Supplies).
    InsufficientSupplies,
    /// Cancel Production: no producer has anything queued; Cancel Purchase: no unit buys anything for its stock
    /// (`crate::stock`).
    NothingQueued,
    /// None of the objects a construction command names is one of the player's constructors that exists
    /// (`crate::construction`); for a Warp In, one of the player's Beacons (`crate::transform`).
    NoConstructor,
    /// A Place names more than one constructor: one building is placed by one constructor; a
    /// Warp In more than one Beacon: one Beacon becomes the building; a Deploy more than one
    /// Drone: one Drone becomes the Beacon (`crate::deploy`).
    SeveralConstructors,
    /// The building isn't on the constructor's `Constructs` list (`factions/gdo/structures/deployment_center.md >
    /// Constructs`, `factions/gdo/economy.md > ExtractionFacility > Constructs`), or on the Beacon's
    /// (`factions/colonists/economy.md > Warp In > Constructs List`).
    CannotConstruct(ObjectKind),
    /// The constructor is constructing, or holds a building ready to place: its other build options are unavailable
    /// (`factions/gdo/structures/deployment_center.md > ObjectInterfaceState[DeploymentCenter]`); the Beacon of a Warp
    /// In is transforming itself (a Beacon still being deployed).
    ConstructorBusy(ObjectId),
    /// A Cancel Construction to a constructor that isn't constructing.
    NotConstructing,
    /// A Cancel Ready Building or a Place to a constructor that holds no building ready to place.
    NothingReady,
    /// None of the units a Gather or a Drop Off order names is a worker (`factions/colonists/units/drone.md`), none
    /// of those a Gather on a Supply Delivery Station names gathers Supplies (`Sim::gatherers_among`), or
    /// none of those a Deploy names deploys (`crate::deploy`).
    NoWorkers,
    /// A Gather's target isn't a Space Crystals patch that workers can gather, nor a Supply Delivery Station: another
    /// object, or a patch under a mining structure.
    NotGatherable(ObjectId),
    /// The target of a Drop Off order or of Set Drop-off Location isn't a drop-off of the player's, an own Egress
    /// Node (`factions/colonists/units/drone.md > Assigned Drop-off`).
    NotDropOff(ObjectId),
    /// The ready building can't be placed there (`core/entities.md > Placement Validation`, `crate::placement`): the
    /// first problem the placement check finds. When a Place is refused for this as it applies, the sim says why
    /// (`SimEvent::PlacementRefused`); a Warp In the same.
    Unplaceable(PlacementProblem),
    /// A Cancel Warp In to objects none of which is transforming (`factions/colonists/economy.md > Warp In > Cancel
    /// Warp In`, `crate::transform`).
    NotTransforming,
    /// A Drop Off order to workers none of which carries anything (the empty ones among loaded ones are left out).
    NothingToDeliver,
    /// A debug SetTier to an object without that tier: it isn't a Tunnel, or its tier table hasn't the tier
    /// (`factions/syndicate/tunnels.md > Tunnel > Tiers`: 1 to 3).
    NoSuchTier { id: ObjectId, tier: u8 },
    /// The target of an Enter order is neither a Tunnel in operation nor a building that holds units
    /// (`systems/controls/commands.md > Enter`), or the target of a Tunnel command isn't a Tunnel in operation. Or the target
    /// of an Enter is a carrier that doesn't load now (`crate::carry::loads`: the Subterranean Transport underground).
    /// Or a Set Rally Point names no building but Tunnels not in operation (`Sim::check_production`).
    NotATunnel(ObjectId),
    /// The target of an Enter, or a carrier an Unload All names, is a Docked carrier that isn't docked
    /// (`crate::carry::docked`; `systems/mechanics/carrying.md > Docked carrier`: it loads and unloads only while
    /// landed on one of its own structures): a Pilgrim in flight.
    NotDocked(ObjectId),
    /// The Tunnel's tier lets none of the units an Enter names into the network, or not a unit of the kind an Eject
    /// names out of it (`factions/syndicate/tunnels.md > Tunnel Network > Transit Tier Requirements`): an air
    /// unit below Tier 3, whose air doors it goes through.
    NoTransit { tunnel: ObjectId, kind: Option<ObjectKind> },
    /// An Eject for a kind of which the player has no unit in the Tunnel Network that isn't queued to come out
    /// already (`factions/syndicate/tunnel_menus.md > EjectMenu`).
    NotInNetwork(ObjectKind),
    /// An Eject for a kind whose units in the network all walked in less than the transit delay ago
    /// (`factions/syndicate/tunnels.md > Tunnel Network > Transit delay`: For 2 s it can't be
    /// ejected anywhere).
    InTransit(ObjectKind),
    /// None of the units an Attack Ground names has an attack that can target the ground
    /// (`systems/controls/commands.md > AttackGround`: needs an AttackType with CanTargetGround;
    /// `combat::can_target_ground`).
    CannotTargetGround,
    /// None of the units an Attack names has a weapon that can hit its target, an object of a domain no weapon of
    /// theirs targets (`systems/combat.md > ValidTarget` 3; `combat::domain_allows`): a Twister's anti-air machine gun
    /// at a Peacekeeper.
    CannotHit(ObjectId),
    /// The Tunnel performs an operation already (`factions/syndicate/tunnels.md > Construction and Upgrade
    /// Rules`: a Tunnel performs one operation at a time; `tunnel::Operation`).
    OperationUnderWay(ObjectId),
    /// The building Tunnel's tier is below the expansion's Tier Requirement, `tier`
    /// (`factions/syndicate/tunnel_menus.md > ExpandMenu`: the Tunnel's tier must reach its Tier Requirement).
    TierRequirement { kind: ObjectKind, tier: u8 },
    /// A Tunnel's Cancel while it performs no operation (`factions/syndicate/tunnel_menus.md > Tunnel
    /// ObjectInterfaceState`: X cancels an upgrade, construction or the current operation).
    NoOperation(ObjectId),
    /// The player owns no complete structure of this type, which what the command starts requires: a unit's
    /// Unit Prerequisite as it is queued, a building's TechPrerequisite as its construction starts
    /// (`core/tech_and_research.md > Tech Prerequisites`; `crate::tech`). The first one missing.
    Requires(ObjectKind),
    /// An Upgrade to a Tunnel at its table's last tier (`factions/syndicate/tunnel_menus.md > Tunnel
    /// ObjectInterfaceState`).
    TopTier(ObjectId),
    /// Something blocks the Tunnel's upgrade, by the truth: its area at the target tier would overlap another
    /// Tunnel's (any player's, as it reserves it), or reach a cell off the map or not Drillable
    /// (`factions/syndicate/tunnel_area_and_space.md > Tunnel Area Non-Overlap Rule`). It never says what: the upgrade
    /// check uses the truth, and its owner learns only that something blocks it.
    UpgradeBlocked(ObjectId),
    /// The target of an Enter is a building that holds units, under construction
    /// (`factions/cults/structures/README.md > Entering pool buildings`: it can't be entered, and a right-click on it
    /// Assists).
    UnderConstruction(ObjectId),
    /// The building takes none of the units an Enter names (`systems/controls/commands.md > Enter`: the Cults Armory
    /// and Cathedral take Recruits only; `HoldsDef::accepts`). Or the carrier (`crate::carry`): the Subterranean
    /// Transport carries infantry only.
    NotAccepted(ObjectId),
    /// None of the objects a holding command, or a Release, names holds units (or exists any
    /// more): `crate::holding`. Or none of those that do takes it: a Release at buildings none of which trains
    /// the units inside (`holding::trains`), a `HoldCommand::ReleaseOne` at buildings none of which is a tech building
    /// (`holding::staffed`).
    NoHolders,
    /// An Eject All to buildings none of which has a unit in its pool (`factions/cults/structures/armory.md >
    /// ObjectInterfaceState[Armory]`: available only while StoredRecruits is not empty). Or an Unload All to carriers
    /// none of which has a passenger aboard (`crate::carry`).
    NothingInside,
    /// The target of an Assist is no site of the player's that its builders build from outside
    /// (`factions/cults/economy.md > Assist Construction Command`; `factions/cults/economy.md > Cults Building
    /// Mechanics > Group construction rules`).
    NotASite(ObjectId),
    /// None of the buildings a TrainFrom or a Release names has enough free units of this kind inside: the unit's Unit
    /// Control cost of them, one for a Release (`Refusal::NoRecruit`; `factions/cults/structures/README.md > Choosing
    /// Recruits, Release and Eject All`: a kind's button is greyed if there are none).
    NoRecruit(RecruitKind),
    /// None of the units of a Repair can repair its target now (`Sim::can_repair`, `crate::hp_restoration::repair`): it is
    /// no damaged own object, complete, of a kind their types repair.
    CantRepair(ObjectId),
    /// A `DebugCommand::SetAugmentation` that gives Augmentations to a unit of a kind that can't have them
    /// (`factions/cults/augmentation.md > Eligibility`: Cults infantry only;
    /// `augmentation::is_augmentable`).
    NotAugmentable(ObjectId),
    /// None of the producers of an Augment takes the order (`ProductionDef::augment`: only an Altar does).
    CannotAugment(AugmentOrder),
    /// An Augment for units of this kind, which have an Augmentation the order applies
    /// (`factions/cults/augmentation.md > Altar > Augmentation Orders`: an order targets only a unit missing every
    /// Augmentation it applies; `AugmentOrder::fits`).
    AlreadyAugmented(RecruitKind),
    /// None of the structures of a Research offers the technology (`StructureDef::research`: only a Temple
    /// does).
    CannotResearch(Tech),
    /// The player has completed the technology (`core/tech_and_research.md > Research > Shared Rules` 4: a completed
    /// technology leaves every research menu).
    Researched(Tech),
    /// The technology is queued or in progress at a structure of the player's (`core/tech_and_research.md >
    /// Research > Shared Rules` 4): what the Temple's key shows as In progress.
    ResearchUnderWay(Tech),
    /// The player hasn't completed this technology, the previous level of the one a Research names
    /// (`core/tech_and_research.md > Tech Prerequisites > Research Prerequisites`: a next level is queued only once the
    /// previous level has completed).
    RequiresTech(Tech),
    /// The player owns no Tunnel of this tier or higher, which the technology a Research names requires
    /// (`TechDef::requires_tunnel_tier`; `factions/syndicate/overview.md > Research`).
    RequiresTunnelTier(u8),
    /// None of the units of a spell's order that cast it has the energy it needs to start
    /// (`defs::SpellDef::needs`, `energy::has`): Shroud needs at least 10 energy to start
    /// (`factions/cults/units/disciple.md > Placeholder stats > Shroud numbers`). The spells' one refusal for want of
    /// energy (`crate::energy`), and the casts': none of the casters of a `Command::Cast` that cast its ability
    /// has the energy it costs (`factions/cults/structures/shrine.md > Abilities`: spend Shrine energy), what greys
    /// the Shrine's Q and W.
    NotEnoughEnergy,
    /// A cast's point isn't in the issuing player's vision now, as the last tick left it
    /// (`factions/cults/structures/shrine.md > Abilities`: a cast needs the player's current vision of its area).
    OutOfSight,
    /// Every caster of a `Command::Cast` that casts its ability, and has the energy it costs, waits out its
    /// cooldown (`Object::cooldown`, `crate::cooldown`; `factions/gdo/structures/radar_station.md > Placeholder stats`:
    /// a cooldown of 60 seconds (960 frames), each Radar Station with its own): what greys the Radar
    /// Station's Q.
    CoolingDown,
    /// Every caster of a cast is suppressed (`crate::suppress`; `factions/cults/units/prayer_mobile.md > Abilities`,
    /// Suppress): none casts an ability until its status ends. Judged where each cast judges its cooldown and its
    /// energy, or its grenade: at the press, and for a queued step at its turn, which drops it.
    Suppressed,
    /// None of the units a Reverse names can back up (`systems/controls/commands.md > Reverse`: only for bases with
    /// CanReverse = true; `UnitDef::can_reverse`).
    CannotReverse,
    /// A Target Lock's target is the issuing player's own, or nobody's, as the player knows it
    /// (`factions/gdo/units/rocketman.md > Target Lock`).
    NotAnEnemy(ObjectId),
    /// A `DebugCommand::SetRules` whose rules differ from the game's in structure, here first
    /// (`Ruleset::structural_diff`): they need a new game.
    RulesStructural(RuleField),
    /// A `DebugCommand::SetRules` whose rules have a number that isn't finite, here first
    /// (`Ruleset::non_finite`).
    RulesNotFinite(RuleField),
    /// A `DebugCommand::SetRules` for which the process has no generation left
    /// (`ruleset::GENERATION_COUNT`): rules other than every generation installed, when all are taken.
    RulesFull,
    /// A `DebugCommand::SetRules` whose rules have a number the game isn't made for, here first
    /// (`Ruleset::check`): `why` says what it must be (must be positive,...).
    RulesInvalid { field: RuleField, why: &'static str },
    /// Every unit of a Buy that has a stock holds as many items as it can, with those it buys (`crate::stock`): the
    /// first one's item, its stock's (`StockDef::item`), so that each kind's is told apart.
    StockFull(ObjectKind),
    /// Every unit of a Buy that has a stock is buying one already (refused while a purchase
    /// runs).
    PurchaseUnderWay,
    /// Every unit of the command has its drone out (`crate::tether`; `factions/gdo/units/drone_operator.md`): a Buy
    /// (Build Drone starts only once the operator's drone has ended), a Launch (one drone at a time per operator), and
    /// an order that would move it (the operator can't move while it has a drone active).
    DroneOut,
    /// None of the units of a Launch has an item in its stock to launch (`crate::stock`).
    StockEmpty,
    /// The Airfield has no room (`crate::aircraft::room`): for the aircraft a Train would queue
    /// (`factions/gdo/structures/airfield.md > Aircraft Support`: an Airfield can't queue another aircraft if its
    /// assignments plus the aircraft already in its production queue would exceed 4), or for any of the aircraft a
    /// Rebase names that it doesn't hold yet (`systems/mechanics/aircraft_landing.md > Assigned base`: the Airfield
    /// must have room, its assignments plus its production queue fewer than 4).
    AirfieldFull,
    /// A Rebase's target isn't an Airfield of the player's in operation (`crate::aircraft::is_airfield`).
    NotAnAirfield(ObjectId),
    /// None of the aircraft of a Return to Base has a base (`systems/mechanics/aircraft_landing.md > Assigned
    /// base`: An unassigned aircraft has no base Return to Base is unavailable until it is reassigned).
    NoBase,
    /// None of the aircraft of a Return to Base, all of them rearming in their network, has an own Tunnel to land in
    /// (`crate::sim::Sim::network_base`; `systems/mechanics/aircraft_landing.md > Network base`).
    NoNetworkBase,
    /// None of the units of an Attack or an Attack Ground that would take it has ammo left (`crate::aircraft`;
    /// `factions/gdo/units/hornet.md > AttackAttributes`: 5 missiles, then a reload at its assigned
    /// Airfield).
    OutOfAmmo,
    /// None of the units of an order that would take them somewhere can move: their types can't
    /// (`crate::vehicle_deploy::immobile`: the deployed kind is immobile by its def;
    /// `factions/gdo/units/artillery_rig.md > Modes`).
    CannotMove,
    /// Every unit of a vehicle deploy deploys already (`crate::vehicle_deploy`;
    /// `factions/gdo/units/artillery_rig.md > Modes`: Undeploy only once deployment is complete, Deploy again only once
    /// undeploying is).
    Deploying,
    /// Every unit of a spell's order or of a Mirage whose type casts it is an illusion (`crate::mirage`;
    /// `factions/cults/units/disciple.md > Spells > Mirage`: **No spells**: illusions can't cast): what greys an
    /// illusion's R and F. Only its owner, who gives it orders, ever meets it.
    IllusionsCantCast,
    /// Every unit a toggle would switch on has an empty tank (`crate::patches`;
    /// `factions/syndicate/units/shadebringer.md > Charges and recharging`: an ability whose tank runs empty switches
    /// off and stays off until the tank has some charge again): what greys a Shadebringer's R once its Sludge's tank is
    /// empty.
    TankEmpty,
    /// The target of a Pick Up Supplies or of a Schedule Deliveries is no Supply Delivery Station, as the
    /// player knows it (`crate::supply_run`; `factions/gdo/units/supply_chopper.md > AwaitingTarget[PickUpSupplies]
    /// resolution`: Left-click SupplyDeliveryStation).
    NotAStation(ObjectId),
    /// The target of a Drop Off Supplies or an Attach to Tower is no Supply Tower of the player's in operation
    /// (`crate::supply_run::is_tower`; `factions/gdo/units/supply_chopper.md > AwaitingTarget[AttachToTower]
    /// resolution`).
    NotASupplyTower(ObjectId),
    /// The Supply Tower has a chopper attached that isn't among the units of the order
    /// (`factions/gdo/units/supply_chopper.md > AwaitingTarget[DropOffSupplies] resolution`; `factions/gdo/economy.md >
    /// SupplyTower > Landing and Attachment`).
    TowerTaken(ObjectId),
    /// None of the Supply Towers of a Schedule Deliveries has a chopper attached
    /// (`factions/gdo/economy.md > SupplyTower > ObjectInterfaceState[SupplyTower]`: available only with an attached
    /// chopper).
    NoChopperAttached,
    /// Every chopper of a Pick Up Supplies, a Drop Off Supplies or an Attach to Tower has units aboard
    /// (`factions/gdo/units/supply_chopper.md > Cargo`).
    CarriesUnits,
    /// Every carrier of a Load carries Supplies (`factions/gdo/units/supply_chopper.md > Cargo`).
    CarriesSupplies,
    /// Every unit of a Thrust that thrusts has spent all its charges (`crate::thrust`;
    /// `factions/syndicate/units/prism.md > Movement`): what greys a Prism's R.
    NoCharges,
    /// Every unit of a Thrust with a charge left has a Thrust given or queued for each (`crate::thrust::unclaimed`;
    /// `factions/syndicate/units/prism.md > Placeholder stats`): what
    /// greys a Prism's R then.
    ChargesClaimed,
    /// Every unit of a Thrust that may take it stands on its point, which gives it no direction
    /// (`crate::thrust::stands_on`; `factions/syndicate/units/prism.md > Placeholder stats`).
    ThrustAtSelf,
    /// Every unit of an Enter on the Tunnel is of a type that never goes back into the Tunnel Network
    /// (`crate::network::one_way`; `factions/syndicate/units/prism.md > One way only`).
    OneWay(ObjectId),
    /// The target of a Relay is not reachable from every unit of it (`crate::relay`;
    /// `factions/syndicate/units/laser_battery.md > Relay (ability, deployed only)`): it is no Prism of the player, or a unit has no Prism within its reach from which a chain of Prisms
    /// leads there.
    RelayUnreachable(ObjectId),
    /// Every unit of an order relays, locked in (`crate::relay::locked_in`;
    /// `factions/syndicate/units/laser_battery.md > Relay (ability, deployed only)`): it takes
    /// only a Stop or another Relay.
    Relaying,
    /// Every unit of an Amplify relays to a Prism with no active target (`crate::relay`;
    /// `factions/syndicate/units/laser_battery.md > Relay (ability, deployed only)`: Amplify needs a target Prism with
    /// an active target).
    NoRelayTarget,
    /// None of the buildings has an upgrade in place in its def (`crate::stage_upgrade`).
    NoUpgrade,
    /// The building upgrades in place already (`crate::stage_upgrade`): it takes no other upgrade, and no production
    /// command but Set Rally (`factions/colonists/structures/README.md > Portal Upgrade Line > Upgrading a portal`).
    Upgrading(ObjectId),
    /// The building has something in its build queue, which an upgrade in place needs empty
    /// (`factions/colonists/structures/README.md > Portal Upgrade Line > Upgrading a portal`).
    QueueNotEmpty(ObjectId),
    /// The building isn't finished: a site, or a building still warping in (`Object::is_operational`).
    NotFinished(ObjectId),
    /// None of the buildings upgrades in place (`crate::stage_upgrade`): there is nothing to cancel.
    NotUpgrading,
    /// The target isn't one the targeted unit cast takes (`sim/cast_on.rs`; `systems/mechanics/energy_and_effects.md >
    /// Cast archetypes > Targeted unit cast`): not a unit on the map, a building, another player's unit for a cast on
    /// own units only, or an enemy its caster's owner doesn't see.
    InvalidCastTarget,
    /// The units that would take the order, the ability or the cast are in stasis (`crate::stasis`): none acts until
    /// its stasis ends.
    InStasis,
    /// The target is in stasis (`crate::stasis`), which nothing affects or moves: a targeted unit cast on it (a
    /// Stasis, a Transport, an Overcharge) or a carrier's Load of it.
    TargetInStasis,
    /// The target is in a Transport's delay (`crate::transport`), which no Stasis takes.
    TargetBeingTransported,
    /// The target is disabled already (`crate::disable`): a second Disable doesn't stack.
    TargetDisabled,
    /// The units that would take the ability are disabled (`crate::disable`): none acts until its Disable ends.
    Disabled,
    /// The targeted unit cast may not be Shift-queued (`defs::OnUnitDef::queueable`).
    NotQueueable,
    /// The caster's anchor is still in flight (`crate::anchor`): it has one at a time.
    AnchorInFlight,
    /// The caster has no anchor in flight to teleport to (`crate::anchor`).
    NoAnchor,
    /// The units that would throw a Sonic Grenade have thrown theirs (`crate::grenades`).
    NoSonicGrenade,
    /// The units that would throw an EMP Grenade have thrown theirs (`crate::grenades`).
    NoEmpGrenade,
    /// The units that would cast a cast only castable while flying (`defs::OnSelfDef::flying_only`) are descending
    /// into an air entry door or rising out of an air exit door (`crate::network`;
    /// `factions/syndicate/units/specter.md > Refract (ability)`).
    AtAirDoor,
    /// The player's Flux doesn't cover a price (`Price::flux`; `factions/colonists/overview.md > Flux`), as
    /// [`Reject::InsufficientSupplies`] for Supplies.
    InsufficientFlux,
    /// The player's Alloys don't cover the price (`Price::alloys`).
    InsufficientAlloys,
    /// The player's Essence doesn't cover the price (`Price::essence`; `factions/colonists/overview.md > Essence`).
    InsufficientEssence,
    /// A fight's sides build only what the Arena lets them place (`core/arena.md > Setup`, In-fight purchases are
    /// free; `Sim::check_buildable`): this kind isn't one of them.
    NotInArena(ObjectKind),
}

impl Reject {
    /// The refusal of a purchase whose price leaves `shortfall` (`Price::shortfall`): the first bank it lacks, in the
    /// order Space Crystals, Supplies, Flux, Alloys, Essence ([`Reject::InsufficientCrystals`] to
    /// [`Reject::InsufficientEssence`]); `None` for no shortfall.
    pub fn insufficient(shortfall: Price) -> Option<Reject> {
        [
            (shortfall.crystals, Reject::InsufficientCrystals),
            (shortfall.supplies, Reject::InsufficientSupplies),
            (shortfall.flux, Reject::InsufficientFlux),
            (shortfall.alloys, Reject::InsufficientAlloys),
            (shortfall.essence, Reject::InsufficientEssence),
        ]
        .into_iter()
        .find_map(|(short, reject)| (short > 0).then_some(reject))
    }
}

impl fmt::Display for Reject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Reject::UnknownPlayer(p) => write!(f, "player {} is not in the game", p.0),
            Reject::GameOver => write!(f, "the game is over"),
            Reject::Defeated(p) => write!(f, "player {} is defeated", p.0),
            Reject::DebugDisabled => write!(f, "debug commands are off"),
            Reject::UnknownObject(id) => write!(f, "object {} doesn't exist", id.0),
            Reject::NotOwned(id) => write!(f, "object {} belongs to someone else", id.0),
            Reject::Spawn(problem) => write!(f, "can't spawn: {problem}"),
            Reject::OutOfIds => write!(f, "every object id is used up"),
            Reject::TileObject(id) => write!(f, "object {} is tile-based and can't move", id.0),
            Reject::OffMap => write!(f, "the position is off the map"),
            Reject::NoUnits => write!(f, "none of the ordered units exists"),
            Reject::TooManyUnits => write!(f, "an order may name at most {MAX_ORDER_UNITS} units"),
            Reject::NotAttackable(id) => write!(f, "object {} can't be attacked", id.0),
            Reject::NotVisible(id) => write!(f, "object {} is out of sight", id.0),
            Reject::LacksAbility => write!(f, "none of the units has the ability"),
            Reject::CannotAttack => write!(f, "none of the units can attack: shields up, or no weapon"),
            Reject::Blocked => write!(f, "the unit doesn't fit there: blocked ground"),
            Reject::Occupied(id) => write!(f, "unit {} is in the way", id.0),
            Reject::Overlaps(id) => write!(f, "the footprint overlaps object {}", id.0),
            Reject::NoProducers => write!(f, "none of the objects produces units"),
            Reject::CannotProduce(kind) => write!(f, "none of the producers trains a {}", kind.def().name),
            Reject::QueueFull => write!(f, "the build queue is full"),
            Reject::InsufficientCrystals => write!(f, "not enough Space Crystals"),
            Reject::InsufficientSupplies => write!(f, "not enough Supplies"),
            Reject::NothingQueued => write!(f, "nothing is queued"),
            Reject::NoConstructor => write!(f, "none of the objects is a constructor of the player's"),
            Reject::SeveralConstructors => write!(f, "a building is placed by one constructor"),
            Reject::CannotConstruct(kind) => write!(f, "the constructor doesn't construct a {}", kind.def().name),
            Reject::ConstructorBusy(id) => write!(f, "constructor {} is busy", id.0),
            Reject::NotConstructing => write!(f, "nothing is under construction"),
            Reject::NothingReady => write!(f, "no building is ready to place"),
            Reject::NoWorkers => write!(f, "none of the units is a worker"),
            Reject::NotGatherable(id) => write!(f, "object {} can't be gathered", id.0),
            Reject::NotDropOff(id) => write!(f, "object {} is no drop-off of the player's", id.0),
            Reject::Unplaceable(problem) => write!(f, "the building can't go there: {problem}"),
            Reject::NotTransforming => write!(f, "nothing is transforming"),
            Reject::NothingToDeliver => write!(f, "none of the workers carries anything"),
            Reject::NoSuchTier { id, tier } => write!(f, "object {} has no tier {tier}", id.0),
            Reject::NotATunnel(id) => write!(f, "object {} is no Tunnel in operation", id.0),
            Reject::NotDocked(id) => write!(f, "carrier {} isn't docked", id.0),
            Reject::NoTransit { tunnel, kind: None } => {
                write!(f, "Tunnel {}'s tier lets none of the units in", tunnel.0)
            }
            Reject::NoTransit {
                tunnel,
                kind: Some(kind),
            } => write!(f, "Tunnel {}'s tier lets no {} out", tunnel.0, kind.def().name),
            Reject::NotInNetwork(kind) => write!(f, "no {} in the Tunnel Network is free to leave", kind.def().name),
            Reject::InTransit(kind) => write!(f, "the {} only just entered the Tunnel Network", kind.def().name),
            Reject::CannotTargetGround => write!(f, "none of the units can attack the ground"),
            Reject::CannotHit(id) => write!(f, "none of the units' weapons can hit object {}", id.0),
            Reject::OperationUnderWay(id) => write!(f, "Tunnel {} performs an operation already", id.0),
            Reject::TierRequirement { kind, tier } => write!(f, "a {} needs a Tier {tier} Tunnel", kind.def().name),
            Reject::NoOperation(id) => write!(f, "Tunnel {} performs no operation", id.0),
            Reject::Requires(kind) => write!(f, "it requires a complete {} of the player's", kind.def().name),
            Reject::TopTier(id) => write!(f, "Tunnel {} is at its top tier", id.0),
            Reject::UpgradeBlocked(id) => write!(f, "something blocks Tunnel {}'s upgrade", id.0),
            Reject::UnderConstruction(id) => write!(f, "building {} is under construction", id.0),
            Reject::NotAccepted(id) => write!(f, "building {} takes none of the units in", id.0),
            Reject::NoHolders => write!(f, "none of the objects holds units"),
            Reject::NothingInside => write!(f, "nothing is inside"),
            Reject::NotASite(id) => write!(f, "object {} is no building of the player's under construction", id.0),
            Reject::NoRecruit(kind) => write!(f, "no {} Recruit is free inside", kind.name()),
            Reject::CantRepair(id) => write!(f, "none of the units can repair object {} now", id.0),
            Reject::NotAugmentable(id) => write!(f, "object {} can't be augmented", id.0),
            Reject::CannotAugment(order) => write!(f, "none of the producers applies {}", order.name()),
            Reject::AlreadyAugmented(kind) => write!(f, "a {} unit has an Augmentation the order applies", kind.name()),
            Reject::CannotResearch(tech) => write!(f, "none of the structures researches {}", tech.def().name),
            Reject::Researched(tech) => write!(f, "{} is researched already", tech.def().name),
            Reject::ResearchUnderWay(tech) => write!(f, "{} is being researched already", tech.def().name),
            Reject::RequiresTech(tech) => write!(f, "it requires {}", tech.def().name),
            Reject::RequiresTunnelTier(tier) => write!(f, "it requires a Tier {tier} Tunnel"),
            Reject::NotEnoughEnergy => write!(f, "none of the units has the energy the spell needs"),
            Reject::OutOfSight => write!(f, "the point is out of sight"),
            Reject::CoolingDown => write!(f, "every caster waits out its cooldown"),
            Reject::Suppressed => write!(f, "every caster is suppressed"),
            Reject::CannotReverse => write!(f, "none of the units can reverse"),
            Reject::NotAnEnemy(id) => write!(f, "object {} isn't an enemy's", id.0),
            Reject::RulesStructural(change) => write!(f, "the rules change {change}, which needs a new game"),
            Reject::RulesNotFinite(field) => write!(f, "{field} isn't a finite number in the rules"),
            Reject::RulesFull => write!(f, "no generation of rules is left; restart the game"),
            Reject::RulesInvalid { field, why } => write!(f, "{field} {why}"),
            Reject::StockFull(item) => write!(f, "the stock of {item:?} is full"),
            Reject::PurchaseUnderWay => write!(f, "a purchase is under way"),
            Reject::DroneOut => write!(f, "its drone is out"),
            Reject::StockEmpty => write!(f, "there is nothing in stock to launch"),
            Reject::AirfieldFull => write!(f, "the Airfield is full"),
            Reject::NotAnAirfield(id) => write!(f, "object {} is no Airfield of the player's in operation", id.0),
            Reject::NoBase => write!(f, "none of the aircraft has an Airfield"),
            Reject::NoNetworkBase => write!(f, "none of the aircraft has a Tunnel to land in"),
            Reject::OutOfAmmo => write!(f, "none of the units has ammo left"),
            Reject::CannotMove => write!(f, "none of the units can move"),
            Reject::Deploying => write!(f, "every unit deploys already"),
            Reject::IllusionsCantCast => write!(f, "illusions can't cast"),
            Reject::TankEmpty => write!(f, "every tank is empty"),
            Reject::NotAStation(id) => write!(f, "object {} is no Supply Delivery Station", id.0),
            Reject::NotASupplyTower(id) => write!(f, "object {} is no Supply Tower of the player's in operation", id.0),
            Reject::TowerTaken(id) => write!(f, "Supply Tower {} has another chopper attached", id.0),
            Reject::NoChopperAttached => write!(f, "none of the Supply Towers has a chopper attached"),
            Reject::CarriesUnits => write!(f, "the chopper carries units"),
            Reject::CarriesSupplies => write!(f, "the chopper carries Supplies"),
            Reject::NoCharges => write!(f, "every charge is spent"),
            Reject::ChargesClaimed => write!(f, "a thrust is given for every charge left"),
            Reject::ThrustAtSelf => write!(f, "every unit stands on the point, which gives a thrust no direction"),
            Reject::RelayUnreachable(prism) => {
                write!(
                    f,
                    "Prism {} cannot be reached through the Prisms from every unit",
                    prism.0
                )
            }
            Reject::Relaying => write!(f, "every unit is relaying: only Stop or another Relay"),
            Reject::NoRelayTarget => write!(f, "the Prism relayed to has no target"),
            Reject::NoUpgrade => write!(f, "none of the buildings has an upgrade"),
            Reject::Upgrading(id) => write!(f, "building {} is upgrading", id.0),
            Reject::QueueNotEmpty(id) => write!(f, "building {} has units queued", id.0),
            Reject::NotFinished(id) => write!(f, "building {} isn't finished", id.0),
            Reject::NotUpgrading => write!(f, "none of the buildings is upgrading"),
            Reject::InvalidCastTarget => write!(f, "the cast doesn't take that target"),
            Reject::InStasis => write!(f, "the units are in stasis"),
            Reject::TargetInStasis => write!(f, "the target is in stasis"),
            Reject::TargetBeingTransported => write!(f, "the target is being transported"),
            Reject::TargetDisabled => write!(f, "the target is disabled already"),
            Reject::Disabled => write!(f, "the units are disabled"),
            Reject::NotQueueable => write!(f, "the cast can't be queued"),
            Reject::AnchorInFlight => write!(f, "the anchor is still in flight"),
            Reject::NoAnchor => write!(f, "no anchor is in flight"),
            Reject::NoSonicGrenade => write!(f, "no sonic grenade"),
            Reject::NoEmpGrenade => write!(f, "no EMP grenade"),
            Reject::AtAirDoor => write!(f, "the units are at an air door"),
            Reject::InsufficientFlux => write!(f, "not enough Flux"),
            Reject::InsufficientAlloys => write!(f, "not enough Alloys"),
            Reject::InsufficientEssence => write!(f, "not enough Essence"),
            Reject::NotInArena(kind) => write!(f, "a {} can't be built in a fight", kind.def().name),
            Reject::OneWay(tunnel) => {
                write!(
                    f,
                    "none of the units can get back into the Tunnel Network (Tunnel {})",
                    tunnel.0
                )
            }
        }
    }
}
