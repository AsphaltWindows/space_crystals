//! Every fact about a panel command in one row of one table ([`PanelCommand::row`]): its label and name, how it flows
//! (whether it awaits a target, goes to one instance alone, is queued by Shift), what a press gives the sim and the
//! building it makes. The methods of `names.rs`, `flow.rs` and `sim.rs` read it. A new command adds its row here.

use sc_sim::defs::{OnSelfEffect, OnUnitEffect, PatchKind};
use sc_sim::{
    Ability, AbilityArea, AreaAbility, AugmentOrder, ConstructionCommand, HoldCommand, ObjectKind, OrderKind,
    ProductionCommand, RecruitKind, Tech, TunnelCommand, UpgradeCommand, underground, vehicle_deploy,
};

use super::super::{BuildMenu, Planned};
use super::PanelCommand;
use crate::kinds::short_label;

/// What a press of a command gives the sim.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(super) enum Gives {
    /// Nothing: the command isn't in the game yet (`PanelCommand::Planned`).
    Nothing,
    /// Nothing at the press itself: the client's state changes, or awaits the target whose click gives the command.
    Later,
    Order(OrderKind),
    Ability(Ability),
    Production(ProductionCommand),
    Holding(HoldCommand),
    Construction(ConstructionCommand),
    Tunnel(TunnelCommand),
    Upgrade(UpgradeCommand),
}

/// A command's full name ([`PanelCommand::name`]).
#[derive(Copy, Clone, Debug, PartialEq)]
pub(super) enum Name {
    /// The parts, joined.
    Parts([&'static str; 3]),
    /// A planned command's (`Planned::command_name`).
    Planned(Planned),
}

impl Name {
    pub(super) fn text(self) -> String {
        match self {
            Name::Parts(parts) => parts.concat(),
            Name::Planned(planned) => planned.command_name(),
        }
    }
}

impl From<&'static str> for Name {
    fn from(name: &'static str) -> Self {
        Name::Parts([name, "", ""])
    }
}

/// The facts about one command.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(super) struct Row {
    pub label: &'static str,
    pub name: Name,
    pub needs_target: bool,
    pub instance_only: bool,
    pub queues: bool,
    pub gives: Gives,
    pub building: Option<ObjectKind>,
}

impl Row {
    fn new(label: &'static str, name: impl Into<Name>) -> Self {
        Row {
            label,
            name: name.into(),
            needs_target: false,
            instance_only: false,
            queues: false,
            gives: Gives::Later,
            building: None,
        }
    }

    fn target(self) -> Self {
        Row {
            needs_target: true,
            ..self
        }
    }

    fn instance(self) -> Self {
        Row {
            instance_only: true,
            ..self
        }
    }

    fn queues(self) -> Self {
        Row { queues: true, ..self }
    }

    fn gives(self, gives: Gives) -> Self {
        Row { gives, ..self }
    }

    fn building(self, kind: ObjectKind) -> Self {
        Row {
            building: Some(kind),
            ..self
        }
    }
}

/// `verb` and the kind's name, `Train Peacekeeper`.
fn named(verb: &'static str, kind: ObjectKind) -> Name {
    Name::Parts([verb, " ", kind.def().name])
}

/// The verb of a Build of `kind`: the First Aid Tent is set up (`factions/gdo/units/field_engineer.md > Abilities`),
/// every other building built.
fn build_verb(kind: ObjectKind) -> &'static str {
    match kind {
        ObjectKind::FirstAidTent => "Set up",
        _ => "Build",
    }
}

impl PanelCommand {
    /// The command's row: one per variant.
    pub(super) fn row(self) -> Row {
        use Gives::{Construction, Holding, Order, Production, Tunnel, Upgrade};
        use PanelCommand as C;
        match self {
            C::Move => Row::new("Move", "Move").target().queues(),
            C::Reverse => Row::new("Rev.", "Reverse").target().queues(),
            C::Thrust => Row::new("Thrust", "Thrust").target().queues(),
            C::HoldPosition => Row::new("Hold", "Hold Position").queues().gives(Order(OrderKind::Hold)),
            C::Relay => Row::new("Relay", "Relay").target(),
            // The label (`factions/syndicate/units/laser_battery.md > Relay (ability, deployed only)`).
            C::StopRelaying => Row::new("Cancel", "Stop Relaying").gives(Order(OrderKind::Stop)),
            C::Attack => Row::new("Attack", "Attack").target().queues(),
            C::Patrol => Row::new("Patrol", "Patrol").target().queues(),
            C::AttackGround => Row::new("AtkGnd", "Attack Ground").target().queues(),
            C::Stop => Row::new("Stop", "Stop").queues().gives(Order(OrderKind::Stop)),
            C::RaiseShield => {
                Row::new("Raise", "Raise Shield").gives(Gives::Ability(Ability::RiotShield { raise: true }))
            }
            C::LowerShield => {
                Row::new("Lower", "Lower Shield").gives(Gives::Ability(Ability::RiotShield { raise: false }))
            }
            C::Convert(kind) => Row::new("Conv.", named("Convert to", kind)).gives(Gives::Ability(Ability::Convert)),
            C::Train(kind) => {
                Row::new(short_label(kind), named("Train", kind)).gives(Production(ProductionCommand::Train(kind)))
            }
            C::CancelProduction => {
                Row::new("Cancel", "Cancel Production").gives(Production(ProductionCommand::CancelProduction))
            }
            C::SetRallyPoint => Row::new("Rally", "Set Rally Point").target(),
            C::BuildMenu(BuildMenu::Basic) => Row::new("Basic", "Basic Construction").instance(),
            C::BuildMenu(BuildMenu::Advanced) => Row::new("Adv.", "Advanced Construction").instance(),
            C::BuildMenu(BuildMenu::Construct) => Row::new("Constr", "Construct").instance(),
            C::Construct(kind) => Row::new(short_label(kind), named("Build", kind))
                .instance()
                .gives(Construction(ConstructionCommand::Construct(kind)))
                .building(kind),
            C::CancelConstruction => Row::new("Cancel", "Cancel Construction")
                .instance()
                .gives(Construction(ConstructionCommand::CancelConstruction)),
            C::CancelReady => Row::new("Cancel", "Cancel Ready Building")
                .instance()
                .gives(Construction(ConstructionCommand::CancelReady)),
            C::PlaceReady(kind) => Row::new("Place", named("Place", kind)).instance().building(kind),
            C::Place(kind) => Row::new(short_label(kind), named("Place", kind))
                .instance()
                .building(kind),
            C::WarpIn(kind) => Row::new(short_label(kind), named("Warp In", kind))
                .instance()
                .building(kind),
            C::Planned(planned) => Row::new(planned.label(), Name::Planned(planned))
                .instance()
                .gives(Gives::Nothing),
            C::Deploy => Row::new("Deploy", "Deploy").instance().queues(),
            C::CancelTransform => Row::new("Cancel", "Cancel")
                .instance()
                .gives(Construction(ConstructionCommand::CancelTransform)),
            C::SetDropOff => Row::new("Drop", "Set Drop-off Location").target(),
            C::SelectReturningDrones => Row::new("Drones", "Select Returning Drones").instance(),
            C::EjectMenu => Row::new("Eject", "Eject").instance(),
            C::Eject(kind) => Row::new(short_label(kind), named("Eject", kind))
                .instance()
                .gives(Tunnel(TunnelCommand::Eject { kind })),
            C::Build(kind) => Row::new(short_label(kind), named(build_verb(kind), kind))
                .instance()
                .queues()
                .building(kind),
            C::DropOff => Row::new("Drop", "Drop Off Resources").target().queues(),
            C::ExpandMenu => Row::new("Expand", "Expand Tunnel").instance(),
            C::Expand(kind) => Row::new(short_label(kind), named("Build", kind))
                .instance()
                .building(kind),
            C::CancelOperation => Row::new("Cancel", "Cancel Operation")
                .instance()
                .gives(Tunnel(TunnelCommand::Cancel)),
            C::UpgradeTunnel => Row::new("Upgr.", "Upgrade Tunnel")
                .instance()
                .gives(Tunnel(TunnelCommand::Upgrade)),
            C::Upgrade(kind) => Row::new("Upgr.", named("Upgrade to", kind))
                .instance()
                .gives(Upgrade(UpgradeCommand::Start)),
            C::CancelUpgrade => Row::new("Cancel", "Cancel Upgrade")
                .instance()
                .gives(Upgrade(UpgradeCommand::Cancel)),
            C::KindMenu(kind) => Row::new(kind_label(kind), Name::Parts([kind.name(), " Recruits", ""])).instance(),
            C::TrainFrom(kind, from) => Row::new(short_label(kind), named("Train", kind))
                .instance()
                .gives(Production(ProductionCommand::TrainFrom { kind, from })),
            C::Release(from) => Row::new("Rel.", "Release")
                .instance()
                .gives(Production(ProductionCommand::Release(from))),
            C::EjectAll => Row::new("Eject", "Eject All")
                .instance()
                .gives(Holding(HoldCommand::EjectAll)),
            C::Assist => Row::new("Assist", "Assist Construction").target().queues(),
            C::Repair => Row::new("Repair", "Repair").target().queues(),
            C::AugmentMenu(kind) => Row::new(short_label(kind), kind.def().name).instance(),
            C::AugmentState(_, kind) => Row::new(kind_label(kind), state_name(kind)).instance(),
            C::Augment(kind, from, order) => Row::new(order_label(order), order_name(order))
                .instance()
                .gives(Production(ProductionCommand::Augment { kind, from, order })),
            C::ReleaseOf(kind, from) => Row::new("Rel.", "Release")
                .instance()
                .gives(Production(ProductionCommand::ReleaseOf { kind, from })),
            C::Research(tech) => Row::new(tech_label(tech), Name::Parts(["Research ", tech.def().name, ""]))
                .gives(Production(ProductionCommand::Research(tech))),
            C::ReleaseOne(kind) => Row::new(kind_label(kind), Name::Parts(["Release one ", kind.name(), " Recruit"]))
                .instance()
                .gives(Holding(HoldCommand::ReleaseOne(kind))),
            C::Shroud => Row::new("Shroud", "Shroud")
                .instance()
                .queues()
                .gives(Order(OrderKind::Shroud)),
            // A unit's cast (an area round or ahead of its caster: the Prayer-mobile's) queues; a structure's (at a
            // point: the Shrine's, the Radar Station's) has no queue (`systems/mechanics/energy_and_effects.md >
            // Queueing`).
            C::Cast(ability) => {
                let row = Row::new(cast_label(ability), ability.def().name).instance();
                let row = match ability.def().area {
                    AbilityArea::AroundCaster | AbilityArea::Toward { .. } | AbilityArea::Thrown => row.queues(),
                    AbilityArea::AtPoint | AbilityArea::AnyPoint => row,
                };
                match ability.def().area {
                    AbilityArea::AtPoint | AbilityArea::AnyPoint | AbilityArea::Toward { .. } | AbilityArea::Thrown => {
                        row.target()
                    }
                    _ => row,
                }
            }
            C::CastOn(effect) => {
                let row = Row::new(on_unit_label(effect), on_unit_name(effect)).target();
                if on_unit_queueable(effect) { row.queues() } else { row }
            }
            C::PhaseAnchor => Row::new("Anchor", "Phase Anchor").target().instance().queues(),
            C::PhaseShift => Row::new("Shift", "Phase Shift")
                .instance()
                .queues()
                .gives(Gives::Ability(Ability::PhaseShift)),
            C::CastSelf(effect) => {
                let row = Row::new(on_self_label(effect), on_self_name(effect))
                    .queues()
                    .gives(Gives::Ability(Ability::CastSelf { spell: effect }));
                // Preservation spends its one Psion's energy; Refract, free, goes to every selected unit that has it.
                if effect == OnSelfEffect::Refract {
                    row
                } else {
                    row.instance()
                }
            }
            C::TargetLock => Row::new("Lock", "Target Lock").target().queues(),
            C::LastResort => Row::new("LastR.", "Last Resort").target().queues(),
            C::Launch => Row::new("Launch", "Launch Drone")
                .queues()
                .gives(Order(OrderKind::Launch)),
            C::ReturnToBase => Row::new("Base", "Return to Base")
                .queues()
                .gives(Order(OrderKind::ReturnToBase)),
            C::Buy(kind) => Row::new(
                short_label(kind),
                named(if kind.def().mine.is_some() { "Buy" } else { "Build" }, kind),
            )
            .gives(Gives::Ability(Ability::Buy)),
            C::CancelPurchase => Row::new("Cancel", "Cancel Purchase").gives(Gives::Ability(Ability::CancelPurchase)),
            C::VehicleDeploy(into) => {
                // The Subterranean Transport's R is Burrow (6 letters, as `Shroud`) and Surface, shortened as
                // Undeploy is (`factions/syndicate/units/subterranean_transport.md > Placeholder stats`).
                let (label, name) = if underground::is_underground(into) {
                    ("Burrow", "Burrow")
                } else if underground::surfaces_into(into) {
                    ("Surf.", "Surface")
                } else if vehicle_deploy::immobile(into) {
                    ("Deploy", "Deploy")
                } else {
                    ("Undep.", "Undeploy")
                };
                Row::new(label, name)
                    .queues()
                    .gives(Order(OrderKind::VehicleDeploy { into }))
            }
            C::DeployAt(into) => Row::new(short_label(into), named("Deploy into", into))
                .queues()
                .building(into),
            C::Mirage => Row::new("Mirage", "Mirage")
                .instance()
                .queues()
                .gives(Gives::Ability(Ability::Mirage)),
            C::Amplify => Row::new("Ampl.", "Amplify").gives(Gives::Ability(Ability::Amplify)),
            C::Toggle { lays, on } => {
                let label = match (lays, on) {
                    (_, true) => toggle_name(lays),
                    (PatchKind::Sludge, false) => "Sl.Off",
                    (PatchKind::Smoke, false) => "Cv.Off",
                };
                let name = Name::Parts([toggle_name(lays), if on { " On" } else { " Off" }, ""]);
                Row::new(label, name).gives(Gives::Ability(Ability::switching(lays, on)))
            }
            // The label shows the payload the press switches from (`PanelCommand::Payload`).
            C::Payload { blight } => {
                let (label, name) = match blight {
                    true => ("Smite", "Smite Payload"),
                    false => ("Blight", "Blight Payload"),
                };
                Row::new(label, name).gives(Gives::Ability(Ability::Payload { blight }))
            }
            C::UnloadAll => Row::new("Unload", "Unload All")
                .queues()
                .gives(Order(OrderKind::UnloadAll)),
            C::UnloadAllAt => Row::new("Unload", "Unload All").target().queues(),
            C::LaunchTalons => Row::new("Launch", "Launch Talons").target().queues(),
            C::LayMine => Row::new("Lay", "Lay Mine").target().queues(),
            C::Drop => Row::new("Drop", "Paradrop").target().queues(),
            C::PickUpSupplies => Row::new("PickUp", "Pick Up Supplies").target().queues(),
            C::DropOffSupplies => Row::new("Drop", "Drop Off Supplies").target().queues(),
            C::AttachToTower => Row::new("Attach", "Attach to Tower").target().queues(),
            C::ScheduleDeliveries => Row::new("Sched.", "Schedule Deliveries").target(),
        }
    }
}

/// The label of a Shrine's, Prayer-mobile's or Radar Station's cast (`PanelCommand::Cast`).
fn cast_label(ability: AreaAbility) -> &'static str {
    match ability {
        AreaAbility::Perseverance => "Persev",
        AreaAbility::Empowerment => "Empow.",
        AreaAbility::Inspire => "Insp.",
        AreaAbility::Suppress => "Suppr.",
        AreaAbility::Scan => "Scan",
        AreaAbility::SonicGrenade => "Sonic",
        AreaAbility::EmpGrenade => "EMP",
    }
}

/// The label of a unit cast on a unit (`PanelCommand::CastOn`).
fn on_unit_label(effect: OnUnitEffect) -> &'static str {
    match effect {
        OnUnitEffect::Mark => "Mark",
        OnUnitEffect::Transport => "Trans",
        OnUnitEffect::Overcharge => "Overc.",
        OnUnitEffect::Stasis => "Stasis",
        OnUnitEffect::Disable => "Disab.",
    }
}

/// Whether a cast on a unit of `effect` may be Shift-queued, as its def says (`sc_sim::defs::OnUnitDef::queueable`):
/// the Psion's Disable may not.
fn on_unit_queueable(effect: OnUnitEffect) -> bool {
    (ObjectKind::ALL.iter())
        .filter_map(|kind| kind.def().unit.as_ref())
        .flat_map(|unit| unit.spells)
        .filter_map(|spell| spell.on_unit(effect))
        .any(|cast| cast.queueable)
}

/// The full name of a unit cast on a unit.
fn on_unit_name(effect: OnUnitEffect) -> &'static str {
    match effect {
        OnUnitEffect::Mark => "Mark",
        OnUnitEffect::Transport => "Transport",
        OnUnitEffect::Overcharge => "Overcharge",
        OnUnitEffect::Stasis => "Stasis Shield",
        OnUnitEffect::Disable => "Disable",
    }
}

/// The label of a unit's cast on itself (`PanelCommand::CastSelf`).
fn on_self_label(effect: OnSelfEffect) -> &'static str {
    match effect {
        OnSelfEffect::Stasis => "Pres.",
        OnSelfEffect::Refract => "Refr.",
    }
}

/// The full name of a unit's cast on itself: the Psion's stasis is its Preservation
/// (`factions/colonists/units/psion.md > Preservation`); the Assault Bike's and the Shadebringer's Refract
/// (`systems/mechanics/refract.md`).
fn on_self_name(effect: OnSelfEffect) -> &'static str {
    match effect {
        OnSelfEffect::Stasis => "Preservation",
        OnSelfEffect::Refract => "Refract",
    }
}

/// The name of the toggle of a tank that lays `lays`' patches (`PanelCommand::Toggle`), the design's:
/// `factions/syndicate/units/shadebringer.md`: its two toggleable abilities, Sludge and Cover.
fn toggle_name(lays: PatchKind) -> &'static str {
    match lays {
        PatchKind::Sludge => "Sludge",
        PatchKind::Smoke => "Cover",
    }
}

/// The label of a kind's button (`PanelCommand::KindMenu`), and of an Altar's state tile
/// (`PanelCommand::AugmentState`): a placeholder for the icon of its augments.
fn kind_label(kind: RecruitKind) -> &'static str {
    match kind {
        RecruitKind::Plain => "Plain",
        RecruitKind::Constitution => "Const.",
        RecruitKind::Metabolism => "Metab.",
        RecruitKind::Both => "Both",
    }
}

/// The label of a research key (a Temple's, a Gunworks', a Grease Pit's, a Scrap Hangar's, an Arsenal's, a Career
/// Campus's, Advanced Mechanics', the Propulsion Labs', a Syndicate expansion's) (`PanelCommand::Research`): a
/// placeholder for the icon of its technology, its line's initials and its level, or a one-off's initials (a one-word
/// name's first three letters, Reserve Boosters' `RBo` beside Reinforced Barrels' `RB`).
fn tech_label(tech: Tech) -> &'static str {
    match tech {
        Tech::EnhancedConstitutionL1 => "EC L1",
        Tech::EnhancedConstitutionL2 => "EC L2",
        Tech::EnhancedConstitutionL3 => "EC L3",
        Tech::ImprovedMetabolismL1 => "IM L1",
        Tech::ImprovedMetabolismL2 => "IM L2",
        Tech::ImprovedMetabolismL3 => "IM L3",
        Tech::MissileWeaponsL1 => "MW L1",
        Tech::MissileWeaponsL2 => "MW L2",
        Tech::MissileWeaponsL3 => "MW L3",
        Tech::BarrelWeaponsL1 => "BW L1",
        Tech::BarrelWeaponsL2 => "BW L2",
        Tech::BarrelWeaponsL3 => "BW L3",
        Tech::FieldArmorL1 => "FA L1",
        Tech::FieldArmorL2 => "FA L2",
        Tech::FieldArmorL3 => "FA L3",
        Tech::ShieldTraining => "ST",
        Tech::MechanicalExpertise => "ME",
        Tech::ImprovedCommunications => "IC",
        Tech::VehiclePlatingL1 => "VP L1",
        Tech::VehiclePlatingL2 => "VP L2",
        Tech::VehiclePlatingL3 => "VP L3",
        Tech::ReinforcedStructuresL1 => "RS L1",
        Tech::ReinforcedStructuresL2 => "RS L2",
        Tech::ReinforcedStructuresL3 => "RS L3",
        Tech::ReinforcedBarrels => "RB",
        Tech::AdvancedMinelaying => "AM",
        Tech::ReinforcedAirframesL1 => "RA L1",
        Tech::ReinforcedAirframesL2 => "RA L2",
        Tech::ReinforcedAirframesL3 => "RA L3",
        Tech::AutomatedRearming => "AR",
        Tech::ExpandedCargoBay => "ECB",
        Tech::LaserWeaponsL1 => "LW L1",
        Tech::LaserWeaponsL2 => "LW L2",
        Tech::LaserWeaponsL3 => "LW L3",
        Tech::Refract => "Ref",
        Tech::HighDensityBatteries => "HDB",
        Tech::PrecisionCollimators => "PC",
        Tech::ExplosiveWeaponsL1 => "EW L1",
        Tech::ExplosiveWeaponsL2 => "EW L2",
        Tech::ExplosiveWeaponsL3 => "EW L3",
        Tech::PressurizedTanks => "PT",
        Tech::ConcussiveCharges => "CC",
        Tech::CombatSuitsL1 => "CS L1",
        Tech::CombatSuitsL2 => "CS L2",
        Tech::CombatSuitsL3 => "CS L3",
        Tech::ArmoredChassisL1 => "AC L1",
        Tech::ArmoredChassisL2 => "AC L2",
        Tech::ArmoredChassisL3 => "AC L3",
        Tech::HardenedFuselagesL1 => "HF L1",
        Tech::HardenedFuselagesL2 => "HF L2",
        Tech::HardenedFuselagesL3 => "HF L3",
        Tech::Premonition => "Pre",
        Tech::Urgency => "Urg",
        Tech::ReserveBoosters => "RBo",
        Tech::WideFieldOptics => "WFO",
        Tech::GunTuningL1 => "GT L1",
        Tech::GunTuningL2 => "GT L2",
        Tech::GunTuningL3 => "GT L3",
        Tech::LongBarrels => "LB",
        Tech::WeldedArmorL1 => "WA L1",
        Tech::WeldedArmorL2 => "WA L2",
        Tech::WeldedArmorL3 => "WA L3",
        Tech::AircraftPlatingL1 => "AP L1",
        Tech::AircraftPlatingL2 => "AP L2",
        Tech::AircraftPlatingL3 => "AP L3",
        Tech::SecondChance => "SC",
        Tech::ReliableFrames => "RF",
        Tech::ShieldGeneratorsL1 => "SG L1",
        Tech::ShieldGeneratorsL2 => "SG L2",
        Tech::ShieldGeneratorsL3 => "SG L3",
        Tech::EnergyWeaponsL1 => "EW L1",
        Tech::EnergyWeaponsL2 => "EW L2",
        Tech::EnergyWeaponsL3 => "EW L3",
        Tech::AntimatterGeneratorsL1 => "AG L1",
        Tech::AntimatterGeneratorsL2 => "AG L2",
        Tech::AntimatterGeneratorsL3 => "AG L3",
        Tech::AdaptiveSuitsL1 => "AS L1",
        Tech::AdaptiveSuitsL2 => "AS L2",
        Tech::AdaptiveSuitsL3 => "AS L3",
        Tech::AdaptivePlatingL1 => "AP L1",
        Tech::AdaptivePlatingL2 => "AP L2",
        Tech::AdaptivePlatingL3 => "AP L3",
        Tech::AdaptiveSpaceframesL1 => "ASp L1",
        Tech::AdaptiveSpaceframesL2 => "ASp L2",
        Tech::AdaptiveSpaceframesL3 => "ASp L3",
        Tech::PlasmaDrills => "PD",
        Tech::CompactStorage => "CS",
        Tech::FieldCatalysts => "FC",
        Tech::ChargeAccelerators => "ChA",
        Tech::HangarFabricators => "HF",
        Tech::LowLatencyControl => "LLC",
        Tech::PsionicResonance => "PR",
        Tech::Preservation => "Pre",
        Tech::PowerCells => "PC",
        Tech::StasisShield => "SS",
        Tech::WidebandSensors => "WS",
        Tech::Fervor => "Fervor",
        Tech::Empowerment => "Empow.",
        Tech::LastResort => "LastR.",
        Tech::BlightPayload => "Blight",
    }
}

/// The name of an Altar's state tile (`factions/cults/augmentation.md > Altar > ObjectInterfaceState[Altar] >
/// AugmentMenu[UnitType]`).
fn state_name(kind: RecruitKind) -> &'static str {
    match kind {
        RecruitKind::Plain => "Unaugmented",
        RecruitKind::Constitution => "Enhanced Constitution only",
        RecruitKind::Metabolism => "Improved Metabolism only",
        RecruitKind::Both => "Fully augmented",
    }
}

/// The label of an Altar's order (`PanelCommand::Augment`): a placeholder for the icon of the Augmentation it
/// applies, as a kind's button shows its augments.
fn order_label(order: AugmentOrder) -> &'static str {
    match order {
        AugmentOrder::EnhancedConstitution => "Const.",
        AugmentOrder::ImprovedMetabolism => "Metab.",
        AugmentOrder::Both => "Both",
    }
}

/// The name of an Altar's order (`factions/cults/augmentation.md > Altar > Augmentation Orders`): the Augmentation's
/// (`AugmentOrder::name`), Both's said in full, `Both Augmentations` (placeholder wording), as the hint names a button
/// more fully than its label does.
fn order_name(order: AugmentOrder) -> &'static str {
    match order {
        AugmentOrder::Both => "Both Augmentations",
        _ => order.name(),
    }
}
