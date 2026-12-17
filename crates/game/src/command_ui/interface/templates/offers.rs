//! What a type offers (`systems/controls/interface.md > ObjectInterfaceState[ObjectEnum]`): every command its
//! panel may show ([`commands`]), and whether it offers a command ([`offers`]).

use sc_sim::production::takes_rally_unfinished;
use sc_sim::{RecruitKind, ResearchDef, construction, transform};

use super::{BuildMenu, PanelCommand, constructs, cults, grid, menu_grid, place_slot, syndicate};
use crate::selection::GroupType;

/// The commands of an unfinished building, the Cancels of its two panels ([`TRANSFORMING_GRID`], [`SITE_GRID`]), and
/// the C of one that will produce or release units ([`super::unfinished_grid`]), in order.
const UNFINISHED: [PanelCommand; 3] = [
    PanelCommand::SetRallyPoint,
    PanelCommand::CancelConstruction,
    PanelCommand::CancelTransform,
];

/// Whether an unfinished building of type `kind` offers `command` ([`UNFINISHED`]): its Cancels, and its C if it will
/// produce or release units (`sc_sim::production::takes_rally_unfinished`, the gate's rule: not a Tunnel's site).
fn unfinished_offers(kind: sc_sim::ObjectKind, command: PanelCommand) -> bool {
    UNFINISHED.contains(&command) && (command != PanelCommand::SetRallyPoint || takes_rally_unfinished(kind))
}

/// Every command objects of type `ty` (a kind: a finished one) may show, in any state ([`state_grid`]): an unfinished
/// building's Cancel, the Cancel of a transformation ([`TRANSFORMING_GRID`]) or of a site's construction
/// ([`SITE_GRID`]), whichever it is, and the C of one that will produce or release units; a finished type's
/// DefaultState grid, and a constructor's buildings to construct and to place (from its Place slot too, the Deployment
/// Center's E), and its two Cancels; a Beacon's buildings to warp in; a Tunnel's EjectMenu tiles and the expansions of
/// its ExpandMenu; a pool building's KindMenus' entries, every kind's; an Altar's AugmentMenus' tiles and entries,
/// every type's and state's; a Recruit's buildings of its Construct menus; a research structure's keys, each of its
/// technologies' and the same in progress; each of a unit's toggles both ways, as its key shows it
/// (`PanelCommand::Toggle`), and a Phase Anchor's Phase Shift, which its key becomes (`PanelCommand::PhaseShift`). In
/// order, each once.
pub fn commands(ty: impl Into<GroupType>) -> Vec<PanelCommand> {
    let GroupType { kind, unfinished } = ty.into();
    if unfinished {
        return (UNFINISHED.into_iter())
            .filter(|&command| unfinished_offers(kind, command))
            .collect();
    }
    let mut commands: Vec<PanelCommand> = grid(kind).into_iter().flatten().collect();
    commands.extend(
        transform::warp_in_recipes(kind)
            .iter()
            .map(|r| PanelCommand::WarpIn(r.kind)),
    );
    if constructs(kind) {
        for recipe in construction::recipes(kind) {
            commands.extend([
                PanelCommand::Construct(recipe.kind),
                PanelCommand::PlaceReady(recipe.kind),
            ]);
            commands.extend(place_slot(kind).map(|_| PanelCommand::Place(recipe.kind)));
        }
        commands.extend([PanelCommand::CancelConstruction, PanelCommand::CancelReady]);
    }
    if ejects(kind) {
        commands.extend(
            syndicate::eject_menu::kinds()
                .iter()
                .map(|&unit| PanelCommand::Eject(unit)),
        );
    }
    if upgrades(kind) {
        commands.push(PanelCommand::CancelUpgrade);
    }
    if expands(kind) {
        commands.extend(syndicate::expand_menu::kinds().map(PanelCommand::Expand));
    }
    if pools(kind) {
        commands.extend(cults::armory::kind_menus(kind));
    }
    if augments(kind) {
        commands.extend(cults::altar::menus(kind));
    }
    commands.extend(menu_builds(kind));
    if let Some(research) = research_of(kind) {
        for &tech in research.techs {
            commands.push(PanelCommand::Research(tech));
        }
    }
    let toggles = (grid(kind).into_iter().flatten()).filter_map(|command| match command {
        PanelCommand::Toggle { lays, .. } => Some(PanelCommand::Toggle { lays, on: false }),
        PanelCommand::PhaseAnchor => Some(PanelCommand::PhaseShift),
        PanelCommand::Payload { .. } => Some(PanelCommand::Payload { blight: false }),
        _ => None,
    });
    commands.extend(toggles.collect::<Vec<_>>());
    commands.sort_unstable();
    commands.dedup();
    commands
}

/// Whether objects of type `ty` (a kind: a finished one) offer `command`. An unfinished building, in a group of its
/// own, offers its Cancel (`factions/colonists/economy.md > Beacon Deployment > While transforming: only Cancel`,
/// [`TRANSFORMING_GRID`]; a site, its Cancel Construction, [`SITE_GRID`]: the type doesn't say which, the panel shows
/// the one it is), and nothing else but its C if it will produce or release units. A finished one offers what its grid
/// has ([`grid`]), and a conditional command only when the type can (`> BasicCombatUnitInterfaceState`: Reverse with
/// the UnitBase's CanReverse, AttackGround with the AttackType's CanTargetGround). A constructor offers its own
/// buildings (its `Constructs` list), from its Place slot too if it has one (the Deployment Center's E:
/// `super::place_slot`), and its Cancels, a Beacon the buildings of its Constructs List; a building or a unit that
/// isn't in the game is offered by no one. A build menu is offered while it shows something: the Deployment Center's W,
/// Advanced Construction, opens on its greyed buildings, none of which it constructs yet, as the Beacon's Warp In
/// (Advanced) opens, on its unavailable buildings. A type whose DefaultState opens the EjectMenu, the Tunnel, offers
/// its tiles, and one that opens the ExpandMenu, the Tunnel, the expansions in the game (`sc_sim::defs::EXPAND_MENU`),
/// each a type a Tunnel builds (`StructureDef::expansion`). A pool building offers its KindMenus' trainings and
/// Releases, an Altar its AugmentMenus' tiles, orders and Releases. A worker offers the Build its grid has (the
/// Agent's) and those of the build menus it opens (the Recruit's Construct menus: [`menu_builds`]). A research
/// structure offers the Research of each technology it researches (`StructureDef::research`), its keys showing their
/// line's next level, and the same in progress. A unit with tanks offers each tank's toggle both ways, its key showing
/// the way a press switches it (`PanelCommand::Toggle`); one with a Phase Anchor offers its Phase Shift.
pub fn offers(ty: impl Into<GroupType>, command: PanelCommand) -> bool {
    let GroupType { kind, unfinished } = ty.into();
    if unfinished {
        return unfinished_offers(kind, command);
    }
    match command {
        PanelCommand::Construct(building) | PanelCommand::PlaceReady(building) => {
            return construction::recipe(kind, building).is_some();
        }
        PanelCommand::Place(building) => {
            return place_slot(kind).is_some() && construction::recipe(kind, building).is_some();
        }
        PanelCommand::CancelConstruction | PanelCommand::CancelReady => return constructs(kind),
        PanelCommand::BuildMenu(menu) => {
            return grid(kind).contains(&Some(command)) && menu_grid(kind, menu).iter().any(Option::is_some);
        }
        PanelCommand::WarpIn(building) => return transform::warp_in_recipe(kind, building).is_some(),
        PanelCommand::Eject(unit) => return ejects(kind) && syndicate::eject_menu::kinds().contains(&unit),
        PanelCommand::Expand(building) => {
            return expands(kind) && syndicate::expand_menu::kinds().any(|kind| kind == building);
        }
        PanelCommand::Planned(_) | PanelCommand::CancelTransform => return false,
        PanelCommand::CancelUpgrade => return upgrades(kind),
        PanelCommand::TrainFrom(..) | PanelCommand::Release(_) => {
            return pools(kind) && cults::armory::kind_menus(kind).any(|entry| entry == command);
        }
        PanelCommand::AugmentState(..) | PanelCommand::Augment(..) | PanelCommand::ReleaseOf(..) => {
            return augments(kind) && cults::altar::menus(kind).any(|entry| entry == command);
        }
        PanelCommand::Build(_) if menu_builds(kind).any(|build| build == command) => return true,
        PanelCommand::Research(tech) => {
            return research_of(kind).is_some_and(|research| research.offers(tech));
        }
        PanelCommand::Toggle { lays, on: false } => {
            return grid(kind).contains(&Some(PanelCommand::Toggle { lays, on: true }));
        }
        PanelCommand::PhaseShift => return grid(kind).contains(&Some(PanelCommand::PhaseAnchor)),
        PanelCommand::Payload { blight: false } => {
            return grid(kind).contains(&Some(PanelCommand::Payload { blight: true }));
        }
        _ => {}
    }
    if !grid(kind).contains(&Some(command)) {
        return false;
    }
    let unit = kind.def().unit.as_ref();
    match command {
        // A base with CanReverse whose movement model backs up in the sim (`UnitDef::can_reverse`: a
        // TrackedVehicle too).
        PanelCommand::Reverse => unit.is_some_and(|unit| unit.can_reverse()),
        // Any of its weapons that can (`systems/mechanics/multiple_weapons.md > Rules`).
        PanelCommand::AttackGround => unit.is_some() && sc_sim::combat::weapons_of(kind).targets_ground(),
        _ => true,
    }
}

/// The Builds of the build menus objects of `kind` open, in their slots' order: a Recruit's Construct menus' buildings
/// in the game. None for another type: the Deployment Center's menus construct, a Beacon's warp in.
fn menu_builds(kind: sc_sim::ObjectKind) -> impl Iterator<Item = PanelCommand> {
    let opens = grid(kind);
    BuildMenu::ALL
        .into_iter()
        .filter(move |&menu| opens.contains(&Some(PanelCommand::BuildMenu(menu))))
        .flat_map(move |menu| menu_grid(kind, menu).into_iter().flatten())
        .filter(|command| matches!(command, PanelCommand::Build(_)))
}

/// What objects of `kind` research (`StructureDef::research`): the Temple's technologies. `None` for a type
/// that researches nothing.
fn research_of(kind: sc_sim::ObjectKind) -> Option<&'static ResearchDef> {
    kind.def().structure.as_ref()?.research.as_ref()
}

/// Whether objects of `kind` upgrade in place (`StructureDef::upgrade`): their X may cancel it.
fn upgrades(kind: sc_sim::ObjectKind) -> bool {
    kind.def().structure.as_ref().is_some_and(|s| s.upgrade.is_some())
}

/// Whether objects of `kind` open the EjectMenu: the Tunnel.
fn ejects(kind: sc_sim::ObjectKind) -> bool {
    grid(kind).contains(&Some(PanelCommand::EjectMenu))
}

/// Whether objects of `kind` open the ExpandMenu: the Tunnel.
fn expands(kind: sc_sim::ObjectKind) -> bool {
    grid(kind).contains(&Some(PanelCommand::ExpandMenu))
}

/// Whether objects of `kind` open the KindMenus: the pool buildings, the Armory.
fn pools(kind: sc_sim::ObjectKind) -> bool {
    grid(kind).contains(&Some(PanelCommand::KindMenu(RecruitKind::Plain)))
}

/// Whether objects of `kind` open the AugmentMenus: the Altar.
fn augments(kind: sc_sim::ObjectKind) -> bool {
    grid(kind)
        .iter()
        .flatten()
        .any(|command| matches!(command, PanelCommand::AugmentMenu(_)))
}
