//! What pressing a panel command gives the sim: an order, an ability, a production, holding, construction or Tunnel
//! command, or nothing yet ([`PanelCommand::has_sim_command`]), and the building it makes.

use sc_sim::defs::SpellKey;
use sc_sim::{
    Ability, ConstructionCommand, HoldCommand, ObjectKind, OrderKind, ProductionCommand, TunnelCommand, UpgradeCommand,
};

use super::table::Gives;

use super::PanelCommand;

impl PanelCommand {
    /// The spell whose cooldown the command's ability starts and waits for (`sc_sim::ability_cooldown`): a cast on a
    /// unit's, a cast on itself's and the anchor's launch. `None` for the others.
    pub fn spell(self) -> Option<SpellKey> {
        match self {
            PanelCommand::CastOn(effect) => Some(SpellKey::OnUnit(effect)),
            PanelCommand::CastSelf(effect) => Some(SpellKey::OnSelf(effect)),
            PanelCommand::PhaseAnchor => Some(SpellKey::Anchor),
            _ => None,
        }
    }

    /// The command that casts `spell` ([`Self::spell`]).
    pub fn of_spell(spell: SpellKey) -> PanelCommand {
        match spell {
            SpellKey::OnUnit(effect) => PanelCommand::CastOn(effect),
            SpellKey::OnSelf(effect) => PanelCommand::CastSelf(effect),
            SpellKey::Anchor => PanelCommand::PhaseAnchor,
        }
    }

    /// The order of a unit command that needs no target: Hold Position's, Stop's, a Disciple's Shroud,
    /// channelled where it stands, a Drone Operator's Launch Drone, over itself, an aircraft's
    /// Return to Base, to its Airfield, a vehicle's Deploy or Undeploy, where it stands, into the type named,
    /// and a carrier's Unload All, round it.
    pub fn immediate_order(self) -> Option<OrderKind> {
        match self.row().gives {
            Gives::Order(order) => Some(order),
            _ => None,
        }
    }

    /// The ability of an ability command issued at once (`sc_sim::Command::Ability`): Raise Shield's raises, Lower
    /// Shield's lowers (each type's panel has the one that turns its shields the other way), Convert's flips the target
    /// form, a Drone Operator's Build Drone buys one, a Disciple's Mirage casts it, and a tank's toggle switches it the
    /// way its key says. Set Drop-off's waits for its target, the drop-off
    /// (`crate::command_ui::resolution::target_resolution`).
    pub fn ability(self) -> Option<Ability> {
        match self.row().gives {
            Gives::Ability(ability) => Some(ability),
            _ => None,
        }
    }

    /// The order that Shift gives instead of the command's ability `ability`, if Shift queues the command
    /// ([`Self::queues`]): the ability as a step of the queue (`systems/mechanics/energy_and_effects.md > Queueing`).
    /// A Disciple's Mirage (`factions/cults/units/disciple.md > Spells > Mirage`), a Psion's Preserve, Phase Anchor and
    /// Phase Shift (`factions/colonists/units/psion.md > Preserve`, `systems/mechanics/anchored_teleport.md > Stage 2:
    /// teleport`). `None` for the others, which Shift uses at once like a plain press, the queue untouched: the mode
    /// switches and drain toggles.
    pub fn queued_form(self, ability: Ability) -> Option<OrderKind> {
        if !self.queues() {
            return None;
        }
        match ability {
            Ability::Mirage => Some(OrderKind::Mirage),
            Ability::CastSelf { spell } => Some(OrderKind::CastSelf { spell }),
            Ability::PhaseAnchor { at } => Some(OrderKind::PhaseAnchor { at }),
            Ability::PhaseShift => Some(OrderKind::PhaseShift),
            _ => None,
        }
    }

    /// The production command of a producer's command that needs no target (`sc_sim::Command::Production`): Train
    /// and Cancel Production, a pool building's KindMenu entries, a training of a kind and a Release, and an Altar's
    /// AugmentMenu\[UnitType, State\] entries, an order and a Release of the type and the state, and a
    /// Temple's Research. Set Rally Point's waits for its target
    /// (`crate::command_ui::resolution::target_resolution`).
    pub fn production(self) -> Option<ProductionCommand> {
        match self.row().gives {
            Gives::Production(production) => Some(production),
            _ => None,
        }
    }

    /// The holding command of a command issued at once to buildings that hold units (`sc_sim::Command::Holding`):
    /// Eject All, and a Temple's release of one Recruit of a kind.
    pub fn holding(self) -> Option<HoldCommand> {
        match self.row().gives {
            Gives::Holding(holding) => Some(holding),
            _ => None,
        }
    }

    /// The construction command of a constructor's command issued at once (`sc_sim::Command::Construction`):
    /// Construct, Cancel Construction and Cancel Ready Building, and a transforming object's Cancel. The Place of a
    /// ready building and a Beacon's Warp In wait for their click in AwaitingPlacement (`crate::placement`).
    pub fn construction(self) -> Option<ConstructionCommand> {
        match self.row().gives {
            Gives::Construction(construction) => Some(construction),
            _ => None,
        }
    }

    /// The Tunnel command of a Tunnel's command issued at once (`sc_sim::Command::Tunnel`): an EjectMenu tile's Eject,
    /// Q's Upgrade, and X's Cancel of the Tunnel's operation. An ExpandMenu entry's Expand waits for its click in
    /// AwaitingPlacement (`crate::placement`).
    pub fn tunnel(self) -> Option<TunnelCommand> {
        match self.row().gives {
            Gives::Tunnel(tunnel) => Some(tunnel),
            _ => None,
        }
    }

    /// The upgrade command of a building's V and X (`sc_sim::Command::Upgrade`): Upgrade's start and Cancel Upgrade's
    /// cancel, at once.
    pub fn upgrade(self) -> Option<UpgradeCommand> {
        match self.row().gives {
            Gives::Upgrade(upgrade) => Some(upgrade),
            _ => None,
        }
    }

    /// Whether the sim has a command for it yet: a building or a unit that isn't in the game has none at all. A
    /// StateOnlyTransition needs none (a build menu, the Egress Node's F). A Temple's key in progress has its line's
    /// Research, which the gate refuses meanwhile (`PanelCommand::Researching`).
    pub fn has_sim_command(self) -> bool {
        self.row().gives != Gives::Nothing
    }

    /// The building it constructs, places, warps in or builds: a build menu's entry, a ready building's slot, the
    /// Deployment Center's E: Place, an ExpandMenu entry, a worker's Build (an Agent's, a Recruit's Construct menu
    /// entry).
    pub fn building(self) -> Option<ObjectKind> {
        self.row().building
    }
}
