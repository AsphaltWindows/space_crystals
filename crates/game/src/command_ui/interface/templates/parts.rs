//! Each def part's commands on a kind's panel: one declaration per part ([`Part`], listed in [`PARTS`]), which adds
//! the commands the part brings, each in its slot (`CommandSlot::all` order), to the panel of a kind whose def has the
//! part. A command's availability and its click are its row's (`super::super::commands::table`, `PanelCommand::row`),
//! so a part declares only its commands and their slots. A kind's panel is its base's grid
//! ([`super::InterfaceTemplate::grid`]), then its parts' commands, then the exceptions of its module
//! ([`super::PanelTemplate::slots`]).

use sc_sim::defs::{DropOffChoice, SpellDef, UnitDef};
use sc_sim::{AreaAbility, ObjectKind};
use sc_sim::{aircraft, conversion, mirage, supply_run, surge, tether, vehicle_deploy};

use super::{gdo, syndicate};
use crate::command_ui::interface::{BuildMenu, PanelCommand};

/// A panel's 12 slots, row by row from the top left (`CommandSlot::all`).
pub type Grid = [Option<PanelCommand>; 12];

/// One def part's declaration: puts the commands the part brings into the panel of `kind`, if its def has the part.
pub type Part = fn(ObjectKind, &mut Grid);

/// Every part that brings commands, in the order they are put in: a later part's command takes a slot an earlier one
/// filled (the builder's Assist the worker's drop-off, [`builds`]).
pub const PARTS: [Part; 20] = [
    riot_shield,
    conversion,
    shroud,
    target_lock,
    casts,
    stock,
    ammo,
    vehicle_deploy,
    surge,
    mirage,
    tanks,
    supply_tower,
    deploy,
    worker,
    builds,
    repairs,
    thrust,
    hold,
    paradrop,
    supply_run,
];

const W: usize = 1;
const E: usize = 2;
const R: usize = 3;
const S: usize = 5;
const D: usize = 6;
const F: usize = 7;

fn unit(kind: ObjectKind) -> Option<&'static UnitDef> {
    kind.def().unit.as_ref()
}

/// `factions/gdo/units/peacekeeper.md > Riot Shield > Two unit types`: the command that turns it, in R
/// (`factions/gdo/units/peacekeeper.md > Riot Shield > Hotkey`).
fn riot_shield(kind: ObjectKind, grid: &mut Grid) {
    if let Some(shield) = unit(kind).and_then(|unit| unit.riot_shield) {
        grid[R] = Some(match kind == shield.raised {
            true => PanelCommand::LowerShield,
            false => PanelCommand::RaiseShield,
        });
    }
}

/// A unit with another form, a Legionnaire: the Convert to that form in R
/// (`factions/colonists/units/sabre_legionnaire.md > ObjectInterfaceState`).
fn conversion(kind: ObjectKind, grid: &mut Grid) {
    if let Some(other) = conversion::converts_to(kind) {
        grid[R] = Some(PanelCommand::Convert(other));
    }
}

/// `sc_sim::defs::UnitDef::shroud`, the Disciple's: the spell in R (`factions/cults/units/disciple.md > Placeholder
/// stats`).
fn shroud(kind: ObjectKind, grid: &mut Grid) {
    if unit(kind).and_then(|unit| unit.shroud()).is_some() {
        grid[R] = Some(PanelCommand::Shroud);
    }
}

/// `sc_sim::defs::UnitDef::target_lock`, the Rocketman's, in R (`factions/gdo/units/rocketman.md > Placeholder stats`).
fn target_lock(kind: ObjectKind, grid: &mut Grid) {
    if unit(kind).and_then(|unit| unit.target_lock).is_some() {
        grid[R] = Some(PanelCommand::TargetLock);
    }
}

/// A unit's casts of its area abilities (`sc_sim::defs::SpellDef::Cast`), the Prayer-mobile's: Inspire in R and
/// Suppress in F (`factions/cults/units/prayer_mobile.md > Placeholder stats`). A structure's are in its own grid (the
/// Shrine's, the Radar Station's).
fn casts(kind: ObjectKind, grid: &mut Grid) {
    let spells = unit(kind).map_or(&[][..], |unit| unit.spells);
    for ability in spells.iter().filter_map(SpellDef::cast) {
        let slot = match ability {
            AreaAbility::Inspire => R,
            AreaAbility::Suppress => F,
            AreaAbility::HealthRegeneration | AreaAbility::EnergyRegeneration | AreaAbility::Scan => continue,
        };
        grid[slot] = Some(PanelCommand::Cast(ability));
    }
}

/// A stock whose item is on a leash (`sc_sim::defs::UnitDef::stock`, `sc_sim::defs::UnitDef::tether`), the Drone
/// Operator's: Launch Drone and Build Drone ([`gdo::drone_operator`]).
fn stock(kind: ObjectKind, grid: &mut Grid) {
    let stock = unit(kind).and_then(|unit| unit.stock);
    if let Some(stock) = stock.filter(|stock| tether::def_of(stock.item).is_some()) {
        grid[gdo::drone_operator::LAUNCH_SLOT] = Some(PanelCommand::Launch);
        grid[gdo::drone_operator::BUY_SLOT] = Some(PanelCommand::Buy(stock.item));
    }
}

/// An aircraft with ammo (`sc_sim::aircraft::def_of`), the Hornet: Return to Base in F (`factions/gdo/units/hornet.md
/// > AttackAttributes`, `systems/mechanics/aircraft_landing.md > Assigned base`).
fn ammo(kind: ObjectKind, grid: &mut Grid) {
    if aircraft::def_of(kind).is_some() {
        grid[F] = Some(PanelCommand::ReturnToBase);
    }
}

/// A type that deploys into another (`sc_sim::defs::UnitDef::vehicle_deploy`), the Artillery Rig: its Deploy or
/// Undeploy ([`gdo::artillery_rig`]).
fn vehicle_deploy(kind: ObjectKind, grid: &mut Grid) {
    if let Some(deploy) = vehicle_deploy::def_of(kind) {
        grid[gdo::artillery_rig::DEPLOY_SLOT] = Some(PanelCommand::VehicleDeploy(deploy.into));
    }
}

/// An attack with surges (`sc_sim::surge::of_kind`), the Laser Battery's: Amplify in F
/// (`factions/syndicate/units/laser_battery.md > Amplify (ability)`), beside R's Deploy or Undeploy.
fn surge(kind: ObjectKind, grid: &mut Grid) {
    if surge::of_kind(kind).is_some() {
        grid[F] = Some(PanelCommand::Amplify);
    }
}

/// `sc_sim::mirage::def_of`, the Disciple's: Mirage in F (`factions/cults/units/disciple.md > Placeholder stats`).
fn mirage(kind: ObjectKind, grid: &mut Grid) {
    if mirage::def_of(kind).is_some() {
        grid[F] = Some(PanelCommand::Mirage);
    }
}

/// A unit's tanks (`sc_sim::defs::UnitDef::tanks`), the Shadebringer's: each tank's toggle in its slot, switching it
/// on, which its key turns about ([`syndicate::shadebringer::slot`]).
fn tanks(kind: ObjectKind, grid: &mut Grid) {
    for tank in unit(kind).map_or(&[][..], |unit| unit.tanks) {
        let toggle = PanelCommand::Toggle {
            lays: tank.lays,
            on: true,
        };
        grid[syndicate::shadebringer::slot(tank.lays)] = Some(toggle);
    }
}

/// A Supply Tower (`sc_sim::supply_run::tower_def`): Schedule Deliveries ([`gdo::supply_tower`]).
fn supply_tower(kind: ObjectKind, grid: &mut Grid) {
    if supply_run::tower_def(kind).is_some() {
        grid[gdo::supply_tower::SCHEDULE_SLOT] = Some(PanelCommand::ScheduleDeliveries);
    }
}

/// A unit that deploys into a building (`sc_sim::defs::UnitDef::deploy`), the Drone: Deploy in W
/// (`factions/colonists/units/drone.md > Drone ObjectInterfaceState`).
fn deploy(kind: ObjectKind, grid: &mut Grid) {
    if unit(kind).is_some_and(|unit| unit.deploy.is_some()) {
        grid[W] = Some(PanelCommand::Deploy);
    }
}

/// A worker (`sc_sim::defs::UnitDef::worker`): its drop-off in S, as its def chooses one
/// (`sc_sim::defs::DropOffChoice`): the Drone's Set Drop-off (`factions/colonists/units/drone.md > Drone
/// ObjectInterfaceState`), the Agent's Drop Off (`factions/syndicate/units/agent.md > Agent ObjectInterfaceState`).
fn worker(kind: ObjectKind, grid: &mut Grid) {
    if let Some(worker) = unit(kind).and_then(|unit| unit.worker.as_ref()) {
        grid[S] = Some(match worker.drop_off {
            DropOffChoice::Assigned => PanelCommand::SetDropOff,
            DropOffChoice::EachReturn(_) => PanelCommand::DropOff,
        });
    }
}

/// A worker that builds (`sc_sim::defs::WorkerDef::builds`): one building's Build in W, the Agent's Tunnel
/// (`factions/syndicate/units/agent.md > Agent ObjectInterfaceState`); several, the Basic and the Advanced Construct
/// menus in W and E (`factions/cults/units/recruit.md > Recruit ObjectInterfaceState`); and a group that shares its
/// builds (`sc_sim::defs::WorkerDef::shares_builds`, the Recruits'), Assist Construction in S, over the drop-off.
fn builds(kind: ObjectKind, grid: &mut Grid) {
    let Some(worker) = unit(kind).and_then(|unit| unit.worker.as_ref()) else {
        return;
    };
    match worker.builds {
        [] => {}
        &[building] => grid[W] = Some(PanelCommand::Build(building)),
        [..] => {
            grid[W] = Some(PanelCommand::BuildMenu(BuildMenu::Basic));
            grid[E] = Some(PanelCommand::BuildMenu(BuildMenu::Advanced));
        }
    }
    if worker.shares_builds {
        grid[S] = Some(PanelCommand::Assist);
    }
}

/// `sc_sim::defs::UnitDef::repairs`: Repair in D (`factions/syndicate/units/agent.md > Agent ObjectInterfaceState`).
fn repairs(kind: ObjectKind, grid: &mut Grid) {
    if unit(kind).is_some_and(|unit| unit.repairs.is_some()) {
        grid[D] = Some(PanelCommand::Repair);
    }
}

/// `sc_sim::defs::UnitDef::thrust`, the Prism's: Thrust in R (`factions/syndicate/units/prism.md > Panel`).
fn thrust(kind: ObjectKind, grid: &mut Grid) {
    if unit(kind).is_some_and(|unit| unit.thrust.is_some()) {
        grid[R] = Some(PanelCommand::Thrust);
    }
}

/// A carrier's hold (`sc_sim::defs::UnitDef::carries`): Unload All in F (`factions/cults/units/pilgrim.md >
/// Carrying`), at a point for a Supply Chopper's (`factions/gdo/units/supply_chopper.md >
/// ObjectInterfaceState[SupplyChopper]`); and a glider's Hold Position in E, which a unit that never stops needs
/// (`sc_sim::defs::UnitDef::glides`).
fn hold(kind: ObjectKind, grid: &mut Grid) {
    let Some(unit) = unit(kind) else { return };
    if unit.carries.is_some() {
        grid[F] = Some(match unit.supply_chopper.is_some() {
            true => PanelCommand::UnloadAllAt,
            false => PanelCommand::UnloadAll,
        });
    }
    if unit.glides() {
        grid[E] = Some(PanelCommand::HoldPosition);
    }
}

/// A hold that paradrops (`sc_sim::defs::CarrierDef::paradrop`), the Pilgrim's: Drop in R (`factions/cults/units/
/// pilgrim.md > Carrying`).
fn paradrop(kind: ObjectKind, grid: &mut Grid) {
    if unit(kind)
        .and_then(|unit| unit.carries.as_ref())
        .is_some_and(|hold| hold.paradrop.is_some())
    {
        grid[R] = Some(PanelCommand::Drop);
    }
}

/// A Supply Chopper's supply run (`sc_sim::defs::UnitDef::supply_chopper`): Pick Up Supplies in R, Drop Off Supplies
/// in S and Attach to Tower in D (`factions/gdo/units/supply_chopper.md > ObjectInterfaceState[SupplyChopper]`).
fn supply_run(kind: ObjectKind, grid: &mut Grid) {
    if unit(kind).is_some_and(|unit| unit.supply_chopper.is_some()) {
        grid[R] = Some(PanelCommand::PickUpSupplies);
        grid[S] = Some(PanelCommand::DropOffSupplies);
        grid[D] = Some(PanelCommand::AttachToTower);
    }
}
