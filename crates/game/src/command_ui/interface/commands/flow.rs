//! How the panel commands flow (`systems/controls/interface.md > ObjectInterfaceState`): whether a command awaits its
//! target ([`PanelCommand::needs_target`]), goes to one instance alone ([`PanelCommand::instance_only`]), and is
//! queued by Shift ([`PanelCommand::queues`]).

use super::PanelCommand;

impl PanelCommand {
    /// Whether the command awaits a target (a StateOnlyTransition to AwaitingTarget): the target commands of `>
    /// BasicCombatUnitInterfaceState > DefaultState commands`, Set Rally Point, the Drone's Set Drop-off, the Agent's
    /// Drop Off, the Recruits' Assist Construction and the Recruits' and the Agent's Repair, and a Shrine's casts, on a
    /// point, and a Rocketman's Target Lock, on an enemy unit or structure (`factions/gdo/units/rocketman.md >
    /// Placeholder stats`), and a Supply Chopper's Pick Up Supplies, on a station, and its Drop Off Supplies and Attach
    /// to Tower, on an own Supply Tower, and a Supply Tower's Schedule Deliveries, on a station. The others are issued
    /// at once: HoldPosition and Stop, a Disciple's Shroud, a Prayer-mobile's casts, round it and ahead of it
    /// (`factions/cults/units/prayer_mobile.md > Placeholder stats`), a Drone Operator's Launch Drone, over itself, and
    /// Build Drone, an aircraft's Return to Base, a vehicle's Deploy and Undeploy, where it stands, a Disciple's
    /// Mirage, a tank's toggle, a carrier's Unload All, round it, Raise and Lower Shield, Convert, a producer's Train
    /// and Cancel Production, a constructor's Construct and Cancels, a Tunnel's Eject and Cancel; or they enter a state
    /// of their own: a build menu, the EjectMenu, the ExpandMenu, AwaitingPlacement (an Agent's Build, a Tunnel's
    /// expansion and a Recruits' Construct menu entry too); or they change the selection (the Egress Node's F).
    pub fn needs_target(self) -> bool {
        self.row().needs_target
    }

    /// Whether it belongs to one instance's own state: a constructor's commands, which read and change what that one
    /// Deployment Center or Extraction Facility constructs (`systems/controls/selection.md > SelectionGroup`: an
    /// Ungroupable type's panel reads that instance's own game state), and a Beacon's Warp In. Such a command goes to
    /// the ActiveGroup only, never to the other selected instances of its type (`super::super::recipients`). So do a
    /// Deploy, which one Drone of the ActiveGroup takes, the Cancel of the objects that transform, whose panel shows
    /// it, and the Egress Node's F, which selects the Drones of this Egress Node (Ungroupable: the one Tabbed to). So
    /// do a Tunnel's EjectMenu and its tiles, which eject from this Tunnel's Side A
    /// (`factions/syndicate/tunnel_menus.md > EjectMenu`; Ungroupable too: the one Tabbed to), and its ExpandMenu, its
    /// entries, its Upgrade and its Cancel, which read and change this Tunnel's one operation
    /// (`factions/syndicate/tunnel_menus.md > ExpandMenu`). So does an Agent's Build (`systems/controls/interface.md >
    /// AwaitingTarget > Shift while placing`). A Recruits'
    /// Build goes to the ActiveGroup too, which is every selected Recruit, the Recruit being Groupable, and never to
    /// the other types' units. So do a pool building's kind menus, their entries and its Eject All, which read and
    /// change its own pool, and an Altar's menus and their entries alike; and every command of a pool building goes to
    /// the one Tabbed to, its X and C too. So does a Temple's release of one Recruit of a kind, which reads and changes
    /// its own staff, to every Temple of the ActiveGroup, the Temple being Groupable
    /// (`factions/cults/structures/temple.md > Placeholder stats`); not its Research, which goes to every Temple of the
    /// selection that offers it, one of them taking it (`sc_sim::ProductionCommand::Research`), as a Train goes to
    /// every Barracks. So does a Disciple's Shroud (`factions/cults/units/disciple.md > Placeholder stats`), the
    /// Disciple being Ungroupable, so that the ActiveGroup is the one Disciple Tabbed to. So does a Shrine's cast,
    /// which spends that Shrine's energy (`factions/cults/structures/shrine.md > Placeholder stats`). So does a
    /// Disciple's Mirage, its F, which spends that Disciple's energy: one cast a press, as its Shroud.
    pub fn instance_only(self) -> bool {
        self.row().instance_only
    }

    /// Whether Shift queues it (`systems/controls/commands.md > Unit Command`): the orders of units. A Shift-click on
    /// such a command's target also keeps the target awaited (`> AwaitingTarget > Shift while targeting`). Abilities,
    /// production and construction commands are never queued (Convert: `factions/colonists/units/weapon_conversion.md >
    /// Orders are kept`; the Riot Shield's alike, `factions/gdo/units/peacekeeper.md > Riot Shield > Not queueable`).
    /// Set Rally Point is no Unit Command: a producer has one rally point, which nothing queues
    /// (`factions/gdo/structures/barracks.md > BarracksInstanceState`), so a Shift-click sets it like a plain click and
    /// ends the targeting. **Placeholder reading**: the design gives Shift no meaning for a rally point; this follows
    /// its rule for a builder that can't carry out more queued buildings (`> Shift while placing`). A Deploy is a
    /// unit's order too, which Shift queues as it is placed (`> Shift while placing > Exception, Drones`). Set Drop-off
    /// is an ability, which only updates AssignedDropOff: a Shift-click sets it and ends the targeting like a plain
    /// click, as a rally point's (the same placeholder reading). The Agent's Drop Off is a unit's order
    /// (`factions/syndicate/units/agent.md > Unit Commands`), and so is its Build, which Shift queues as it is placed
    /// (`> Shift while placing`); so are the Recruits' Build and Assist (`factions/cults/units/recruit.md > Unit
    /// Commands`), and a Repair. So is a Disciple's Shroud, an order (`sc_sim::OrderKind::Shroud`), which Shift queues
    /// behind the Disciple's others: **Placeholder (not in the design: Shift's meaning for a spell)**, as for any unit
    /// order (`systems/controls/commands.md > Unit Command`). A Shrine's cast is no order but a command of a structure,
    /// which has no order queue: a Shift-click casts it like a plain click and ends the targeting, as a rally point's
    /// (**Placeholder (not in the design: Shift's meaning for a cast)**). So is a Rocketman's Target Lock an order
    /// (`sc_sim::OrderKind::TargetLock`), which Shift queues behind the Rocketman's others, as the orders Shift queues
    /// behind it wait for it to end (`factions/gdo/units/rocketman.md > Target Lock`). So is a Drone Operator's Launch
    /// Drone, an order (`sc_sim::OrderKind::Launch`): Shift+R after a Move launches where the walk ends. Its Build
    /// Drone is an ability (`sc_sim::Ability::Buy`), which keeps the orders as a Riot Shield does: Shift changes
    /// nothing. An aircraft's Return to Base is an order too (`sc_sim::OrderKind::ReturnToBase`), which Shift queues.
    /// So is a vehicle's Deploy and Undeploy (`sc_sim::OrderKind::VehicleDeploy`;
    /// `factions/gdo/units/artillery_rig.md > Modes`). A Disciple's Mirage is an ability (`sc_sim::Ability::Mirage`),
    /// cast at once, and Shift queues it as an order instead (`sc_sim::OrderKind::Mirage`,
    /// [`PanelCommand::queued_form`]; `factions/cults/units/disciple.md > Spells > Mirage`).
    ///
    /// A tank's toggle is an ability (`sc_sim::Ability::Sludge`; `factions/syndicate/units/shadebringer.md >
    /// Placeholder stats`). A Supply Chopper's three supply commands are orders (`sc_sim::OrderKind::PickUpSupplies`
    /// and the next two), which Shift queues (`factions/gdo/units/supply_chopper.md > Unit Transport`); a Supply
    /// Tower's Schedule Deliveries is a command of a structure, which has no order queue (`sc_sim::Command::Schedule`):
    /// a Shift-click sets it and ends the targeting like a plain click, as a rally point's (**Placeholder (not in the
    /// design: Shift's meaning for a schedule)**). A carrier's Unload All is an order (`sc_sim::OrderKind::UnloadAll`,
    /// untargeted and queueable, as the Launch): Shift-F after a Move unloads where the move ends. A targeted unit cast
    /// is queued if its def lets it be (`sc_sim::defs::OnUnitDef::queueable`), as a Psion's Disable is
    /// (`systems/mechanics/disable.md > Rules`); one whose def doesn't is cast by a Shift-click like a plain click,
    /// which ends the targeting. A Psion's Phase Anchor, Phase Shift and Preservation are
    /// abilities, cast at once, which Shift queues as orders instead (`sc_sim::OrderKind::PhaseAnchor` and the next
    /// two, [`PanelCommand::queued_form`]; `systems/mechanics/anchored_teleport.md > Stage 2: teleport`). A
    /// Prayer-mobile's Inspire and Suppress are casts (`sc_sim::Command::Cast`), which Shift queues as
    /// `sc_sim::OrderKind::CastToward`, a Guard's Sonic Grenade or a Grenadier's EMP Grenade (thrown) as
    /// `sc_sim::OrderKind::ThrowGrenade`; a Shrine's and a Radar Station's cast are a structure's, which has no queue:
    /// Shift changes nothing
    /// (`systems/mechanics/energy_and_effects.md > Queueing`).
    pub fn queues(self) -> bool {
        self.row().queues
    }
}
