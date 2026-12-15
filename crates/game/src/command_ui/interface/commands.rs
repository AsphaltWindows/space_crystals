//! The command panel's commands (`systems/controls/interface.md > CommandPanel`), for units, producing structures and
//! constructors alike: [`PanelCommand`]; what pressing each one gives the sim (`sim.rs`), and how it flows: whether it
//! awaits a target, goes to one instance, and is queued by Shift (`flow.rs`); its labels and names (`names.rs`).

mod flow;
mod names;
mod sim;
mod table;

use sc_sim::defs::{OnSelfEffect, OnUnitEffect, PatchKind};
use sc_sim::{AreaAbility, AugmentOrder, ObjectKind, RecruitKind, Tech};

use super::{BuildMenu, Planned};

/// A command of the command panel: the unit commands of `systems/controls/commands.md`, as `>
/// BasicCombatUnitInterfaceState` lists them, those of the producing structures (`factions/gdo/structures/barracks.md >
/// ObjectInterfaceState[Barracks]`, `> Standard Slot Assignments`), and those of the constructors
/// (`factions/gdo/structures/deployment_center.md > ObjectInterfaceState[DeploymentCenter]`, `factions/gdo/economy.md >
/// ExtractionFacility > ObjectInterfaceState[ExtractionFacility]`), and the Colonists' Beacon, Drone, Egress Node and
/// transforming objects (`factions/colonists/economy.md > Beacon > Beacon ObjectInterfaceState`,
/// `factions/colonists/units/drone.md > Drone ObjectInterfaceState`, `factions/colonists/economy.md > Egress Node >
/// Egress Node ObjectInterfaceState`, `factions/colonists/economy.md > Beacon Deployment > While transforming: only
/// Cancel`), and the Syndicate's Tunnel (`factions/syndicate/tunnel_menus.md > Tunnel ObjectInterfaceState`) and Agent
/// (`factions/syndicate/units/agent.md > Agent ObjectInterfaceState`), and the Cults' pool buildings' and Altar's
/// (`factions/cults/augmentation.md > Altar > ObjectInterfaceState[Altar]`), and Temple's
/// (`factions/cults/structures/temple.md > Placeholder stats`), and the Disciple's spell
/// (`factions/cults/units/disciple.md > Placeholder stats`), and the Shrine's casts
/// (`factions/cults/structures/shrine.md > Placeholder stats`), and the Rocketman's Target Lock
/// (`factions/gdo/units/rocketman.md > Placeholder stats`), and the Drone Operator's Launch Drone and Build Drone
/// (`factions/gdo/units/drone_operator.md > Placeholder stats`), and the Hornet's Return to Base
/// (`factions/gdo/units/hornet.md > AttackAttributes`), and the Shadebringer's toggles
/// (`factions/syndicate/units/shadebringer.md > Placeholder stats`), the Subterranean Transport's Unload All
/// (`factions/syndicate/units/subterranean_transport.md > Placeholder stats`), and the Supply Chopper's supply run and
/// the Supply Tower's Schedule Deliveries (`factions/gdo/units/supply_chopper.md >
/// ObjectInterfaceState[SupplyChopper]`, `factions/gdo/economy.md > SupplyTower > ObjectInterfaceState[SupplyTower]`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PanelCommand {
    Move,
    Reverse,
    /// `factions/syndicate/units/prism.md > Panel`: the Prism's R, targeted (a left-click on a point) and queueable
    /// (`sc_sim::OrderKind::Thrust`, `sc_sim::thrust`). Greyed while every charge left is spent or claimed by a
    /// thrust given (`sc_sim::Reject::NoCharges`, `sc_sim::Reject::ChargesClaimed`).
    Thrust,
    /// A deployed Laser Battery's Relay (`factions/syndicate/units/laser_battery.md > Relay (ability, deployed only)`):
    /// awaits the target Prism, one the Batteries can reach (`sc_sim::Sim::relay_targets`), and gives
    /// `OrderKind::Relay`.
    Relay,
    /// Stop Relaying, shown while a Battery of the ActiveGroup relays (`sc_sim::relay::locked_in`): a Stop, which ends
    /// the relay.
    StopRelaying,
    HoldPosition,
    Attack,
    Patrol,
    AttackGround,
    Stop,
    /// `factions/gdo/units/peacekeeper.md > Riot Shield > Two unit types`: each Peacekeeper becomes a Peacekeeper
    /// (Shielded), its shield going up from where it is, at once (`sc_sim::Ability::RiotShield`; one Firing or in
    /// Cooldown once its shot is over).
    RaiseShield,
    /// The same's: each Peacekeeper (Shielded) becomes a Peacekeeper, its shield going down from where it is, at once.
    LowerShield,
    /// `factions/colonists/units/legionnaire_sabre.md > ObjectInterfaceState`, and the Rifle Legionnaire's R: Convert
    /// to Sabre Legionnaire: each form's own command, named for the form it converts to, so that in a selection of both
    /// it goes to the ActiveGroup alone (`factions/colonists/units/weapon_conversion.md > Convert Command`), as Raise
    /// and Lower Shield do. At once (`sc_sim::Ability::Convert`): it flips each unit's target form, and so its type, at
    /// the press (`factions/colonists/units/weapon_conversion.md > A toggle sets a target form`).
    Convert(ObjectKind),
    /// `factions/gdo/structures/barracks.md > ObjectInterfaceState[Barracks]`: pays for a unit of this kind and adds it
    /// to the BuildQueue, at once (`sc_sim::ProductionCommand::Train`).
    Train(ObjectKind),
    /// `> Standard Slot Assignments > X`, X: Cancel Production: takes the last unit queued off the BuildQueue and
    /// refunds it, at once.
    CancelProduction,
    /// `> Standard Slot Assignments > C`, C: Set Rally Point: awaits the rally point's target (`>
    /// AwaitingTarget[SetRallyPoint]`).
    SetRallyPoint,
    /// `factions/gdo/structures/deployment_center.md > ObjectInterfaceState[DeploymentCenter] > DefaultState`: Q: Basic
    /// Construction and W: Advanced Construction open that build menu (a StateOnlyTransition).
    BuildMenu(BuildMenu),
    /// A build menu's entry of an idle constructor (`factions/gdo/structures/deployment_center.md > BuildMenu[Basic]`),
    /// or the Extraction Facility's Q: Build Extraction Plate: pays for the building and starts constructing it, at
    /// once (`sc_sim::ConstructionCommand::Construct`).
    Construct(ObjectKind),
    /// X: Cancel Construction: refunds the full cost and clears CurrentConstruction, at once.
    CancelConstruction,
    /// X: Cancel Ready Building (the Extraction Facility's X: Cancel Ready Plate), at once.
    CancelReady,
    /// The ready building's own slot, Select completed building, the Extraction Facility's Q: Place Plate: enters
    /// AwaitingPlacement for it (a StateOnlyTransition), where a click places it. The Extraction Facility's shows while
    /// its plate is constructed too, greyed, with the construction's progress (`factions/gdo/economy.md >
    /// ExtractionFacility > ObjectInterfaceState[ExtractionFacility]`).
    PlaceReady(ObjectKind),
    /// The Deployment Center's DefaultState E: Place (`factions/gdo/structures/deployment_center.md >
    /// ObjectInterfaceState[DeploymentCenter] > DefaultState commands`): the building it constructs or holds ready, by
    /// its icon, greyed with the construction's progress while it is constructed, and once it is ready entering
    /// AwaitingPlacement for it, as the build menu's slot does, from which Escape returns to
    /// DefaultState (`super::Placing::shortcut`). Hidden while the Deployment Center is idle.
    Place(ObjectKind),
    /// A Beacon's Warp In menu entry for a building of its Constructs List (`factions/colonists/economy.md > Beacon >
    /// Beacon ObjectInterfaceState`; `factions/colonists/economy.md > Warp In >
    /// Warp In Command`): enters AwaitingPlacement of the building on the Beacon (a StateOnlyTransition), where a click
    /// warps it in (`sc_sim::ConstructionCommand::WarpIn`).
    WarpIn(ObjectKind),
    /// A Warp In menu's building, or a portal's unit, that isn't in the game yet: it holds its slot and does nothing.
    Planned(Planned),
    /// `factions/colonists/units/drone.md > Drone ObjectInterfaceState > W: Deploy`, where a click sends one Drone of
    /// the group to deploy there.
    Deploy,
    /// `factions/colonists/economy.md > Beacon Deployment > While transforming: only Cancel`: "X" Cancel Deployment and
    /// Cancel Warp In, the one command of an object that transforms, at once
    /// (`sc_sim::ConstructionCommand::CancelTransform`; `factions/colonists/economy.md > Beacon Deployment > Cancel
    /// Deployment`, `factions/colonists/economy.md > Warp In > Cancel Warp In`).
    CancelTransform,
    /// `factions/colonists/units/drone.md > Drone ObjectInterfaceState > S: Set Drop-off Location`: awaits its target,
    /// where a left-click on the player's own Egress Node (or refinery, none in the game yet) sets it as the selected
    /// Drones' AssignedDropOff and returns to DefaultState (`sc_sim::Ability::SetDropOff`): every selected Drone's
    /// (`factions/colonists/units/drone.md > Right-Click Resolution`). It doesn't interrupt mining or movement: their
    /// orders go on.
    SetDropOff,
    /// `factions/colonists/economy.md > Egress Node > Egress Node ObjectInterfaceState > F: Select Returning Drones`
    /// (`sc_sim::Sim::returning_drones`). It shows only if at least one such Drone exists (`super::Conditions::shows`).
    SelectReturningDrones,
    /// `factions/syndicate/tunnel_menus.md > Tunnel ObjectInterfaceState`, which enters EjectMenu
    /// (`super::InterfaceState::EjectMenu`): the unit types of the player's Tunnel Network, to eject from this Tunnel.
    EjectMenu,
    /// An EjectMenu tile (`factions/syndicate/tunnel_menus.md > EjectMenu`), at once (`sc_sim::TunnelCommand::Eject`):
    /// of the type, the one inside the network longest, which the click reserves. The menu stays open for the next
    /// click: a reading, as the design names no state after the click and goes back on Z, like the Cults' AugmentMenu,
    /// which stays in the menu so further clicks queue more (`factions/cults/augmentation.md`).
    Eject(ObjectKind),
    /// A worker's build of a structure on its site (`factions/syndicate/units/agent.md > Agent ObjectInterfaceState >
    /// DefaultState commands`): the click that confirms the placement dispatches the Agent with a
    /// Build order (`sc_sim::OrderKind::Build`) to the one Agent of the ActiveGroup, paid as it is given.
    Build(ObjectKind),
    /// `factions/syndicate/units/agent.md > Agent ObjectInterfaceState > DefaultState commands`, in S: awaits its
    /// drop-off, where a left-click gives the recipients a Drop Off order (`sc_sim::OrderKind::DropOff`; the gate
    /// leaves out those that carry nothing). Always visible, greyed out when the Agent carries nothing
    /// (`super::Conditions::unavailable`).
    DropOff,
    /// `factions/syndicate/tunnel_menus.md > Tunnel ObjectInterfaceState`, which enters ExpandMenu
    /// (`super::InterfaceState::ExpandMenu`): the expansions this Tunnel builds.
    ExpandMenu,
    /// An ExpandMenu entry (`factions/syndicate/tunnel_menus.md > ExpandMenu`), a StateOnlyTransition to its placement
    /// in this Tunnel's Tunnel Area, where a click builds it (`sc_sim::TunnelCommand::Expand`).
    Expand(ObjectKind),
    /// The Tunnel's X, Cancel (the upgrade, construction or current operation): `> Expansions under construction`, at
    /// once (`sc_sim::TunnelCommand::Cancel`). Not an eject queue, which isn't an operation
    /// (`factions/syndicate/tunnel_menus.md > EjectMenu`).
    CancelOperation,
    /// The Tunnel's Q (`factions/syndicate/tunnel_menus.md > Tunnel ObjectInterfaceState`), at once
    /// (`sc_sim::TunnelCommand::Upgrade`), greyed with the gate's reason (`sc_sim::Sim::can_upgrade`) and priced in its
    /// hint (`sc_sim::Sim::upgrade_price`).
    UpgradeTunnel,
    /// A building's V, its upgrade in place to the stage of the type named (`sc_sim::UpgradeCommand::Start`;
    /// `factions/colonists/structures/README.md > Portal Upgrade Line > Upgrading a portal`), at once, greyed with the
    /// gate's reason and priced in its hint.
    Upgrade(ObjectKind),
    /// The X of a building under upgrade, which takes the place of its Cancel Production (`sc_sim::UpgradeCommand::Cancel`).
    CancelUpgrade,
    /// A pool building's DefaultState Q Plain, W Constitution, E Metabolism and R Both
    /// (`factions/cults/structures/README.md > Choosing Recruits, Release and Eject All`): a StateOnlyTransition to
    /// `super::InterfaceState::KindMenu`. Each kind's button shows the unit with the count inside and is greyed if
    /// there are none (`super::PanelSlot::count`, `super::Conditions::pool_count`).
    KindMenu(RecruitKind),
    /// A KindMenu\[kind\]'s production option (`factions/cults/structures/armory.md > ObjectInterfaceState[Armory]`),
    /// of the Recruits of the kind, at once (`sc_sim::ProductionCommand::TrainFrom`); the menu stays open.
    TrainFrom(ObjectKind, RecruitKind),
    /// A KindMenu\[kind\]'s "**A: Release**": a free entry that lets one Recruit of the kind out unchanged once it
    /// completes, at once (`sc_sim::ProductionCommand::Release`); the menu stays open, as for a training.
    Release(RecruitKind),
    /// `factions/cults/structures/armory.md > ObjectInterfaceState[Armory]`, at once (`sc_sim::HoldCommand::EjectAll`):
    /// every unit inside that no order reserves.
    EjectAll,
    /// `factions/cults/units/recruit.md > Recruit ObjectInterfaceState > DefaultState commands`: awaits its site, where
    /// a left-click on an own site that the recipients build from outside gives them an Assist order
    /// (`sc_sim::OrderKind::Assist`, `factions/cults/economy.md > Assist Construction Command`): every selected
    /// Recruit.
    Assist,
    /// `factions/cults/units/recruit.md > Recruit ObjectInterfaceState > DefaultState commands`, and the Agent's D
    /// (`factions/syndicate/units/agent.md > Agent ObjectInterfaceState`): awaits its target, where a left-click on a
    /// damaged own object that a recipient repairs gives them a Repair order (`sc_sim::OrderKind::Repair`,
    /// `sc_sim::hp_restoration::repair`), every selected Recruit as for an Assist. On a building that the selection may enter, the
    /// panel's Repair is the way to repair it, the right-click entering it (`factions/cults/units/recruit.md >
    /// Right-Click Resolution`).
    Repair,
    /// An Altar's unit type tile (`factions/cults/augmentation.md > Altar > ObjectInterfaceState[Altar]`): a
    /// StateOnlyTransition to `super::InterfaceState::AugmentMenu` (`super::PanelSlot::count`,
    /// `super::Conditions::stored_count`).
    AugmentMenu(ObjectKind),
    /// An AugmentMenu\[UnitType\]'s AugmentationState tile (`factions/cults/augmentation.md > Altar >
    /// ObjectInterfaceState[Altar] > AugmentMenu[UnitType]`); a StateOnlyTransition to
    /// `super::InterfaceState::AugmentStateMenu`.
    AugmentState(ObjectKind, RecruitKind),
    /// An AugmentMenu\[UnitType, State\]'s order (`factions/cults/augmentation.md > Altar >
    /// ObjectInterfaceState[Altar] > AugmentMenu[UnitType, State]`), for a unit of the type and the state, at once
    /// (`sc_sim::ProductionCommand::Augment`).
    Augment(ObjectKind, RecruitKind, AugmentOrder),
    /// An AugmentMenu\[UnitType, State\]'s A: Release, of a unit of the type and the state, at once
    /// (`sc_sim::ProductionCommand::ReleaseOf`); the menu stays open, as for an order.
    ReleaseOf(ObjectKind, RecruitKind),
    /// A Temple's (`factions/cults/structures/temple.md > Placeholder stats`): pays for the technology and adds it to
    /// the research queue, at once (`sc_sim::ProductionCommand::Research`; `core/tech_and_research.md > Research >
    /// Shared Rules` 2). Its slot holds its line's Level 1, which the panel shows as the line's next level
    /// (`super::Conditions::key`).
    Research(Tech),
    /// A Temple's (`factions/cults/structures/README.md > Choosing Recruits, Release and Eject All`), at once
    /// (`sc_sim::HoldCommand::ReleaseOne`): the one of the kind that went in first. Its button shows the count inside,
    /// greyed if there are none (`super::PanelSlot::count`,
    /// `super::Conditions::pool_count`).
    ReleaseOne(RecruitKind),
    /// The Disciple's R (`factions/cults/units/disciple.md > Placeholder stats`): a Shroud order, at once, where the
    /// Disciple stands (`sc_sim::OrderKind::Shroud`), to the one Disciple of the ActiveGroup. Greyed while the gate
    /// would refuse it, below 10 energy (`sc_sim::Reject::NotEnoughEnergy`).
    Shroud,
    /// The Shrine's Q and W (`factions/cults/structures/shrine.md > Placeholder stats`): awaits its point, where a
    /// left-click on a point the player sees now casts the ability there (`sc_sim::Command::Cast`), from the one Shrine
    /// of the ActiveGroup. Greyed while the gate would refuse it wherever it is cast, below its cost in energy
    /// (`sc_sim::Sim::can_cast`: `sc_sim::Reject::NotEnoughEnergy`); a click on a point out of vision is an invalid
    /// target (`crate::command_ui::resolution::target_resolution`).
    Cast(AreaAbility),
    /// A unit's targeted cast on another unit (`sc_sim::defs::SpellDef::OnUnit`), the Transporter's Transport in F
    /// (`factions/colonists/units/transporter.md > Transport`), the Psion's Disable in R
    /// (`factions/colonists/units/psion.md > Placeholder stats`): awaits the target unit. Shift queues it if its def
    /// lets it be queued (`sc_sim::defs::OnUnitDef::queueable`), and casts at once otherwise. Greyed while no recipient
    /// could cast it: without the energy for it (`sc_sim::Reject::NotEnoughEnergy`), unable to act
    /// (`sc_sim::acts::can_act`), or cooling down (`sc_sim::Reject::CoolingDown`).
    CastOn(OnUnitEffect),
    /// The Psion's F (`factions/colonists/units/psion.md > Placeholder stats`; `sc_sim::anchor`): awaits a point, where
    /// a left-click launches its anchor toward it (`sc_sim::Ability::PhaseAnchor`), at once, by the one Psion of the
    /// ActiveGroup, the Psion being Ungroupable; Shift changes nothing. While its anchor flies, its F is
    /// [`PanelCommand::PhaseShift`] instead (`super::Conditions::key`). Greyed while the gate would refuse it.
    PhaseAnchor,
    /// The Psion's F while its anchor flies: the teleport to it (`sc_sim::Ability::PhaseShift`), at once, by the one
    /// Psion of the ActiveGroup. Greyed while the gate would refuse it.
    PhaseShift,
    /// A unit's cast on itself (`sc_sim::defs::SpellDef::OnSelf`), in D: at once (`sc_sim::Ability::CastSelf`); Shift
    /// changes nothing. The Psion's Preservation (`factions/colonists/units/psion.md > Placeholder stats`) goes to the
    /// one unit of the ActiveGroup; the Shadebringer's and the Phantom's Refract (`systems/mechanics/refract.md >
    /// Rules`) to every selected unit that has it while all of them have it, else to the ActiveGroup's. Greyed while
    /// the gate would refuse it.
    CastSelf(OnSelfEffect),
    /// The Rocketman's R (`factions/gdo/units/rocketman.md > Placeholder stats`): awaits its target, where a left-click
    /// on an enemy unit or structure that the player sees now gives a Target Lock order on it
    /// (`sc_sim::OrderKind::TargetLock`, `crate::command_ui::resolution::target_order`) to every selected Rocketman,
    /// the Rocketman being Groupable. Shift queues it, as any unit order.
    TargetLock,
    /// The Seeker's and the Sparrow's F (`factions/cults/units/seeker.md > Last Resort (ability)`,
    /// `factions/cults/units/sparrow.md > Last Resort (ability)`): awaits its target, where a left-click on an object
    /// gives a suicide charge on it (`sc_sim::OrderKind::SuicideCharge`, `crate::command_ui::resolution::target_order`)
    /// to every selected unit of the kind, the gate judging the target (a click it refuses says why); a click on the
    /// ground is an invalid target. Shift queues it, as any unit order. Greyed while the gate would refuse every
    /// recipient (`Reject::RequiresTech` until its research).
    LastResort,
    /// The Drone Operator's R (`factions/gdo/units/drone_operator.md > Placeholder stats`; `> Launching and piloting`):
    /// a Launch order, at once, where the operator stands (`sc_sim::OrderKind::Launch`), to every operator of the
    /// ActiveGroup, the operator being Groupable: each puts its drone over itself, and the selection stays as it is.
    /// Shift queues it, as any unit order. Greyed while the gate would refuse it: its drone out
    /// (`sc_sim::Reject::DroneOut`), or none in stock (`sc_sim::Reject::StockEmpty`).
    Launch,
    /// The Drone Operator's F, Build Drone: the purchase of one more of its stock's item, this kind
    /// (`sc_sim::defs::StockDef::item`, the drone), at once (`sc_sim::Ability::Buy`), which keeps the operator's
    /// orders, as a Riot Shield does, so Shift changes nothing; to every operator of the ActiveGroup, each that may buy
    /// one paying at the press while the bank allows. Greyed while the gate would refuse it: a drone out
    /// (`sc_sim::Reject::DroneOut`), the stock full (`sc_sim::Reject::StockFull`), a purchase under way
    /// (`sc_sim::Reject::PurchaseUnderWay`), too few Space Crystals; with the purchase's progress on its bar while it
    /// runs (`super::PanelSlot::progress`), and its price in its hint (`super::Conditions::price`).
    Buy(ObjectKind),
    /// A stock's V, Cancel Purchase (`systems/mechanics/spawned_objects.md > Stock and purchase`): each unit of the
    /// ActiveGroup buying one for its stock takes off its last purchase, refunded in full
    /// (`sc_sim::Ability::CancelPurchase`), at once, its orders kept. Shown only while one of them buys
    /// ([`super::Conditions::shows`]).
    CancelPurchase,
    /// An aircraft's F (`factions/gdo/units/hornet.md > AttackAttributes`; `systems/mechanics/aircraft_landing.md >
    /// Assigned base`): a Return to Base order, at once (`sc_sim::OrderKind::ReturnToBase`), to every aircraft of the
    /// ActiveGroup, each flying to its own Airfield, where it lands and rearms. Shift queues it, as any unit order.
    /// Greyed while none of them has a base (an unassigned aircraft has no base: `sc_sim::Reject::NoBase`). An
    /// aircraft that rearms in its network flies to its owner's nearest Tunnel it can land in instead, and enters it
    /// (`systems/mechanics/aircraft_landing.md > Network base`); greyed while there is none
    /// (`sc_sim::Reject::NoNetworkBase`).
    ReturnToBase,
    /// A vehicle's R, which leads its type into its pair's other, the one named (`sc_sim::vehicle_deploy`;
    /// `sc_sim::defs::UnitDef::vehicle_deploy`): the Artillery Rig's (`factions/gdo/units/artillery_rig.md >
    /// Placeholder stats`), Deploy into a type that can't move and Undeploy into one that can
    /// (`sc_sim::vehicle_deploy::immobile`). A vehicle deploy order, at once, where each unit stands
    /// (`sc_sim::OrderKind::VehicleDeploy`), to every unit of the ActiveGroup, the Rig being Groupable. Shift queues
    /// it, as any unit order. Greyed while the gate would refuse it: a deploy under way (`sc_sim::Reject::Deploying`),
    /// with its progress on its bar (`super::PanelSlot::progress`).
    VehicleDeploy(ObjectKind),
    /// A targeted vehicle deploy (`sc_sim::vehicle_deploy`, `VehicleDeploy::targeted`), the Prospector's R
    /// (`factions/gdo/units/prospector.md`): enters AwaitingPlacement of the structure it deploys into, and the click
    /// that confirms the ghost gives a deploy order (`sc_sim::OrderKind::VehicleDeployAt`) to one unit of the
    /// ActiveGroup.
    DeployAt(ObjectKind),
    /// The Disciple's F (`factions/cults/units/disciple.md > Placeholder stats`; `> Spells > Mirage`): its cast, at
    /// once (`sc_sim::Ability::Mirage`), by the one Disciple of the ActiveGroup, the Disciple being Ungroupable, as its
    /// Shroud. Shift+F queues it instead, a step of the Disciple's orders (`sc_sim::OrderKind::Mirage`), which casts
    /// when its turn comes if the Disciple has the energy. Greyed while the gate would refuse it: below its 50 energy
    /// (`sc_sim::Reject::NotEnoughEnergy`), or for an illusion (`sc_sim::Reject::IllusionsCantCast`), whose R is greyed
    /// alike.
    Mirage,
    /// The Laser Battery's F (`factions/syndicate/units/laser_battery.md > Amplify (ability)`): the next surge of each
    /// unit of the ActiveGroup uses its whole battery (`sc_sim::Ability::Amplify`), at once, in either mode. An
    /// ability, which Shift doesn't queue and which keeps the orders (the design says it isn't an order). Greyed while
    /// the gate would refuse it (`sc_sim::Reject::LacksAbility`, for a unit without surges).
    Amplify,
    /// A tank's toggle (`factions/syndicate/units/shadebringer.md > Placeholder stats`; `> Sludge (toggle)`): the
    /// Shadebringer's R, its Sludge, switched on (`on`) or off, at once (`sc_sim::Ability::Sludge`), by every unit of
    /// the selection that has the tank, the Shadebringer being Groupable, each laying its trail and draining its tank
    /// (`sc_sim::patches`). Its key shows it switching off while every one of its recipients has it on already, and on
    /// otherwise (`super::Conditions::key`), as the Riot Shield's R shows the way a press turns the shield: a press
    /// means the same to every unit it goes to (`sc_sim::Ability::Sludge`'s rule). An ability, which keeps the orders
    /// and which Shift doesn't queue. Greyed while the gate would refuse it: switched on, while none of its recipients
    /// has any charge left (`sc_sim::Reject::TankEmpty`). Its F, Cover, is this command with `lays` smoke
    /// (`super::templates::syndicate::shadebringer`).
    Toggle {
        lays: PatchKind,
        on: bool,
    },
    /// The Hand of Heaven's R (`factions/cults/units/hand_of_heaven.md > Payloads: Smite and Blight`; its
    /// ObjectInterfaceState): the payload of the next missile of every Hand of Heaven of the ActiveGroup, switched to
    /// Blight (`blight`) or to Smite, at once (`sc_sim::Ability::Payload`). Its button shows the payload the press
    /// switches from, the ActiveGroup's first unit's (`super::Conditions::key`): a press switches every recipient to
    /// the payload that unit wasn't using, as the Riot Shield's R turns every shield the same way. An ability, which
    /// keeps the orders and which Shift doesn't queue. Greyed while the gate would refuse it: switching to Blight
    /// before its research (`sc_sim::Reject::RequiresTech`).
    Payload {
        blight: bool,
    },
    /// A carrier's F (`factions/syndicate/units/subterranean_transport.md > Placeholder stats`; `sc_sim::carry`): an
    /// Unload All order, at once (`sc_sim::OrderKind::UnloadAll`), to every carrier of the ActiveGroup, each putting
    /// its passengers on the map round it once it is at rest. Shift queues it, as any unit order (so Shift-F after a
    /// Move unloads where the move ends). Greyed while the gate would refuse it: no one aboard
    /// (`sc_sim::Reject::NothingInside`), or underground (`sc_sim::Reject::LacksAbility`, `sc_sim::carry::loads`).
    UnloadAll,
    /// A Landing carrier's F (`factions/gdo/units/supply_chopper.md > Unit Transport`; `sc_sim::carry`):
    /// awaits a point, where a left-click gives every carrier of the ActiveGroup an Unload All at it
    /// (`sc_sim::OrderKind::UnloadAllAt`): it flies there, lands and lets everyone out round it. Shift queues it.
    /// Greyed while none carries a unit (`sc_sim::Reject::NothingInside`).
    UnloadAllAt,
    /// A Hangar carrier's F (`factions/colonists/units/carrier.md > Launch Talons`; `sc_sim::carry::hangar`): awaits a
    /// target, where a left-click gives every carrier of the ActiveGroup a Launch Talons at it
    /// (`sc_sim::OrderKind::LaunchTalons`: an enemy's object, Attack; the ground or any other object, Attack-move),
    /// each launching its own passengers. Shift queues it. Greyed while none carries a unit
    /// (`sc_sim::Reject::NothingInside`), which pressing it says.
    LaunchTalons,
    /// The Pilgrim's R (`factions/cults/units/pilgrim.md > Carrying`; `sc_sim::paradrop`): awaits a point, where a
    /// left-click gives every carrier of the ActiveGroup a Drop there (`sc_sim::OrderKind::Drop`). Shift queues it.
    /// Greyed only for a unit with no Paradrop (`sc_sim::Reject::LacksAbility`): an empty Pilgrim may Drop.
    Drop,
    /// The Twister's R (`factions/gdo/units/twister.md > Mines`): awaits a point anywhere, where a left-click gives
    /// every Twister of the ActiveGroup a Lay Mine there (`sc_sim::OrderKind::LayMine`). Shift queues it. Greyed while
    /// the gate would refuse it (`sc_sim::Reject::StockEmpty`).
    LayMine,
    /// A Supply Chopper's Pick Up Supplies (`factions/gdo/units/supply_chopper.md >
    /// ObjectInterfaceState[SupplyChopper]`): awaits a Supply Delivery Station, where a left-click gives the recipients
    /// a Pick Up Supplies order (`sc_sim::OrderKind::PickUpSupplies`; `factions/gdo/units/supply_chopper.md >
    /// AwaitingTarget[PickUpSupplies] resolution`; anything else is an invalid target), to every chopper of the
    /// ActiveGroup, the chopper being Groupable. Shift queues it, as any unit order. Its condition of carrying no units
    /// always holds: a chopper carries Supplies alone (`sc_sim::supply_run::Cargo`).
    PickUpSupplies,
    /// A Supply Chopper's Drop Off Supplies: awaits an own Supply Tower (`factions/gdo/units/supply_chopper.md >
    /// AwaitingTarget[DropOffSupplies] resolution`), where a left-click gives the recipients a Drop Off Supplies order
    /// (`sc_sim::OrderKind::DropOffSupplies`), which the gate gives those that carry Supplies. Greyed while none of
    /// them does (`sc_sim::Reject::NothingToDeliver`). Shift queues it.
    DropOffSupplies,
    /// A Supply Chopper's Attach to Tower: awaits an own Supply Tower (`factions/gdo/units/supply_chopper.md >
    /// AwaitingTarget[AttachToTower] resolution`), where a left-click gives the recipients an Attach to Tower order
    /// (`sc_sim::OrderKind::AttachToTower`). Shift queues it.
    AttachToTower,
    /// A Supply Tower's S, Schedule Deliveries (`factions/gdo/economy.md > SupplyTower >
    /// ObjectInterfaceState[SupplyTower]`): awaits a Supply Delivery Station, where a left-click sets the schedule of
    /// the recipients (`sc_sim::Command::Schedule`; `factions/gdo/economy.md > SupplyTower >
    /// AwaitingTarget[ScheduleDeliveries] resolution`), every Tower of the ActiveGroup, the Tower being Groupable,
    /// those with a chopper attached taking it. Greyed while none of them has one
    /// (`sc_sim::Reject::NoChopperAttached`). A command of a structure, which Shift doesn't queue.
    ScheduleDeliveries,
}
