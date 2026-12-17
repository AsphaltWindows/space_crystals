//! The ObjectInterfaceState templates (`systems/controls/interface.md > ObjectInterfaceState[ObjectEnum]`): which
//! commands a type offers, in which slots of the 4 × 3 grid (`systems/controls/interface.md > CommandPanel > Grid
//! Layout`), and how its clicks resolve (`super::super::resolution`). Each type's template is in its module
//! (`crate::kinds`, [`PanelTemplate`]); a panel of its own, by faction and object: [`gdo`], [`colonists`],
//! [`syndicate`]. A constructor's panel also follows its state and the menu that is open ([`state_grid`]): the
//! Deployment Center's build menus ([`BuildMenu`]) and the Extraction Facility's plate (`factions/gdo/economy.md >
//! ExtractionFacility > ObjectInterfaceState[ExtractionFacility]`). The Colonists' Beacon has two Warp In menus built
//! the same way, the Drone its Deploy and its Set Drop-off, the Egress Node its F, and an object that transforms shows
//! only its Cancel ([`colonists`]), a portal its C besides ([`unfinished_grid`]). The Syndicate's Tunnel opens its
//! EjectMenu ([`syndicate`]), and its Agent builds Tunnels. The Cults' pool buildings, the Armory first, open a menu
//! per kind of Recruit ([`cults`]), and the Recruit two Construct menus built the same way, their entries the group's
//! Builds; the Garrison lets everyone out. The GDO's Field Engineer repairs, and its Construct menu holds its
//! buildings' slots. The Cults' Altar picks a unit type, then a state, then the orders; their Cathedral is a pool
//! building as the Armory is, and their Disciple's panel the BasicCombatUnit's, its spell in R; their Temple researches
//! each line's next level and lets its staff out, and their Shrine casts its two area abilities and lets its
//! participants out. The GDO's Drone Operator launches its drone and builds the next, and its drone is flown with Move,
//! Attack and Stop; its Radar Station scans, and its Defense System builds Missile Turrets as the Extraction Facility
//! its plate. The GDO's Supply Tower trains Supply Choppers and schedules deliveries, and the chopper runs Supplies. An
//! entry not in the game yet holds its slot, unavailable ([`Planned`]).

pub mod colonists;
pub mod cults;
pub mod gdo;
mod offers;
mod parts;
mod planned;
mod production;
mod site;
mod state;
pub mod syndicate;

use sc_sim::ObjectKind;

pub use colonists::TRANSFORMING_GRID;
pub use offers::{commands, offers};
pub use parts::{Grid, PARTS, Part};
pub use planned::Planned;
pub use site::{SITE_GRID, unfinished_grid};
pub use state::{menu_grid, menu_of, state_grid};

use production::production_grid;
use state::{constructs, place_slot};

use super::{InterfaceState, PanelCommand};
use crate::input::CommandSlot;
use crate::kinds;

/// An ObjectInterfaceState template: which commands a type offers, in which slots, and how its clicks resolve.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum InterfaceTemplate {
    /// `systems/controls/interface.md > BasicCombatUnitInterfaceState`: the Peacekeeper's
    /// (`factions/gdo/units/peacekeeper.md`), and its shielded type's, whose A shows only while another selected unit
    /// can attack, and the Guard's (`factions/syndicate/units/guard.md`). The base of a combat unit's panel, its def's
    /// parts' commands beside ([`grid`]).
    BasicCombatUnit,
    /// The base of a unit's panel of its own, its def's parts' commands beside ([`grid`]): Move in Q and Stop in X,
    /// and Attack in A for an armed unit (`systems/controls/interface.md > CommandPanel > Standard Slot
    /// Assignments`). The Drone's (`factions/colonists/units/drone.md > Drone ObjectInterfaceState`), the Agent's
    /// (`factions/syndicate/units/agent.md > Agent ObjectInterfaceState`), the Prism's
    /// (`factions/syndicate/units/prism.md > Panel`), the Recruit's (`factions/cults/units/recruit.md > Recruit
    /// ObjectInterfaceState`), the Field Engineer's (`factions/gdo/units/field_engineer.md > Placeholder stats`), the
    /// operator's drone's, the Subterranean Transport's (`factions/syndicate/units/subterranean_transport.md >
    /// Placeholder stats`), the Supply Chopper's (`factions/gdo/units/supply_chopper.md >
    /// ObjectInterfaceState[SupplyChopper]`) and the Pilgrim's (`factions/cults/units/pilgrim.md > Carrying`). Its
    /// right-click is the sim's one rule, as every unit's (`crate::command_ui::resolution::unit_right_click`).
    Unit,
    /// The base of a structure's panel without menus of its own: an empty grid, its def's parts' commands beside
    /// ([`grid`]): the Egress Node's Select Returning Drones (`factions/colonists/economy.md > Egress Node > Egress
    /// Node ObjectInterfaceState`), the Garrison's Eject All (`factions/cults/structures/garrison.md > Placeholder
    /// stats > Panel`), the Radar Station's Scan (`factions/gdo/structures/radar_station.md > Placeholder stats`), the
    /// Extraction Facility's plate and the Defense System's Missile Turret to build (`factions/gdo/economy.md >
    /// ExtractionFacility > ObjectInterfaceState[ExtractionFacility]`, `factions/gdo/structures/defense_system.md >
    /// Placeholder stats`), the Shrine's casts and the Temple's research, each with its staff's releases
    /// (`factions/cults/structures/shrine.md > Placeholder stats`, `factions/cults/structures/temple.md > Placeholder
    /// stats`). No right-click: it has no rally point.
    Structure,
    /// A producing structure's panel, built from its `ProductionDef` ([`production_grid`]): the Barracks'
    /// (`factions/gdo/structures/barracks.md > ObjectInterfaceState[Barracks]`) and the Colonists' portals'
    /// (`factions/colonists/structures/robo_portal.md > Robo Portal ObjectInterfaceState`,
    /// `factions/colonists/structures/bio_portal.md > Bio Portal ObjectInterfaceState`), the Hideout's and the
    /// Recruitment Hall's, whose C is its whole panel (`factions/cults/structures/recruitment_hall.md >
    /// ObjectInterfaceState[RecruitmentHall]`; it has no X). Its right-click sets the rally point
    /// (`systems/controls/interface.md > CommandPanel > Production Building Default Right-Click`; the Hall's own).
    /// Its own: its Trains come from its recipes in slots the design gives them, with its units not in the game yet
    /// holding theirs ([`production_grid`]).
    Production,
    /// `factions/gdo/structures/deployment_center.md > ObjectInterfaceState[DeploymentCenter]`: its DefaultState
    /// opens the build menus, whose entries construct; once a building is ready, its entry enters AwaitingPlacement.
    /// It produces no units and has no right-click.
    /// Its own: a menu of stages, its build menus' entries following its constructor's state and its Place slot
    /// ([`state_grid`]).
    DeploymentCenter,
    /// `factions/colonists/economy.md > Beacon > Beacon ObjectInterfaceState`: its DefaultState
    /// opens the two Warp In menus, whose entries enter the Warp In's placement on the Beacon. No right-click.
    /// Its own: two menus, every building of the design's Warp In menus in them ([`menu_grid`]).
    Beacon,
    /// `factions/syndicate/tunnel_menus.md > Tunnel ObjectInterfaceState`: Q Upgrade,
    /// W Expand, E Eject, which opens the EjectMenu, C Set Rally Point and X Cancel ([`syndicate::tunnel`]). A
    /// right-click sets its rally point, as a production building's
    /// (`factions/syndicate/tunnel_menus.md > Tunnel ObjectInterfaceState > Rally point`).
    /// Its own: a menu of tiles, its EjectMenu, and its ExpandMenu ([`state_grid`]).
    Tunnel,
    /// A pool building's panel, built from its `ProductionDef`: the Armory's ([`cults::armory`]). Its DefaultState
    /// picks a kind of Recruit, each opening its KindMenu, whose entries train or release one of that kind. Its
    /// right-click sets the rally point (`factions/cults/structures/armory.md > ObjectInterfaceState[Armory]`).
    /// Its own: a menu per kind of Recruit, built from its recipes ([`cults::armory::kind_menu`]).
    PoolProducer,
    /// `factions/cults/augmentation.md > Altar > ObjectInterfaceState[Altar]` ([`cults::altar`]), its orders those of
    /// its `ProductionDef::augment`, with A Eject All, X Cancel Production and C Set Rally Point. Its right-click sets
    /// the rally point.
    /// Its own: a menu of unit types, then of states, then of orders ([`cults::altar::type_menu`]).
    Altar,
}

/// The Deployment Center's build menus (`factions/gdo/structures/deployment_center.md >
/// ObjectInterfaceState[DeploymentCenter]`). Their idle, constructing and ready states work the same ([`state_grid`]).
/// The Colonists' Beacon's two Warp In menus (`factions/colonists/economy.md > Beacon > Beacon ObjectInterfaceState`):
/// Warp In (Basic) and Warp In (Advanced), whose entries are its own ([`menu_grid`]). So has the Cults' Recruit:
/// BuildMenu\[Basic\] and BuildMenu\[Advanced\] (`factions/cults/units/recruit.md > Recruit ObjectInterfaceState`), the
/// Construct menus ([`cults::construct_menu`]). The GDO's Field Engineer has one, its Construct menu
/// ([`gdo::field_engineer`]).
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BuildMenu {
    /// BuildMenu\[Basic\], Q: Basic Construction.
    Basic,
    /// BuildMenu\[Advanced\], W: Advanced Construction: the Factory and everything after it.
    Advanced,
    /// The Field Engineer's one build menu, its W (`factions/gdo/units/field_engineer.md > Placeholder stats`). A menu
    /// of its own, named Construct, since a panel with one build menu has no Basic or Advanced one. No other type has
    /// it.
    Construct,
}

impl BuildMenu {
    pub const ALL: [BuildMenu; 3] = [BuildMenu::Basic, BuildMenu::Advanced, BuildMenu::Construct];

    /// The Deployment Center's entries, slot by slot (`CommandSlot::all` order): the buildings it constructs, and
    /// those it will, greyed ([`gdo::deployment_center::menu`]).
    pub fn entries(self) -> &'static [Option<PanelCommand>; 12] {
        gdo::deployment_center::menu(self)
    }
}

/// A type's panel template, from its module (`crate::kinds::ClientKind::template`): its ObjectInterfaceState
/// template, and what its own panel adds to it. A type with a panel of its own has its template in [`gdo`] or
/// [`colonists`], by object.
#[derive(Copy, Clone, Debug)]
pub struct PanelTemplate {
    /// Its ObjectInterfaceState template ([`InterfaceTemplate::of`]); none for a type without commands.
    pub interface: Option<InterfaceTemplate>,
    /// The units of a producing structure's panel that aren't in the game yet ([`Planned`]), each with its slot
    /// (`CommandSlot::all` order), which [`production_grid`] adds to its recipes: a portal's; and the commands of a
    /// combat unit's panel that aren't in the game yet, which the BasicCombatUnit grid adds to its own
    /// ([`unit_grid`]): the Twister's mines hold R and F.
    pub planned: &'static [(usize, Planned)],
    /// The units of a producing structure's panel that the design puts in a slot of their own, each with its slot
    /// (`CommandSlot::all` order), where [`production_grid`] puts their Train, the others going in order into the slots
    /// left: the Barracks' Rocketman in W and Field Engineer in E.
    pub trains: &'static [(usize, ObjectKind)],
    /// The commands the design names after the object whose panel shows them, with their names
    /// (`PanelCommand::name_on`).
    pub names: &'static [(PanelCommand, &'static str)],
    /// Whether its design leaves its template's attack commands out: the Prayer-mobile's, which is the
    /// BasicCombatUnitInterfaceState minus its attack commands (`factions/cults/units/prayer_mobile.md > Placeholder
    /// stats`), which shows no D Attack Ground, not even unavailable as the Disciple's is ([`unit_grid`]).
    /// Its A is the selection's, as every unit's ([`attack_slot`]): not shown while no selected unit can attack, and
    /// beside one that can, the whole selection's Attack, which sends it along as a move (**reading**: every unit of
    /// the selection).
    pub without_attacks: bool,
    /// The exceptions of its design to its parts' commands ([`grid`]): commands in slots of its own, put in after its
    /// parts', such as the Field Engineer's Construct menu in W, which no def part brings.
    pub slots: &'static [(usize, PanelCommand)],
    /// The slots (`CommandSlot::all` order) its design leaves empty though its base has a command there, cleared after
    /// its parts' and its own slots: the Bastion's S (`factions/cults/units/bastion.md > Placeholder stats > Panel`
    /// lists no Patrol), and the Field Engineer's E, where its several builds would put the Advanced menu
    /// (`factions/gdo/units/field_engineer.md > Placeholder stats`).
    pub without: &'static [usize],
    /// Its build menus' entries, where its design gives it menus of its own ([`menu_grid`]): the Recruit's Construct
    /// menus ([`cults::construct_menu`]), the Field Engineer's ([`gdo::field_engineer::menu`]).
    pub menus: Option<fn(BuildMenu) -> Grid>,
}

impl PanelTemplate {
    /// No panel: a type without commands.
    pub const NONE: PanelTemplate = PanelTemplate {
        interface: None,
        planned: &[],
        trains: &[],
        names: &[],
        without_attacks: false,
        slots: &[],
        without: &[],
        menus: None,
    };

    /// The panel of `interface`, with nothing of its own.
    pub const fn of(interface: InterfaceTemplate) -> PanelTemplate {
        PanelTemplate {
            interface: Some(interface),
            ..PanelTemplate::NONE
        }
    }
}

/// `systems/controls/interface.md > BasicCombatUnitInterfaceState > DefaultState commands`, row by row from the
/// top left (`CommandSlot::all`).
#[rustfmt::skip]
const BASIC_COMBAT_UNIT_GRID: [Option<PanelCommand>; 12] = {
    use PanelCommand::{Attack, AttackGround, HoldPosition, Move, Patrol, Reverse, Stop};
    [
        Some(Move),   Some(Reverse), Some(HoldPosition), None,
        Some(Attack), Some(Patrol),  Some(AttackGround), None,
        None,         Some(Stop),    None,               None,
    ]
};

/// The base of a unit's panel of its own ([`InterfaceTemplate::Unit`]), before its Attack.
#[rustfmt::skip]
const UNIT_GRID: [Option<PanelCommand>; 12] = {
    use PanelCommand::{Move, Stop};
    [
        Some(Move), None,       None, None,
        None,       None,       None, None,
        None,       Some(Stop), None, None,
    ]
};

/// `systems/controls/interface.md > BasicCombatUnitInterfaceState > DefaultState commands`: Attack's slot, A, every
/// unit's (`systems/controls/interface.md > CommandPanel > Standard Slot Assignments`), which the panel fills as the
/// selection has it ([`attack_slot`]).
const ATTACK_SLOT: usize = 4;

/// `systems/controls/interface.md > BasicCombatUnitInterfaceState > DefaultState commands`, which a panel without
/// attack commands leaves empty ([`PanelTemplate::without_attacks`]).
const ATTACK_GROUND_SLOT: usize = 6;

impl InterfaceTemplate {
    /// The template of `kind`'s ObjectInterfaceState, its module's (`crate::kinds`); none for types without commands:
    /// the map resources, and the structures that have none (the Generator, the Extraction Plate). The Legionnaires' is
    /// the BasicCombatUnitInterfaceState plus their R (`factions/colonists/units/legionnaire_sabre.md >
    /// ObjectInterfaceState`: Convert, [`grid`]). Every type that produces units has the Production template; the
    /// Egress Node has its own, its F. Whatever its type, an object that transforms shows only its Cancel
    /// ([`TRANSFORMING_GRID`], `super::panel`) and resolves no right-click
    /// (`super::super::resolution::UnitCapabilities::of`), but a building that takes rally points, which
    /// adds its C and sets its rally point.
    pub fn of(kind: ObjectKind) -> Option<Self> {
        kinds::of(kind).template.interface
    }

    /// Its DefaultState's commands for a `kind` object, slot by slot (`CommandSlot::all` order): the Production
    /// template's come from the type's `ProductionDef` ([`production_grid`]), an object's own from its module.
    pub fn grid(self, kind: ObjectKind) -> [Option<PanelCommand>; 12] {
        match self {
            InterfaceTemplate::BasicCombatUnit => unit_grid(kind, BASIC_COMBAT_UNIT_GRID),
            InterfaceTemplate::Unit => unit_grid(kind, UNIT_GRID),
            InterfaceTemplate::Structure => [None; 12],
            InterfaceTemplate::Production => production_grid(kind),
            InterfaceTemplate::DeploymentCenter => gdo::deployment_center::GRID,
            InterfaceTemplate::Beacon => colonists::beacon::GRID,
            InterfaceTemplate::Tunnel => syndicate::tunnel::GRID,
            InterfaceTemplate::PoolProducer => cults::armory::GRID,
            InterfaceTemplate::Altar => cults::altar::GRID,
        }
    }
}

/// A `kind` unit's base grid, `base`: the BasicCombatUnit's ([`BASIC_COMBAT_UNIT_GRID`]) or a unit's own
/// ([`UNIT_GRID`], with Attack in A for an armed unit), with its commands not in the game yet in their slots
/// ([`PanelTemplate::planned`]); without its D, Attack Ground, for a type whose design leaves its attack commands out
/// ([`PanelTemplate::without_attacks`]: the Prayer-mobile).
fn unit_grid(kind: ObjectKind, base: Grid) -> Grid {
    let mut grid = base;
    if base == UNIT_GRID && kind.def().unit.is_some() && sc_sim::combat::weapons_of(kind).armed() {
        grid[ATTACK_SLOT] = Some(PanelCommand::Attack);
    }
    let template = kinds::of(kind).template;
    for &(slot, planned) in template.planned {
        grid[slot] = grid[slot].or(Some(PanelCommand::Planned(planned)));
    }
    if template.without_attacks {
        grid[ATTACK_GROUND_SLOT] = None;
    }
    grid
}

/// `systems/combat.md > AttackType > CanTargetGround`, derived from the AttackType: the sim's rule, which its gate
/// takes an Attack Ground by.
pub use sc_sim::combat::can_target_ground;

/// `kind`'s DefaultState commands, slot by slot (`CommandSlot::all` order): its base's grid
/// ([`InterfaceTemplate::grid`]), then the commands of each part of its def that brings some ([`PARTS`]: a Riot
/// Shield's toggle, a Legionnaire's Convert, a spell, a stock, a deploy, a worker's drop-off and builds, a repair, a
/// carrier's hold, a paradrop, a supply run and the others), then the exceptions of its module
/// ([`PanelTemplate::slots`]). These are the commands the type offers ([`offers`]); its panel's A is the selection's
/// ([`attack_slot`]), and a constructor's panel follows its state ([`state_grid`]).
pub fn grid(kind: ObjectKind) -> Grid {
    let Some(template) = InterfaceTemplate::of(kind) else {
        return [None; 12];
    };
    let mut grid = template.grid(kind);
    for part in PARTS {
        part(kind, &mut grid);
    }
    for &(slot, command) in kinds::of(kind).template.slots {
        grid[slot] = Some(command);
    }
    for &slot in kinds::of(kind).template.without {
        grid[slot] = None;
    }
    grid
}

/// `systems/controls/interface.md > CommandPanel > Standard Slot Assignments`: a DefaultState grid's A, `commands`'s,
/// as the selection has it: Attack while one of the selected units can attack (`attackers`:
/// `super::Conditions::attacks`), on an unarmed unit's panel too (a Drone's, a Field Engineer's), and nothing while
/// none can (a Peacekeeper (Shielded)'s panel, which shows Lower Shield and no Attack; a Disciple's, which has no
/// weapon). On a building's panel its A stays its own where it has one (a pool building's Eject All), and is the
/// selection's Attack where it is free: **reading**, the rule names the units' panels only.
pub fn attack_slot(commands: &mut [Option<PanelCommand>; 12], attackers: bool) {
    if matches!(commands[ATTACK_SLOT], None | Some(PanelCommand::Attack)) {
        commands[ATTACK_SLOT] = attackers.then_some(PanelCommand::Attack);
    }
}

/// A slot's position in `CommandSlot::all` order.
pub fn slot_index(slot: CommandSlot) -> usize {
    usize::from(slot.row()) * usize::from(CommandSlot::COLUMNS) + usize::from(slot.column())
}
