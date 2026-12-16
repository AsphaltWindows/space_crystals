//! Each def part's commands on a kind's panel: one declaration per part ([`Part`], listed in [`PARTS`]), which adds
//! the commands the part brings, each in its slot (`CommandSlot::all` order), to the panel of a kind whose def has the
//! part. A command's availability and its click are its row's (`super::super::commands::table`, `PanelCommand::row`),
//! so a part declares only its commands and their slots. A kind's panel is its base's grid
//! ([`super::InterfaceTemplate::grid`]), then its parts' commands, then the exceptions of its module
//! ([`super::PanelTemplate::slots`]).

use sc_sim::combat::mines;
use sc_sim::defs::{DropOff, DropOffChoice, ExitRule, OnSelfEffect, OnUnitEffect, SpellDef, StructureDef, UnitDef};
use sc_sim::{AreaAbility, ObjectKind, RecruitKind, construction, holding};
use sc_sim::{aircraft, mirage, supply_run, surge, tether, toggle, vehicle_deploy};

use super::{gdo, syndicate};
use crate::command_ui::interface::{BuildMenu, PanelCommand};

/// A panel's 12 slots, row by row from the top left (`CommandSlot::all`).
pub type Grid = [Option<PanelCommand>; 12];

/// One def part's declaration: puts the commands the part brings into the panel of `kind`, if its def has the part.
pub type Part = fn(ObjectKind, &mut Grid);

/// Every part that brings commands, in the order they are put in: a later part's command takes a slot an earlier one
/// filled (the builder's Assist the worker's drop-off, [`builds`]).
pub const PARTS: [Part; 31] = [
    riot_shield,
    payload,
    conversion,
    shroud,
    target_lock,
    last_resort,
    casts,
    casts_on,
    anchor,
    casts_self,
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
    relaying,
    hold,
    paradrop,
    supply_run,
    constructs,
    drop_off,
    door,
    staff,
    research,
];

const Q: usize = 0;
const W: usize = 1;
const E: usize = 2;
const R: usize = 3;
const S: usize = 5;
const D: usize = 6;
const A: usize = 4;
const F: usize = 7;
const C: usize = 10;
const X: usize = 9;
const V: usize = 11;

fn unit(kind: ObjectKind) -> Option<&'static UnitDef> {
    kind.def().unit.as_ref()
}

fn structure(kind: ObjectKind) -> Option<&'static StructureDef> {
    kind.def().structure.as_ref()
}

/// `factions/gdo/units/peacekeeper.md > Riot Shield > Two unit types`: the command that turns it, in R
/// (`factions/gdo/units/peacekeeper.md > Riot Shield > Hotkey`).
fn riot_shield(kind: ObjectKind, grid: &mut Grid) {
    let per_form = |toggle: &sc_sim::defs::ModeToggleDef| toggle.command == sc_sim::defs::ToggleCommand::PerForm;
    if let Some(shield) = unit(kind).and_then(|unit| unit.mode_toggle).filter(per_form) {
        grid[R] = Some(match kind == shield.forms[1] {
            true => PanelCommand::LowerShield,
            false => PanelCommand::RaiseShield,
        });
    }
}

/// A unit with the payloads (`sc_sim::blight::payloads_of`), the Hand of Heaven: its toggle in R, switching to Blight,
/// which its key turns about (`factions/cults/units/hand_of_heaven.md > Payloads: Smite and Blight`).
fn payload(kind: ObjectKind, grid: &mut Grid) {
    if sc_sim::blight::payloads_of(kind).is_some() {
        grid[R] = Some(PanelCommand::Payload { blight: true });
    }
}

/// A unit with another form, a Legionnaire: the Convert to that form in R
/// (`factions/colonists/units/legionnaire_sabre.md > ObjectInterfaceState`).
fn conversion(kind: ObjectKind, grid: &mut Grid) {
    if let Some(other) = toggle::converts_to(kind) {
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

/// `sc_sim::defs::UnitDef::suicide_charge`, the Seeker's and the Sparrow's Last Resort, in F
/// (`factions/cults/units/seeker.md > Placeholder stats`, `factions/cults/units/sparrow.md > Placeholder stats`).
fn last_resort(kind: ObjectKind, grid: &mut Grid) {
    if unit(kind).and_then(|unit| unit.suicide_charge).is_some() {
        grid[F] = Some(PanelCommand::LastResort);
    }
}

/// A type's casts of its area abilities: a unit's spells (`sc_sim::defs::SpellDef::Cast`), the Prayer-mobile's Inspire
/// in R and Suppress in F (`factions/cults/units/prayer_mobile.md > Placeholder stats`); and a structure's abilities
/// (`sc_sim::defs::StructureDef::abilities`), the Radar Station's Scan in Q (`factions/gdo/structures/radar_station.md >
/// Placeholder stats`) and the Shrine's Perseverance and Empowerment in Q and W (`factions/cults/structures/shrine.md
/// > Placeholder stats`).
fn casts(kind: ObjectKind, grid: &mut Grid) {
    let spells = unit(kind).map_or(&[][..], |unit| unit.spells);
    let abilities = structure(kind).and_then(|structure| structure.abilities).unwrap_or(&[]);
    for ability in spells
        .iter()
        .filter_map(SpellDef::cast)
        .chain(abilities.iter().copied())
    {
        let slot = match ability {
            AreaAbility::Inspire => R,
            AreaAbility::Suppress => F,
            AreaAbility::Scan | AreaAbility::Perseverance => Q,
            AreaAbility::Empowerment => W,
            AreaAbility::SonicGrenade | AreaAbility::EmpGrenade => R,
        };
        grid[slot] = Some(PanelCommand::Cast(ability));
    }
}

/// A unit's targeted casts on a unit (`sc_sim::defs::SpellDef::OnUnit`): the Transporter's Transport in F
/// (`factions/colonists/units/transporter.md > Placeholder stats`), the Shield Battery's Overcharge in R and Stasis
/// Shield in F (`factions/colonists/units/shield_battery.md > Placeholder stats`), the Psion's Disable in R
/// (`factions/colonists/units/psion.md > Placeholder stats`).
fn casts_on(kind: ObjectKind, grid: &mut Grid) {
    let spells = unit(kind).map_or(&[][..], |unit| unit.spells);
    for (effect, slot) in [
        (OnUnitEffect::Transport, F),
        (OnUnitEffect::Overcharge, R),
        (OnUnitEffect::Stasis, F),
        (OnUnitEffect::Disable, R),
    ] {
        if spells.iter().any(|spell| spell.on_unit(effect).is_some()) {
            grid[slot] = Some(PanelCommand::CastOn(effect));
        }
    }
}

/// A unit's anchor (`sc_sim::defs::SpellDef::Anchor`): the Psion's Phase Anchor in F, which becomes its Phase Shift while
/// the anchor flies ([`Conditions::key`]; `factions/colonists/units/psion.md > Placeholder stats`).
fn anchor(kind: ObjectKind, grid: &mut Grid) {
    let spells = unit(kind).map_or(&[][..], |unit| unit.spells);
    if spells.iter().any(|spell| spell.anchor().is_some()) {
        grid[F] = Some(PanelCommand::PhaseAnchor);
    }
}

/// A unit's casts on itself (`sc_sim::defs::SpellDef::OnSelf`): the Psion's Preservation in D
/// (`factions/colonists/units/psion.md > Placeholder stats`); Refract in R, the Assault Bike's, the Specter's, the
/// Phantom's and the Shadebringer's (`factions/syndicate/units/assault_bike.md > ObjectInterfaceState`,
/// `factions/syndicate/units/specter.md > Panel`, `factions/syndicate/units/phantom.md > ObjectInterfaceState`,
/// `factions/syndicate/units/shadebringer.md > ObjectInterfaceState`),
/// beside the D that stays their Attack Ground (greyed on the Phantom, whose laser can't target the ground).
fn casts_self(kind: ObjectKind, grid: &mut Grid) {
    let spells = unit(kind).map_or(&[][..], |unit| unit.spells);
    for (effect, slot) in [(OnSelfEffect::Stasis, D), (OnSelfEffect::Refract, R)] {
        if spells.iter().any(|spell| spell.on_self(effect).is_some()) {
            grid[slot] = Some(PanelCommand::CastSelf(effect));
        }
    }
}

/// A stock of an item the unit uses from R, bought from F (`sc_sim::defs::UnitDef::stock`): a leashed item's, the Drone
/// Operator's Launch Drone and Build Drone ([`gdo::drone_operator`]); a mine's (`sc_sim::combat::mines::carried`), the
/// Twister's Lay Mine and Buy Mine (`factions/gdo/units/twister.md > Mines`). Cancel Purchase in V, shown while a
/// purchase runs (`factions/gdo/units/twister.md > Placeholder stats`,
/// `factions/gdo/units/drone_operator.md > Placeholder stats`).
fn stock(kind: ObjectKind, grid: &mut Grid) {
    let Some(stock) = unit(kind).and_then(|unit| unit.stock) else {
        return;
    };
    let used = if tether::def_of(stock.item).is_some() {
        PanelCommand::Launch
    } else if mines::carried(kind).is_some() {
        PanelCommand::LayMine
    } else {
        return;
    };
    grid[gdo::drone_operator::LAUNCH_SLOT] = Some(used);
    grid[gdo::drone_operator::BUY_SLOT] = Some(PanelCommand::Buy(stock.item));
    grid[gdo::drone_operator::CANCEL_SLOT] = Some(PanelCommand::CancelPurchase);
}

/// An aircraft with ammo (`sc_sim::aircraft::def_of`), the Hornet and the Specter: Return to Base in F
/// (`factions/gdo/units/hornet.md > AttackAttributes`, `factions/syndicate/units/specter.md > Placeholder stats`).
fn ammo(kind: ObjectKind, grid: &mut Grid) {
    if aircraft::def_of(kind).is_some() {
        grid[F] = Some(PanelCommand::ReturnToBase);
    }
}

/// A type that deploys into another (`sc_sim::defs::UnitDef::vehicle_deploy`), the Artillery Rig: its Deploy or
/// Undeploy ([`gdo::artillery_rig`]). A targeted deploy (the Prospector's, at a site) enters placement instead
/// (`PanelCommand::DeployAt`), in the same slot.
fn vehicle_deploy(kind: ObjectKind, grid: &mut Grid) {
    if let Some(deploy) = vehicle_deploy::def_of(kind) {
        grid[gdo::artillery_rig::DEPLOY_SLOT] = Some(if deploy.targeted {
            PanelCommand::DeployAt(deploy.into)
        } else {
            PanelCommand::VehicleDeploy(deploy.into)
        });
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

/// A unit's tank's toggles (`sc_sim::defs::UnitDef::tank`), the Shadebringer's: each toggle in its slot, switching
/// it on, which its key turns about ([`syndicate::shadebringer::slot`]).
fn tanks(kind: ObjectKind, grid: &mut Grid) {
    let toggles = unit(kind).and_then(|unit| unit.tank.as_ref());
    for def in toggles.map_or(&[][..], |tank| tank.toggles) {
        let toggle = PanelCommand::Toggle {
            lays: def.lays,
            on: true,
        };
        grid[syndicate::shadebringer::slot(def.lays)] = Some(toggle);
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

/// A unit that builds (`sc_sim::defs::UnitDef::builds`): one building's Build in W, the Agent's Tunnel
/// (`factions/syndicate/units/agent.md > Agent ObjectInterfaceState`); several, the Basic and the Advanced Construct
/// menus in W and E (`factions/cults/units/recruit.md > Recruit ObjectInterfaceState`); and a group that shares its
/// builds (`sc_sim::defs::UnitDef::shares_builds`, the Recruits'), Assist Construction in S, over the drop-off.
fn builds(kind: ObjectKind, grid: &mut Grid) {
    let Some(unit) = unit(kind) else {
        return;
    };
    match unit.builds {
        [] => {}
        &[building] => grid[W] = Some(PanelCommand::Build(building)),
        [..] => {
            grid[W] = Some(PanelCommand::BuildMenu(BuildMenu::Basic));
            grid[E] = Some(PanelCommand::BuildMenu(BuildMenu::Advanced));
        }
    }
    if unit.shares_builds {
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

/// `sc_sim::defs::UnitDef::relaying`, the deployed Laser Battery's: Relay in C and Stop Relaying in V, which shows only
/// while it relays (`factions/syndicate/units/laser_battery.md > Relay (ability, deployed only) > While relaying`).
fn relaying(kind: ObjectKind, grid: &mut Grid) {
    if unit(kind).is_some_and(|unit| unit.relaying.is_some()) {
        grid[C] = Some(PanelCommand::Relay);
        grid[V] = Some(PanelCommand::StopRelaying);
    }
}

/// A carrier's hold (`sc_sim::defs::UnitDef::carries`): Unload All in F (`factions/cults/units/pilgrim.md >
/// Carrying`), at a point for a Supply Chopper's (`factions/gdo/units/supply_chopper.md >
/// ObjectInterfaceState[SupplyChopper]`), Launch Talons in its place for a Hangar carrier's, the hold's only way out
/// (`factions/colonists/units/carrier.md > Placeholder stats`; `sc_sim::carry::hangar`); and a glider's Hold Position
/// in E, which a unit that never stops needs (`sc_sim::defs::UnitDef::glides`).
fn hold(kind: ObjectKind, grid: &mut Grid) {
    let Some(unit) = unit(kind) else { return };
    if let Some(carries) = &unit.carries {
        grid[F] = Some(
            match (
                unit.supply_chopper.is_some(),
                kind.def().hold.is_some_and(|hold| hold.fire.is_some()),
            ) {
                _ if sc_sim::carry::hangar(carries) => PanelCommand::LaunchTalons,
                (true, _) => PanelCommand::UnloadAllAt,
                // A vehicle that holds its passengers (`sc_sim::defs::HoldDef`), the Bastion: Eject All, as the Garrison's
                // (`factions/cults/units/bastion.md > Garrisoning > Leaving`).
                (false, true) => PanelCommand::EjectAll,
                (false, false) => PanelCommand::UnloadAll,
            },
        );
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

/// A constructor of one building (`sc_sim::defs::StructureDef::constructs`): its Construct in Q, which its state turns
/// into its Place and its Cancels (`super::state_grid`): the Extraction Facility's plate (`factions/gdo/economy.md >
/// ExtractionFacility > ObjectInterfaceState[ExtractionFacility]`), the Defense System's Missile Turret
/// (`factions/gdo/structures/defense_system.md > Placeholder stats`). A constructor of several, the Deployment Center,
/// has its build menus instead ([`super::InterfaceTemplate::DeploymentCenter`]).
fn constructs(kind: ObjectKind, grid: &mut Grid) {
    if let [recipe] = construction::recipes(kind) {
        grid[Q] = Some(PanelCommand::Construct(recipe.kind));
    }
}

/// A drop-off that takes loads anywhere at it (`sc_sim::defs::DropOff::Anywhere`), the Egress Node's: Select Returning
/// Drones in F (`factions/colonists/economy.md > Egress Node > Egress Node ObjectInterfaceState`).
fn drop_off(kind: ObjectKind, grid: &mut Grid) {
    if structure(kind).is_some_and(|structure| structure.drop_off == Some(DropOff::Anywhere)) {
        grid[F] = Some(PanelCommand::SelectReturningDrones);
    }
}

/// A hold whose one door lets everyone out at once (`sc_sim::defs::ExitRule::AtOnce`), the Garrison's: Eject All in A,
/// the slot a pool building has it in (`factions/cults/structures/garrison.md > Placeholder stats > Panel`).
fn door(kind: ObjectKind, grid: &mut Grid) {
    let exit = (kind.def().doors()).map(|holds| holds.exit);
    if matches!(exit, Some(ExitRule::AtOnce(_))) {
        grid[A] = Some(PanelCommand::EjectAll);
    }
}

/// A structure its units staff (`sc_sim::holding::staffed`), the Temple and the Shrine: the release of one Recruit of
/// each kind in A, S, D and F, in the kind buttons' order, and Eject All in V (`factions/cults/structures/README.md >
/// Choosing Recruits, Release and Eject All`).
fn staff(kind: ObjectKind, grid: &mut Grid) {
    if holding::staffed(kind) {
        let kinds = [
            RecruitKind::Plain,
            RecruitKind::Constitution,
            RecruitKind::Metabolism,
            RecruitKind::Both,
        ];
        for (slot, recruit) in [A, S, D, F].into_iter().zip(kinds) {
            grid[slot] = Some(PanelCommand::ReleaseOne(recruit));
        }
        grid[V] = Some(PanelCommand::EjectAll);
    }
}

/// A structure that researches (`sc_sim::defs::StructureDef::research`), the Temple: each line's key in Q, W and on,
/// holding the line's first level, which the panel shows as its next (`super::super::Conditions::key`), and Cancel
/// Production in X, which takes the last research off the queue (`factions/cults/structures/temple.md > Placeholder
/// stats`).
fn research(kind: ObjectKind, grid: &mut Grid) {
    let Some(research) = structure(kind).and_then(|structure| structure.research.as_ref()) else {
        return;
    };
    let first_levels = research.techs.iter().filter(|tech| tech.def().requires.is_none());
    for (slot, &tech) in first_levels.enumerate() {
        grid[slot] = Some(PanelCommand::Research(tech));
    }
    grid[X] = Some(PanelCommand::CancelProduction);
}
