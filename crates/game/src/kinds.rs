//! What the client knows of each object kind, beside its def (`ObjectKind::def`: its name and its numbers are the
//! sim's): its label, the look of its placeholder, the style of its shots and its panel template. One module per
//! kind, `kinds/<faction>/<object>.rs`, named as the design's file of the object is, behind one registry ([`of`]): a
//! new kind adds its line there and its own module (`ARCHITECTURE.md > Adding a unit or structure`). The drawing code
//! stays in `crate::object_render` and `crate::combat_effects`; a panel of the kind's own is in
//! `crate::command_ui::interface::templates`, by faction and object too.

mod colonists;
mod cults;
mod gdo;
mod map;
mod syndicate;

use sc_sim::ObjectKind;
use sc_sim::tunnel::TunnelState;

use crate::combat_effects::ShotStyle;
use crate::command_ui::interface::templates::PanelTemplate;
use crate::object_render::Look;

pub use syndicate::tunnel::tier_label;

/// What the client knows of a kind ([`of`]).
#[derive(Copy, Clone, Debug)]
pub struct ClientKind {
    /// Its label (placeholders until the art): on its portrait, on the map (`object_render`'s tags) and on the button
    /// that makes it. Each its own: none is another type's, nor a planned unit's or building's button label
    /// (`Planned::label`).
    pub label: &'static str,
    /// The look of its placeholder, on the map and on its portrait.
    pub look: Look,
    /// How its shots are drawn ([`ShotStyle::of`]); none for a kind without a weapon.
    pub shot: Option<ShotStyle>,
    /// How its non-homing projectiles are drawn ([`ShotStyle::of_flight`]) where they differ from its `shot`: a kind
    /// whose second weapon is a slow shell beside homing missiles.
    pub slow_shot: Option<ShotStyle>,
    /// Its panel template: its ObjectInterfaceState template, and what its own panel adds to it.
    pub template: PanelTemplate,
}

/// The registry: what the client knows of `kind`, from its module.
pub fn of(kind: ObjectKind) -> &'static ClientKind {
    match kind {
        ObjectKind::CrystalPatch => &map::crystal_patch::KIND,
        ObjectKind::SupplyDeliveryStation => &map::supply_delivery_station::KIND,
        ObjectKind::Peacekeeper => &gdo::peacekeeper::PEACEKEEPER,
        ObjectKind::Guard => &syndicate::guard::KIND,
        ObjectKind::DeploymentCenter => &gdo::deployment_center::KIND,
        ObjectKind::Generator => &gdo::generator::KIND,
        ObjectKind::Barracks => &gdo::barracks::KIND,
        ObjectKind::ExtractionFacility => &gdo::extraction_facility::KIND,
        ObjectKind::ExtractionPlate => &gdo::extraction_plate::KIND,
        ObjectKind::Drone => &colonists::drone::KIND,
        ObjectKind::Beacon => &colonists::beacon::KIND,
        ObjectKind::EgressNode => &colonists::egress_node::KIND,
        ObjectKind::RoboPortal => &colonists::robo_portal::KIND,
        ObjectKind::BioPortal => &colonists::bio_portal::KIND,
        ObjectKind::SabreLegionnaire => &colonists::sabre_legionnaire::KIND,
        ObjectKind::RifleLegionnaire => &colonists::rifle_legionnaire::KIND,
        ObjectKind::SlingerMissile => &colonists::slinger_missile::KIND,
        ObjectKind::SlingerRifle => &colonists::slinger_rifle::KIND,
        ObjectKind::PeacekeeperShielded => &gdo::peacekeeper::SHIELDED,
        ObjectKind::Agent => &syndicate::agent::KIND,
        ObjectKind::Tunnel => &syndicate::tunnel::KIND,
        ObjectKind::Hideout => &syndicate::hideout::KIND,
        ObjectKind::OpticsLab => &syndicate::optics_lab::KIND,
        ObjectKind::ChemicalPlant => &syndicate::chemical_plant::KIND,
        ObjectKind::Grenadier => &syndicate::grenadier::KIND,
        ObjectKind::LaserTurret => &syndicate::laser_turret::KIND,
        ObjectKind::Recruit => &cults::recruit::KIND,
        ObjectKind::Militant => &cults::militant::KIND,
        ObjectKind::Gunner => &cults::gunner::KIND,
        ObjectKind::RecruitmentHall => &cults::recruitment_hall::KIND,
        ObjectKind::Storage => &cults::storage::KIND,
        ObjectKind::Armory => &cults::armory::KIND,
        ObjectKind::Gunworks => &cults::gunworks::KIND,
        ObjectKind::Garrison => &cults::garrison::KIND,
        ObjectKind::Junkyard => &cults::junkyard::KIND,
        ObjectKind::GreasePit => &cults::grease_pit::KIND,
        ObjectKind::Airstrip => &cults::airstrip::KIND,
        ObjectKind::ScrapHangar => &cults::scrap_hangar::KIND,
        ObjectKind::Altar => &cults::altar::KIND,
        ObjectKind::Temple => &cults::temple::KIND,
        ObjectKind::Cathedral => &cults::cathedral::KIND,
        ObjectKind::Shrine => &cults::shrine::KIND,
        ObjectKind::Disciple => &cults::disciple::KIND,
        ObjectKind::Seeker => &cults::seeker::KIND,
        ObjectKind::Sparrow => &cults::sparrow::KIND,
        ObjectKind::HandOfHeaven => &cults::hand_of_heaven::KIND,
        ObjectKind::PrayerMobile => &cults::prayer_mobile::KIND,
        ObjectKind::CareerCampus => &gdo::career_campus::KIND,
        ObjectKind::FieldEngineer => &gdo::field_engineer::KIND,
        ObjectKind::Arsenal => &gdo::arsenal::KIND,
        ObjectKind::Rocketman => &gdo::rocketman::KIND,
        ObjectKind::Factory => &gdo::factory::KIND,
        ObjectKind::Airfield => &gdo::airfield::KIND,
        ObjectKind::AdvancedMechanics => &gdo::advanced_mechanics::KIND,
        ObjectKind::PropulsionLabs => &gdo::propulsion_labs::KIND,
        ObjectKind::IndustrialPowerplant => &gdo::industrial_powerplant::KIND,
        ObjectKind::RadarStation => &gdo::radar_station::KIND,
        ObjectKind::DefenseSystem => &gdo::defense_system::KIND,
        ObjectKind::MissileTurret => &gdo::missile_turret::KIND,
        ObjectKind::Outpost => &gdo::outpost::KIND,
        ObjectKind::Bunker => &gdo::bunker::KIND,
        ObjectKind::FirstAidTent => &gdo::first_aid_tent::KIND,
        ObjectKind::SupplyTower => &gdo::supply_tower::KIND,
        ObjectKind::Raptor => &gdo::raptor::KIND,
        ObjectKind::Twister => &gdo::twister::KIND,
        ObjectKind::Prospector => &gdo::prospector::KIND,
        ObjectKind::ArtilleryRig => &gdo::artillery_rig::KIND,
        ObjectKind::ArtilleryRigDeployed => &gdo::artillery_rig::DEPLOYED,
        ObjectKind::Hornet => &gdo::hornet::KIND,
        ObjectKind::Dragonfly => &gdo::dragonfly::KIND,
        ObjectKind::DroneOperator => &gdo::drone_operator::KIND,
        ObjectKind::OperatorDrone => &gdo::drone_operator::DRONE,
        ObjectKind::SupplyChopper => &gdo::supply_chopper::KIND,
        ObjectKind::Mine => &gdo::mine::KIND,
        ObjectKind::Vault => &syndicate::vault::KIND,
        ObjectKind::VehicleAssembly => &syndicate::vehicle_assembly::KIND,
        ObjectKind::Forge => &syndicate::forge::KIND,
        ObjectKind::NullChamber => &syndicate::null_chamber::KIND,
        ObjectKind::AerospaceAssembly => &syndicate::aerospace_assembly::KIND,
        ObjectKind::OrbitalCommand => &syndicate::orbital_command::KIND,
        ObjectKind::AssaultBike => &syndicate::assault_bike::KIND,
        ObjectKind::Shadebringer => &syndicate::shadebringer::KIND,
        ObjectKind::LaserBattery => &syndicate::laser_battery::MOBILE,
        ObjectKind::LaserBatteryDeployed => &syndicate::laser_battery::DEPLOYED,
        ObjectKind::SubterraneanTransport => &syndicate::subterranean_transport::SURFACED,
        ObjectKind::SubterraneanTransportBurrowed => &syndicate::subterranean_transport::BURROWED,
        ObjectKind::Phantom => &syndicate::phantom::KIND,
        ObjectKind::Specter => &syndicate::specter::KIND,
        ObjectKind::Prism => &syndicate::prism::KIND,
        ObjectKind::Pilgrim => &cults::pilgrim::KIND,
        ObjectKind::Bastion => &cults::bastion::KIND,
        ObjectKind::ExophysicsEngine => &colonists::exophysics_engine::KIND,
        ObjectKind::FusionCore => &colonists::fusion_core::KIND,
        ObjectKind::RelayArray => &colonists::relay_array::KIND,
        ObjectKind::NavigationSpire => &colonists::navigation_spire::KIND,
        ObjectKind::PsionicAmplifier => &colonists::psionic_amplifier::KIND,
        ObjectKind::StructuralAnalyzer => &colonists::structural_analyzer::KIND,
        ObjectKind::Skysling => &colonists::skysling::KIND,
        ObjectKind::PlasmaTurret => &colonists::plasma_turret::KIND,
        ObjectKind::StarPortal => &colonists::star_portal::KIND,
        ObjectKind::Talon => &colonists::talon::KIND,
        ObjectKind::Carrier => &colonists::carrier::KIND,
        ObjectKind::Demolisher => &colonists::demolisher::KIND,
        ObjectKind::Psion => &colonists::psion::KIND,
        ObjectKind::Warden => &colonists::warden::KIND,
        ObjectKind::ShieldBattery => &colonists::shield_battery::KIND,
        ObjectKind::Observer => &colonists::observer::KIND,
        ObjectKind::HeavyPortal => &colonists::heavy_portal::KIND,
        ObjectKind::Lancer => &colonists::lancer::KIND,
        ObjectKind::Transporter => &colonists::transporter::KIND,
    }
}

/// The short label of a type ([`ClientKind::label`]). The Peacekeeper's two types have two letters each, "PK" and
/// "PS", short enough for the Peacekeeper's small round body.
pub fn short_label(kind: ObjectKind) -> &'static str {
    of(kind).label
}

/// The label an object shows, on the map (a record's too) and on its portrait: its type's short label
/// ([`short_label`]), a Tunnel's its tier's ([`tier_label`], from `Object::tunnel` or the record's), to every player
/// who sees it (enemies see a Tunnel's tier).
pub fn object_label(kind: ObjectKind, tunnel: Option<TunnelState>) -> &'static str {
    match tunnel {
        Some(state) => tier_label(state.tier),
        None => short_label(kind),
    }
}

#[cfg(test)]
mod tests;
