//! What the game allows a selection's commands now, as the sim has it (`systems/controls/interface.md > CommandPanel`):
//! the selected units' modes ([`Modes`]), the ActiveGroup's constructor state, and the command gate's answer to each
//! production and construction command the ActiveGroup offers, and to its toggles ([`Conditions`]).
//!
//! A button is available exactly when the sim would take its command now: the panel asks `Sim::validate` with the
//! command it would send, to the objects it would go to, so a greyed-out Train is one the gate refuses
//! (`factions/gdo/structures/barracks.md > ObjectInterfaceState[Barracks]`; the army cap leaves a Train available, the
//! Colonists' Beacon Capacity alike), and so is a greyed-out build menu entry
//! (`factions/gdo/structures/deployment_center.md > ObjectInterfaceState[DeploymentCenter]`; unavailable while the
//! Deployment Center constructs or holds a building ready), and so is a greyed-out Warp In menu entry
//! (`factions/colonists/economy.md > Warp In`: the Beacon busy deploying, or too few Space Crystals; where the building
//! would stand, the ghost shows). The mode toggles are never greyed out: the gate takes a Convert or a Raise or Lower
//! Shield whenever a recipient has the mode, at any point of a toggle or a shot.
//!
//! Every greyed-out button has its reason ([`WhyUnavailable`], from the same check that greys it), which pressing it
//! shows. The Egress Node's F shows only while the node has Drones to select (`factions/colonists/economy.md > Egress
//! Node > Egress Node ObjectInterfaceState`, [`Conditions::shows`]).
//!
//! A Tunnel's EjectMenu tiles are its Ejects, which the gate answers too (`factions/syndicate/tunnel_menus.md >
//! EjectMenu`): a tile is greyed while no unit of its type is in the network free to leave, while every one of them
//! only just walked in, or while this Tunnel's tier doesn't let the type out; and its count is the network's
//! ([`Conditions::network_count`]). Its ExpandMenu's entries are greyed by the gate's answer to an Expand short of its
//! placement (`Sim::can_expand`: an operation under way, a Tier Requirement above this Tunnel's tier, a prerequisite
//! missing, too few Space Crystals), where the expansion goes being the ghost's to show; its X while it performs no
//! operation. Its Q, Upgrade Tunnel, asks the gate for its Upgrade, by the truth (`Sim::can_upgrade`: already at its
//! top tier, an operation under way, too few Supplies, or something that blocks the larger area, never said what), and
//! its hint names the price ([`Conditions::price`], `Sim::upgrade_price`).
//!
//! **Prerequisites**: every entry the gate refuses for a type the player doesn't own (`Reject::Requires`,
//! `sc_sim::tech`) is greyed with its Requires message (`crate::command_ui::feedback::requires_text`), whatever its
//! kind: the Hideout's Guard, an ExpandMenu entry, a GDO building or unit, a Warp In. A placeholder entry whose
//! prerequisite is in the game says it the same way while the player owns none, and that it isn't in the game yet once
//! they own one ([`Conditions::planned`]).
//!
//! The Agent's W, Build Tunnel (`factions/syndicate/units/agent.md > Agent ObjectInterfaceState`), asks for its Build
//! order where it would stand anywhere, and leaves out the placement's refusal as a Warp In does: it is greyed while
//! the bank can't pay the Tunnel's price ([`Conditions::price`], `Sim::build_price`). The Agent's D is Repair's, which
//! awaits its target. A Build's price is in its own resource (`sc_sim::construction::site::BuildPrice`): a Cults
//! building's in Space Crystals. Its S, Drop Off, is greyed while none of its recipients carries a load
//! (`factions/syndicate/units/agent.md > DefaultState commands`), the gate's own test (`Reject::NothingToDeliver`). A
//! site's panel is its Cancel alone ([`Conditions::site`]), an expansion's too, but the C of one that will produce or
//! release units.
//!
//! A pool building's kind buttons show its free units of each kind ([`Conditions::pool_count`], `Sim::pool_counts`),
//! and are greyed while there are none of the kind, as the gate would refuse every entry of its KindMenu
//! (`Reject::NoRecruit`); a KindMenu's training and Release ask the gate (a Release with no free unit of the kind
//! left), and so does its Eject All (`Command::Holding`: nothing in the pool). Its W, Train Gunner, asks the gate too,
//! which refuses it while the player owns no Gunworks (`Reject::Requires`). A KindMenu's training names its recipe's
//! price in its hint, as `W: Build Hand of Heaven (150 Space Crystals)` ([`Conditions::price`]), as a Recruit's Build
//! and a Temple's Research do: greyed or not, the player sees what it costs.
//!
//! An Altar's unit type and state tiles show its free units of each type and state ([`Conditions::stored_count`],
//! `Sim::pool_counts_of`), and are greyed while there are none, as the gate would refuse every entry of their menus
//! (`Reject::NoRecruit`; a type tile says so of its first state's); its orders and Releases ask the gate.
//!
//! A Temple's keys (`factions/cults/structures/temple.md > Placeholder stats`) show what the gate says of each
//! technology of their line ([`Conditions::key`]): the first neither completed (`Reject::Researched`) nor queued or in
//! progress at any of the player's structures (`Reject::ResearchUnderWay`), nothing once both are one or the other;
//! Level 2 greyed while the player owns no Cathedral (`Reject::Requires`), any of them while the bank can't pay, with
//! their price in the hint. Its releases of one Recruit of a kind count the staff of the kind and are greyed while
//! there are none, as the gate would refuse them (`Reject::NoRecruit`).
//!
//! A Disciple's R, Shroud (`factions/cults/units/disciple.md > Placeholder stats`), asks the gate for its Shroud order,
//! unqueued, to the one Disciple of the ActiveGroup: it is greyed below 10 energy (`Reject::NotEnoughEnergy`). Its F,
//! Mirage, asks for its `Command::Ability` alike: greyed below 50 energy (`factions/cults/units/disciple.md >
//! Placeholder stats > Mirage numbers`); and both are greyed for an illusion (`Reject::IllusionsCantCast`), whose panel
//! is a Disciple's.
//!
//! A Shrine's Q and W (`factions/cults/structures/shrine.md > Placeholder stats`) ask the gate for their cast wherever
//! it would be cast (`Sim::can_cast`): greyed while the Shrine hasn't the energy it costs (`Reject::NotEnoughEnergy`),
//! or while it is a site. Where it is cast is the click's (`crate::command_ui::resolution::target_resolution`: a point
//! out of vision is an invalid target).
//!
//! A Drone Operator's R, Launch Drone, asks the gate for its Launch order, unqueued, and its F, Build Drone, for its
//! `Command::Ability`, to every operator of the ActiveGroup (`factions/gdo/units/drone_operator.md`): R is greyed while
//! the drone is out or none is in stock, F while the stock is full, a drone is out, a purchase runs or the bank can't
//! pay; F's bar shows the purchase under way ([`Conditions::purchase`]) and its hint the price ([`Conditions::price`]).
//! While every recipient of a Move or a Patrol holds still for its drone, the command is greyed for what the gate would
//! say of its order (`Reject::DroneOut`; [`Modes::tethered`]).
//!
//! A Shadebringer's R, its Sludge's toggle (`factions/syndicate/units/shadebringer.md > Placeholder stats`), shows the
//! way a press switches it ([`Conditions::key`]): off while every one of its recipients has it on, on otherwise, as the
//! gate takes the press for each of them (`sc_sim::Ability::Sludge`). It asks for its `Command::Ability`: switched on,
//! it is greyed while none of its recipients has any charge left (`Reject::TankEmpty`); switched off, never.
//!
//! A Hand of Heaven's R, its Payload (`factions/cults/units/hand_of_heaven.md > Payloads: Smite and Blight`), shows the
//! payload its ActiveGroup's first unit uses, and a press switches every recipient to the other one
//! ([`Conditions::key`]). It asks for its `Command::Ability`: to Blight, it is greyed until the research
//! (`Reject::RequiresTech`); to Smite, never.
//!
//! A Supply Chopper's S, Drop Off Supplies, is greyed while none of its recipients carries Supplies
//! (`factions/gdo/units/supply_chopper.md > ObjectInterfaceState[SupplyChopper]`), and a Supply Tower's S, Schedule
//! Deliveries, while none of its recipients has a chopper attached (`factions/gdo/economy.md > SupplyTower >
//! ObjectInterfaceState[SupplyTower]`): the gate's own tests (`Reject::NothingToDeliver`, `Reject::NoChopperAttached`;
//! [`Modes::chopper`], [`Modes::has_chopper`]). The commands each button would send are in `probes.rs`.

mod modes;
mod probes;

use std::collections::{BTreeMap, BTreeSet};

use sc_sim::defs::{PatchKind, SpellKey};
use sc_sim::{
    Constructor, ObjectId, ObjectKind, PlayerId, Progress, RecruitKind, Reject, Sim, ability_cooldown, combat, relay,
    stock, vehicle_deploy,
};

use sc_sim::construction::site::BuildPrice;
use sc_sim::economy::Price;
use sc_sim::economy::price::tech_price;
use sc_sim::{stage_upgrade, transform};

pub use modes::Modes;

use super::{PanelCommand, Planned, commands, recipients};
use crate::selection::Selection;

/// Why a button is greyed out, from the check that greys it: what pressing it says (`crate::command_ui::feedback`).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum WhyUnavailable {
    /// The command gate would refuse the command it sends (`Sim::validate`): too few Space Crystals, a full queue,
    /// nothing to cancel, a constructor or a Beacon already busy.
    Refused(Reject),
    /// No recipient takes an Attack, and one of them is a Peacekeeper (Shielded) (`factions/gdo/units/peacekeeper.md >
    /// Riot Shield`).
    ShieldsUp,
    /// Another command awaits its target, or a building is placed (`systems/controls/interface.md > AwaitingTarget >
    /// Other commands while targeting`).
    Waiting,
    /// The type can't carry it out (`systems/controls/interface.md > BasicCombatUnitInterfaceState`: Reverse
    /// without CanReverse, AttackGround without CanTargetGround; Attack without a weapon, the Disciple's
    /// "AttackAttributes - None").
    NotForThisType,
    /// It isn't in the game yet: a building or a unit whose costs are TBD, a build menu none of
    /// whose buildings is.
    NotYet,
    /// A Place button's building is still under construction.
    UnderConstruction,
    /// The gate would refuse a cast because every recipient able to cast the spell is cooling down from it
    /// (`Reject::CoolingDown`, `systems/mechanics/ability_cooldowns.md`), which names the spell.
    CoolingDown(SpellKey),
}

impl WhyUnavailable {
    /// Whether a queued step isn't refused for it at the press but judged at its turn: its recipients' cooldown or
    /// energy (`systems/mechanics/energy_and_effects.md > Queueing`), or their Suppress (`sc_sim::suppress`), which
    /// Shift queues past (`super::press_queued`).
    pub fn judged_at_turn(self) -> bool {
        matches!(
            self,
            WhyUnavailable::CoolingDown(_)
                | WhyUnavailable::Refused(Reject::CoolingDown | Reject::NotEnoughEnergy | Reject::Suppressed)
        )
    }
}

/// A spell's cooldown under way, which its button shows (`systems/mechanics/ability_cooldowns.md`): the ticks left
/// (`sc_sim::ability_cooldown::left`) of the spell's Cooldown (`sc_sim::defs::SpellDef::cooldown`).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Cooldown {
    pub left: u32,
    pub total: u32,
}

impl Cooldown {
    /// The share of the Cooldown left, from 1 when it starts to 0 when it ends.
    pub fn ratio(&self) -> f32 {
        if self.total == 0 {
            0.0
        } else {
            self.left as f32 / self.total as f32
        }
    }

    /// The whole seconds left, any part of a second counted as one.
    pub fn seconds(&self) -> u32 {
        self.left.div_ceil(sc_sim::units::TICKS_PER_SECOND)
    }
}

/// What the game allows a selection's commands now: its units' [`Modes`], the ActiveGroup's constructor state, and
/// each production or construction command or toggle the ActiveGroup may show that the command gate would refuse,
/// with why.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Conditions {
    /// The selected units' modes.
    pub modes: Modes,
    /// The state of the ActiveGroup's constructor, if it is one: a Deployment Center or an Extraction Facility, one
    /// instance (they are Ungroupable), whose panel follows it (`super::state_grid`). Whether the ActiveGroup
    /// transforms is its key's (`crate::selection::GroupKey::unfinished`: the unfinished buildings of a type form a
    /// group of their own, whose panel is the Cancel, and C on a building that takes rally points).
    pub constructor: Option<Constructor>,
    /// The production and construction commands and the toggles the gate would refuse now, for the objects they go
    /// to ([`recipients`]).
    refused: BTreeMap<PanelCommand, Reject>,
    /// The cooldown under way of each spell command the ActiveGroup may show ([`PanelCommand::spell`]), while every
    /// recipient of it is cooling down from the spell: the least time left among them ([`Conditions::cooldown`]).
    cooldowns: BTreeMap<PanelCommand, Cooldown>,
    /// The Drones the active Egress Node's F selects (`sc_sim::Sim::returning_drones`), in id order: none while the
    /// ActiveGroup isn't a node that offers F.
    returning: Vec<ObjectId>,
    /// The EjectMenu's counts: the units of each type in the player's Tunnel Network that aren't reserved on an eject
    /// queue (`sc_sim::Sim::network_counts`; `factions/syndicate/tunnel_menus.md > EjectMenu`); none while the
    /// ActiveGroup isn't a Tunnel.
    network: BTreeMap<ObjectKind, u32>,
    /// The price of each Build the ActiveGroup offers (`PanelCommand::Build`), in its resource, as the sim would charge
    /// it now (`Sim::build_price`): a Tunnel's in Supplies, a Cults building's in Space Crystals; of a Tunnel's
    /// Upgrade, in Supplies (`PanelCommand::UpgradeTunnel`, `Sim::upgrade_price`); and of a producer's training
    /// (`PanelCommand::Train`) and a pool building's (`PanelCommand::TrainFrom`), a Beacon's Warp In
    /// (`PanelCommand::WarpIn`) and a portal's upgrade (`PanelCommand::Upgrade`), what its recipe charges
    /// (`BuildPrice::of_recipe`), and of a Research, its technology's (`economy::price::tech_price`), which queuing,
    /// starting or ordering it deducts (`factions/cults/structures/junkyard.md > Production`;
    /// `factions/colonists/units/psion.md > Placeholder stats`).
    prices: BTreeMap<PanelCommand, BuildPrice>,
    /// What the player's banks lack of each of those prices (`Price::shortfall` of `Player::purse`), for the commands
    /// whose price they don't cover: every resource short, which the button's hint names.
    lacking: BTreeMap<PanelCommand, Price>,
    /// Whether the ActiveGroup is a site under construction (`sc_sim::Object::is_site`), whose panel is its X Cancel
    /// Construction, whatever its type (`super::templates::SITE_GRID`), and its C if it will produce or release units.
    pub site: bool,
    /// The free units of each kind in the active pool building (`Sim::pool_counts`, by `RecruitKind as usize`): those
    /// no order reserves; the staff of each kind in the ActiveGroup's Temples, which each let
    /// one out (`sc_sim::HoldCommand::ReleaseOne`; **Placeholder (not in the design: several Temples' counts are
    /// their sum)**); none while the ActiveGroup is neither.
    pool: [u32; 4],
    /// The free units of each type its tiles show in the active Altar, by kind (`Sim::pool_counts_of`); none
    /// while the ActiveGroup isn't an Altar.
    stored: BTreeMap<ObjectKind, [u32; 4]>,
    /// The purchase under way of the first unit of the ActiveGroup that buys one (`sc_sim::stock::Stock::buying`,
    /// a Drone Operator's Build Drone), which F's bar shows ([`Conditions::purchase`]); none while none of them buys.
    purchase: Option<Progress>,
    /// The deploy under way of the first unit of the ActiveGroup that deploys (`sc_sim::vehicle_deploy::
    /// under_way`), which R's bar shows ([`Conditions::deploy`]); none while none of them deploys.
    deploy: Option<Progress>,
    /// Whether a recipient of the ActiveGroup's Cancel Production is upgrading in place, which its X cancels instead
    /// ([`Conditions::key`]).
    upgrading: bool,
    /// The toggles that every recipient of theirs has on (`sc_sim::patches::Tank::on`), whose keys switch them
    /// off ([`Conditions::key`]); none while the ActiveGroup has no toggle.
    on: BTreeSet<PatchKind>,
    /// Whether the ActiveGroup's first unit's next missile is Blight (`sc_sim::Object::payload`), which makes the key
    /// of its R Payload switch to Smite ([`Conditions::key`]).
    blighted: bool,
    /// Whether a unit of the ActiveGroup relays (`sc_sim::relay::locked_in`), which shows its Stop Relaying.
    relaying: bool,
    /// Whether the anchor of the recipient of the Psion's F flies (`sc_sim::Sim::anchor_of`), which makes its key
    /// Phase Shift ([`Conditions::key`]).
    anchor_flies: bool,
}

impl Conditions {
    /// The conditions of `player`'s `selection` in `sim`: the modes, the ActiveGroup's constructor state, and
    /// `Sim::validate`'s answer to the `Command::Production`, `Command::Construction` or `Command::Ability` each such
    /// command the ActiveGroup may show would send ([`commands`]; `probes::refusal`). Raise and Lower Shield and
    /// Convert are never refused: the gate takes them whenever a recipient has the mode. The modes are those of the
    /// types the selection groups its objects as ([`Modes::of`]). A Warp In menu entry asks for its Warp In unturned,
    /// and leaves out the placement's refusal (`Reject::Unplaceable`, the gate's last check): the player turns the
    /// ghost before it is placed, and the ghost shows each tile's problem. An Agent's Build asks for its Build order,
    /// unqueued, the same way (`probes::build_probe`), and so does a Recruits' Construct menu entry, for the whole
    /// ActiveGroup. A Tunnel's EjectMenu tile and its Cancel ask for their `Command::Tunnel`, and the network's counts
    /// are the player's while the ActiveGroup opens the EjectMenu. An ExpandMenu entry asks `Sim::can_expand`, the
    /// gate's Expand short of its placement, for the same reason as a Warp In's. A pool building's Eject All asks for
    /// its `Command::Holding`, and its kind buttons count its free units. A Temple's Research asks for its
    /// `Command::Production` of each technology the Temple offers, its key showing the answers ([`Conditions::key`]),
    /// priced at the technology's cost; its releases ask for their `Command::Holding` and count its staff. A Disciple's
    /// Shroud asks for its `Command::Order`, unqueued. A Shrine's cast asks `Sim::can_cast`, and its releases count its
    /// participants as a Temple's count its staff. A Drone Operator's Launch Drone asks for its `Command::Order`,
    /// unqueued, and its Build Drone for its `Command::Ability`, priced at its stock's price, its bar the ActiveGroup's
    /// first purchase under way. A tank's toggle asks for its `Command::Ability` both ways, its key showing the way a
    /// press switches it, by its recipients' tanks. A Hand of Heaven's R Payload asks for its `Command::Ability` both
    /// ways, its key the payload its ActiveGroup's first unit isn't using.
    pub fn of(sim: &Sim, player: PlayerId, selection: &Selection) -> Self {
        let commands = selection
            .active()
            .map(|active| commands(active.group_type()))
            .unwrap_or_default();
        let returning = commands
            .contains(&PanelCommand::SelectReturningDrones)
            .then(|| recipients(selection, PanelCommand::SelectReturningDrones))
            .and_then(|nodes| nodes.first().copied())
            .map(|node| sim.returning_drones(node))
            .unwrap_or_default();
        let network = if commands.contains(&PanelCommand::EjectMenu) {
            sim.network_counts(player)
        } else {
            BTreeMap::new()
        };
        let kinds = PanelCommand::KindMenu(RecruitKind::Plain);
        let releases = PanelCommand::ReleaseOne(RecruitKind::Plain);
        let pool = if commands.contains(&releases) {
            let counts = recipients(selection, releases)
                .into_iter()
                .map(|temple| sim.pool_counts(temple));
            counts.fold([0; 4], |sum, counts| {
                std::array::from_fn(|kind| sum[kind] + counts[kind])
            })
        } else {
            (commands.contains(&kinds))
                .then(|| recipients(selection, kinds))
                .and_then(|buildings| buildings.first().copied())
                .map_or([0; 4], |building| sim.pool_counts(building))
        };
        let types = (commands.iter()).filter_map(|&command| match command {
            PanelCommand::AugmentMenu(unit) => Some((command, unit)),
            _ => None,
        });
        let stored = types
            .filter_map(|(command, unit)| {
                let altar = *recipients(selection, command).first()?;
                Some((unit, sim.pool_counts_of(altar, unit)))
            })
            .collect();
        let refused = (commands.iter())
            .filter_map(|&command| Some((command, probes::refusal(sim, player, selection, command)?)))
            .collect();
        let cooldowns = (commands.iter())
            .filter_map(|&command| Some((command, cooldown(sim, selection, command)?)))
            .collect();
        let prices: BTreeMap<PanelCommand, BuildPrice> = (commands.iter())
            .filter_map(|&command| match command {
                PanelCommand::Build(kind) => Some((command, sim.build_price(player, kind)?)),
                PanelCommand::Research(tech) => Some((command, BuildPrice::of_price(tech_price(tech)))),
                PanelCommand::WarpIn(kind) => {
                    let beacon = sim.object(*recipients(selection, command).first()?)?;
                    Some((
                        command,
                        BuildPrice::of_recipe(transform::warp_in_recipe(beacon.kind, kind)?),
                    ))
                }
                PanelCommand::Upgrade(_) => {
                    let portal = sim.object(*recipients(selection, command).first()?)?;
                    Some((command, BuildPrice::of_recipe(stage_upgrade::upgrade_of(portal.kind)?)))
                }
                PanelCommand::Train(kind) | PanelCommand::TrainFrom(kind, _) => {
                    let building = sim.object(*recipients(selection, command).first()?)?;
                    let production = building.kind.def().structure.as_ref()?.production.as_ref()?;
                    Some((command, BuildPrice::of_recipe(production.recipe(kind)?)))
                }
                PanelCommand::UpgradeTunnel => {
                    let tunnel = *recipients(selection, command).first()?;
                    Some((command, BuildPrice::supplies(sim.upgrade_price(tunnel)?)))
                }
                PanelCommand::Buy(_) => {
                    let unit = sim.object(*recipients(selection, command).first()?)?;
                    Some((command, BuildPrice::crystals(stock::def_of(unit.kind)?.price)))
                }
                _ => None,
            })
            .collect();
        let purse = sim.player(player).map(|p| p.purse()).unwrap_or_default();
        let lacking = (prices.iter())
            .map(|(&command, price)| (command, price.total().shortfall(purse)))
            .filter(|(_, short)| *short != Price::default())
            .collect();
        let group = selection.active_group();
        let first = group
            .as_ref()
            .and_then(|group| group.instances.first().copied())
            .and_then(|id| sim.object(id));
        let purchase = (group.iter().flat_map(|group| &group.instances))
            .filter_map(|&id| sim.object(id)?.stock?.buying)
            .next();
        let deploy = (group.iter().flat_map(|group| &group.instances))
            .filter_map(|&id| vehicle_deploy::under_way(sim.object(id)?))
            .map(|(_, progress)| progress)
            .next();
        let upgrading = (group.iter().flat_map(|group| &group.instances))
            .any(|&id| sim.object(id).is_some_and(|o| o.stage_upgrade.is_some()));
        let on = (commands.iter())
            .filter_map(|&command| match command {
                PanelCommand::Toggle { lays, on: true } => Some((command, lays)),
                _ => None,
            })
            .filter(|&(command, lays)| {
                let units = recipients(selection, command);
                let on = |id: ObjectId| {
                    (sim.object(id))
                        .and_then(|o| o.tanks)
                        .is_some_and(|tanks| tanks.get(lays).on)
                };
                !units.is_empty() && units.into_iter().all(on)
            })
            .map(|(_, lays)| lays)
            .collect();
        let anchor = PanelCommand::PhaseAnchor;
        let anchor_flies = commands.contains(&anchor)
            && recipients(selection, anchor)
                .into_iter()
                .any(|id| sim.anchor_of(id).is_some());
        Self {
            modes: Modes::of(sim, selection),
            constructor: first.and_then(|o| o.constructor),
            refused,
            cooldowns,
            returning,
            network,
            prices,
            lacking,
            site: first.is_some_and(|o| o.is_site()),
            pool,
            stored,
            purchase,
            deploy,
            upgrading,
            on,
            blighted: first.is_some_and(|o| o.payload == sc_sim::blight::Payload::Blight),
            anchor_flies,
            relaying: group
                .iter()
                .flat_map(|group| &group.instances)
                .any(|&id| sim.object(id).is_some_and(relay::locked_in)),
        }
    }

    /// The same, with a unit of the ActiveGroup relaying: for the unit tests.
    pub fn relaying(mut self) -> Self {
        self.relaying = true;
        self
    }

    /// These modes, no constructor and no command refused: for the unit tests.
    pub fn with_modes(modes: Modes) -> Self {
        Self {
            modes,
            constructor: None,
            refused: BTreeMap::new(),
            cooldowns: BTreeMap::new(),
            returning: Vec::new(),
            network: BTreeMap::new(),
            prices: BTreeMap::new(),
            lacking: BTreeMap::new(),
            site: false,
            pool: [0; 4],
            stored: BTreeMap::new(),
            purchase: None,
            deploy: None,
            upgrading: false,
            on: BTreeSet::new(),
            blighted: false,
            relaying: false,
            anchor_flies: false,
        }
    }

    /// The same, with the anchor of the recipient of the Psion's F in flight: for the unit tests.
    pub fn anchor_flying(mut self) -> Self {
        self.anchor_flies = true;
        self
    }

    /// The same, with the ActiveGroup's first unit's next missile Blight: for the unit tests.
    pub fn blighted(mut self) -> Self {
        self.blighted = true;
        self
    }

    /// The same, with the toggle of the tanks that lay `lays`' patches on for every recipient: for the unit
    /// tests.
    pub fn toggled_on(mut self, lays: PatchKind) -> Self {
        self.on.insert(lays);
        self
    }

    /// The same, with the ActiveGroup's constructor in state `constructor`: for the unit tests.
    pub fn with_constructor(mut self, constructor: Constructor) -> Self {
        self.constructor = Some(constructor);
        self
    }

    /// The same, with `command`'s spell cooling down, `left` ticks of `total` left: for the unit tests.
    pub fn cooling(mut self, command: PanelCommand, left: u32, total: u32) -> Self {
        self.cooldowns.insert(command, Cooldown { left, total });
        self
    }

    /// The same, with `command` refused for `reject`: for the unit tests.
    pub fn refusing(mut self, command: PanelCommand, reject: Reject) -> Self {
        self.refused.insert(command, reject);
        self
    }

    /// The same, with `purchase` under way in the ActiveGroup: for the unit tests.
    pub fn buying(mut self, purchase: Progress) -> Self {
        self.purchase = Some(purchase);
        self
    }

    /// The purchase under way that a Build Drone's bar shows: the first of the ActiveGroup's, in the order of
    /// its instances; none while none of them buys.
    pub fn purchase(&self) -> Option<Progress> {
        self.purchase
    }

    /// The same, with `deploy` under way in the ActiveGroup: for the unit tests.
    pub fn deploying(mut self, deploy: Progress) -> Self {
        self.deploy = Some(deploy);
        self
    }

    /// The deploy under way that a vehicle's R shows on its bar: the first of the ActiveGroup's, in the order of
    /// its instances; none while none of them deploys.
    pub fn deploy(&self) -> Option<Progress> {
        self.deploy
    }

    /// The same, with the Drones `drones` returning to the active Egress Node: for the unit tests.
    pub fn with_returning(mut self, drones: Vec<ObjectId>) -> Self {
        self.returning = drones;
        self
    }

    /// The Drones the active Egress Node's F selects, in id order.
    pub fn returning(&self) -> &[ObjectId] {
        &self.returning
    }

    /// The same, with the ActiveGroup a site under construction: for the unit tests.
    pub fn on_site(mut self) -> Self {
        self.site = true;
        self
    }

    /// Why placeholder entry `planned` is greyed: it isn't in the game yet.
    pub fn planned(&self, _planned: Planned) -> WhyUnavailable {
        WhyUnavailable::NotYet
    }

    /// The same, with `counts` the active pool building's free units by kind: for the unit tests.
    pub fn with_pool(mut self, counts: [u32; 4]) -> Self {
        self.pool = counts;
        self
    }

    /// A kind button's count: the free units of `kind` in the active pool building, those no order reserves.
    pub fn pool_count(&self, kind: RecruitKind) -> u32 {
        self.pool[kind as usize]
    }

    /// The same, with `counts` the active Altar's free units of type `unit`, by kind: for the unit tests.
    pub fn with_stored(mut self, unit: ObjectKind, counts: [u32; 4]) -> Self {
        self.stored.insert(unit, counts);
        self
    }

    /// An Altar's type tile's count: its free units of type `unit`, of every kind.
    pub fn stored_count(&self, unit: ObjectKind) -> u32 {
        self.stored.get(&unit).map_or(0, |counts| counts.iter().sum())
    }

    /// An Altar's state tile's count: its free units of type `unit` with the Augmentations of kind `state`.
    pub fn stored_state_count(&self, unit: ObjectKind, state: RecruitKind) -> u32 {
        self.stored.get(&unit).map_or(0, |counts| counts[state as usize])
    }

    /// The same, with `command` priced at `price`: for the unit tests.
    pub fn pricing(mut self, command: PanelCommand, price: BuildPrice) -> Self {
        self.prices.insert(command, price);
        self
    }

    /// What a Build or a Tunnel's Upgrade costs now, in its resource (`Sim::build_price`, `Sim::upgrade_price`), a
    /// Research, its technology's price, and a training, a Warp In or a portal's upgrade, what its recipe charges in
    /// every resource (the Junkyard's, 150 Space Crystals; the Psion's, 200 Space Crystals while the refined resources
    /// are charged as Space Crystals, `sc_sim::defs::ColonistsRules::refined_as_crystals`): `None` for another
    /// command, and for the Upgrade of a Tunnel at its top tier.
    pub fn price(&self, command: PanelCommand) -> Option<BuildPrice> {
        self.prices.get(&command).copied()
    }

    /// What the player's banks lack of `command`'s price ([`Conditions::price`]), every resource short: `None` while
    /// they cover it, and for a command without a price.
    pub fn lacking(&self, command: PanelCommand) -> Option<Price> {
        self.lacking.get(&command).copied()
    }

    /// The same, with `counts` the network's: for the unit tests.
    pub fn with_network(mut self, counts: impl IntoIterator<Item = (ObjectKind, u32)>) -> Self {
        self.network = counts.into_iter().collect();
        self
    }

    /// An EjectMenu tile's count: how many units of `kind` are in the player's Tunnel Network and not reserved on an
    /// eject queue.
    pub fn network_count(&self, kind: ObjectKind) -> u32 {
        self.network.get(&kind).copied().unwrap_or(0)
    }

    /// What the slot of `command` shows now: a producer's X, which cancels its upgrade while one is under way (`PanelCommand::CancelUpgrade`); a Temple's key, which holds its line's Level 1, the line's next level, the
    /// first of its technologies the gate doesn't refuse as completed (`Reject::Researched`), and `In progress` while
    /// that one is queued or in progress (`Reject::ResearchUnderWay`: `PanelCommand::Researching`;
    /// `factions/cults/structures/temple.md > Placeholder stats`); nothing once the line is completed
    /// (`core/tech_and_research.md > Research > Shared Rules`). A tank's toggle, which holds it switching on: switching
    /// off while every one of its recipients has it on, on otherwise (module docs). The Hand of Heaven's R Payload,
    /// which holds it switching to Blight: to Smite while the ActiveGroup's first unit is on Blight
    /// (`factions/cults/units/hand_of_heaven.md > Payloads: Smite and Blight`). The Psion's F, Phase Shift while
    /// its anchor flies (`factions/colonists/units/psion.md > Placeholder stats`). Any other command itself.
    pub fn key(&self, command: PanelCommand) -> Option<PanelCommand> {
        if let PanelCommand::Toggle { lays, .. } = command {
            let on = !self.on.contains(&lays);
            return Some(PanelCommand::Toggle { lays, on });
        }
        if let PanelCommand::Payload { .. } = command {
            return Some(PanelCommand::Payload { blight: !self.blighted });
        }
        if command == PanelCommand::PhaseAnchor && self.anchor_flies {
            return Some(PanelCommand::PhaseShift);
        }
        if command == PanelCommand::CancelProduction && self.upgrading {
            return Some(PanelCommand::CancelUpgrade);
        }
        let PanelCommand::Research(tech) = command else {
            return Some(command);
        };
        let research = PanelCommand::Research;
        let next = (tech.line_techs().iter().copied()).find(|&tech| {
            !matches!(
                self.refusal(research(tech)),
                Some(Reject::Researched(_) | Reject::ResearchUnderWay(_))
            )
        })?;
        Some(research(next))
    }

    /// Whether `command` shows in its slot now: the Egress Node's F only while there are Drones for it to select
    /// (`factions/colonists/economy.md > Egress Node > Egress Node ObjectInterfaceState`, read as hidden otherwise, as
    /// the ExtractionFacility's Cancels are), anything else always.
    pub fn shows(&self, command: PanelCommand) -> bool {
        match command {
            PanelCommand::SelectReturningDrones => !self.returning.is_empty(),
            PanelCommand::StopRelaying => self.relaying,
            // `systems/mechanics/spawned_objects.md > Stock and purchase`.
            PanelCommand::CancelPurchase => self.purchase.is_some(),
            _ => true,
        }
    }

    /// The cooldown under way of spell command `command`'s spell, which its button shows: while every recipient of it
    /// is cooling down from it, the least time left among them. None for a command without a spell, and so for the
    /// Psion's F while it is Phase Shift ([`Conditions::key`]).
    pub fn cooldown(&self, command: PanelCommand) -> Option<Cooldown> {
        self.cooldowns.get(&command).copied()
    }

    /// Why the gate would refuse production or construction command or toggle `command` now, if it would.
    pub fn refusal(&self, command: PanelCommand) -> Option<Reject> {
        self.refused.get(&command).copied()
    }

    /// Whether one of `selection`'s units can attack now (`systems/controls/interface.md > CommandPanel > Standard Slot
    /// Assignments`): its type takes an Attack (`sc_sim::combat::takes_attack_orders`, the gate's rule: a weapon, and
    /// no Riot Shield up, `factions/gdo/units/peacekeeper.md > Riot Shield`; a Disciple has no weapon) and its mode
    /// lets it ([`Modes::can_attack`]: a Peacekeeper whose shield is on its way down takes one); a unit that deploys,
    /// as the type it becomes ([`Modes::becomes`]: the mobile Rig, which deploys, holds an Attack it carries out
    /// deployed).
    pub fn attacks(&self, selection: &Selection) -> bool {
        (selection.members()).any(|(id, kind)| {
            (combat::takes_attack_orders(self.modes.becomes(id, kind)) || self.modes.armed(id))
                && self.modes.can_attack(id)
        })
    }

    /// Whether the game lets `command` go to its recipients in `selection` now: Attack while one of the selected units
    /// can attack ([`Conditions::attacks`]; the panel shows no Attack otherwise, `super::templates::attack_slot`), a
    /// production or construction command, a Warp In or a toggle while the gate would take it, anything else always.
    pub fn allows(&self, selection: &Selection, command: PanelCommand) -> bool {
        self.unavailable(selection, command).is_none()
    }

    /// Why the game doesn't let `command` go to its recipients in `selection` now ([`Conditions::allows`]), if it
    /// doesn't: their types, their loads (a Drop Off none of whose recipients carries anything, the gate's
    /// `Reject::NothingToDeliver`; a Drop Off Supplies none of whose choppers carries Supplies), their choppers (a
    /// Schedule Deliveries none of whose Supply Towers has a chopper attached, `Reject::NoChopperAttached`), their
    /// drones (a command that would move them while every one of them holds still for its drone, the gate's
    /// `Reject::DroneOut`), their types again (a Move, a Reverse or a Patrol while every one of them is of a type that
    /// can't move and doesn't deploy, the gate's `Reject::CannotMove`: a deployed Rig), their ammo (an Attack or Attack
    /// Ground while none of them has any left, the gate's `Reject::OutOfAmmo`), a pool building's free units (a kind
    /// button with none of its kind, which every entry of its KindMenu would want: `Reject::NoRecruit`), an Altar's (a
    /// type or state tile with none, said as the first state's, Unaugmented, for a type tile), a Temple's key in
    /// progress (`Reject::ResearchUnderWay`, which its Research would get), a Place button's building while the
    /// constructor doesn't hold it ready, or the gate's refusal. An order, targeted or not, every one of whose
    /// recipients is in stasis is refused for it first (`systems/mechanics/stasis.md > Rules`, the gate's
    /// `Reject::InStasis`), as the gate judges it before the order's own checks.
    pub fn unavailable(&self, selection: &Selection, command: PanelCommand) -> Option<WhyUnavailable> {
        if command.needs_target() || command.immediate_order().is_some() {
            let recipients = recipients(selection, command);
            if !recipients.is_empty() && recipients.iter().all(|&id| self.modes.in_stasis(id)) {
                return Some(WhyUnavailable::Refused(Reject::InStasis));
            }
        }
        match command {
            PanelCommand::Attack => {
                let recipients = recipients(selection, command);
                if self.attacks(selection) {
                    None
                } else if recipients.iter().any(|&id| self.modes.shielded(id)) {
                    Some(WhyUnavailable::ShieldsUp)
                } else if recipients.iter().any(|&id| self.modes.empty(id)) {
                    // Aircraft with no ammo left.
                    Some(WhyUnavailable::Refused(Reject::OutOfAmmo))
                } else {
                    // Units without a weapon: a Disciple's Attack, greyed (its panel's "attack commands").
                    Some(WhyUnavailable::NotForThisType)
                }
            }
            PanelCommand::DropOff => {
                let loaded = recipients(selection, command)
                    .into_iter()
                    .any(|id| self.modes.carries(id));
                (!loaded).then_some(WhyUnavailable::Refused(Reject::NothingToDeliver))
            }
            // A chopper with units aboard takes no supply command (`sc_sim::Reject::CarriesUnits`).
            PanelCommand::PickUpSupplies | PanelCommand::AttachToTower | PanelCommand::DropOffSupplies
                if recipients(selection, command)
                    .into_iter()
                    .all(|id| self.modes.aboard(id)) =>
            {
                Some(WhyUnavailable::Refused(Reject::CarriesUnits))
            }
            PanelCommand::DropOffSupplies => {
                let carrying = |id| self.modes.chopper(id).is_some_and(|chopper| chopper.carrying);
                let loaded = recipients(selection, command).into_iter().any(carrying);
                (!loaded).then_some(WhyUnavailable::Refused(Reject::NothingToDeliver))
            }
            PanelCommand::ScheduleDeliveries => {
                let attached = recipients(selection, command)
                    .into_iter()
                    .any(|id| self.modes.has_chopper(id));
                (!attached).then_some(WhyUnavailable::Refused(Reject::NoChopperAttached))
            }
            PanelCommand::Move | PanelCommand::Reverse | PanelCommand::Patrol | PanelCommand::AttackGround => {
                let recipients = recipients(selection, command);
                let all =
                    |held: &dyn Fn(ObjectId) -> bool| !recipients.is_empty() && recipients.iter().all(|&id| held(id));
                if all(&|id| self.modes.tethered(id)) {
                    Some(WhyUnavailable::Refused(Reject::DroneOut))
                } else if command != PanelCommand::AttackGround && all(&|id| self.modes.immobile(id)) {
                    Some(WhyUnavailable::Refused(Reject::CannotMove))
                } else {
                    // An Attack Ground none of whose recipients has ammo left.
                    let empty = command == PanelCommand::AttackGround && all(&|id| self.modes.empty(id));
                    empty.then_some(WhyUnavailable::Refused(Reject::OutOfAmmo))
                }
            }
            PanelCommand::KindMenu(kind) => {
                (self.pool_count(kind) == 0).then_some(WhyUnavailable::Refused(Reject::NoRecruit(kind)))
            }
            PanelCommand::AugmentMenu(unit) => {
                (self.stored_count(unit) == 0).then_some(WhyUnavailable::Refused(Reject::NoRecruit(RecruitKind::Plain)))
            }
            PanelCommand::AugmentState(unit, state) => {
                (self.stored_state_count(unit, state) == 0).then_some(WhyUnavailable::Refused(Reject::NoRecruit(state)))
            }
            PanelCommand::Place(building) | PanelCommand::PlaceReady(building) => {
                let ready = self.constructor.and_then(|c| c.ready());
                (ready != Some(building)).then_some(WhyUnavailable::UnderConstruction)
            }
            _ => self.refusal(command).map(|reject| match (reject, command.spell()) {
                (Reject::CoolingDown, Some(spell)) => WhyUnavailable::CoolingDown(spell),
                _ => WhyUnavailable::Refused(reject),
            }),
        }
    }
}

/// The cooldown of spell command `command`'s spell under way on `selection`'s recipients of it, while every one that
/// has the spell is cooling down from it ([`Conditions::cooldown`]): the least ticks left, of the spell's Cooldown.
fn cooldown(sim: &Sim, selection: &Selection, command: PanelCommand) -> Option<Cooldown> {
    let spell = command.spell()?;
    let mut least: Option<Cooldown> = None;
    for object in recipients(selection, command)
        .into_iter()
        .filter_map(|id| sim.object(id))
    {
        let spells = object.kind.def().unit.as_ref().map_or(&[][..], |unit| unit.spells);
        let Some(def) = spells.iter().find(|def| def.key() == Some(spell)) else {
            continue;
        };
        let left = ability_cooldown::left(object, spell)?;
        if least.is_none_or(|least| left < least.left) {
            least = Some(Cooldown {
                left,
                total: def.cooldown(),
            });
        }
    }
    least
}
